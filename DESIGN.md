---
name: Cifra Viva
description: Rádio de bolso encontra capa de disco da MPB — o ouvinte vira cifra ao vivo.
colors:
  petrol: "#0F2D35"
  petrol-soft: "#1B434B"
  petrol-line: "#2C555C"
  ink: "#14282E"
  paper: "#EFE3CD"
  paper-deep: "#E5D6BA"
  card: "#FCF7EB"
  card-alt: "#F6EDDB"
  ink-well: "#E9DDC5"
  line: "#CFBFA2"
  line-soft: "#E3D7C0"
  muted: "#686253"
  muted-dark: "#A9BAB7"
  signal: "#EA572A"
  signal-dark: "#C7431B"
  signal-soft: "#FBDFCF"
  sun: "#F1B542"
  sun-dark: "#B97E15"
  sun-soft: "#FAE8BD"
  teal: "#2D7C6E"
  teal-dark: "#1F5D53"
  teal-soft: "#D9E9E2"
  white: "#FFFDF7"
  danger: "#B33A2A"
typography:
  display:
    fontFamily: "Archivo Black, Archivo, sans-serif"
    fontWeight: 400
    fontSize: "100px"
    lineHeight: 1
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 700
    fontSize: "24px"
    lineHeight: 1.15
  title:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 700
    fontSize: "20px"
    lineHeight: 1.2
  body:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 400
    fontSize: "14px"
    lineHeight: 1.5
  lyric:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 400
    fontSize: "16px"
    lineHeight: 1.45
  label:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 600
    fontSize: "12.5px"
    lineHeight: 1.2
  chord-name:
    fontFamily: "Archivo, sans-serif"
    fontWeight: 700
    fontSize: "14px"
    lineHeight: 1.2
  data:
    fontFamily: "DM Mono, monospace"
    fontWeight: 400
    fontSize: "13px"
    lineHeight: 1.35
  data-medium:
    fontFamily: "DM Mono, monospace"
    fontWeight: 500
    fontSize: "11px"
    lineHeight: 1.3
rounded:
  card: "16px"
  inner: "14px"
  control: "10px"
  pill: "999px"
  chip: "6px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  column-gap: "18px"
  card-padding: "18px"
components:
  button-primary:
    backgroundColor: "{colors.signal}"
    textColor: "{colors.white}"
    rounded: "{rounded.control}"
    height: "40px"
    padding: "0 15px"
  button-primary-hover:
    backgroundColor: "#F26B41"
  button-primary-pressed:
    backgroundColor: "{colors.signal-dark}"
  button-header-light:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "40px"
    padding: "0 15px"
  button-dark:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.white}"
    rounded: "{rounded.control}"
    height: "44px"
    padding: "0 12px"
  button-secondary:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "38px"
    padding: "0 15px"
  button-sun:
    backgroundColor: "{colors.sun}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "38px"
    padding: "0 16px"
  search-field:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "44px"
    padding: "0 12px"
  card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
    padding: "18px"
  chord-chip:
    backgroundColor: "{colors.signal}"
    textColor: "{colors.white}"
    rounded: "{rounded.chip}"
    padding: "0 6px"
---

# Cifra Viva — sistema visual

## Overview

**Direção:** “Rádio de bolso encontra capa de disco da MPB”. O Cifra Viva não
quer parecer um painel de estúdio escuro com neon nem um caderno de papel
envelhecido com serifa. Ele se parece com um rádio de bolso sintonizando uma
música: um mostrador circular de sintonia, um mastro em petróleo com um selo
mostarda, papel areia de encarte e tinta tangerina de “no ar”.

**North star:** *o ouvinte armado*. O microfone é a antena; o acorde é a
estação sintonizada; a tablatura é o percurso; a letra é o encarte.

O mundo visual entra por quatro coisas apenas — tipografia, paleta, densidade e
um gesto assinatura — enquanto a organização permanece a de um app de trabalho:
mastro, cartões de leitura, lista de ações e campos familiares.

