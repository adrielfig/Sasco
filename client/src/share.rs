//! Sends my screen, or one of my windows, to the room.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use opus_pure::{Application, OpusEncoder};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message as Frame;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCapturePicker,
};
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{GetCurrentProcessId, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows::Win32::UI::Shell::IInitializeWithWindow;
use windows::core::{Interface, implement};

use crate::connection::connect;
use crate::converter::{Converter, create_device};
use crate::h264::{Encoder, FRAME_RATE};
use crate::screen::{FULL_IMAGE, PARTIAL_IMAGE, SOUND, packet};
use crate::sound::{OwnedEvent, SAMPLE_RATE, stereo_float};
use crate::{Event, Events};

const BITRATE: u32 = 3_000_000;
const SOUND_BITRATE: i32 = 128_000;
const SOUND_BLOCK: usize = 960; // frames in 20 ms
pub const QUEUE: usize = 60; // packets
/// With this many packets waiting, the connection is choking and images are skipped.
const CHOKING: usize = 10;
const PATIENCE: Duration = Duration::from_secs(10);
/// Windows would keep several seconds of images waiting for a slow connection.
const SEND_BUFFER: usize = 128 * 1024;

/// Opens the window of Windows in which the person chooses what to share.
pub fn choose(window: HWND, events: Events) {
    let window = window.0 as isize;
    thread::spawn(move || match pick(HWND(window as _)) {
        Ok(item) => events.send(Event::ScreenChosen(item)),
        Err(error) if error.code().is_ok() => {} // the person gave up
        Err(error) => events.send(Event::ShareFailed(error.into())),
    });
}

/// The item belongs to the kind of thread that opens the picker. In the thread of the window,
/// the capture could not use it.
fn pick(window: HWND) -> windows::core::Result<GraphicsCaptureItem> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let picker = GraphicsCapturePicker::new()?;
    unsafe { picker.cast::<IInitializeWithWindow>()?.Initialize(window)? };
    picker.PickSingleItemAsync()?.join()
}

/// Stops when dropped.
pub struct Share {
    running: Arc<AtomicBool>,
    item: GraphicsCaptureItem,
}

impl Drop for Share {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

impl Share {
    pub fn new(item: GraphicsCaptureItem) -> Share {
        Share { running: Arc::new(AtomicBool::new(true)), item }
    }

