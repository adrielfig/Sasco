//! Puts the server on the internet: cloudflared opens a tunnel, whose address changes every time,
//! and wrangler points the fixed address (link/) to it.

use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::time::sleep;

use crate::{NO_CONSOLE, PORT, Power, Status};

const NEW_CONSOLE: u32 = 0x10;

pub async fn run(status: Arc<Mutex<Status>>) {
    let tunnel = Command::new("cloudflared")
        .args(["tunnel", "--no-autoupdate", "--url", &format!("http://localhost:{PORT}")])
        .creation_flags(NO_CONSOLE)
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn();
    let Ok(mut tunnel) = tunnel else { return stay_local(&status, "no_cloudflared") };

    let mut address = String::new();
    let mut log = BufReader::new(tunnel.stderr.take().unwrap()).lines();
    while let Ok(Some(line)) = log.next_line().await {
        let mut words = line.split_whitespace();
        if let Some(word) =
            words.find(|word| word.starts_with("https://") && word.ends_with(".trycloudflare.com"))
        {
            address = word.to_string();
        }
        if line.contains("Registered tunnel") && !address.is_empty() {
            tokio::spawn(point_fixed_address(status.clone(), std::mem::take(&mut address)));
        }
    }
    stay_local(&status, "tunnel_closed");
}

fn stay_local(status: &Mutex<Status>, problem: &'static str) {
    let mut status = status.lock().unwrap();
    status.power = Power::On;
    status.address = format!("http://localhost:{PORT}");
    status.problems.push(problem);
}

async fn point_fixed_address(status: Arc<Mutex<Status>>, address: String) {
    let output = Command::new("npx.cmd")
        .args(["--yes", "wrangler@4", "deploy", "--config", "link/wrangler.toml"])
        .args(["--var", &format!("TUNNEL:{address}")])
        .creation_flags(NO_CONSOLE)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await;
    let text = output.map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
    let text = text.unwrap_or_default();
    let fixed = text
        .split_whitespace()
        .find(|word| word.starts_with("https://") && word.ends_with(".workers.dev"));
    wait_until_open(fixed.unwrap_or(&address)).await;

    let mut status = status.lock().unwrap();
    status.power = Power::On;
    status.problems.retain(|problem| *problem != "no_fixed_address");
    if fixed.is_none() {
        status.problems.push("no_fixed_address");
    }
    status.address = fixed.unwrap_or(&address).to_string();
}

/// Cloudflare may take several minutes to make a new address work.
async fn wait_until_open(address: &str) {
    loop {
        let answer = Command::new("curl")
            .args(["--silent", "--max-time", "10", "--output", "NUL"])
            .args(["--write-out", "%{http_code}", &format!("{address}/ws")])
            .creation_flags(NO_CONSOLE)
            .kill_on_drop(true)
            .output()
            .await;
        match answer {
            // Only the server itself refuses /ws like this, for not being a WebSocket.
            Ok(answer) if answer.stdout != b"400" => sleep(Duration::from_secs(5)).await,
            _ => return,
        }
    }
}

/// Opens a console, because wrangler asks things there the first time.
pub async fn set_up_fixed_address(status: Arc<Mutex<Status>>) {
    let address = status.lock().unwrap().address.clone();
    let wrangler = "npx --yes wrangler@4";
    let steps = format!(
        "{wrangler} login && {wrangler} deploy --config link/wrangler.toml --var TUNNEL:{address} || pause"
    );
    let console =
        Command::new("cmd").args(["/c", &steps]).creation_flags(NEW_CONSOLE).status().await;
    if console.is_ok() {
        point_fixed_address(status, address).await;
    }
}
