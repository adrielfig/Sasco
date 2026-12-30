#![windows_subsystem = "windows"]
//! The client of Sasco: enters a room by its code, to watch videos together.

mod big_play;
mod boost;
mod camera;
mod connection;
mod controls;
mod converter;
mod devices;
mod h264;
mod microphone;
mod player;
mod room;
mod screen;
mod settings;
mod share;
mod sound;
mod texts;
mod update;
mod watch;
mod window;
mod youtube;

use std::sync::mpsc::Sender;

use serde_json::Value;
use windows::Graphics::Capture::GraphicsCaptureItem;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Media::MediaFoundation::{MF_VERSION, MFSTARTUP_FULL, MFStartup};
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// What the other threads tell the window. The failures say why, for the window of the server.
pub enum Event {
    NotEntered(String),
    Offline(anyhow::Error),
    Message(Value),
    PlayerReady,
    PlayerFailed(String),
    Youtube(youtube::State),
    UploadFailed(anyhow::Error),
    MicrophoneFailed(anyhow::Error),
    CameraFailed(anyhow::Error),
    ScreenChosen(GraphicsCaptureItem),
    ShareEnded,
    ShareFailed(anyhow::Error),
    ScreenShown,
    NewVersion(update::Update),
}

pub const WM_EVENT: u32 = WM_APP;

#[derive(Clone)]
pub struct Events {
    sender: Sender<Event>,
    window: isize,
}

impl Events {
    pub fn send(&self, event: Event) {
        let _ = self.sender.send(event);
        let _ =
            unsafe { PostMessageW(Some(HWND(self.window as _)), WM_EVENT, WPARAM(0), LPARAM(0)) };
    }
}

fn main() -> anyhow::Result<()> {
    unsafe {
        OleInitialize(None)?;
        MFStartup(MF_VERSION, MFSTARTUP_FULL)?;
    }
    window::run()
}
