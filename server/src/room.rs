use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::mpsc::{Sender, UnboundedSender};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::screen::Screen;
use crate::video::{self, Video};

const EMPTY_ROOM_LIFETIME: Duration = Duration::from_secs(10 * 60);
const CHAT_HISTORY: usize = 100;

const MAX_VOICE_PACKET: usize = 1500;

/// Without the ones that people confuse when they read a code aloud or copy it by hand.
const CODE_CHARACTERS: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

const MAX_REPORTS: usize = 50;

/// The errors that the clients had, from the newest to the oldest.
static REPORTS: Mutex<VecDeque<Value>> = Mutex::new(VecDeque::new());

/// The rooms by their code.
pub type Rooms = Arc<Mutex<HashMap<String, Room>>>;

#[derive(Default)]
pub struct Room {
    name: String,
    members: Vec<Member>,
    chat: VecDeque<Value>,
    pub video: Option<Video>,
    playback: Option<Playback>,
    empty_since: Option<Instant>,
}

#[derive(Serialize)]
struct Member {
    id: u32,
    name: String,
    mic: bool,
    camera: Option<Camera>,
    #[serde(skip)]
    sender: UnboundedSender<String>,
    #[serde(skip)]
    voice: Sender<Bytes>,
}

/// The clients get only the id. The images go through the same relay as a shared screen.
#[derive(Serialize)]
#[serde(transparent)]
struct Camera {
    id: Uuid,
    #[serde(skip)]
    live: Screen,
    #[serde(skip)]
    cancel: CancellationToken,
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

struct Playback {
    playing: bool,
    position: f64,
    at: Instant,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Message {
    Join {
        /// The code of the room, or nothing to create a new one.
        #[serde(default)]
        room: String,
        /// Someone who was already in the room also sends its name, so that it is created again
        /// if the server restarted.
        #[serde(default)]
        room_name: String,
        name: String,
    },
    Chat {
        text: String,
    },
    Playback {
        playing: bool,
        position: f64,
    },
    Youtube {
        url: String,
    },
    Screen {
        on: bool,
    },
    Mic {
        on: bool,
    },
    Camera {
        /// Made by the client, or nothing to turn the camera off.
        id: Option<Uuid>,
    },
    /// Something went wrong in the device of the person.
    Report {
        /// `pc` or `phone`.
        device: String,
        /// Key of panel/i18n.js.
        problem: String,
        detail: String,
    },
}

/// Returns the code of the room and the id of the person, or `None` if there is no such room.
pub fn join(
    rooms: &Rooms,
    code: &str,
    room_name: &str,
    name: &str,
    sender: UnboundedSender<String>,
    voice: Sender<Bytes>,
) -> Option<(String, u32)> {
    let code = if code.is_empty() { new_code() } else { code.to_string() };

    let mut rooms = rooms.lock().unwrap();
    if !rooms.contains_key(&code) && (room_name.is_empty() || !is_code(&code)) {
        return None;
    }
    let room = rooms.entry(code.clone()).or_default();
    room.empty_since = None;

    let id = Uuid::new_v4().as_fields().0;
    let name = shorten(name, 30);
    if room.name.is_empty() {
        room.name = shorten(room_name, 60);
    }

    let _ = sender.send(
        json!({
            "type": "welcome",
            "id": id,
            "room": code,
            "room_name": room.name,
            "chat": room.chat,
            "cameras": true, // servers before 2.1 do not have them
        })
        .to_string(),
    );
    let _ = sender.send(room.video_message());
    if let Some(message) = room.playback_message() {
        let _ = sender.send(message);
    }

    room.members.push(Member { id, name: name.clone(), mic: false, camera: None, sender, voice });
    room.broadcast_members();
    room.add_event("joined", json!({ "name": name }));
    Some((code, id))
}

/// Makes a code like `K7QPM-3XWRA`.
fn new_code() -> String {
    let mut random = Uuid::new_v4().as_u64_pair().1;
    let mut code = String::new();
    for position in 0..10 {
        if position == 5 {
            code.push('-');
        }
        code.push(CODE_CHARACTERS[random as usize % CODE_CHARACTERS.len()] as char);
        random /= CODE_CHARACTERS.len() as u64;
    }
    code
}

fn is_code(text: &str) -> bool {
    text.len() == 11
        && text.bytes().enumerate().all(|(position, character)| {
            if position == 5 { character == b'-' } else { CODE_CHARACTERS.contains(&character) }
        })
}

/// Each room, for the window of the server.
pub fn list(rooms: &Rooms) -> Vec<Value> {
    let rooms = rooms.lock().unwrap();
    rooms
        .iter()
        .map(|(code, room)| json!({ "code": code, "name": room.name, "members": room.members }))
        .collect()
}

pub fn leave(rooms: &Rooms, room_id: &str, member_id: u32) {
    let mut rooms = rooms.lock().unwrap();
    let Some(room) = rooms.get_mut(room_id) else { return };
    let Some(index) = room.members.iter().position(|m| m.id == member_id) else { return };

    let member = room.members.remove(index);
    room.stop_screen(member_id);
    room.broadcast_members();
    room.add_event("left", json!({ "name": member.name }));
    if room.members.is_empty() {
        room.empty_since = Some(Instant::now());
    }
}

/// Hands an audio packet to the others in the room, with the id of the speaker in the first 4 bytes.
pub fn relay_voice(rooms: &Rooms, room_id: &str, member_id: u32, audio: &[u8]) {
    let rooms = rooms.lock().unwrap();
    let Some(room) = rooms.get(room_id) else { return };
    if audio.len() > MAX_VOICE_PACKET {
        return;
    }
    let packet = Bytes::from([&member_id.to_be_bytes(), audio].concat());
    for member in room.members.iter().filter(|m| m.id != member_id) {
        // A full queue means a slow connection: losing a piece is better than falling behind.
        let _ = member.voice.try_send(packet.clone());
    }
}

pub fn handle(rooms: &Rooms, room_id: &str, member_id: u32, message: Message) {
    let mut rooms = rooms.lock().unwrap();
    let Some(room) = rooms.get_mut(room_id) else { return };
    let Some(member) = room.members.iter_mut().find(|m| m.id == member_id) else { return };

    match message {
        Message::Join { .. } => {}

        Message::Chat { text } => {
            let text = shorten(&text, 1000);
            if !text.is_empty() {
                let message = json!({ "type": "chat", "name": member.name, "text": text });
                room.add_chat(message);
            }
        }

        Message::Playback { playing, position } => {
            let (Some(video), Some(playback)) = (&room.video, &mut room.playback) else { return };
            let position = position.max(0.0).min(video.duration.unwrap_or(f64::MAX));
            let event = match (playback.playing, playing) {
                (false, true) => "played",
                (true, false) => "paused",
                _ => "jumped",
            };
            let values = json!({ "name": member.name, "time": format_time(position) });
            *playback = Playback { playing, position, at: Instant::now() };
            room.broadcast_playback();
            room.add_event(event, values);
        }

        Message::Youtube { url } => match video::youtube_id(&url) {
            Some(id) => {
                room.set_video(Video::from_youtube(id));
                room.rewind();
            }
            None => {
                let error = json!({ "type": "error", "text": "not_youtube" });
                let _ = member.sender.send(error.to_string());
            }
        },

        Message::Screen { on } => {
            let name = member.name.clone();
            if on {
                room.set_video(Video::from_screen(member_id, &name));
                room.add_event("screen_started", json!({ "name": name }));
            } else if room.stop_screen(member_id) {
                room.add_event("screen_stopped", json!({ "name": name }));
            }
        }

        Message::Mic { on } => {
            member.mic = on;
            room.broadcast_members();
        }

        Message::Camera { id } => {
            member.camera =
                id.map(|id| Camera { id, live: Screen::new(), cancel: CancellationToken::new() });
            room.broadcast_members();
        }

        Message::Report { device, problem, detail } => {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
            let mut reports = REPORTS.lock().unwrap();
            reports.push_front(json!({
                "time": now.as_millis() as u64,
                "name": member.name,
                "device": shorten(&device, 10),
                "problem": shorten(&problem, 30),
                "detail": shorten(&detail, 300),
            }));
            reports.truncate(MAX_REPORTS);
        }
    }
}

pub fn reports() -> VecDeque<Value> {
    REPORTS.lock().unwrap().clone()
}

pub async fn close_empty_rooms(rooms: Rooms) {
    loop {
        tokio::time::sleep(Duration::from_secs(60)).await;
        rooms.lock().unwrap().retain(|_, room| {
            let expired =
                room.empty_since.is_some_and(|since| since.elapsed() > EMPTY_ROOM_LIFETIME);
            if expired {
                room.remove_video();
            }
            !expired
        });
    }
}

impl Room {
    pub fn set_video(&mut self, video: Video) {
        self.remove_video();
        self.video = Some(video);
        self.broadcast(self.video_message());
    }

