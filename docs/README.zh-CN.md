<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

和远方的朋友一起看视频，打开链接就能进入房间。

![Windows](https://img.shields.io/badge/server-Windows-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/zh-CN.png" width="720" alt="Sasco 的房间：视频、成员和聊天">

**[开始使用](#开始使用)**

</div>

## 功能

- **用链接进入房间。** 打开一个房间，把链接发出去，有链接的人就能进来。不需要账号。房间空置 10 分钟后，会连同视频一起删除。
- **所有人看到同一处。** 任何人都可以播放、暂停和跳转，整个房间都会跟着变化。微小的差距通过略微调整播放速度来消除，画面不会跳动。
- **自己的文件或 YouTube。** 可以上传最大 10 GB 的视频，Sasco 只转换浏览器无法播放的部分。YouTube 链接使用官方播放器播放。
- **共享屏幕。** 画面和声音一起共享，电脑上使用 Chrome 或 Edge，Android 上使用应用。
- **语音和聊天。** 边看边聊，每个人的音量可以单独调节。全屏时，成员和聊天显示在视频上方。
- **Android 应用。** 手机不允许网站录制屏幕，所以网站提供了自己的应用。录制、编码和发送都用 Rust 编写。
- **适合家庭网络。** 网速慢的人会跳过一些画面，而不是越来越落后；网络断开后，上传会接着继续。
- **固定链接，无需域名。** 它在你的电脑上运行，只需一个免费的 Cloudflare 账号，不用在路由器上开放端口。
- **8 种语言。** 英语、德语、西班牙语、法语、葡萄牙语、中文、日语和韩语。网站和应用会跟随设备的语言，也可以自己选择；同一个房间里，每个人都能看到自己的语言。

## 开始使用

你需要一台 Windows 电脑，并安装 [Rust](https://rustup.rs) 1.89 或更新版本、[FFmpeg](https://ffmpeg.org)、[cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)、[Node.js](https://nodejs.org) 和 [PowerShell 7](https://learn.microsoft.com/powershell/)，还需要一个免费的 [Cloudflare](https://dash.cloudflare.com/sign-up) 账号。

1. 下载代码并登录 Cloudflare。只需要做一次。

   ```powershell
   git clone https://github.com/adrielfig/Sasco.git
   cd Sasco
   npx wrangler@4 login
   ```

2. 启动 Sasco。按 Ctrl+C 关闭。

   ```powershell
   pwsh sasco.ps1
   ```

3. 打开 `https://sasco.<你的账号>.workers.dev`，创建房间并发送链接。

如果只在自己的电脑上使用，请运行 `cargo run --release`，然后打开 http://localhost:3000 。

## Android 应用

适用于 Android 10 或更新版本的 64 位手机。要生成应用，请安装带有 NDK 的 [Android Studio](https://developer.android.com/studio)，并填写你的网站地址：

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<你的账号>.workers.dev
```

之后，网站会向使用 Android 手机进入的人提供这个应用。第一次生成时会创建密钥 `android/sasco.keystore`：请保存一份副本，没有它就无法为已经安装的人更新应用。

## 须知

- 房间只保存在内存中。关闭服务器会删除所有房间和视频。
- 文件、语音和共享的屏幕都经过你的电脑，占用它的上传带宽。共享屏幕时，每位观看者大约需要 3 Mbps。
- 有些应用不允许录制自己的画面或声音，有些 YouTube 视频不能在 YouTube 以外播放。
- 有房间链接的人都能进入该房间，知道你网站地址的人都能打开房间。

## 代码

| 位置 | 内容 |
| --- | --- |
| [`src/`](../src) | 服务器：房间、上传、语音和屏幕 |
| [`public/`](../public) | 网站，不使用框架，也没有构建步骤 |
| [`android/src/`](../android/src) | 手机屏幕的录制、编码和发送，用 Rust 编写 |
| [`android/java/`](../android/java) | Android 要求用 Java 编写的窗口和服务 |
| [`link/`](../link) | 固定链接，在 Cloudflare 上运行 |
| [`sasco.ps1`](../sasco.ps1) | 启动所有部分 |

要添加语言，请在 [`public/i18n.js`](../public/i18n.js) 中写入对应的内容。

## 许可证

[MIT](../LICENSE)：可以自由使用、修改、分享和出售，只需保留版权声明。
