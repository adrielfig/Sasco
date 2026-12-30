import { setVideoVolume, startAudio } from './audio.js';
import { startCamera } from './camera.js';
import { language, languages, setLanguage, showTexts, t } from './i18n.js';
import { watch } from './screen.js';
import { keepSpeakers, playVoice, setMic, setVoiceVolume, startVoice } from './voice.js';
import { openYoutube } from './youtube.js';

const $ = (id) => document.getElementById(id);
const video = $('video');

const PATIENCE = 25_000; // the server speaks every 10 seconds (server/src/server.rs)
const REOPEN_INTERVAL = 10_000;
const MAX_LOADING = 20_000;

let server;
let roomCode;
let roomName;
let myName;
let ws;
let myId; // only after entering a room
let lostBecause = '';
let lastFailure;
let heardAt; // when the server last said something
let members = [];
let micOn = false;
let myCamera = null; // while it is on: its id, the <video> that shows it and how to stop it
let outputs = []; // where the sound may come out, from the best to the worst

let current = null; // the video of the room
let loadedId = null; // the video in the player
let media = null; // what plays: the <video> tag or the YouTube iframe, once ready
let picking = false; // choosing another video on top of the current one
let playback = { playing: false, position: 0, receivedAt: 0 };
let dragging = false;
let reopenedAt = -Infinity;
let sharing = false; // the screen of this phone
let watchedScreen = null; // the one of someone else

// Entry

for (const [code, { language_name }] of Object.entries(languages)) {
  $('language').append(new Option(language_name, code, false, code === language));
}
$('language').onchange = () => setLanguage($('language').value);
$('name').value = localStorage.getItem('name');
showTexts();

// MainActivity.java sends a channel to speak with it, and the address that the app was built with, if any.
const { data: builtInServer, ports: [app] } = await window.hello;
app.onmessage = ({ data }) => {
  const [subject, ...values] = data.split(' ');
  if (subject === 'sharing') followCapture(values[0] === 'true');
  if (subject === 'outputs') showOutputs(values);
};
$('server').value = builtInServer || localStorage.getItem('server');
$('server').hidden = document.querySelector('label[for="server"]').hidden = Boolean(builtInServer);

$('entry-form').onsubmit = (event) => {
  event.preventDefault();
  if (ws) return; // still connecting
  myName = $('name').value.trim() || t('guest');
  server = $('server').value.trim().replace(/^\w+:\/\/|\/+$/g, '');
  roomCode = '';
  roomName = $('room-name').value.trim() || t('room_of', { name: myName });
  if (event.submitter.value === 'enter') {
    const letters = $('code').value.toUpperCase().replace(/[^A-Z0-9]/g, '');
    if (letters.length !== 10) return showEntryError(t('missing_code'));
    roomCode = `${letters.slice(0, 5)}-${letters.slice(5)}`;
    roomName = ''; // the server would create a room with this code
  }
  if (!server) return showEntryError(t('missing_server'));
  localStorage.setItem('name', $('name').value);
  localStorage.setItem('server', server);
  showEntryError(t('connecting'));
  connect();
};

function showEntryError(text) {
  $('entry-error').textContent = text;
  $('entry-error').hidden = !text;
}

function enterRoom() {
  showEntryError('');
  $('entry').hidden = true;
  $('room').hidden = false;
  history.pushState(null, ''); // so that the back button of the phone leaves the room
  startAudio();
  setVolume(Number($('volume').value));
  startVoice(sendAudio);
}

window.onpopstate = () => location.reload();
$('leave').onclick = () => history.back();

// Connection

function connect() {
  const socket = new WebSocket(`wss://${server}/ws`);
  ws = socket;
  heardAt = performance.now();
  socket.onopen = () => send({ type: 'join', room: roomCode, room_name: roomName, name: myName });
  socket.binaryType = 'arraybuffer';
  socket.onmessage = ({ data }) => {
    if (ws !== socket) return;
    heardAt = performance.now();
    if (typeof data === 'string') handleMessage(JSON.parse(data));
    else playVoice(data);
  };
  socket.onclose = ({ code }) => { if (ws === socket) loseConnection('server_unreachable', `closed with code ${code}`); };
}

function loseConnection(error, detail) {
  const socket = ws;
  ws = null;
  socket.close();
  if (!myId) return showEntryError(t(error));
  lostBecause ||= detail; // the others are of the attempts to return
  $('offline').hidden = false;
  setTimeout(connect, 2000);
}