    /// Finds the shared screen or the camera with this id.
    pub fn find_live(&self, id: &str) -> Option<(Screen, CancellationToken)> {
        if let Some(video) = self.video.as_ref().filter(|video| video.id == id) {
            return Some((video.live.clone()?, video.cancel.clone()));
        }
        let mut cameras = self.members.iter().filter_map(|member| member.camera.as_ref());
        let camera = cameras.find(|camera| camera.id.to_string() == id)?;
        Some((camera.live.clone(), camera.cancel.clone()))
    }

    /// Returns `false` if the room was not watching the screen of this person.
    fn stop_screen(&mut self, member_id: u32) -> bool {
        if self.video.as_ref().is_none_or(|video| video.screen != Some(member_id)) {
            return false;
        }
        self.remove_video();
        self.broadcast(self.video_message());
        true
    }

    /// Leaves the video ready to play, paused at the start.
    pub fn rewind(&mut self) {
        self.playback = Some(Playback { playing: false, position: 0.0, at: Instant::now() });
        self.broadcast_playback();
    }

    fn remove_video(&mut self) {
        self.playback = None;
        if let Some(video) = self.video.take() {
            video.cancel.cancel();
            tokio::spawn(video::delete_files(video.id));
        }
    }

    pub fn video_message(&self) -> String {
        json!({ "type": "video", "video": self.video }).to_string()
    }

