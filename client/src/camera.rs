//! Sends my camera to the room, like a shared screen without sound, and shows it to me.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use anyhow::{Context, Result, ensure};
use tokio::sync::mpsc::{self, Sender};
use windows::Win32::Foundation::HWND;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::core::{GUID, HSTRING, Interface};

use crate::devices;
use crate::h264::{self, Encoder, Layout};
use crate::share::{QUEUE, send_image, send_packets};
use crate::watch::Canvas;
use crate::{Event, Events};

const HEIGHT: u32 = 480;
const BITRATE: u32 = 400_000;
const STREAM: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;

/// A camera only opens again after it has closed, as when the person turns it off and on.
static IN_USE: Mutex<()> = Mutex::new(());

/// Closes when dropped.
pub struct Camera {
    /// How the room knows it.
    pub id: String,
    running: Arc<AtomicBool>,
    preview: Arc<AtomicIsize>,
}

impl Drop for Camera {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

impl Camera {
    /// `url` tells where the server receives the images of the camera with this id.
    pub fn open(device: String, url: impl Fn(&str) -> String, events: Events) -> Result<Camera> {
        let id = format!("{:?}", GUID::new()?).to_lowercase();
        let url = url(&id);
        let camera = Camera {
            id,
            running: Arc::new(AtomicBool::new(true)),
            preview: Arc::new(AtomicIsize::new(0)),
        };
        let (packets, queue) = mpsc::channel(QUEUE);
        let refresh = Arc::new(AtomicBool::new(true));

        let (running, preview) = (camera.running.clone(), camera.preview.clone());
        let wanted = refresh.clone();
        thread::spawn(move || {
            let _in_use = IN_USE.lock();
            if let Err(error) = capture(&device, &packets, &wanted, &preview, &running) {
                events.send(Event::CameraFailed(error));
            }
        });
        let running = camera.running.clone();
        thread::spawn(move || send_packets(&url, queue, &refresh, &running));
        Ok(camera)
    }

    /// Shows it in this window from now on.
    pub fn show_in(&self, window: HWND) {
        self.preview.store(window.0 as isize, Ordering::Relaxed);
    }
}

fn capture(
    device: &str,
    packets: &Sender<Vec<u8>>,
    refresh: &AtomicBool,
    preview: &AtomicIsize,
    running: &AtomicBool,
) -> Result<()> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let reader = open_reader(device)?;
    let size = unsafe { reader.GetCurrentMediaType(STREAM)?.GetUINT64(&MF_MT_FRAME_SIZE)? };
    let (width, height) = h264::split(size);
    let mut encoder = Encoder::new(width, height, BITRATE)?;
    let layout = Layout::new(width as usize, height as usize);

    let start = Instant::now();
    let mut canvas: Option<(isize, Canvas)> = None;
    while running.load(Ordering::Relaxed) {
        let (mut flags, mut sample) = (0, None);
        unsafe { reader.ReadSample(STREAM, 0, None, Some(&mut flags), None, Some(&mut sample))? };
        let ended = MF_SOURCE_READERF_ERROR.0 | MF_SOURCE_READERF_ENDOFSTREAM.0;
        ensure!(flags as i32 & ended == 0, "the camera stopped");
        let Some(sample) = sample else { continue };
        let image = h264::bytes(&sample)?;
        let time = start.elapsed().as_micros() as f64;
        send_image(&mut encoder, &image, time, packets, refresh)?;

        let window = preview.load(Ordering::Relaxed);
        if window == 0 {
            continue;
        }
        if canvas.as_ref().is_none_or(|(shown, _)| *shown != window) {
            canvas = Some((window, Canvas::of_camera(HWND(window as _))?));
        }
        let mut image = layout.to_image(&image, time);
        // People expect to see themselves as in a mirror.
        for line in image.pixels.chunks_exact_mut(width as usize * 4) {
            line.as_chunks_mut::<4>().0.reverse();
        }
        // It fails if the window has just closed.
        let _ = canvas.as_ref().unwrap().1.draw(&image);
    }
    Ok(())
}

/// Gives NV12 images, whatever the camera makes.
fn open_reader(device: &str) -> Result<IMFSourceReader> {
    let cameras = devices::list_cameras()?;
    let camera = cameras.iter().find(|camera| camera.id == device).or(cameras.first());
    let camera = camera.context("there is no camera")?;
    unsafe {
        let attributes = devices::camera_attributes()?;
        let link = &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK;
        attributes.SetString(link, &HSTRING::from(&camera.id))?;
        let source = MFCreateDeviceSource(&attributes)?;

        let mut options = None;
        MFCreateAttributes(&mut options, 1)?;
        let options: IMFAttributes = options.unwrap();
        options.SetUINT32(&MF_SOURCE_READER_ENABLE_ADVANCED_VIDEO_PROCESSING, 1)?;
        let reader = MFCreateSourceReaderFromMediaSource(&source, &options)?;

        let sizes = (0..).map_while(|index| reader.GetNativeMediaType(STREAM, index).ok());
        let best = sizes.min_by_key(|kind| {
            let height = kind.GetUINT64(&MF_MT_FRAME_SIZE).map_or(0, |size| h264::split(size).1);
            let (images, seconds) = kind.GetUINT64(&MF_MT_FRAME_RATE).map_or((0, 1), h264::split);
            let rate = images / seconds.max(1);
            (height.abs_diff(HEIGHT), rate.abs_diff(h264::FRAME_RATE))
        });
        let best = best.context("the camera has no images")?;
        reader.cast::<IMFSourceReaderEx>()?.SetNativeMediaType(STREAM, &best)?;

        let wanted = MFCreateMediaType()?;
        wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        wanted.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12)?;
        reader.SetCurrentMediaType(STREAM, None, &wanted)?;
        Ok(reader)
    }
}
