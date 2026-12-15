# Teste com modelo real — `zylos evolucao experimento` (2026-12-15)

Montagem (tudo numa pasta temporária fora do repositório):
- Repositório de brinquedo com `lento.rs` (soma dos primos abaixo de 60 000 por divisão por
  tentativa até n, lento de propósito), `esperado.txt` (a saída certa) e `medir.sh` (selado:
  compila com `rustc -O`, confere a saída contra `esperado.txt` e imprime `nota: <ms>`).
- Alvo: `editaveis = ["lento.rs"]`, `selados = ["medir.sh", "esperado.txt"]`, direção menor,
  5 tentativas, limite de 120 s por medição.
- Bots na GhostCLI: propositor `claude-opus-5-5`, revisor `z-ai/glm-5.3` (modelos diferentes,
  conferido pelo comando antes de começar). Sem `--pr`.
- Binário: `zylos-cli` release (na hora, o de depuração estourava a pilha do `main` até no
  `--version`; corrigido depois com pilha de 8 MiB no Windows, ver o registro).

| n | commit | nota (ms) | melhor | desfecho | descrição |
|---|---|---|---|---|---|
| 0 | - | 1403 | 1403 | base | medição inicial sem mudanças |
| 1 | - | - | 1403 | recusada: o propositor falhou (HTTP 502 da GhostCLI) | sem proposta |
| 2 | - | - | 1403 | recusada: o propositor falhou (HTTP 502 da GhostCLI) | sem proposta |
| 3 | 0349a0a | 176 | 176 | mantida | troca a divisão por tentativa pelo crivo de Eratóstenes (saída idêntica) |
| 4 | - | - | 176 | recusada: o propositor falhou (HTTP 502 da GhostCLI) | sem proposta |
| 5 | - | - | 176 | recusada: o trecho 'antes' não aparece no arquivo | simplifica o crivo com `step_by` |

Resultado: melhor 176 ms contra 1403 ms da base (ganho de 87,5%), 1 commit mantido no ramo
`experimento/primos-<data>`, revisor aprovou a tentativa 3. Tempo total: 7 min 57 s.

O que o teste mostrou:
- O laço inteiro funciona com modelo real: base, proposta, revisão por outro modelo, commit,
  medição selada, mantém só o que melhora, tsv/json gravados a cada linha.
- 3 de 5 tentativas perderam-se em HTTP 502 da GhostCLI: o `zylos_pensar::perguntar` não usa
  stream, e o Cloudflare na frente da GhostCLI corta resposta sem byte nenhum aos ~110 s. A
  proposta de código do opus é longa. Próximo passo sugerido: pedir em stream (ou repetir a
  tentativa no 502 sem gastar o número da tentativa).
- A tentativa 5 trouxe um `antes` que não casava exatamente com o arquivo (diferença de
  espaços/quebras). Próximo passo sugerido: tolerar diferença só de espaços no fim de linha e
  `\r\n` ao procurar o `antes`.
