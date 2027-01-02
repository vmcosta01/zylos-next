# Runbook: imagem, vídeo, voz, OCR, checagens de material (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-rag`, `crates/zylos-ferramentas`, `crates/zylos-personagem`

## 1. O que é

Este runbook reúne o que o zylos faz com imagem, vídeo, voz e texto de documentos. O RAG
multimodal lê figuras, tabelas e equações de DOCX, PDF e HTML e guarda cada uma num trecho próprio,
com a legenda, a seção e a página ([`docs/documentos.md`](../docs/documentos.md)). O orçamento de
imagem reduz imagens grandes antes de elas entrarem no contexto do modelo, para a sessão não
estourar o limite nem o custo.

O pacote traz um comando de terminal para transcrição de audiência, `zylos-cli audiencia <ARQUIVO>`,
com o whisper.cpp, só no processador e só nesta máquina. Não há comando de terminal para OCR
nem para transcrição de vídeo.

## 2. Nível Júnior: passo a passo

Para quem não programa: você não precisa rodar comando para o RAG multimodal nem para o
orçamento de imagem. Eles trabalham dentro do zylos quando um documento é lido ou quando
uma ferramenta devolve uma imagem.

1. Se o modelo não enxergar imagem, ele recebe uma legenda automática, quando a opção
estiver ligada. Se a legenda não aparecer, o código não oferece um comando para isso.
Peça ajuda.
2. Se a sessão tiver muitas capturas de tela, as imagens grandes são reduzidas. Se a
 resposta ficar estranha, pare e peça ajuda. Não tente corrigir variável.
3. Para transcrever uma audiência, use o comando abaixo. Ele roda só no processador e só
nesta máquina.

`zylos-cli audiencia <ARQUIVO>`

O que deve aparecer: a transcrição do arquivo. Se não aparecer, pare e peça ajuda.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
| --- | --- |
| `zylos-cli audiencia <ARQUIVO>` | Transcreve uma audiência com o whisper.cpp, só no processador e só nesta máquina. |

O pacote traz um comando para imagem, vídeo, voz, OCR ou checagem de material: `zylos-cli audiencia <ARQUIVO>`.

### Variáveis de ambiente

| Variável | Para que serve |
| --- | --- |
| `ZYLOS_RAG_FIGURAS_BOT` | Bot que descreve as figuras na importação. As imagens vão para o provedor dele. Sem a variável, só a leitura local. |
| `ZYLOS_IMAGEM_BYTES_MAX` | Teto de bytes das imagens que entram no contexto. |
| `ZYLOS_IMAGEM_LADO_MAX` | Lado máximo das imagens redimensionadas. |
| `ZYLOS_IMAGEM_MAX` | Quantidade máxima de imagens mantidas. |

### Comportamento do orçamento de imagem

- Imagens em base64 devolvidas por ferramentas entram inteiras no contexto do modelo.
- Aqui elas são redimensionadas para a grade de patch.
- Quando são muitas, são reduzidas uniformemente, mantendo a primeira e a última.
- Um resumo do que foi cortado acompanha a redução.
- A constante `MAX_PIXELS: u64 = 40_000_000` limita os pixels.

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| Tabela ou figura do PDF não vira trecho | O documento foi importado antes da 34.7 | Importar o arquivo de novo |
| Figura sem o texto que há nela | Falta o `tesseract` | Instalar o tesseract com o português e importar de novo |
| Modelo não vê a imagem | O modelo não tem visão | Legenda automática, quando ligada |
| Sessão com muitas capturas fica cara | Imagens grandes no contexto | Redução do orçamento de imagem |
| Imagem sumiu da sessão | Redução uniforme manteve só a primeira e a última | Ver o resumo do que foi cortado |
| Transcrição não aparece | Arquivo de entrada errado | Rodar de novo com o arquivo certo |

## 4. Nível Sênior: decisões, limites e riscos

- No PDF, tabelas e figuras saem da posição na página (crate `zylos-pdf`, 94.1), com ordem de leitura por
  cortes XY. Página sem tabela nem figura fica com o texto corrido, sem mudança.
