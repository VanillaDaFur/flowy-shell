use std::{
    env, fs,
    path::PathBuf,
    sync::{LazyLock, RwLock},
};

use iced::{
    Background, Color,
    futures::{SinkExt, StreamExt, channel::mpsc},
};
use notify::{EventKind, RecursiveMode, Watcher};
use serde::Deserialize;

static COLORS_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let config_dir = env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_default();

    config_dir.join("flowy").join("colors.toml")
});
static COLORS: LazyLock<RwLock<Colors>> = LazyLock::new(|| {
    RwLock::new(Colors::load().unwrap_or_else(|err| {
        eprintln!("Failed to load colors, using defaults: {err}");
        Colors::default()
    }))
});

#[derive(Default, Debug, Clone, Copy, Deserialize)]
pub struct RGB {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Colors {
    pub background: RGB,
    pub error: RGB,
    pub error_container: RGB,
    pub inverse_on_surface: RGB,
    pub inverse_primary: RGB,
    pub inverse_surface: RGB,
    pub on_background: RGB,
    pub on_error: RGB,
    pub on_error_container: RGB,
    pub on_primary: RGB,
    pub on_primary_container: RGB,
    pub on_primary_fixed: RGB,
    pub on_primary_fixed_variant: RGB,
    pub on_secondary: RGB,
    pub on_secondary_container: RGB,
    pub on_secondary_fixed: RGB,
    pub on_secondary_fixed_variant: RGB,
    pub on_surface: RGB,
    pub on_surface_variant: RGB,
    pub on_tertiary: RGB,
    pub on_tertiary_container: RGB,
    pub on_tertiary_fixed: RGB,
    pub on_tertiary_fixed_variant: RGB,
    pub outline: RGB,
    pub outline_variant: RGB,
    pub primary: RGB,
    pub primary_container: RGB,
    pub primary_fixed: RGB,
    pub primary_fixed_dim: RGB,
    pub scrim: RGB,
    pub secondary: RGB,
    pub secondary_container: RGB,
    pub secondary_fixed: RGB,
    pub secondary_fixed_dim: RGB,
    pub shadow: RGB,
    pub surface: RGB,
    pub surface_bright: RGB,
    pub surface_container: RGB,
    pub surface_container_high: RGB,
    pub surface_container_highest: RGB,
    pub surface_container_low: RGB,
    pub surface_container_lowest: RGB,
    pub surface_dim: RGB,
    pub surface_tint: RGB,
    pub surface_variant: RGB,
    pub tertiary: RGB,
    pub tertiary_container: RGB,
    pub tertiary_fixed: RGB,
    pub tertiary_fixed_dim: RGB,
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            background: RGB {
                red: 20,
                green: 18,
                blue: 24,
            },
            error: RGB {
                red: 242,
                green: 184,
                blue: 181,
            },
            error_container: RGB {
                red: 140,
                green: 29,
                blue: 24,
            },
            inverse_on_surface: RGB {
                red: 49,
                green: 48,
                blue: 54,
            },
            inverse_primary: RGB {
                red: 103,
                green: 80,
                blue: 164,
            },
            inverse_surface: RGB {
                red: 230,
                green: 224,
                blue: 233,
            },
            on_background: RGB {
                red: 230,
                green: 224,
                blue: 233,
            },
            on_error: RGB {
                red: 96,
                green: 20,
                blue: 16,
            },
            on_error_container: RGB {
                red: 249,
                green: 222,
                blue: 220,
            },
            on_primary: RGB {
                red: 56,
                green: 30,
                blue: 114,
            },
            on_primary_container: RGB {
                red: 234,
                green: 221,
                blue: 255,
            },
            on_primary_fixed: RGB {
                red: 33,
                green: 0,
                blue: 93,
            },
            on_primary_fixed_variant: RGB {
                red: 79,
                green: 55,
                blue: 139,
            },
            on_secondary: RGB {
                red: 51,
                green: 45,
                blue: 65,
            },
            on_secondary_container: RGB {
                red: 232,
                green: 222,
                blue: 248,
            },
            on_secondary_fixed: RGB {
                red: 29,
                green: 25,
                blue: 43,
            },
            on_secondary_fixed_variant: RGB {
                red: 74,
                green: 68,
                blue: 88,
            },
            on_surface: RGB {
                red: 230,
                green: 224,
                blue: 233,
            },
            on_surface_variant: RGB {
                red: 202,
                green: 196,
                blue: 208,
            },
            on_tertiary: RGB {
                red: 73,
                green: 37,
                blue: 50,
            },
            on_tertiary_container: RGB {
                red: 255,
                green: 216,
                blue: 228,
            },
            on_tertiary_fixed: RGB {
                red: 49,
                green: 17,
                blue: 29,
            },
            on_tertiary_fixed_variant: RGB {
                red: 99,
                green: 59,
                blue: 72,
            },
            outline: RGB {
                red: 147,
                green: 143,
                blue: 153,
            },
            outline_variant: RGB {
                red: 73,
                green: 69,
                blue: 79,
            },
            primary: RGB {
                red: 208,
                green: 188,
                blue: 255,
            },
            primary_container: RGB {
                red: 79,
                green: 55,
                blue: 139,
            },
            primary_fixed: RGB {
                red: 234,
                green: 221,
                blue: 255,
            },
            primary_fixed_dim: RGB {
                red: 208,
                green: 188,
                blue: 255,
            },
            scrim: RGB {
                red: 0,
                green: 0,
                blue: 0,
            },
            secondary: RGB {
                red: 204,
                green: 194,
                blue: 220,
            },
            secondary_container: RGB {
                red: 74,
                green: 68,
                blue: 88,
            },
            secondary_fixed: RGB {
                red: 232,
                green: 222,
                blue: 248,
            },
            secondary_fixed_dim: RGB {
                red: 204,
                green: 194,
                blue: 220,
            },
            shadow: RGB {
                red: 0,
                green: 0,
                blue: 0,
            },
            surface: RGB {
                red: 20,
                green: 18,
                blue: 24,
            },
            surface_bright: RGB {
                red: 59,
                green: 56,
                blue: 62,
            },
            surface_container: RGB {
                red: 33,
                green: 31,
                blue: 38,
            },
            surface_container_high: RGB {
                red: 43,
                green: 41,
                blue: 48,
            },
            surface_container_highest: RGB {
                red: 54,
                green: 52,
                blue: 59,
            },
            surface_container_low: RGB {
                red: 29,
                green: 27,
                blue: 32,
            },
            surface_container_lowest: RGB {
                red: 15,
                green: 13,
                blue: 19,
            },
            surface_dim: RGB {
                red: 20,
                green: 18,
                blue: 24,
            },
            surface_tint: RGB {
                red: 208,
                green: 188,
                blue: 255,
            },
            surface_variant: RGB {
                red: 73,
                green: 69,
                blue: 79,
            },
            tertiary: RGB {
                red: 239,
                green: 184,
                blue: 200,
            },
            tertiary_container: RGB {
                red: 99,
                green: 59,
                blue: 72,
            },
            tertiary_fixed: RGB {
                red: 255,
                green: 216,
                blue: 228,
            },
            tertiary_fixed_dim: RGB {
                red: 239,
                green: 184,
                blue: 200,
            },
        }
    }
}

