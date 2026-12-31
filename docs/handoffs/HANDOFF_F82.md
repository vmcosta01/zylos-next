# HANDOFF F82 — Peça certa, prazo certo, caso testado

> **Situação em 2026-12-25:** 10 itens no registro: 8 concluídos ✅, 1 com código pronto e sem prova em uso real 🟡, 1 reprovados ❌.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F82 foi aprovada pelo Victor em 2026-12-23, com 10 itens. O objetivo é corrigir dois defeitos nas rotinas jurídicas (`crates/zylos-juridico`) e trazer o que o sensdiego/codigo-aberto (Apache-2.0, @4d712eb, crédito exigido) tem de melhor: ficha por tipo de peça, processos fictícios com gabarito e etapa de estratégia antes da redação. O ato continua decidido pela IA, sem confirmação humana obrigatória, e o prazo continua sempre estimativa.

São 2 itens P0 (3 dias), 6 P1 (25 dias) e 2 P2 (6 dias). A ordem prevista é: 82.1 e 82.2 (defeitos); 82.3, para medir antes de mudar; 82.6, 82.4, 82.5, 82.7 e 82.8; por último os P2 (82.9 e 82.10). Comparação e ressalvas estão em `docs/reverse-engineering/codigo-aberto-2026-12-23.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 82.1 | Prazo escrito pelo juiz vale mais que a regra geral; quando difere do da lei saem as duas contas, a mais cedo primeiro; `tests/intimacoes.rs` com 52 intimações inventadas, nenhum vencimento maior que o do gabarito | `crates/zylos-juridico/src/prazo_escrito.rs`, `prazo_teor.rs`, `djen.rs`, `calendario.rs` |
| 82.2 | `protocolo::portao` reconhece o tipo da peça (valor da causa só em inicial, embargos à execução e reconvenção; excesso de execução exige o valor correto); testes de `protocolo.rs` | `crates/zylos-juridico/src/protocolo.rs` |
| 82.3 | `zylos-cli banca-juridica pedidos/juiz/relatorio`: 72 casos fictícios (sensdiego/codigo-aberto, Apache-2.0, 4d712eb; os casos não entram no repositório), gabarito nunca vai ao modelo, juiz de outro modelo; linha de base Sonnet 5.5 com juiz Fable 5.2: 133 de 214 respostas passaram | `zylos-cli banca-juridica pedidos/juiz/relatorio` |
| 82.4 | 37 fichas em `fichas/*.md`, citações conferidas pelo `zylos-cli citacoes` (nenhuma inexistente), `zylos-cli peca ficha` e `zylos-cli peca conferir` | `fichas/*.md` |
| 82.5 | Feita, medida e deixada de fora no #515: não melhorou a banca de casos (85 de 143 antes, 81 de 142 depois); registrado no #531 | `caso.rs` |
| 82.6 | Norma levantada na análise é citada na peça ou recebe motivo; sem isso o ato não fica pronto | `crates/zylos-juridico/src/normas_levantadas.rs` |
| 82.7 | Dez rotinas como ferramentas dos bots; citação falsa reprovada; processo sigiloso não chega ao modelo; testes chamam as ferramentas pelo registro | `crates/zylos-juridico-ferramentas` |
| 82.8 | `estrategia.rs`, `zylos-cli peca estrategia` e `juridico.estrategia`: 2 a 4 caminhos; às cegas em 16 casos, a peça com estratégia foi melhor em 21 de 32 julgamentos, com 9 erros graves contra 19 | `estrategia.rs` |
| 82.9 | `impacto.rs`, `zylos-cli caso pontos` e `zylos-cli caso impacto`: efeito do documento novo em cada ponto, com trecho literal conferido; reabre só o que mudou e o que depende disso | `impacto.rs` |
| 82.10 | `frentes.rs` e `zylos-cli caso frentes`: cada processo do caso com parte, fase, último evento e prazo; vencido no topo; avisa regime fora do CPC | `frentes.rs` |

## 3. Blockers Conhecidos

- **82.5 (❌):** auditoria reprovou — não melhorou a banca de casos (85 de 143 antes, 81 de 142 depois); registrada no #531 e deixada de fora no #515.
- **82.7 (🟡):** código pronto, falta prova em uso real — aceite: conversa com modelo real e consulta de verdade aos tribunais.

## 4. Próximo Passo Esperado

1. Confirmar a decisão sobre 82.5: manter fora, conforme a auditoria, ou reavaliar com nova medida na banca.
2. Provar 82.7 em uso real: conversa com modelo real e consulta de verdade aos tribunais, conforme o aceite registrado.
3. Retomar a fase a partir do estado atual: 8 itens ✅, 1 🟡 e 1 ❌, sem itens 🔵 ou ⬜.

## 5. Perguntas Abertas

Nenhuma no registro.