// A dead connection may stay open without any error, with nothing working.
setInterval(() => {
  if (ws && performance.now() - heardAt > PATIENCE) loseConnection('server_unreachable', 'silence');
}, 1000);

function send(message) {
  if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify(message));
}

// Shows the error in the window of the server. `problem` is a key of server/panel/i18n.js.
function report(problem, detail) {
  send({ type: 'report', device: 'phone', problem, detail: String(detail) });
}

window.onerror = (message, file, line) => {
  if (message !== lastFailure) report('app_failed', `${message} (${file}:${line})`); // some repeat with every image
  lastFailure = message;
};
window.onunhandledrejection = ({ reason }) => report('app_failed', reason?.stack ?? reason);

// On a choking connection, drops voice instead of delivering all of it late.
function sendAudio(packet) {
  if (ws?.readyState === WebSocket.OPEN && ws.bufferedAmount < 4000) ws.send(packet);
}

function handleMessage(message) {
  if (message.type === 'welcome') {
    if (!myId) enterRoom();
    myId = message.id;
    if (lostBecause) report('connection_lost', lostBecause);
    lostBecause = '';
    // To create the same room again if the server restarts
    roomCode = message.room;
    roomName = message.room_name;
    $('offline').hidden = true;
    $('chat').replaceChildren();
    message.chat.forEach(addChat);
    if (micOn) send({ type: 'mic', on: true });
    if (myCamera) send({ type: 'camera', id: myCamera.id });
    $('camera').hidden = !message.cameras;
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
  if (message.type === 'error') {
    if (myId) showPickerError(t(message.text));
    else loseConnection(message.text);
  }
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
  $('youtube').replaceChildren();
  $('youtube').hidden = !current?.youtube;
  $('screen-image').hidden = !current?.screen;
  $('screen-image').width = 0; // clears the image of the last screen
  $('screen-note').hidden = true;
  video.hidden = Boolean(current?.youtube || current?.screen);
  video.removeAttribute('src');
  video.load();
  watchedScreen?.stop();
  watchedScreen = null;
  if (current?.screen !== myId) stopSharing();
  if (!loadedId) return;

  if (current.screen) {
    if (current.screen !== myId) showSharedScreen();
    else if (sharing) app.postMessage(`send ${imagesUrl(current.id, 'enviar')}`);
    else send({ type: 'screen', on: false });
    return;
  }

  if (!current.youtube) {
    video.src = `https://${server}/media/${loadedId}/video.mp4`;
    return;
  }

  const id = loadedId;
  const failed = (text) => {
    if (id !== loadedId) return;
    report('youtube_failed', text);
    giveUpVideo(text);
  };
  try {
    const player = await openYoutube($('youtube'), current.youtube, { onStateChange: followYoutube, onError: failed });
    if (id !== loadedId) return;
    media = player;
    setVolume(Number($('volume').value));
    current.title = media.title;
    $('title').textContent = videoTitle();
    syncVideo(true);
  } catch (error) {
    failed(error.message);
  }
}

function giveUpVideo(text) {
  setPicking(true);
  showPickerError(text);
}

function videoTitle() {
  if (current?.screen) return t('screen_of', { name: current.title });
  if (current?.youtube) return current.title || t('youtube_video');
  return current?.title ?? '';
}

// Of a screen or a camera
function imagesUrl(id, action) {
  return `wss://${server}/api/salas/${roomCode}/tela/${id}/${action}`;
}

function showSharedScreen() {
  $('screen-note').textContent = t('connecting_screen', { name: current.title });
  $('screen-note').hidden = false;
  watchedScreen = watch(imagesUrl(current.id, 'assistir'), {
    canvas: $('screen-image'),
    volume: () => $('volume').value,
    onImage: () => { $('screen-note').hidden = true; },
  });
}

$('share-screen').onclick = () => {
  showPickerError('');
  app.postMessage('capture');
};

// The person allowed or refused the capture, or ended it from the notifications of Android.
function followCapture(active) {
  if (sharing || active) send({ type: 'screen', on: active });
  sharing = active;
}

function stopSharing() {
  sharing = false;
  app.postMessage('stop');
}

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
  $('big-play').hidden = !ready || Boolean(current.screen);
  $('controls').classList.toggle('live', Boolean(current?.screen));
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
    report('upload_failed', error);
    showPickerError(t('upload_failed'));
  }
};

const MIN_CHUNK = 256 * 1024;
const MAX_CHUNK = 5 * 1024 * 1024;
const CHUNK_ATTEMPTS = 5;

