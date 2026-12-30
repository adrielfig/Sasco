use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::{Message as Frame, WebSocket};
use tokio::sync::Notify;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::time::interval;
use tokio_util::sync::CancellationToken;

use crate::room::Rooms;

// The first byte of each packet says what it is; the kinds are those of client/src/screen.rs.
const PARTIAL_IMAGE: u8 = 0;
const FULL_IMAGE: u8 = 1;

const QUEUE: usize = 100; // packets; about 1 second

// A still and silent screen sends no packets, and Cloudflare closes idle connections.
const PING_INTERVAL: Duration = Duration::from_secs(30);

/// A shared screen: one person sends it, and the server passes it on to those who watch.
#[derive(Clone)]
pub struct Screen {
    packets: broadcast::Sender<Bytes>,
    /// Asks the person who shares for a full image.
    refresh: Arc<Notify>,
}

impl Screen {
    pub fn new() -> Screen {
        Screen { packets: broadcast::Sender::new(QUEUE), refresh: Arc::default() }
    }
}

pub fn find(rooms: &Rooms, room_id: &str, video_id: &str) -> Option<(Screen, CancellationToken)> {
    let rooms = rooms.lock().unwrap();
    let video = rooms.get(room_id)?.video.as_ref().filter(|video| video.id == video_id)?;
    Some((video.live.clone()?, video.cancel.clone()))
}

pub async fn receive(screen: Screen, mut socket: WebSocket) {
    let mut ping = interval(PING_INTERVAL);
    loop {
        let message = tokio::select! {
            packet = socket.recv() => match packet {
                Some(Ok(Frame::Binary(packet))) if !packet.is_empty() => {
                    let _ = screen.packets.send(packet);
                    continue;
                }
                Some(Ok(_)) => continue,
                _ => return,
            },
            _ = screen.refresh.notified() => Frame::Text("refresh".into()),
            _ = ping.tick() => Frame::Ping(Bytes::new()),
        };
        if socket.send(message).await.is_err() {
            return;
        }
    }
}

pub async fn watch(screen: Screen, mut socket: WebSocket) {
    let mut packets = screen.packets.subscribe();
    let mut ping = interval(PING_INTERVAL);
    // Partial images only make sense after a full one.
    let mut has_image = false;
    screen.refresh.notify_one();
    loop {
        let message = tokio::select! {
            packet = packets.recv() => match packet {
                Ok(packet) => {
                    has_image |= packet[0] == FULL_IMAGE;
                    if packet[0] == PARTIAL_IMAGE && !has_image {
                        continue;
                    }
                    Frame::Binary(packet)
                }
                // A slow connection jumps to the present instead of falling further behind.
                Err(RecvError::Lagged(_)) => {
                    packets = packets.resubscribe();
                    has_image = false;
                    screen.refresh.notify_one();
                    continue;
                }
                Err(RecvError::Closed) => return,
            },
            message = socket.recv() => match message {
                Some(Ok(_)) => continue,
                _ => return,
            },
            _ = ping.tick() => Frame::Ping(Bytes::new()),
        };
        if socket.send(message).await.is_err() {
            return;
        }
    }
}
