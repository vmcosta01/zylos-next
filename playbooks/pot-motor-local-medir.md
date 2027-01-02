# POT: medir motor local
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-motor-local.md

## 1. Propósito
Medir o motor local do zylos.
O motor local é o modelo que roda neste PC.
A medição mostra velocidade e qualidade.
A medição também mostra se o modelo cabe na máquina.

## 2. Quando executar
Execute antes de baixar um modelo novo.
Execute depois de mudar o provedor local.
Execute quando o PC ficar lento.
Execute quando trocar de modelo.

## 3. Procedimento
1. Confira o gateway com `zylos-cli status`.
2. Descubra o hardware e o modelo que cabe com `zylos-cli provedores descobrir`.
3. Liste os provedores com `zylos-cli provedores listar`.
4. Liste os modelos do provedor com `zylos-cli provedores modelos <NOME>`.
5. Meça o desempenho com `cargo xtask orcamento`.
6. Compare duas versões com `cargo xtask orcamento --antes PASTA --depois PASTA`.
7. Meça a bancada com `zylos-bancada medir`.
8. Resuma a bancada com `zylos-bancada resumir`.
9. Compare duas rodadas com `zylos-bancada comparar`.
10. Planeje o modelo com `zylos-bancada planejar`.

## 4. O que é medido
| Medida | Origem |
|---|---|
| Palavras por segundo | `crates/zylos-bancada/src/lib.rs` |
| Tempo de leitura da entrada | `crates/zylos-bancada/src/lib.rs` |
| Tempo de geração | `crates/zylos-bancada/src/lib.rs` |
| Qualidade | `crates/zylos-bancada/src/lib.rs` |
| Memória do gateway parado | `xtask/src/orcamento.rs` |
| Memória do daemon parado | `xtask/src/orcamento.rs` |
| Tempo até o gateway responder | `xtask/src/orcamento.rs` |
| CPU do gateway parado | `xtask/src/orcamento.rs` |
| Tempo para fechar | `xtask/src/orcamento.rs` |
| Diferença entre duas versões | `xtask/src/orcamento/comparar.rs` |
| RAM e núcleos | `crates/zylos-pensar/src/hardware.rs` |
| GPU | `crates/zylos-pensar/src/hardware.rs` |

## 5. Metas
O pacote não traz metas numéricas para o motor local.
A diferença menor que o dobro da variação é dentro do ruído.
O piso de ruído é 10%.
O piso de ruído está em `xtask/src/orcamento/comparar.rs`.

## 6. Registro
Guarde a saída literal de cada comando.
Não estime número.
Não arredonde número.
Guarde a saída de `zylos-cli provedores descobrir`.
Guarde a saída de `cargo xtask orcamento`.
Guarde a saída de `zylos-bancada medir`.
Guarde a saída de `zylos-bancada resumir`.
Guarde a saída de `zylos-bancada comparar`.

## 7. Armadilhas
Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
O item 34.17b ainda falta ligar ao `zylos-cli provedores descobrir`.
O item 34.17b ainda falta conferir no PC.
O item 68.1 mediu o Qwen4-35B-A3B só na CPU.
O item 68.1 ainda falta a comparação contra o motor próprio.
O item 68.1 ainda falta a parte da GPU.
O item 34.13 ainda falta o teste de velocidade no desktop.
O item 34.13 ainda falta a prova em uso real.
O item 62.8 tem aceite no PC em 2026-12-18.
O item 62.8 usa `perf_event` para contar instruções.
O item 62.8 usa um alocador contador no gateway.

## 8. Itens cobertos
- 34.13: (P1) Meta de RAM e latência por sessão com hibernação de sessões ociosas e teste de velocidade no desktop
- 34.17b: (P2) Detectar o hardware e sugerir o modelo local que cabe (F28A)
- 62.8: Medir desempenho sem ruído: contadores de instruções, trocas de contexto e alocações
- 68.1: Bancada de medição e planejador "cabe ou não cabe" para modelos locais: llmfit

## Ver também

- [Runbook: modelo local e motor próprio, medições na placa (zylos)](../runbooks/rb-zylos-motor-local.md)
