//! Captures the voice with the echo canceller of Windows, so that those who listen on speakers
//! do not send the voices of the others and the film back.

use std::mem::ManuallyDrop;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use opus_pure::{Application, OpusEncoder};
use tokio::sync::mpsc::Sender;
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{EDataFlow, WAVE_FORMAT_PCM, WAVEFORMATEX, eCapture, eRender};
use windows::Win32::Media::DxMediaObjects::{DMO_MEDIA_TYPE, DMO_OUTPUT_DATA_BUFFER, IMediaObject};
use windows::Win32::Media::MediaFoundation::{
    CWMAudioAEC, FORMAT_WaveFormatEx, MEDIASUBTYPE_PCM, MEDIATYPE_Audio,
    MFCreateLegacyMediaBufferOnMFMediaBuffer, MFCreateMemoryBuffer,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::{GUID, Interface};

use crate::devices::{find_sound, id_of, list_sound};
use crate::{Event, Events};

const SAMPLE_RATE: u32 = 16_000; // the best that the echo canceller has
const BLOCK: usize = 320; // 20 ms
const BITRATE: i32 = 32_000;
const MAX_PACKET: usize = 1_000; // the server refuses more than 1500 bytes

// From wmcodecdsp.h: MFPKEY_WMAAECMA_DEVICE_INDEXES, MFPKEY_WMAAECMA_SYSTEM_MODE and two of its values
const ECHO_CANCELLER_KEYS: GUID = GUID::from_u128(0x6f52c567_0360_4bd2_9617_ccbf1421c939);
const DEVICES: PROPERTYKEY = PROPERTYKEY { fmtid: ECHO_CANCELLER_KEYS, pid: 4 };
const SYSTEM_MODE: PROPERTYKEY = PROPERTYKEY { fmtid: ECHO_CANCELLER_KEYS, pid: 2 };
const ECHO_CANCELLER: i32 = 0;
const ONLY_NOISE_REDUCTION: i32 = 5; // for computers without a speaker

/// Stops when dropped.
pub struct Microphone(Arc<AtomicBool>);

impl Drop for Microphone {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// `input` and `output` are the ids of the chosen devices. The echo canceller also needs to know
/// where the sound comes out.
pub fn start(
    input: String,
    output: String,
    voice: Sender<Vec<u8>>,
    events: Events,
) -> Result<Microphone> {
    let running = Arc::new(AtomicBool::new(true));
    let microphone = Microphone(running.clone());
    let (ready, started) = mpsc::channel();
    thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let open = |mode| open(mode, &input, &output);
        let result = open(ECHO_CANCELLER).or_else(|_| open(ONLY_NOISE_REDUCTION));
        let result = result.map(|capture| {
            let _ = ready.send(Ok(()));
            capture_voice(&capture, &voice, &running)
        });
        match result {
            Err(error) => drop(ready.send(Err(error))),
            Ok(Err(error)) => events.send(Event::MicrophoneFailed(error)),
            Ok(Ok(())) => {}
        }
    });
    started.recv().context("the capture did not start")??;
    Ok(microphone)
}

/// The echo canceller knows the devices by their place in the list of Windows.
fn place_of(kind: EDataFlow, id: &str) -> Result<i32> {
    let id = id_of(&find_sound(kind, id)?)?;
    let place = list_sound(kind)?.iter().position(|device| device.id == id);
    Ok(place.context("the device is gone")? as i32)
}

fn open(mode: i32, input: &str, output: &str) -> Result<IMediaObject> {
    unsafe {
        let capture: IMediaObject = CoCreateInstance(&CWMAudioAEC, None, CLSCTX_INPROC_SERVER)?;
        let properties: IPropertyStore = capture.cast()?;
        properties.SetValue(&SYSTEM_MODE, &PROPVARIANT::from(mode))?;
        // Without a choice, it uses the default devices by itself. A computer may have no speaker.
        if !input.is_empty() || !output.is_empty() {
            let output = place_of(eRender, output).unwrap_or(0);
            let devices = output << 16 | place_of(eCapture, input)?;
            properties.SetValue(&DEVICES, &PROPVARIANT::from(devices))?;
        }

        let mut wave = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: SAMPLE_RATE,
            nAvgBytesPerSec: SAMPLE_RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let format = DMO_MEDIA_TYPE {
            majortype: MEDIATYPE_Audio,
            subtype: MEDIASUBTYPE_PCM,
            bFixedSizeSamples: true.into(),
            lSampleSize: 2,
            formattype: FORMAT_WaveFormatEx,
            cbFormat: size_of::<WAVEFORMATEX>() as u32,
            pbFormat: (&raw mut wave).cast(),
            ..Default::default()
        };
        capture.SetOutputType(0, Some(&format), 0)?;
        capture.AllocateStreamingResources()?;
        // The first reading is what really opens the microphone.
        read(&capture, &mut Vec::new())?;
        Ok(capture)
    }
}

fn capture_voice(
    capture: &IMediaObject,
    voice: &Sender<Vec<u8>>,
    running: &AtomicBool,
) -> Result<()> {
    let mut encoder = OpusEncoder::new(SAMPLE_RATE as i32, 1, Application::Voip)
        .map_err(|error| anyhow::anyhow!("{error:?}"))?;
    encoder.bitrate_bps = BITRATE;
    encoder.use_dtx = true;

    let mut samples = Vec::new();
    let mut packet = [0; MAX_PACKET];
    while running.load(Ordering::Relaxed) {
        read(capture, &mut samples)?;
        while samples.len() >= BLOCK {
            let block: Vec<i16> = samples.drain(..BLOCK).collect();
            let size = encoder.encode_s16(&block, BLOCK, &mut packet).unwrap_or(0);
            // Up to 2 bytes is how Opus marks silence.
            if size > 2 {
                let _ = voice.try_send(packet[..size].to_vec());
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

/// Adds to `samples` what the microphone has captured since the last time.
fn read(capture: &IMediaObject, samples: &mut Vec<i16>) -> Result<()> {
    unsafe {
        let memory = MFCreateMemoryBuffer(SAMPLE_RATE * 2)?; // 1 second
        let buffer = MFCreateLegacyMediaBufferOnMFMediaBuffer(None, &memory, 0)?;

        let mut output = [DMO_OUTPUT_DATA_BUFFER {
            pBuffer: ManuallyDrop::new(Some(buffer.clone())),
            ..Default::default()
        }];
        let result = capture.ProcessOutput(0, &mut output, &mut 0);
        ManuallyDrop::drop(&mut output[0].pBuffer);
        result?;

        let (mut data, mut size) = (std::ptr::null_mut(), 0);
        buffer.GetBufferAndLength(Some(&mut data), Some(&mut size))?;
        samples.extend_from_slice(std::slice::from_raw_parts(data.cast(), size as usize / 2));
        Ok(())
    }
}