**Gesto assinatura:** o **mostrador de sintonia** no cartão da nota (12
semitons, marcações de rádio, ponteiro tangerina que segue a altura contínua e
cubo central com o desvio em cents) e seu eco na tablatura, o **percurso** de
estações de acorde. Juntos, transformam medidas de áudio em objetos do mundo
“rádio”.

O estado de demonstração é sempre rotulado: pílulas “Exemplo” na tablatura,
banner “Prévia com o exemplo sintético” na letra e o exemplo local “Peixe
Vivo” com cifras fixas.

## Colors

A paleta é dividida em três famílias com funções estritas.

- **Petróleo e tinta** (`petrol`, `petrol-soft`, `petrol-line`, `ink`): o mastro
  e o texto. O mastro ocupa 100% da largura e cria o contraste de “capa de
  disco” com o corpo de papel. Nunca use petróleo como fundo de cartão de
  leitura.
- **Papel** (`paper`, `paper-deep`, `card`, `card-alt`, `ink-well`, `line`,
  `line-soft`): o corpo do app, os cartões e as superfícies internas. O cartão
  é mais claro que o fundo (`card` sobre `paper`); superfícies internas usam
  `card-alt`. O papel profundo aparece em esqueletos de carregamento e barras
  vazias.
- **Sinal** (`signal`, `signal-dark`, `signal-soft`, `sun`, `sun-dark`,
  `sun-soft`, `teal`, `teal-dark`, `teal-soft`): o significado.
  - Tangerina `signal`: ação primária, status “No ar”, acorde/coluna/nota ativa,
    raiz do acorde no cromagrama, preenchimento do chip ativo na letra.
  - Mostarda `sun`: marca, botão de exemplo, selos de atenção leve e faixa de
    prévia.
  - Verde-água `teal`: dados de apoio (demais notas do acorde, barra de sinal,
    selo de confiança alta, banner informativo, dígitos do acorde ativo).
  - `danger` fica reservado para erros e ações destrutivas. Não use vermelho
    como decoração.

Contraste: texto `ink` sobre `card`/`paper` é > 12:1; `muted` sobre `card` é
~5.6:1; texto branco sobre `signal` é ~4.7:1 (aprovado para texto normal);
texto `ink` sobre `sun` é > 10:1. Nunca coloque texto branco sobre `sun` ou
sobre `teal`.

## Typography

- **Archivo Black** (`display`): apenas o símbolo gigante do acorde (tamanho
  adaptativo de 46 a 102 px para caber `C#maj7`), a marca “Cifra Viva” e a nota
  grande do mostrador. É a voz de pôster de disco.
- **Archivo Bold** (`headline`, `title`, `chord-name`): títulos de cartão
  (20 px), títulos de estado (21–29 px) e nomes de acorde na letra e na
  tablatura. Também nos botões.
- **Archivo Regular/Medium/SemiBold** (`body`, `lyric`, `label`): interface,
  letra (16 px com entrelinha 1,45), descrições (13,5–14 px) e chips.
- **DM Mono** (`data`, `data-medium`): tablatura, medidas (Hz, cents, dB),
  créditos, nomes de notas no cromagrama e rótulos técnicos com
  `letter-spacing` de 0,6–1 px. O monoespaçado é usado porque os dados são
  alinhados em colunas e porque a tablatura precisa de grelha — não como
  fantasia “técnica”.

Os arquivos estão em `assets/fonts/` (OFL 1.1) e são embutidos no binário; não
há dependência de fontes do sistema. O egui cai para as fontes padrão em
glifos ausentes.

## Layout

- Janela mínima 1180×760; padrão 1400×900. Duas colunas quando a largura útil
  ≥ 1020 px: esquerda com acorde + nota, cromagrama e tablatura; direita com
  música & letra. Abaixo disso, empilhamento vertical com rolagem.
- Mastro: 72 px de altura, petróleo, padding horizontal 24 px, margem vertical
  15 px; marca à esquerda, status + seletor de microfone + atualizar + ação
  principal à direita (ordem visual `Em espera · microfone · atualizar · ação`).
