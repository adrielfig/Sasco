<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Mira vídeos junto con amigos que están lejos, en una sala que se abre con un código.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="720" alt="La sala de Sasco: el vídeo, las personas y el chat">

**[Descargar](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco tiene dos programas. El **servidor** funciona en el ordenador de una persona y guarda las salas. El **cliente** es lo que todos abren para entrar en ellas, en Windows o en un móvil Android.

## Funciones

- **Salas por código.** Crea una sala y envía su código, como `K7QPM-3XWRA`. Quien lo tenga puede entrar. No hay cuentas. Una sala vacía durante 10 minutos se borra, junto con su vídeo.
- **Todos en el mismo punto.** Cualquiera puede reproducir, pausar y saltar, y vale para toda la sala. Las diferencias pequeñas desaparecen con un ligero cambio de velocidad, sin saltos en la imagen. Retrocede o avanza 10 segundos con <kbd>J</kbd> y <kbd>K</kbd>, o con dos toques en el móvil.
- **Tus archivos o YouTube.** Envía un vídeo de hasta 10 GB, y Sasco convierte solo lo que Windows quizá no reproduzca. Los enlaces de YouTube se ven en el reproductor oficial.
- **Comparte tu pantalla.** La pantalla entera o una ventana, con imagen y sonido.
- **Voz y chat.** Habla mientras miras, sin eco y con un volumen para cada persona. Elige qué altavoz y qué micrófono usar, y sube a alguien hasta el 200 %.
- **Cámaras.** Enciende la tuya y mira a los demás junto a la película. En pantalla completa se quedan en una esquina.
- **Un cliente nativo.** Escrito en Rust con los controles, el reproductor y los códecs que Windows ya tiene. Solo hay un WebView mientras la sala ve YouTube, porque su reproductor oficial es una página web. Avisa cuando hay una versión nueva.
- **Una app para Android.** Las mismas salas, con el vídeo, la voz y el chat. También comparte la pantalla del móvil y se actualiza sola.
- **Una ventana para el servidor.** Enciéndelo y apágalo, copia su dirección y mira qué salas están abiertas, quién está en ellas y los errores que tuvieron los clientes.
- **Hecho para el internet de casa.** Quien tiene una conexión lenta se salta imágenes en vez de quedarse atrás, un envío sigue después de un corte, y el cliente vuelve solo a la sala.
- **Una dirección fija, sin dominio.** El servidor funciona en tu ordenador, detrás de una cuenta gratuita de Cloudflare, sin abrir puertos en el router.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. Cada persona de la sala lee en el suyo.

## Primeros pasos

### Cliente

1. Descarga `sasco-client.exe` de la [última versión](https://github.com/adrielfig/Sasco/releases/latest) y ábrelo. No hay que instalar nada.
2. Escribe tu nombre. El cliente de las versiones publicadas ya conoce el servidor del autor.
3. Escribe el código de una sala para entrar, o crea una y envía su código.

### Android

Descarga `sasco.apk` de la [última versión](https://github.com/adrielfig/Sasco/releases/latest) en un móvil con Android 10 o posterior, ábrelo y permite la instalación. Después funciona como el cliente.

### Servidor

Solo lo necesita una persona, en un PC con Windows de 64 bits. Instala los programas que usa:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Descarga `sasco-server.zip` de la [última versión](https://github.com/adrielfig/Sasco/releases/latest), extráelo y abre `sasco-server.exe`.
2. Haz clic en **Encender**. Tus amigos necesitan [un cliente hecho para la dirección](#compilar) que aparece.
3. Para tener siempre la misma dirección, haz clic en **Configurar la dirección fija** y entra en [Cloudflare](https://dash.cloudflare.com/sign-up). La cuenta es gratuita.

FFmpeg prepara los vídeos, cloudflared abre la dirección y Node.js solo sirve para la dirección fija.

Probado en Windows 10. Los programas no están firmados, así que Windows puede mostrar un aviso la primera vez.

## Conviene saber

- Las salas solo están en la memoria. Cerrar el servidor borra las salas y los vídeos.
- Los archivos, la voz y las pantallas pasan por el ordenador del servidor y usan su subida. Una pantalla compartida usa unos 3 Mbps por cada persona que la ve. Una cámara usa unos 0,4 Mbps.
- Algunos programas no dejan capturar su imagen, y algunos vídeos de YouTube no se reproducen fuera de YouTube.
- Quien tenga la dirección de tu servidor puede crear salas en él.
- La versión 2 sustituyó al sitio web, que sigue en la [versión 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1). El servidor, el cliente y la app deben ser de la misma versión.

## Compilar

Necesitas [Rust](https://rustup.rs) 1.89 o posterior y las herramientas de C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

El cliente y la app de las versiones publicadas solo entran en el servidor del autor. Para dar a tus amigos un cliente que entre en el tuyo, deja la dirección en él:

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Para la app de Android, instala [Android Studio](https://developer.android.com/studio) con el NDK. Aquí la dirección también es opcional:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

Un cliente o una app con una dirección dentro recibe las actualizaciones de ese servidor: deja `sasco-client.exe` y `sasco.apk` junto a `sasco-server.exe`. La primera compilación crea la clave `android/sasco.keystore`. Guarda una copia, porque sin ella no se puede actualizar la app de quienes ya la tienen.

| Dónde | Qué |
| --- | --- |
| [`client/src/`](../client/src) | El cliente: ventana, reproductor, voz y pantallas compartidas |
| [`client/texts/`](../client/texts) | Lo que dice el cliente, en cada idioma |
| [`server/src/`](../server/src) | El servidor: salas, envíos, voz y pantallas |
| [`server/panel/`](../server/panel) | La ventana del servidor |
| [`android/page/`](../android/page) | Lo que muestra la app de Android |
| [`android/src/`](../android/src) | Captura y envío de la pantalla del móvil, en Rust |
| [`link/`](../link) | La dirección fija, que funciona en Cloudflare |

Para añadir un idioma, escribe su archivo en [`client/texts/`](../client/texts) y [`android/texts/`](../android/texts), su línea en [`client/src/texts.rs`](../client/src/texts.rs) y [`android/page/i18n.js`](../android/page/i18n.js) y su bloque en [`server/panel/i18n.js`](../server/panel/i18n.js).

## Licencia

[MIT](../LICENSE): úsalo, cámbialo, compártelo y véndelo libremente, conservando el aviso de copyright.
