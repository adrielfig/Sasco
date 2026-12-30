//! Shows the screen that someone else is sharing, or a camera.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::{Bytes, Message as Frame};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_PROPERTIES, D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::connection::connect;
use crate::h264::{Decoder, Image};
use crate::screen::{FULL_IMAGE, HEADER, SOUND};
use crate::sound::{SLACK, Sound};
use crate::{Event, Events};

/// The server sends a ping every 30 seconds, even if the screen is still.
const PATIENCE: Duration = Duration::from_secs(70);
const MAX_WAIT: Duration = Duration::from_millis(400);
const SEND_BUFFER: usize = 8 * 1024;

/// Stops when dropped.
pub struct Watch {
    running: Arc<AtomicBool>,
    sound: Option<Sound>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(sound) = &self.sound {
            sound.stop_screen();
        }
    }
}

struct Packet {
    full: bool,
    time: f64,
    data: Bytes,
}

impl Watch {
    /// Tells `events` when the first image appears.
    pub fn open_screen(url: String, window: HWND, sound: Sound, events: Events) -> Watch {
        Watch::open(url, window, Canvas::of_screen, Some(sound), Some(events))
    }

    pub fn open_camera(url: String, window: HWND) -> Watch {
        Watch::open(url, window, Canvas::of_camera, None, None)
    }

    fn open(
        url: String,
        window: HWND,
        canvas: fn(HWND) -> Result<Canvas>,
        sound: Option<Sound>,
        events: Option<Events>,
    ) -> Watch {
        let running = Arc::new(AtomicBool::new(true));
        let watch = Watch { running: running.clone(), sound: sound.clone() };
        let window = window.0 as isize;
        thread::spawn(move || {
            while running.load(Ordering::Relaxed) {
                // Starting over fixes any error: the first image is always a full one.
                let (images, queue) = channel();
                let events = events.clone();
                let showing = thread::spawn(move || {
                    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                    show(queue, &canvas(HWND(window as _))?, events.as_ref())
                });
                let _ = receive(&url, images, sound.as_ref(), &running);
                let _ = showing.join();
            }
        });
        watch
    }
}

#[tokio::main(flavor = "current_thread")]
async fn receive(
    url: &str,
    images: Sender<Packet>,
    sound: Option<&Sound>,
    running: &AtomicBool,
) -> Result<()> {
    let result = async {
        let mut socket = connect(url, SEND_BUFFER).await?;
        let mut waited = Duration::ZERO;
        while running.load(Ordering::Relaxed) {
            const STEP: Duration = Duration::from_millis(500);
            let Ok(frame) = timeout(STEP, socket.next()).await else {
                waited += STEP;
                anyhow::ensure!(waited < PATIENCE, "the connection is dead");
                continue;
            };
            waited = Duration::ZERO;
            let Frame::Binary(packet) = frame.context("the server closed")?? else { continue };
            if packet.len() <= HEADER {
                continue;
            }
            let data = packet.slice(HEADER..);
            if packet[0] == SOUND {
                if let Some(sound) = sound {
                    sound.play_screen(&data);
                }
            } else {
                let time = f64::from_be_bytes(packet[1..HEADER].try_into()?);
                images.send(Packet { full: packet[0] == FULL_IMAGE, time, data })?;
            }
        }
        anyhow::Ok(())
    };
    let result = result.await;
    if result.is_err() {
        sleep(Duration::from_secs(1)).await;
    }
    result
}

fn show(queue: Receiver<Packet>, canvas: &Canvas, events: Option<&Events>) -> Result<()> {
    let mut decoder = Decoder::new()?;
    let mut started = false;
    // When the image of time 0 should appear, by the clock of this computer.
    let mut zero: Option<Instant> = None;
    for packet in queue {
        if !started && !packet.full {
            continue;
        }
        for image in decoder.decode(&packet.data, packet.time)? {
            // Waits as long as the sound does, so that both come out together and smoothly.
            let time = Duration::from_micros(image.time.max(0.0) as u64);
            let now = Instant::now();
            let due = zero.map(|zero| zero + time);
            match due {
                Some(due) if due >= now && due <= now + MAX_WAIT => thread::sleep(due - now),
                _ => {
                    zero = (now + SLACK).checked_sub(time);
                    thread::sleep(SLACK);
                }
            }
            canvas.draw(&image)?;
            if !started {
                started = true;
                if let Some(events) = events {
                    events.send(Event::ScreenShown);
                }
            }
        }
    }
    Ok(())
}

pub struct Canvas {
    target: ID2D1HwndRenderTarget,
    window: HWND,
    /// Fills the window, even if the sides of the image do not fit in it.
    fill: bool,
}

impl Canvas {
    pub fn of_screen(window: HWND) -> Result<Canvas> {
        Canvas::new(window, false)
    }

    pub fn of_camera(window: HWND) -> Result<Canvas> {
        Canvas::new(window, true)
    }

    fn new(window: HWND, fill: bool) -> Result<Canvas> {
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let target = factory.CreateHwndRenderTarget(
                // At 96 dots per inch, the units of Direct2D are pixels.
                &D2D1_RENDER_TARGET_PROPERTIES { dpiX: 96.0, dpiY: 96.0, ..Default::default() },
                &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                    hwnd: window,
                    pixelSize: client_size(window),
                    ..Default::default()
                },
            )?;
            Ok(Canvas { target, window, fill })
        }
    }

    pub fn draw(&self, image: &Image) -> Result<()> {
        unsafe {
            let size = client_size(self.window);
            let area = self.target.GetPixelSize();
            if (area.width, area.height) != (size.width, size.height) {
                self.target.Resize(&size)?;
            }
            let bitmap = self.target.CreateBitmap(
                D2D_SIZE_U { width: image.width as u32, height: image.height as u32 },
                Some(image.pixels.as_ptr().cast()),
                image.width as u32 * 4,
                &D2D1_BITMAP_PROPERTIES {
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_IGNORE,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                },
            )?;
            let (across, down) = (size.width as f32, size.height as f32);
            let (width, height) = (image.width as f32, image.height as f32);
            let (by_width, by_height) = (across / width, down / height);
            let scale = if self.fill { by_width.max(by_height) } else { by_width.min(by_height) };
            let (left, top) = ((across - width * scale) / 2.0, (down - height * scale) / 2.0);
            let place =
                D2D_RECT_F { left, top, right: left + width * scale, bottom: top + height * scale };
            self.target.BeginDraw();
            self.target.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }));
            let smooth = D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
            self.target.DrawBitmap(&bitmap, Some(&place), 1.0, smooth, None);
            self.target.EndDraw(None, None)?;
            Ok(())
        }
    }
}

fn client_size(window: HWND) -> D2D_SIZE_U {
    let mut area = RECT::default();
    let _ = unsafe { GetClientRect(window, &mut area) };
    D2D_SIZE_U { width: area.right as u32, height: area.bottom as u32 }
}
