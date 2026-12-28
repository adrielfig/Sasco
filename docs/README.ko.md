<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

멀리 있는 친구들과 함께 동영상을 보세요. 방은 링크로 열립니다.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b>

<img src="../assets/preview/ko.png" width="720" alt="Sasco의 방: 동영상, 참여자, 채팅">

**[다운로드](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## 기능

- **링크로 들어가는 방.** 방을 열고 링크를 보내면, 링크가 있는 사람이 들어올 수 있습니다. 계정은 없습니다. 10분 동안 비어 있는 방은 동영상과 함께 지워집니다.
- **모두 같은 장면을.** 누구나 재생, 일시정지, 이동을 할 수 있고 방 전체에 적용됩니다. 작은 차이는 속도를 살짝 바꿔 없애므로 화면이 튀지 않습니다.
- **내 파일이나 YouTube.** 최대 10GB의 동영상을 보낼 수 있고, Sasco는 브라우저가 재생하지 못하는 부분만 변환합니다. YouTube 링크는 공식 플레이어로 재생됩니다.
- **화면 공유.** 화면과 소리를 컴퓨터에서는 Chrome이나 Edge로, Android에서는 앱으로 공유합니다.
- **음성과 채팅.** 보면서 이야기하고, 음량은 사람마다 따로 조절합니다. 전체 화면에서는 참여자와 채팅이 동영상 위에 표시됩니다.
- **Android 앱.** 휴대전화는 웹사이트가 화면을 캡처하도록 허용하지 않으므로, 사이트가 전용 앱을 제공합니다. 캡처, 인코딩, 전송은 Rust로 작성했습니다.
- **서버 창.** 서버를 켜고 끄고, 링크를 복사하고, 열린 방과 그 안의 사람을 볼 수 있습니다.
- **가정용 인터넷에 맞게.** 연결이 느린 사람은 뒤처지는 대신 일부 화면을 건너뛰고, 업로드는 인터넷이 끊겨도 이어서 계속됩니다.
- **도메인 없는 고정 링크.** 내 컴퓨터에서 실행되며, 무료 Cloudflare 계정만 있으면 되고 공유기 포트를 열 필요가 없습니다.
- **8개 언어.** 영어, 독일어, 스페인어, 프랑스어, 포르투갈어, 중국어, 일본어, 한국어. 사이트와 앱은 기기의 언어나 직접 고른 언어를 따르며, 같은 방에서도 각자 자기 언어로 봅니다.

## 시작하기

64비트 Windows PC가 필요합니다. 먼저 Sasco가 사용하는 프로그램을 설치하세요.

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. [최신 릴리스](https://github.com/adrielfig/Sasco/releases/latest)에서 `Sasco.zip`을 내려받아 압축을 풀고 `sasco.exe`를 엽니다.
2. **켜기**를 누른 다음 **열기**를 누릅니다. 방을 만들어 링크를 보냅니다.
3. 항상 같은 링크를 쓰려면 **고정 링크 설정**을 누르고 [Cloudflare](https://dash.cloudflare.com/sign-up)에 로그인합니다. 계정은 무료입니다.

FFmpeg는 동영상 파일을 재생하고, cloudflared는 링크를 열며, Node.js는 고정 링크에만 필요합니다. Windows 10에서 테스트했습니다. 프로그램에 서명이 없어 처음 열 때 Windows 경고가 나올 수 있습니다.

## Android 앱

Android 10 이상의 64비트 휴대전화에서 작동합니다. 앱을 만들려면 NDK가 포함된 [Android Studio](https://developer.android.com/studio)를 설치하고 사이트 주소를 입력합니다.

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<내 계정>.workers.dev
```

그러면 사이트가 Android 휴대전화로 들어온 사람에게 앱을 제공합니다. 처음 만들 때 `android/sasco.keystore` 키가 생성됩니다. 이 키가 없으면 이미 설치한 사람의 앱을 업데이트할 수 없으니 사본을 보관하세요.

앱은 GitHub에서 새 버전을 확인하고 업데이트를 제안합니다. 새 파일은 내 사이트에서 받으므로 릴리스마다 앱을 다시 만드세요.

## 알아 두기

- 방은 메모리에만 저장됩니다. 서버를 닫으면 방과 동영상이 지워집니다.
- 파일, 음성, 공유 화면은 내 컴퓨터를 거치며 업로드 대역폭을 사용합니다. 공유 화면은 보는 사람마다 약 3Mbps를 씁니다.
- 일부 앱은 화면이나 소리의 캡처를 허용하지 않고, 일부 YouTube 동영상은 YouTube 밖에서 재생되지 않습니다.
- 방 링크가 있는 사람은 그 방에 들어갈 수 있고, 사이트 주소를 아는 사람은 방을 열 수 있습니다.

## 소스에서 빌드

[Rust](https://rustup.rs) 1.89 이상과 Visual Studio C++ 빌드 도구가 필요합니다.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| 위치 | 내용 |
| --- | --- |
| [`src/`](../src) | 서버: 방, 업로드, 음성, 화면 |
| [`public/`](../public) | 사이트. 프레임워크도 빌드 단계도 없음 |
| [`android/src/`](../android/src) | 휴대전화 화면의 캡처, 인코딩, 전송(Rust) |
| [`android/java/`](../android/java) | Android가 Java로 요구하는 창과 서비스 |
| [`link/`](../link) | Cloudflare에서 실행되는 고정 링크 |
| [`panel/`](../panel) | 서버 창 |

언어를 추가하려면 [`public/i18n.js`](../public/i18n.js)에 해당 블록을 작성하세요.

## 라이선스

[MIT](../LICENSE): 저작권 표시를 유지하면 자유롭게 사용, 수정, 공유, 판매할 수 있습니다.
