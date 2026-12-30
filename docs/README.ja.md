<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

離れた友だちと一緒に動画を見られます。ルームはコードで開きます。

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/ja.png" width="720" alt="Sasco のルーム：動画、参加者、チャット">

**[ダウンロード](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco には 2 つのプログラムがあります。**サーバー**は 1 人のパソコンで動き、ルームを管理します。**クライアント**は、ルームに入るために全員が開くもので、Windows か Android スマートフォンで使えます。

## 機能

- **コードで入るルーム。** ルームを作り、`K7QPM-3XWRA` のようなコードを送ります。コードを知っている人が入れます。アカウントはありません。10 分間だれもいないルームは、動画と一緒に消えます。
- **全員が同じ場面。** だれでも再生、一時停止、移動ができ、ルーム全体に反映されます。小さなずれは速度をわずかに変えて直すので、映像は飛びません。<kbd>J</kbd> と <kbd>K</kbd>、またはスマートフォンでの 2 回タップで、10 秒戻る・進むができます。
- **自分のファイルか YouTube。** 10 GB までの動画を送れます。Windows で再生できない可能性があるものだけを変換します。YouTube のリンクは公式プレーヤーで再生します。
- **画面の共有。** 画面全体または 1 つのウィンドウを、映像と音声つきで共有できます。
- **音声とチャット。** 見ながら話せます。エコーがなく、音量は人ごとに変えられます。使うスピーカーとマイクも選べ、人ごとの音量は 200% まで上げられます。
- **カメラ。** 自分のカメラをオンにして、映画の横でみんなの顔を見られます。全画面では隅に残ります。
- **ネイティブのクライアント。** Rust で書かれ、Windows にあるコントロール、プレーヤー、コーデックを使います。WebView は YouTube を見ている間だけ使います。公式プレーヤーがウェブページだからです。新しいバージョンがあると知らせます。
- **Android アプリ。** 同じルームで、動画も音声もチャットも使えます。スマートフォンの画面も共有でき、自分で更新します。
- **サーバーのウィンドウ。** オンとオフの切り替え、アドレスのコピー、開いているルームと参加者、クライアントで起きたエラーの確認ができます。
- **家庭のインターネット向け。** 遅い回線では、遅れ続けずに映像を間引きます。切断後もアップロードは続き、クライアントは自動でルームに戻ります。
- **ドメインなしの固定アドレス。** サーバーは自分のパソコンで動き、無料の Cloudflare アカウントを通します。ルーターのポートを開ける必要はありません。
- **8 言語。** 英語、ドイツ語、スペイン語、フランス語、ポルトガル語、中国語、日本語、韓国語。ルームの各自が自分の言語で読めます。

## はじめに

### クライアント

1. [最新リリース](https://github.com/adrielfig/Sasco/releases/latest)から `sasco-client.exe` をダウンロードして開きます。インストールは不要です。
2. 名前を入力します。リリースのクライアントには、作者のサーバーが最初から入っています。
3. ルームのコードを入力して入るか、ルームを作ってコードを送ります。

### Android

Android 10 以降のスマートフォンで[最新版](https://github.com/adrielfig/Sasco/releases/latest)から `sasco.apk` をダウンロードし、開いてインストールを許可します。あとはクライアントと同じように使えます。

### サーバー

必要なのは 1 人だけで、64 ビット版 Windows のパソコンで動きます。使うプログラムをインストールします。

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. [最新リリース](https://github.com/adrielfig/Sasco/releases/latest)から `sasco-server.zip` をダウンロードし、展開して `sasco-server.exe` を開きます。
2. **オンにする**を押します。友だちには、表示された[アドレスを入れたクライアント](#ソースからビルド)が必要です。
3. いつも同じアドレスにするには、**固定アドレスを設定**を押して [Cloudflare](https://dash.cloudflare.com/sign-up) にログインします。アカウントは無料です。

FFmpeg は動画の準備、cloudflared はアドレスの公開、Node.js は固定アドレスだけに使います。

Windows 10 で確認しています。プログラムは署名されていないため、初回に Windows が警告を出すことがあります。

## 知っておくこと

- ルームはメモリにだけあります。サーバーを閉じると、ルームと動画は消えます。
- ファイル、音声、共有画面はサーバーのパソコンを通り、その上り回線を使います。共有画面は、見る人 1 人につき約 3 Mbps です。カメラは約 0.4 Mbps です。
- 映像をキャプチャできないプログラムや、YouTube の外では再生できない動画があります。
- サーバーのアドレスを知っている人は、そこにルームを作れます。
- バージョン 2 はウェブサイトを置き換えました。ウェブサイトは[バージョン 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1) に残っています。サーバー、クライアント、アプリは同じバージョンである必要があります。

## ソースからビルド

[Rust](https://rustup.rs) 1.89 以降と Visual Studio の C++ ビルドツールが必要です。

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

リリースのクライアントとアプリは、作者のサーバーにだけ入れます。自分のサーバーに入るクライアントを友だちに渡すには、次のようにアドレスを入れます。

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Android アプリには、NDK 付きの [Android Studio](https://developer.android.com/studio) をインストールします。ここでもアドレスは省略できます。

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

アドレスを入れたクライアントとアプリは、そのサーバーから更新を受け取ります。`sasco-client.exe` と `sasco.apk` を `sasco-server.exe` の隣に置いてください。最初のビルドで鍵 `android/sasco.keystore` が作られます。これがないと、すでに入れている人のアプリを更新できないので、コピーを保管してください。

| 場所 | 内容 |
| --- | --- |
| [`client/src/`](../client/src) | クライアント：ウィンドウ、プレーヤー、音声、共有画面 |
| [`client/texts/`](../client/texts) | クライアントの各言語のテキスト |
| [`server/src/`](../server/src) | サーバー：ルーム、アップロード、音声、画面 |
| [`server/panel/`](../server/panel) | サーバーのウィンドウ |
| [`android/page/`](../android/page) | Android アプリの画面 |
| [`android/src/`](../android/src) | スマートフォンの画面の取り込みと送信（Rust） |
| [`link/`](../link) | Cloudflare で動く固定アドレス |

言語を追加するには、[`client/texts/`](../client/texts) と [`android/texts/`](../android/texts) にファイル、[`client/src/texts.rs`](../client/src/texts.rs) と [`android/page/i18n.js`](../android/page/i18n.js) に行、[`server/panel/i18n.js`](../server/panel/i18n.js) にブロックを書きます。

## ライセンス

[MIT](../LICENSE): 著作権表示を残せば、自由に使用、変更、共有、販売できます。
