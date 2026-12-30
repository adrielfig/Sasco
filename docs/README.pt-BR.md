<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Assista a vídeos junto com amigos que estão longe, em uma sala que abre com um código.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/Windows%2010%2B-x64-3b6ea8)
![Rust](https://img.shields.io/badge/client-Rust%20%2B%20Win32-d8443a)
![Android](https://img.shields.io/badge/app-Android%2010%2B-7a5ea8)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="720" alt="A sala do Sasco: o vídeo, as pessoas e o chat">

**[Baixar](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

O Sasco tem dois programas. O **servidor** roda no computador de uma pessoa e guarda as salas. O **client** é o que todo mundo abre para entrar nelas, no Windows ou em um celular Android.

## Recursos

- **Salas por código.** Crie uma sala e mande o código, como `K7QPM-3XWRA`. Quem tiver o código entra. Não há contas. Uma sala vazia por 10 minutos é apagada, junto com o vídeo.
- **Todos no mesmo ponto.** Qualquer um pode dar play, pausar e pular, e vale para a sala toda. Diferenças pequenas somem com uma leve mudança de velocidade, sem pulo na imagem. Volte ou avance 10 segundos com <kbd>J</kbd> e <kbd>K</kbd>, ou com dois toques no celular.
- **Seus arquivos ou YouTube.** Envie um vídeo de até 10 GB, e o Sasco converte só o que o Windows pode não tocar. Links do YouTube tocam no player oficial.
- **Compartilhe a tela.** A tela inteira ou uma janela, com imagem e som.
- **Voz e chat.** Converse enquanto assiste, sem eco e com um volume para cada pessoa. Escolha em qual saída ouvir e qual microfone usar, e aumente alguém até 200%.
- **Câmeras.** Ligue a sua e veja os outros ao lado do filme. Em tela cheia, elas ficam em um canto.
- **Um client nativo.** Escrito em Rust com os controles, o player e os codecs que o Windows já tem. Só existe um WebView enquanto a sala assiste ao YouTube, porque o player oficial é uma página web. Ele avisa quando há uma versão nova.
- **Um app para Android.** As mesmas salas, com o vídeo, a voz e o chat. Ele também compartilha a tela do celular e se atualiza sozinho.
- **Uma janela para o servidor.** Ligue e desligue, copie o endereço e veja quais salas estão abertas, quem está nelas e os erros que os clients tiveram.
- **Feito para internet de casa.** Quem tem conexão lenta pula imagens em vez de ficar para trás, um envio continua depois que a internet cai, e o client volta sozinho para a sala.
- **Um endereço fixo, sem domínio.** O servidor roda no seu computador, atrás de uma conta gratuita da Cloudflare, sem abrir portas no roteador.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. Cada pessoa da sala lê no seu.

## Primeiros passos

### Client

1. Baixe `sasco-client.exe` da [versão mais recente](https://github.com/adrielfig/Sasco/releases/latest) e abra. Não precisa instalar nada.
2. Digite seu nome. O client dos lançamentos já conhece o servidor do autor.
3. Digite o código de uma sala para entrar, ou crie uma e mande o código.

### Android

Baixe `sasco.apk` da [versão mais recente](https://github.com/adrielfig/Sasco/releases/latest) em um celular com Android 10 ou mais novo, abra e permita a instalação. Depois ele funciona como o client.

### Servidor

Só uma pessoa precisa dele, em um PC com Windows de 64 bits. Instale os programas que ele usa:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Baixe `sasco-server.zip` da [versão mais recente](https://github.com/adrielfig/Sasco/releases/latest), extraia e abra `sasco-server.exe`.
2. Clique em **Ligar**. Seus amigos precisam de [um client feito para o endereço](#compilar) que aparece.
3. Para ter sempre o mesmo endereço, clique em **Configurar o endereço fixo** e entre na [Cloudflare](https://dash.cloudflare.com/sign-up). A conta é gratuita.

O FFmpeg prepara os vídeos, o cloudflared abre o endereço e o Node.js serve só para o endereço fixo.

Testado no Windows 10. Os programas não são assinados, então o Windows pode mostrar um aviso na primeira vez.

## Bom saber

- As salas ficam só na memória. Fechar o servidor apaga as salas e os vídeos.
- Arquivos, voz e telas passam pelo computador do servidor e usam o envio da internet dele. Uma tela compartilhada usa cerca de 3 Mbps para cada pessoa que assiste. Uma câmera usa cerca de 0,4 Mbps.
- Alguns programas não deixam capturar a imagem, e alguns vídeos do YouTube não tocam fora do YouTube.
- Quem tiver o endereço do seu servidor pode criar salas nele.
- A versão 2 substituiu o site, que continua na [versão 1.0.1](https://github.com/adrielfig/Sasco/tree/v1.0.1). O servidor, o client e o app precisam ser da mesma versão.

## Compilar

Você precisa do [Rust](https://rustup.rs) 1.89 ou mais novo e das ferramentas de C++ do Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo build --release
```

O client e o app dos lançamentos só entram no servidor do autor. Para dar aos amigos um client que entra no seu, deixe o endereço nele:

```powershell
$env:SASCO_SERVER = "sasco.<your account>.workers.dev"
cargo build --release -p sasco-client
```

Para o app do Android, instale o [Android Studio](https://developer.android.com/studio) com o NDK. Aqui o endereço também é opcional:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<your account>.workers.dev
```

Um client ou app com um endereço dentro recebe as atualizações desse servidor: deixe `sasco-client.exe` e `sasco.apk` ao lado de `sasco-server.exe`. A primeira compilação cria a chave `android/sasco.keystore`. Guarde uma cópia, porque sem ela não dá para atualizar o app de quem já tem.

| Onde | O quê |
| --- | --- |
| [`client/src/`](../client/src) | O client: janela, player, voz e telas compartilhadas |
| [`client/texts/`](../client/texts) | O que o client diz, em cada idioma |
| [`server/src/`](../server/src) | O servidor: salas, envios, voz e telas |
| [`server/panel/`](../server/panel) | A janela do servidor |
| [`android/page/`](../android/page) | O que o app do Android mostra |
| [`android/src/`](../android/src) | Captura e envio da tela do celular, em Rust |
| [`link/`](../link) | O endereço fixo, que roda na Cloudflare |

Para adicionar um idioma, escreva o arquivo dele em [`client/texts/`](../client/texts) e [`android/texts/`](../android/texts), a linha em [`client/src/texts.rs`](../client/src/texts.rs) e [`android/page/i18n.js`](../android/page/i18n.js) e o bloco em [`server/panel/i18n.js`](../server/panel/i18n.js).

## Licença

[MIT](../LICENSE): use, altere, compartilhe e venda à vontade, mantendo o aviso de direitos autorais.
