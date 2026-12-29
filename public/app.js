import { context, createGain, nativeVolume, startAudio } from './audio.js';
import { language, languages, setLanguage, showTexts, t } from './i18n.js';
import {
  canEncodeScreen, canShareScreen, canWatchScreen, captureScreen, isSharing, sendScreen, setScreenVolume, stopSharing, stopWatching,
  watchScreen,
} from './screen.js';
import { keepSpeakers, playVoice, setMic, setVoiceVolume, startVoice, voiceSupported } from './voice.js';
import { openYoutube } from './youtube.js';

const $ = (id) => document.getElementById(id);
const video = $('video');

let roomId = location.pathname.match(/^\/sala\/([\w-]+)/)?.[1];
let roomName = '';
let myName;
let ws;
let myId;
let members = [];
let micOn = false;

let current = null; // the video of the room
let loadedId = null; // the video in the player
let media = null; // what plays: the <video> tag or the YouTube iframe, once ready
let picking = false; // choosing another video on top of the current one
let playback = { playing: false, position: 0, receivedAt: 0 };
let dragging = false;
let videoGain = null; // only on the iPhone (audio.js)

// Entry

for (const [code, { languageName }] of Object.entries(languages)) {
  $('language').append(new Option(languageName, code, false, code === language));
}
$('language').onchange = () => setLanguage($('language').value);

$('name').value = localStorage.getItem('name') ?? '';
if (roomId) {
  $('entry-text').dataset.text = 'invited';
  $('entry-button').dataset.text = 'enter_room';
  document.querySelector('label[for="room-name"]').hidden = $('room-name').hidden = true;
}
showTexts();

$('entry-form').onsubmit = (event) => {
  event.preventDefault();
  localStorage.setItem('name', $('name').value);
  myName = $('name').value.trim() || t('guest');
  roomName = $('room-name').value.trim() || t('room_of', { name: myName });
  if (!roomId) {
    roomId = crypto.randomUUID().slice(0, 13);
    history.pushState(null, '', `/sala/${roomId}`);
  }
  $('entry').hidden = true;
  $('room').hidden = false;
  startAudio();
  if (!nativeVolume) {
    videoGain = createGain($('volume').value);
    context.createMediaElementSource(video).connect(videoGain);
  }
  startVoice(sendAudio);
  if (!voiceSupported) {
    $('mic').disabled = true;
    showMicError(t('old_browser_voice'));
  }
  connect();
};

window.onpopstate = () => location.reload();

// Connection

function socketUrl(path) {
  return `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${path}`;
}

function connect() {
  ws = new WebSocket(socketUrl('/ws'));
  ws.onopen = () => send({ type: 'join', room: roomId, room_name: roomName, name: myName });
  ws.binaryType = 'arraybuffer';
  ws.onmessage = ({ data }) => {
    if (typeof data === 'string') handleMessage(JSON.parse(data));
    else playVoice(data);
  };
  ws.onclose = () => {
    $('offline').hidden = false;
    setTimeout(connect, 2000);
  };
}

function send(message) {
  if (ws.readyState === WebSocket.OPEN) ws.send(JSON.stringify(message));
}

// On a choking connection, drops voice instead of delivering all of it late.
function sendAudio(packet) {
  if (ws.readyState === WebSocket.OPEN && ws.bufferedAmount < 4000) ws.send(packet);
}

function handleMessage(message) {
  if (message.type === 'welcome') {
    myId = message.id;
    roomName = message.room_name; // to create the room again with the same name if the server restarts
    document.title = `${roomName} · Sasco`;
    $('offline').hidden = true;
    $('chat').replaceChildren();
    message.chat.forEach(addChat);
    if (micOn) send({ type: 'mic', on: true });
  }

  if (message.type === 'members') {
    members = message.members;
    const others = members.map(({ id }) => id).filter((id) => id !== myId);
    keepSpeakers(others);
    showMembers();
  }

  if (message.type === 'video') setVideo(message.video);

  if (message.type === 'playback') {
    playback = { playing: message.playing, position: message.position, receivedAt: performance.now() };
    syncVideo(true);
  }

  if (message.type === 'chat') {
    addChat(message);
    notifyChat(message);
  }
  if (message.type === 'error') showPickerError(t(message.text));
}

