use std::sync::mpsc::Sender;
use std::time::Duration;

use anyhow::{Result, bail};
use futures_util::{SinkExt, StreamExt};
use socket2::SockRef;
use tokio::net::TcpStream;
use tokio::sync::mpsc::Receiver;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_with_config};

use crate::Command;

const RECONNECT_DELAY: Duration = Duration::from_secs(1);
/// Going from Wi-Fi to mobile data leaves the old connection mute, without any error.
const PATIENCE: Duration = Duration::from_secs(8);
/// Android would keep several seconds of images waiting for a slow connection.
const MAX_BUFFERED_BYTES: usize = 128 * 1024;

/// Sends the packets until the capture stops, connecting again when the internet drops.
#[tokio::main(flavor = "current_thread")]
pub async fn run(url: String, mut packets: Receiver<Vec<u8>>, commands: Sender<Command>) {
    while !packets.is_closed() {
        if let Err(error) = send(&url, &mut packets, &commands).await {
            log::warn!("{error:#}");
        }
        sleep(RECONNECT_DELAY).await;
    }
}

async fn send(
    url: &str,
    packets: &mut Receiver<Vec<u8>>,
    commands: &Sender<Command>,
) -> Result<()> {
    let (mut socket, _) = timeout(PATIENCE, connect_async_with_config(url, None, true)).await??;
    SockRef::from(tcp(&socket)).set_send_buffer_size(MAX_BUFFERED_BYTES)?;

    while packets.try_recv().is_ok() {} // images from before the connection
    commands.send(Command::Refresh)?;

    loop {
        tokio::select! {
            packet = packets.recv() => match packet {
                Some(packet) => timeout(PATIENCE, socket.send(Message::binary(packet))).await??,
                None => return Ok(socket.close(None).await?),
            },
            message = socket.next() => match message {
                Some(Ok(Message::Text(_))) => commands.send(Command::Refresh)?, // the only text that the server sends
                Some(Ok(_)) => {}
                _ => bail!("the connection dropped"),
            },
        }
    }
}

fn tcp(socket: &WebSocketStream<MaybeTlsStream<TcpStream>>) -> &TcpStream {
    match socket.get_ref() {
        MaybeTlsStream::Plain(tcp) => tcp,
        MaybeTlsStream::Rustls(tls) => tls.get_ref().0,
        _ => unreachable!("Cargo.toml only turns on rustls"),
    }
}
