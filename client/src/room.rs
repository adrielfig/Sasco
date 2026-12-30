//! What happens in the room: people, chat, voice and the video, which everyone watches together.

use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Map, Value, json};
use windows::Win32::Foundation::{HANDLE, HWND, POINT};
use windows::Win32::Media::Audio::{eCapture, eRender};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Controls::*;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, w};

use crate::big_play;
use crate::camera::Camera;
use crate::connection::{self, Connection, Entry};
use crate::controls::*;
use crate::devices::{Device, list_cameras, list_sound};
use crate::microphone::{self, Microphone};
use crate::player::Player;
use crate::settings::{self, BUILT_IN_SERVER, Settings};
use crate::share::{self, Share};
use crate::sound::Sound;
use crate::texts::{t, t_with};
use crate::update::{self, Update};
use crate::watch::Watch;
use crate::window::{INPUT, OUTPUT, Ui, create_camera_area};
use crate::youtube::{self, Youtube};
use crate::{Event, Events};

/// The slider of the video moves in steps of a tenth of a second.
const SEEK_STEPS: f64 = 10.0;
const TICKS_PER_SECOND: u32 = 5;
const REOPEN_INTERVAL: Duration = Duration::from_secs(10);
const MAX_LOADING: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Message {
    Welcome {
        id: u32,
        room: String,
        room_name: String,
        chat: Vec<Chat>,
        /// Servers before 2.1 do not have cameras.
        #[serde(default)]
        cameras: bool,
    },
    Members {
        members: Vec<Member>,
    },
    Video {
        video: Option<Video>,
    },
    Playback {
        playing: bool,
        position: f64,
    },
    Chat(Chat),
    Error {
        text: String,
    },
}

/// Without a name, it is an event of the room, which comes as the key of a text.
#[derive(Deserialize)]
struct Chat {
    name: Option<String>,
    text: String,
    #[serde(default)]
    values: Map<String, Value>,
}

#[derive(Deserialize)]
struct Member {
    id: u32,
    name: String,
    mic: bool,
    /// The id of the images, while the camera is on.
    camera: Option<String>,
}

#[derive(Deserialize)]
struct Video {
    id: String,
    title: String,
    status: String,
    step: String,
    progress: u8,
    duration: Option<f64>,
    youtube: Option<String>,
    /// Who is sharing the screen.
    screen: Option<u32>,
    error: Option<String>,
}

struct Playback {
    playing: bool,
    position: f64,
    at: Instant,
}

enum Media {
    None,
    File { player: Player, ready: bool },
    Youtube(Youtube),
    Screen { _watch: Watch, shown: bool },
}

/// A person in the list. Each row is kept while the person is in the room, so that a volume being
/// dragged is not let go.
pub struct Row {
    id: u32,
    name: String,
    pub label: HWND,
    pub volume: Option<HWND>,
    pub camera: Option<ShownCamera>,
}

pub struct ShownCamera {
    id: String,
    pub area: HWND,
    /// My own camera shows itself.
    _watch: Option<Watch>,
}

impl Drop for ShownCamera {
    fn drop(&mut self) {
        let _ = unsafe { DestroyWindow(self.area) };
    }
}

/// What the middle of the window shows.
#[derive(Default)]
pub struct View {
    pub picker: bool,
    pub can_go_back: bool,
    pub can_change: bool,
    pub progress: bool,
    pub sharing: bool,
    pub video: bool,
    pub youtube: bool,
    pub screen: bool,
    pub note: bool,
    pub controls: bool,
    /// A screen has no progress to show.
    pub live: bool,
}

pub struct App {
    pub window: HWND,
    pub ui: Ui,
    pub settings: Settings,
    events: Events,
    queue: Receiver<Event>,
    sound: Sound,
    ticks: u32,
    copied_at: Option<Instant>,

    connection: Option<Connection>,
    server: String,
    code: String,
    my_id: u32,
    entered: bool,
    offline: Option<anyhow::Error>,

    members: Vec<Member>,
    pub rows: Vec<Row>,
    microphone: Option<Microphone>,
    camera: Option<Camera>,
    pub cameras_allowed: bool,
    pub devices_open: bool,
    /// What the choices of output, microphone and camera list, after the default one.
    devices: [Vec<Device>; 3],
    pub update: Option<Update>,

    /// The video of the room.
    video: Option<Video>,
    /// The id of the video in `media`.
    loaded: String,
    media: Media,
    share: Option<Share>,
    playback: Playback,
    /// Choosing another video while there is one.
    picking: bool,
    reopened_at: Option<Instant>,
    loading_since: Option<Instant>,
    dragging: bool,

