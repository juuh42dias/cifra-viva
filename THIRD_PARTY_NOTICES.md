# Créditos e avisos de terceiros

O Cifra Viva é software livre sob a GNU General Public License v3.0 ou posterior
(`GPL-3.0-or-later`). Os componentes abaixo são usados pelo aplicativo:

## Reconhecimento de música

- **songrec-lib 0.5.4** — biblioteca headless de reconhecimento musical por
  impressão digital, derivada do [SongRec](https://github.com/marin-m/SongRec)
  de marin-m. Licença **GPL-3.0-or-later**. O `songrec-lib` consulta o serviço
  não oficial do Shazam para identificar a faixa a partir de uma assinatura de
  áudio; o Cifra Viva usa esse recurso para descobrir artista e título e então
  buscar a letra. Shazam é marca da Apple Inc.; o Cifra Viva não é afiliado à
  Apple nem ao Shazam. Você pode compilar sem esse recurso com
  `cargo build --no-default-features`.

## Interface e áudio

- **eframe / egui 0.32.3** — interface gráfica nativa — MIT OR Apache-2.0.
- **cpal 0.15.3** — captura de áudio (CoreAudio no macOS) — Apache-2.0.
- **rustfft 6.4.1** — transformada de Fourier — MIT OR Apache-2.0.
- **ureq 2.12.1** — cliente HTTP para letras — MIT OR Apache-2.0.
- **serde / serde_json** — serialização — MIT OR Apache-2.0.
- **image 0.25** — leitura de ícone e gravação de capturas de tela — MIT OR Apache-2.0.

As licenças completas das dependências transitivas estão em seus respectivos
crates no crates.io e no `Cargo.lock` deste repositório.

## Tipografia

- **Archivo** (Regular, Medium, SemiBold, Bold) — Omnibus-Type — SIL Open Font License 1.1.
- **Archivo Black** — Omnibus-Type — SIL Open Font License 1.1.
- **DM Mono** (Regular, Medium) — Colophon Foundry — SIL Open Font License 1.1.

Os arquivos estão em `assets/fonts/`, junto com os textos das licenças OFL.

## Letras e conteúdo

- Letras online: API pública [lyrics.ovh](https://lyrics.ovh). As letras
  pertencem a seus autores e editores; o Cifra Viva apenas consulta a API sob
  demanda e exibe o texto com atribuição.
- Exemplo local: **Peixe Vivo**, cantiga tradicional brasileira de domínio
  público, com posições de acorde editoriais deste projeto.
- O repertório sugerido na interface (Legião Urbana, Coldplay, Chico Buarque)
  é apenas texto de busca; nenhuma letra ou gravação desses artistas é
  distribuída neste repositório.
