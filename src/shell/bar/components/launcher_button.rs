use iced::{Element, Task};

use crate::{
    services::Colors,
    widgets::{RippleButtonColors, ripple_button, styled_icon},
};

// TODO: Make this a damn launcher and actually wire this button to do something!

#[derive(Default)]
pub struct LauncherButton;

#[derive(Debug, Clone)]
pub enum Message {
    Activation,
}

impl LauncherButton {
    pub const SIZE: u32 = 40;

    pub fn update(
        &mut self,
        message: Message,
    ) -> Task<Message> {
        match message {
            Message::Activation => Task::none(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let colors = Colors::get();
        let icon = styled_icon()
            .material("apps")
            .size(28.0)
            .color(colors.primary);

        ripple_button(icon)
            .width(Self::SIZE)
            .height(Self::SIZE)
            .colors(RippleButtonColors {
                background: Some(colors.background.into()),
                background_hovered: Some(colors.surface_container_low.into()),
                ..Default::default()
            })
            .override_content_color(false)
            .into()
    }
}
