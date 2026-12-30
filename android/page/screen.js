// Watches the screen that someone shares, or a camera. Each one has a WebSocket of its own, so that
// a big image does not delay the voice. The screen of this phone is captured and sent by the app, in android/src.

import { BUFFER_SECONDS, MAX_DELAY_SECONDS, createPlayer } from './audio.js';

// Each packet begins with its kind (1 byte) and the time in microseconds (8 bytes).
// The kinds are the same as in client/src/screen.rs.
export const HEADER = 9;
export const PARTIAL_IMAGE = 0; // only what changed since the last image
export const FULL_IMAGE = 1;
const SOUND = 2;

const CODEC = 'avc1.4d002a'; // H.264, main profile, up to 1080p at 60 images per second
export const RECONNECT_DELAY = 1000;

// The size is in the "SPS" that comes with each full image. Some phones show a green image if they
// do not know it before the first one.
export function readSize(image) {
  const sps = image.findIndex((byte, i) => (byte & 31) === 7 && image[i - 1] === 1 && image[i - 2] === 0 && image[i - 3] === 0);
  let position = (sps + 4) * 8; // after its kind and the profile
  const bit = () => (image[position >> 3] >> (7 - (position++ & 7))) & 1;
  const number = () => {
    let digits = 0;
    while (!bit() && digits < 32) digits++;
    let value = 1;
    while (digits--) value = value * 2 + bit();
    return value - 1;
  };

  number(); // id
  number(); // how images are counted
  const order = number();
  if (order === 0) number();
  if (order === 1) {
    bit();
    number();
    number();
    for (let left = Math.min(number(), 255); left > 0; left--) number();
  }
  number(); // images that others refer to
  bit();
  let width = (number() + 1) * 16;
  let height = (number() + 1) * 16;
  if (!bit()) { // made of two halves, each with half of the lines
    height *= 2;
    bit();
  }
  bit();
  if (bit()) { // part of the edges is not shown
    width -= 2 * (number() + number());
    height -= 2 * (number() + number());
  }
  return { codedWidth: width, codedHeight: height };
}

// A camera has no sound, and so no `volume`.
export function watch(url, { canvas, volume, onImage }) {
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
      onImage?.();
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
    player?.close();
  };

  const connect = () => {
    if (!watching) return;
    socket = new WebSocket(url);
    socket.binaryType = 'arraybuffer';
    // Starting over fixes any error: the first image is always a full one.
    const restart = () => socket.close();
    decoder = new VideoDecoder({ output: schedule, error: restart });
    let size = {};
    if (volume) player = createPlayer({ channels: 2, volume: volume(), onError: restart });

    socket.onmessage = ({ data }) => {
      if (socket.readyState !== WebSocket.OPEN) return;
      const header = new DataView(data);
      const type = header.getUint8(0);
      const timestamp = header.getFloat64(1);
      const content = new Uint8Array(data, HEADER);
      if (type === SOUND) {
        player.play(content, timestamp);
        return;
      }
      if (type === FULL_IMAGE) {
        const { codedWidth, codedHeight } = readSize(content);
        if (codedWidth !== size.codedWidth || codedHeight !== size.codedHeight) {
          size = { codedWidth, codedHeight };
          decoder.configure({ codec: CODEC, ...size });
        }
      }
      decoder.decode(new EncodedVideoChunk({ type: type === FULL_IMAGE ? 'key' : 'delta', timestamp, data: content }));
    };
    socket.onclose = () => {
      closeDecoders();
      setTimeout(connect, RECONNECT_DELAY);
    };
  };

  connect();
  return {
    setVolume: (value) => player?.setVolume(value),
    stop: () => {
      watching = false;
      socket.close();
    },
  };
}
