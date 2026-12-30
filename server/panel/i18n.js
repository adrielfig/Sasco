// Every text of the window. To add a language, write its block here.

export const languages = {
  en: {
    languageName: 'English',
    language: 'Language',
    server_off: 'Sasco is off.',
    server_starting: 'Opening the address. Cloudflare may take several minutes, so leave this window open.',
    server_on: 'Sasco is on. The address of the server, for the clients:',
    turn_on: 'Turn on',
    turn_off: 'Turn off',
    copy_address: 'Copy address',
    copied: 'Copied',
    no_rooms: 'No rooms open yet.',
    empty_room: 'nobody now',
    closing_turns_off: 'Closing this window turns Sasco off.',
    set_up_address: 'Set up the fixed address',
    no_fixed_address: 'This address changes every time. A fixed one needs Node.js and a free Cloudflare account.',
    no_cloudflared: 'cloudflared is not installed, so the address only works on this computer.',
    no_ffmpeg: 'FFmpeg is not installed. Without it, video files do not play, only YouTube and screens.',
    tunnel_closed: 'The connection with Cloudflare closed. Turn Sasco off and on again.',
    already_open: 'Sasco is already open on this computer.',
  },
  de: {
    languageName: 'Deutsch',
    language: 'Sprache',
    server_off: 'Sasco ist aus.',
    server_starting: 'Adresse wird geöffnet. Cloudflare kann einige Minuten brauchen, lass dieses Fenster also offen.',
    server_on: 'Sasco ist an. Die Adresse des Servers, für die Clients:',
    turn_on: 'Einschalten',
    turn_off: 'Ausschalten',
    copy_address: 'Adresse kopieren',
    copied: 'Kopiert',
    no_rooms: 'Noch keine offenen Räume.',
    empty_room: 'gerade niemand',
    closing_turns_off: 'Wenn du dieses Fenster schließt, wird Sasco ausgeschaltet.',
    set_up_address: 'Feste Adresse einrichten',
    no_fixed_address: 'Diese Adresse ändert sich jedes Mal. Für eine feste brauchst du Node.js und ein kostenloses Cloudflare-Konto.',
    no_cloudflared: 'cloudflared ist nicht installiert, deshalb funktioniert die Adresse nur auf diesem Computer.',
    no_ffmpeg: 'FFmpeg ist nicht installiert. Ohne FFmpeg laufen keine Videodateien, nur YouTube und Bildschirme.',
    tunnel_closed: 'Die Verbindung zu Cloudflare wurde beendet. Schalte Sasco aus und wieder ein.',
    already_open: 'Sasco ist auf diesem Computer schon geöffnet.',
  },
  es: {
    languageName: 'Español',
    language: 'Idioma',
    server_off: 'Sasco está apagado.',
    server_starting: 'Abriendo la dirección. Cloudflare puede tardar varios minutos, así que deja esta ventana abierta.',
    server_on: 'Sasco está encendido. La dirección del servidor, para los clientes:',
    turn_on: 'Encender',
    turn_off: 'Apagar',
    copy_address: 'Copiar dirección',
    copied: 'Copiado',
    no_rooms: 'Todavía no hay salas abiertas.',
    empty_room: 'nadie ahora',
    closing_turns_off: 'Al cerrar esta ventana, Sasco se apaga.',
    set_up_address: 'Configurar la dirección fija',
    no_fixed_address: 'Esta dirección cambia cada vez. Una fija necesita Node.js y una cuenta gratuita de Cloudflare.',
    no_cloudflared: 'cloudflared no está instalado, así que la dirección solo funciona en este ordenador.',
    no_ffmpeg: 'FFmpeg no está instalado. Sin él no se ven archivos de vídeo, solo YouTube y pantallas.',
    tunnel_closed: 'Se cerró la conexión con Cloudflare. Apaga Sasco y vuelve a encenderlo.',
    already_open: 'Sasco ya está abierto en este ordenador.',
  },
  fr: {
    languageName: 'Français',
    language: 'Langue',
    server_off: 'Sasco est arrêté.',
    server_starting: 'Ouverture de l’adresse. Cloudflare peut prendre plusieurs minutes, laissez donc cette fenêtre ouverte.',
    server_on: 'Sasco est allumé. L’adresse du serveur, pour les clients :',
    turn_on: 'Démarrer',
    turn_off: 'Arrêter',
    copy_address: 'Copier l’adresse',
    copied: 'Copié',
    no_rooms: "Aucun salon ouvert pour l'instant.",
    empty_room: "personne pour l'instant",
    closing_turns_off: 'Fermer cette fenêtre arrête Sasco.',
    set_up_address: 'Configurer l’adresse fixe',
    no_fixed_address: 'Cette adresse change à chaque fois. Une adresse fixe demande Node.js et un compte Cloudflare gratuit.',
    no_cloudflared: 'cloudflared n’est pas installé : l’adresse ne fonctionne que sur cet ordinateur.',
    no_ffmpeg: "FFmpeg n'est pas installé. Sans lui, pas de fichiers vidéo, seulement YouTube et les écrans.",
    tunnel_closed: "La connexion avec Cloudflare s'est fermée. Arrêtez Sasco puis relancez-le.",
    already_open: 'Sasco est déjà ouvert sur cet ordinateur.',
  },
  'pt-BR': {
    languageName: 'Português (Brasil)',
    language: 'Idioma',
    server_off: 'O Sasco está desligado.',
    server_starting: 'Abrindo o endereço. A Cloudflare pode levar vários minutos, então deixe esta janela aberta.',
    server_on: 'O Sasco está ligado. O endereço do servidor, para os clients:',
    turn_on: 'Ligar',
    turn_off: 'Desligar',
    copy_address: 'Copiar endereço',
    copied: 'Copiado',
    no_rooms: 'Nenhuma sala aberta ainda.',
    empty_room: 'ninguém agora',
    closing_turns_off: 'Fechar esta janela desliga o Sasco.',
    set_up_address: 'Configurar o endereço fixo',
    no_fixed_address: 'Este endereço muda toda vez. Um fixo precisa do Node.js e de uma conta gratuita da Cloudflare.',
    no_cloudflared: 'O cloudflared não está instalado, então o endereço só funciona neste computador.',
    no_ffmpeg: 'O FFmpeg não está instalado. Sem ele, arquivos de vídeo não tocam, só o YouTube e as telas.',
    tunnel_closed: 'A conexão com a Cloudflare fechou. Desligue o Sasco e ligue de novo.',
    already_open: 'O Sasco já está aberto neste computador.',
  },
  'zh-CN': {
    languageName: '简体中文',
    language: '语言',
    server_off: 'Sasco 已关闭。',
    server_starting: '正在打开地址。Cloudflare 可能需要几分钟，请不要关闭此窗口。',
    server_on: 'Sasco 已开启。客户端使用的服务器地址：',
    turn_on: '开启',
    turn_off: '关闭',
    copy_address: '复制地址',
    copied: '已复制',
    no_rooms: '还没有打开的房间。',
    empty_room: '现在没有人',
    closing_turns_off: '关闭此窗口会关闭 Sasco。',
    set_up_address: '设置固定地址',
    no_fixed_address: '这个地址每次都会变。固定地址需要 Node.js 和免费的 Cloudflare 账户。',
    no_cloudflared: '未安装 cloudflared，因此地址只能在这台电脑上使用。',
    no_ffmpeg: '未安装 FFmpeg。没有它就无法播放视频文件，只能使用 YouTube 和屏幕共享。',
    tunnel_closed: '与 Cloudflare 的连接已关闭。请关闭 Sasco 再重新开启。',
    already_open: 'Sasco 已在这台电脑上打开。',
  },
  ja: {
    languageName: '日本語',
    language: '言語',
    server_off: 'Sasco はオフです。',
    server_starting: 'アドレスを開いています。Cloudflare 側で数分かかることがあるので、このウィンドウは開いたままにしてください。',
    server_on: 'Sasco はオンです。クライアント用のサーバーアドレス：',
    turn_on: 'オンにする',
    turn_off: 'オフにする',
    copy_address: 'アドレスをコピー',
    copied: 'コピーしました',
    no_rooms: '開いている部屋はまだありません。',
    empty_room: '今はだれもいません',
    closing_turns_off: 'このウィンドウを閉じると Sasco はオフになります。',
    set_up_address: '固定アドレスを設定',
    no_fixed_address: 'このアドレスは毎回変わります。固定アドレスには Node.js と無料の Cloudflare アカウントが必要です。',
    no_cloudflared: 'cloudflared がインストールされていないため、アドレスはこのパソコンでしか使えません。',
    no_ffmpeg: 'FFmpeg が入っていません。動画ファイルは再生できず、YouTube と画面共有だけ使えます。',
    tunnel_closed: 'Cloudflare との接続が切れました。Sasco をオフにして、もう一度オンにしてください。',
    already_open: 'Sasco はこのパソコンですでに開いています。',
  },
  ko: {
    languageName: '한국어',
    language: '언어',
    server_off: 'Sasco가 꺼져 있습니다.',
    server_starting: '주소를 여는 중입니다. Cloudflare에서 몇 분 걸릴 수 있으니 이 창을 열어 두세요.',
    server_on: 'Sasco가 켜져 있습니다. 클라이언트가 쓸 서버 주소:',
    turn_on: '켜기',
    turn_off: '끄기',
    copy_address: '주소 복사',
    copied: '복사됨',
    no_rooms: '아직 열린 방이 없습니다.',
    empty_room: '지금은 아무도 없음',
    closing_turns_off: '이 창을 닫으면 Sasco가 꺼집니다.',
    set_up_address: '고정 주소 설정',
    no_fixed_address: '이 주소는 매번 바뀝니다. 고정 주소에는 Node.js와 무료 Cloudflare 계정이 필요합니다.',
    no_cloudflared: 'cloudflared가 설치되어 있지 않아 주소가 이 컴퓨터에서만 작동합니다.',
    no_ffmpeg: 'FFmpeg가 설치되어 있지 않습니다. 동영상 파일은 재생할 수 없고 YouTube와 화면 공유만 됩니다.',
    tunnel_closed: 'Cloudflare와의 연결이 끊겼습니다. Sasco를 껐다가 다시 켜세요.',
    already_open: 'Sasco가 이 컴퓨터에서 이미 열려 있습니다.',
  },
};

function findLanguage() {
  const wanted = [localStorage.getItem('language') ?? '', ...navigator.languages];
  const sameLanguage = (code) => Object.keys(languages).find((known) => known.slice(0, 2) === code.slice(0, 2));
  return wanted.map(sameLanguage).find(Boolean) ?? 'en';
}

export let language = findLanguage();

export function t(key) {
  return languages[language][key];
}

/** Fills the elements of the page that name a text. */
export function showTexts() {
  document.documentElement.lang = language;
  for (const element of document.querySelectorAll('[data-text]')) element.textContent = t(element.dataset.text);
  for (const element of document.querySelectorAll('[data-label]')) element.ariaLabel = t(element.dataset.label);
}

export function setLanguage(code) {
  language = code;
  localStorage.setItem('language', code);
  showTexts();
}
