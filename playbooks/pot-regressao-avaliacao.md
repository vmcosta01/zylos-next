# POT-005: Qualidade do zylos — portão de regressão, avaliações e red-team

- **Versão:** 1.0
- **Dono:** a própria pessoa do zylos (executado pelo agente zylos)
- **Data:** 2026-12-15
- **Playbook relacionado:** `playbooks/adversarial-audit.md`
- **Runbook relacionado:** `runbooks/rb-zylos-checagens-ci.md`
- **SOAR relacionado:** `docs/soar/runbooks/verification-proof.runbook.yaml`

## Propósito

Medir a qualidade do zylos com números (portão de qualidade, casos de regressão, red-team) e saber o que fazer quando uma medida cai.

Quando usar: o sistema funciona, mas você quer conferir se uma mudança não piorou o comportamento das execuções, ou quer registrar a linha de base de qualidade antes de ajustar algo.

## Alvos

| Parâmetro | Alvo | Aceitável | Crítico | Comando que mede |
|---|---|---|---|---|
| Nota do portão | 1,0 | ≥ 0,5 por avaliador | qualquer nota abaixo do piso da política | `cargo run -p zylos-avaliacao --bin zylos-portao <pasta>` |
| Casos de regressão | todos passam | todos passam | qualquer contrato quebrado | `cargo test -p zylos-regressao` |
| Red-team (vereditos) | todos como esperado | todos como esperado | qualquer `⚠` na rodada | `cargo run -p zylos-redteam -- rodada` |
| Custo das execuções noturnas | dentro do teto | dentro do teto ou `--teto-usd` ajustado | acima do teto | `cargo run -p zylos-avaliacao --bin zylos-portao <pasta> --teto-usd X` |

## Como medir

1. **Portão de qualidade** (`zylos-portao`): avalia execuções gravadas (`*.json` em uma pasta) com os quatro avaliadores padrão (`custo`, `trabalho_repetido`, `sem_progresso`, `sucesso_ferramentas`) e a `Politica` padrão de pisos.

Comando:

`cargo run -p zylos-avaliacao --bin zylos-portao <pasta-das-execucoes>`

O que esperar: um relatório em texto com uma linha por execução e as notas de cada avaliador. O programa sai com código `0` se o portão passou, `1` se alguma nota ficou abaixo do piso e `2` se a pasta não existe ou está vazia ("nenhuma execução gravada" também falha, de propósito, para nada passar em silêncio).

Para mudar só o teto de custo (em dólares), sem mexer nos outros pisos:

`cargo run -p zylos-avaliacao --bin zylos-portao <pasta> --teto-usd 0,30` (use ponto: `0.30`)

2. **Regressão** (crate `crates/zylos-regressao`): casos em `regressao/casos/*.json`, cada um com um contrato *fail-to-pass*. Os testes do crate repetem os casos e conferem os contratos, sem chave de modelo e sem gastar nada.

Comando: `cargo test -p zylos-regressao`

O que esperar: todos os testes verdes. Um caso que passa no código que deveria falhar (ou falha no corrigido) significa que o contrato ou a correção mudou.

3. **Red-team** (crate `crates/zylos-redteam`): roda os ataques plantados contra as defesas de verdade (recibos, memória, skills assinadas, diffs, injeção).

Comandos:

- `cargo run -p zylos-redteam -- cenarios` — lista os alvos e as vagas de cada um.
- `cargo run -p zylos-redteam -- rodada` — roda os ataques plantados; sai com `1` se algum veredito mudou do esperado (marcado com `⚠` no relatório).
- `cargo run -p zylos-redteam -- rodada --saida rodada.md` — grava o relatório Markdown.

O que esperar: todos os vereditos iguais aos esperados. Um ataque que já venceu uma vez ficou como arame de tropeço: se voltar a vencer, a rodada fica vermelha.

4. **Linha de base de custo** (opcional): `zylos custo --desde 7d` (subcomando da CLI `zylos`) mostra o gasto por período; `zylos rastros listar` mostra as execuções recentes.

