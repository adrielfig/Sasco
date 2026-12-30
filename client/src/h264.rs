//! The picture of the shared screen as H.264, with the encoder and the decoder of Windows.
//! The images are NV12: all the brightness first, then the colors at half the size.

use std::mem::ManuallyDrop;

use anyhow::{Context, Result};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{GUID, Interface};

const BITRATE: u32 = 3_000_000;
pub const FRAME_RATE: u32 = 30;
/// Whoever arrives asks for a full image, so there is no need to repeat them often.
const FULL_IMAGE_INTERVAL: u32 = FRAME_RATE * 60;

pub struct Encoder {
    transform: IMFTransform,
    options: ICodecAPI,
    /// What the decoder needs before the first image.
    header: Vec<u8>,
}

pub struct Encoded {
    pub full: bool,
    /// In microseconds.
    pub time: f64,
    pub data: Vec<u8>,
}

impl Encoder {
    pub fn new(width: u32, height: u32) -> Result<Encoder> {
        unsafe {
            let transform: IMFTransform =
                CoCreateInstance(&CLSID_MSH264EncoderMFT, None, CLSCTX_INPROC_SERVER)?;
            let options: ICodecAPI = transform.cast()?;
            options.SetValue(&CODECAPI_AVLowLatencyMode, &VARIANT::from(true))?;
            options.SetValue(&CODECAPI_AVEncMPVGOPSize, &VARIANT::from(FULL_IMAGE_INTERVAL))?;

            let output = video_type(MFVideoFormat_H264, width, height)?;
            output.SetUINT32(&MF_MT_AVG_BITRATE, BITRATE)?;
            output.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32)?;
            transform.SetOutputType(0, &output, 0)?;
            transform.SetInputType(0, &video_type(MFVideoFormat_NV12, width, height)?, 0)?;

            let chosen = transform.GetOutputCurrentType(0)?;
            let mut header = vec![0; chosen.GetBlobSize(&MF_MT_MPEG_SEQUENCE_HEADER)? as usize];
            chosen.GetBlob(&MF_MT_MPEG_SEQUENCE_HEADER, &mut header, None)?;

            transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            Ok(Encoder { transform, options, header })
        }
    }

    pub fn encode(&mut self, image: &[u8], time: f64, full: bool) -> Result<Vec<Encoded>> {
        unsafe {
            if full {
                self.options.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &VARIANT::from(1u32))?;
            }
            let input = sample(image, time)?;
            input.SetSampleDuration(10_000_000 / FRAME_RATE as i64)?;
            self.transform.ProcessInput(0, &input, 0)?;

            let mut images = Vec::new();
            while let Output::Image(output) = take_output(&self.transform)? {
                let full = output.GetUINT32(&MFSampleExtension_CleanPoint).unwrap_or(0) == 1;
                let mut data = bytes(&output)?;
                if full && !data.starts_with(&self.header) {
                    data.splice(..0, self.header.iter().copied());
                }
                images.push(Encoded { full, time: output.GetSampleTime()? as f64 / 10.0, data });
            }
            Ok(images)
        }
    }
}

pub struct Decoder {
    transform: IMFTransform,
    layout: Layout,
}

/// How the image is in the memory: the decoder adds lines and columns that are not to be shown.
#[derive(Clone, Copy, Default)]
struct Layout {
    width: usize,
    height: usize,
    row: usize,
    rows: usize,
}

pub struct Image {
    pub width: usize,
    pub height: usize,
    /// In microseconds.
    pub time: f64,
    /// Blue, green, red and an unused byte per pixel.
    pub pixels: Vec<u8>,
}

impl Decoder {
    pub fn new() -> Result<Decoder> {
        unsafe {
            let transform: IMFTransform =
                CoCreateInstance(&CMSH264DecoderMFT, None, CLSCTX_INPROC_SERVER)?;
            // Otherwise it holds several images back before giving the first one.
            transform.GetAttributes()?.SetUINT32(&CODECAPI_AVLowLatencyMode, 1)?;
            let input = MFCreateMediaType()?;
            input.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            input.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
            transform.SetInputType(0, &input, 0)?;
            let mut decoder = Decoder { transform, layout: Layout::default() };
            decoder.choose_output()?;
            decoder.transform.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            Ok(decoder)
        }
    }

    pub fn decode(&mut self, data: &[u8], time: f64) -> Result<Vec<Image>> {
        unsafe {
            self.transform.ProcessInput(0, &sample(data, time)?, 0)?;
            let mut images = Vec::new();
            loop {
                match take_output(&self.transform)? {
                    Output::Image(output) => {
                        let time = output.GetSampleTime()? as f64 / 10.0;
                        images.push(self.layout.to_image(&bytes(&output)?, time));
                    }
                    Output::NewFormat => self.choose_output()?,
                    Output::Nothing => return Ok(images),
                }
            }
        }
    }