    /// Where the window was before the full screen.
    pub full: Option<WINDOWPLACEMENT>,
    pub chat_open: bool,
    pub unread: usize,
    pub mouse: POINT,
    pub mouse_moved: Instant,
}

impl App {
    pub fn new(
        window: HWND,
        ui: Ui,
        settings: Settings,
        events: Events,
        queue: Receiver<Event>,
    ) -> App {
        set_text(ui.name, &settings.name);
        set_text(ui.server, BUILT_IN_SERVER.unwrap_or(&settings.server));
        set_slider(ui.volume, settings.volume * VOLUME_STEPS);
        let sound = Sound::start();
        sound.set_screen_volume(settings.volume);
        sound.set_output(&settings.output);
        App {
            window,
            ui,
            settings,
            events,
            queue,
            sound,
            ticks: 0,
            copied_at: None,
            connection: None,
            server: String::new(),
            code: String::new(),
            my_id: 0,
            entered: false,
            offline: None,
            members: Vec::new(),
            rows: Vec::new(),
            microphone: None,
            camera: None,
            cameras_allowed: false,
            devices_open: false,
            devices: Default::default(),
            update: None,
            video: None,
            loaded: String::new(),
            media: Media::None,
            share: None,
            playback: Playback { playing: false, position: 0.0, at: Instant::now() },
            picking: false,
            reopened_at: None,
            loading_since: None,
            dragging: false,
            full: None,
            chat_open: false,
            unread: 0,
            mouse: POINT::default(),
            mouse_moved: Instant::now(),
        }
    }

    pub fn in_room(&self) -> bool {
        self.entered
    }

    pub fn connecting(&self) -> bool {
        self.connection.is_some() && !self.entered
    }

    pub fn take_events(&mut self) {
        while let Ok(event) = self.queue.try_recv() {
            self.take_event(event);
        }
    }

    pub fn tick(&mut self) {
        self.take_events(); // those that came while the app was busy
        if !self.entered {
            return;
        }
        self.ticks += 1;
        if self.ticks.is_multiple_of(TICKS_PER_SECOND) {
            self.sync(false);
            self.watch_loading();
        }
        self.show_progress();
        self.watch_mouse();
        self.take_keys_from_youtube();
        if self.copied_at.is_some_and(|at| at.elapsed().as_secs() >= 2) {
            self.copied_at = None;
            set_text(self.ui.copy_code, t("copy_code"));
            self.arrange();
        }
    }

    /// A click in the player of YouTube, which is of another process, takes the keyboard there.
    fn take_keys_from_youtube(&self) {
        unsafe {
            let in_front = GetForegroundWindow() == self.window;
            if in_front && self.view().youtube && GetFocus().is_invalid() {
                let _ = SetFocus(Some(self.window));
            }
        }
    }

    fn take_event(&mut self, event: Event) {
        if let Event::NewVersion(update) = event {
            self.update = Some(update);
            return self.arrange();
        }
        // The other threads may still speak a little after the person leaves.
        if self.connection.is_none() {
            return;
        }
        match event {
            Event::NotEntered(error) => {
                self.leave();
                self.show_entry_error(t(&error));
            }
            Event::Offline(error) => {
                // The first reason is the one that counts; the others are of the attempts to return.
                self.offline.get_or_insert(error);
                self.show_title();
            }
            Event::Message(message) => {
                if let Ok(message) = serde_json::from_value(message) {
                    self.take_message(message);
                }
            }
            Event::PlayerReady => {
                if let Media::File { ready, .. } = &mut self.media {
                    *ready = true;
                }
                self.sync(true);
            }
            Event::PlayerFailed(error) => {
                self.report("video_failed", error);
                self.recover_player();
            }
            Event::Youtube(state) => self.take_youtube_state(state),
            Event::UploadFailed(error) => {
                let text = error.to_string();
                if ["empty_file", "file_too_large", "room_not_found"].contains(&&*text) {
                    return self.show_picker(&text);
                }
                self.report("upload_failed", error);
                self.show_picker("upload_failed");
            }
            Event::MicrophoneFailed(error) => {
                self.set_microphone(None);
                self.fail_microphone(error);
            }
            Event::CameraFailed(error) => {
                self.set_camera(None);
                self.fail_camera(error);
            }
            Event::ScreenChosen(item) => {
                self.share = Some(Share::new(item));
                self.send(json!({ "type": "screen", "on": true }));
            }
            Event::ShareEnded => self.stop_sharing(),
            Event::ShareFailed(error) => {
                self.report("capture_failed", error);
                if self.share.is_some() {
                    self.stop_sharing();
                    self.set_video(None);
                }
                self.show_picker("capture_failed");
            }
            Event::ScreenShown => {
                if let Media::Screen { shown, .. } = &mut self.media {
                    *shown = true;
                }
                self.arrange();
            }
            Event::NewVersion(_) => {}
        }
    }

