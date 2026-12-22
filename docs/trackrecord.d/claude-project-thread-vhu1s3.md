### 2026-12-22 — F78 (46 links): implementação

- 🟡 78.2 Pesquisa grande dividida por data (`zylos-juridico/divisao.rs`): portal falso com teto devolve o total exato, com retomada, prazo e motivo de cada falha. Falta o uso real, que é a 78.1.
- 🟡 78.3 Prescrição e decadência (`prescricao.rs`, `prescricao_regras.rs`, `zylos prescricao`): prazos do Código Civil e da Lei 15.040/2024 conferidos no Planalto. Falta o Victor conferir os casos como advogado.
- 🟡 78.4 Apoio da citação (`apoio.rs`, `zylos sustenta`): outro modelo diz se a decisão sustenta a tese, com trecho literal conferido no texto. Falta rodada com modelo real.
- 🟡 78.5 AG-UI 1.0 (`agui_oficial.rs`, `agui_api.rs`): pausa, retomada, cancelamento, subagente e uso de tokens; o cliente oficial `@ag-ui/client` pausa, aprova e continua (`sdk/typescript/agui/teste/compat.mjs`). Clientes antigos recebem o mesmo de antes.
- 🟡 78.6 Clique com resultado esperado (`computador/esperado.rs`): confirmado, contrariado ou incerto; contrariado para a sequência; a intenção conta para pedir aprovação. Falta rodada no PC.
- 🟡 78.7 Campo relido depois de digitar (`conferir_digitado.rs`): corrige só letras embaralhadas; valor de senha não vai para o rastro. Falta rodada em sites reais.
- 🟡 78.8 Revisor com menos alarme falso (`exclusoes.rs`, `releitura.rs`): exclusões por tipo de arquivo e segunda leitura com o arquivo inteiro. Falta medir antes e depois nas revisões guardadas.
- ✅ 78.9 Escolha da skill certa (`escolha.rs`, `skills/exemplos-escolha.jsonl`): portão no CI; skill nova que piora o acerto não entra.
- 🟡 78.10 Sala de reunião com internet ruim (`live-comm/salas.rs`, `cockpit/sala.rs`, `tests/zylos-rede-ruim`): volta sozinha com passe de uso único por 2 minutos; em rede simulada, 20 s sem rede voltam em 1,6 s e a troca de Wi-Fi para 4G em 23 s. Falta reunião real.
- 🟡 78.11 Busca com variantes da pergunta (`zylos-rag/indice.rs`, `evals/rag/variantes.jsonl`): desligada até superar os 88% da busca simples; a medição roda no CI.
- 🟡 78.13 Gatilhos de fim de processo e de texto na saída (`fluxos/gatilhos.rs`, `ferramentas/fundo.rs`): o bot acorda uma vez só. Falta rodada real.
- ✅ 78.14 Desenho SVG conferido ao gravar (`ferramentas/diagrama`): acha cada defeito plantado e devolve a nota ao bot.
- Revisão por outro modelo (GhostCLI): Opus 5.5 e GPTAstra, conforme quem escreveu; achados conferidos no código antes de aplicar.