- Corpo: fundo `paper`, padding 24 px nas laterais e 18 px em cima/baixo; coluna
  esquerda e direita separadas por 18 px. A direita tem 35,5% da largura útil,
  limitada a 400–505 px.
- Coluna esquerda: linha hero (cartão do acorde + cartão da nota, 36% da
  largura para a nota), cromagrama de 92 px e tablatura ocupando o restante.
  Altura do hero: 33% da altura útil, limitada a 232–270 px. Tudo com
  `item_spacing` vertical zero; os intervalos são explícitos (16 px).
- Cartões: raio 16 px, borda de 1 px `line`, fundo `card`, sombra curta. O
  cartão do cromagrama usa raio 14 px. Padding interno 18 px.
- A tablatura tem respiro: sistemas de até 12 colunas com 62 px por coluna,
  agrupados em linhas; o percurso ocupa os 82 px inferiores. Com poucos
  sistemas, o conteúdo é centralizado verticalmente com peso 0,34.
- A letra é medida em largura real e quebrada por palavras; acordes são
  caixas de 20 px de altura com padding de 6 px, e a linha de letra começa
  22,5 px abaixo. Versos em branco viram espaçadores de 12 px.
- Alvos de clique: botões de 36–44 px de altura; chips de 30 px; ícones de
  fechar com área de 22–26 px. Espaçamento entre grupos: 6–10 px; entre
  seções: 9–16 px.

## Elevation & Depth

O app é plano com duas camadas de profundidade:

- **Cartões:** sombra `0 2px 8px rgba(45,36,18,0.09)` (`theme::card_shadow`),
  quase uma sombra de papel sobre papel. Não use sombras grandes ou coloridas.
- **Mastro e popups:** o mastro é sólido, sem sombra. O menu do seletor de
  microfone usa `popup_shadow` (0 6px 20px, petróleo a 16%) e uma borda `line`.
- **Botão primário:** sombra curta apenas no hover (deslocada 4 px, tinta a
  13%); pressionado, desce 1 px.
- **Toast:** pílula petróleo com sombra deslocada 3 px, sobreposta ao rodapé.

Não há glassmorphism, gradientes decorativos, anéis de progresso circulares
como enfeite, nem sombras duras de deslocamento grande.

## Shapes

- Cartões: retângulo de cantos 16 px (cromagrama 14 px). Nada de cartões dentro
  de cartões: seções internas usam fundo tingido ou réguas de 1 px.
- Controles: raio 10–12 px; pílulas de status e chips usam cápsula (999 px);
  chips de acorde na letra usam raio 6 px.
- Botões compactos: altura 30–38 px, raio 8–10 px; botão principal 40 px, raio
  10 px.
- A barra de progresso e a barra de sinal são cápsulas de 6 px de altura.
- O mostrador de sintonia é um círculo perfeito; as marcações são traços com
  pesos 1,0–2,2 px; o cubo central tem 33% do raio.
- O diagrama de acorde tem grade de 5 casas × 6 cordas, pestana grossa quando
  começa na casa 1, pontos com número de dedo e marca “4ª” (ou equivalente) à
  esquerda quando a base é maior que 1.
- Ícones: traço de 1,7–2,0 px em uma grelha 24×24, sem emojis.

## Components

### Mastro

Marca (selo mostarda de 36 px com cinco barras de onda em petróleo, ponto
tangerina), “Cifra Viva” em Archivo Black 24 px branco, tagline “cifra de
ouvido” em DM Mono 10 px. À direita, nesta ordem visual: pílula de status,
seletor de dispositivo (ComboBox escuro de 176 px com popup claro), botão de
ícone de atualizar (40×40, contorno `petrol-line`) e botão principal.

Estados do botão principal: **Iniciar escuta** (tangerina, ícone microfone),
**Parar escuta** (papel, texto tinta, ícone quadrado tangerina) e **Cancelar
abertura** (papel, ícone quadrado) enquanto o CoreAudio responde.

