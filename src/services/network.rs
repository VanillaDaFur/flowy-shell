use std::sync::{Arc, LazyLock, RwLock};

use iced::futures::{SinkExt, StreamExt};
use zbus::{Connection, OwnedObjectPath, proxy};

static NETWORK: LazyLock<RwLock<Arc<Network>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Network::default())));

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn connectivity(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn wireless_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn primary_connection(&self) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Connection.Active",
    default_service = "org.freedesktop.NetworkManager"
)]
trait ActiveConnection {
    #[zbus(property, name = "Type")]
    fn connection_type(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn id(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NetworkState {
    #[default]
    Unknown,
    Asleep,          // 10
    Disconnected,    // 20
    Disconnecting,   // 30
    Connecting,      // 40
    ConnectedLocal,  // 50
    ConnectedSite,   // 60
    ConnectedGlobal, // 70
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NetworkConnectivity {
    #[default]
    Unknown, // 0
    None,    // 1
    Portal,  // 2
    Limited, // 3
    Full,    // 4
}

impl From<u32> for NetworkState {
    fn from(v: u32) -> Self {
        match v {
            10 => Self::Asleep,
            20 => Self::Disconnected,
            30 => Self::Disconnecting,
            40 => Self::Connecting,
            50 => Self::ConnectedLocal,
            60 => Self::ConnectedSite,
            70 => Self::ConnectedGlobal,
            _ => Self::Unknown,
        }
    }
}

impl From<u32> for NetworkConnectivity {
    fn from(v: u32) -> Self {
        match v {
            1 => Self::None,
            2 => Self::Portal,
            3 => Self::Limited,
            4 => Self::Full,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    State(NetworkState),
    Connectivity(NetworkConnectivity),
    WirelessEnabled(bool),
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Network {
    pub state: NetworkState,
    pub connectivity: NetworkConnectivity,
    pub wireless_enabled: bool,
}

impl Network {
    pub fn get() -> Arc<Network> {
        NETWORK.read().unwrap().clone()
    }

    pub fn apply(message: Message) {
        let mut guard = NETWORK.write().unwrap();
        let network_manager = Arc::make_mut(&mut guard);

        match message {
            Message::State(state) => network_manager.state = state,
            Message::Connectivity(connectivity) => network_manager.connectivity = connectivity,
            Message::WirelessEnabled(wireless) => network_manager.wireless_enabled = wireless,
        }
    }

    pub fn watch() -> iced::Subscription<Message> {
        iced::Subscription::run(|| {
            iced::stream::channel(16, async |mut output| {
                let Ok(connection) = Connection::system().await else {
                    return;
                };
                let Ok(network_manager) = NetworkManagerProxy::new(&connection).await else {
                    return;
                };

                if let Ok(value) = network_manager.state().await {
                    let _ = output.send(Message::State(value.into())).await;
                }
                if let Ok(value) = network_manager.connectivity().await {
                    let _ = output
                        .send(Message::Connectivity(value.into()))
                        .await;
                }
                if let Ok(value) = network_manager.wireless_enabled().await {
                    let _ = output.send(Message::WirelessEnabled(value)).await;
                }

                let mut state_stream = network_manager.receive_state_changed().await;
                let mut conn_stream = network_manager
                    .receive_connectivity_changed()
                    .await;
                let mut wireless_stream = network_manager
                    .receive_wireless_enabled_changed()
                    .await;

                loop {
                    tokio::select! {
                        Some(change) = state_stream.next() => {
                            if let Ok(value) = change.get().await {
                                let _ = output.send(Message::State(value.into())).await;
                            }
                        }
                        Some(change) = conn_stream.next() => {
                            if let Ok(value) = change.get().await {
                                let _ = output.send(Message::Connectivity(value.into())).await;
                            }
                        }
                        Some(change) = wireless_stream.next() => {
                            if let Ok(value) = change.get().await {
                                let _ = output.send(Message::WirelessEnabled(value)).await;
                            }
                        }
                        else => break,
                    }
                }
            })
        })
    }
}
