<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

離れた友だちと一緒に動画を見られます。部屋はリンクで開きます。

![Windows](https://img.shields.io/badge/server-Windows-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/ja.png" width="720" alt="Sasco の部屋：動画、参加者、チャット">

**[はじめる](#はじめ方)**

</div>

## 特長

- **リンクで入る部屋。** 部屋を開いてリンクを送れば、リンクを持つ人が入れます。アカウントは要りません。10 分間だれもいない部屋は、動画と一緒に消えます。
- **全員が同じ場面に。** だれでも再生、一時停止、移動ができ、部屋の全員に反映されます。小さなずれは再生速度をわずかに変えて直すので、映像が飛びません。
- **自分のファイルも YouTube も。** 最大 10 GB の動画を送れます。Sasco が変換するのは、ブラウザーで再生できない部分だけです。YouTube のリンクは公式プレーヤーで再生します。
- **画面の共有。** 映像と音声を、パソコンでは Chrome か Edge から、Android ではアプリから共有できます。
- **ボイスとチャット。** 見ながら話せて、音量は人ごとに調整できます。全画面では、参加者とチャットが動画の上に表示されます。
- **Android アプリ。** スマートフォンではウェブサイトから画面を取り込めないため、サイトが専用アプリを案内します。取り込み、エンコード、送信は Rust で書かれています。
- **家庭の回線のために。** 回線が遅い人は、遅れていく代わりに映像を間引きます。アップロードは、接続が切れても続きから再開します。
- **ドメインなしの固定リンク。** 自分のパソコンで動き、無料の Cloudflare アカウントだけで使えます。ルーターのポートを開ける必要はありません。
- **8 言語に対応。** 英語、ドイツ語、スペイン語、フランス語、ポルトガル語、中国語、日本語、韓国語。サイトとアプリは端末の言語か、選んだ言語で表示され、同じ部屋でもそれぞれが自分の言語で読めます。

## はじめ方

Windows パソコンに、[Rust](https://rustup.rs) 1.89 以降、[FFmpeg](https://ffmpeg.org)、[cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/)、[Node.js](https://nodejs.org)、[PowerShell 7](https://learn.microsoft.com/powershell/) を入れてください。無料の [Cloudflare](https://dash.cloudflare.com/sign-up) アカウントも必要です。

1. コードをダウンロードし、Cloudflare にログインします。最初の一度だけです。

   ```powershell
   git clone https://github.com/adrielfig/Sasco.git
   cd Sasco
   npx wrangler@4 login
   ```

2. Sasco を起動します。Ctrl+C で終了します。

   ```powershell
   pwsh sasco.ps1
   ```

3. `https://sasco.<アカウント名>.workers.dev` を開き、部屋を作ってリンクを送ります。

自分のパソコンだけで使うには、`cargo run --release` を実行し、http://localhost:3000 を開きます。

## Android アプリ

Android 10 以降の 64 ビットのスマートフォンで動きます。作成するには、NDK を含む [Android Studio](https://developer.android.com/studio) を入れ、サイトのアドレスを指定します。

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<アカウント名>.workers.dev
```

その後は、Android スマートフォンで入った人に、サイトがアプリを案内します。初回に鍵 `android/sasco.keystore` が作られます。これがないと、すでに入れた人のアプリを更新できないので、コピーを保管してください。

## 知っておきたいこと

- 部屋はメモリーにだけ保存されます。サーバーを閉じると、部屋と動画は消えます。
- ファイル、ボイス、共有画面は自分のパソコンを通り、その上り回線を使います。共有画面は、見る人 1 人につき約 3 Mbps を使います。
- 映像や音声の取り込みを許可しないアプリや、YouTube の外では再生できない動画があります。
- 部屋のリンクを持つ人はその部屋に入れ、サイトのアドレスを知る人は部屋を開けます。

## コード

| 場所 | 内容 |
| --- | --- |
| [`src/`](../src) | サーバー：部屋、アップロード、ボイス、画面 |
| [`public/`](../public) | サイト。フレームワークもビルドもなし |
| [`android/src/`](../android/src) | スマートフォンの画面の取り込み、エンコード、送信（Rust） |
| [`android/java/`](../android/java) | Android が Java を求めるウィンドウとサービス |
| [`link/`](../link) | Cloudflare で動く固定リンク |
| [`sasco.ps1`](../sasco.ps1) | すべてを起動 |

言語を追加するには、[`public/i18n.js`](../public/i18n.js) にその言語のブロックを書きます。

## ライセンス

[MIT](../LICENSE)：著作権表示を残せば、自由に使用、変更、共有、販売できます。
