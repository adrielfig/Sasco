// Watches the screen that someone shares. It has a WebSocket of its own, so that a big image does
// not delay the voice. The screen of this phone is captured and sent by the app, in android/src.

import { BUFFER_SECONDS, MAX_DELAY_SECONDS, createPlayer } from './audio.js';

// Each packet begins with its kind (1 byte) and the time in microseconds (8 bytes).
// The kinds are the same as in client/src/screen.rs.
const HEADER = 9;
const FULL_IMAGE = 1; // the others only have what changed since the last image
const SOUND = 2;

const CODEC = 'avc1.4d002a'; // H.264, main profile, up to 1080p at 60 images per second
const RECONNECT_DELAY = 1000;

let watched = null;

export function watchScreen(url, { canvas, volume, onImage }) {
  const context = canvas.getContext('2d');
  let watching = true;
  let socket;
  let decoder;
  let player;
  let offset = 0; // from the clock of the person who shares to the one here

  const draw = (frame) => {
    if (watching) {
      if (canvas.width !== frame.displayWidth || canvas.height !== frame.displayHeight) {
        canvas.width = frame.displayWidth;
        canvas.height = frame.displayHeight;
      }
      context.drawImage(frame, 0, 0);
      onImage();
    }
    frame.close();
  };

  // Waits as long as the sound does, so that both come out together and smoothly.
  const schedule = (frame) => {
    if (document.hidden) return draw(frame); // the timers almost stop then
    const now = performance.now();
    let wait = frame.timestamp / 1000 + offset - now;
    if (wait < 0 || wait > MAX_DELAY_SECONDS * 1000) {
      offset += BUFFER_SECONDS * 1000 - wait;
      wait = BUFFER_SECONDS * 1000;
    }
    setTimeout(draw, wait, frame);
  };

  const closeDecoders = () => {
    if (decoder.state !== 'closed') decoder.close();
    player.close();
  };

  const connect = () => {
    if (!watching) return;
    socket = new WebSocket(url);
    socket.binaryType = 'arraybuffer';
    // Starting over fixes any error: the first image is always a full one.
    const restart = () => socket.close();
    decoder = new VideoDecoder({ output: schedule, error: restart });
    decoder.configure({ codec: CODEC });
    player = createPlayer({ channels: 2, volume: volume(), onError: restart });

    socket.onmessage = ({ data }) => {
      if (socket.readyState !== WebSocket.OPEN) return;
      const header = new DataView(data);
      const type = header.getUint8(0);
      const timestamp = header.getFloat64(1);
      const content = new Uint8Array(data, HEADER);
      if (type === SOUND) player.play(content, timestamp);
      else decoder.decode(new EncodedVideoChunk({ type: type === FULL_IMAGE ? 'key' : 'delta', timestamp, data: content }));
    };
    socket.onclose = () => {
      closeDecoders();
      setTimeout(connect, RECONNECT_DELAY);
    };
  };

  connect();
  watched = {
    setVolume: (value) => player?.setVolume(value),
    stop: () => {
      watching = false;
      socket.close();
    },
  };
}

export function setScreenVolume(volume) {
  watched?.setVolume(volume);
}

export function stopWatching() {
  watched?.stop();
  watched = null;
}
