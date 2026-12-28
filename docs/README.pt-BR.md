<div align="center">

<img src="../assets/sasco.png" width="96" alt="">

# Sasco

Assista a vídeos junto com amigos que estão longe, em uma sala que abre com um link.

[![Release](https://img.shields.io/github/v/release/adrielfig/Sasco?color=ffcf8f)](https://github.com/adrielfig/Sasco/releases/latest)
![Windows](https://img.shields.io/badge/server-Windows%20x64-3b6ea8)
![Android](https://img.shields.io/badge/app-Android%2010%2B-d8443a)
[![License: MIT](https://img.shields.io/badge/license-MIT-4c9a6a)](../LICENSE)

<a href="../README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <b>Português (Brasil)</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a>

<img src="../assets/preview/pt-BR.png" width="720" alt="A sala do Sasco: o vídeo, as pessoas e o chat">

**[Baixar](https://github.com/adrielfig/Sasco/releases/latest)**

</div>

## Recursos

- **Salas por link.** Abra uma sala, mande o link, e quem o tiver pode entrar. Não há contas. Uma sala vazia por 10 minutos é apagada, junto com o vídeo.
- **Todos no mesmo ponto.** Qualquer pessoa pode dar play, pausar e pular, e isso vale para a sala inteira. Diferenças pequenas somem com uma leve mudança de velocidade, sem pulo na imagem.
- **Seus arquivos ou o YouTube.** Envie um vídeo de até 10 GB, e o Sasco converte só o que os navegadores não conseguem tocar. Links do YouTube tocam no player oficial.
- **Compartilhe a tela.** Com imagem e som, pelo Chrome ou Edge no computador, ou pelo aplicativo no Android.
- **Voz e chat.** Conversem enquanto assistem, com um volume separado para cada pessoa. Em tela cheia, as pessoas e o chat ficam por cima do vídeo.
- **Um aplicativo para Android.** Celulares não deixam sites capturarem a tela, então o site oferece um aplicativo próprio. A captura, a codificação e o envio são escritos em Rust.
- **Uma janela para o servidor.** Ligue e desligue, copie o link e veja quais salas estão abertas e quem está nelas.
- **Feito para a internet de casa.** Quem está com a conexão lenta pula imagens em vez de ficar atrasado, e um envio continua depois que a internet cai.
- **Um link fixo, sem domínio.** Roda no seu computador, com uma conta gratuita da Cloudflare, sem abrir portas no roteador.
- **8 idiomas.** Inglês, alemão, espanhol, francês, português, chinês, japonês e coreano. O site e o aplicativo seguem o idioma do aparelho, ou o que você escolher, e na mesma sala cada pessoa lê no seu.

## Como começar

Você precisa de um PC com Windows de 64 bits. Instale os programas que o Sasco usa:

```powershell
winget install Gyan.FFmpeg Cloudflare.cloudflared OpenJS.NodeJS.LTS
```

1. Baixe o `Sasco.zip` da [versão mais recente](https://github.com/adrielfig/Sasco/releases/latest), extraia e abra o `sasco.exe`.
2. Clique em **Ligar** e depois em **Abrir**. Crie uma sala e mande o link dela.
3. Para ter sempre o mesmo link, clique em **Configurar o link fixo** e entre na [Cloudflare](https://dash.cloudflare.com/sign-up). A conta é gratuita.

O FFmpeg toca os arquivos de vídeo, o cloudflared abre o link e o Node.js é só para o link fixo. Testado no Windows 10. O programa não é assinado, então o Windows pode mostrar um aviso na primeira vez.

## Aplicativo para Android

Funciona em celulares de 64 bits com Android 10 ou mais novo. Para gerar o aplicativo, instale o [Android Studio](https://developer.android.com/studio) com o NDK e informe o endereço do seu site:

```powershell
rustup target add aarch64-linux-android x86_64-linux-android
pwsh android/build.ps1 sasco.<sua conta>.workers.dev
```

Depois disso, o site oferece o aplicativo a quem entra por um celular Android. A primeira vez cria a chave `android/sasco.keystore`: guarde uma cópia, porque sem ela não dá para atualizar o aplicativo de quem já o tem.

O aplicativo procura versões novas no GitHub e oferece a atualização. O arquivo novo vem do seu site, então gere o aplicativo de novo depois de cada versão.

## Bom saber

- As salas ficam só na memória. Fechar o servidor apaga as salas e os vídeos.
- Arquivos, voz e telas compartilhadas passam pelo seu computador e usam o envio (upload) da sua internet. Uma tela compartilhada gasta cerca de 3 Mbps para cada pessoa assistindo.
- Alguns aplicativos não deixam capturar a imagem ou o som deles, e alguns vídeos do YouTube não tocam fora do YouTube.
- Quem tiver o link de uma sala pode entrar nela, e quem tiver o endereço do seu site pode abrir uma sala.

## Compilar a partir do código

Você precisa do [Rust](https://rustup.rs) 1.89 ou mais novo e das ferramentas de C++ do Visual Studio.

```powershell
git clone https://github.com/adrielfig/Sasco.git
cd Sasco
cargo run --release
```

| Onde | O quê |
| --- | --- |
| [`src/`](../src) | O servidor: salas, envios, voz e telas |
| [`public/`](../public) | O site, sem frameworks nem etapa de compilação |
| [`android/src/`](../android/src) | Captura, codificação e envio da tela do celular, em Rust |
| [`android/java/`](../android/java) | A janela e o serviço que o Android exige em Java |
| [`link/`](../link) | O link fixo, que roda na Cloudflare |
| [`panel/`](../panel) | A janela do servidor |

Para adicionar um idioma, escreva o bloco dele em [`public/i18n.js`](../public/i18n.js).

## Licença

[MIT](../LICENSE): use, modifique, compartilhe e venda à vontade, mantendo o aviso de direitos autorais.