// Choosing the video

function setVideo(next) {
  if (next?.id !== current?.id) {
    picking = false;
    showPickerError('');
  }
  current = next;
  const readyId = current?.status === 'ready' ? current.id : null;
  if (loadedId !== readyId) {
    loadedId = readyId;
    loadMedia();
  }
  if (current?.status === 'error') showPickerError(t(current.error));
  showScreen();
}

async function loadMedia() {
  media = null;
  $('unlock').hidden = true;
  $('youtube').replaceChildren();
  $('youtube').hidden = !current?.youtube;
  $('screen-image').hidden = !current?.screen;
  $('screen-image').width = 0; // clears the image of the last screen
  $('screen-note').hidden = true;
  video.hidden = Boolean(current?.youtube || current?.screen);
  video.removeAttribute('src');
  video.load();
  stopWatching();
  if (current?.screen !== myId) stopSharing();
  if (!loadedId) return;

  if (current.screen) {
    if (current.screen !== myId) showSharedScreen();
    else if (isSharing()) sendScreen(socketUrl(`/api/salas/${roomId}/tela/${current.id}/enviar`));
    else send({ type: 'screen', on: false });
    return;
  }

  if (!current.youtube) {
    video.src = `/media/${loadedId}/video.mp4`;
    return;
  }

  const id = loadedId;
  const failed = (text) => {
    if (id !== loadedId) return;
    setPicking(true);
    showPickerError(text);
  };
  try {
    const player = await openYoutube($('youtube'), current.youtube, { onStateChange: followYoutube, onError: failed });
    if (id !== loadedId) return;
    media = player;
    media.volume = $('volume').value;
    current.title = media.title;
    $('title').textContent = videoTitle();
    syncVideo(true);
  } catch (error) {
    failed(error.message);
  }
}

function videoTitle() {
  if (current?.screen) return t('screen_of', { name: current.title });
  if (current?.youtube) return current.title || t('youtube_video');
  return current?.title ?? '';
}

function showSharedScreen() {
  $('screen-note').textContent = t(canWatchScreen ? 'connecting_screen' : 'old_browser_screen', { name: current.title });
  $('screen-note').hidden = false;
  if (!canWatchScreen) return;
  watchScreen(socketUrl(`/api/salas/${roomId}/tela/${current.id}/assistir`), {
    canvas: $('screen-image'),
    volume: () => $('volume').value,
    onImage: () => { $('screen-note').hidden = true; },
  });
}

$('share-screen').hidden = !canShareScreen;

// Phones do not let websites capture the screen, but they let apps (android/).
// The app only exists after someone builds it.
if (!canShareScreen && navigator.userAgent.includes('Android')) {
  fetch('/sasco.apk', { method: 'HEAD' }).then(({ ok }) => {
    $('app-notice').hidden = $('share-in-app').hidden = !ok;
  });
}
for (const button of document.querySelectorAll('.open-app')) {
  button.onclick = () => {
    // Opens the app in this same room. Those who do not have it yet get the file.
    const apk = encodeURIComponent(`${location.origin}/sasco.apk`);
    location.href = `intent://${location.host}${location.pathname}#Intent;scheme=https;package=app.sasco;S.browser_fallback_url=${apk};end`;
  };
}

$('share-screen').onclick = async () => {
  if (!canEncodeScreen) return showPickerError(t('use_chrome'));
  showPickerError('');
  try {
    await captureScreen(() => send({ type: 'screen', on: false }));
    send({ type: 'screen', on: true });
  } catch (error) {
    if (error.name !== 'NotAllowedError') showPickerError(t('capture_failed'));
  }
};
$('stop-sharing').onclick = () => send({ type: 'screen', on: false });

// A click inside the iframe only pauses that player; this turns it into a command for the room.
function followYoutube({ byUser }) {
  if (!media || media.loading || media.playing === isPlaying()) return;
  const ended = media.currentTime >= duration() - 1;
  if (byUser && !ended && document.visibilityState === 'visible') {
    send({ type: 'playback', playing: media.playing, position: media.currentTime });
  } else {
    syncVideo();
  }
}

