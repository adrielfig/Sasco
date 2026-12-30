//! What the clients reach: the rooms, the uploads, the videos, the screens and the cameras.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ws::{Message as Frame, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, post, put};
use axum::serve::ListenerExt;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::json;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};

use crate::room::{self, Message, Rooms};
use crate::video::{self, MEDIA};
use crate::{PORT, screen};

const MAX_UPLOAD_GB: u64 = 10; // also written in client/texts
/// The clients count on these pings to notice a dead connection (client/src/connection.rs and android/page/app.js).
const PING_INTERVAL: Duration = Duration::from_secs(10);
const VOICE_QUEUE: usize = 50;
const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;

/// Only this computer reaches the port; everyone else comes through the tunnel.
pub async fn listen() -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", PORT)).await
}

pub async fn run(listener: TcpListener, rooms: Rooms) -> std::io::Result<()> {
    let listener = listener.tap_io(|tcp| {
        // Otherwise the system holds small packets back, which delays the voice.
        let _ = tcp.set_nodelay(true);
    });

    // Rooms only exist in memory, so the videos of the last run are of no use.
    let _ = std::fs::remove_dir_all(MEDIA);
    std::fs::create_dir_all(MEDIA)?;

    tokio::spawn(room::close_empty_rooms(rooms.clone()));

    let app = Router::new()
        .route("/ws", any(connect))
        .route("/api/salas/{room}/video", post(start_upload))
        .route("/api/salas/{room}/video/{id}", put(upload_chunk))
        .route("/api/salas/{room}/tela/{id}/enviar", any(send_screen))
        .route("/api/salas/{room}/tela/{id}/assistir", any(watch_screen))
        .nest_service("/media", ServeDir::new(MEDIA))
        // Whoever built the clients for this server leaves their files here, for the updates
        // (client/src/update.rs and android/java/app/sasco/Update.java).
        .route_service("/sasco-client.exe", ServeFile::new("sasco-client.exe"))
        .route_service("/sasco.apk", ServeFile::new("sasco.apk"))
        .layer(CorsLayer::permissive()) // the page of the Android app does not come from here
        .with_state(rooms);

    axum::serve(listener, app).await
}

#[derive(Deserialize)]
struct NewUpload {
    nome: String,
    tamanho: u64,
}

/// Starts an upload and returns the id of the video. The file follows in pieces,
/// because Cloudflare refuses more than 100 MB at once.
async fn start_upload(
    State(rooms): State<Rooms>,
    Path(room): Path<String>,
    Query(upload): Query<NewUpload>,
) -> (StatusCode, String) {
    if upload.tamanho == 0 {
        return (StatusCode::BAD_REQUEST, "empty_file".into());
    }
    if upload.tamanho > MAX_UPLOAD_GB * 1024 * 1024 * 1024 {
        return (StatusCode::PAYLOAD_TOO_LARGE, "file_too_large".into());
    }
    match video::start_upload(&rooms, &room, &upload.nome, upload.tamanho) {
        Some(id) => (StatusCode::OK, id),
        None => (StatusCode::NOT_FOUND, "room_not_found".into()),
    }
}

#[derive(Deserialize)]
struct ChunkPosition {
    inicio: u64,
}

async fn upload_chunk(
    State(rooms): State<Rooms>,
    Path((room, id)): Path<(String, String)>,
    Query(position): Query<ChunkPosition>,
    body: Body,
) -> StatusCode {
    let Some(upload) = video::find_upload(&rooms, &room, &id) else { return StatusCode::NOT_FOUND };
    if video::send_chunk(upload, position.inicio, body).await {
        StatusCode::OK
    } else {
        StatusCode::CONFLICT
    }
}

async fn send_screen(
    State(rooms): State<Rooms>,
    Path((room, id)): Path<(String, String)>,
    upgrade: WebSocketUpgrade,
) -> Response {
    let Some((screen, cancel)) = screen::find(&rooms, &room, &id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    upgrade.max_message_size(MAX_IMAGE_BYTES).on_upgrade(async move |socket| {
        cancel.run_until_cancelled(screen::receive(screen, socket)).await;
    })
}

async fn watch_screen(
    State(rooms): State<Rooms>,
    Path((room, id)): Path<(String, String)>,
    upgrade: WebSocketUpgrade,
) -> Response {
    let Some((screen, cancel)) = screen::find(&rooms, &room, &id) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    upgrade.on_upgrade(async move |socket| {
        cancel.run_until_cancelled(screen::watch(screen, socket)).await;
    })
}

async fn connect(State(rooms): State<Rooms>, upgrade: WebSocketUpgrade) -> Response {
    upgrade.max_message_size(256 * 1024).on_upgrade(|socket| serve_member(rooms, socket))
}

async fn serve_member(rooms: Rooms, mut socket: WebSocket) {
    let Some(Ok(Frame::Text(text))) = socket.recv().await else { return };
    let Ok(Message::Join { room, room_name, name }) = serde_json::from_str(&text) else { return };

    let (sender, mut outbox) = mpsc::unbounded_channel();
    let (voice_sender, mut voice) = mpsc::channel(VOICE_QUEUE);
    let Some((room, member)) = room::join(&rooms, &room, &room_name, &name, sender, voice_sender)
    else {
        let error = json!({ "type": "error", "text": "room_not_found" }).to_string();
        let _ = socket.send(Frame::Text(error.into())).await;
        return;
    };

    let (mut sink, mut stream) = socket.split();
    let send = async {
        let mut ping = tokio::time::interval(PING_INTERVAL);
        loop {
            let frame = tokio::select! {
                Some(text) = outbox.recv() => Frame::Text(text.into()),
                Some(audio) = voice.recv() => Frame::Binary(audio),
                _ = ping.tick() => {
                    let _ = sink.send(Frame::Ping(Default::default())).await;
                    Frame::Text(r#"{"type":"ping"}"#.into()) // the page of the Android app does not see the other one
                }
            };
            if sink.send(frame).await.is_err() {
                break;
            }
        }
    };
    let receive = async {
        // The client answers every ping, so a long silence means a dead connection.
        while let Ok(Some(Ok(frame))) = timeout(PING_INTERVAL * 3, stream.next()).await {
            match frame {
                Frame::Text(text) => {
                    if let Ok(message) = serde_json::from_str(&text) {
                        room::handle(&rooms, &room, member, message);
                    }
                }
                Frame::Binary(audio) => room::relay_voice(&rooms, &room, member, &audio),
                _ => {}
            }
        }
    };
    tokio::select! {
        _ = send => {}
        _ = receive => {}
    }
    room::leave(&rooms, &room, member);
}
