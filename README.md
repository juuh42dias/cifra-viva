# Cifra Viva

**Cifra de ouvido.** Um aplicativo nativo para macOS, escrito em Rust, que escuta
a música pelo microfone, mostra a nota e o acorde que estão soando, desenha o
diagrama do acorde, escreve a tablatura de seis cordas e coloca os acordes sobre
a letra buscada na internet.

![Cifra Viva em uso com o exemplo local Peixe Vivo](docs/screenshots/cifra-viva.png)

> A captura acima usa o exemplo local **Peixe Vivo** (domínio público) e a
> progressão sintética **G · D · Em · C** para demonstrar a interface sem
> microfone. Os rótulos “Exemplo” e “Prévia com o exemplo sintético” aparecem na
> própria tela.

## O que ele faz

- **Ouve pelo microfone** com `cpal`/CoreAudio, com escolha de dispositivo e
  abertura assíncrona (a janela nunca congela se o CoreAudio demorar).
- **Detecta a nota dominante** com YIN: nome científico (`E4`), solfejo
  (`Mi`), frequência em Hz, desvio em cents e um mostrador circular de sintonia.
- **Reconhece o acorde** a partir de um cromagrama de 12 classes de altura
  (FFT + picos espectrais interpolados) comparado com 96 modelos: maior, menor,
  sétima dominante, sétima maior, menor com sétima, suspenso 2, suspenso 4 e
  diminuto.
- **Estabiliza a leitura no tempo**: suaviza o cromagrama, vota no baixo e só
  aceita um acorde depois de ~320 ms de evidência, evitando piscadas.
- **Desenha o diagrama do acorde** para violão/guitarra em afinação padrão
  (E A D G B E), com pestana, cordas soltas, cordas abafadas e número dos dedos.
  As posições abertas são tabeladas e as demais vêm de formas móveis de Mi/Lá
  (ou da forma diminuta), escolhendo a de menor casa.
- **Escreve a tablatura** — uma coluna por mudança estável de acorde, com o
  acorde destacado enquanto soa — e um **percurso** com as estações da música.
