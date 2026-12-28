// Runs in the audio thread of the browser: gathers the sound of the microphone in blocks of 20 ms.

const BLOCK = 960; // 20 ms at 48 kHz

registerProcessor('capture', class extends AudioWorkletProcessor {
  block = new Float32Array(BLOCK);
  filled = 0;

  process([[samples = []]]) {
    for (const sample of samples) {
      this.block[this.filled++] = sample;
      if (this.filled === BLOCK) {
        this.port.postMessage(this.block);
        this.filled = 0;
      }
    }
    return true;
  }
});
