use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use anyhow::{Context, Result};
use jni::objects::JString;
use jni::refs::Global;
use jni::{Env, bind_java_type};
use ndk::media::media_codec::{
    DequeuedOutputBufferInfoResult::Buffer, MediaCodec, MediaCodecDirection,
};
use ndk::media::media_format::MediaFormat;
use tokio::sync::mpsc::{Sender, error::TrySendError};

use crate::{CODEC_CONFIG, Command, FULL_IMAGE, MediaProjection, PARTIAL_IMAGE, QUEUE, packet};

const CODEC: &str = "video/avc"; // H.264, the same as in client/src/h264.rs
const BITRATE: i32 = 3_000_000;
const FRAME_RATE: i32 = 30;
const MAX_SHORT_SIDE: f64 = 720.0;

const COLOR_FORMAT_SURFACE: i32 = 0x7f00_0789;
const KEY_FRAME: u32 = 1;
const AUTO_MIRROR: i32 = 16;
const DPI: i32 = 320;

/// How long to wait for an image before looking at the commands.
const PATIENCE: Duration = Duration::from_millis(10);

bind_java_type! { pub Surface => android.view.Surface }
bind_java_type! { pub DisplayCallback => "android.hardware.display.VirtualDisplay$Callback" }
bind_java_type! { pub Handler => android.os.Handler }
bind_java_type! {
    pub VirtualDisplay => android.hardware.display.VirtualDisplay,
    type_map = { Surface => android.view.Surface },
    methods {
        fn resize(width: jint, height: jint, dpi: jint),
        fn set_surface(surface: Surface),
        fn release(),
    },
}

pub fn run(
    env: &mut Env,
    projection: &MediaProjection,
    screen: (i32, i32),
    commands: &Receiver<Command>,
    packets: &Sender<Vec<u8>>,
) -> Result<()> {
    let mut image = Image::start(env, projection, screen)?;
    loop {
        match commands.try_recv() {
            Ok(Command::Resize(width, height)) => image.resize(env, (width, height))?,
            Ok(Command::Refresh) => image.refresh(env)?,
            Ok(Command::Stop) | Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {}
        }
        image.send(packets)?;
    }
    Ok(image.display.release(env)?)
}

/// Android draws the screen on `surface`, which is the input of the encoder.
struct Image {
    display: Global<VirtualDisplay<'static>>,
    encoder: MediaCodec,
    surface: Global<Surface<'static>>,
    size: (i32, i32),
    /// After an image is lost, the partial ones are of no use until a full one comes.
    needs_full_image: bool,
    /// The settings of the encoder, which who starts to watch needs before the first full image.
    header: Vec<u8>,
}

impl Image {
    fn start(env: &mut Env, projection: &MediaProjection, screen: (i32, i32)) -> Result<Image> {
        let size = fit(screen);
        let (encoder, surface) = start_encoder(env, size)?;
        let name = JString::from_str(env, "Sasco")?;
        let (no_callback, no_handler) = (DisplayCallback::null(), Handler::null());
        let display = projection.create_virtual_display(
            env,
            &name,
            size.0,
            size.1,
            DPI,
            AUTO_MIRROR,
            &surface,
            &no_callback,
            &no_handler,
        )?;
        let display = env.new_global_ref(display)?;
        Ok(Image { display, encoder, surface, size, needs_full_image: true, header: Vec::new() })
    }

    /// Called when the phone rotates.
    fn resize(&mut self, env: &mut Env, screen: (i32, i32)) -> Result<()> {
        let size = fit(screen);
        if size == self.size {
            return Ok(());
        }
        let (encoder, surface) = start_encoder(env, size)?;
        self.display.resize(env, size.0, size.1, DPI)?;
        self.display.set_surface(env, &surface)?;
        (self.encoder, self.surface, self.size, self.needs_full_image) =
            (encoder, surface, size, true);
        Ok(())
    }

    fn refresh(&mut self, env: &mut Env) -> Result<()> {
        self.request_full_image()?;
        // A still screen makes no new images; changing the surface makes Android draw it again.
        self.display.set_surface(env, Surface::null())?;
        self.display.set_surface(env, &self.surface)?;
        Ok(())
    }

    fn send(&mut self, packets: &Sender<Vec<u8>>) -> Result<()> {
        let Buffer(output) = self.encoder.dequeue_output_buffer(PATIENCE)? else { return Ok(()) };
        let flags = output.info().flags();
        let full = flags & KEY_FRAME != 0;

        if flags & CODEC_CONFIG != 0 {
            self.header = output.buffer().to_vec();
        } else if full || !self.needs_full_image {
            let time = output.info().presentation_time_us();
            let sent = packets.try_send(if full {
                packet(FULL_IMAGE, time, &[&self.header, output.buffer()].concat())
            } else {
                packet(PARTIAL_IMAGE, time, output.buffer())
            });
            // A full queue means a slow connection: losing images is better than falling behind.
            self.needs_full_image = matches!(sent, Err(TrySendError::Full(_)));
        }
        self.encoder.release_output_buffer(output, false)?;

        if self.needs_full_image && packets.capacity() > QUEUE / 2 {
            self.request_full_image()?;
        }
        Ok(())
    }

    fn request_full_image(&self) -> Result<()> {
        let mut request = MediaFormat::new();
        request.set_i32("request-sync", 0);
        Ok(self.encoder.set_parameters(request)?)
    }
}

fn start_encoder(
    env: &mut Env,
    (width, height): (i32, i32),
) -> Result<(MediaCodec, Global<Surface<'static>>)> {
    let mut format = MediaFormat::new();
    format.set_str("mime", CODEC);
    format.set_i32("width", width);
    format.set_i32("height", height);
    format.set_i32("color-format", COLOR_FORMAT_SURFACE);
    format.set_i32("bitrate", BITRATE);
    format.set_i32("frame-rate", FRAME_RATE);
    format.set_i32("priority", 0); // real time
    format.set_i32("latency", 1); // images that the encoder may hold back
    format.set_f32("max-fps-to-encoder", FRAME_RATE as f32); // some screens have 120 Hz
    format.set_i32("i-frame-interval", 3600); // seconds; full images are requested when needed
    format.set_i64("repeat-previous-frame-after", 100_000); // makes a still screen sharper

    let encoder =
        MediaCodec::from_encoder_type(CODEC).context("this phone does not encode H.264")?;
    encoder.configure(&format, None, MediaCodecDirection::Encoder)?;
    let window = encoder.create_input_surface()?;
    encoder.start()?;

    let surface = unsafe { Surface::from_raw(env, window.to_surface(env.get_raw().cast()).cast()) };
    Ok((encoder, env.new_global_ref(surface)?))
}

/// Shrinks the screen to fit the limit, in multiples of 16, which every encoder accepts.
fn fit((width, height): (i32, i32)) -> (i32, i32) {
    let scale = (MAX_SHORT_SIDE / width.min(height) as f64).min(1.0);
    let side = |length: i32| (length as f64 * scale / 16.0).round() as i32 * 16;
    (side(width), side(height))
}
