use iced::{
    Border, Color, Element, Font, Length, Task,
    alignment::{Horizontal, Vertical},
    widget::{Space, column, container, stack, text},
};

use crate::{
    services::{Colors, hyprland::Workspaces},
    widgets::ripple_button,
};

#[derive(Default)]
pub struct WorkspacesWidget;

#[derive(Debug, Clone)]
pub enum Message {
    Switch(i32),
    SwitchSpecial(String),
    Switched,
}

impl WorkspacesWidget {
    pub const BUTTON_SIZE: f32 = 38.0;

    pub fn update(&self, message: Message) -> Task<Message> {
        match message {
            Message::Switch(id) => {
                Task::perform(Workspaces::switch_workspace(id), |_| Message::Switched)
            }
            Message::SwitchSpecial(address) => {
                Task::perform(Workspaces::switch_to_special(address), |_| {
                    Message::Switched
                })
            }
            Message::Switched => Task::none(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let colors = Colors::get();
        let workspaces = Workspaces::get();

        let items = workspaces.workspaces.iter().map(|workspace| {
            let workspace_id = workspace.id.unwrap_or(-1);
            let is_special = workspace_id < 0;

            let indicator_color: Color = if workspace.focused {
                colors.primary.into()
            } else if is_special {
                colors.tertiary.into()
            } else {
                colors.surface_container_high.into()
            };

            let label = if is_special {
                let bare_name = workspace
                    .address
                    .strip_prefix("special:")
                    .unwrap_or("S");
                bare_name
                    .chars()
                    .take(1)
                    .flat_map(char::to_uppercase)
                    .collect()
            } else {
                workspace_id.to_string()
            };
            let identificator = container(
                text(label)
                    .color(colors.on_surface)
                    .font(Font::with_name("Readex Pro"))
                    .size(18),
            )
            .center(Length::Fill);

            let indicator = container(Self::focused_indicator(
                workspace.focused,
                is_special,
                indicator_color,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Center)
            .padding(iced::padding::right(3.0));

            ripple_button(stack![identificator, indicator])
                .on_press(if is_special {
                    Message::SwitchSpecial(workspace.address.clone())
                } else {
                    Message::Switch(workspace_id)
                })
                .width(Self::BUTTON_SIZE)
                .height(Self::BUTTON_SIZE)
                .radius(Self::BUTTON_SIZE / 4.0)
                .colors(crate::widgets::RippleButtonColors {
                    background: Some(Color::TRANSPARENT.into()),
                    background_hovered: Some(colors.surface_container.into()),
                    ..Default::default()
                })
                .into()
        });

        column(items).spacing(2).into()
    }

    fn focused_indicator<'a, Message: 'a>(
        is_focused: bool,
        is_special: bool,
        color: Color,
    ) -> Element<'a, Message> {
        let width = 4.0;
        let height = if is_focused {
            16.0
        } else if is_special {
            8.0
        } else {
            4.0
        };

        container(Space::new())
            .width(width)
            .height(height)
            .style(move |_theme| container::Style {
                background: Some(color.into()),
                border: Border {
                    radius: (width / 2.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }
}
