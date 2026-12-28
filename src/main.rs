#![windows_subsystem = "windows"]
//! The window of the server: turns Sasco on and off, and shows its link and who is in the rooms.
//! The page of the window is in panel/, and calls the paths of [`Sasco::answer`].

mod room;
mod screen;
mod server;
mod tunnel;
mod video;

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use serde_json::json;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::platform::windows::IconExtWindows;
use tao::window::{Icon, WindowBuilder};
use tokio::runtime::Runtime;
use wry::http::Response;
use wry::{WebContext, WebViewBuilder};

use room::Rooms;

const PORT: u16 = 3000;
/// Runs other programs without showing a console.
const NO_CONSOLE: u32 = 0x0800_0000;

#[derive(Default, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Power {
    #[default]
    Off,
    Starting,
    On,
}

#[derive(Default, Serialize)]
struct Status {
    power: Power,
    link: String,
    /// Keys of public/i18n.js.
    problems: Vec<&'static str>,
}

#[derive(Default)]
struct Sasco {
    rooms: Rooms,
    status: Arc<Mutex<Status>>,
    /// Everything that runs while Sasco is on. Closing it ends the connections and the programs.
    runtime: Mutex<Option<Runtime>>,
}

impl Sasco {
    fn turn_on(&self) {
        let mut runtime = self.runtime.lock().unwrap();
        if self.status.lock().unwrap().power != Power::Off {
            return;
        }
        let new = Runtime::new().unwrap();
        let Ok(listener) = new.block_on(server::listen()) else {
            self.status.lock().unwrap().problems = vec!["already_open"];
            return;
        };

        let mut status = Status { power: Power::Starting, ..Status::default() };
        if !video::has_ffmpeg() {
            status.problems.push("no_ffmpeg");
        }
        *self.status.lock().unwrap() = status;
        new.spawn(server::run(listener, self.rooms.clone()));
        new.spawn(tunnel::run(self.status.clone()));
        *runtime = Some(new);
    }

    fn turn_off(&self) {
        if let Some(runtime) = self.runtime.lock().unwrap().take() {
            runtime.shutdown_timeout(Duration::from_secs(2));
        }
        self.rooms.lock().unwrap().clear();
        *self.status.lock().unwrap() = Status::default();
    }

    fn answer(&self, path: &str) -> (&'static str, String) {
        match path {
            "/" => return ("text/html", include_str!("../panel/index.html").into()),
            "/panel.js" => return ("text/javascript", include_str!("../panel/panel.js").into()),
            "/i18n.js" => return ("text/javascript", include_str!("../public/i18n.js").into()),
            "/style.css" => return ("text/css", include_str!("../public/style.css").into()),
            "/icon.svg" => return ("image/svg+xml", include_str!("../public/icon.svg").into()),
            "/turn-on" => self.turn_on(),
            "/turn-off" => self.turn_off(),
            "/open" => {
                let _ = Command::new("explorer").arg(&self.status.lock().unwrap().link).spawn();
            }
            "/set-up-link" => {
                if let Some(runtime) = &*self.runtime.lock().unwrap() {
                    runtime.spawn(tunnel::set_up_fixed_link(self.status.clone()));
                }
            }
            _ => {}
        }
        let rooms = room::list(&self.rooms);
        let status = json!({ "status": &*self.status.lock().unwrap(), "rooms": rooms });
        ("application/json", status.to_string())
    }
}

fn main() -> anyhow::Result<()> {
    // public/ is beside the program in a release, and further up when cargo builds it.
    let program = std::env::current_exe()?;
    if let Some(folder) = program.ancestors().find(|folder| folder.join("public").is_dir()) {
        std::env::set_current_dir(folder)?;
    }

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Sasco")
        .with_window_icon(Icon::from_resource(1, None).ok())
        .with_inner_size(LogicalSize::new(440, 600))
        .with_min_inner_size(LogicalSize::new(360, 420))
        .build(&event_loop)?;

    let sasco = Arc::new(Sasco::default());
    let panel = sasco.clone();
    let data = std::env::var_os("LOCALAPPDATA").map(|folder| PathBuf::from(folder).join("Sasco"));
    let mut context = WebContext::new(data);
    let _webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color((0x17, 0x0c, 0x0e, 0xff))
        .with_custom_protocol("sasco".into(), move |_, request| {
            let (kind, content) = panel.answer(request.uri().path());
            Response::builder()
                .header("content-type", kind)
                .body(content.into_bytes().into())
                .unwrap()
        })
        .with_url("sasco://localhost/")
        .build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            sasco.turn_off();
            *control_flow = ControlFlow::Exit;
        }
    });
}
