use iced::{
    Border, Color, Element, Font, Task,
    widget::{column, container, text},
};

use crate::{
    services::{Colors, hyprland::Workspaces},
    widgets::ripple_button,
};

#[derive(Debug, Clone)]
pub enum Message {
    Switch(i32),
    Switched,
}

pub fn update(message: Message) -> Task<Message> {
    match message {
        Message::Switch(id) => {
            Task::perform(Workspaces::switch_workspace(id), |_| Message::Switched)
        }
        Message::Switched => Task::none(),
    }
}

pub fn view<'a>() -> Element<'a, Message> {
    let colors = Colors::get();
    let workspaces = Workspaces::get();

    let items = workspaces.workspaces.iter().map(|workspace| {
        let workspace_color: Color = if workspace.focused {
            colors.tertiary.into()
        } else {
            colors.surface_bright.into()
        };

        ripple_button(
            text(workspace.id.to_string())
                .color(workspace_color)
                .font(Font::with_name("Readex Pro"))
                .size(17),
        )
        .on_press(Message::Switch(workspace.id))
        .width(34.0)
        .height(34.0)
        .colors(crate::widgets::RippleButtonColors {
            background: Some(colors.surface_container_low.into()),
            background_hovered: Some(colors.surface_container_high.into()),
            ..Default::default()
        })
        .into()
    });

    container(column(items).spacing(2))
        .padding(2)
        .style(move |_theme| container::Style {
            background: Some(colors.surface_container_low.into()),
            border: Border {
                radius: 999.9.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}
