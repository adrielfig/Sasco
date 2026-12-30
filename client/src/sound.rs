//! Plays the voices and the sound of the shared screen, which arrive live as Opus packets.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use opus_pure::OpusDecoder;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioClient,
    IAudioRenderClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole,
    eRender,
};
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

pub const SAMPLE_RATE: u32 = 48_000;
/// Slack for packets that arrive late.
pub const SLACK: Duration = Duration::from_millis(100);
const SLACK_FRAMES: usize = 4_800;
const MAX_DELAY_FRAMES: usize = 19_200; // 400 ms
const MAX_PACKET_FRAMES: usize = 5_760; // 120 ms, the longest that Opus has
const DEVICE_BUFFER: i64 = 400_000; // 40 ms, in units of 100 ns

#[derive(Clone, Default)]
pub struct Sound(Arc<Mutex<Mixer>>);

#[derive(Default)]
struct Mixer {
    voices: HashMap<u32, Source>,
    /// Those who are not here play at 1.
    volumes: HashMap<u32, f32>,
    screen: Option<Source>,
    screen_volume: f32,
}

struct Source {
    decoder: OpusDecoder,
    frames: VecDeque<[f32; 2]>,
    playing: bool,
}

impl Source {
    fn new() -> Source {
        let decoder = OpusDecoder::new(SAMPLE_RATE as i32, 2).unwrap();
        Source { decoder, frames: VecDeque::new(), playing: false }
    }

    fn add(&mut self, packet: &[u8]) {
        let mut samples = [0.0; MAX_PACKET_FRAMES * 2];
        let Ok(size) = self.decoder.decode(packet, MAX_PACKET_FRAMES, &mut samples) else { return };
        if self.frames.len() < MAX_DELAY_FRAMES {
            self.frames.extend(samples[..size * 2].as_chunks::<2>().0);
        }
    }

    fn mix_into(&mut self, output: &mut [[f32; 2]], volume: f32) {
        self.playing |= self.frames.len() >= SLACK_FRAMES;
        if !self.playing {
            return;
        }
        for frame in output {
            let Some([left, right]) = self.frames.pop_front() else {
                self.playing = false;
                return;
            };
            frame[0] += left * volume;
            frame[1] += right * volume;
        }
    }
}

impl Sound {
    pub fn start() -> Sound {
        let sound = Sound::default();
        let mixer = sound.clone();
        thread::spawn(move || {
            unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).unwrap() };
            loop {
                // It fails without a speaker, and when the person unplugs or changes it.
                let _ = mixer.play_on_default_device();
                thread::sleep(Duration::from_millis(500));
            }
        });
        sound
    }

    pub fn play_voice(&self, speaker: u32, packet: &[u8]) {
        self.0.lock().unwrap().voices.entry(speaker).or_insert_with(Source::new).add(packet);
    }

    pub fn set_voice_volume(&self, speaker: u32, volume: f64) {
        self.0.lock().unwrap().volumes.insert(speaker, volume as f32);
    }

    pub fn keep_voices(&self, speakers: &[u32]) {
        let mut mixer = self.0.lock().unwrap();
        mixer.voices.retain(|id, _| speakers.contains(id));
        mixer.volumes.retain(|id, _| speakers.contains(id));
    }

    pub fn play_screen(&self, packet: &[u8]) {
        self.0.lock().unwrap().screen.get_or_insert_with(Source::new).add(packet);
    }

    pub fn set_screen_volume(&self, volume: f64) {
        self.0.lock().unwrap().screen_volume = volume as f32;
    }

    pub fn stop_screen(&self) {
        self.0.lock().unwrap().screen = None;
    }

    fn fill(&self, output: &mut [[f32; 2]]) {
        output.fill([0.0; 2]);
        let Mixer { voices, volumes, screen, screen_volume } = &mut *self.0.lock().unwrap();
        for (id, voice) in voices {
            voice.mix_into(output, volumes.get(id).copied().unwrap_or(1.0));
        }
        if let Some(screen) = screen {
            screen.mix_into(output, *screen_volume);
        }
    }

    fn play_on_default_device(&self) -> Result<()> {
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                DEVICE_BUFFER,
                0,
                &stereo_float(),
                None,
            )?;
            let ready = OwnedEvent::new()?;
            client.SetEventHandle(ready.0)?;
            let output: IAudioRenderClient = client.GetService()?;
            let size = client.GetBufferSize()?;
            client.Start()?;

            let current = device_id(&device)?;
            let mut checked = Instant::now();
            loop {
                if WaitForSingleObject(ready.0, 2_000) != WAIT_OBJECT_0 {
                    bail!("the device stopped");
                }
                let free = size - client.GetCurrentPadding()?;
                let buffer = output.GetBuffer(free)?.cast::<[f32; 2]>();
                self.fill(std::slice::from_raw_parts_mut(buffer, free as usize));
                output.ReleaseBuffer(free, 0)?;

                if checked.elapsed() > Duration::from_secs(1) {
                    checked = Instant::now();
                    let default = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
                    if device_id(&default)? != current {
                        return Ok(());
                    }
                }
            }
        }
    }
}

pub struct OwnedEvent(pub HANDLE);

impl OwnedEvent {
    pub fn new() -> Result<OwnedEvent> {
        Ok(OwnedEvent(unsafe { CreateEventW(None, false, false, None)? }))
    }
}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

pub fn stereo_float() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
        nChannels: 2,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * 8,
        nBlockAlign: 8,
        wBitsPerSample: 32,
        cbSize: 0,
    }
}

fn device_id(device: &IMMDevice) -> Result<String> {
    unsafe {
        let id = device.GetId()?;
        let text = id.to_string()?;
        CoTaskMemFree(Some(id.0.cast()));
        Ok(text)
    }
}
