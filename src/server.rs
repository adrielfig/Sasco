//! What people reach through the link: the pages, the rooms, the uploads and the screens.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::ws::{Message as Frame, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{any, get, post, put};
use axum::serve::ListenerExt;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::room::{self, Message, Rooms};
use crate::video::{self, MEDIA};
use crate::{PORT, screen};

const MAX_UPLOAD_GB: u64 = 10; // also written in public/i18n.js
const PUBLIC: &str = "public";
/// The preview text in `index.html`, replaced by the people in the room when the link is of a room.
const HOME_DESCRIPTION: &str = "Assista a vídeos junto com seus amigos.";
const PING_INTERVAL: Duration = Duration::from_secs(30);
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

    // Otherwise Cloudflare keeps the js and css for 4 hours, even after an update.
    let no_cache = SetResponseHeaderLayer::overriding(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );

    let app = Router::new()
        .route("/sala/{room}", get(room_page))
        .fallback_service(ServeDir::new(PUBLIC))
        .layer(no_cache)
        .route("/ws", any(connect))
        .route("/api/salas/{room}/video", post(start_upload))
        .route("/api/salas/{room}/video/{id}", put(upload_chunk))
        .route("/api/salas/{room}/tela/{id}/enviar", any(send_screen))
        .route("/api/salas/{room}/tela/{id}/assistir", any(watch_screen))
        .nest_service("/media", ServeDir::new(MEDIA))
        .with_state(rooms);

    axum::serve(listener, app).await
}

/// The same page for everyone, with the name of the room and who is in it for link previews.
async fn room_page(
    State(rooms): State<Rooms>,
    Path(room): Path<String>,
) -> Result<Html<String>, StatusCode> {
    let page = tokio::fs::read_to_string(format!("{PUBLIC}/index.html"))
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let Some((name, members)) = room::preview(&rooms, &room) else { return Ok(Html(page)) };
    Ok(Html(
        page.replace(
            r#"og:title" content="Sasco""#,
            &format!(r#"og:title" content="{}""#, escape_html(&name)),
        )
        .replace(HOME_DESCRIPTION, &escape_html(&members)),
    ))
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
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
    let Some(member) = room::join(&rooms, &room, &room_name, &name, sender, voice_sender) else {
        return;
    };

    let (mut sink, mut stream) = socket.split();
    let send = async {
        let mut ping = tokio::time::interval(PING_INTERVAL);
        loop {
            let frame = tokio::select! {
                Some(text) = outbox.recv() => Frame::Text(text.into()),
                Some(audio) = voice.recv() => Frame::Binary(audio),
                _ = ping.tick() => Frame::Ping(Default::default()),
            };
            if sink.send(frame).await.is_err() {
                break;
            }
        }
    };
    let receive = async {
        // The browser answers every ping, so a long silence means a dead connection.
        while let Ok(Some(Ok(frame))) = timeout(PING_INTERVAL * 2, stream.next()).await {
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
