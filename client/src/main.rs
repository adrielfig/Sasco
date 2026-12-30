#![windows_subsystem = "windows"]
//! The client of Sasco: enters a room by its code, to watch videos together.

mod connection;
mod controls;
mod converter;
mod h264;
mod microphone;
mod player;
mod room;
mod screen;
mod settings;
mod share;
mod sound;
mod texts;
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

/// What the other threads tell the window.
pub enum Event {
    NotEntered(String),
    Offline,
    Message(Value),
    PlayerReady,
    PlayerFailed,
    Youtube(youtube::State),
    UploadFailed(String),
    MicrophoneFailed,
    ScreenChosen(GraphicsCaptureItem),
    ShareEnded,
    ShareFailed,
    ScreenShown,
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
