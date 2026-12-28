<div align="center">

<img src="assets/sasco.png" width="96" alt="">

# Sasco

Watch videos together with friends who are far away, in a room that opens with a link.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](LICENSE)

<b>English</b> · <a href="docs/README.de.md">Deutsch</a> · <a href="docs/README.es.md">Español</a> · <a href="docs/README.fr.md">Français</a> · <a href="docs/README.pt-BR.md">Português (Brasil)</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a> · <a href="docs/README.ko.md">한국어</a>

<img src="assets/preview/en.png" width="720" alt="The room in Sasco: the video, the people and the chat">

**[Download](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## Features

- **Rooms by link.** Open a room, send the link, and whoever has it can enter. There are no accounts. A room that stays empty for 10 minutes is erased, along with its video.
- **Everyone at the same point.** Anyone can play, pause and jump, and it happens for the whole room. Small differences go away with a slight change of speed, without a jump in the picture.
- **Your files or YouTube.** Send a video of up to 10 GB, and Sasco converts only what browsers cannot play. YouTube links play in the official player.
- **Share your screen.** With picture and sound, from Chrome or Edge on a computer, or from the app on Android.
- **Voice and chat.** Talk while you watch, with a separate volume for each person. In full screen, the people and the chat go on top of the video.
- **An Android app.** Phones do not let websites capture the screen, so the website offers its own app. The capture, the encoding and the sending are written in Rust.
- **A window for the server.** Turn it on and off, copy the link, and see which rooms are open and who is in them.
- **Made for home internet.** Those with a slow connection skip images instead of falling behind, and an upload goes on after the internet drops.
- **A fixed link, without a domain.** It runs on your computer, behind a free Cloudflare account, without opening ports on your router.
- **8 languages.** English, German, Spanish, French, Portuguese, Chinese, Japanese and Korean. The website and the app follow the language of the device, or the one you choose, and everyone in a room reads it in their own.

## Getting started

You need a PC with 64-bit Windows. Install the programs that Sasco uses:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Download `Sasco.zip` from the [latest release](https://github.com/adrielfig/Sasco/releases/latest), extract it and open `sasco.exe`.
2. Click **Turn on**, then **Open**. Create a room and send its link.
3. To have the same link every time, click **Set up the fixed link** and sign in to [Cloudflare](https://dash.cloudflare.com/sign-up). The account is free.

FFmpeg plays video files, cloudflared opens the link and Node.js is only for the fixed link. Tested on Windows 10. The program is not signed, so Windows may show a warning the first time.

## Android app

It works on 64-bit phones with Android 10 or newer. To build it, install [Android Studio](https://developer.android.com/studio) with the NDK, and give the address of your website:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

The website then offers the app to those who enter from an Android phone. The first build creates the key `android/sasco.keystore`: keep a copy of it, because without it you cannot update the app of those who already have it.

The app looks for new versions on GitHub and offers to update itself. The new file comes from your website, so build the app again after each release.

## Good to know

- Rooms are kept only in memory. Closing the server erases the rooms and the videos.
- Files, voice and shared screens go through your computer and use its upload. A shared screen takes about 3 Mbps for each person watching.
- Some apps do not let their picture or sound be captured, and some YouTube videos do not play outside YouTube.
- Anyone with the link of a room can enter it, and anyone with the address of your website can open a room.

## Build from source

You need [Rust](https://rustup.rs) 1.89 or newer and the Visual Studio C++ build tools.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| Where | What |
| --- | --- |
| [`src/`](src) | The server: rooms, uploads, voice and screens |
| [`public/`](public) | The website, without frameworks or a build step |
| [`android/src/`](android/src) | Capture, encoding and sending of the phone's screen, in Rust |
| [`android/java/`](android/java) | The window and the service that Android requires in Java |
| [`link/`](link) | The fixed link, which runs on Cloudflare |
| [`panel/`](panel) | The window of the server |

To add a language, write its block in [`public/i18n.js`](public/i18n.js).

## License

[MIT](LICENSE): use, change, share and sell it freely, keeping the copyright notice.
