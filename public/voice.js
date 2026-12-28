// The voice goes through the server: each browser sends pieces of 20 ms of audio through
// the WebSocket and plays the pieces that arrive from the others.

import { context, createPlayer, useMicSession } from './audio.js';

const SAMPLE_RATE = 48000;
const PACKET_MICROSECONDS = 20_000;

export const voiceSupported = 'AudioEncoder' in window && 'AudioDecoder' in window;

const speakers = new Map();
const volumes = new Map(); // those who are not here play at 1
let captureReady;
let sendAudio;
let stopCapture;

export function startVoice(send) {
  sendAudio = send;
  captureReady = context.audioWorklet.addModule('/capture.js');
}

export async function setMic(on) {
  useMicSession(on);
  if (!on) return stopCapture();

  const stream = await navigator.mediaDevices.getUserMedia({
    audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true },
  });
  await captureReady;

  const encoder = new AudioEncoder({
    output: (chunk) => {
      if (chunk.byteLength <= 2) return; // this is how Opus marks silence
      const packet = new Uint8Array(chunk.byteLength);
      chunk.copyTo(packet);
      sendAudio(packet);
    },
    error: console.error,
  });
  encoder.configure({
    codec: 'opus',
    sampleRate: SAMPLE_RATE,
    numberOfChannels: 1,
    bitrate: 32000,
    opus: { application: 'voip', usedtx: true },
  });

  const source = context.createMediaStreamSource(stream);
  const capture = new AudioWorkletNode(context, 'capture', { numberOfOutputs: 0 });
  let timestamp = 0;
  capture.port.onmessage = ({ data }) => {
    const audio = new AudioData({
      format: 'f32',
      sampleRate: SAMPLE_RATE,
      numberOfChannels: 1,
      numberOfFrames: data.length,
      timestamp,
      data,
    });
    encoder.encode(audio);
    audio.close();
    timestamp += PACKET_MICROSECONDS;
  };
  source.connect(capture);

  stopCapture = () => {
    capture.port.onmessage = null;
    source.disconnect();
    encoder.close();
    stream.getTracks().forEach((track) => track.stop());
  };
}

// The first 4 bytes say who is speaking.
export function playVoice(packet) {
  if (!voiceSupported) return;
  const id = new DataView(packet).getUint32(0);
  const speaker = speakers.get(id) ?? addSpeaker(id);
  speaker.player.play(new Uint8Array(packet, 4), speaker.timestamp);
  speaker.timestamp += PACKET_MICROSECONDS;
}

function addSpeaker(id) {
  const player = createPlayer({
    channels: 1,
    volume: volumes.get(id) ?? 1,
    onError: () => speakers.delete(id),
  });
  const speaker = { player, timestamp: 0 };
  speakers.set(id, speaker);
  return speaker;
}

export function keepSpeakers(ids) {
  for (const [id, { player }] of speakers) {
    if (ids.includes(id)) continue;
    player.close();
    speakers.delete(id);
  }
}

export function setVoiceVolume(id, volume) {
  volumes.set(id, volume);
  speakers.get(id)?.player.setVolume(volume);
}