impl Colors {
    pub fn get() -> Colors {
        *COLORS.read().unwrap()
    }

    pub fn reload() {
        match Self::load() {
            Ok(colors) => *COLORS.write().unwrap() = colors,
            Err(err) => eprintln!("Failed to reload colors, keeping old colorscheme: {err}"),
        }
    }

    pub fn watch() -> iced::Subscription<()> {
        iced::Subscription::run(|| {
            iced::stream::channel(1, async |mut output| {
                let (change_sender, mut change_receiver) = mpsc::unbounded();
                let _watcher = Self::watch_colors_file(change_sender);

                while change_receiver.next().await.is_some() {
                    let _ = output.send(()).await;
                }
            })
        })
    }

    fn watch_colors_file(change_sender: mpsc::UnboundedSender<()>) -> notify::RecommendedWatcher {
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let Ok(event) = event else { return };

                let is_change = matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_));
                let is_colors_file = event
                    .paths
                    .iter()
                    .any(|path| path.file_name() == COLORS_PATH.file_name());

                if is_change && is_colors_file {
                    let _ = change_sender.unbounded_send(());
                }
            })
            .expect("failed to create file watcher");

        let folder = COLORS_PATH.parent().unwrap();
        let _ = fs::create_dir_all(folder);
        watcher
            .watch(folder, RecursiveMode::NonRecursive)
            .expect("failed to watch the colours folder");

        watcher
    }

    fn load() -> Result<Self, String> {
        let text = fs::read_to_string(&*COLORS_PATH).map_err(|error| error.to_string())?;
        toml::from_str(&text).map_err(|error| error.to_string())
    }
}

impl From<RGB> for Color {
    fn from(RGB { red, green, blue }: RGB) -> Self {
        Color::from_rgb8(red, green, blue)
    }
}

impl From<RGB> for Background {
    fn from(rgb: RGB) -> Self {
        Background::Color(rgb.into())
    }
}