    /// `url` is where the server receives the screen.
    pub fn send(&self, url: String, events: Events) {
        let (packets, queue) = mpsc::channel(QUEUE);
        let start = Instant::now();
        let refresh = Arc::new(AtomicBool::new(true));

        let (running, sound_packets) = (self.running.clone(), packets.clone());
        thread::spawn(move || {
            // Without it, only the picture is sent.
            let _ = send_sound(&sound_packets, start, &running);
        });

        let (running, wanted, item) = (self.running.clone(), refresh.clone(), self.item.clone());
        thread::spawn(move || {
            match send_images(item, &packets, start, &wanted, &running) {
                Err(error) => events.send(Event::ShareFailed(error)),
                // The person closed the window that was being shared.
                Ok(()) if running.load(Ordering::Relaxed) => events.send(Event::ShareEnded),
                Ok(()) => {}
            }
        });

        let running = self.running.clone();
        thread::spawn(move || send_packets(&url, queue, &refresh, &running));
    }
}

#[tokio::main(flavor = "current_thread")]
pub async fn send_packets(
    url: &str,
    mut queue: Receiver<Vec<u8>>,
    refresh: &AtomicBool,
    running: &AtomicBool,
) {
    while running.load(Ordering::Relaxed) {
        let talk = async {
            let mut socket = connect(url, SEND_BUFFER).await?;
            while queue.try_recv().is_ok() {} // images from before the connection
            refresh.store(true, Ordering::Relaxed);
            loop {
                tokio::select! {
                    packet = queue.recv() => {
                        let packet = packet.context("the capture ended")?;
                        timeout(PATIENCE, socket.send(Frame::binary(packet))).await??;
                    }
                    frame = socket.next() => match frame.context("the server closed")?? {
                        // Someone arrived or lost images.
                        Frame::Text(_) => refresh.store(true, Ordering::Relaxed),
                        Frame::Close(_) => anyhow::bail!("the server closed"),
                        _ => {}
                    },
                }
            }
        };
        let _: Result<()> = talk.await;
        sleep(Duration::from_secs(1)).await;
    }
}

fn send_images(
    item: GraphicsCaptureItem,
    packets: &Sender<Vec<u8>>,
    start: Instant,
    refresh: &AtomicBool,
    running: &AtomicBool,
) -> Result<()> {
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let (device, windows_device) = create_device()?;
    let mut size = item.Size()?;
    let create_pool = |device: &IDirect3DDevice, size| {
        let format = DirectXPixelFormat::B8G8R8A8UIntNormalized;
        Direct3D11CaptureFramePool::CreateFreeThreaded(device, format, 2, size)
    };
    let pool = create_pool(&windows_device, size)?;
    let session = pool.CreateCaptureSession(&item)?;
    session.StartCapture()?;

    let mut converter = Converter::new(&device, size.Width as u32, size.Height as u32)?;
    let mut encoder = Encoder::new(converter.width, converter.height, BITRATE)?;
    let mut image = Vec::new();
    // A window that was closed has no size. The `Closed` event of the item never arrives here.
    while running.load(Ordering::Relaxed) && item.Size()?.Width > 0 {
        let began = Instant::now();
        let mut changed = false;
        if let Ok(frame) = pool.TryGetNextFrame() {
            let new_size = frame.ContentSize()?;
            if new_size != size && new_size.Width > 0 && new_size.Height > 0 {
                drop(frame);
                size = new_size;
                let format = DirectXPixelFormat::B8G8R8A8UIntNormalized;
                pool.Recreate(&windows_device, format, 2, size)?;
                converter = Converter::new(&device, size.Width as u32, size.Height as u32)?;
                encoder = Encoder::new(converter.width, converter.height, BITRATE)?;
                image.clear();
                refresh.store(true, Ordering::Relaxed);
                continue;
            }
            let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
            let picture: ID3D11Texture2D = unsafe { access.GetInterface()? };
            converter.convert(&picture, &mut image)?;
            changed = true;
        }

        // A still screen makes no new images, so the last one is repeated for those who arrive.
        if !image.is_empty() && (changed || refresh.load(Ordering::Relaxed)) {
            let time = start.elapsed().as_micros() as f64;
            send_image(&mut encoder, &image, time, packets, refresh)?;
        }
        let interval = Duration::from_secs(1) / FRAME_RATE;
        thread::sleep(interval.saturating_sub(began.elapsed()));
    }
    session.Close()?;
    pool.Close()?;
    Ok(())
}

/// Skips the image if the connection is choking. `refresh` asks for a full one.
pub fn send_image(
    encoder: &mut Encoder,
    image: &[u8],
    time: f64,
    packets: &Sender<Vec<u8>>,
    refresh: &AtomicBool,
) -> Result<()> {
    if packets.capacity() < QUEUE - CHOKING {
        return Ok(());
    }
    let full = refresh.swap(false, Ordering::Relaxed);
    for encoded in encoder.encode(image, time, full)? {
        let kind = if encoded.full { FULL_IMAGE } else { PARTIAL_IMAGE };
        if packets.try_send(packet(kind, encoded.time, &encoded.data)).is_err() {
            refresh.store(true, Ordering::Relaxed);
        }
    }
    Ok(())
}

/// Sends the sound of the computer, without the one of this program,
/// or everyone would hear their own voice back.
fn send_sound(packets: &Sender<Vec<u8>>, start: Instant, running: &AtomicBool) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let client = open_sound_of_others()?;
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK
                | AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            2_000_000, // 200 ms, in units of 100 ns
            0,
            &stereo_float(),
            None,
        )?;
        let ready = OwnedEvent::new()?;
        client.SetEventHandle(ready.0)?;
        let input: IAudioCaptureClient = client.GetService()?;
        client.Start()?;

        let mut encoder = OpusEncoder::new(SAMPLE_RATE as i32, 2, Application::Audio)
            .map_err(|error| anyhow::anyhow!("{error:?}"))?;
        encoder.bitrate_bps = SOUND_BITRATE;
        let mut samples: Vec<f32> = Vec::new();
        let mut output = [0; 4_000];
        while running.load(Ordering::Relaxed) {
            WaitForSingleObject(ready.0, 200);
            while input.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
                input.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let size = frames as usize * 2;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                    samples.resize(samples.len() + size, 0.0);
                } else {
                    samples.extend_from_slice(std::slice::from_raw_parts(data.cast(), size));
                }
                input.ReleaseBuffer(frames)?;
            }
            while samples.len() >= SOUND_BLOCK * 2 {
                let block: Vec<f32> = samples.drain(..SOUND_BLOCK * 2).collect();
                if block.iter().all(|sample| *sample == 0.0) {
                    continue;
                }
                let Ok(size) = encoder.encode(&block, SOUND_BLOCK, &mut output) else { continue };
                let time = start.elapsed().as_micros() as f64;
                let _ = packets.try_send(packet(SOUND, time, &output[..size]));
            }
        }
        Ok(())
    }
}

unsafe fn open_sound_of_others() -> Result<IAudioClient> {
    let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: unsafe { GetCurrentProcessId() },
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    let mut value = PROPVARIANT::default();
    unsafe {
        let inner = &mut *value.Anonymous.Anonymous;
        inner.vt = VT_BLOB;
        inner.Anonymous.blob =
            BLOB { cbSize: size_of_val(&params) as u32, pBlobData: (&raw mut params).cast() };

        let (done, activated) = std::sync::mpsc::channel();
        let handler: IActivateAudioInterfaceCompletionHandler = Activated(done).into();
        let operation = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&value),
            &handler,
        );
        // The memory belongs to `params`, so the PROPVARIANT must not free it.
        std::mem::forget(value);
        let operation = operation?;
        activated.recv_timeout(Duration::from_secs(3))?;

        let mut result = windows::core::HRESULT(0);
        let mut client = None;
        operation.GetActivateResult(&mut result, &mut client)?;
        result.ok()?;
        Ok(client.context("Windows gave no sound")?.cast()?)
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Activated(std::sync::mpsc::Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Activated_Impl {
    fn ActivateCompleted(
        &self,
        _: windows::core::Ref<IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}