async function sendFile(file) {
  const url = `https://${server}/api/salas/${roomCode}/video`;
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
    media.play().catch(() => {}); // a pause may come before it begins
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
  $('big-play').classList.toggle('gone', isPlaying());
}

function togglePlay() {
  if (current?.status !== 'ready') return;
  const ended = expectedTime() >= duration();
  send({ type: 'playback', playing: !isPlaying(), position: ended ? 0 : expectedTime() });
}

function jumpTo(position) {
  playback = { ...playback, position, receivedAt: performance.now() }; // or a play right after it would undo the jump
  send({ type: 'playback', playing: playback.playing, position });
}

function skip(seconds) {
  if (current?.status === 'ready') jumpTo(Math.max(0, Math.min(expectedTime() + seconds, duration())));
}

setInterval(syncVideo, 1000);
setInterval(showControls, 200);
video.onloadedmetadata = () => {
  media = video;
  syncVideo(true);
};
// The internet may drop in the middle of the film. A film that keeps failing is broken.
video.onerror = () => {
  if (!loadedId) return;
  report('video_failed', `${video.error?.code} ${video.error?.message}`);
  const played = media === video;
  if (!played || performance.now() - reopenedAt < REOPEN_INTERVAL) return giveUpVideo(t('video_failed'));
  reopenedAt = performance.now();
  loadMedia();
};

// A connection that dies in silence leaves the player waiting forever, without any error.
let loadingSince = null;
setInterval(() => {
  const loading = video.src && (media !== video || (isPlaying() && video.readyState < HTMLMediaElement.HAVE_FUTURE_DATA));
  if (!loading) loadingSince = null;
  else if (performance.now() - (loadingSince ??= performance.now()) > MAX_LOADING) {
    loadingSince = null;
    report('video_stuck', `at ${Math.round(expectedTime())} s`);
    loadMedia();
  }
}, 1000);
$('toggle').onclick = $('big-play').onclick = togglePlay;
$('back').onclick = () => skip(-10);
$('forward').onclick = () => skip(10);

// A tap in the middle plays or pauses, and two at a side skip 10 seconds. More taps skip more.
let lastTap = { side: 0, at: 0, skipped: 0 };
$('screen').onclick = ({ target, clientX, timeStamp }) => {
  if (![video, $('shield'), $('screen')].includes(target)) return;
  const { left, width } = $('screen').getBoundingClientRect();
  const side = Math.floor(((clientX - left) / width) * 3) - 1; // -1, 0 or 1
  if (side === 0) return togglePlay();

  const again = lastTap.side === side && timeStamp - lastTap.at < 400;
  const skipped = again ? lastTap.skipped + side * 10 : 0;
  lastTap = { side, at: timeStamp, skipped };
  if (skipped) {
    skip(side * 10);
    showSkipped(skipped);
  }
};

function showSkipped(seconds) {
  $('skipped').textContent = `${seconds > 0 ? '+' : '−'}${Math.abs(seconds)} s`;
  $('skipped').classList.toggle('forward', seconds > 0);
  $('skipped').getAnimations().forEach((animation) => animation.cancel());
  $('skipped').animate({ opacity: [1, 1, 0], transform: ['scale(.8)', 'scale(1)', 'scale(1)'] }, 700);
}

$('seek').oninput = () => { dragging = true; };
$('seek').onchange = () => {
  dragging = false;
  jumpTo(Number($('seek').value));
};

prepareVolume($('volume'), 'volume', setVolume);

function setVolume(volume) {
  setVideoVolume(video, volume);
  watchedScreen?.setVolume(volume);
  if (media && media !== video) media.volume = volume;
}

// 1 is the original volume, and it goes up to twice that. The choice is saved with this key.
function prepareVolume(slider, key, onChange) {
  const show = () => slider.classList.toggle('louder', slider.value > 1);
  Object.assign(slider, { min: 0, max: 2, step: 0.01, value: localStorage.getItem(key) ?? 1 });
  show();
  slider.oninput = () => {
    if (Math.abs(slider.value - 1) < 0.06) slider.value = 1; // easier to find again
    show();
    localStorage.setItem(key, slider.value);
    onChange(Number(slider.value));
  };
}

// Full screen

const player = $('player');
const isFull = () => player.classList.contains('full');

