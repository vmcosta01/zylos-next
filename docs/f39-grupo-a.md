# F39 grupo A: economia de contexto e tokens

Itens do F39 (ver `docs/reverse-engineering/catalogo/f39-consolidado.md`) feitos neste lote.
Método: lista de tarefas pequenas; cada tarefa escrita por um modelo (GPTAstra via GhostCLI) numa
conversa nova, revisada por outro (Opus 5.5) quanto à especificação e à qualidade, e o lote
auditado no fim (Fable 5.2).

| Item | O que faz | Onde | Chave de ambiente |
| --- | --- | --- | --- |
| F39.24 | Mede a fidelidade de um resumo (variação, casamento, lacuna). Resumo que inventa demais é recusado na compactação e o texto fica arquivado. | `zylos-agente/src/fidelidade.rs`, `compactar_ate` | `ZYLOS_COMPACTAR_TETO_VARIACAO` (0,7), `ZYLOS_COMPACTAR_PISO_CASAMENTO` (0,1) |
| F39.5 | Minifica o que vai ao modelo (espaços, linhas repetidas, ruído), sem mudar o histórico guardado. | `zylos-agente/src/minificar.rs`, laço | `ZYLOS_MINIFICAR` = desligado / leve (padrão) / medio / alto |
| F39.17 | Estimador de relevância: na compactação sai primeiro o resultado de ferramenta menos citado depois. | `zylos-agente/src/estimador.rs`, `compactar_ate` | `ZYLOS_ESTIMADOR=0` volta à ordem de posição |
| F39.18 | Texto podado ou compactado vai para um arquivo da execução e pode ser lido de volta por faixa com a ferramenta interna `contexto.recuperar_faixa`. | `zylos-agente/src/arquivo_contexto.rs`, `zylos-ferramentas/src/embutidas/internas.rs` | — |
| F39.19 | Prefixo do cache de prompt: a cada chamada registra quanto do começo da conversa ficou igual, onde foi a primeira edição e a taxa de acerto do cache; conta de quando vale reescrever. | `zylos-agente/src/cache_prefixo.rs`, detalhe do passo (`cache`) | — |
| F39.72 | Ranking de símbolos do código (PageRank + termos da pergunta + arquivos recentes) com chave de cache estável. | `zylos-grafo-codigo/src/ranking.rs` | — |
| F39.73 | Pacote de contexto de código que cabe num orçamento de tokens, degradando corpo → assinatura → referência, com marcadores que `arquivos.ler` resolve. Ferramenta `codigo.empacotar_contexto`. | `zylos-grafo-codigo/src/empacotar.rs`, `zylos-ferramentas/src/grafo.rs` | — |
| F39.92 | Orçamento de imagem em toda saída de ferramenta: redimensiona na grade de 28 px, teto de bytes por imagem e total, no máximo 20 imagens (mantém a primeira e a última) e um resumo do corte. | `zylos-ferramentas/src/orcamento_imagem.rs`, `Registro::chamar` | `ZYLOS_IMAGEM_LADO_MAX` (1568), `ZYLOS_IMAGEM_BYTES_MAX` (1,5 MB), `ZYLOS_IMAGEM_MAX` (20) |

Ficam para depois: F39.22 (bateria adversarial em `evals/ccr/`) e F39.41 (política de retenção
por ferramenta), que dependem do `ccr.rs` do PR #155; F39.25 e o break-even da reescrita no passo
de compactação.
