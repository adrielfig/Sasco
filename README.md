<div align="center">

<img src="assets/sasco.png" width="96" alt="">

# Sasco

Watch videos together with friends who are far away, in a room that opens with a code.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](LICENSE)

<b>English</b> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.ko.md">한국어</a>

<img src="assets/preview/en.png" width="720" alt="The room in Sasco: the video, the people and the chat">

**[Download](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco has two programs. The **server** runs on the computer of one person and keeps the rooms. The **client** is what everyone opens to enter them, on Windows or on an Android phone.

## Features

- **Rooms by code.** Create a room and send its code, like `K7QPM-3XWRA`. Whoever has it can enter. There are no accounts. A room that stays empty for 10 minutes is erased, along with its video.
- **Everyone at the same point.** Anyone can play, pause and jump, and it happens for the whole room. Small differences go away with a slight change of speed, without a jump in the picture. Jump back or forward 10 seconds with <kbd>J</kbd> and <kbd>K</kbd>, or with two taps on the phone.
- **Your files or YouTube.** Send a video of up to 10 GB, and Sasco converts only what Windows may not play. YouTube links play in the official player.
- **Share your screen.** The whole screen or one window, with picture and sound.
- **Voice and chat.** Talk while you watch, without echo and with a separate volume for each person. Choose which speaker and microphone to use, and turn someone up to 200%.
- **Cameras.** Turn yours on and see the others beside the film. In full screen, they stay in a corner.
- **A native client.** Written in Rust with the controls, the player and the codecs that Windows already has. A WebView only exists while the room watches YouTube, because its official player is a web page. It tells you when there is a new version.
- **An Android app.** The same rooms, with the video, the voice and the chat. It also shares the screen of the phone, and it updates itself.
- **A window for the server.** Turn it on and off, copy its address, and see which rooms are open, who is in them, and the errors that the clients had.
- **Made for home internet.** Those with a slow connection skip images instead of falling behind, an upload goes on after the internet drops, and the client enters the room again by itself.
- **A fixed address, without a domain.** The server runs on your computer, behind a free Cloudflare account, without opening ports on your router.
- **8 languages.** English, German, Spanish, French, Portuguese, Chinese, Japanese and Korean. Everyone in a room reads it in their own.

## Getting started

### Client

1. Download `sasco-client.exe` from the [latest release](https://github.com/adrielfig/Sasco/releases/latest) and open it. There is nothing to install.
2. Type your name. The client of the releases already knows the server of the author.
3. Type the code of a room to enter it, or create one and send its code.

### Android

Download `sasco.apk` from the [latest release](https://github.com/adrielfig/Sasco/releases/latest) on a phone with Android 10 or newer, open it and allow the installation. Then it works like the client.

### Server

Only one person needs it, on a PC with 64-bit Windows. Install the programs that it uses:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Download `sasco-server.zip` from the [latest release](https://github.com/adrielfig/Sasco/releases/latest), extract it and open `sasco-server.exe`.
2. Click **Turn on**. Your friends need [a client made for the address](#build-from-source) that appears.
3. To have the same address every time, click **Set up the fixed address** and sign in to [Cloudflare](https://dash.cloudflare.com/sign-up). The account is free.

FFmpeg prepares video files, cloudflared opens the address and Node.js is only for the fixed address.

Tested on Windows 10. The programs are not signed, so Windows may show a warning the first time.

## Good to know

- Rooms are kept only in memory. Closing the server erases the rooms and the videos.
- Files, voice and shared screens go through the computer of the server and use its upload. A shared screen takes about 3 Mbps for each person watching. A camera takes about 0.4 Mbps.
- Some programs do not let their picture be captured, and some YouTube videos do not play outside YouTube.
- Anyone with the address of your server can create rooms in it.
- Version 2 replaced the website, which is still in [version 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1). The server, the client and the app need to be of the same version.

## Build from source

You need [Rust](https://rustup.rs) 1.89 or newer and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

The client and the app of the releases only enter the server of the author. To give your friends a client that enters yours, leave its address in it:

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

For the Android app, install [Android Studio](https://developer.android.com/studio) with the NDK. The address is optional here too:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

A client or an app with an address inside gets its updates from that server: leave `sasco-client.exe` and `sasco.apk` beside `sasco-server.exe`. The first build creates the key `android/sasco.keystore`. Keep a copy of it, because without it you cannot update the app of those who already have it.

| Where | What |
| --- | --- |
| [`client/src/`](client/src) | The client: window, player, voice and shared screens |
| [`client/texts/`](client/texts) | What the client says, in each language |
| [`server/src/`](server/src) | The server: rooms, uploads, voice and screens |
| [`server/panel/`](server/panel) | The window of the server |
| [`android/page/`](android/page) | What the Android app shows |
| [`android/src/`](android/src) | Capture and sending of the phone's screen, in Rust |
| [`link/`](link) | The fixed address, which runs on Cloudflare |

To add a language, write its file in [`client/texts/`](client/texts) and [`android/texts/`](android/texts), its line in [`client/src/texts.rs`](client/src/texts.rs) and [`android/page/i18n.js`](android/page/i18n.js) and its block in [`server/panel/i18n.js`](server/panel/i18n.js).

## License

[MIT](LICENSE): use, change, share and sell it freely, keeping the copyright notice.
