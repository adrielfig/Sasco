//! Captures the screen and the sound of the phone and sends them to the room.
//! There are three threads: the image, the sound and the connection to the server.

mod connection;
mod image;
mod sound;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use jni::objects::{JClass, JString};
use jni::refs::Global;
use jni::sys::jint;
use jni::{Env, JavaVM, bind_java_type};
use tokio::sync::mpsc as packets;

// Each packet begins with its kind (1 byte) and the time in microseconds (8 bytes).
// The kinds are the same as in page/screen.js.
const PARTIAL_IMAGE: u8 = 0;
const FULL_IMAGE: u8 = 1;
const SOUND: u8 = 2;

const QUEUE: usize = 40; // packets; about half a second

/// The encoders of Android mark with this a packet that only has settings, without image or sound.
const CODEC_CONFIG: u32 = 2;

pub enum Command {
    Resize(i32, i32),
    /// Someone arrived or lost images, and needs a full one.
    Refresh,
    Stop,
}

static CAPTURE: Mutex<Option<Sender<Command>>> = Mutex::new(None);

bind_java_type! {
    pub MediaProjection => android.media.projection.MediaProjection,
    type_map = {
        image::Surface => android.view.Surface,
        image::VirtualDisplay => android.hardware.display.VirtualDisplay,
        image::DisplayCallback => "android.hardware.display.VirtualDisplay$Callback",
        image::Handler => android.os.Handler,
    },
    methods {
        fn create_virtual_display(
            name: JString,
            width: jint,
            height: jint,
            dpi: jint,
            flags: jint,
            surface: image::Surface,
            callback: image::DisplayCallback,
            handler: image::Handler,
        ) -> image::VirtualDisplay,
        fn stop(),
    },
}

bind_java_type! {
    ScreenService => app.sasco.ScreenService,
    type_map = { MediaProjection => android.media.projection.MediaProjection },
    native_methods {
        static extern fn start_capture(projection: MediaProjection, url: JString, width: jint, height: jint),
        static extern fn resize_capture(width: jint, height: jint),
        static extern fn stop_capture(),
    },
}

impl ScreenServiceNativeInterface for ScreenServiceAPI {
    type Error = jni::errors::Error;

    fn start_capture<'local>(
        env: &mut Env<'local>,
        _class: JClass<'local>,
        projection: MediaProjection<'local>,
        url: JString<'local>,
        width: jint,
        height: jint,
    ) -> Result<(), Self::Error> {
        android_logger::init_once(
            android_logger::Config::default()
                .with_tag("Sasco")
                .with_max_level(log::LevelFilter::Info),
        );

        stop();
        let vm = env.get_java_vm()?;
        let projection = env.new_global_ref(projection)?;
        let url = url.try_to_string(env)?;
        let (command_sender, commands) = mpsc::channel();
        let (packet_sender, packets) = packets::channel(QUEUE);

        thread::spawn({
            let commands = command_sender.clone();
            move || connection::run(url, packets, commands)
        });
        thread::spawn(move || {
            run_capture(vm, projection, (width, height), commands, packet_sender)
        });

        *CAPTURE.lock().unwrap() = Some(command_sender);
        Ok(())
    }

    fn resize_capture<'local>(
        _env: &mut Env<'local>,
        _class: JClass<'local>,
        width: jint,
        height: jint,
    ) -> Result<(), Self::Error> {
        if let Some(capture) = &*CAPTURE.lock().unwrap() {
            let _ = capture.send(Command::Resize(width, height));
        }
        Ok(())
    }

    fn stop_capture<'local>(
        _env: &mut Env<'local>,
        _class: JClass<'local>,
    ) -> Result<(), Self::Error> {
        stop();
        Ok(())
    }
}

fn stop() {
    if let Some(capture) = CAPTURE.lock().unwrap().take() {
        let _ = capture.send(Command::Stop);
    }
}

fn run_capture(
    vm: JavaVM,
    projection: Global<MediaProjection<'static>>,
    size: (i32, i32),
    commands: Receiver<Command>,
    packets: packets::Sender<Vec<u8>>,
) {
    let running = AtomicBool::new(true);
    thread::scope(|scope| {
        scope.spawn(|| {
            // Fails when the person denies the permission to record audio; the screen goes without sound.
            if let Err(error) =
                vm.attach_current_thread(|env| sound::run(env, &projection, &packets, &running))
            {
                log::warn!("without the sound of the phone: {error:#}");
            }
        });
        if let Err(error) =
            vm.attach_current_thread(|env| image::run(env, &projection, size, &commands, &packets))
        {
            log::error!("the capture stopped: {error:#}");
            // The service notices and tells the page.
            let _ = vm.attach_current_thread(|env| projection.stop(env));
        }
        running.store(false, Ordering::Relaxed);
    });
}

fn packet(kind: u8, timestamp: i64, data: &[u8]) -> Vec<u8> {
    [&[kind][..], &(timestamp as f64).to_be_bytes(), data].concat()
}
