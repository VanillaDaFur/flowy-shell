use iced::{Color, Element, Subscription, Task, widget::Space, window};
use iced_exwlshell::to_exwlshell_message;

use crate::{
    services,
    shell::bar::{self, Bar},
};

pub struct App {
    bar: Bar,
}

#[to_exwlshell_message]
#[derive(Debug, Clone)]
pub enum Message {
    Bar(bar::Message),
    Services(services::Message),
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let (bar, bar_layers) = Bar::new();

        let tasks = bar_layers
            .into_iter()
            .map(|(id, settings)| Task::done(Message::NewLayerShell { settings, id }));

        (Self { bar }, Task::batch(tasks))
    }

    pub fn namespace() -> String {
        String::from("flowy")
    }

    pub fn update(
        &mut self,
        message: Message,
    ) -> Task<Message> {
        match message {
            Message::Bar(message) => self.bar.update(message).map(Message::Bar),
            Message::Services(message) => {
                services::apply(message);
                Task::none()
            }
            _ => Task::none(),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            self.bar.subscription().map(Message::Bar),
            services::watch().map(Message::Services),
        ])
    }

    pub fn style(
        &self,
        theme: &iced::Theme,
    ) -> iced::theme::Style {
        iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: theme.palette().text,
        }
    }

    pub fn view(
        &self,
        id: window::Id,
    ) -> Element<'_, Message> {
        self.bar
            .view(id)
            .map(|el| el.map(Message::Bar))
            .unwrap_or_else(|| Space::new().into())
    }
}
