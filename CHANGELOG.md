# Changelog

## 2.1.0

- Cameras: everyone in the room can turn theirs on, in the client and in the Android app. The server also needs this version.
- On the phone, the voices come out of the loudspeaker instead of the earpiece, and the person can choose the output while the microphone is on.
- On the phone, the volume keys work with the microphone on.
- The volume of the video and of each person goes up to twice the original, in the client and in the app. YouTube stays at its own maximum.
- Two buttons beside play go back and forward 10 seconds, and a big play button shows in the middle of a paused video.
- In the client, <kbd>J</kbd> or <kbd>←</kbd> goes back 10 seconds, <kbd>K</kbd> or <kbd>→</kbd> goes forward, and <kbd>Space</kbd> or a click on the video plays and pauses.
- On the phone, a tap in the middle of the video plays and pauses, and two quick taps on a side go back or forward 10 seconds.
- On phones whose player does not find out the size of a shared screen by itself, the image no longer comes out green or stretched.
- The client lets the person choose the sound output, the microphone and the camera. YouTube always plays in the default output of Windows.
- The client has a title bar of its own, which also holds the title of the video and the code of the room.
- The client no longer records a crash in Windows when it closes.
- The client looks for a new version when it opens and installs it with one click.

## 2.0.0

- A client for Windows, written in Rust with Win32, takes the place of the website.
- The Android app has its own pages now, and enters the rooms by code too.
- Rooms open with a code, like `K7QPM-3XWRA`, instead of a link. A code that does not exist gives a warning instead of opening an empty room.
- Sasco is now two programs: `sasco-server.exe` and `sasco-client.exe`.
- The window of the server shows the errors that the clients had, on PCs and on phones.
- The server only says that it is on when its address already works, because Cloudflare may take several minutes to open it.
- The clients notice when the connection stops without closing, and enter the room again.
- A video that fails or gets stuck in the middle opens again at the right point by itself.

## 1.0.1

- The Android app offers to update itself when there is a new version.
- Videos upload on slow connections too, instead of stopping at 0%.
- Videos from the phone's gallery upload again in the Android app.
- On narrow phones, the part that chooses the video fits the screen.

## 1.0.0

First release.

- Rooms by link, with voice and chat, where everyone watches the same point of the video.
- Videos from files of up to 10 GB, or from YouTube.
- Screen sharing with sound, from a computer or from the Android app.
- A window for the server, to turn it on and off, copy the link and see the rooms.
- A fixed link through a free Cloudflare account.
- Website and app in 8 languages.
