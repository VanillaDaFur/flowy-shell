use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, RwLock},
};

use iced::futures::{SinkExt, StreamExt, channel::mpsc::Sender};
use tokio::task::JoinHandle;
use zbus::{Connection, OwnedObjectPath, proxy};

static BLUETOOTH: LazyLock<RwLock<Arc<Bluetooth>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Bluetooth::default())));

#[proxy(
    interface = "org.bluez.Adapter1",
    default_service = "org.bluez",
    default_path = "/org/bluez/hci0"
)]
trait Adapter {
    #[zbus(property)]
    fn powered(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn power_state(&self) -> zbus::Result<String>;
}

#[proxy(interface = "org.bluez.Device1", default_service = "org.bluez")]
trait Device {
    #[zbus(property)]
    fn alias(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn icon(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn connected(&self) -> zbus::Result<bool>;
}

#[derive(Debug, Clone)]
pub enum Message {
    Powered(bool),
    State(BluetoothAdapterState),
    DeviceAdded(BluetoothDevice),
    DeviceRemoved(OwnedObjectPath),
    DeviceConnected(OwnedObjectPath, bool),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BluetoothAdapterState {
    #[default]
    Disabled,
    Enabled,
    Disabling,
    Enabling,
    Blocked,
}

impl From<String> for BluetoothAdapterState {
    fn from(value: String) -> Self {
        match value.as_str() {
            "on" => Self::Enabled,
            "off" => Self::Disabled,
            "off-blocked" => Self::Blocked,
            "on-enabling" => Self::Enabling,
            "off-disabling" => Self::Disabling,
            _ => Self::Disabling,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BluetoothDevice {
    pub path: OwnedObjectPath,
    pub alias: String,
    pub icon: Option<String>,
    pub connected: bool,
}

#[derive(Default, Debug, Clone)]
pub struct Bluetooth {
    pub powered: bool,
    pub state: BluetoothAdapterState,
    pub devices: Vec<BluetoothDevice>,
}

impl Bluetooth {
    const DEVICE_IFACE: &'static str = "org.bluez.Device1";

    pub fn get() -> Arc<Bluetooth> {
        BLUETOOTH.read().unwrap().clone()
    }

    pub fn apply(message: Message) {
        let mut guard = BLUETOOTH.write().unwrap();
        let bluetooth = Arc::make_mut(&mut guard);

        match message {
            Message::Powered(powered) => bluetooth.powered = powered,
            Message::State(state) => bluetooth.state = state,
            Message::DeviceRemoved(path) => bluetooth
                .devices
                .retain(|device| device.path != path),
            Message::DeviceAdded(device) => {
                match bluetooth
                    .devices
                    .iter_mut()
                    .find(|x| x.path == device.path)
                {
                    Some(existing) => *existing = device,
                    None => bluetooth.devices.push(device),
                }
            }
            Message::DeviceConnected(path, connected) => {
                if let Some(device) = bluetooth
                    .devices
                    .iter_mut()
                    .find(|device| device.path == path)
                {
                    device.connected = connected;
                }
            }
        }
    }

    pub fn watch() -> iced::Subscription<Message> {
        iced::Subscription::run(|| {
            iced::stream::channel(32, async |mut output| {
                let _ = Self::run(&mut output).await;
            })
        })
    }

    async fn add_device(
        connection: &Connection,
        path: OwnedObjectPath,
        output: &mut Sender<Message>,
    ) -> Option<JoinHandle<()>> {
        let device_proxy = DeviceProxy::builder(connection)
            .path(path.clone())
            .build()
            .await
            .ok()?;

        let device = BluetoothDevice {
            path: path.clone(),
            alias: device_proxy.alias().await.ok()?,
            icon: device_proxy.icon().await.ok(),
            connected: device_proxy.connected().await.ok()?,
        };

        let _ = output.send(Message::DeviceAdded(device)).await;

        let mut transmitter = output.clone();
        let mut stream = device_proxy.receive_connected_changed().await;
        Some(tokio::spawn(async move {
            while let Some(change) = stream.next().await {
                if let Ok(value) = change.get().await {
                    let _ = transmitter
                        .send(Message::DeviceConnected(path.clone(), value))
                        .await;
                }
            }
        }))
    }

    async fn run(output: &mut Sender<Message>) -> zbus::Result<()> {
        let connection = Connection::system().await?;
        let adapter = AdapterProxy::new(&connection).await?;

        let object_manager = zbus::fdo::ObjectManagerProxy::builder(&connection)
            .destination("org.bluez")
            .path("/")
            .build()
            .await?;

        let mut powered_stream = adapter.receive_powered_changed().await;
        let mut power_state_stream = adapter.receive_power_state_changed().await;
        let mut added = object_manager.receive_interfaces_added().await?;
        let mut removed = object_manager
            .receive_interfaces_removed()
            .await?;

        let _ = output
            .send(Message::Powered(adapter.powered().await?))
            .await;

        let _ = output
            .send(Message::State(adapter.power_state().await?.into()))
            .await;

        let mut watchers: HashMap<OwnedObjectPath, JoinHandle<()>> = HashMap::new();

        for (path, interfaces) in object_manager.get_managed_objects().await? {
            if interfaces
                .keys()
                .any(|interface| interface.as_str() == Self::DEVICE_IFACE)
            {
                if let Some(handle) = Self::add_device(&connection, path.clone(), output).await {
                    watchers.insert(path, handle);
                }
            }
        }

        loop {
            tokio::select! {
                Some(change) = powered_stream.next() => {
                    if let Ok(powered) = change.get().await {
                        let _ = output.send(Message::Powered(powered)).await;
                    }
                }
                Some(change) = power_state_stream.next() => {
                    if let Ok(value) = change.get().await {
                        let _ = output.send(Message::State(value.into())).await;
                    }
                }
                Some(signal) = added.next() => {
                    let Ok(args) = signal.args() else { continue };
                    let is_device = args
                        .interfaces_and_properties()
                        .keys()
                        .any(|interface| interface.as_str() == Self::DEVICE_IFACE);

                    if is_device {
                        let path = OwnedObjectPath::from(args.object_path().clone());
                        if let Some(handle) = Self::add_device(&connection, path.clone(), output).await {
                            if let Some(old) = watchers.insert(path, handle) { old.abort(); }
                        }
                   }
                }
                // rustfmt decided it doesn't want to format this shit, it gave up :wilted_rose:
                Some(signal) = removed.next() => {
                    let Ok(args) = signal.args() else { continue };
                    let is_device = args
                        .interfaces()
                        .iter()
                        .any(|i| i.as_str() == Self::DEVICE_IFACE);

                    if is_device {
                        let path = OwnedObjectPath::from(args.object_path().clone());
                        if let Some(handle) = watchers.remove(&path) {
                            handle.abort();
                        }
                        let _ = output.send(Message::DeviceRemoved(path)).await;
                    }
                }
                else => break,
            }
        }
        Ok(())
    }
}