function showScreen() {
  const status = current?.status;
  const ready = status === 'ready';
  $('picker').hidden = !picking && (ready || status === 'processing');
  $('picker-cancel').hidden = !picking;
  $('processing').hidden = picking || status !== 'processing';
  const sharing = ready && current.screen === myId;
  $('sharing').hidden = picking || !sharing;
  $('controls').hidden = !ready || sharing;
  $('controls').classList.toggle('live', Boolean(current?.screen));
  $('volume-note').hidden = nativeVolume || !current?.youtube;
  $('change-video').hidden = !ready || picking;
  $('title').textContent = videoTitle();

  if (status === 'processing') {
    $('processing-step').textContent = `${t(current.step)}: ${current.progress}%`;
    $('processing-bar').value = current.progress;
  }
}

function showPickerError(text) {
  $('picker-error').textContent = text;
  $('picker-error').hidden = !text;
}

function setPicking(value) {
  picking = value;
  showScreen();
}

$('change-video').onclick = () => setPicking(true);
$('processing-change').onclick = () => setPicking(true);
$('picker-cancel').onclick = () => setPicking(false);

$('youtube-form').onsubmit = (event) => {
  event.preventDefault();
  showPickerError('');
  send({ type: 'youtube', url: $('youtube-url').value });
  $('youtube-form').reset();
};

$('file').onchange = async () => {
  const [file] = $('file').files;
  $('file').value = '';
  if (!file) return;
  showPickerError('');
  try {
    await sendFile(file);
  } catch (error) {
    console.error(error);
    showPickerError(t('upload_failed'));
  }
};

const MIN_CHUNK = 256 * 1024;
const MAX_CHUNK = 5 * 1024 * 1024;
const CHUNK_ATTEMPTS = 5;

async function sendFile(file) {
  const url = `/api/salas/${roomId}/video`;
  const response = await fetch(`${url}?nome=${encodeURIComponent(file.name)}&tamanho=${file.size}`, { method: 'POST' });
  if (!response.ok) return showPickerError(t(await response.text()));
  const videoId = await response.text();

  // Cloudflare only hands over a piece once it has all of it. On a slow connection a big
  // piece would leave the progress still until the server gives up.
  let size = MIN_CHUNK;
  let start = 0;
  while (start < file.size) {
    const chunk = file.slice(start, start + size);
    const startedAt = performance.now();
    const sent = await sendChunk(`${url}/${videoId}?inicio=${start}`, chunk, videoId);
    if (!sent) return; // someone chose another video
    start += size;

    const seconds = (performance.now() - startedAt) / 1000;
    if (seconds < 2) size = Math.min(size * 2, MAX_CHUNK);
    if (seconds > 5) size = Math.max(size / 2, MIN_CHUNK);
  }
}

async function sendChunk(url, chunk, videoId) {
  for (let attempt = 1; attempt <= CHUNK_ATTEMPTS; attempt++) {
    const response = await fetch(url, { method: 'PUT', body: chunk }).catch(() => null);
    if (response?.ok) return true;
    await new Promise((resolve) => setTimeout(resolve, 2000));
    if (current?.id !== videoId) return false;
  }
  throw new Error('a piece did not arrive');
}

// Playback

// YouTube may take a while to tell the duration; until then the video has no end.
function duration() {
  return current.duration ?? (media?.duration || Infinity);
}

function expectedTime() {
  const elapsed = playback.playing ? (performance.now() - playback.receivedAt) / 1000 : 0;
  return Math.min(playback.position + elapsed, duration());
}

function isPlaying() {
  return playback.playing && expectedTime() < duration();
}