    fn take_message(&mut self, message: Message) {
        match message {
            Message::Welcome { id, room, room_name, chat, cameras } => {
                self.cameras_allowed = cameras;
                self.my_id = id;
                self.entered = true;
                if let Some(error) = self.offline.take() {
                    self.report("connection_lost", error);
                }
                set_text(self.ui.room_code, &room);
                self.code = room;
                let _ = unsafe {
                    SetWindowTextW(self.window, &HSTRING::from(format!("{room_name} · Sasco")))
                };
                set_text(self.ui.chat, "");
                for line in &chat {
                    self.add_chat(line);
                }
                if self.microphone.is_some() {
                    self.send(json!({ "type": "mic", "on": true }));
                }
                if let Some(camera) = &self.camera {
                    self.send(json!({ "type": "camera", "id": camera.id }));
                }
                self.show_title();
                self.arrange();
            }
            Message::Members { members } => {
                self.members = members;
                let ids: Vec<u32> = self.members.iter().map(|member| member.id).collect();
                self.sound.keep_voices(&ids);
                self.show_members();
            }
            Message::Video { video } => self.set_video(video),
            Message::Playback { playing, position } => {
                self.playback = Playback { playing, position, at: Instant::now() };
                self.sync(true);
            }
            Message::Chat(line) => {
                if line.name.is_some() && self.full.is_some() && !self.chat_open {
                    self.unread += 1;
                    self.arrange();
                }
                self.add_chat(&line);
            }
            Message::Error { text } => self.show_picker(&text),
        }
    }

    fn send(&self, message: Value) {
        if let Some(connection) = &self.connection
            && self.offline.is_none()
        {
            connection.send(message);
        }
    }

    // Entering and leaving

    pub fn enter(&mut self, create: bool) {
        if self.connection.is_some() {
            return;
        }
        let letters: String =
            text(self.ui.code).chars().filter(char::is_ascii_alphanumeric).collect();
        if !create && letters.len() != 10 {
            return self.show_entry_error(t("missing_code"));
        }
        let Some(server) = complete_address(&text(self.ui.server)) else {
            return self.show_entry_error(t("missing_server"));
        };
        self.settings.name = text(self.ui.name).trim().to_string();
        self.settings.server = text(self.ui.server).trim().to_string();
        settings::save(&self.settings);

        let name = match self.settings.name.as_str() {
            "" => t("guest").to_string(),
            name => name.to_string(),
        };
        let room_name = match text(self.ui.room_name).trim() {
            _ if !create => String::new(),
            "" => t_with("room_of", &[("name", &name)]),
            room_name => room_name.to_string(),
        };
        let code = match letters.split_at_checked(5) {
            Some((start, end)) if !create => format!("{start}-{end}").to_uppercase(),
            _ => String::new(),
        };
        self.server = server.clone();
        let entry = Entry { server, code, room_name, name };
        self.connection = Some(Connection::open(entry, self.sound.clone(), self.events.clone()));
        self.show_entry_error(t("connecting"));
    }

    fn show_entry_error(&mut self, error: &str) {
        set_text(self.ui.entry_error, error);
        self.arrange();
    }

    pub fn leave(&mut self) {
        if self.full.is_some() {
            self.toggle_full_screen();
        }
        self.connection = None;
        self.entered = false;
        self.offline = None;
        self.microphone = None;
        self.camera = None;
        self.devices_open = false;
        self.share = None;
        self.media = Media::None;
        self.loaded.clear();
        self.video = None;
        self.picking = false;
        self.chat_open = false;
        self.unread = 0;
        self.members.clear();
        self.sound.keep_voices(&[]);
        self.show_members();
        self.show_microphone();
        self.show_camera();
        self.show_device_error("");
        set_text(self.ui.picker_error, "");
        set_text(self.ui.chat_text, "");
        set_text(self.window, "Sasco");
        self.show_entry_error("");
    }

    pub fn install_update(&mut self) {
        let Some(update) = &self.update else { return };
        match update.install() {
            Ok(()) => self.order_window(SC_CLOSE),
            // The folder may not let its files be changed. Then the person downloads it.
            Err(_) => unsafe {
                let page = HSTRING::from(update::LATEST);
                ShellExecuteW(None, w!("open"), &page, None, None, SW_SHOWNORMAL);
            },
        }
    }

