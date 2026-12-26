mod app;
mod services;
mod shell;
mod widgets;

use app::App;
use iced_exwlshell::{
    daemon,
    settings::{ExWlSettings, LayerShellSettings, StartMode},
};

fn main() -> iced_exwlshell::Result {
    daemon(App::new, App::namespace, App::update, App::view)
        .subscription(App::subscription)
        .style(App::style)
        .antialiasing(true)
        .wl_settings(ExWlSettings {
            layer_settings: LayerShellSettings {
                start_mode: StartMode::Background,
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
