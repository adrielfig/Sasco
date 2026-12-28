<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Regardez des vidéos avec des amis qui sont loin, dans un salon qui s'ouvre avec un lien.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Français</b> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/fr.png" width="720" alt="Le salon de Sasco : la vidéo, les personnes et le chat">

**[Télécharger](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## Fonctionnalités

- **Des salons par lien.** Ouvrez un salon, envoyez le lien, et toute personne qui l'a peut entrer. Il n'y a pas de comptes. Un salon vide pendant 10 minutes est effacé, avec sa vidéo.
- **Tout le monde au même point.** Chacun peut lancer, mettre en pause et avancer la vidéo, et cela vaut pour tout le salon. Les petits décalages disparaissent grâce à un léger changement de vitesse, sans saut d'image.
- **Vos fichiers ou YouTube.** Envoyez une vidéo de 10 Go au maximum, et Sasco ne convertit que ce que les navigateurs ne savent pas lire. Les liens YouTube passent par le lecteur officiel.
- **Partagez votre écran.** Avec l'image et le son, depuis Chrome ou Edge sur un ordinateur, ou depuis l'application sur Android.
- **Voix et chat.** Parlez pendant la vidéo, avec un volume séparé pour chaque personne. En plein écran, les personnes et le chat passent au-dessus de la vidéo.
- **Une application Android.** Les téléphones ne laissent pas les sites capturer l'écran, alors le site propose sa propre application. La capture, l'encodage et l'envoi sont écrits en Rust.
- **Une fenêtre pour le serveur.** Démarrez-le et arrêtez-le, copiez le lien et voyez quels salons sont ouverts et qui s'y trouve.
- **Pensé pour l'internet de la maison.** Avec une connexion lente, on saute des images au lieu de prendre du retard, et un envoi reprend après une coupure d'internet.
- **Un lien fixe, sans nom de domaine.** Il tourne sur votre ordinateur, avec un compte Cloudflare gratuit, sans ouvrir de ports sur votre box.
- **8 langues.** Anglais, allemand, espagnol, français, portugais, chinois, japonais et coréen. Le site et l'application suivent la langue de l'appareil, ou celle que vous choisissez, et dans un même salon chacun lit dans la sienne.

## Premiers pas

Il vous faut un PC sous Windows 64 bits. Installez les programmes que Sasco utilise :

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Téléchargez `Sasco.zip` depuis la [dernière version](https://github.com/adrielfig/Sasco/releases/latest), extrayez-le et ouvrez `sasco.exe`.
2. Cliquez sur **Démarrer**, puis sur **Ouvrir**. Créez un salon et envoyez son lien.
3. Pour garder toujours le même lien, cliquez sur **Configurer le lien fixe** et connectez-vous à [Cloudflare](https://dash.cloudflare.com/sign-up). Le compte est gratuit.

FFmpeg lit les fichiers vidéo, cloudflared ouvre le lien et Node.js ne sert qu'au lien fixe. Testé sous Windows 10. Le programme n'est pas signé : Windows peut afficher un avertissement la première fois.

## Application Android

Elle fonctionne sur les téléphones 64 bits avec Android 10 ou plus récent. Pour la compiler, installez [Android Studio](https://developer.android.com/studio) avec le NDK et indiquez l'adresse de votre site :

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<votre compte>.workers.dev
```

Le site propose ensuite l'application à ceux qui entrent depuis un téléphone Android. La première compilation crée la clé `android/sasco.keystore` : gardez-en une copie, car sans elle vous ne pourrez pas mettre à jour l'application de ceux qui l'ont déjà.

L'application cherche les nouvelles versions sur GitHub et propose de se mettre à jour. Le nouveau fichier vient de votre site : recréez donc l'application après chaque version.

## Bon à savoir

- Les salons ne sont gardés qu'en mémoire. Fermer le serveur efface les salons et les vidéos.
- Les fichiers, la voix et les écrans partagés passent par votre ordinateur et utilisent son débit montant. Un écran partagé prend environ 3 Mbit/s par personne qui regarde.
- Certaines applications ne laissent pas capturer leur image ou leur son, et certaines vidéos YouTube ne passent pas en dehors de YouTube.
- Toute personne qui a le lien d'un salon peut y entrer, et toute personne qui a l'adresse de votre site peut ouvrir un salon.

## Compiler depuis les sources

Il vous faut [Rust](https://rustup.rs) 1.89 ou plus récent et les outils C++ de Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| Où | Quoi |
| --- | --- |
| [`src/`](../src) | Le serveur : salons, envois, voix et écrans |
| [`public/`](../public) | Le site, sans framework ni étape de compilation |
| [`android/src/`](../android/src) | Capture, encodage et envoi de l'écran du téléphone, en Rust |
| [`android/java/`](../android/java) | La fenêtre et le service qu'Android exige en Java |
| [`link/`](../link) | Le lien fixe, qui tourne chez Cloudflare |
| [`panel/`](../panel) | La fenêtre du serveur |

Pour ajouter une langue, écrivez son bloc dans [`public/i18n.js`](../public/i18n.js).

## Licence

[MIT](../LICENSE) : utilisez, modifiez, partagez et vendez librement, en gardant la mention de copyright.
