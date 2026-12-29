use iced::{
    Background, Border, Color, Element, Font, Length, Task,
    alignment::{Horizontal, Vertical},
    widget::{Space, column, container, stack, text},
};

use crate::{
    services::{
        Colors,
        hyprland::{Workspace, Workspaces},
    },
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
    pub const BUTTON_SIZE: f32 = 36.0;

    pub fn update(
        &self,
        message: Message,
    ) -> Task<Message> {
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

        let items = workspaces
            .workspaces
            .iter()
            .map(|workspace| Self::workspace_button(workspace, &colors));

        column(items).spacing(3).into()
    }

    fn workspace_button<'a>(
        workspace: &Workspace,
        colors: &Colors,
    ) -> Element<'a, Message> {
        let indicator = container(Self::indicator(workspace, colors))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Center)
            .padding(iced::padding::right(3.0));

        ripple_button(stack![Self::identificator(workspace, colors), indicator])
            .on_press(Self::press_message(workspace))
            .width(Self::BUTTON_SIZE)
            .height(Self::BUTTON_SIZE)
            .radius(Self::BUTTON_SIZE / 4.0)
            .colors(crate::widgets::RippleButtonColors {
                background: Some(Color::TRANSPARENT.into()),
                background_hovered: Some(colors.surface_container.into()),
                ..Default::default()
            })
            .into()
    }

    fn identificator<'a>(
        workspace: &Workspace,
        colors: &Colors,
    ) -> Element<'a, Message> {
        container(
            text(Self::label(workspace))
                .color(Self::identificator_color(workspace, colors))
                .font(Font::with_name("Readex Pro"))
                .size(18),
        )
        .center(Length::Fill)
        .into()
    }

    fn indicator<'a>(
        workspace: &Workspace,
        colors: &Colors,
    ) -> Element<'a, Message> {
        let (width, height) = Self::indicator_size(workspace);
        let color: Background = Self::indicator_color(workspace, colors).into();

        container(Space::new())
            .width(width)
            .height(height)
            .style(move |_theme| container::Style {
                background: Some(color),
                border: Border {
                    radius: (width / 2.0).into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
            .into()
    }

    fn identificator_color(
        workspace: &Workspace,
        colors: &Colors,
    ) -> Color {
        if workspace.focused {
            colors.on_surface.into()
        } else if workspace.is_special() {
            colors.tertiary.into()
        } else {
            colors.on_surface_variant.into()
        }
    }

    fn indicator_color(
        workspace: &Workspace,
        colors: &Colors,
    ) -> Color {
        if workspace.focused {
            colors.primary.into()
        } else if workspace.is_special() {
            colors.tertiary.into()
        } else {
            colors.surface_container_high.into()
        }
    }

    fn indicator_size(workspace: &Workspace) -> (f32, f32) {
        let width = 4.0;

        if workspace.focused {
            (width, 16.0)
        } else if workspace.is_special() {
            (width, 8.0)
        } else {
            (width, width)
        }
    }

    fn label(workspace: &Workspace) -> String {
        match workspace.id {
            Some(id) => id.to_string(),
            None => workspace
                .address
                .strip_prefix("special:")
                .unwrap_or("S")
                .chars()
                .take(1)
                .flat_map(char::to_uppercase)
                .collect(),
        }
    }

    fn press_message(workspace: &Workspace) -> Message {
        match workspace.id {
            Some(id) => Message::Switch(id),
            None => Message::SwitchSpecial(workspace.address.clone()),
        }
    }
}