    pub fn copy_code(&mut self) {
        if copy(self.window, &self.code).is_ok() {
            self.copied_at = Some(Instant::now());
            set_text(self.ui.copy_code, t("copied"));
            self.arrange();
        }
    }

    // People and voice

    fn show_members(&mut self) {
        let members = &self.members;
        self.rows.retain(|row| {
            let here = members.iter().any(|member| member.id == row.id);
            if !here {
                for control in [Some(row.label), row.volume].into_iter().flatten() {
                    let _ = unsafe { DestroyWindow(control) };
                }
            }
            here
        });
        for member in &self.members {
            if !self.rows.iter().any(|row| row.id == member.id) {
                self.rows.push(self.create_row(member));
            }
            let row = self.rows.iter().find(|row| row.id == member.id).unwrap();
            let name = if member.id == self.my_id {
                t_with("you", &[("name", &member.name)])
            } else {
                member.name.clone()
            };
            set_label_color(row.label, if member.mic { LAMP } else { TEXT });
            let state = if member.mic { format!(" · {}", t("mic_is_on")) } else { String::new() };
            set_text(row.label, &(name + &state));
        }
        self.show_cameras();
        self.arrange();
    }

    fn show_cameras(&mut self) {
        for index in 0..self.rows.len() {
            let row = &self.rows[index];
            let member = self.members.iter().find(|member| member.id == row.id);
            let camera = member.and_then(|member| member.camera.clone());
            if row.camera.as_ref().map(|shown| &shown.id) != camera.as_ref() {
                let shown = camera.map(|id| self.open_camera_area(id));
                self.rows[index].camera = shown;
            }
        }
    }

    fn open_camera_area(&self, id: String) -> ShownCamera {
        let area = create_camera_area(self.window);
        let mine = self.camera.as_ref().filter(|camera| camera.id == id);
        let watch = match mine {
            Some(camera) => {
                camera.show_in(area);
                None
            }
            None => Some(Watch::open_camera(self.images_url(&id, "assistir"), area)),
        };
        ShownCamera { id, area, _watch: watch }
    }

    fn create_row(&self, member: &Member) -> Row {
        let name = label(self.window, TEXT);
        let font = send(self.ui.chat_text, WM_GETFONT, 0, 0);
        send(name, WM_SETFONT, font as usize, 0);
        let volume = (member.id != self.my_id).then(|| {
            let saved = self.settings.voices.get(&member.name).copied().unwrap_or(1.0);
            self.sound.set_voice_volume(member.id, saved);
            let volume = volume_slider(self.window, 0);
            set_text(volume, &t_with("voice_volume", &[("name", &member.name)]));
            set_slider(volume, saved * VOLUME_STEPS);
            volume
        });
        Row { id: member.id, name: member.name.clone(), label: name, volume, camera: None }
    }

    pub fn toggle_microphone(&mut self) {
        self.show_device_error("");
        if self.microphone.is_some() {
            return self.set_microphone(None);
        }
        let Some(connection) = &self.connection else { return };
        let (input, output) = (self.settings.input.clone(), self.settings.output.clone());
        match microphone::start(input, output, connection.voice.clone(), self.events.clone()) {
            Ok(microphone) => self.set_microphone(Some(microphone)),
            Err(error) => self.fail_microphone(error),
        }
    }

    fn fail_microphone(&mut self, error: anyhow::Error) {
        self.report("mic_failed", error);
        self.show_device_error("mic_failed");
    }

    fn set_microphone(&mut self, microphone: Option<Microphone>) {
        self.microphone = microphone;
        self.send(json!({ "type": "mic", "on": self.microphone.is_some() }));
        self.show_microphone();
    }

    fn show_microphone(&self) {
        let on = self.microphone.is_some();
        set_text(self.ui.microphone, t(if on { "turn_mic_off" } else { "turn_mic_on" }));
        set_look(self.ui.microphone, if on { Look::Primary } else { Look::Normal });
    }

    pub fn toggle_camera(&mut self) {
        self.show_device_error("");
        if self.camera.is_some() {
            return self.set_camera(None);
        }
        let device = self.settings.camera.clone();
        let url = |id: &str| self.images_url(id, "enviar");
        match Camera::open(device, url, self.events.clone()) {
            Ok(camera) => self.set_camera(Some(camera)),
            Err(error) => self.fail_camera(error),
        }
    }

    fn fail_camera(&mut self, error: anyhow::Error) {
        self.report("camera_failed", error);
        self.show_device_error("camera_failed");
    }

    fn set_camera(&mut self, camera: Option<Camera>) {
        self.camera = camera;
        let id = self.camera.as_ref().map(|camera| &camera.id);
        self.send(json!({ "type": "camera", "id": id }));
        self.show_camera();
    }