    /// The size of the image is only known after the decoder reads the first one, and may change.
    unsafe fn choose_output(&mut self) -> Result<()> {
        unsafe {
            let mut index = 0;
            let format = loop {
                let format = self.transform.GetOutputAvailableType(0, index)?;
                if format.GetGUID(&MF_MT_SUBTYPE)? == MFVideoFormat_NV12 {
                    break format;
                }
                index += 1;
            };
            self.transform.SetOutputType(0, &format, 0)?;

            let size = format.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let (width, rows) = ((size >> 32) as usize, (size & 0xffff_ffff) as usize);
            let row = format.GetUINT32(&MF_MT_DEFAULT_STRIDE).map_or(width, |row| row as usize);
            let mut layout = Layout { width, height: rows, row, rows };

            let mut shown = MFVideoArea::default();
            let blob = std::slice::from_raw_parts_mut(
                (&raw mut shown).cast::<u8>(),
                size_of::<MFVideoArea>(),
            );
            if format.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, blob, None).is_ok() {
                layout.width = shown.Area.cx as usize;
                layout.height = shown.Area.cy as usize;
            }
            self.layout = layout;
            Ok(())
        }
    }
}

impl Layout {
    /// Converts from the colors of video (BT.709, 16 to 235) to those of the screen.
    fn to_image(self, data: &[u8], time: f64) -> Image {
        let Layout { width, height, row, rows } = self;
        let (light, colors) = data.split_at(row * rows);
        let mut pixels = vec![0; width * height * 4];
        for (y, line) in pixels.chunks_exact_mut(width * 4).enumerate() {
            let light = &light[y * row..][..width];
            let colors = &colors[y / 2 * row..][..width.next_multiple_of(2)];
            let pairs = line.chunks_mut(8).zip(light.chunks(2)).zip(colors.as_chunks::<2>().0);
            for ((pixels, light), &[blue, red]) in pairs {
                let (blue, red) = (blue as i32 - 128, red as i32 - 128);
                let add_red = 459 * red;
                let add_green = -55 * blue - 136 * red;
                let add_blue = 541 * blue;
                for (pixel, &light) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(light) {
                    let light = 298 * (light as i32 - 16) + 128;
                    let limit = |value: i32| (value >> 8).clamp(0, 255) as u8;
                    *pixel = [
                        limit(light + add_blue),
                        limit(light + add_green),
                        limit(light + add_red),
                        0,
                    ];
                }
            }
        }
        Image { width, height, time, pixels }
    }
}

fn video_type(format: GUID, width: u32, height: u32) -> Result<IMFMediaType> {
    let pair = |high: u32, low: u32| (high as u64) << 32 | low as u64;
    unsafe {
        let kind = MFCreateMediaType()?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &format)?;
        kind.SetUINT64(&MF_MT_FRAME_SIZE, pair(width, height))?;
        kind.SetUINT64(&MF_MT_FRAME_RATE, pair(FRAME_RATE, 1))?;
        kind.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pair(1, 1))?;
        kind.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        Ok(kind)
    }
}

/// `time` in microseconds.
fn sample(data: &[u8], time: f64) -> Result<IMFSample> {
    unsafe {
        let sample = empty_sample(data.len() as u32)?;
        let buffer = sample.GetBufferByIndex(0)?;
        let mut memory = std::ptr::null_mut();
        buffer.Lock(&mut memory, None, None)?;
        memory.copy_from_nonoverlapping(data.as_ptr(), data.len());
        buffer.Unlock()?;
        buffer.SetCurrentLength(data.len() as u32)?;
        sample.SetSampleTime((time * 10.0) as i64)?; // in units of 100 ns
        Ok(sample)
    }
}

fn empty_sample(size: u32) -> Result<IMFSample> {
    unsafe {
        let sample = MFCreateSample()?;
        sample.AddBuffer(&MFCreateMemoryBuffer(size)?)?;
        Ok(sample)
    }
}

fn bytes(sample: &IMFSample) -> Result<Vec<u8>> {
    unsafe {
        let buffer = sample.ConvertToContiguousBuffer()?;
        let (mut memory, mut size) = (std::ptr::null_mut(), 0);
        buffer.Lock(&mut memory, None, Some(&mut size))?;
        let data = std::slice::from_raw_parts(memory, size as usize).to_vec();
        buffer.Unlock()?;
        Ok(data)
    }
}

enum Output {
    Image(IMFSample),
    NewFormat,
    /// It needs more input.
    Nothing,
}

fn take_output(transform: &IMFTransform) -> Result<Output> {
    unsafe {
        let info = transform.GetOutputStreamInfo(0)?;
        let gives_sample = info.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES.0 as u32 != 0;
        let sample = if gives_sample { None } else { Some(empty_sample(info.cbSize)?) };
        let mut output =
            [MFT_OUTPUT_DATA_BUFFER { pSample: ManuallyDrop::new(sample), ..Default::default() }];
        let result = transform.ProcessOutput(0, &mut output, &mut 0);
        let [output] = output;
        drop(ManuallyDrop::into_inner(output.pEvents));
        let sample = ManuallyDrop::into_inner(output.pSample);
        match result {
            Ok(()) => Ok(Output::Image(sample.context("the codec gave no image")?)),
            Err(error) if error.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => Ok(Output::Nothing),
            Err(error) if error.code() == MF_E_TRANSFORM_STREAM_CHANGE => Ok(Output::NewFormat),
            Err(error) => Err(error.into()),
        }
    }
}
