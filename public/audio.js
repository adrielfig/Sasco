// The iPhone ignores element.volume. There the sound goes through a GainNode, which does the same.
const probe = new Audio();
probe.volume = 0.5;
export const nativeVolume = probe.volume === 0.5;

export const BUFFER_SECONDS = 0.1; // slack for packets that arrive late
export const MAX_DELAY_SECONDS = 0.4;

export let context;

// Has to be called in a click, or the browser does not allow sound.
export function startAudio() {
  context = new AudioContext({ sampleRate: 48000 });
  // A call or another app may suspend the sound on a phone.
  document.addEventListener('pointerdown', () => context.resume());
  useMicSession(false);
}

// Otherwise an iPhone in silent mode does not play the voices.
export function useMicSession(on) {
  if (navigator.audioSession) navigator.audioSession.type = on ? 'play-and-record' : 'playback';
}

export function createGain(volume) {
  const gain = context.createGain();
  gain.gain.value = volume;
  gain.connect(context.destination);
  return gain;
}

// Plays Opus packets that arrive live: the voice of a person or the sound of a screen.
export function createPlayer({ channels, volume, onError }) {
  const gain = createGain(volume);
  let nextTime = 0;

  // Schedules each piece to begin exactly where the last one ends.
  const schedule = (audio) => {
    const buffer = context.createBuffer(audio.numberOfChannels, audio.numberOfFrames, audio.sampleRate);
    for (let channel = 0; channel < audio.numberOfChannels; channel++) {
      audio.copyTo(buffer.getChannelData(channel), { planeIndex: channel, format: 'f32-planar' });
    }
    audio.close();

    const now = context.currentTime;
    if (nextTime < now) nextTime = now + BUFFER_SECONDS;
    if (nextTime > now + MAX_DELAY_SECONDS) return;

    const source = context.createBufferSource();
    source.buffer = buffer;
    source.connect(gain);
    source.start(nextTime);
    nextTime += buffer.duration;
  };

  const decoder = new AudioDecoder({
    output: schedule,
    error: (error) => {
      console.error(error);
      onError();
    },
  });
  decoder.configure({ codec: 'opus', sampleRate: 48000, numberOfChannels: channels });

  return {
    play: (data, timestamp) => decoder.decode(new EncodedAudioChunk({ type: 'key', timestamp, data })),
    setVolume: (value) => { gain.gain.value = value; },
    close: () => {
      if (decoder.state !== 'closed') decoder.close();
      gain.disconnect();
    },
  };
}