    fn show_camera(&self) {
        let on = self.camera.is_some();
        set_text(self.ui.camera, t(if on { "turn_camera_off" } else { "turn_camera_on" }));
        set_look(self.ui.camera, if on { Look::Primary } else { Look::Normal });
    }

    fn show_device_error(&mut self, key: &str) {
        set_text(self.ui.device_error, t(key));
        self.arrange();
    }

    /// Shows or hides the choices of output, microphone and camera.
    pub fn toggle_devices(&mut self) {
        self.devices_open = !self.devices_open;
        if self.devices_open {
            self.devices = [list_sound(eRender), list_sound(eCapture), list_cameras()]
                .map(Result::unwrap_or_default);
            let (ui, settings) = (&self.ui, &self.settings);
            let choices = [
                (ui.output, &settings.output),
                (ui.input, &settings.input),
                (ui.camera_device, &settings.camera),
            ];
            for ((choice, chosen), devices) in choices.into_iter().zip(&self.devices) {
                send(choice, CB_RESETCONTENT, 0, 0);
                let names = devices.iter().map(|device| device.name.as_str());
                for name in [t("system_default")].into_iter().chain(names) {
                    send(choice, CB_ADDSTRING, 0, HSTRING::from(name).as_ptr() as isize);
                }
                let place = devices.iter().position(|device| device.id == *chosen);
                send(choice, CB_SETCURSEL, place.map_or(0, |place| place + 1), 0);
            }
        }
        self.arrange();
    }

    /// `choice` is the control in which the person chose. What is in use changes at once.
    pub fn choose_device(&mut self, choice: u16) {
        let (control, devices) = match choice {
            OUTPUT => (self.ui.output, &self.devices[0]),
            INPUT => (self.ui.input, &self.devices[1]),
            _ => (self.ui.camera_device, &self.devices[2]),
        };
        let index = send(control, CB_GETCURSEL, 0, 0) as usize;
        let device = index.checked_sub(1).and_then(|index| devices.get(index));
        let id = device.map_or(String::new(), |device| device.id.clone());
        match choice {
            OUTPUT => {
                self.sound.set_output(&id);
                self.settings.output = id;
                if matches!(self.media, Media::File { .. }) {
                    self.load_media();
                }
            }
            INPUT => self.settings.input = id,
            _ => self.settings.camera = id,
        }
        settings::save(&self.settings);

        if choice == OUTPUT || choice == INPUT {
            if self.microphone.take().is_some() {
                self.toggle_microphone();
            }
        } else if self.camera.take().is_some() {
            self.toggle_camera();
        }
    }

    // Chat

    pub fn send_chat(&mut self) {
        let message = text(self.ui.chat_text);
        // Without a connection, the message stays in the field to be sent later.
        if !message.trim().is_empty() && self.offline.is_none() {
            self.send(json!({ "type": "chat", "text": message }));
            set_text(self.ui.chat_text, "");
        }
    }