Pílula de status: **Em espera** (ponto e texto `muted-dark`), **Abrindo**
(ponto mostarda com halo pulsante), **No ar** (ponto tangerina com halo
pulsante). Sempre texto + cor, nunca só a cor.

### Cartão “Acorde agora”

Título em Archivo Bold 15 px. Selo de confiança em DM Mono Medium 10,5 px
(`TEAL_SOFT` para ≥ 68%, `SUN_SOFT` abaixo). Símbolo em Archivo Black com
tamanho adaptativo; qualidade em Archivo Medium 16 px `muted`; notas em DM Mono
Medium 12 px. À direita, diagrama do acorde (largura 34% do cartão, limitada a
118–146 px) e legenda `Casa 1 · x32010` em DM Mono 10 px. Se há um candidato
diferente em confirmação, aparece “a caminho: D” em DM Mono 11 px no rodapé.

Estados vazios: **Pronto para ouvir** (idle) e **Escutando…** (ativo sem
acorde) usam título Archivo Bold 29 px, descrição de 2 linhas e a grade fantasma
do diagrama; o candidato em confirmação aparece com ponto pulsante e
“confirmando D…”.

### Cartão “Nota dominante”

Título em Archivo Bold 15 px. Nota em Archivo Black (30–46 px adaptativo),
linha `solfejo · Hz` em DM Mono 11,5 px, selo de cents (`TEAL_SOFT` se |cents|
≤ 10, senão `SUN_SOFT`). Mostrador circular à direita. Rodapé com “Sinal”,
barra cápsula verde-água (preenchimento proporcional de -58 a 0 dB) e leitura
em dB. Em silêncio: “—”, “sem nota estável” e barra vazia.

### Cartão “Cromagrama”

Título em Archivo Bold 14,5 px e legenda contextual (“tons de C”, “aguardando
som”, “12 classes de altura”). 12 barras verticais com 42% do slot, raio
superior 3 px: raiz em tangerina, demais notas do acorde em verde-água, ruído
em `ink-well`; rótulos C…B em DM Mono, notas do acorde em Archivo SemiBold.
A animação interpola os valores a ~13 Hz de taxa exponencial.

### Cartão “Tablatura”

Cabeçalho com título Archivo Bold 20 px, pílula “Exemplo” (`SUN_SOFT`, DM Mono
Medium 9,5 px com tracking 0,8 px), subtítulo descritivo. À direita (ordem
visual): **Limpar** (fantasma de perigo, ícone lixeira), **Copiar** (secundário
compacto), **Exportar .txt** (secundário compacto). Estados desabilitados
ficam opacos e sem hover, com tooltip explicando o porquê.

Corpo com sistemas de tablatura: nomes dos acordes em Archivo Bold 14 px
centralizados na coluna; linhas `e B G D A E` em DM Mono Medium 11,5 px
`muted`; traços em DM Mono 14,5 px a 27% de tinta; casas por cima em DM Mono
Medium 14,5 px. Coluna do acorde ativo: fundo `SUN_SOFT`, nome e sublinhado
em `signal-dark`, casas em `teal-dark`. Réguas verticais de 1,2 px a 47% de
tinta. O percurso tem linha com 25 marcações de escala, estações circulares
(5,2 px), halo mostarda e estação tangerina quando ativa, nomes abaixo.

Estado vazio: título “A tablatura nasce aqui”, descrição centralizada e botão
mostarda **Carregar exemplo** (ícone nota musical).

### Cartão “Música & letra”

Cabeçalho: título, ação **Fechar** (fantasma, ícone X), campo de busca com
lupa e botão limpar, botão **Buscar** (tinta, 44 px) e botão **Identificar
música** (secundário compacto, ícone de forma de onda) com legenda “7 s de
escuta”. Durante a identificação, a legenda vira “Ouvindo… 3,4 de 7 s” em
`signal-dark` e uma barra de progresso tangerina aparece abaixo.

