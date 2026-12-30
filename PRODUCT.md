# Product

<!-- impeccable:product-schema 1 -->

## Platform

macOS (desktop nativo)

## Stack

delegated: Rust com eframe/egui para a interface nativa, cpal para captura do microfone, rustfft para análise espectral e ureq para buscar letras na internet. Escolhido porque o pedido fixa Rust com interface gráfica para rodar no macOS e um binário nativo evita servidor local e navegador.

## Users

Pessoas que tocam violão ou guitarra e querem descobrir, de ouvido e com apoio do computador, que notas e acordes estão soando em uma música gravada ou tocada ao vivo. O uso acontece em casa, em uma mesa de estudo ou palco improvisado, com o computador captando o som pela caixa de som ou pelo próprio instrumento. (Inferido do pedido; não houve entrevista.)

## Product Purpose

Transformar o som captado pelo microfone em leitura musical prática: nota dominante, acorde provável, diagrama de acorde, sequência de acordes e tablatura de seis cordas. Quando a música é reconhecida ou escolhida, buscar a letra disponível na internet e mostrar os acordes posicionados sobre a letra para acompanhar tocando. Sucesso significa que uma pessoa consegue ligar o microfone, tocar uma progressão e sair com a cifra e a tablatura legíveis, mesmo sem saber o nome exato da música.

## Positioning

Um caderno de cifras que escuta: análise de áudio local e em tempo real (YIN para a nota dominante, cromagrama e modelos de acorde para a harmonia) combinada a letra buscada online, sem upload de áudio e sem conta. A tablatura é derivada das posições reais de violão/guitarra dos acordes detectados, não de uma partitura prometida.

## Operating Context

- O app roda como binário nativo macOS, com bundle `.app` contendo permissão de microfone (`NSMicrophoneUsageDescription`).
- Fluxo principal: iniciar a escuta no microfone, acompanhar o acorde e a nota ao vivo, formar uma sequência de acordes e ver a tablatura se atualizar.
- A identificação automática da música usa reconhecimento por impressão digital de áudio quando disponível; a busca manual por artista/título e o exemplo local são alternativas explícitas.
- Letras são buscadas na internet (lyrics.ovh) somente quando o usuário pesquisa ou identifica uma música; o áudio nunca sai da máquina.

## Capabilities and Constraints

- Captura de microfone com escolha de dispositivo de entrada e início/parada explícitos.
- Detecção de nota dominante com frequência, classe de altura e desvio em cents.
- Reconhecimento de acordes (maior, menor, sétima, com sétima maior, menor com sétima, suspensos e diminuto) com pontuação de confiança e cromagrama visível.
- Estabilização temporal e formação de uma linha do tempo de acordes, com descarte de ruído e repetições.
- Diagrama de acorde desenhado para violão/guitarra em afinação padrão, com pestana, cordas soltas, abafadas e dedilhado.
- Tablatura de seis cordas gerada a partir das posições dos acordes, com exportação em texto e cópia.
- Busca de letras online, alinhamento dos acordes detectados sobre a letra e destaque do acorde ativo durante a escuta.
- Limitações assumidas: a transcrição é estimada, não uma transcrição musical perfeita; polifonia, distorção e ruído reduzem a precisão. O alinhamento da letra com acordes ao vivo é aproximado.

## Brand Commitments

- Nome de trabalho: Cifra Viva. Aprovação do nome ainda não foi confirmada pelo usuário.
- Idioma da interface: português do Brasil.
- Sem identidade visual pré-existente; a direção visual é criada nesta entrega.

## Evidence on Hand

- Nenhum gravação, teste de usuário, marca ou benchmark real. O acorde de exemplo e a música de demonstração são material sintético e precisam ser rotulados como tal.
- Letras vêm de lyrics.ovh e pertencem a seus autores; o app exibe atribuição e link da fonte.

## Product Principles

1. O som primeiro: o acorde atual, a nota e a tablatura ocupam o centro da tela.
2. Mostrar o mecanismo: frequência, cents, cromagrama e confiança tornam o erro diagnosticável.
3. Nada sai da máquina sem intenção: só a letra pesquisa a rede; o áudio fica local.
4. A cifra é o entregável: sequência, diagrama, tablatura e letra com acordes precisam ser legíveis e exportáveis.
5. Honestidade sobre incerteza: estados vazios, silêncio e baixa confiança são tratados como parte do produto.

## Accessibility & Inclusion

- Controles operáveis por teclado, foco visível, contraste mínimo AA, rótulos em português e estados que não dependem só de cor.
- Tema claro de alto contraste para uso em mesa iluminada; tipografia de corpo confortável e tablatura monoespaçada.
