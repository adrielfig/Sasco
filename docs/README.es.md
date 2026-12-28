<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Mira vídeos junto con amigos que están lejos, en una sala que se abre con un enlace.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/es.png" width="720" alt="La sala de Sasco: el vídeo, las personas y el chat">

**[Descargar](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## Funciones

- **Salas por enlace.** Abre una sala, envía el enlace y quien lo tenga puede entrar. No hay cuentas. Una sala vacía durante 10 minutos se borra, junto con su vídeo.
- **Todos en el mismo punto.** Cualquiera puede reproducir, pausar y saltar, y ocurre para toda la sala. Las diferencias pequeñas desaparecen con un ligero cambio de velocidad, sin saltos en la imagen.
- **Tus archivos o YouTube.** Envía un vídeo de hasta 10 GB, y Sasco convierte solo lo que los navegadores no pueden reproducir. Los enlaces de YouTube se ven en el reproductor oficial.
- **Comparte tu pantalla.** Con imagen y sonido, desde Chrome o Edge en un ordenador, o desde la aplicación en Android.
- **Voz y chat.** Hablad mientras miráis, con un volumen distinto para cada persona. En pantalla completa, las personas y el chat quedan encima del vídeo.
- **Una aplicación para Android.** Los móviles no dejan que los sitios web capturen la pantalla, así que el sitio ofrece su propia aplicación. La captura, la codificación y el envío están escritos en Rust.
- **Una ventana para el servidor.** Enciéndelo y apágalo, copia el enlace y mira qué salas están abiertas y quién está en ellas.
- **Pensado para el internet de casa.** Quien tiene una conexión lenta se salta imágenes en vez de quedarse atrás, y un envío continúa después de un corte de internet.
- **Un enlace fijo, sin dominio.** Funciona en tu ordenador, con una cuenta gratuita de Cloudflare, sin abrir puertos en el router.
- **8 idiomas.** Inglés, alemán, español, francés, portugués, chino, japonés y coreano. El sitio y la aplicación siguen el idioma del dispositivo, o el que elijas, y en una misma sala cada persona lee en el suyo.

## Primeros pasos

Necesitas un PC con Windows de 64 bits. Instala los programas que usa Sasco:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Descarga `Sasco.zip` de la [última versión](https://github.com/adrielfig/Sasco/releases/latest), extráelo y abre `sasco.exe`.
2. Haz clic en **Encender** y luego en **Abrir**. Crea una sala y envía su enlace.
3. Para tener siempre el mismo enlace, haz clic en **Configurar el enlace fijo** e inicia sesión en [Cloudflare](https://dash.cloudflare.com/sign-up). La cuenta es gratuita.

FFmpeg reproduce los archivos de vídeo, cloudflared abre el enlace y Node.js es solo para el enlace fijo. Probado en Windows 10. El programa no está firmado, así que Windows puede mostrar un aviso la primera vez.

## Aplicación para Android

Funciona en móviles de 64 bits con Android 10 o posterior. Para compilarla, instala [Android Studio](https://developer.android.com/studio) con el NDK e indica la dirección de tu sitio:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<tu cuenta>.workers.dev
```

Después, el sitio ofrece la aplicación a quien entra desde un móvil Android. La primera compilación crea la clave `android/sasco.keystore`: guarda una copia, porque sin ella no podrás actualizar la aplicación de quienes ya la tienen.

La aplicación busca versiones nuevas en GitHub y ofrece actualizarse. El archivo nuevo sale de tu sitio web, así que vuelve a generar la aplicación después de cada versión.

## Conviene saber

- Las salas se guardan solo en la memoria. Cerrar el servidor borra las salas y los vídeos.
- Los archivos, la voz y las pantallas compartidas pasan por tu ordenador y usan su velocidad de subida. Una pantalla compartida consume unos 3 Mbps por cada persona que mira.
- Algunas aplicaciones no dejan capturar su imagen o su sonido, y algunos vídeos de YouTube no se reproducen fuera de YouTube.
- Quien tenga el enlace de una sala puede entrar en ella, y quien tenga la dirección de tu sitio puede abrir una sala.

## Compilar desde el código

Necesitas [Rust](https://rustup.rs) 1.89 o posterior y las herramientas de C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| Dónde | Qué |
| --- | --- |
| [`src/`](../src) | El servidor: salas, envíos, voz y pantallas |
| [`public/`](../public) | El sitio, sin frameworks ni paso de compilación |
| [`android/src/`](../android/src) | Captura, codificación y envío de la pantalla del móvil, en Rust |
| [`android/java/`](../android/java) | La ventana y el servicio que Android exige en Java |
| [`link/`](../link) | El enlace fijo, que funciona en Cloudflare |
| [`panel/`](../panel) | La ventana del servidor |

Para añadir un idioma, escribe su bloque en [`public/i18n.js`](../public/i18n.js).

## Licencia

[MIT](../LICENSE): úsalo, modifícalo, compártelo y véndelo libremente, conservando el aviso de derechos de autor.