// The server says where the film is and each browser catches up. Small differences
// go away with a slight change of speed, without a jump in the picture.
function syncVideo(commanded = false) {
  if (!media) return;

  const time = expectedTime();
  const behind = time - media.currentTime;
  const loading = media === video
    ? video.seeking || video.readyState < HTMLMediaElement.HAVE_FUTURE_DATA
    : media.loading;

  if (!isPlaying()) {
    if (!media.paused) media.pause();
    if (Math.abs(behind) > (commanded ? 0.1 : 0.5) && (commanded || !loading)) media.currentTime = time;
    return;
  }

  // Jumping again while it loads would restart the loading forever.
  if (Math.abs(behind) > 1.5 && (commanded || !loading)) media.currentTime = time;
  media.playbackRate = Math.abs(behind) > 0.1 ? 1 + Math.max(-0.1, Math.min(0.1, behind / 5)) : 1;
  // Playing a video that has just ended would go back to the start.
  if (media.paused && time < duration() - 0.5) {
    media.play().then(
      () => { $('unlock').hidden = true; },
      (error) => { if (error.name === 'NotAllowedError') $('unlock').hidden = false; },
    );
  }
}

function showControls() {
  if (current?.status !== 'ready') return;
  const time = dragging ? Number($('seek').value) : expectedTime();
  if (duration() < Infinity) {
    $('seek').max = duration();
    $('duration').textContent = formatTime(duration());
  }
  if (!dragging) $('seek').value = time;
  $('time').textContent = formatTime(time);
  $('toggle').querySelector('use').setAttribute('href', isPlaying() ? '#icon-pause' : '#icon-play');
  $('toggle').setAttribute('aria-label', t(isPlaying() ? 'pause' : 'play'));
}

function togglePlay() {
  if (current?.status !== 'ready') return;
  const ended = expectedTime() >= duration();
  send({ type: 'playback', playing: !isPlaying(), position: ended ? 0 : expectedTime() });
}

setInterval(syncVideo, 1000);
setInterval(showControls, 200);
video.onloadedmetadata = () => {
  media = video;
  syncVideo(true);
};
video.onclick = togglePlay;
$('toggle').onclick = togglePlay;
$('unlock').onclick = () => syncVideo(true);

$('seek').oninput = () => { dragging = true; };
$('seek').onchange = () => {
  dragging = false;
  const position = Number($('seek').value);
  playback = { ...playback, position, receivedAt: performance.now() }; // or a play right after it would undo the jump
  send({ type: 'playback', playing: playback.playing, position });
};

video.volume = $('volume').value = localStorage.getItem('volume') ?? 1;
$('volume').oninput = () => {
  video.volume = $('volume').value;
  setScreenVolume($('volume').value);
  if (videoGain) videoGain.gain.value = $('volume').value;
  if (media) media.volume = $('volume').value;
  localStorage.setItem('volume', $('volume').value);
};

// Full screen

const player = $('player');
const isFull = () => player.classList.contains('full');

$('fullscreen').onclick = () => {
  if (document.fullscreenElement) document.exitFullscreen();
  else if (player.requestFullscreen) player.requestFullscreen();
  else setFull(!isFull()); // the iPhone has no full screen for pages, so the player covers the window
};
document.onfullscreenchange = () => setFull(Boolean(document.fullscreenElement));

// In full screen, the people and the chat move from the side to the top of the video.
function setFull(full) {
  player.classList.toggle('full', full);
  (full ? player : $('side')).append($('people'), $('chat-box'));
  openPanel('');
  $('chat').scrollTop = $('chat').scrollHeight;
}

function openPanel(panel) {
  player.dataset.panel = panel;
  $('people-toggle').setAttribute('aria-expanded', panel === 'people');
  $('people-toggle').textContent = t(panel === 'people' ? 'close_voices' : 'voices');
  $('chat-toggle').setAttribute('aria-expanded', panel === 'chat');
  $('toasts').replaceChildren();
  showUnread(panel === 'chat' ? 0 : unread);
  if (panel === 'chat') {
    $('chat').scrollTop = $('chat').scrollHeight;
    $('chat-text').focus();
  }
}

$('people-toggle').onclick = () => openPanel(player.dataset.panel === 'people' ? '' : 'people');
$('chat-toggle').onclick = () => openPanel(player.dataset.panel === 'chat' ? '' : 'chat');

let idleTimer;
player.onpointermove = player.onpointerdown = () => {
  player.classList.remove('idle');
  clearTimeout(idleTimer);
  idleTimer = setTimeout(() => player.classList.add('idle'), 2500);
};

