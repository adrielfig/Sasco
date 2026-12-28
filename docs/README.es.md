<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Mira vídeos junto con amigos que están lejos, en una sala que se abre con un enlace.

![Windows](https://img.shields.io/badge/server-Windows-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="720" alt="La sala de Sasco: el vídeo, las personas y el chat">

**[Empezar](#primeros-pasos)**

</div>

## Funciones

- **Salas por enlace.** Abre una sala, envía el enlace y quien lo tenga puede entrar. No hay cuentas. Una sala vacía durante 10 minutos se borra, junto con su vídeo.
- **Todos en el mismo punto.** Cualquiera puede reproducir, pausar y saltar, y ocurre para toda la sala. Las diferencias pequeñas desaparecen con un ligero cambio de velocidad, sin saltos en la imagen.
- **Tus archivos o YouTube.** Envía un vídeo de hasta 10 GB, y Sasco convierte solo lo que los navegadores no pueden reproducir. Los enlaces de YouTube se ven en el reproductor oficial.
- **Comparte tu pantalla.** Con imagen y sonido, desde Chrome o Edge en un ordenador, o desde la aplicación en Android.
- **Voz y chat.** Hablad mientras miráis, con un volumen distinto para cada persona. En pantalla completa, las personas y el chat quedan encima del vídeo.
- **Una aplicación para Android.** Los móviles no dejan que los sitios web capturen la pantalla, así que el sitio ofrece su propia aplicación. La captura, la codificación y el envío están escritos en Rust.
- **Pensado para el internet de casa.** Quien tiene una conexión lenta se salta imágenes en vez de quedarse atrás, y un envío continúa después de un corte de internet.
- **Un enlace fijo, sin dominio.** Funciona en tu ordenador, con una cuenta gratuita de Cloudflare, sin abrir puertos en el router.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. El sitio y la aplicación siguen el idioma del dispositivo, o el que elijas, y en una misma sala cada persona lee en el suyo.

## Primeros pasos

Necesitas un PC con Windows, [Rust](https://rustup.rs) 1.89 o posterior, [FFmpeg](https://ffmpeg.org), [cloudflared](https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/), [Node.js](https://nodejs.org) y [PowerShell 7](https://learn.microsoft.com/powershell/), y una cuenta gratuita de [Cloudflare](https://dash.cloudflare.com/sign-up).

1. Descarga el código e inicia sesión en Cloudflare. Solo hace falta una vez.

   ```powershell
   git clone https://github.com/adrielfig/Sasco.git
   cd Sasco
   npx wrangler@4 login
   ```

2. Inicia Sasco. Ctrl+C lo apaga.

   ```powershell
   pwsh sasco.ps1
   ```

3. Abre `https://sasco.<tu cuenta>.workers.dev`, crea una sala y envía su enlace.

Para usarlo solo en tu ordenador, ejecuta `cargo run --release` y abre http://localhost:3000.

## Aplicación para Android

Funciona en móviles de 64 bits con Android 10 o posterior. Para compilarla, instala [Android Studio](https://developer.android.com/studio) con el NDK e indica la dirección de tu sitio:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<tu cuenta>.workers.dev
```

Después, el sitio ofrece la aplicación a quien entra desde un móvil Android. La primera compilación crea la clave `android/sasco.keystore`: guarda una copia, porque sin ella no podrás actualizar la aplicación de quienes ya la tienen.

## Conviene saber

- Las salas se guardan solo en la memoria. Cerrar el servidor borra las salas y los vídeos.
- Los archivos, la voz y las pantallas compartidas pasan por tu ordenador y usan su velocidad de subida. Una pantalla compartida consume unos 3 Mbps por cada persona que mira.
- Algunas aplicaciones no dejan capturar su imagen o su sonido, y algunos vídeos de YouTube no se reproducen fuera de YouTube.
- Quien tenga el enlace de una sala puede entrar en ella, y quien tenga la dirección de tu sitio puede abrir una sala.

## El código

| Dónde | Qué |
| --- | --- |
| [`src/`](../src) | El servidor: salas, envíos, voz y pantallas |
| [`public/`](../public) | El sitio, sin frameworks ni paso de compilación |
| [`android/src/`](../android/src) | Captura, codificación y envío de la pantalla del móvil, en Rust |
| [`android/java/`](../android/java) | La ventana y el servicio que Android exige en Java |
| [`link/`](../link) | El enlace fijo, que funciona en Cloudflare |
| [`sasco.ps1`](../sasco.ps1) | Inicia todo |

Para añadir un idioma, escribe su bloque en [`public/i18n.js`](../public/i18n.js).

## Licencia

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de derechos de autor.
