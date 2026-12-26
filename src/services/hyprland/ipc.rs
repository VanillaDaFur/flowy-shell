use std::{env, io, path::PathBuf, sync::LazyLock, time::Duration};

use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines},
    net::UnixStream,
    sync::broadcast,
};

use super::events::Event;

static EVENTS: LazyLock<broadcast::Sender<Event>> = LazyLock::new(|| {
    let (sender, _) = broadcast::channel(256);
    tokio::spawn(read_loop(sender.clone()));
    sender
});

pub async fn request_raw(command: &str) -> io::Result<String> {
    let mut stream = UnixStream::connect(socket_path(".socket.sock")?).await?;
    stream.write_all(command.as_bytes()).await?;

    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    Ok(response)
}

pub async fn request_json<T: serde::de::DeserializeOwned>(command: &str) -> io::Result<T> {
    let response = request_raw(&format!("j/{command}")).await?;
    Ok(serde_json::from_str(&response)?)
}

pub fn subscribe() -> broadcast::Receiver<Event> {
    EVENTS.subscribe()
}

async fn read_loop(sender: broadcast::Sender<Event>) {
    loop {
        if let Ok(mut lines) = event_stream().await {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(event) = Event::parse(&line) {
                    let _ = sender.send(event);
                }
            }
        }

        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn event_stream() -> io::Result<Lines<BufReader<UnixStream>>> {
    let stream = UnixStream::connect(socket_path(".socket2.sock")?).await?;
    Ok(BufReader::new(stream).lines())
}

fn socket_path(socket_name: &str) -> io::Result<PathBuf> {
    let missing =
        |name: &str| io::Error::new(io::ErrorKind::NotFound, format!("{name} is not set!"));

    let signature = env::var("HYPRLAND_INSTANCE_SIGNATURE")
        .map_err(|_| missing("HYPRLAND_INSTANCE_SIGNATURE"))?;
    let runtime_dir = env::var("XDG_RUNTIME_DIR").map_err(|_| missing("XDG_RUNTIME_DIR"))?;

    Ok(PathBuf::from(runtime_dir)
        .join("hypr")
        .join(signature)
        .join(socket_name))
}
