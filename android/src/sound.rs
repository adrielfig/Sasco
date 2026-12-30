use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use jni::{Env, bind_java_type};
use ndk::media::media_codec::{
    DequeuedInputBufferResult, DequeuedOutputBufferInfoResult::Buffer, MediaCodec,
    MediaCodecDirection,
};
use ndk::media::media_format::MediaFormat;
use tokio::sync::mpsc::Sender;

use crate::{CODEC_CONFIG, MediaProjection, SOUND, packet};

const CODEC: &str = "audio/opus";
const BITRATE: i32 = 128_000;
const SAMPLE_RATE: i32 = 48_000;
const CHUNK: usize = 3840; // bytes in 20 ms of 16-bit stereo
const CHUNK_DURATION: Duration = Duration::from_millis(20);
const RECORD_BUFFER: i32 = 96_000; // half a second, so that a hiccup does not lose sound

// Constants of android.media
const USAGE_UNKNOWN: i32 = 0;
const USAGE_MEDIA: i32 = 1;
const USAGE_GAME: i32 = 14;
const PCM_16BIT: i32 = 2;
const STEREO: i32 = 12;
const BLOCKING: i32 = 0;

bind_java_type! {
    Process => android.os.Process,
    methods { static fn my_uid() -> jint },
}
bind_java_type! { CaptureConfig => android.media.AudioPlaybackCaptureConfiguration }
bind_java_type! {
    CaptureConfigBuilder => "android.media.AudioPlaybackCaptureConfiguration$Builder",
    type_map = {
        MediaProjection => android.media.projection.MediaProjection,
        CaptureConfig => android.media.AudioPlaybackCaptureConfiguration,
    },
    constructors { fn new(projection: MediaProjection) },
    methods {
        fn add_matching_usage(usage: jint) -> CaptureConfigBuilder,
        fn exclude_uid(uid: jint) -> CaptureConfigBuilder,
        fn build() -> CaptureConfig,
    },
}
bind_java_type! { AudioFormat => android.media.AudioFormat }
bind_java_type! {
    AudioFormatBuilder => "android.media.AudioFormat$Builder",
    type_map = { AudioFormat => android.media.AudioFormat },
    constructors { fn new() },
    methods {
        fn set_encoding(encoding: jint) -> AudioFormatBuilder,
        fn set_sample_rate(rate: jint) -> AudioFormatBuilder,
        fn set_channel_mask(mask: jint) -> AudioFormatBuilder,
        fn build() -> AudioFormat,
    },
}
bind_java_type! {
    AudioRecord => android.media.AudioRecord,
    methods {
        fn start_recording(),
        fn read(buffer: JByteBuffer, size: jint, mode: jint) -> jint,
        fn release(),
    },
}
bind_java_type! {
    AudioRecordBuilder => "android.media.AudioRecord$Builder",
    type_map = {
        AudioFormat => android.media.AudioFormat,
        AudioRecord => android.media.AudioRecord,
        CaptureConfig => android.media.AudioPlaybackCaptureConfiguration,
    },
    constructors { fn new() },
    methods {
        fn set_audio_format(format: AudioFormat) -> AudioRecordBuilder,
        fn set_buffer_size_in_bytes(size: jint) -> AudioRecordBuilder,
        fn set_audio_playback_capture_config(config: CaptureConfig) -> AudioRecordBuilder,
        fn build() -> AudioRecord,
    },
}

/// Sends the sound of the other apps. The one of Sasco itself is left out,
/// or everyone would hear their own voice back.
pub fn run(
    env: &mut Env,
    projection: &MediaProjection,
    packets: &Sender<Vec<u8>>,
    running: &AtomicBool,
) -> Result<()> {
    let encoder = start_encoder()?;
    let record = start_recording(env, projection)?;
    let mut samples = [0; CHUNK];
    let java_samples = unsafe { env.new_direct_byte_buffer(samples.as_mut_ptr(), CHUNK)? };
    let mut time = 0;

    while running.load(Ordering::Relaxed) {
        let size = record.read(env, &java_samples, CHUNK as i32, BLOCKING)?;
        ensure!(size == CHUNK as i32, "Android stopped giving the sound ({size})");

        if let DequeuedInputBufferResult::Buffer(mut input) =
            encoder.dequeue_input_buffer(CHUNK_DURATION)?
        {
            input.buffer_mut()[..CHUNK].write_copy_of_slice(&samples);
            encoder.queue_input_buffer(input, 0, CHUNK, time, 0)?;
        }
        time += CHUNK_DURATION.as_micros() as u64;

        while let Buffer(output) = encoder.dequeue_output_buffer(Duration::ZERO)? {
            if output.info().flags() & CODEC_CONFIG == 0 {
                // A full queue means a slow connection: losing a piece is better than falling behind.
                let _ = packets.try_send(packet(
                    SOUND,
                    output.info().presentation_time_us(),
                    output.buffer(),
                ));
            }
            encoder.release_output_buffer(output, false)?;
        }
    }
    Ok(record.release(env)?)
}

fn start_recording<'local>(
    env: &mut Env<'local>,
    projection: &MediaProjection,
) -> Result<AudioRecord<'local>> {
    let config = CaptureConfigBuilder::new(env, projection)?;
    for usage in [USAGE_MEDIA, USAGE_GAME, USAGE_UNKNOWN] {
        config.add_matching_usage(env, usage)?;
    }
    let uid = Process::my_uid(env)?;
    config.exclude_uid(env, uid)?;
    let config = config.build(env)?;

    let format = AudioFormatBuilder::new(env)?;
    format.set_encoding(env, PCM_16BIT)?;
    format.set_sample_rate(env, SAMPLE_RATE)?;
    format.set_channel_mask(env, STEREO)?;
    let format = format.build(env)?;

    let record = AudioRecordBuilder::new(env)?;
    record.set_audio_format(env, format)?;
    record.set_buffer_size_in_bytes(env, RECORD_BUFFER)?;
    record.set_audio_playback_capture_config(env, config)?;
    let record = record.build(env)?;
    record.start_recording(env)?;
    Ok(record)
}

fn start_encoder() -> Result<MediaCodec> {
    let mut format = MediaFormat::new();
    format.set_str("mime", CODEC);
    format.set_i32("sample-rate", SAMPLE_RATE);
    format.set_i32("channel-count", 2);
    format.set_i32("bitrate", BITRATE);

    let encoder =
        MediaCodec::from_encoder_type(CODEC).context("this phone does not encode Opus")?;
    encoder.configure(&format, None, MediaCodecDirection::Encoder)?;
    encoder.start()?;
    Ok(encoder)
}
