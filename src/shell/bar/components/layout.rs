use iced::{Element, Font, Length, Task, alignment::Horizontal, widget::text};

use crate::{
    services::{Colors, hyprland::Keyboards},
    widgets::{RippleButtonColors, ripple_button},
};

#[derive(Debug, Clone)]
pub enum Message {
    Pressed,
    Switched,
}

pub fn update(message: Message) -> Task<Message> {
    match message {
        Message::Pressed => Task::perform(Keyboards::switch_next(), |_| Message::Switched),
        Message::Switched => Task::none(),
    }
}

pub fn view<'a>() -> Element<'a, Message> {
    let colors = Colors::get();
    let keyboards = Keyboards::get();
    let main_keyboard = keyboards.main();

    let label = main_keyboard
        .map(|keyboard| keyboard.layout_code())
        .unwrap_or_else(|| "??".to_string());

    ripple_button(
        text(label)
            .color(colors.on_surface)
            .font(Font::with_name("Readex Pro"))
            .size(16)
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .width(36.0)
    .height(36.0)
    .padding([0.0, 12.0])
    .on_press(Message::Pressed)
    .colors(RippleButtonColors {
        background: Some(colors.background.into()),
        background_hovered: Some(colors.surface_container_low.into()),
        ..Default::default()
    })
    .override_content_color(false)
    .into()
}
