pub mod clock;
pub mod info_area;
pub mod layout;
pub mod workspaces;

use iced::{
    Element, Length, Subscription, Task,
    alignment::{Horizontal, Vertical},
    widget::{column, container, row, stack},
};

#[derive(Default)]
pub struct Components {
    clock: clock::Clock,
}

#[derive(Debug, Clone)]
pub enum Message {
    Clock(clock::Message),
    Layout(layout::Message),
    Workspaces(workspaces::Message),
}

impl Components {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Clock(msg) => {
                self.clock.update(msg);
                Task::none()
            }
            Message::Layout(msg) => layout::update(msg).map(Message::Layout),
            Message::Workspaces(msg) => workspaces::update(msg).map(Message::Workspaces),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        self.clock.subscription().map(Message::Clock)
    }

    pub fn horizontal_content(&self) -> Element<'_, Message> {
        let centered_items = row![self.clock.view().map(Message::Clock)];
        let right_items = row![layout::view().map(Message::Layout), info_area::view(),]
            .spacing(3.0)
            .align_y(Vertical::Center);

        let centered_container = container(centered_items)
            .width(Length::Fill)
            .center_x(Length::Fill);
        let right_container = container(right_items)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Right)
            .align_y(Vertical::Center)
            .padding([0.0, 4.0]);

        stack![centered_container, right_container].into()
    }

    pub fn vertical_content(&self) -> Element<'_, Message> {
        let top_items = column![workspaces::view().map(Message::Workspaces)];

        let top_container = container(top_items)
            .height(Length::Fill)
            .width(Length::Fill)
            .center_x(Length::Fill);

        stack![top_container].into()
    }
}
