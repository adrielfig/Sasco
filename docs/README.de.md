<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Schau Videos zusammen mit Freunden, die weit weg sind, in einem Raum, der sich mit einem Code öffnet.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/de.png" width="720" alt="Der Raum in Sasco: das Video, die Personen und der Chat">

**[Herunterladen](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco besteht aus zwei Programmen. Der **Server** läuft auf dem Computer einer Person und hält die Räume. Den **Client** öffnen alle, um sie zu betreten, unter Windows oder auf einem Android-Handy.

## Funktionen

- **Räume per Code.** Erstelle einen Raum und verschicke seinen Code, wie `K7QPM-3XWRA`. Wer ihn hat, kann eintreten. Es gibt keine Konten. Ein Raum, der 10 Minuten leer bleibt, wird samt Video gelöscht.
- **Alle an derselben Stelle.** Jeder kann abspielen, pausieren und springen, und es gilt für den ganzen Raum. Kleine Unterschiede verschwinden mit einer leichten Änderung der Geschwindigkeit, ohne Sprung im Bild. Mit <kbd>J</kbd> und <kbd>K</kbd>, oder mit zweimal Tippen auf dem Handy, geht es 10 Sekunden zurück oder vor.
- **Deine Dateien oder YouTube.** Schicke ein Video mit bis zu 10 GB, und Sasco wandelt nur um, was Windows vielleicht nicht abspielt. YouTube-Links laufen im offiziellen Player.
- **Teile deinen Bildschirm.** Den ganzen Bildschirm oder ein Fenster, mit Bild und Ton.
- **Sprache und Chat.** Sprecht beim Schauen, ohne Echo und mit eigener Lautstärke für jede Person. Lautsprecher und Mikrofon wählst du selbst, und jede Person lässt sich bis auf 200 % lauter stellen.
- **Kameras.** Schalte deine ein und sieh die anderen neben dem Film. Im Vollbild bleiben sie in einer Ecke.
- **Ein nativer Client.** In Rust geschrieben, mit den Steuerelementen, dem Player und den Codecs, die Windows schon hat. Ein WebView gibt es nur, während der Raum YouTube schaut, denn der offizielle Player ist eine Webseite. Er sagt Bescheid, wenn es eine neue Version gibt.
- **Eine Android-App.** Dieselben Räume, mit Video, Sprache und Chat. Sie teilt auch den Bildschirm des Handys und aktualisiert sich selbst.
- **Ein Fenster für den Server.** Schalte ihn an und aus, kopiere seine Adresse und sieh, welche Räume offen sind, wer darin ist und welche Fehler die Clients hatten.
- **Für das Internet zu Hause gemacht.** Bei langsamer Verbindung werden Bilder übersprungen, statt zurückzufallen, ein Upload geht nach einem Ausfall weiter, und der Client kehrt von selbst in den Raum zurück.
- **Eine feste Adresse, ohne Domain.** Der Server läuft auf deinem Computer, hinter einem kostenlosen Cloudflare-Konto, ohne offene Ports am Router.
- **8 Sprachen.** Englisch, Deutsch, Spanisch, Französisch, Portugiesisch, Chinesisch, Japanisch und Koreanisch. Jeder im Raum liest in seiner eigenen.

## Erste Schritte

### Client

1. Lade `sasco-client.exe` aus der [neuesten Version](https://github.com/adrielfig/Sasco/releases/latest) und öffne es. Es muss nichts installiert werden.
2. Gib deinen Namen ein. Der Client der Veröffentlichungen kennt den Server des Autors schon.
3. Gib den Code eines Raums ein, um ihn zu betreten, oder erstelle einen und verschicke seinen Code.

### Android

Lade `sasco.apk` von der [neuesten Version](https://github.com/adrielfig/Sasco/releases/latest) auf ein Handy mit Android 10 oder neuer, öffne die Datei und erlaube die Installation. Danach funktioniert sie wie der Client.

### Server

Nur eine Person braucht ihn, auf einem PC mit 64-Bit-Windows. Installiere die Programme, die er verwendet:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Lade `sasco-server.zip` aus der [neuesten Version](https://github.com/adrielfig/Sasco/releases/latest), entpacke es und öffne `sasco-server.exe`.
2. Klicke auf **Einschalten**. Deine Freunde brauchen [einen Client für die Adresse](#selbst-bauen), die erscheint.
3. Für immer dieselbe Adresse klicke auf **Feste Adresse einrichten** und melde dich bei [Cloudflare](https://dash.cloudflare.com/sign-up) an. Das Konto ist kostenlos.

FFmpeg bereitet Videos vor, cloudflared öffnet die Adresse und Node.js dient nur der festen Adresse.

Unter Windows 10 getestet. Die Programme sind nicht signiert, daher kann Windows beim ersten Mal warnen.

## Gut zu wissen

- Räume liegen nur im Speicher. Wenn der Server schließt, sind Räume und Videos gelöscht.
- Dateien, Sprache und Bildschirme laufen über den Computer des Servers und nutzen dessen Upload. Ein geteilter Bildschirm braucht etwa 3 Mbps pro Zuschauer. Eine Kamera braucht etwa 0,4 Mbps.
- Manche Programme lassen ihr Bild nicht aufnehmen, und manche YouTube-Videos laufen nicht außerhalb von YouTube.
- Wer die Adresse deines Servers hat, kann dort Räume erstellen.
- Version 2 hat die Website ersetzt, die weiter in [Version 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1) steht. Server, Client und App müssen dieselbe Version haben.

## Selbst bauen

Du brauchst [Rust](https://rustup.rs) 1.89 oder neuer und die C++-Werkzeuge von Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

Der Client und die App der Veröffentlichungen öffnen nur den Server des Autors. Um deinen Freunden einen Client für deinen Server zu geben, hinterlege die Adresse darin:

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Für die Android-App installiere [Android Studio](https://developer.android.com/studio) mit dem NDK. Die Adresse ist auch hier freiwillig:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

Ein Client oder eine App mit eingebauter Adresse bekommt die Updates von diesem Server: Lege `sasco-client.exe` und `sasco.apk` neben `sasco-server.exe`. Beim ersten Bauen entsteht der Schlüssel `android/sasco.keystore`. Bewahre eine Kopie auf, denn ohne ihn lässt sich die App bei denen, die sie schon haben, nicht aktualisieren.

| Wo | Was |
| --- | --- |
| [`client/src/`](../client/src) | Der Client: Fenster, Player, Sprache und geteilte Bildschirme |
| [`client/texts/`](../client/texts) | Was der Client sagt, in jeder Sprache |
| [`server/src/`](../server/src) | Der Server: Räume, Uploads, Sprache und Bildschirme |
| [`server/panel/`](../server/panel) | Das Fenster des Servers |
| [`android/page/`](../android/page) | Was die Android-App zeigt |
| [`android/src/`](../android/src) | Aufnahme und Versand des Handybildschirms, in Rust |
| [`link/`](../link) | Die feste Adresse, die bei Cloudflare läuft |

Für eine neue Sprache schreibe ihre Datei in [`client/texts/`](../client/texts) und [`android/texts/`](../android/texts), ihre Zeile in [`client/src/texts.rs`](../client/src/texts.rs) und [`android/page/i18n.js`](../android/page/i18n.js) und ihren Block in [`server/panel/i18n.js`](../server/panel/i18n.js).

## Lizenz

[MIT](../LICENSE): frei verwenden, ändern, teilen und verkaufen, solange der Copyright-Hinweis bleibt.
