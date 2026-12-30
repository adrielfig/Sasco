// Sends the camera of this phone. It goes through the server like a shared screen, in the packets
// that screen.js reads.

import { FULL_IMAGE, HEADER, PARTIAL_IMAGE, RECONNECT_DELAY } from './screen.js';

const ENCODING = {
  codec: 'avc1.42e01e', // H.264, baseline profile, up to 640x480 at 30 images per second
  avc: { format: 'annexb' },
  bitrate: 400_000,
  framerate: 30,
  latencyMode: 'realtime',
};
const CHOKING = 50_000; // bytes waiting; then images are skipped instead of arriving late

// `video` shows the camera here. `facingMode` is "user" for the front camera or "environment" for the back one.
export async function startCamera({ video, facingMode, url, onError }) {
  const stream = await navigator.mediaDevices.getUserMedia({
    video: { facingMode, width: 640, height: 480, frameRate: 30 },
  });
  video.srcObject = stream;

  let sending = true;
  let refresh = true;
  let socket;

  const connect = () => {
    if (!sending) return;
    socket = new WebSocket(url);
    // The server only speaks when someone arrives or loses images.
    socket.onopen = socket.onmessage = () => { refresh = true; };
    socket.onclose = () => setTimeout(connect, RECONNECT_DELAY);
  };
  connect();

  const encoder = new VideoEncoder({
    output: (chunk) => {
      if (socket.readyState !== WebSocket.OPEN) return;
      const packet = new Uint8Array(HEADER + chunk.byteLength);
      const header = new DataView(packet.buffer);
      header.setUint8(0, chunk.type === 'key' ? FULL_IMAGE : PARTIAL_IMAGE);
      header.setFloat64(1, chunk.timestamp);
      chunk.copyTo(packet.subarray(HEADER));
      socket.send(packet);
    },
    error: onError,
  });

  // The images of the camera may come lying down. The video tag shows them upright, so they are taken from there.
  const canvas = new OffscreenCanvas(0, 0);
  const context = canvas.getContext('2d');
  const sendImage = () => {
    if (!sending || encoder.state === 'closed') return;
    video.requestVideoFrameCallback(sendImage);
    if (socket.readyState !== WebSocket.OPEN || socket.bufferedAmount > CHOKING) return;
    if (encoder.encodeQueueSize > 2) return; // a slow phone: better fewer images than late ones

    const { videoWidth: width, videoHeight: height } = video;
    if (canvas.width !== width || canvas.height !== height) {
      Object.assign(canvas, { width, height });
      encoder.configure({ ...ENCODING, width, height });
      refresh = true;
    }
    context.drawImage(video, 0, 0);
    const frame = new VideoFrame(canvas, { timestamp: performance.now() * 1000 });
    encoder.encode(frame, { keyFrame: refresh });
    frame.close();
    refresh = false;
  };
  video.requestVideoFrameCallback(sendImage);

  return () => {
    sending = false;
    socket.close();
    if (encoder.state !== 'closed') encoder.close();
    stream.getTracks().forEach((track) => track.stop());
  };
}
