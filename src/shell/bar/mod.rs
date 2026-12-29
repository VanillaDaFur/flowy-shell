mod components;
mod settings;
mod shape;

use std::collections::HashMap;

use components::Components;
use iced::{
    Element, Length, Subscription, Task,
    alignment::Horizontal,
    widget::{Space, container, stack},
    window,
};
use iced_exwlshell::reexport::NewLayerShellSettings;
use shape::Shape;

use crate::services::Colors;

#[derive(Clone, Copy)]
pub enum BarWindowKind {
    TopBar,
    LeftBar,
    RightBarFiller,
    BottomBarFiller,
}

#[derive(Default)]
pub struct Bar {
    windows: HashMap<window::Id, BarWindowKind>,
    components: Components,
}

#[derive(Debug, Clone)]
pub enum Message {
    Components(components::Message),
}

impl Bar {
    pub const BAR_TOP_SIZE: u32 = 45;
    pub const BAR_LEFT_SIZE: u32 = 50;
    pub const BAR_FILLER_SIZE: u32 = 10;
    pub const BAR_CORNER_SIZE: u32 = 15;

    pub fn new() -> (Self, Vec<(window::Id, NewLayerShellSettings)>) {
        let mut bar = Self::default();

        let layers = [
            BarWindowKind::LeftBar,
            BarWindowKind::RightBarFiller,
            BarWindowKind::BottomBarFiller,
            BarWindowKind::TopBar,
        ]
        .into_iter()
        .map(|kind| {
            let id = window::Id::unique();
            bar.windows.insert(id, kind);
            (id, settings::settings(kind))
        })
        .collect();

        (bar, layers)
    }

    pub fn update(
        &mut self,
        message: Message,
    ) -> Task<Message> {
        match message {
            Message::Components(message) => self
                .components
                .update(message)
                .map(Message::Components),
        }
    }

    pub fn view(
        &self,
        id: window::Id,
    ) -> Option<Element<'_, Message>> {
        match self.windows.get(&id)? {
            BarWindowKind::TopBar => Some(Self::horizontal(self, false)),
            BarWindowKind::BottomBarFiller => Some(Self::horizontal(self, true)),
            BarWindowKind::LeftBar => Some(Self::vertical(self, false)),
            BarWindowKind::RightBarFiller => Some(Self::vertical(self, true)),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        self.components
            .subscription()
            .map(Message::Components)
    }

    fn horizontal(
        &self,
        bottom: bool,
    ) -> Element<'_, Message> {
        let shape = shape::view(Shape {
            bar_height: if bottom {
                Self::BAR_FILLER_SIZE
            } else {
                Self::BAR_TOP_SIZE
            } as f32,
            corner_size: Self::BAR_CORNER_SIZE as f32,
            bottom,
            color: Colors::get().background.into(),
        });

        if bottom {
            return shape.into();
        }

        let bar_area = container(
            self.components
                .horizontal_content()
                .map(Message::Components),
        )
        .width(Length::Fill)
        .center_y(Self::BAR_TOP_SIZE as f32);

        stack![shape, bar_area].into()
    }

    fn vertical(
        &self,
        right: bool,
    ) -> Element<'_, Message> {
        let (width, content) = if right {
            (Self::BAR_FILLER_SIZE, Space::new().into())
        } else {
            (
                Self::BAR_LEFT_SIZE,
                self.components
                    .vertical_content()
                    .map(Message::Components),
            )
        };

        container(content)
            .width(width as f32)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .style(|_theme| container::Style {
                background: Some(Colors::get().background.into()),
                ..Default::default()
            })
            .into()
    }
}
