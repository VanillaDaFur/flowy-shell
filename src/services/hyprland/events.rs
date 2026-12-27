#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    // Workspace related events, duh
    WorkspaceChanged {
        id: i32,
    },
    WorkspaceDestroyed {
        key: WorkspaceKey,
    },
    WorkspaceMoved {
        id: i32,
        monitor_name: String,
    },
    WorkspaceRenamed {
        id: i32,
        new_name: String,
    },
    WorkspaceCreated,

    // Keyboard
    ActiveLayoutChanged {
        keyboard_name: String,
        layout_name: String,
    },
    // General
    ConfigReloaded,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WorkspaceKey {
    Id(i32),
    Special(String),
}

impl WorkspaceKey {
    fn parse(text: &str) -> Self {
        match text.parse() {
            Ok(id) => Self::Id(id),
            Err(_) => Self::Special(text.to_string()),
        }
    }
}

impl Event {
    pub fn parse(line: &str) -> Option<Event> {
        let (event_name, event_data) = line.split_once(">>")?;

        match event_name {
            "workspacev2" => {
                let [id, _name] = Self::split_data(event_data)?;
                Some(Event::WorkspaceChanged {
                    id: id.parse().ok()?,
                })
            }
            "destroyworkspacev2" => {
                let [key, _name] = Self::split_data(event_data)?;
                Some(Event::WorkspaceDestroyed {
                    key: WorkspaceKey::parse(key),
                })
            }
            "moveworkspacev2" => {
                let [id, _workspace_name, monitor_name] = Self::split_data(event_data)?;
                Some(Event::WorkspaceMoved {
                    id: id.parse().ok()?,
                    monitor_name: monitor_name.to_string(),
                })
            }
            "renameworkspace" => {
                let [id, new_name] = Self::split_data(event_data)?;
                Some(Event::WorkspaceRenamed {
                    id: id.parse().ok()?,
                    new_name: new_name.to_string(),
                })
            }
            "createworkspacev2" => Some(Event::WorkspaceCreated),

            "activelayout" => {
                let [keyboard_name, layout_name] = Self::split_data(event_data)?;
                Some(Event::ActiveLayoutChanged {
                    keyboard_name: keyboard_name.to_owned(),
                    layout_name: layout_name.to_owned(),
                })
            }
            "configreloaded" => Some(Event::ConfigReloaded),
            _ => None,
        }
    }

    fn split_data<const COUNT: usize>(data: &str) -> Option<[&str; COUNT]> {
        let mut fields = [""; COUNT];
        let mut parts = data.splitn(COUNT, ",");

        for field in &mut fields {
            *field = parts.next()?;
        }
        Some(fields)
    }
}
