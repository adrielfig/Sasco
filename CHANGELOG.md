# Changelog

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