    fn playback_message(&self) -> Option<String> {
        let (video, playback) = (self.video.as_ref()?, self.playback.as_ref()?);
        let elapsed = if playback.playing { playback.at.elapsed().as_secs_f64() } else { 0.0 };
        let position = (playback.position + elapsed).min(video.duration.unwrap_or(f64::MAX));
        Some(
            json!({ "type": "playback", "playing": playback.playing, "position": position })
                .to_string(),
        )
    }

    fn broadcast_playback(&self) {
        if let Some(message) = self.playback_message() {
            self.broadcast(message);
        }
    }

    fn broadcast_members(&self) {
        self.broadcast(json!({ "type": "members", "members": self.members }).to_string());
    }

    /// Each client writes the event in its own language: `text` is a key of client/texts.
    fn add_event(&mut self, text: &str, values: Value) {
        self.add_chat(json!({ "type": "chat", "text": text, "values": values }));
    }

    fn add_chat(&mut self, message: Value) {
        self.broadcast(message.to_string());
        self.chat.push_back(message);
        if self.chat.len() > CHAT_HISTORY {
            self.chat.pop_front();
        }
    }

    pub fn broadcast(&self, message: String) {
        for member in &self.members {
            let _ = member.sender.send(message.clone());
        }
    }
}

pub fn shorten(text: &str, max: usize) -> String {
    text.trim().chars().take(max).collect()
}

fn format_time(seconds: f64) -> String {
    let total = seconds as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
