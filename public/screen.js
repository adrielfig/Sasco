// Shared screen: the person who shares sends picture and sound only once, and the server
// passes them on to everyone. It has a WebSocket of its own, so that a big image does not delay the voice.

import { BUFFER_SECONDS, MAX_DELAY_SECONDS, createPlayer } from './audio.js';

// Each packet begins with its kind (1 byte) and the time in microseconds (8 bytes).
// The kinds are the same as in src/screen.rs.
const HEADER = 9;
const PARTIAL_IMAGE = 0; // only what changed since the last image
const FULL_IMAGE = 1;
const SOUND = 2;

const CODEC = 'vp8';
const VIDEO_BITRATE = 3_000_000;
const AUDIO_BITRATE = 128_000;
const MAX_BUFFERED_BYTES = 400_000; // about 1 second; above this, skips images
const RECONNECT_DELAY = 1000;

const app = window.SascoApp; // only exists in the app, which captures and sends on its own (android/)

export const canShareScreen = Boolean(app || navigator.mediaDevices?.getDisplayMedia);
export const canEncodeScreen = Boolean(app || ('MediaStreamTrackProcessor' in window && 'VideoEncoder' in window));
export const canWatchScreen = 'VideoDecoder' in window;

let sharing = false; // my own screen
let stream = null; // only in the browser
let watched = null; // the screen I am watching

async function captureInApp(onEnd) {
  const previous = window.onAppScreen;
  const allowed = await new Promise((resolve) => {
    window.onAppScreen = resolve;
    app.captureScreen();
  });
  window.onAppScreen = allowed ? onEnd : previous;
  if (!allowed) throw new DOMException('The person gave up', 'NotAllowedError');
  sharing = true;
}

export async function captureScreen(onEnd) {
  if (app) return captureInApp(onEnd);
  const captured = await navigator.mediaDevices.getDisplayMedia({
    video: { frameRate: 30, height: { max: 1080 } },
    audio: {
      echoCancellation: false,
      noiseSuppression: false,
      autoGainControl: false,
      restrictOwnAudio: true, // otherwise everyone would hear their own voice back
    },
    selfBrowserSurface: 'exclude',
    systemAudio: 'include',
  });
  stopSharing();
  sharing = true;
  stream = captured;
  stream.getVideoTracks()[0].onended = onEnd;
}

export function isSharing() {
  return sharing;
}

export function stopSharing() {
  sharing = false;
  app?.stopScreen();
  stream?.getTracks().forEach((track) => track.stop());
  stream = null;
}

export function sendScreen(url) {
  if (app) return app.sendScreen(url);
  const shared = stream;
  let socket;
  let needsFullImage;
  let lastFrame;

  const connect = () => {
    if (stream !== shared) return;
    needsFullImage = true;
    socket = new WebSocket(url);
    socket.onmessage = () => { // someone arrived or lost images
      needsFullImage = true;
      // A still screen makes no new images, so the last one is repeated.
      if (lastFrame) sendImage(new VideoFrame(lastFrame, { timestamp: lastFrame.timestamp + 1 }));
    };
    socket.onclose = () => setTimeout(connect, RECONNECT_DELAY);
  };

  const canSend = () => socket.readyState === WebSocket.OPEN && socket.bufferedAmount < MAX_BUFFERED_BYTES;

  const sendPacket = (type, chunk) => {
    if (socket.readyState !== WebSocket.OPEN) return;
    const packet = new Uint8Array(HEADER + chunk.byteLength);
    const header = new DataView(packet.buffer);
    header.setUint8(0, type);
    header.setFloat64(1, chunk.timestamp);
    chunk.copyTo(packet.subarray(HEADER));
    socket.send(packet);
  };

  const imageEncoder = new VideoEncoder({
    output: (chunk) => sendPacket(chunk.type === 'key' ? FULL_IMAGE : PARTIAL_IMAGE, chunk),
    error: console.error,
  });
  let width;
  let height;

  const sendImage = (frame) => {
    lastFrame?.close();
    lastFrame = frame;
    if (!canSend() || imageEncoder.encodeQueueSize > 2) return;
    if (frame.displayWidth !== width || frame.displayHeight !== height) {
      width = frame.displayWidth;
      height = frame.displayHeight;
      imageEncoder.configure({
        codec: CODEC, width, height, bitrate: VIDEO_BITRATE, framerate: 30, latencyMode: 'realtime',
      });
    }
    imageEncoder.encode(frame, { keyFrame: needsFullImage });
    needsFullImage = false;
  };

  const sendImages = async (track) => {
    for await (const frame of new MediaStreamTrackProcessor({ track }).readable) sendImage(frame);
    imageEncoder.close();
    lastFrame?.close();
    lastFrame = null;
    socket.close();
  };

  const sendSound = async (track) => {
    const encoder = new AudioEncoder({ output: (chunk) => sendPacket(SOUND, chunk), error: console.error });
    for await (const sound of new MediaStreamTrackProcessor({ track }).readable) {
      if (encoder.state === 'unconfigured') {
        const { sampleRate, numberOfChannels } = sound;
        encoder.configure({ codec: 'opus', sampleRate, numberOfChannels, bitrate: AUDIO_BITRATE });
      }
      if (canSend()) encoder.encode(sound);
      sound.close();
    }
    encoder.close();
  };

  connect();
  const [image] = shared.getVideoTracks();
  const [sound] = shared.getAudioTracks();
  sendImages(image).catch(console.error);
  if (sound) sendSound(sound).catch(console.error);
}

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
    if (document.hidden) return draw(frame); // in a hidden tab the timers almost stop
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
    decoder.configure({ codec: CODEC });
    player = 'AudioDecoder' in window ? createPlayer({ channels: 2, volume: volume(), onError: restart }) : null;

    socket.onmessage = ({ data }) => {
      if (socket.readyState !== WebSocket.OPEN) return;
      const header = new DataView(data);
      const type = header.getUint8(0);
      const timestamp = header.getFloat64(1);
      const content = new Uint8Array(data, HEADER);
      if (type === SOUND) player?.play(content, timestamp);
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