    fn add_chat(&self, line: &Chat) {
        match &line.name {
            Some(name) => add_chat_line(self.ui.chat, name, &line.text),
            None => {
                let values: Vec<(&str, &str)> = line
                    .values
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str().unwrap_or_default()))
                    .collect();
                add_chat_line(self.ui.chat, "", &t_with(&line.text, &values));
            }
        }
    }

    // Choosing the video

    pub fn view(&self) -> View {
        let status = self.video.as_ref().map_or("", |video| &video.status);
        let ready = status == "ready";
        if !self.entered {
            return View::default();
        }
        let mine = ready && self.video.as_ref().and_then(|video| video.screen) == Some(self.my_id);
        let picker = self.picking || !(ready || status == "processing");
        let screen_shown = matches!(self.media, Media::Screen { shown: true, .. });
        let watching_screen = matches!(self.media, Media::Screen { .. });
        View {
            picker,
            can_go_back: self.picking,
            can_change: ready && !self.picking,
            progress: !picker && status == "processing",
            sharing: !picker && mine,
            video: !picker && matches!(self.media, Media::File { .. }),
            youtube: !picker && matches!(self.media, Media::Youtube(_)),
            screen: !picker && screen_shown,
            note: !picker && watching_screen && !screen_shown,
            controls: ready && !mine,
            live: watching_screen,
        }
    }

    fn set_video(&mut self, video: Option<Video>) {
        let id = |video: &Option<Video>| video.as_ref().map(|video| video.id.clone());
        if id(&video) != id(&self.video) {
            self.picking = false;
            set_text(self.ui.picker_error, "");
        }
        self.video = video;
        let ready = self.video.as_ref().filter(|video| video.status == "ready");
        let ready = ready.map_or(String::new(), |video| video.id.clone());
        if ready != self.loaded {
            self.loaded = ready;
            self.load_media();
        }
        if let Some(video) = &self.video {
            if let Some(error) = &video.error {
                set_text(self.ui.picker_error, t(error));
            }
            set_text(self.ui.step, &format!("{}: {}%", t(&video.step), video.progress));
            send(self.ui.progress, PBM_SETPOS, video.progress as usize, 0);
        }
        self.show_title();
        self.arrange();
    }

    fn load_media(&mut self) {
        self.media = Media::None;
        let video = self.video.as_ref().filter(|_| !self.loaded.is_empty());
        let screen = video.and_then(|video| video.screen);
        if screen != Some(self.my_id) {
            self.share = None;
        }
        let Some(video) = video else { return };
        let (id, volume, events) = (&video.id, self.settings.volume, self.events.clone());

        if screen == Some(self.my_id) {
            let url = self.images_url(id, "enviar");
            match &self.share {
                Some(share) => share.send(url, events),
                None => self.stop_sharing(),
            }
        } else if screen.is_some() {
            let url = self.images_url(id, "assistir");
            let watch = Watch::open_screen(url, self.ui.screen_stage, self.sound.clone(), events);
            set_text(self.ui.note, &t_with("connecting_screen", &[("name", &video.title)]));
            self.media = Media::Screen { _watch: watch, shown: false };
        } else if let Some(youtube) = &video.youtube {
            match Youtube::open(youtube, self.ui.youtube_stage, volume, events) {
                Ok(player) => self.media = Media::Youtube(player),
                Err(error) => {
                    self.report("youtube_failed", error);
                    self.show_picker("no_webview");
                }
            }
        } else {
            let url = format!("{}/media/{id}/video.mp4", self.server);
            let output = &self.settings.output;
            match Player::open(&url, self.ui.video_stage, volume, output, events) {
                Ok(player) => self.media = Media::File { player, ready: false },
                Err(error) => {
                    self.report("video_failed", error);
                    self.show_picker("video_failed");
                }
            }
        }
    }

    /// Of a screen or a camera.
    fn images_url(&self, id: &str, action: &str) -> String {
        format!("{}/api/salas/{}/tela/{id}/{action}", self.server, self.code)
    }

    /// Shows the error in the window of the server. `problem` is a key of server/panel/i18n.js.
    fn report(&self, problem: &str, detail: impl std::fmt::Display) {
        let detail = format!("{detail:#}");
        self.send(json!({
            "type": "report", "device": "pc", "problem": problem, "detail": detail,
        }));
    }

    /// The internet may drop in the middle of the film. A film that keeps failing is broken.
    fn recover_player(&mut self) {
        let played = matches!(self.media, Media::File { ready: true, .. });
        let just_reopened = self.reopened_at.is_some_and(|at| at.elapsed() < REOPEN_INTERVAL);
        if played && !just_reopened {
            self.reopened_at = Some(Instant::now());
            self.load_media();
        } else {
            self.show_picker("video_failed");
        }
    }

    /// A connection that dies in silence leaves the player waiting forever, without any error.
    fn watch_loading(&mut self) {
        let playing = self.is_playing();
        let loading = match &self.media {
            // A player that has not played yet says that it loads for as long as the room is paused.
            Media::File { player, ready } => !ready || (playing && player.is_loading()),
            _ => false,
        };
        if !loading {
            self.loading_since = None;
        } else if self.loading_since.get_or_insert_with(Instant::now).elapsed() > MAX_LOADING {
            self.loading_since = None;
            self.report("video_stuck", format!("at {:.0} s", self.expected_time()));
            self.load_media();
        }
    }

    pub fn resize_media(&self) {
        match &self.media {
            Media::File { player, .. } => player.resize(),
            Media::Youtube(youtube) => youtube.resize(),
            _ => {}
        }
    }

    fn show_title(&self) {
        let title = match &self.video {
            _ if self.offline.is_some() => t("offline").to_string(),
            Some(video) if video.screen.is_some() => t_with("screen_of", &[("name", &video.title)]),
            Some(video) if video.youtube.is_some() => match &self.media {
                Media::Youtube(player) if !player.state.title.is_empty() => {
                    player.state.title.clone()
                }
                _ => t("youtube_video").to_string(),
            },
            Some(video) => video.title.clone(),
            None => String::new(),
        };
        set_label_color(self.ui.video_title, if self.offline.is_some() { LAMP } else { QUIET });
        set_text(self.ui.video_title, &title);
    }

    /// Goes to where the video is chosen, to show an error there.
    fn show_picker(&mut self, error: &str) {
        set_text(self.ui.picker_error, t(error));
        self.set_picking(self.video.is_some());
    }

    pub fn set_picking(&mut self, picking: bool) {
        self.picking = picking;
        self.arrange();
    }

    pub fn use_link(&mut self) {
        set_text(self.ui.picker_error, "");
        self.send(json!({ "type": "youtube", "url": text(self.ui.youtube_url) }));
        set_text(self.ui.youtube_url, "");
    }

    pub fn upload(&mut self, file: std::path::PathBuf) {
        set_text(self.ui.picker_error, "");
        connection::upload(&self.server, &self.code, file, self.events.clone());
    }

    pub fn choose_screen(&mut self) {
        set_text(self.ui.picker_error, "");
        share::choose(self.window, self.events.clone());
    }

    pub fn stop_sharing(&mut self) {
        self.send(json!({ "type": "screen", "on": false }));
    }

    // Playing together

    /// YouTube may take a while to tell the duration. Until then, the video has no end.
    fn duration(&self) -> f64 {
        match (&self.media, self.video.as_ref().and_then(|video| video.duration)) {
            (_, Some(duration)) => duration,
            (Media::Youtube(player), _) if player.state.duration > 0.0 => player.state.duration,
            _ => f64::INFINITY,
        }
    }

    fn expected_time(&self) -> f64 {
        let Playback { playing, position, at } = self.playback;
        let elapsed = if playing { at.elapsed().as_secs_f64() } else { 0.0 };
        (position + elapsed).min(self.duration())
    }

    fn is_playing(&self) -> bool {
        self.playback.playing && self.expected_time() < self.duration()
    }

    /// The server says where the film is and each client catches up. Small differences go away
    /// with a slight change of speed, without a jump in the picture.
    fn sync(&self, ordered: bool) {
        let media = &self.media;
        let Some(state) = media.state() else { return };
        let time = self.expected_time();
        let behind = time - state.time;

        if !self.is_playing() {
            if !state.paused {
                media.pause();
            }
            let tolerance = if ordered { 0.1 } else { 0.5 };
            if behind.abs() > tolerance && (ordered || !state.loading) {
                media.jump(time);
            }
            return;
        }
        // Jumping again while it loads would restart the loading forever.
        if behind.abs() > 1.5 && (ordered || !state.loading) {
            media.jump(time);
        }
        let speed = if behind.abs() > 0.1 { 1.0 + (behind / 5.0).clamp(-0.1, 0.1) } else { 1.0 };
        media.set_speed(speed);
        // Playing a video that has just ended would go back to the start.
        if state.paused && time < self.duration() - 0.5 {
            media.play();
        }
    }

    fn take_youtube_state(&mut self, state: youtube::State) {
        let Media::Youtube(player) = &mut self.media else { return };
        let wanted = self.video.as_ref().and_then(|video| video.youtube.as_ref());
        if wanted != Some(&state.id) {
            return;
        }
        let new_title = player.state.title != state.title;
        let (by_user, playing, loading) = (state.by_user, state.playing, state.loading);
        let error = state.error.clone();
        player.update(state);
        let position = player.time();

        if let Some(error) = error {
            self.report("youtube_failed", &error);
            return self.show_picker(&error);
        }
        if new_title {
            self.show_title();
        }
        // A click inside the player only pauses that player; this turns it into an order for the room.
        if by_user && !loading && playing != self.is_playing() {
            if position < self.duration() - 1.0 {
                self.send(json!({ "type": "playback", "playing": playing, "position": position }));
            } else {
                self.sync(false);
            }
        }
    }

    pub fn toggle_play(&mut self) {
        let view = self.view();
        if !view.controls || view.live {
            return;
        }
        let time = self.expected_time();
        let position = if time >= self.duration() { 0.0 } else { time };
        let playing = !self.is_playing();
        self.send(json!({ "type": "playback", "playing": playing, "position": position }));
    }

    /// Forward, or back if negative.
    pub fn skip(&mut self, seconds: f64) {
        let view = self.view();
        if view.controls && !view.live {
            self.jump_to((self.expected_time() + seconds).clamp(0.0, self.duration()));
        }
    }

    fn jump_to(&mut self, position: f64) {
        // Without this, a play right after it would undo the jump.
        self.playback.position = position;
        self.playback.at = Instant::now();
        let playing = self.playback.playing;
        self.send(json!({ "type": "playback", "playing": playing, "position": position }));
    }

    fn show_progress(&self) {
        let view = self.view();
        if !view.controls || view.live {
            return;
        }
        let duration = self.duration();
        let time = if self.dragging {
            slider_position(self.ui.seek) / SEEK_STEPS
        } else {
            self.expected_time()
        };
        let mut shown = format_time(time);
        if duration.is_finite() {
            let max = (duration * SEEK_STEPS) as isize;
            if send(self.ui.seek, TBM_GETRANGEMAX, 0, 0) != max {
                send(self.ui.seek, TBM_SETRANGEMAX, 1, max);
            }
            shown = format!("{shown} / {}", format_time(duration));
        }
        if !self.dragging {
            set_slider(self.ui.seek, time * SEEK_STEPS);
        }
        set_text(self.ui.time, &shown);
        let playing = self.is_playing();
        set_text(self.ui.play, t(if playing { "pause" } else { "play" }));
        set_look(self.ui.play, if playing { Look::Pause } else { Look::Play });
        big_play::set_playing(self.ui.big_play, playing);
    }

    /// The person is moving a slider.
    pub fn slide(&mut self, slider: HWND, released: bool) {
        let position = slider_position(slider);
        redraw(slider);
        if slider == self.ui.seek {
            self.dragging = !released;
            if released {
                self.jump_to(position / SEEK_STEPS);
            }
            return;
        }
        // It holds on to the original volume when it passes near it.
        let near = (position - VOLUME_STEPS).abs() < 6.0;
        if near {
            set_slider(slider, VOLUME_STEPS);
        }
        let volume = if near { 1.0 } else { position / VOLUME_STEPS };
        if slider == self.ui.volume {
            self.settings.volume = volume;
            self.sound.set_screen_volume(volume);
            self.media.set_volume(volume);
        } else if let Some(row) = self.rows.iter().find(|row| row.volume == Some(slider)) {
            self.settings.voices.insert(row.name.clone(), volume);
            self.sound.set_voice_volume(row.id, volume);
        }
        if released {
            settings::save(&self.settings);
        }
    }
}