Com letra carregada: título da música em Archivo Bold 22 px, artista em
Archivo Regular 13,5 px `muted`; “Outras versões:” com chips neutros de até
168 px (apenas títulos diferentes do atual); banner tingido (mostarda para
exemplo local/prévia, verde-água para cifra ao vivo) com ícone de informação;
depois a letra em rolagem; rodapé fixo de 28 px com régua fina e crédito
“Letra: lyrics.ovh · acordes: detecção local” ou “Exemplo local · domínio
público · cifras fixas”.

Na letra: palavras em Archivo Regular 16 px `ink`; acordes em Archivo Bold
14 px `signal-dark`, com caixa reservada de 20 px; acorde ativo em cápsula
`signal` com texto branco. A quebra de linha é por palavras; acordes presos à
palavra acompanham a quebra e evitam colisão horizontal.

Estados:

- **Vazio:** ilustração de disco + encarte com pauta e “C G7”, título “A letra
  entra na escuta”, descrição, três chips de sugestão e botão de exemplo local.
- **Carregando:** disco girando com arco tangerina, título “Procurando a
  letra…”, consulta entre aspas e seis linhas esqueleto pulsantes.
- **Erro:** ícone de alerta em círculo `signal-soft`, título, detalhe
  centralizado e **Tentar de novo** quando há uma busca anterior.
- **Sem conexão:** mesma tela de erro com texto específico e a garantia de que
  escuta e tablatura continuam funcionando.

### Controles

`ActionButton` tem estilos Primary, HeaderLight, Dark, Secondary, Ghost,
DangerGhost, Sun e HeaderGhost; alturas 30–44 px; foco visível com anel de 2 px
(tangerina ou tinta) expandido 3 px; ícone opcional de 17 px; tooltip opcional;
cursor de mão no hover; estado desabilitado com alfa reduzido. O campo de busca
tem borda `line`, foco com borda `ink` e anel tangerina externo de 2 px; o
botão de limpar só aparece com texto. Chips são cápsulas de 30 px com variantes
Neutral, Accent e Dark.

### Toasts

Pílula petróleo centralizada a 22 px da base, com ícone (check mostarda, info
mostarda, alerta tangerina) e texto branco em Archivo Medium 13,5 px; entra em
0,18 s, sai nos últimos 0,35 s, largura máxima de 560 px. Toasts de erro ficam
5–7 s; sucesso, 3,5–5 s.

### Banner de erro de microfone

Faixa `signal-soft` com borda tangerina translúcida, ícone de alerta e texto
em Archivo Medium 13 px com quebra; botão X à direita. O banner empurra o
conteúdo (não sobrepõe) e some ao fechar.

## Do's and Don'ts

**Faça**

- Mantenha o acorde e a nota como maiores elementos da coluna esquerda.
- Use tangerina para o que está acontecendo *agora*: acorde ativo, coluna
  ativa, estação ativa, ação primária, “No ar”.
- Use verde-água para dados de apoio e mostarda para exemplos e prévias.
- Rotule todo dado sintético como exemplo, na tablatura e na letra.
- Use `theme::*` e os componentes de `widgets/`; não introduza cores ou fontes
  fora dos tokens.
- Preserve os estados vazios, de carregamento e de erro; todos são parte do
  produto.
- Respeite o mínimo de 1180×760 e mantenha o layout de duas colunas acima de
  1020 px úteis.

**Não faça**

- Não use fundo escuro no corpo nem neon; o petróleo é do mastro.
- Não use serifa, gradiente em texto, glassmorphism ou sombras duras grandes.
- Não use emojis como ícones; desenhe no painter com `widgets/icons.rs`.
- Não use cartões dentro de cartões nem barras laterais coloridas em caixas.
- Não use tangerina como cor decorativa de fundo em áreas grandes.
- Não esconda incerteza: confiança, “a caminho”, avisos de exemplo e erros
  precisam estar visíveis.
- Não altere a transcrição para “parecer mais bonita” em demonstrações;
  exemplos são sempre declarados.
