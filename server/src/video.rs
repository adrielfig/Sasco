use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use axum::body::Body;
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::Value;
use tokio::fs::{self, File};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncSeekExt, AsyncWriteExt, BufReader, SeekFrom};
use tokio::process::Command;
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::NO_CONSOLE;
use crate::room::{Rooms, shorten};
use crate::screen::Screen;

pub const MEDIA: &str = "media";

/// How long to wait for more data before assuming that the person gave up on the upload.
const UPLOAD_PATIENCE: Duration = Duration::from_secs(180);

const MAX_COPY_BITRATE: u64 = 5_000_000;

// Only formats that keep the video inside the file itself. A playlist
// disguised as a video would make ffmpeg read other files of this computer.
const SAFE_FORMATS: &str = "mov,matroska,avi,mpegts,mpeg,asf,flv,ogg";

#[derive(Default, Serialize)]
pub struct Video {
    pub id: String,
    /// The name of the file, or of who is sharing the screen. YouTube tells the title to the client.
    title: String,
    status: &'static str,
    step: &'static str,
    progress: u8,
    /// Only for files: YouTube tells the duration to the client, and a screen is live.
    pub duration: Option<f64>,
    youtube: Option<String>,
    /// Who is sharing the screen.
    pub screen: Option<u32>,
    /// Like `step`, a key of client/texts.
    error: Option<String>,
    #[serde(skip)]
    upload: Option<mpsc::Sender<Chunk>>,
    #[serde(skip)]
    pub live: Option<Screen>,
    #[serde(skip)]
    pub cancel: CancellationToken,
}

pub struct Chunk {
    start: u64,
    body: Body,
    done: oneshot::Sender<()>,
}

struct Job {
    rooms: Rooms,
    room_id: String,
    video_id: String,
}

impl Video {
    /// The video plays in the YouTube player of each client; only the id is kept here.
    pub fn from_youtube(id: &str) -> Video {
        Video {
            id: Uuid::new_v4().to_string(),
            status: "ready",
            youtube: Some(id.to_string()),
            ..Video::default()
        }
    }

    pub fn from_screen(member_id: u32, name: &str) -> Video {
        Video {
            id: Uuid::new_v4().to_string(),
            title: name.to_string(),
            status: "ready",
            screen: Some(member_id),
            live: Some(Screen::new()),
            ..Video::default()
        }
    }
}

/// Starts an upload and prepares the video in the background. Returns `None` if there is no such room.
pub fn start_upload(rooms: &Rooms, room_id: &str, title: &str, size: u64) -> Option<String> {
    let mut all_rooms = rooms.lock().unwrap();
    let room = all_rooms.get_mut(room_id)?;

    let id = Uuid::new_v4().to_string();
    let cancel = CancellationToken::new();
    let (upload, chunks) = mpsc::channel(1);
    room.set_video(Video {
        id: id.clone(),
        title: shorten(title, 200),
        status: "processing",
        step: "uploading",
        upload: Some(upload),
        cancel: cancel.clone(),
        ..Video::default()
    });

    let job = Job { rooms: rooms.clone(), room_id: room_id.to_string(), video_id: id.clone() };
    tokio::spawn(async move {
        let result = cancel.run_until_cancelled(prepare(&job, chunks, size)).await;
        match result {
            Some(Ok(duration)) => job.finish(duration),
            Some(Err(error)) => {
                eprintln!("Could not prepare the video: {error:#}");
                job.update(|video| {
                    video.status = "error";
                    video.error = Some(error.to_string());
                });
                delete_files(job.video_id).await;
            }
            None => {}
        }
    });
    Some(id)
}

pub fn find_upload(rooms: &Rooms, room_id: &str, video_id: &str) -> Option<mpsc::Sender<Chunk>> {
    let rooms = rooms.lock().unwrap();
    let video = rooms.get(room_id)?.video.as_ref()?;
    if video.id == video_id { video.upload.clone() } else { None }
}

