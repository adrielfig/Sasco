//! The connection with the room, and the upload of videos.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use socket2::SockRef;
use tokio::net::TcpStream;
use tokio::sync::mpsc::{self, Receiver, Sender, UnboundedReceiver, UnboundedSender};
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message as Frame;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_with_config};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::sound::Sound;
use crate::{Event, Events};

/// The server sends a ping every 10 seconds, so a longer silence means a dead connection.
/// Without this, the person would stay in the room with nothing working.
const PATIENCE: Duration = Duration::from_secs(25);
const RECONNECT_DELAY: Duration = Duration::from_secs(2);
const VOICE_QUEUE: usize = 10; // packets; 200 ms
/// Windows would keep several seconds of voice waiting for a slow connection.
const SEND_BUFFER: usize = 8 * 1024;

pub type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Who enters, and where. Without a code, the server creates a room.
pub struct Entry {
    pub server: String,
    pub code: String,
    pub room_name: String,
    pub name: String,
}

/// Closes when dropped.
pub struct Connection {
    messages: UnboundedSender<Value>,
    pub voice: Sender<Vec<u8>>,
}

impl Connection {
    pub fn open(entry: Entry, sound: Sound, events: Events) -> Connection {
        let (messages, outbox) = mpsc::unbounded_channel();
        let (voice, microphone) = mpsc::channel(VOICE_QUEUE);
        thread::spawn(move || run(entry, sound, events, outbox, microphone));
        Connection { messages, voice }
    }

    pub fn send(&self, message: Value) {
        let _ = self.messages.send(message);
    }
}

#[tokio::main(flavor = "current_thread")]
async fn run(
    mut entry: Entry,
    sound: Sound,
    events: Events,
    mut outbox: UnboundedReceiver<Value>,
    mut microphone: Receiver<Vec<u8>>,
) {
    let mut entered = false;
    loop {
        let talk = talk(&mut entry, &mut entered, &sound, &events, &mut outbox, &mut microphone);
        let Err(error) = talk.await else { return }; // the person left
        if !entered {
            return events.send(Event::NotEntered("server_unreachable".into()));
        }
        events.send(Event::Offline(error));
        sleep(RECONNECT_DELAY).await;
    }
}

/// Only ends without an error if there is no reason to connect again.
async fn talk(
    entry: &mut Entry,
    entered: &mut bool,
    sound: &Sound,
    events: &Events,
    outbox: &mut UnboundedReceiver<Value>,
    microphone: &mut Receiver<Vec<u8>>,
) -> Result<()> {
    let socket = connect(&format!("{}/ws", entry.server), SEND_BUFFER).await?;
    let (mut sink, mut stream) = socket.split();
    let join = json!({
        "type": "join", "room": entry.code, "room_name": entry.room_name, "name": entry.name,
    });
    sink.send(Frame::text(join.to_string())).await?;
    while outbox.try_recv().is_ok() {} // orders from before the connection dropped

    let send = async {
        loop {
            let frame = tokio::select! {
                message = outbox.recv() => match message {
                    Some(message) => Frame::text(message.to_string()),
                    None => return anyhow::Ok(()),
                },
                Some(packet) = microphone.recv() => Frame::binary(packet),
            };
            timeout(PATIENCE, sink.send(frame)).await??;
        }
    };
    let receive = async {
        loop {
            let frame = timeout(PATIENCE, stream.next()).await?.context("the server closed")??;
            match frame {
                Frame::Text(text) => {
                    let message: Value = serde_json::from_str(&text)?;
                    if message["type"] == "welcome" {
                        *entered = true;
                        entry.code = message["room"].as_str().unwrap_or_default().into();
                        entry.room_name = message["room_name"].as_str().unwrap_or_default().into();
                    } else if message["type"] == "error" && !*entered {
                        let error = message["text"].as_str().unwrap_or_default();
                        events.send(Event::NotEntered(error.into()));
                        return Ok(());
                    }
                    events.send(Event::Message(message));
                }
                Frame::Binary(packet) if packet.len() > 4 => {
                    let (speaker, audio) = packet.split_at(4);
                    sound.play_voice(u32::from_be_bytes(speaker.try_into()?), audio);
                }
                _ => {}
            }
        }
    };
    tokio::select! {
        result = send => result,
        result = receive => result,
    }
}

/// Opens a WebSocket in the server, whose address begins with `http`.
pub async fn connect(url: &str, send_buffer: usize) -> Result<Socket> {
    let url = url.replacen("http", "ws", 1);
    let (socket, _) = timeout(PATIENCE, connect_async_with_config(url, None, true)).await??;
    let tcp = match socket.get_ref() {
        MaybeTlsStream::Plain(tcp) => tcp,
        MaybeTlsStream::NativeTls(tls) => tls.get_ref().get_ref().get_ref(),
        _ => bail!("unknown kind of connection"),
    };
    SockRef::from(tcp).set_send_buffer_size(send_buffer)?;
    Ok(socket)
}

const MIN_CHUNK: u64 = 256 * 1024;
const MAX_CHUNK: u64 = 5 * 1024 * 1024;
const CHUNK_ATTEMPTS: usize = 5;

pub const MAX_REDIRECTS: u32 = 10;

pub fn upload(server: &str, room: &str, file: PathBuf, events: Events) {
    let url = format!("{server}/api/salas/{room}/video");
    thread::spawn(move || {
        if let Err(error) = send_file(&url, file) {
            events.send(Event::UploadFailed(error));
        }
    });
}

/// Speaks HTTP. After `max_redirects`, it gives the redirect itself as the answer.
pub fn agent(max_redirects: u32) -> ureq::Agent {
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        .max_redirects(max_redirects)
        .max_redirects_will_error(false);
    ureq::Agent::new_with_config(config.build())
}

fn send_file(url: &str, path: PathBuf) -> Result<()> {
    let agent = agent(MAX_REDIRECTS);

    let mut file = File::open(&path)?;
    let size = file.metadata()?.len();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut response =
        agent.post(url).query("nome", name).query("tamanho", size.to_string()).send_empty()?;
    let answer = response.body_mut().read_to_string()?;
    if !response.status().is_success() {
        bail!(answer);
    }
    let url = format!("{url}/{answer}");

    // Cloudflare only hands over a piece once it has all of it. On a slow connection a big
    // piece would leave the progress still until the server gives up.
    let mut chunk_size = MIN_CHUNK;
    let mut start = 0;
    while start < size {
        let mut chunk = Vec::new();
        file.seek(SeekFrom::Start(start))?;
        file.by_ref().take(chunk_size).read_to_end(&mut chunk)?;
        let started = Instant::now();
        if !send_chunk(&agent, &url, start, &chunk)? {
            return Ok(());
        }
        start += chunk.len() as u64;

        let took = started.elapsed().as_secs();
        if took < 2 {
            chunk_size = (chunk_size * 2).min(MAX_CHUNK);
        } else if took >= 5 {
            chunk_size = (chunk_size / 2).max(MIN_CHUNK);
        }
    }
    Ok(())
}

/// Returns `false` if the room no longer wants this file, because someone chose another video.
fn send_chunk(agent: &ureq::Agent, url: &str, start: u64, chunk: &[u8]) -> Result<bool> {
    for _ in 0..CHUNK_ATTEMPTS {
        let status = agent
            .put(url)
            .query("inicio", start.to_string())
            .send(chunk)
            .map(|response| response.status().as_u16());
        match status {
            Ok(200) => return Ok(true),
            Ok(404) => return Ok(false),
            _ => thread::sleep(Duration::from_secs(2)),
        }
    }
    bail!("a piece did not arrive")
}
