//! The official YouTube player. It is a web page, so it is the only part of the client in a WebView,
//! which only exists while the room watches a YouTube video.

use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};
use serde::Deserialize;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::http::Response;
use wry::{Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows};

use crate::{Event, Events};

/// What the page tells several times per second.
#[derive(Default, Deserialize)]
pub struct State {
    /// The video that is speaking, because the last one may still be closing.
    pub id: String,
    pub title: String,
    pub duration: f64,
    time: f64,
    pub playing: bool,
    pub loading: bool,
    /// The person clicked in the player, instead of an order from the room.
    pub by_user: bool,
    ready: bool,
    /// Key of a text.
    pub error: Option<String>,
}

pub struct Youtube {
    view: WebView,
    _context: WebContext,
    window: Parent,
    pub state: State,
    told_at: Instant,
}

impl Youtube {
    pub fn open(id: &str, window: HWND, volume: f64, events: Events) -> Result<Youtube> {
        let data = std::env::var_os("LOCALAPPDATA")
            .map(|folder| PathBuf::from(folder).join("Sasco").join("client"));
        let mut context = WebContext::new(data);
        let page = include_str!("youtube.html")
            .replace("VIDEO_ID", id)
            .replace("VOLUME", &(volume.min(1.0) * 100.0).to_string());
        let window = Parent(window);
        let view = WebViewBuilder::new_with_web_context(&mut context)
            .with_background_color((0, 0, 0, 255))
            .with_autoplay(true)
            .with_https_scheme(true) // YouTube refuses pages without an address of their own
            .with_custom_protocol("sasco".into(), move |_, _| {
                Response::builder()
                    .header("content-type", "text/html")
                    .body(page.clone().into_bytes().into())
                    .unwrap()
            })
            .with_ipc_handler(move |message| {
                if let Ok(state) = serde_json::from_str(message.body()) {
                    events.send(Event::Youtube(state));
                }
            })
            .with_url("sasco://localhost/")
            .with_bounds(window.area())
            .build_as_child(&window)?;
        let state = State { id: id.into(), loading: true, ..State::default() };
        Ok(Youtube { view, _context: context, window, state, told_at: Instant::now() })
    }

    pub fn update(&mut self, state: State) {
        self.state = state;
        self.told_at = Instant::now();
    }

    pub fn is_ready(&self) -> bool {
        self.state.ready
    }

    pub fn time(&self) -> f64 {
        let since = if self.state.playing { self.told_at.elapsed().as_secs_f64() } else { 0.0 };
        self.state.time + since
    }

    pub fn play(&self) {
        self.order("playVideo()");
    }

    pub fn pause(&self) {
        self.order("pauseVideo()");
    }

    pub fn jump(&self, time: f64) {
        self.order(&format!("seekTo({time}, true)"));
    }

    pub fn set_speed(&self, speed: f64) {
        // YouTube only takes speeds in steps of 0.25.
        let speed = if speed > 1.03 {
            1.25
        } else if speed < 0.97 {
            0.75
        } else {
            1.0
        };
        self.order(&format!("setPlaybackRate({speed})"));
    }

    pub fn set_volume(&self, volume: f64) {
        self.order(&format!("setVolume({})", volume.min(1.0) * 100.0));
    }

    fn order(&self, order: &str) {
        let _ = self.view.evaluate_script(&format!("order(player => player.{order})"));
    }

    pub fn resize(&self) {
        let _ = self.view.set_bounds(self.window.area());
    }
}

struct Parent(HWND);

impl Parent {
    fn area(&self) -> Rect {
        let mut area = RECT::default();
        let _ = unsafe { GetClientRect(self.0, &mut area) };
        Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: PhysicalSize::new(area.right, area.bottom).into(),
        }
    }
}

impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let window = NonZeroIsize::new(self.0.0 as isize).ok_or(HandleError::Unavailable)?;
        let handle = RawWindowHandle::Win32(Win32WindowHandle::new(window));
        Ok(unsafe { WindowHandle::borrow_raw(handle) })
    }
}