/// Returns `false` if the piece was not fully written and has to be sent again.
pub async fn send_chunk(upload: mpsc::Sender<Chunk>, start: u64, body: Body) -> bool {
    let (done, written) = oneshot::channel();
    upload.send(Chunk { start, body, done }).await.is_ok() && written.await.is_ok()
}

impl Job {
    fn update(&self, change: impl FnOnce(&mut Video)) {
        let mut rooms = self.rooms.lock().unwrap();
        let Some(room) = rooms.get_mut(&self.room_id) else { return };
        let before = room.video_message();
        match &mut room.video {
            Some(video) if video.id == self.video_id => change(video),
            _ => return,
        }
        let after = room.video_message();
        if after != before {
            room.broadcast(after);
        }
    }

    fn set_progress(&self, percent: f64) {
        self.update(|video| video.progress = percent as u8);
    }

    fn finish(&self, duration: f64) {
        self.update(|video| {
            video.status = "ready";
            video.duration = Some(duration);
        });
        let mut rooms = self.rooms.lock().unwrap();
        if let Some(room) = rooms.get_mut(&self.room_id)
            && room.video.as_ref().is_some_and(|video| video.id == self.video_id)
        {
            room.rewind();
        }
    }
}

async fn prepare(job: &Job, chunks: mpsc::Receiver<Chunk>, size: u64) -> Result<f64> {
    let dir = Path::new(MEDIA).join(&job.video_id);
    fs::create_dir(&dir).await?;

    let file = save_upload(job, chunks, size, &dir).await.context("upload_interrupted")?;

    job.update(|video| {
        video.step = "preparing";
        video.upload = None;
        video.progress = 0;
    });
    let duration = convert(job, &file, &dir.join("video.mp4")).await?;
    fs::remove_file(file).await?;
    Ok(duration)
}

async fn save_upload(
    job: &Job,
    mut chunks: mpsc::Receiver<Chunk>,
    size: u64,
    dir: &Path,
) -> Result<PathBuf> {
    let path = dir.join("source");
    let mut file = File::create(&path).await?;
    let mut received = 0;
    while received < size {
        let chunk = timeout(UPLOAD_PATIENCE, chunks.recv()).await?.context("envio fechado")?;
        // A repeated piece is normal when the answer gets lost; a gap in the file is not.
        if chunk.start > received {
            continue;
        }
        match write_chunk(job, &mut file, chunk.start, chunk.body, size).await {
            Ok(end) => {
                received = received.max(end);
                let _ = chunk.done.send(());
            }
            Err(error) => eprintln!("A piece of the upload failed: {error:#}"),
        }
    }
    Ok(path)
}

async fn write_chunk(job: &Job, file: &mut File, start: u64, body: Body, size: u64) -> Result<u64> {
    file.seek(SeekFrom::Start(start)).await?;
    let mut data = body.into_data_stream();
    let mut end = start;
    while let Some(bytes) = timeout(UPLOAD_PATIENCE, data.next()).await? {
        let bytes = bytes?;
        end += bytes.len() as u64;
        if end > size {
            bail!("veio mais do que o tamanho combinado");
        }
        file.write_all(&bytes).await?;
        job.set_progress(end as f64 / size as f64 * 100.0);
    }
    file.flush().await?;
    Ok(end)
}

