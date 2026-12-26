use std::sync::{Arc, LazyLock, RwLock};

use iced::{
    Subscription,
    futures::{SinkExt, channel::mpsc::Sender},
};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;

use super::{
    events::Event,
    ipc::{request_json, request_raw, subscribe},
    xkb,
};

static KEYBOARDS: LazyLock<RwLock<Arc<Keyboards>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Keyboards::default())));

#[derive(Debug, Clone)]
pub struct Keyboard {
    pub name: String,
    pub layouts: Vec<String>,
    pub active_layout_index: usize,
    pub active_keymap: String,
    pub main: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Keyboards {
    pub list: Vec<Keyboard>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Snapshot(Vec<Keyboard>),
    LayoutChanged {
        keyboard_name: String,
        layout_name: String,
    },
}

impl Keyboard {
    pub fn layout_code(&self) -> String {
        self.layouts
            .get(self.active_layout_index)
            .map(String::as_str)
            .unwrap_or("??")
            .to_string()
    }
}

impl Keyboards {
    pub fn get() -> Arc<Keyboards> {
        KEYBOARDS.read().unwrap().clone()
    }

    pub fn main(&self) -> Option<&Keyboard> {
        self.list.iter().find(|keyboard| keyboard.main)
    }

    pub async fn switch_next() {
        let _ = request_raw("switchxkblayout all next").await;
    }

    pub fn apply(message: Message) {
        let mut guard = KEYBOARDS.write().unwrap();
        let keyboards = Arc::make_mut(&mut guard);

        match message {
            Message::Snapshot(list) => keyboards.list = list,
            Message::LayoutChanged {
                keyboard_name,
                layout_name,
            } => {
                if let Some(keyboard) = keyboards
                    .list
                    .iter_mut()
                    .find(|keyboard| keyboard.name == keyboard_name)
                {
                    if let Some(index) = keyboard
                        .layouts
                        .iter()
                        .position(|code| xkb::layout_name(code) == Some(layout_name.as_str()))
                    {
                        keyboard.active_layout_index = index;
                    }
                    keyboard.active_keymap = layout_name;
                }
            }
        }
    }

    pub fn watch() -> Subscription<Message> {
        Subscription::run(|| {
            iced::stream::channel(16, async |mut output| {
                let mut events = subscribe();
                Self::send_snapshot(&mut output).await;

                loop {
                    match events.recv().await {
                        Ok(Event::ActiveLayoutChanged {
                            keyboard_name,
                            layout_name,
                        }) => {
                            let _ = output
                                .send(Message::LayoutChanged {
                                    keyboard_name,
                                    layout_name,
                                })
                                .await;
                        }
                        Ok(Event::ConfigReloaded) | Err(RecvError::Lagged(_)) => {
                            Self::send_snapshot(&mut output).await
                        }

                        Ok(_) => {}
                        Err(RecvError::Closed) => break,
                    }
                }
            })
        })
    }

    async fn send_snapshot(output: &mut Sender<Message>) {
        if let Ok(reply) = request_json::<SnapshotReply>("devices").await {
            let list = reply
                .keyboards
                .into_iter()
                .map(Keyboard::from)
                .collect();
            let _ = output.send(Message::Snapshot(list)).await;
        }
    }
}

#[derive(Deserialize)]
struct KeyboardJson {
    name: String,
    layout: String,
    active_layout_index: usize,
    active_keymap: String,
    main: bool,
}

#[derive(Deserialize)]
struct SnapshotReply {
    keyboards: Vec<KeyboardJson>,
}

impl From<KeyboardJson> for Keyboard {
    fn from(raw: KeyboardJson) -> Self {
        Keyboard {
            name: raw.name,
            layouts: raw
                .layout
                .split(",")
                .map(|layout| layout.trim().to_string())
                .collect(),
            active_layout_index: raw.active_layout_index,
            active_keymap: raw.active_keymap,
            main: raw.main,
        }
    }
}