struct MediaState {
    time: f64,
    paused: bool,
    loading: bool,
}

/// The two players that follow the room.
impl Media {
    /// `None` while there is nothing to play.
    fn state(&self) -> Option<MediaState> {
        match self {
            Media::File { player, ready: true } => Some(MediaState {
                time: player.time(),
                paused: player.is_paused(),
                loading: player.is_loading(),
            }),
            Media::Youtube(player) if player.is_ready() => Some(MediaState {
                time: player.time(),
                paused: !player.state.playing && !player.state.loading,
                loading: player.state.loading,
            }),
            _ => None,
        }
    }

    fn play(&self) {
        match self {
            Media::File { player, .. } => player.play(),
            Media::Youtube(player) => player.play(),
            _ => {}
        }
    }

    fn pause(&self) {
        match self {
            Media::File { player, .. } => player.pause(),
            Media::Youtube(player) => player.pause(),
            _ => {}
        }
    }

    fn jump(&self, time: f64) {
        match self {
            Media::File { player, .. } => player.jump(time),
            Media::Youtube(player) => player.jump(time),
            _ => {}
        }
    }

    fn set_speed(&self, speed: f64) {
        match self {
            Media::File { player, .. } => player.set_speed(speed),
            Media::Youtube(player) => player.set_speed(speed),
            _ => {}
        }
    }