- **Busca letras na internet** (API pública [lyrics.ovh](https://lyrics.ovh)) e
  projeta os acordes detectados sobre a letra, com o acorde atual em destaque.
- **Identifica músicas conhecidas pelo som**: grava 7 segundos do microfone,
  gera uma impressão digital e consulta o reconhecimento via
  [`songrec-lib`](https://crates.io/crates/songrec-lib) (cliente não oficial do
  Shazam). Com artista e título em mãos, busca a letra automaticamente.
- **Traz um exemplo local** (`Peixe Vivo`, cantiga tradicional de domínio
  público, com cifras fixas) para conhecer o app sem microfone e sem internet.
- **Copia e exporta** tablatura + cifra na letra em texto para `~/Downloads`.

## Capturas

| Estado inicial | Buscando letra |
| --- | --- |
| ![Primeiro uso, sem microfone](docs/screenshots/estado-vazio.png) | ![Busca de letra em andamento](docs/screenshots/buscando-letra.png) |

| Erro de letra | Identificação por áudio |
| --- | --- |
| ![Letra não disponível](docs/screenshots/letra-indisponivel.png) | ![Ouvindo 7 segundos para identificar](docs/screenshots/identificando.png) |

Todas as capturas são da interface real, geradas pelo próprio app com
`--demo` (dados sintéticos) ou com a busca real do exemplo.

## Requisitos

- macOS 12 ou superior (testado em macOS com Apple Silicon).
- Rust **1.90 ou superior** (o `rust-toolchain.toml` fixa 1.90.0; com `rustup`,
  basta rodar `cargo` dentro do projeto). O motivo é a pilha de rede do
  `songrec-lib`; sem o recurso de reconhecimento, `--no-default-features`
  compila com toolchains mais antigas.
- Microfone (interno ou externo) e permissão de microfone para o app/Terminal.
- Internet para buscar letras e para identificar músicas. A análise de
  notas/acordes funciona offline.

## Rodando

```bash
# desenvolvimento (a primeira compilação baixa e compila as dependências)
cargo run --release

# testes
cargo test

# testes que consultam a internet (lyrics.ovh)
cargo test -- --ignored
```

Para gerar o `.app` nativo com ícone, `Info.plist` e permissão de microfone:

```bash
./scripts/bundle-macos.sh          # cria dist/Cifra Viva.app
open "dist/Cifra Viva.app"
```

O script usa `cargo`, `sips`, `iconutil` e `codesign`. Se o seu `cargo` padrão
for antigo, passe o caminho do toolchain novo:

```bash
CARGO="$(rustup which --toolchain 1.90.0 cargo)" \
RUSTC="$(rustup which --toolchain 1.90.0 rustc)" \
./scripts/bundle-macos.sh
```

O bundle é assinado em modo **ad-hoc**. Se você baixar um zip gerado em outra
máquina, o macOS pode pedir para confirmar: clique com o botão direito no app
→ **Abrir**. Para distribuir de forma pública e sem avisos, assine com
Developer ID e notarize.

### Permissão de microfone

- No `.app`, o macOS pergunta na primeira vez que você clica em **Iniciar
  escuta**. O texto de permissão está em `packaging/Info.plist`
  (`NSMicrophoneUsageDescription`).
- Se estiver rodando com `cargo run`, quem pede permissão é o **Terminal** (ou
  iTerm, VS Code etc.) usado para iniciar o app.
- Para rever ou corrigir: **Ajustes do Sistema › Privacidade e Segurança ›
  Microfone**. Depois de mudar a permissão, feche e reabra o app.

Se o CoreAudio não responder ao enumerar ou abrir o microfone, a interface
continua utilizável: o botão vira **Cancelar abertura**, e o app mostra o erro
com instrução de recuperação em vez de travar.

## Como usar

1. Escolha o microfone no seletor do topo (à direita) e clique em **Iniciar
   escuta**. O status muda para **No ar**.
2. Toque um acorde ou deixe a música tocar perto do microfone. Em poucos
   décimos de segundo o cartão **Acorde agora** mostra o símbolo, a qualidade,
   as notas, o diagrama e a confiança; o cartão **Nota dominante** mostra a nota
   mais forte e o desvio em cents; o **Cromagrama** mostra a energia de cada
   classe de altura (fundamental em tangerina, demais notas do acorde em
   verde-água).
3. Cada mudança estável de acorde vira uma coluna na **Tablatura**. O percurso
   embaixo resume as estações (mudanças) e destaca a atual.
4. Na coluna **Música & letra**, digite artista e música e clique em **Buscar**,
   ou clique em **Identificar música** para o app ouvir 7 segundos e reconhecer
   a faixa. Quando a letra chega, os acordes detectados são distribuídos sobre
   ela; o acorde que está soando agora fica preenchido em tangerina.
5. **Copiar** copia tablatura + cifra; **Exportar .txt** grava um arquivo em
   `~/Downloads`. **Limpar** zera a sequência de acordes (a letra permanece).

Sem microfone, clique em **Carregar exemplo** na tablatura (progressão sintética
G · D · Em · C) e em **Ouvir exemplo: Peixe Vivo** na letra. Tudo fica marcado
como exemplo.

## Como funciona

```text
Microfone (cpal/CoreAudio, thread própria)
   │ blocos mono de 1024 amostras
   ▼
Analisador (thread própria, ~21 quadros/s)
   ├─ FFT de 8192 pontos + janela de Hann
   │    └─ picos locais interpolados → cromagrama de 12 classes
   ├─ YIN em 4096 amostras → nota dominante, frequência e cents
   ├─ cromagrama suavizado + votação de baixo
   └─ 96 modelos de acorde (cosseno + bônus de fundamental/baixo)
          │
          ▼
Segmentador (320 ms de estabilidade, 1,1 s de silêncio para limpar)
   │ novo acorde estável
   ▼
Linha do tempo ──► Tablatura + Percurso + Exportação
   │
   └──► Letra online (lyrics.ovh) ──► acordes distribuídos sobre as palavras
```

### Sinais e acordes

- O cromagrama usa **picos espectrais** (não a soma harmônica ingênua): cada
  pico local é interpolado parabolicamente no log da magnitude para corrigir a
  quantização de bins, o que é importante no registro grave (ex.: Ré3 a
  146,8 Hz). Só picos a menos de 38 cents da nota temperada entram no
  cromagrama; há compressão logarítmica e peso menor para agudos.
- O baixo percebido é a fundamental mais grave com energia relevante entre
  ~60 Hz e ~210 Hz. Ele desempata acordes com o mesmo conjunto de notas (por
  exemplo, Csus2 × Gsus4).
- A confiança combina a similaridade do melhor modelo com a margem sobre o
  segundo colocado. O app só troca o acorde exibido quando o candidato se mantém
  por ~320 ms; falhas curtas (< 180 ms) não reiniciam a confirmação.
- O diagrama e a tablatura derivam das **posições de acorde**, não de uma
  transcrição nota a nota do que foi tocado. O teste
  `every_shape_matches_its_chord` verifica que todas as 96 posições contêm
  apenas notas do acorde e cobrem as notas obrigatórias.
- A tablatura usa uma coluna por mudança de acorde. Acordes de quatro notas
  podem omitir a quinta (ex.: `C7 = x32310`), como é comum no violão.

### Letras e cifra sobre a letra

- A busca usa `api.lyrics.ovh/suggest/{consulta}` para obter candidatos e
  `api.lyrics.ovh/v1/{artista}/{título}` para a letra. Candidatos com cara de
  karaokê/cover/tributo vão para o fim da fila; o app tenta os primeiros até
  encontrar uma letra.
- Quando a música é identificada pelo som, o app tenta primeiro o par exato
  artista/título e depois a busca por sugestões. Se a letra não existir, mostra
  o artista e o título reconhecidos para você buscar manualmente.
- **Como os acordes entram na letra:** o Cifra Viva não faz reconhecimento de
  fala nem alinhamento forçado. Se a linha do tempo tem menos acordes do que
  versos, cada acorde é colocado no início de um verso, espaçado do primeiro ao
  último. Se tem mais acordes do que versos, eles são distribuídos pelas
  palavras na ordem em que foram tocados. É uma aproximação visual deliberada —
  sirva-se dela para acompanhar e depois ajuste de ouvido. O banner na tela
  sempre informa quando a cifra é uma prévia com o exemplo sintético.
- O exemplo local **Peixe Vivo** tem posições de acorde autorais sobre a letra
  e não é sobrescrito pela detecção.

### Reconhecimento de música

- O botão **Identificar música** coleta 7 segundos de áudio mono do microfone,
  reamostra para 16 kHz PCM 16 bits e chama
  `songrec_lib::SongRec::recognize_from_samples`. O `songrec-lib` gera a
  assinatura de áudio e consulta o serviço do Shazam; o app não envia o áudio
  bruto.
- O reconhecimento depende de internet e do serviço de terceiros; pode falhar
  para gravações ao vivo, ruído alto ou versões pouco conhecidas.
- Compile com `--no-default-features` para remover essa pilha e usar apenas a
  busca manual.

## Limitações e honestidade

- **A transcrição é uma estimativa.** O app é bom para violão/guitarra em
  destaque, uma música por vez, sem muita percussão por cima. Gravações densas,
  distorcidas, com voz forte ou muitos instrumentos podem gerar acordes
  imprecisos (é esperado: reconhecer harmonia polifônica de uma mixagem é um
  problema difícil).
- A nota dominante vem do YIN, um detector monofônico: em acordes ela mostra a
  nota mais forte/grave, não todas as notas. Por isso a nota pode variar entre
  fundamental e quinta/harmônico enquanto o acorde permanece estável.
- O cromagrama é calculado em quadros de ~186 ms (44,1/48 kHz) para separar
  fundamentais graves; somado à estabilização de 320 ms, a reação leva em torno
  de meio segundo.
- Só há suporte a **seis cordas em afinação padrão** (E A D G B E) e a acordes
  com as oito qualidades listadas. Não há detecção de ritmo, dedilhado, letra
  cantada, transcrição de melodia ou afinações alternativas.
- A tablatura representa os acordes reconhecidos, não a execução exata.
- Letras vêm de uma API pública de terceiros e podem faltar ou estar
  desatualizadas. O acorde pode aparecer deslocado em relação à palavra exata.
- O reconhecimento via `songrec-lib` é um cliente não oficial do Shazam e pode
  parar de funcionar se o serviço mudar.

## Privacidade

- O áudio do microfone é processado localmente. Nada é gravado em disco.
- A única saída de dados para a busca de letra é o texto da pesquisa para
  `api.lyrics.ovh`.
- Ao usar **Identificar música**, uma assinatura (impressão digital) de 7
  segundos é enviada ao serviço de reconhecimento via `songrec-lib`; o áudio
  bruto não é enviado pelo Cifra Viva.
- O app não tem conta, telemetria nem analytics.

## Desenvolvimento e diagnóstico

```bash
# modo demonstração (sem microfone) e captura da janela
cargo run -- --demo live --screenshot captura.png
cargo run -- --demo empty --screenshot vazio.png
cargo run -- --demo online --screenshot online.png   # busca real no lyrics.ovh

# analisar um WAV 44,1 kHz mono 16 bits (converta com afconvert)
cargo run --example analyze_wav -- caminho/audio.wav

# testar a abertura do microfone e medir o sinal
cargo run --example mic_probe -- 4

# validar o reconhecimento de música com 7 s de um WAV (recurso padrão)
cargo run --example identify_probe -- caminho/audio.wav 7
```

Opções de linha de comando:

| Opção | Efeito |
| --- | --- |
| `--demo <live\|empty\|loading\|error\|identify\|online>` | abre em um estado de demonstração; `online` faz a busca real de “Legião Urbana — Tempo Perdido” no lyrics.ovh |
| `--screenshot <arquivo.png>` | captura a janela e encerra (usado para as imagens da documentação) |
| `--size <LxAxA>` | tamanho inicial da janela (mínimo 1180×760) |

### Estrutura

```text
src/
  main.rs               entrada, argumentos, ícone, opções do eframe
  app.rs                estado da janela, eventos, telas e pintura dos cartões
  audio.rs              backend de microfone em thread própria (cpal/CoreAudio)
  lyrics.rs             busca no lyrics.ovh, parsing e distribuição de acordes
  timeline.rs           eventos de acorde (ao vivo e exemplo), deduplicação
  export.rs             texto de exportação e gravação em ~/Downloads
  theme.rs              paleta, fontes, estilo egui e utilitários de pintura
  dsp/
    pitch.rs            YIN + cents
    chroma.rs           FFT, picos, cromagrama, modelos e síntese p/ testes
    segmenter.rs        estabilidade temporal (320 ms) e silêncio
    analyzer.rs         thread de análise, reamostragem 16 kHz e reconhecimento
  music/
    theory.rs           classes de altura, afinação padrão, conversões
    chord.rs            vocabulário, modelos e reconhecimento de acordes
    shapes.rs           96 posições de violão/guitarra + pestanas
    tab.rs              colunas e renderização ASCII da tablatura
  widgets/
    controls.rs         botões, campo de busca e chips desenhados no painter
    diagrams.rs         diagrama de acorde, mostrador de sintonia e cromagrama
    tablature.rs        tablatura e percurso
    lyrics.rs           letra com cifras, quebra de linha e destaque
    icons.rs            ícones vetoriais e marca
  theme.rs / app.rs     direção visual “rádio de bolso + capa de disco da MPB”
assets/
  fonts/                Archivo, Archivo Black, DM Mono (OFL) + licenças
  icon.svg / icon.png   ícone do app
packaging/Info.plist    permissão de microfone e metadados do bundle
scripts/bundle-macos.sh monta dist/Cifra Viva.app
examples/               analyze_wav, identify_probe e mic_probe (diagnóstico)
docs/screenshots/       capturas usadas na documentação
```

### Testes

- `cargo test` cobre: teoria e símbolos de acorde; as 96 posições (notas
  corretas, pestanas, casas); renderização da tablatura; YIN com A4, Mi2 e nota
  desafinada; reconhecimento de acordes maiores, menores, com pestana, sétimas
  e suspensos em áudio sintético; segmentador; análise ponta a ponta em uma
  progressão Sol→Ré; distribuição de acordes na letra e exportação; parsing de
  datas e URLs; e o teste `end_to_end_analyzer_detects_progression`.
- `cargo test -- --ignored` roda os dois testes que consultam o lyrics.ovh de
  verdade.
- A identificação por áudio foi validada durante o desenvolvimento com um
  trecho de 7 s (convertido para WAV 44,1 kHz e reamostrado pelo próprio
  analisador) de uma prévia de 30 s (Deezer): o `identify_probe` reconheceu
  “Legião Urbana — Tempo Perdido”. Os testes automatizados não dependem de rede
  nem de áudio protegido.
- O caminho de microfone físico (`mic_probe`, `examples/mic_probe.rs`) depende do
  CoreAudio e da permissão de microfone da máquina; em ambientes sem dispositivo
  de entrada acessível o probe mostra `pronto=false` e explica o que verificar.

## Licença

[GPL-3.0-or-later](LICENSE). Créditos de terceiros em
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Cifra Viva não é afiliado à Apple, ao Shazam, ao lyrics.ovh ou aos autores das
músicas pesquisadas. Letras pertencem a seus respectivos autores.