$('fullscreen').onclick = () => {
  if (document.fullscreenElement) document.exitFullscreen();
  else player.requestFullscreen();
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
  showDeviceError('');
  try {
    await setMic(!micOn);
    micOn = !micOn;
    send({ type: 'mic', on: micOn });
  } catch (error) {
    report('mic_failed', error);
    showDeviceError(t('mic_failed'));
  }
  $('mic').disabled = false;
  $('mic').setAttribute('aria-pressed', micOn);
  $('mic').textContent = t(micOn ? 'turn_mic_off' : 'turn_mic_on');
  useOutput();
};

function showDeviceError(text) {
  $('device-error').textContent = text;
  $('device-error').hidden = !text;
}

function showOutputs(kinds) {
  outputs = kinds;
  useOutput();
}

// SoundOutput.java only has a say while the microphone is on.
function useOutput() {
  $('output').hidden = !micOn || outputs.length < 2;
  if (!micOn) return app.postMessage('release-output');
  const chosen = localStorage.getItem('output');
  const output = outputs.includes(chosen) ? chosen : outputs[0];
  $('output').replaceChildren(...outputs.map((kind) => new Option(t(`output_${kind}`), kind, false, kind === output)));
  if (output) app.postMessage(`output ${output}`);
}

$('output').onchange = () => {
  localStorage.setItem('output', $('output').value);
  useOutput();
};

// Cameras

$('camera').onclick = () => (myCamera ? stopMyCamera() : startMyCamera());

$('facing').value = localStorage.getItem('facing') ?? 'user';
$('facing').onchange = () => {
  localStorage.setItem('facing', $('facing').value);
  stopMyCamera();
  startMyCamera();
};

async function startMyCamera() {
  $('camera').disabled = $('facing').disabled = true;
  showDeviceError('');
  const id = crypto.randomUUID();
  const facingMode = $('facing').value;
  const video = document.createElement('video');
  Object.assign(video, { muted: true, autoplay: true, playsInline: true });
  video.classList.toggle('mirror', facingMode === 'user');
  try {
    const stop = await startCamera({ video, facingMode, url: imagesUrl(id, 'enviar'), onError: failCamera });
    myCamera = { id, video, stop };
    send({ type: 'camera', id });
  } catch (error) {
    failCamera(error);
  }
  $('camera').disabled = $('facing').disabled = false;
  showMyCamera();
}

function stopMyCamera() {
  myCamera?.stop();
  myCamera = null;
  send({ type: 'camera', id: null });
  showMyCamera();
}

function failCamera(error) {
  report('camera_failed', error);
  stopMyCamera();
  showDeviceError(t('camera_failed'));
}

function showMyCamera() {
  $('camera').setAttribute('aria-pressed', Boolean(myCamera));
  $('camera').textContent = t(myCamera ? 'turn_camera_off' : 'turn_camera_on');
  $('facing').hidden = !myCamera;
}

const shownCameras = new Map(); // by the id of the person

function showCameras() {
  for (const [id, { camera, element, watched }] of shownCameras) {
    if (members.some((member) => member.id === id && member.camera === camera)) continue;
    watched?.stop();
    element.remove();
    shownCameras.delete(id);
  }
  for (const { id, camera } of members) {
    if (!camera || shownCameras.has(id)) continue;
    const mine = camera === myCamera?.id;
    const element = mine ? myCamera.video : document.createElement('canvas');
    memberItems.get(id).prepend(element);
    if (mine) element.play(); // it stops when it leaves the page, as when the connection drops
    const watched = mine ? null : watch(imagesUrl(camera, 'assistir'), { canvas: element });
    shownCameras.set(id, { camera, element, watched });
  }
}

// People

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
  showCameras();
}

function createMemberItem({ id, name }) {
  const item = document.createElement('li');
  const label = document.createElement('strong');
  label.textContent = id === myId ? t('you', { name }) : name;
  item.append(label, document.createElement('span'));
  if (id === myId) return item;

  // The id changes on every entry, so the chosen volume is saved by name.
  const volume = document.createElement('input');
  volume.type = 'range';
  volume.setAttribute('aria-label', t('voice_volume', { name }));
  prepareVolume(volume, `voz:${name}`, (value) => setVoiceVolume(id, value));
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

$('copy-code').onclick = async () => {
  await navigator.clipboard.writeText(roomCode);
  $('copy-code').textContent = t('copied');
  setTimeout(() => { $('copy-code').textContent = t('copy_code'); }, 2000);
};

function formatTime(seconds) {
  const total = Math.floor(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor(total / 60) % 60;
  const s = String(total % 60).padStart(2, '0');
  return h ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
}
