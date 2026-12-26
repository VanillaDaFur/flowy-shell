use iced_exwlshell::reexport::{
    Anchor, KeyboardInteractivity, Layer, LayerSize, NewLayerShellSettings,
};

use super::{Bar, BarWindowKind};

pub fn settings(kind: BarWindowKind) -> NewLayerShellSettings {
    let basic_settings = NewLayerShellSettings {
        namespace: Some("flowy::bar".to_string()),
        layer: Layer::Top,
        keyboard_interactivity: KeyboardInteractivity::None,
        ..Default::default()
    };

    match kind {
        BarWindowKind::TopBar => NewLayerShellSettings {
            size: LayerSize::fill_width(Bar::BAR_TOP_SIZE + Bar::BAR_CORNER_SIZE),
            anchor: Anchor::Top | Anchor::Left | Anchor::Right,
            exclusive_zone: Some(Bar::BAR_TOP_SIZE as i32),
            ..basic_settings
        },
        BarWindowKind::LeftBar => NewLayerShellSettings {
            size: LayerSize::fill_height(Bar::BAR_LEFT_SIZE),
            anchor: Anchor::Left | Anchor::Top | Anchor::Bottom,
            exclusive_zone: Some(Bar::BAR_LEFT_SIZE as i32),
            ..basic_settings
        },
        BarWindowKind::RightBarFiller => NewLayerShellSettings {
            size: LayerSize::fill_height(Bar::BAR_FILLER_SIZE),
            anchor: Anchor::Right | Anchor::Top | Anchor::Bottom,
            exclusive_zone: Some(Bar::BAR_FILLER_SIZE as i32),
            ..basic_settings
        },
        BarWindowKind::BottomBarFiller => NewLayerShellSettings {
            size: LayerSize::fill_width(Bar::BAR_FILLER_SIZE + Bar::BAR_CORNER_SIZE),
            anchor: Anchor::Bottom | Anchor::Left | Anchor::Right,
            exclusive_zone: Some(Bar::BAR_FILLER_SIZE as i32),
            ..basic_settings
        },
    }
}
