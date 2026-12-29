use std::sync::{Arc, LazyLock, RwLock};

use iced::{
    Subscription,
    futures::{SinkExt, channel::mpsc::Sender},
};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;

use super::{
    events::{Event, WorkspaceKey},
    ipc::{request_json, request_raw, subscribe},
};

static WORKSPACES: LazyLock<RwLock<Arc<Workspaces>>> =
    LazyLock::new(|| RwLock::new(Arc::new(Workspaces::default())));

#[derive(Debug, Clone)]
pub struct Workspace {
    pub id: Option<i32>,
    pub address: String,
    pub name: String,
    pub monitor: String,
    pub workspace_type: WorkspaceType,
    pub layout: WorkspaceLayout,
    pub is_persistent: bool,
    pub has_fullscreen: bool,
    pub focused: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Workspaces {
    pub workspaces: Vec<Workspace>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum WorkspaceLayout {
    #[default]
    Dwindle,
    Master,
    Scrolling,
    Monocle,
    Custom,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum WorkspaceType {
    Normal,
    Special,
    #[default]
    Unknown,
}

#[derive(Debug, Clone)]
pub enum Message {
    FocusChanged(i32),
    Destroyed(WorkspaceKey),
    Moved(i32, String),
    Renamed(i32, String),
    Rebuild(Vec<Workspace>),
}

impl From<String> for WorkspaceLayout {
    fn from(text: String) -> Self {
        match text.as_str() {
            "dwindle" => Self::Dwindle,
            "master" => Self::Master,
            "scrolling" => Self::Scrolling,
            "monocle" => Self::Monocle,
            _ => Self::Custom,
        }
    }
}

impl From<String> for WorkspaceType {
    fn from(text: String) -> Self {
        match text.as_str() {
            "normal" => Self::Normal,
            "special" => Self::Special,
            _ => Self::Unknown,
        }
    }
}

impl Workspace {
    pub fn is_special(&self) -> bool {
        self.id.is_none()
    }

    fn matches(
        &self,
        key: &WorkspaceKey,
    ) -> bool {
        match key {
            WorkspaceKey::Id(id) => self.id == Some(*id),
            WorkspaceKey::Special(address) => &self.address == address,
        }
    }
}

impl Workspaces {
    pub fn get() -> Arc<Workspaces> {
        WORKSPACES.read().unwrap().clone()
    }

    pub async fn switch_workspace(id: i32) {
        let cmd = format!("dispatch hl.dsp.focus({{ workspace = {} }})", id);
        let _ = request_raw(&cmd).await;
    }

    pub async fn switch_to_special(name: String) {
        let bare_name = name.strip_prefix("special:").unwrap_or(&name);
        let cmd = format!(
            r#"dispatch hl.dsp.workspace.toggle_special("{}")"#,
            bare_name
        );
        let _ = request_raw(&cmd).await;
    }

    pub fn apply(message: Message) {
        let mut guard = WORKSPACES.write().unwrap();
        let workspaces = Arc::make_mut(&mut guard);

        match message {
            Message::FocusChanged(id) => {
                for workspace in &mut workspaces.workspaces {
                    workspace.focused = workspace.id > Some(0) && workspace.id == Some(id);
                }
            }
            Message::Destroyed(key) => {
                if let Some(index) = workspaces
                    .workspaces
                    .iter()
                    .position(|workspace| workspace.matches(&key))
                {
                    workspaces.workspaces.remove(index);
                }
            }
            Message::Moved(id, monitor_name) => {
                if let Some(workspace) = workspaces
                    .workspaces
                    .iter_mut()
                    .find(|workspace| workspace.id == Some(id))
                {
                    workspace.monitor = monitor_name;
                }
            }
            Message::Renamed(id, new_name) => {
                if let Some(workspace) = workspaces
                    .workspaces
                    .iter_mut()
                    .find(|workspace| workspace.id == Some(id))
                {
                    workspace.name = new_name;
                }
            }
            Message::Rebuild(workspace_list) => workspaces.workspaces = workspace_list,
        }
    }

    pub fn watch() -> Subscription<Message> {
        Subscription::run(|| {
            iced::stream::channel(16, async |mut output| {
                let mut events = subscribe();
                Self::send_snapshot(&mut output).await;

                loop {
                    match events.recv().await {
                        Ok(Event::WorkspaceChanged { id }) => {
                            let _ = output.send(Message::FocusChanged(id)).await;
                        }
                        Ok(Event::WorkspaceDestroyed { key }) => {
                            let _ = output.send(Message::Destroyed(key)).await;
                        }
                        Ok(Event::WorkspaceMoved { id, monitor_name }) => {
                            let _ = output
                                .send(Message::Moved(id, monitor_name))
                                .await;
                        }
                        Ok(Event::WorkspaceRenamed { id, new_name }) => {
                            let _ = output.send(Message::Renamed(id, new_name)).await;
                        }
                        Ok(Event::ConfigReloaded)
                        | Ok(Event::WorkspaceCreated)
                        | Err(RecvError::Lagged(_)) => Self::send_snapshot(&mut output).await,
                        Ok(_) => {}
                        Err(RecvError::Closed) => break,
                    }
                }
            })
        })
    }

    async fn send_snapshot(output: &mut Sender<Message>) {
        let (workspace_list, active_workspace) = tokio::join!(
            request_json::<Vec<WorkspaceJson>>("workspaces"),
            request_json::<WorkspaceJson>("activeworkspace")
        );

        let workspace_list = match workspace_list {
            Ok(list) => list,
            Err(error) => {
                eprintln!("workspaces snapshot failed: {error}");
                return;
            }
        };
        let active_id: i32 = match active_workspace {
            Ok(active) => active.id.unwrap_or(-1),
            Err(_) => -1,
        };

        let mut list: Vec<Workspace> = workspace_list
            .into_iter()
            .map(|raw| {
                let mut workspace = Workspace::from(raw);
                workspace.focused = workspace
                    .id
                    .is_some_and(|id| id > 0 && id == active_id);
                workspace
            })
            .collect();
        list.sort_by_key(|workspace| workspace.id);
        let _ = output.send(Message::Rebuild(list)).await;
    }
}

#[derive(Deserialize)]
struct WorkspaceJson {
    id: Option<i32>,
    address: String,
    #[serde(rename = "type")]
    workspace_type: String,
    name: String,
    monitor: String,
    #[serde(rename = "tiledLayout", alias = "layout")]
    layout: String,
    hasfullscreen: bool,
    ispersistent: bool,
}

impl From<WorkspaceJson> for Workspace {
    fn from(raw: WorkspaceJson) -> Self {
        Workspace {
            id: raw.id,
            address: raw.address,
            name: raw.name,
            monitor: raw.monitor,
            workspace_type: raw.workspace_type.into(),
            layout: raw.layout.into(),
            has_fullscreen: raw.hasfullscreen,
            is_persistent: raw.ispersistent,
            focused: false,
        }
    }
}
