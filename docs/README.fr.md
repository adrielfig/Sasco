<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Regardez des vidéos avec des amis qui sont loin, dans un salon qui s’ouvre avec un code.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/fr.png" width="720" alt="Le salon de Sasco : la vidéo, les personnes et le chat">

**[Télécharger](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

Sasco a deux programmes. Le **serveur** tourne sur l’ordinateur d’une personne et garde les salons. Le **client** est ce que tout le monde ouvre pour y entrer, sur Windows ou sur un téléphone Android.

## Fonctions

- **Des salons par code.** Créez un salon et envoyez son code, comme `K7QPM-3XWRA`. Ceux qui l’ont peuvent entrer. Il n’y a pas de compte. Un salon vide pendant 10 minutes est effacé, avec sa vidéo.
- **Tout le monde au même point.** Chacun peut lancer, mettre en pause et avancer, et cela vaut pour tout le salon. Les petits écarts disparaissent avec un léger changement de vitesse, sans saut dans l’image. Reculez ou avancez de 10 secondes avec <kbd>J</kbd> et <kbd>K</kbd>, ou en touchant deux fois l’écran du téléphone.
- **Vos fichiers ou YouTube.** Envoyez une vidéo de 10 Go au maximum, et Sasco ne convertit que ce que Windows pourrait ne pas lire. Les liens YouTube passent dans le lecteur officiel.
- **Partagez votre écran.** L’écran entier ou une fenêtre, avec l’image et le son.
- **Voix et chat.** Parlez en regardant, sans écho et avec un volume pour chaque personne. Choisissez la sortie du son et le micro, et montez le volume de quelqu’un jusqu’à 200 %.
- **Caméras.** Activez la vôtre et voyez les autres à côté du film. En plein écran, elles restent dans un coin.
- **Un client natif.** Écrit en Rust avec les contrôles, le lecteur et les codecs que Windows a déjà. Un WebView n’existe que pendant que le salon regarde YouTube, car son lecteur officiel est une page web. Il prévient quand il y a une nouvelle version.
- **Une application Android.** Les mêmes salons, avec la vidéo, la voix et le chat. Elle partage aussi l’écran du téléphone et se met à jour toute seule.
- **Une fenêtre pour le serveur.** Allumez-le et éteignez-le, copiez son adresse et voyez quels salons sont ouverts, qui s’y trouve et les erreurs qu’ont eues les clients.
- **Fait pour l’internet de la maison.** Une connexion lente saute des images au lieu de prendre du retard, un envoi continue après une coupure, et le client revient seul dans le salon.
- **Une adresse fixe, sans domaine.** Le serveur tourne sur votre ordinateur, derrière un compte Cloudflare gratuit, sans ouvrir de ports sur la box.
- **8 langues.** Anglais, allemand, espagnol, français, portugais, chinois, japonais et coréen. Chacun lit le salon dans la sienne.

## Premiers pas

### Client

1. Téléchargez `sasco-client.exe` depuis la [dernière version](https://github.com/adrielfig/Sasco/releases/latest) et ouvrez-le. Il n’y a rien à installer.
2. Saisissez votre nom. Le client des versions publiées connaît déjà le serveur de l’auteur.
3. Saisissez le code d’un salon pour y entrer, ou créez-en un et envoyez son code.

### Android

Téléchargez `sasco.apk` depuis la [dernière version](https://github.com/adrielfig/Sasco/releases/latest) sur un téléphone avec Android 10 ou plus récent, ouvrez-le et autorisez l’installation. Ensuite, elle fonctionne comme le client.

### Serveur

Une seule personne en a besoin, sur un PC avec Windows 64 bits. Installez les programmes qu’il utilise :

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Téléchargez `sasco-server.zip` depuis la [dernière version](https://github.com/adrielfig/Sasco/releases/latest), extrayez-le et ouvrez `sasco-server.exe`.
2. Cliquez sur **Démarrer**. Vos amis ont besoin [d’un client fait pour l’adresse](#compiler) qui apparaît.
3. Pour avoir toujours la même adresse, cliquez sur **Configurer l’adresse fixe** et connectez-vous à [Cloudflare](https://dash.cloudflare.com/sign-up). Le compte est gratuit.

FFmpeg prépare les vidéos, cloudflared ouvre l’adresse et Node.js ne sert qu’à l’adresse fixe.

Testé sur Windows 10. Les programmes ne sont pas signés : Windows peut afficher un avertissement la première fois.

## Bon à savoir

- Les salons ne sont gardés qu’en mémoire. Fermer le serveur efface les salons et les vidéos.
- Les fichiers, la voix et les écrans passent par l’ordinateur du serveur et utilisent son débit montant. Un écran partagé prend environ 3 Mbps par personne qui regarde. Une caméra prend environ 0,4 Mbps.
- Certains programmes ne laissent pas capturer leur image, et certaines vidéos YouTube ne passent pas en dehors de YouTube.
- Ceux qui ont l’adresse de votre serveur peuvent y créer des salons.
- La version 2 a remplacé le site, qui reste dans la [version 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1). Le serveur, le client et l’application doivent être de la même version.

## Compiler

Il faut [Rust](https://rustup.rs) 1.89 ou plus récent et les outils C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

Le client et l’application des versions publiées n’ouvrent que le serveur de l’auteur. Pour donner à vos amis un client qui ouvre le vôtre, laissez-y son adresse :

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Pour l’application Android, installez [Android Studio](https://developer.android.com/studio) avec le NDK. Ici aussi, l’adresse est facultative :

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

Un client ou une application qui contient une adresse reçoit ses mises à jour de ce serveur : laissez `sasco-client.exe` et `sasco.apk` à côté de `sasco-server.exe`. La première compilation crée la clé `android/sasco.keystore`. Gardez-en une copie, car sans elle on ne peut pas mettre à jour l’application de ceux qui l’ont déjà.

| Où | Quoi |
| --- | --- |
| [`client/src/`](../client/src) | Le client : fenêtre, lecteur, voix et écrans partagés |
| [`client/texts/`](../client/texts) | Ce que dit le client, dans chaque langue |
| [`server/src/`](../server/src) | Le serveur : salons, envois, voix et écrans |
| [`server/panel/`](../server/panel) | La fenêtre du serveur |
| [`android/page/`](../android/page) | Ce que montre l’application Android |
| [`android/src/`](../android/src) | Capture et envoi de l’écran du téléphone, en Rust |
| [`link/`](../link) | L’adresse fixe, qui tourne sur Cloudflare |

Pour ajouter une langue, écrivez son fichier dans [`client/texts/`](../client/texts) et [`android/texts/`](../android/texts), sa ligne dans [`client/src/texts.rs`](../client/src/texts.rs) et [`android/page/i18n.js`](../android/page/i18n.js) et son bloc dans [`server/panel/i18n.js`](../server/panel/i18n.js).

## Licence

[MIT](../LICENSE): utilisez, modifiez, partagez et vendez librement, en gardant la mention de copyright.