// Voice

$('mic').onclick = async () => {
  $('mic').disabled = true;
  showMicError('');
  try {
    await setMic(!micOn);
    micOn = !micOn;
    send({ type: 'mic', on: micOn });
  } catch (error) {
    console.error(error);
    showMicError(t('mic_failed'));
  }
  $('mic').disabled = false;
  $('mic').setAttribute('aria-pressed', micOn);
  $('mic').textContent = t(micOn ? 'turn_mic_off' : 'turn_mic_on');
};

function showMicError(text) {
  $('mic-error').textContent = text;
  $('mic-error').hidden = !text;
}

const memberItems = new Map();

// Each item is kept while the person is in the room, so that a volume being dragged is not let go.
function showMembers() {
  for (const [id, item] of memberItems) {
    if (members.some((member) => member.id === id)) continue;
    item.remove();
    memberItems.delete(id);
  }
  for (const member of members) {
    if (!memberItems.has(member.id)) {
      const item = createMemberItem(member);
      memberItems.set(member.id, item);
      $('members').append(item);
    }
    const item = memberItems.get(member.id);
    item.classList.toggle('mic', member.mic);
    item.querySelector('span').textContent = member.mic ? t('mic_is_on') : '';
  }
}

function createMemberItem({ id, name }) {
  const item = document.createElement('li');
  const label = document.createElement('strong');
  label.textContent = id === myId ? t('you', { name }) : name;
  item.append(label, document.createElement('span'));
  if (id === myId) return item;

  // The id changes on every entry, so the chosen volume is saved by name.
  const key = `voz:${name}`;
  const volume = document.createElement('input');
  Object.assign(volume, { type: 'range', min: 0, max: 1, step: 0.01, value: localStorage.getItem(key) ?? 1 });
  volume.setAttribute('aria-label', t('voice_volume', { name }));
  volume.oninput = () => {
    setVoiceVolume(id, Number(volume.value));
    localStorage.setItem(key, volume.value);
  };
  setVoiceVolume(id, Number(volume.value));
  item.append(volume);
  return item;
}

// Chat

$('chat-form').onsubmit = (event) => {
  event.preventDefault();
  send({ type: 'chat', text: $('chat-text').value });
  $('chat-text').value = '';
};

// A message without a name is an event of the room, which comes as the key of a text.
function addChat({ name, text, values }) {
  const chat = $('chat');
  const atBottom = chat.scrollHeight - chat.scrollTop - chat.clientHeight < 60;
  const item = document.createElement('li');
  if (name) {
    const author = document.createElement('strong');
    author.textContent = name;
    item.append(author, ' ');
  } else {
    item.className = 'event';
  }
  item.append(name ? text : t(text, values));
  chat.append(item);
  if (atBottom) chat.scrollTop = chat.scrollHeight;
}

let unread = 0;

function showUnread(count) {
  unread = count;
  const open = player.dataset.panel === 'chat';
  $('chat-toggle').textContent = open ? t('close_chat') : unread ? `${t('chat')} (${unread})` : t('chat');
  $('chat-toggle').classList.toggle('unread', unread > 0);
}

function notifyChat({ name, text }) {
  if (!name || !isFull() || player.dataset.panel === 'chat') return;
  showUnread(unread + 1);

  const toast = document.createElement('button');
  const author = document.createElement('strong');
  author.textContent = name;
  toast.append(author, ' ', text);
  toast.onclick = () => openPanel('chat');
  $('toasts').append(toast);
  if ($('toasts').children.length > 3) $('toasts').firstChild.remove();
  setTimeout(() => toast.remove(), 6000);
}

// Others

$('copy-link').onclick = async () => {
  await navigator.clipboard.writeText(location.href);
  $('copy-link').textContent = t('link_copied');
  setTimeout(() => { $('copy-link').textContent = t('copy_link'); }, 2000);
};

function formatTime(seconds) {
  const total = Math.floor(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor(total / 60) % 60;
  const s = String(total % 60).padStart(2, '0');
  return h ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
}