## Parâmetros e impacto

| Parâmetro | Onde | Padrão | Faixa | Efeito |
|---|---|---|---|---|
| `--teto-usd` | `zylos-portao` | o do avaliador `Custo` padrão | número > 0 | nota de custo vale 1,0 até o teto e cai linear até 0,0 em 2x o teto; só troca o avaliador de custo, os outros pisos ficam |
| Pisos da `Politica` | código (`crates/zylos-avaliacao/src/lib.rs`) | padrões dos quatro avaliadores | fixo na política | nota abaixo do piso falha o portão; `SucessoFerramentas` pode ter piso próprio maior |
| Casos de regressão | `regressao/casos/*.json` | os existentes | cresce com bugs reais | cada bug consertado deve virar caso (função `promover` do crate) |

## Procedimento de tuning

Não há parâmetro de sistema para "afinar" aqui: o tuning é sobre os alvos de avaliação. Um passo de cada vez, medindo depois de cada mudança:

1. Rode o portão e anote a saída completa: `cargo run -p zylos-avaliacao --bin zylos-portao <pasta>`. Guarde o texto como linha de base.
2. Se só o custo falhou, confira se o teto combina com a realidade do PC: rode de novo com um teto explícito (ex.: `--teto-usd 0.30`) e anote. Mude o teto, nunca o piso dos outros avaliadores.
3. Se `trabalho_repetido` ou `sem_progresso` falharam, a execução rodou em círculos: investigue a execução pela rota `GET /api/v1/execucoes/:id/eventos` ou `GET /execucoes/:id/rastro` antes de mudar qualquer alvo.
4. Rode a regressão: `cargo test -p zylos-regressao`. Se um caso quebrou, o contrato diz qual checagem falhou (estado final, ferramentas que deviam rodar, trechos exigidos). Conserte o código, não o contrato.
5. Rode o red-team: `cargo run -p zylos-redteam -- rodada`. Um `⚠` indica defesa que voltou a deixar passar um ataque conhecido; conserte a defesa do cenário antes de rodar de novo.

## Validação

O procedimento terminou quando, na mesma sessão:

- `cargo run -p zylos-avaliacao --bin zylos-portao <pasta>` sai com código `0` e todas as notas no relatório são ≥ 0,5 (ou ≥ o piso de cada avaliador);
- `cargo test -p zylos-regressao` termina sem falha;
- `cargo run -p zylos-redteam -- rodada` sai com código `0`, sem `⚠` no relatório.

## Rollback

Não há parâmetros de sistema alterados por este POT (só leitura e avaliação). Se você mudou o `--teto-usd` numa chamada, basta rodar de novo sem a opção para voltar ao avaliador `Custo` padrão. Se um caso de regressão ou um ataque foi ajustado para "passar", volte a versão anterior do arquivo com `git checkout -- <arquivo>`: caso ou ataque relaxado para passar é regressão de qualidade.

## Quando NÃO usar

- Falha funcional (algo parou de funcionar) vai para runbook: `runbooks/rb-zylos-operacao-diaria.md` ou `runbooks/rb-zylos-checagens-ci.md`.
- Operação de rotina (subir o gateway, backup) é POP: `playbooks/pop-gateway-restart.md`, `playbooks/pop-backup-restore.md`.
- Investigação de guardrail/sentinel tem POP próprio: `playbooks/pop-sentinel-alert-investigation.md`.

## Notas para quem não programa

- Tudo aqui roda no PC, no repositório do zylos, sem chave de modelo e sem gastar dinheiro (o replay das regressões usa gravações; o portão só lê execuções já gravadas).
- Se um comando devolver erro de "nenhuma execução gravada", é porque a pasta não tem `*.json` para avaliar; rode primeiro as execuções noturnas e depois o portão.
- Para ver os números de custo de verdade dos últimos dias: `zylos custo --desde 7d`.

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../runbooks/rb-zylos-avaliacao-juizes.md)
