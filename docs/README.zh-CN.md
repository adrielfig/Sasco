<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

和远方的朋友一起看视频，用一个代码就能打开房间。

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/zh-CN.png" width="720" alt="Sasco 的房间：视频、成员和聊天">

**[下载](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco 有两个程序。**服务器**在一个人的电脑上运行，负责保存房间。**客户端**是大家用来进入房间的程序，可在 Windows 或 Android 手机上使用。

## 功能

- **用代码进房间。** 创建房间并发送代码，例如 `K7QPM-3XWRA`。有代码的人就能进入，不需要账户。房间空置 10 分钟后会连同视频一起删除。
- **所有人进度一致。** 任何人都可以播放、暂停和跳转，对整个房间生效。微小的差距通过轻微调整速度来消除，画面不会跳动。按 <kbd>J</kbd> 和 <kbd>K</kbd>，或在手机上双击，即可后退或前进 10 秒。
- **自己的文件或 YouTube。** 可发送最大 10 GB 的视频，Sasco 只转换 Windows 可能无法播放的部分。YouTube 链接在官方播放器中播放。
- **共享屏幕。** 整个屏幕或一个窗口，包括画面和声音。
- **语音和聊天。** 边看边聊，没有回声，每个人都有单独的音量。可以选择使用哪个扬声器和麦克风，还能把某个人的音量调到 200%。
- **摄像头。** 打开你的摄像头，在影片旁边看到其他人。全屏时，画面会留在一角。
- **原生客户端。** 用 Rust 编写，使用 Windows 自带的控件、播放器和编解码器。只有在房间观看 YouTube 时才有 WebView，因为官方播放器是网页。有新版本时会提醒你。
- **Android 应用。** 同样的房间，有视频、语音和聊天。它还能共享手机屏幕，并会自动更新。
- **服务器窗口。** 开启和关闭服务器、复制地址，并查看打开的房间、其中的人以及客户端发生的错误。
- **为家庭网络而做。** 连接慢的人会跳过部分画面而不是越来越落后，断网后上传会继续，客户端也会自动回到房间。
- **固定地址，无需域名。** 服务器在你的电脑上运行，通过免费的 Cloudflare 账户访问，不用在路由器上开放端口。
- **8 种语言。** 英语、德语、西班牙语、法语、葡萄牙语、中文、日语和韩语。房间里的每个人都看到自己的语言。

## 开始使用

### 客户端

1. 从[最新版本](https://github.com/adrielfig/Sasco/releases/latest)下载 `sasco-client.exe` 并打开，无需安装。
2. 输入你的名字。发布版的客户端已经知道作者的服务器。
3. 输入房间代码进入，或者创建房间并发送代码。

### Android

在 Android 10 或更新的手机上，从[最新版本](https://github.com/adrielfig/Sasco/releases/latest)下载 `sasco.apk`，打开并允许安装。之后用法与客户端相同。

### 服务器

只需要一个人在 64 位 Windows 电脑上运行。请安装它使用的程序：

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. 从[最新版本](https://github.com/adrielfig/Sasco/releases/latest)下载 `sasco-server.zip`，解压后打开 `sasco-server.exe`。
2. 点击**开启**。朋友需要[为显示的地址制作的客户端](#从源代码构建)。
3. 想要始终使用同一个地址，请点击**设置固定地址**并登录 [Cloudflare](https://dash.cloudflare.com/sign-up)。账户是免费的。

FFmpeg 处理视频文件，cloudflared 打开地址，Node.js 只用于固定地址。

已在 Windows 10 上测试。程序没有签名，所以 Windows 第一次可能会显示警告。

## 须知

- 房间只保存在内存中。关闭服务器会删除房间和视频。
- 文件、语音和共享屏幕都经过服务器所在的电脑，并占用它的上传带宽。共享屏幕时，每位观看者约需 3 Mbps。一个摄像头约需 0.4 Mbps。
- 有些程序不允许捕获画面，有些 YouTube 视频无法在 YouTube 之外播放。
- 知道你服务器地址的人都可以在上面创建房间。
- 第 2 版取代了网站，网站仍保留在 [1.0.1 版](https://github.com/adrielfig/Sasco/tree/v1.0.1)中。服务器、客户端和应用需要是同一版本。

## 从源代码构建

需要 [Rust](https://rustup.rs) 1.89 或更高版本，以及 Visual Studio C++ 构建工具。

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

发布版的客户端和应用只能进入作者的服务器。想给朋友一个进入你服务器的客户端，可以把地址写进去：

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

要编译 Android 应用，请安装带 NDK 的 [Android Studio](https://developer.android.com/studio)。这里的地址同样可以省略：

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

内置地址的客户端或应用从该服务器获取更新：把 `sasco-client.exe` 和 `sasco.apk` 放在 `sasco-server.exe` 旁边。第一次编译会生成密钥 `android/sasco.keystore`。请保留一份副本，没有它就无法更新别人已安装的应用。

| 位置 | 内容 |
| --- | --- |
| [`client/src/`](../client/src) | 客户端：窗口、播放器、语音和共享屏幕 |
| [`client/texts/`](../client/texts) | 客户端的各语言文字 |
| [`server/src/`](../server/src) | 服务器：房间、上传、语音和屏幕 |
| [`server/panel/`](../server/panel) | 服务器的窗口 |
| [`android/page/`](../android/page) | Android 应用显示的内容 |
| [`android/src/`](../android/src) | 手机屏幕的采集和发送，用 Rust 编写 |
| [`link/`](../link) | 在 Cloudflare 上运行的固定地址 |

要添加语言，请在 [`client/texts/`](../client/texts) 和 [`android/texts/`](../android/texts) 中编写文件，在 [`client/src/texts.rs`](../client/src/texts.rs) 和 [`android/page/i18n.js`](../android/page/i18n.js) 中添加一行，并在 [`server/panel/i18n.js`](../server/panel/i18n.js) 中添加对应的部分。

## 许可证

[MIT](../LICENSE): 可自由使用、修改、分享和出售，但须保留版权声明。
