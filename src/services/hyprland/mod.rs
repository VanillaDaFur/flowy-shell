mod events;
mod ipc;
mod xkb;

pub mod clients;
pub mod keyboard;
pub mod workspaces;

use iced::Subscription;
pub use keyboard::{Keyboard, Keyboards};
pub use workspaces::{Workspace, WorkspaceLayout, WorkspaceType, Workspaces};

#[derive(Debug, Clone)]
pub enum Message {
    Keyboards(keyboard::Message),
    Workspaces(workspaces::Message),
}

pub fn watch() -> Subscription<Message> {
    Subscription::batch([
        Keyboards::watch().map(Message::Keyboards),
        Workspaces::watch().map(Message::Workspaces),
    ])
}

pub fn apply(message: Message) {
    match message {
        Message::Keyboards(msg) => Keyboards::apply(msg),
        Message::Workspaces(msg) => Workspaces::apply(msg),
    }
}
