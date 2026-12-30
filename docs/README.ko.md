<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

멀리 있는 친구들과 함께 동영상을 보세요. 방은 코드로 열립니다.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="720" alt="Sasco의 방: 동영상, 사람들, 채팅">

**[다운로드](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco에는 프로그램이 두 개 있습니다. **서버**는 한 사람의 컴퓨터에서 실행되며 방을 관리합니다. **클라이언트**는 모두가 방에 들어가기 위해 여는 프로그램이며, Windows나 Android 휴대전화에서 쓸 수 있습니다.

## 기능

- **코드로 여는 방.** 방을 만들고 `K7QPM-3XWRA` 같은 코드를 보내세요. 코드를 가진 사람은 누구나 들어올 수 있습니다. 계정은 없습니다. 10분 동안 비어 있는 방은 동영상과 함께 지워집니다.
- **모두 같은 지점에서.** 누구나 재생, 일시정지, 이동할 수 있고 방 전체에 적용됩니다. 작은 차이는 속도를 살짝 바꿔 없애므로 화면이 튀지 않습니다. <kbd>J</kbd>와 <kbd>K</kbd>, 또는 휴대전화에서 두 번 탭하면 10초 뒤로 가거나 앞으로 갑니다.
- **내 파일 또는 YouTube.** 최대 10GB의 동영상을 보낼 수 있고, Windows에서 재생되지 않을 수 있는 것만 변환합니다. YouTube 링크는 공식 플레이어에서 재생됩니다.
- **화면 공유.** 전체 화면이나 창 하나를 영상과 소리와 함께 공유합니다.
- **음성과 채팅.** 보면서 이야기하세요. 울림이 없고 사람마다 음량을 따로 조절합니다. 사용할 스피커와 마이크도 고르고, 사람마다 음량을 200%까지 높일 수 있습니다.
- **카메라.** 내 카메라를 켜고 영화 옆에서 다른 사람들을 보세요. 전체 화면에서는 한쪽 구석에 남습니다.
- **네이티브 클라이언트.** Rust로 작성했고 Windows에 이미 있는 컨트롤, 플레이어, 코덱을 씁니다. WebView는 YouTube를 볼 때만 존재합니다. 공식 플레이어가 웹 페이지이기 때문입니다. 새 버전이 있으면 알려 줍니다.
- **Android 앱.** 같은 방에서 동영상, 음성, 채팅을 쓸 수 있습니다. 휴대전화 화면도 공유하고 스스로 업데이트합니다.
- **서버 창.** 켜고 끄고, 주소를 복사하고, 열린 방과 그 안의 사람, 클라이언트에서 일어난 오류를 볼 수 있습니다.
- **가정용 인터넷에 맞게.** 연결이 느리면 뒤처지는 대신 화면을 건너뛰고, 끊긴 뒤에도 업로드가 이어지며, 클라이언트가 스스로 방에 돌아옵니다.
- **도메인 없는 고정 주소.** 서버는 내 컴퓨터에서 무료 Cloudflare 계정을 통해 실행되며, 공유기 포트를 열 필요가 없습니다.
- **8개 언어.** 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. 방의 각자가 자기 언어로 읽습니다.

## 시작하기

### 클라이언트

1. [최신 릴리스](https://github.com/adrielfig/Sasco/releases/latest)에서 `sasco-client.exe`를 내려받아 여세요. 설치할 것은 없습니다.
2. 이름을 입력하세요. 릴리스의 클라이언트는 이미 제작자의 서버를 알고 있습니다.
3. 방 코드를 입력해 들어가거나, 방을 만들고 코드를 보내세요.

### Android

Android 10 이상 휴대전화에서 [최신 버전](https://github.com/adrielfig/Sasco/releases/latest)의 `sasco.apk`를 내려받아 열고 설치를 허용하세요. 그다음은 클라이언트와 똑같이 사용합니다.

### 서버

한 사람만 있으면 되고, 64비트 Windows PC에서 실행됩니다. 서버가 쓰는 프로그램을 설치하세요.

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. [최신 릴리스](https://github.com/adrielfig/Sasco/releases/latest)에서 `sasco-server.zip`을 내려받아 압축을 풀고 `sasco-server.exe`를 여세요.
2. **켜기**를 누르세요. 친구들에게는 나타나는 [주소가 들어 있는 클라이언트](#소스에서-빌드)가 필요합니다.
3. 항상 같은 주소를 쓰려면 **고정 주소 설정**을 누르고 [Cloudflare](https://dash.cloudflare.com/sign-up)에 로그인하세요. 계정은 무료입니다.

FFmpeg는 동영상을 준비하고, cloudflared는 주소를 열며, Node.js는 고정 주소에만 쓰입니다.

Windows 10에서 확인했습니다. 프로그램에 서명이 없어 처음에 Windows가 경고할 수 있습니다.

## 알아 두기

- 방은 메모리에만 있습니다. 서버를 닫으면 방과 동영상이 지워집니다.
- 파일, 음성, 공유 화면은 서버 컴퓨터를 거치며 그 업로드를 사용합니다. 공유 화면은 보는 사람마다 약 3Mbps를 씁니다. 카메라는 약 0.4Mbps를 씁니다.
- 일부 프로그램은 화면 캡처를 막고, 일부 YouTube 동영상은 YouTube 밖에서 재생되지 않습니다.
- 서버 주소를 아는 사람은 누구나 방을 만들 수 있습니다.
- 버전 2는 웹사이트를 대체했습니다. 웹사이트는 [버전 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1)에 남아 있습니다. 서버, 클라이언트, 앱은 같은 버전이어야 합니다.

## 소스에서 빌드

[Rust](https://rustup.rs) 1.89 이상과 Visual Studio C++ 빌드 도구가 필요합니다.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

릴리스의 클라이언트와 앱은 제작자의 서버에만 들어갑니다. 내 서버에 들어가는 클라이언트를 친구들에게 주려면 주소를 넣어 두세요.

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Android 앱을 만들려면 NDK가 포함된 [Android Studio](https://developer.android.com/studio)를 설치하세요. 여기서도 주소는 선택 사항입니다.

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

주소가 들어 있는 클라이언트와 앱은 그 서버에서 업데이트를 받습니다. `sasco-client.exe`와 `sasco.apk`를 `sasco-server.exe` 옆에 두세요. 처음 빌드하면 키 `android/sasco.keystore`가 만들어집니다. 이 키가 없으면 이미 설치한 사람의 앱을 업데이트할 수 없으니 복사본을 보관하세요.

| 위치 | 내용 |
| --- | --- |
| [`client/src/`](../client/src) | 클라이언트: 창, 플레이어, 음성, 공유 화면 |
| [`client/texts/`](../client/texts) | 클라이언트의 언어별 텍스트 |
| [`server/src/`](../server/src) | 서버: 방, 업로드, 음성, 화면 |
| [`server/panel/`](../server/panel) | 서버의 창 |
| [`android/page/`](../android/page) | Android 앱이 보여 주는 화면 |
| [`android/src/`](../android/src) | 휴대전화 화면 캡처와 전송 (Rust) |
| [`link/`](../link) | Cloudflare에서 실행되는 고정 주소 |

언어를 추가하려면 [`client/texts/`](../client/texts) 및 [`android/texts/`](../android/texts)에 파일을, [`client/src/texts.rs`](../client/src/texts.rs) 및 [`android/page/i18n.js`](../android/page/i18n.js)에 줄을, [`server/panel/i18n.js`](../server/panel/i18n.js)에 블록을 쓰세요.

## 라이선스

[MIT](../LICENSE): 저작권 표시를 유지하면 자유롭게 사용, 변경, 공유, 판매할 수 있습니다.