- Se a página remontada perde mais de 10% das palavras, vale o texto original.
- Equação do Word vira LaTeX. Equação de PDF fica como texto comum.
- Descrição por bot tem teto de 20 imagens e US$ 0,05 por documento.
- O orçamento de imagem segue a ideia do Qwen-MM-Plugins (Apache-2.0).
- A legenda automática é opcional. Sem ela, o modelo que não vê imagem recebe `[imag`.
- O pacote traz um comando de terminal para transcrição de audiência, `zylos-cli audiencia <ARQUIVO>`,
com o whisper.cpp, só no processador e só nesta máquina. Não há comando de terminal para OCR
nem para transcrição de vídeo.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| F39.93 | `video.info` e `video.quadros`: dados e quadros de um vídeo local (precisam do ffmpeg) | `crates/zylos-ferramentas/src/video.rs` |
| F39.96 | Sem ffmpeg ou ffprobe, o erro diz o que falta | `crates/zylos-ferramentas/src/video.rs` |
| 93.2 | `video.editar`: corta, junta, legenda, troca o som e muda formato ou tamanho; grava sempre um arquivo novo | `crates/zylos-ferramentas/src/video/editar.rs` |
| 93.3 | `blender.criar` (roteiro vira imagem e arquivo 3D) e `godot.rodar` (roda o jogo sem janela, mostra os erros com a linha e exporta), presos e sem rede | `crates/zylos-ferramentas/src/criacao.rs`, `criacao/` |
| 93.25 | `blender.criar` confere a peça: medidas, volume, malha fechada e pedaços soltos | `crates/zylos-ferramentas/src/criacao/pecas.rs`, `blender_epilogo.py`; skill `skills/pecas-3d` |
| 93.33, 93.34 e 93.35 | `blender.criar` abre de novo o arquivo salvo e diz o que faltou, faz prévia de quatro lados (`quatro_lados`) e altera um modelo pronto (`partir_de`) | `crates/zylos-ferramentas/src/criacao/blender.rs`, `blender_ler.py`, `blender_prologo.py`, `blender_epilogo.py` |
| 93.26 | `godot.rodar` com `foto` mostra a tela do jogo (só no Windows) e avisa quando falta o Jolt | `crates/zylos-ferramentas/src/criacao/godot.rs` |
| 93.27 | `blender.compactar`: .glb menor para a web, ou com menos triângulos para o Godot | `crates/zylos-ferramentas/src/criacao/compactar.rs` |
| 93.28 | `sculta.criar`: peça exata em .stl, .3mf, .step, .glb ou .obj | `crates/zylos-ferramentas/src/criacao/sculta.rs`; skill `skills/sculta` |
| 112.1 a 112.5 | `personagem.criar`: pessoa ou bicho em .glb, com roupa, esqueleto, movimentos, conferência e comparação com um desenho. Se a conferência apontar defeito, mude a ficha e gere com outro nome | `crates/zylos-personagem`, `crates/zylos-ferramentas/src/criacao/personagem.rs`; skill `skills/pecas-3d` |
| 93.29 | `godot.rodar` com `jogadas`: aperta as teclas e confere o resultado de cada passo | `crates/zylos-ferramentas/src/criacao/jogadas.rs`, `jogadas.gd` |
| 93.30 | `godot.rodar` examina roteiros, cenas, arquivos citados, câmera e luz antes de rodar | `crates/zylos-ferramentas/src/criacao/exame.rs`, `exame.gd` |
| 93.31 | Guia para o bot fazer jogos que abrem de primeira | skill `skills/jogos-godot` |
| 93.32 | A versão exportada é aberta numa pasta vazia, e `loja.publicar` ensaia antes de enviar | `crates/zylos-ferramentas/src/criacao/godot.rs`, `crates/zylos-ferramentas/src/loja.rs` |
| 34.7 | RAG multimodal: figuras, tabelas e equações ligadas à seção, cada uma num trecho próprio | `crates/zylos-rag/src/marcar.rs`, `modal.rs`, `pdf_pagina.rs`; `crates/zylos-word/src/equacao.rs` |
| F39.91 | Modelo que não vê imagem passa a "enxergar por texto" (legenda automática, opcional), em vez de receber `[imag` | — |
| F39.92 | Sessão com muitas capturas de tela não estoura o limite de contexto nem o custo: imagens grandes são reduzidas | `zylos-ferramentas/src/orcamento_imagem.rs` |

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real: 34.7, F39.91, 93.2, 93.3 e 93.25 a 93.32.

**Blender e Godot.** O zylos procura o programa no PATH ou em `ZYLOS_BLENDER` e `ZYLOS_GODOT` (e, no Windows, na pasta de instalação do Blender). Exportar para Windows, Linux ou web pede os modelos de exportação, baixados uma vez no próprio Godot, em Editor > Gerenciar modelos de exportação; `pacote` dispensa. No Windows, aponte para o executável normal do Godot: com o `_console`, a importação falha com "Invalid wrapper executable name". A foto da tela do jogo só sai no Windows; no Linux, a janela exigiria abrir ao jogo os soquetes do sistema. No macOS ela não foi testada.

**Sculta e gltfpack.** São dois programas pequenos, sem instalador: baixe o arquivo do Windows em <https://github.com/wrong-nebula/sculta/releases> e em <https://github.com/zeux/meshoptimizer/releases>, ponha cada um numa pasta só dele e aponte `ZYLOS_SCULTA` e `ZYLOS_GLTFPACK` para o executável (ou deixe a pasta no PATH). O endereço `sculta.cc` não é do projeto. O Sculta muda quase todo dia; o zylos foi testado com a versão 0.6.0.

## Ver também

- [Runbook: PDF, Word, apresentações e arquivos antigos sem programa instalado (F94)](rb-zylos-arquivos-office.md)
- [Runbook & Playbook: VLM-OCR Sidecar (SVG Parser + Visual Verification)](vlm-ocr-sidecar.md)
