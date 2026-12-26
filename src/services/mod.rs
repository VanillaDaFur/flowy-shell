pub mod bluetooth;
pub mod colors;
pub mod hyprland;
pub mod network;
pub mod upower;

pub use bluetooth::{Bluetooth, BluetoothAdapterState, BluetoothDevice};
pub use colors::Colors;
use iced::Subscription;
pub use network::{Network, NetworkConnectivity, NetworkState};
pub use upower::{UPower, UPowerState};

#[derive(Debug, Clone)]
pub enum Message {
    UPower(upower::Message),
    Network(network::Message),
    Bluetooth(bluetooth::Message),
    Hyprland(hyprland::Message),
    ColorsChanged,
}

pub fn watch() -> Subscription<Message> {
    Subscription::batch([
        UPower::watch().map(Message::UPower),
        Network::watch().map(Message::Network),
        Bluetooth::watch().map(Message::Bluetooth),
        hyprland::watch().map(Message::Hyprland),
        Colors::watch().map(|_| Message::ColorsChanged),
    ])
}

pub fn apply(message: Message) {
    match message {
        Message::UPower(message) => UPower::apply(message),
        Message::Network(message) => Network::apply(message),
        Message::Bluetooth(message) => Bluetooth::apply(message),
        Message::Hyprland(message) => hyprland::apply(message),
        Message::ColorsChanged => Colors::reload(),
    }
}
