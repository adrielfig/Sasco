// The official YouTube player, with the same names that the page uses in the <video> tag.

import { t } from './i18n.js';

const ERRORS = {
  2: 'youtube_broken_link', 100: 'youtube_unavailable', 101: 'youtube_unavailable', 150: 'youtube_unavailable',
};

let api;

function loadApi() {
  api ??= new Promise((resolve, reject) => {
    window.onYouTubeIframeAPIReady = () => resolve(window.YT);
    const script = document.createElement('script');
    script.src = 'https://www.youtube.com/iframe_api';
    script.onerror = () => {
      api = null;
      reject(new Error(t('youtube_blocked')));
    };
    document.head.append(script);
  });
  return api;
}

export async function openYoutube(container, videoId, { onStateChange, onError }) {
  const YT = await loadApi();
  const { PLAYING, PAUSED, BUFFERING } = YT.PlayerState;
  const target = document.createElement('div');
  container.replaceChildren(target);

  let commandedAt = 0;
  const player = await new Promise((resolve) => {
    const created = new YT.Player(target, {
      width: '100%',
      height: '100%',
      videoId,
      playerVars: { controls: 0, disablekb: 1, fs: 0, playsinline: 1, rel: 0, origin: location.origin },
      events: {
        onReady: () => resolve(created),
        onError: ({ data }) => onError(t(ERRORS[data] ?? 'youtube_failed')),
        // Without an order from the page, only a click inside the iframe plays or pauses.
        // On a slow connection, the player goes through other states by itself.
        onStateChange: ({ data }) => onStateChange({
          byUser: [PLAYING, PAUSED].includes(data) && performance.now() - commandedAt > 1500,
        }),
      },
    });
  });

  const command = (name, ...args) => {
    commandedAt = performance.now();
    player[name](...args);
  };

  return {
    get title() { return player.getVideoData().title; },
    get duration() { return player.getDuration(); },
    get currentTime() { return player.getCurrentTime(); },
    set currentTime(time) { command('seekTo', time, true); },
    get playing() { return player.getPlayerState() === PLAYING; },
    get paused() { return ![PLAYING, BUFFERING].includes(player.getPlayerState()); },
    get loading() { return player.getPlayerState() === BUFFERING; },
    set volume(volume) { player.setVolume(Math.min(volume, 1) * 100); },
    // YouTube only takes speeds in steps of 0.25.
    set playbackRate(rate) { player.setPlaybackRate(rate > 1.03 ? 1.25 : rate < 0.97 ? 0.75 : 1); },
    async play() { command('playVideo'); },
    pause() { command('pauseVideo'); },
  };
}
