use std::sync::{LazyLock, RwLock};

use iced::futures::{SinkExt, StreamExt};
use zbus::{Connection, proxy};

static UPOWER: LazyLock<RwLock<UPower>> = LazyLock::new(|| RwLock::new(UPower::default()));

#[proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower/devices/DisplayDevice"
)]
trait Device {
    #[zbus(property)]
    fn is_present(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn percentage(&self) -> zbus::Result<f64>;

    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn time_to_empty(&self) -> zbus::Result<i64>;

    #[zbus(property)]
    fn time_to_full(&self) -> zbus::Result<i64>;
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum UPowerState {
    #[default]
    Unknown,
    Charging,
    Discharging,
    Empty,
    FullyCharged,
    PendingCharge,
    PendingDischarge,
}

#[derive(Debug, Clone)]
pub enum Message {
    IsPresent(bool),
    Percentage(f64),
    State(UPowerState),
    TimeToEmpty(i64),
    TimeToFull(i64),
}

#[derive(Default, Debug, Clone, Copy)]
pub struct UPower {
    pub is_present: bool,
    pub percentage: f64,
    pub state: UPowerState,
    pub time_to_empty: i64,
    pub time_to_full: i64,
}

impl From<u32> for UPowerState {
    fn from(value: u32) -> UPowerState {
        match value {
            1 => UPowerState::Charging,
            2 => UPowerState::Discharging,
            3 => UPowerState::Empty,
            4 => UPowerState::FullyCharged,
            5 => UPowerState::PendingCharge,
            6 => UPowerState::PendingDischarge,
            _ => UPowerState::Unknown,
        }
    }
}

impl UPower {
    pub fn get() -> UPower {
        *UPOWER.read().unwrap()
    }

    pub fn apply(message: Message) {
        let mut upower = UPOWER.write().unwrap();
        match message {
            Message::IsPresent(is_present) => upower.is_present = is_present,
            Message::Percentage(percentage) => upower.percentage = percentage,
            Message::State(state) => upower.state = state,
            Message::TimeToEmpty(secs) => upower.time_to_empty = secs,
            Message::TimeToFull(secs) => upower.time_to_full = secs,
        }
    }

    pub fn watch() -> iced::Subscription<Message> {
        iced::Subscription::run(|| {
            iced::stream::channel(16, async |mut output| {
                let Ok(connection) = Connection::system().await else {
                    return;
                };
                let Ok(device) = DeviceProxy::new(&connection).await else {
                    return;
                };

                if let Ok(is_present) = device.is_present().await {
                    let _ = output.send(Message::IsPresent(is_present)).await;
                }
                if let Ok(percentage) = device.percentage().await {
                    let _ = output.send(Message::Percentage(percentage)).await;
                }
                if let Ok(state) = device.state().await {
                    let _ = output.send(Message::State(state.into())).await;
                }
                if let Ok(secs) = device.time_to_empty().await {
                    let _ = output.send(Message::TimeToEmpty(secs)).await;
                }
                if let Ok(secs) = device.time_to_full().await {
                    let _ = output.send(Message::TimeToFull(secs)).await;
                }

                let mut present_stream = device.receive_is_present_changed().await;
                let mut percentage_stream = device.receive_percentage_changed().await;
                let mut state_stream = device.receive_state_changed().await;
                let mut empty_stream = device.receive_time_to_empty_changed().await;
                let mut full_stream = device.receive_time_to_full_changed().await;

                loop {
                    tokio::select! {
                        Some(change) = present_stream.next() => {
                            if let Ok(is_present) = change.get().await {
                                let _ = output.send(Message::IsPresent(is_present)).await;
                            }
                        }
                        Some(change) = percentage_stream.next() => {
                            if let Ok(percentage) = change.get().await {
                                let _ = output.send(Message::Percentage(percentage)).await;
                            }
                        }
                        Some(change) = state_stream.next() => {
                            if let Ok(state) = change.get().await {
                                let _ = output.send(Message::State(state.into())).await;
                            }
                        }
                        Some(change) = empty_stream.next() => {
                            if let Ok(secs) = change.get().await {
                                let _ = output.send(Message::TimeToEmpty(secs)).await;
                            }
                        }
                        Some(change) = full_stream.next() => {
                            if let Ok(secs) = change.get().await {
                                let _ = output.send(Message::TimeToFull(secs)).await;
                            }
                        }
                        else => break,
                    }
                }
            })
        })
    }
}
