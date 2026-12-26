use iced::{
    Element, Length,
    widget::{Space, row},
};

use crate::{
    services::{
        Bluetooth, BluetoothAdapterState, Colors, Network, NetworkConnectivity, NetworkState,
        UPower, UPowerState,
    },
    widgets::{RippleButtonColors, ripple_button, styled_icon},
};

pub fn view<'a, M: Clone + 'a>() -> Element<'a, M> {
    let colors = Colors::get();
    let row = row![
        network_icon(&colors),
        bluetooth_icon(&colors),
        battery_icon(&colors)
    ]
    .spacing(6);

    ripple_button(row)
        .width(Length::Shrink)
        .height(38.0)
        .padding([0.0, 8.0])
        .colors(RippleButtonColors {
            background: Some(colors.background.into()),
            background_hovered: Some(colors.surface_container_low.into()),
            ..Default::default()
        })
        .override_content_color(false)
        .into()
}

fn network_icon<'a, M: 'a>(colors: &Colors) -> Element<'a, M> {
    let network = Network::get();
    let network_icon = || -> &'static str {
        let state = network.state;

        if matches!(
            state,
            NetworkState::Asleep | NetworkState::Disconnected | NetworkState::Unknown
        ) {
            return "signal_wifi_bad";
        }
        if matches!(
            state,
            NetworkState::Connecting | NetworkState::Disconnecting
        ) {
            return "wifi_find";
        }
        if matches!(
            state,
            NetworkState::ConnectedLocal
                | NetworkState::ConnectedSite
                | NetworkState::ConnectedGlobal
        ) {
            return match network.connectivity {
                NetworkConnectivity::Full => "signal_wifi_4_bar",
                _ => "signal_wifi_statusbar_not_connected",
            };
        }

        "signal_wifi_statusbar_not_connected"
    };

    styled_icon()
        .material(network_icon())
        .size(24.0)
        .color(colors.primary)
        .into()
}

fn bluetooth_icon<'a, M: 'a>(colors: &Colors) -> Element<'a, M> {
    let bluetooth = Bluetooth::get();
    let any_bluetooth_connected = bluetooth
        .devices
        .iter()
        .any(|device| device.connected);
    let bluetooth_icon = if any_bluetooth_connected {
        "bluetooth_connected"
    } else {
        match bluetooth.state {
            BluetoothAdapterState::Disabled
            | BluetoothAdapterState::Disabling
            | BluetoothAdapterState::Blocked => "bluetooth_disabled",
            BluetoothAdapterState::Enabled => "bluetooth",
            BluetoothAdapterState::Enabling => "bluetooth_searching",
        }
    };

    styled_icon()
        .material(bluetooth_icon)
        .size(24.0)
        .color(colors.primary)
        .into()
}

fn battery_icon<'a, M: 'a>(colors: &Colors) -> Element<'a, M> {
    let upower = UPower::get();
    let percentage = upower.percentage.round() as u8;
    let battery_icon = if upower.state == UPowerState::Charging {
        match percentage {
            95..=100 => "battery_full",
            85..=94 => "battery_charging_90",
            70..=84 => "battery_charging_80",
            55..=69 => "battery_charging_60",
            40..=54 => "battery_charging_50",
            25..=39 => "battery_charging_30",
            0..=24 => "battery_charging_20",
            _ => "battery_unknown",
        }
    } else {
        match percentage {
            95..=100 => "battery_full",
            80..=94 => "battery_6_bar",
            65..=79 => "battery_5_bar",
            50..=64 => "battery_4_bar",
            35..=49 => "battery_3_bar",
            20..=34 => "battery_2_bar",
            10..=19 => "battery_1_bar",
            0..=9 => "battery_0_bar",
            _ => "battery_unknown",
        }
    };

    if upower.is_present {
        styled_icon()
            .material(battery_icon)
            .size(24.0)
            .color(colors.primary)
            .into()
    } else {
        Space::new().into()
    }
}