pub fn youtube_id(url: &str) -> Option<&str> {
    if !url.contains("youtube.com/") && !url.contains("youtu.be/") {
        return None;
    }
    ["youtu.be/", "?v=", "&v=", "/shorts/", "/live/", "/embed/"]
        .iter()
        .find_map(|marker| url.split_once(marker)?.1.get(..11))
        .filter(|id| id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

/// Makes an MP4 that every client plays and returns its duration in seconds. Only encodes again
/// what it has to, because copying takes seconds and encoding a film takes far longer.
async fn convert(job: &Job, source: &Path, output: &Path) -> Result<f64> {
    let info = probe(source).await.context("not_a_video")?;
    let streams = info["streams"].as_array().context("not_a_video")?;
    let video = streams
        .iter()
        .find(|s| s["codec_type"] == "video" && s["disposition"]["attached_pic"] != 1)
        .context("only_sound")?;
    let audio = streams.iter().find(|s| s["codec_type"] == "audio");

    let duration = number(&info["format"]["duration"]).unwrap_or(0.0);
    let bitrate = number(&info["format"]["bit_rate"]).unwrap_or(f64::MAX);
    let copy_video = video["codec_name"] == "h264"
        && video["pix_fmt"] == "yuv420p"
        && bitrate <= MAX_COPY_BITRATE as f64;

    let mut command = Command::new("ffmpeg");
    command
        .args(["-v", "error", "-nostdin", "-y", "-format_whitelist", SAFE_FORMATS, "-i"])
        .arg(source)
        .args(["-map", &format!("0:{}", video["index"])]);
    if copy_video {
        command.args(["-c:v", "copy"]);
    } else {
        command
            .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "23", "-pix_fmt", "yuv420p"])
            .args(["-maxrate", "3M", "-bufsize", "6M"])
            .args(["-vf", "scale=-2:'trunc(min(720,ih)/2)*2'"]);
    }
    if let Some(audio) = audio {
        command.args(["-map", &format!("0:{}", audio["index"])]);
        if audio["codec_name"] == "aac" && audio["channels"].as_u64() <= Some(2) {
            command.args(["-c:a", "copy"]);
        } else {
            command.args(["-c:a", "aac", "-ac", "2", "-b:a", "160k"]);
        }
    }
    command.args(["-movflags", "+faststart", "-progress", "pipe:1"]).arg(output);

    run(command, |line| {
        if let Some(time) = line.strip_prefix("out_time_us=")
            && duration > 0.0
        {
            let seconds = time.parse().unwrap_or(0.0) / 1_000_000.0;
            job.set_progress((seconds / duration * 100.0).min(100.0));
        }
    })
    .await
    .context("convert_failed")?;

    // Recordings of browsers do not have the duration; the finished MP4 always does.
    number(&probe(output).await?["format"]["duration"]).context("convert_failed")
}

async fn probe(file: &Path) -> Result<Value> {
    let mut command = Command::new("ffprobe");
    command
        .args(["-v", "error", "-format_whitelist", SAFE_FORMATS])
        .args(["-show_format", "-show_streams", "-of", "json"])
        .arg(file);
    let mut json = String::new();
    run(command, |line| json.push_str(line)).await?;
    Ok(serde_json::from_str(&json)?)
}

pub fn has_ffmpeg() -> bool {
    let mut command = std::process::Command::new("ffmpeg");
    command.arg("-version").creation_flags(NO_CONSOLE).output().is_ok()
}

// ffprobe writes numbers as text.
fn number(value: &Value) -> Option<f64> {
    value.as_str()?.parse().ok()
}

async fn run(mut command: Command, mut on_line: impl FnMut(&str)) -> Result<()> {
    let program = command.as_std().get_program().to_string_lossy().into_owned();
    let mut child = command
        .creation_flags(NO_CONSOLE)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .with_context(|| format!("{program} did not open"))?;

    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut stderr = child.stderr.take().unwrap();
    let mut errors = Vec::new();
    let read_lines = async {
        while let Some(line) = lines.next_line().await? {
            on_line(&line);
        }
        Ok(())
    };
    tokio::try_join!(read_lines, stderr.read_to_end(&mut errors))?;

    if child.wait().await?.success() {
        Ok(())
    } else {
        Err(anyhow!("{program}: {}", String::from_utf8_lossy(&errors).trim()))
    }
}

/// Tries a few times, because Windows does not delete a file that is still in use.
pub async fn delete_files(video_id: String) {
    let dir = Path::new(MEDIA).join(video_id);
    for _ in 0..30 {
        if fs::remove_dir_all(&dir).await.is_ok() || !dir.exists() {
            return;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    eprintln!("Could not delete {}", dir.display());
}