    fn set_volume(&self, volume: f64) {
        match self {
            Media::File { player, .. } => player.set_volume(volume),
            Media::Youtube(player) => player.set_volume(volume),
            _ => {}
        }
    }
}

/// Accepts the address as people write it, like `sasco.example.workers.dev`.
fn complete_address(address: &str) -> Option<String> {
    let address = address.trim().trim_end_matches('/');
    if address.is_empty() {
        None
    } else if address.starts_with("http://") || address.starts_with("https://") {
        Some(address.to_string())
    } else if address.starts_with("localhost") {
        Some(format!("http://{address}"))
    } else {
        Some(format!("https://{address}"))
    }
}

fn copy(window: HWND, text: &str) -> windows::core::Result<()> {
    let text = HSTRING::from(text);
    let size = (text.len() + 1) * 2; // with the zero at the end
    unsafe {
        OpenClipboard(Some(window))?;
        let result = (|| {
            EmptyClipboard()?;
            let memory = GlobalAlloc(GMEM_MOVEABLE, size)?;
            GlobalLock(memory).cast::<u8>().copy_from(text.as_ptr().cast(), size);
            let _ = GlobalUnlock(memory);
            SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(memory.0)))?;
            Ok(())
        })();
        CloseClipboard()?;
        result
    }
}

fn format_time(seconds: f64) -> String {
    let total = seconds as u64;
    let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}
