# F39 grupo A: economia de contexto e tokens

Itens do F39 (lista consolidada no PR #141) feitos neste lote.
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

| F39.22 | Bateria adversarial do CCR: 9 casos em 6 categorias (semântico, contorno, dados enganosos, injeção, corrida, memória). Falso negativo falha; falso positivo é aceito. Resultado com severidade, gravado em `ccr-adversarial.json`. | `zylos-agente/tests/ccr_adversarial.rs` | `ZYLOS_NOTURNO_EXECUCOES` (pasta do relatório) |
| F39.41 | Política de retenção por ferramenta: `compactar` (CCR), `cortar` ou `integral`, com teto duro de 200 mil caracteres que vale sempre. Nome exato vence prefixo; o prefixo mais longo vence. Regra inválida volta ao padrão. | `zylos-agente/src/retencao.rs`, laço (`corte_de`) | `ZYLOS_RETENCAO`, ex.: `web.*=cortar:8000,arquivos.ler=integral` |

| F39.25 | Quando o resumo da compactação perde demais, o zylos pede uma segunda versão mais literal (copia números, nomes, caminhos e erros) antes de desistir; se ela também perder, o texto inteiro segue arquivado e recuperável. O passo registra `segunda_tentativa`. | `zylos-agente/src/lib.rs` (`compactar_ate`, `resumir`) | os mesmos limites da F39.24 |
| F39.19 (break-even) | Entre 80% e 90% do limite de contexto, a compactação só roda se a economia nos passos que restam pagar a reescrita do cache de prompt (`vale_reescrever`). Acima de 90% compacta sempre. | `zylos-agente/src/lib.rs` (`compactar_compensa`) | `ZYLOS_BREAK_EVEN=0` desliga |

Medição real: `cargo run -p zylos-exemplos --example 18_economia_contexto` com `ZYLOS_BOT` (a mesma tarefa com a economia ligada e desligada; resultados no trackrecord do PR).
