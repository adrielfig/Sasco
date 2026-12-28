<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Schau Videos zusammen mit Freunden, die weit weg sind, in einem Raum, der sich mit einem Link öffnet.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="720" alt="Der Raum in Sasco: das Video, die Personen und der Chat">

**[Herunterladen](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## Funktionen

- **Räume per Link.** Öffne einen Raum, verschicke den Link, und wer ihn hat, kann eintreten. Es gibt keine Konten. Ein Raum, der 10 Minuten leer bleibt, wird samt seinem Video gelöscht.
- **Alle an derselben Stelle.** Jeder kann abspielen, anhalten und springen, und es gilt für den ganzen Raum. Kleine Abweichungen verschwinden durch eine leicht geänderte Geschwindigkeit, ohne Sprung im Bild.
- **Eigene Dateien oder YouTube.** Lade ein Video mit bis zu 10 GB hoch, und Sasco wandelt nur um, was Browser nicht abspielen können. YouTube-Links laufen im offiziellen Player.
- **Bildschirm teilen.** Mit Bild und Ton, aus Chrome oder Edge am Computer oder aus der App unter Android.
- **Sprache und Chat.** Unterhaltet euch beim Schauen, mit eigener Lautstärke für jede Person. Im Vollbild liegen die Personen und der Chat über dem Video.
- **Eine Android-App.** Handys lassen Websites den Bildschirm nicht aufnehmen, deshalb bietet die Website eine eigene App an. Aufnahme, Kodierung und Versand sind in Rust geschrieben.
- **Ein Fenster für den Server.** Schalte ihn ein und aus, kopiere den Link und sieh, welche Räume offen sind und wer darin ist.
- **Für das Internet zu Hause gemacht.** Bei langsamer Verbindung werden Bilder übersprungen, statt zurückzufallen, und ein Upload geht nach einem Ausfall des Internets weiter.
- **Ein fester Link, ohne Domain.** Es läuft auf deinem Computer, mit einem kostenlosen Cloudflare-Konto und ohne offene Ports am Router.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Website und App folgen der Sprache des Geräts oder der, die du wählst, und in einem Raum liest jeder alles in seiner eigenen.

## Erste Schritte

Du brauchst einen PC mit 64-Bit-Windows. Installiere die Programme, die Sasco nutzt:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Lade `Sasco.zip` aus dem [neuesten Release](https://github.com/adrielfig/Sasco/releases/latest) herunter, entpacke es und öffne `sasco.exe`.
2. Klicke auf **Einschalten** und dann auf **Öffnen**. Erstelle einen Raum und verschicke seinen Link.
3. Damit der Link immer gleich bleibt, klicke auf **Festen Link einrichten** und melde dich bei [Cloudflare](https://dash.cloudflare.com/sign-up) an. Das Konto ist kostenlos.

FFmpeg spielt Videodateien ab, cloudflared öffnet den Link, und Node.js ist nur für den festen Link. Getestet unter Windows 10. Das Programm ist nicht signiert, daher zeigt Windows beim ersten Mal vielleicht eine Warnung.

## Android-App

Sie läuft auf 64-Bit-Handys mit Android 10 oder neuer. Um sie zu erstellen, installiere [Android Studio](https://developer.android.com/studio) mit dem NDK und gib die Adresse deiner Website an:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<dein Konto>.workers.dev
```

Danach bietet die Website die App allen an, die mit einem Android-Handy eintreten. Beim ersten Mal entsteht der Schlüssel `android/sasco.keystore`: Bewahre eine Kopie auf, denn ohne ihn kannst du die App bei denen, die sie schon haben, nicht aktualisieren.

Die App sucht auf GitHub nach neuen Versionen und bietet an, sich zu aktualisieren. Die neue Datei kommt von deiner Website, also erstelle die App nach jedem Release neu.

## Gut zu wissen

- Räume bleiben nur im Arbeitsspeicher. Wird der Server beendet, sind die Räume und die Videos gelöscht.
- Dateien, Sprache und geteilte Bildschirme laufen über deinen Computer und nutzen seinen Upload. Ein geteilter Bildschirm braucht etwa 3 Mbit/s pro zuschauender Person.
- Manche Apps lassen ihr Bild oder ihren Ton nicht aufnehmen, und manche YouTube-Videos laufen nicht außerhalb von YouTube.
- Wer den Link eines Raums hat, kann ihn betreten, und wer die Adresse deiner Website hat, kann einen Raum öffnen.

## Aus dem Quellcode erstellen

Du brauchst [Rust](https://rustup.rs) 1.89 oder neuer und die C++-Build-Tools von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| Wo | Was |
| --- | --- |
| [`src/`](../src) | Der Server: Räume, Uploads, Sprache und Bildschirme |
| [`public/`](../public) | Die Website, ohne Frameworks und ohne Build-Schritt |
| [`android/src/`](../android/src) | Aufnahme, Kodierung und Versand des Handybildschirms, in Rust |
| [`android/java/`](../android/java) | Das Fenster und der Dienst, die Android in Java verlangt |
| [`link/`](../link) | Der feste Link, der bei Cloudflare läuft |
| [`panel/`](../panel) | Das Fenster des Servers |

Um eine Sprache hinzuzufügen, schreibe ihren Block in [`public/i18n.js`](../public/i18n.js).

## Lizenz

[MIT](../LICENSE): frei nutzen, ändern, teilen und verkaufen, solange der Copyright-Hinweis erhalten bleibt.
