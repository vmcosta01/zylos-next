# RB-zylos-relogio-vigia: Vigia de travamento e testes com semente (F62.1 e F62.4)

**Versão:** 1.0
**Data:** 2026-12-15
**Fase:** F62 — itens 62.1 (testes reprodutíveis) e 62.4 (vigia de travamento)
**Componentes:** `crates/zylos-relogio` (`lib.rs`, `semente.rs`, `vigia.rs`), `apps/zylos-gateway` (`saude.rs`), `apps/zylos-daemon` (`main.rs`, `GET /estado`)
**Plano:** [PLANO-100 §F62](../docs/PLANO-100.md) · **Status:** [TRACKRECORD](../docs/TRACKRECORD.md)

---

## 1. O que é

- **Vigia de travamento (62.4).** Gateway e daemon têm uma tarefa que acorda a cada 250 ms. Se ela
  acorda mais de 1 s atrasada, o laço ficou bloqueado (código síncrono pesado, trava segurada,
  disco lento dentro de função assíncrona). O atraso é medido no relógio que **não anda com o PC
  dormindo**: notebook fechado não conta como travamento; o tempo dormido aparece à parte.
- **Testes com semente (62.1).** Testes com sorteio usam `zylos_relogio::semente::para_cada`; na falha
  ele imprime a semente para repetir exatamente o mesmo caso.

## 2. Onde ver

| Processo | Onde | Campos |
|---|---|---|
| Gateway | `GET /api/v1/health/detalhada` (admin) | `vigia: {voltas, travamentos, pior_atraso_ms, dormido_s}` |
| Daemon | `GET http://127.0.0.1:<porta>/estado` ou `zylos-daemon estado --json` | `vigia: {...}` (mesmos campos) |
| Log | linha `laço principal ficou travado (vigia F62.4)` | `processo`, `atraso_ms` |

## 3. Quando `travamentos` sobe

1. Veja no log a hora das linhas `laço principal ficou travado` e o `atraso_ms`.
2. Procure, no mesmo minuto, o que rodava: execução de bot, backup, indexação do RAG, chamada a
   provedor. Um atraso de vários segundos quase sempre é trabalho síncrono dentro de `async`
   (leitura grande de arquivo, SQLite sem `spawn_blocking`, compressão).
3. `pior_atraso_ms` acima de 10 000 com `dormido_s` subindo junto pode ser o PC voltando do sono em
   sistema sem relógio de sono (fora de Linux, macOS e Windows): nesse caso não é defeito.
4. Corrija movendo o trabalho pesado para `tokio::task::spawn_blocking` e abra item no TRACKRECORD.

## 4. Teste instável

1. Pegue a linha `falhou com ZYLOS_SEED=<n>` do log do CI.
2. Rode `ZYLOS_SEED=<n> ITERATIONS=1 cargo test -p <pacote> <teste>` até reproduzir.
3. Só depois corrija. Nunca aumente repetições nem ponha `#[ignore]` para esconder a falha
   (regra 6 do [TESTING.md](../TESTING.md)).

## Complemento de 2026-12-25: vigia de travamento e sementes

### Como usar (passo a passo simples)

1. Para ver se o gateway travou, abra a rota de saúde detalhada do gateway.
   O campo `vigia` mostra voltas, travamentos, pior atraso e tempo dormido.
2. Para ver o mesmo no daemon, use `zylos-daemon estado --json`.
   O campo `vigia` temos mesmos campos.
3. Para repetir um teste que falhou por sorteio, use a semente indicada no log.
Rode `ZYLOS_SEED=<n> ITERATIONS=1 cargo test -p <pacote> <teste>`.
4. Para ligar o vigia do vigia, defina `ZYLOS_VIGIA_URL` com um endereço real.
Sem essa variável, nada sai desta máquina.
5. Para mudar o intervalo do sinal, defina `ZYLOS_VIGIA_SEGUNDOS`.
O padrão é 300; só vale com `ZYLOS_VIGIA_URL`.
6. O aviso na tela já vem ligado: se o gateway passa dois ciclos sem responder, aparece
uma caixa "Zylos parou de responder". Para desligar, defina `ZYLOS_AVISO_PARADA=0` no serviço.

### Comandos, variáveis e falhas

| Item | Onde ver | O que mostra |
|---|---|---|
| Vigia do gateway | `GET /api/v1/health/detalhada` | `vigia: {voltas, travamentos, pior_atraso_ms, dormido_s}` |
| Vigia do daemon | `zylos-daemon estado --json` | `vigia` com os mesmos campos |
| Semente de teste | `ZYLOS_SEED` | Repete o mesmo caso de sorteio |
| Vigia externo | `ZYLOS_VIGIA_URL` | Endereço que recebe o sinal de vida |
| Intervalo do sinal | `ZYLOS_VIGIA_SEGUNDOS` | Padrão 300; só vale com `ZYLOS_VIGIA_URL` |
| Aviso na tela | `ZYLOS_AVISO_PARADA` | `0` desliga; qualquer outro valor deixa ligado |
| Episódio aberto | `<dados>/sentinela-gateway.json` | Quando e por que avisou; some depois de 30 respostas seguidas (5 min) |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `travamentos` sobe | Laço principal ficou bloqueado | Veja o log `laço principal ficou travado (vigia F62.4)` e o `atraso_ms` |
| `dormido_s` sobe junto com atraso alto | PC voltou do sono | Não é travamento; o tempo dormido não conta no atraso |
| Teste falha sempre do mesmo jeito | Semente não foi fixada | Rode com `ZYLOS_SEED=<n> ITERATIONS=1` |
| Nenhum sinal sai para fora | `ZYLOS_VIGIA_URL` não está definida | Defina a variável com um endereço real |
| Sinal para de chegar | Gateway sem saúde recente | Confira o gateway; o sinal só sai com gateway saudável |
| O gateway parou e nada apareceu na tela | O sistema recusou o aviso, ou o episódio já tinha sido avisado | Procure `sentinela:` no log do daemon; veja `sentinela-gateway.json` |
| Falha ao enviar o sinal | Erro de rede ou endereço | Só vai para o log; nada para nem reinicia |

### Limites e riscos

- O vigia acorda a cada 250 ms e mede o atraso no relógio acordado.
- O tempo em que o PC dorme não conta como travamento.
- O vigia do daemon só envia sinal enquanto o gateway está saudável.
- O sinal não leva dado nenhum, só o endereço.
- Falha ao enviar o sinal só vai para o log.
- O código não oferece um comando para isso: ligar ou desligar o vigia.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 62.1 | Testes que falham sempre do mesmo jeito: relógio de teste controlado e número-se… | `crates/zylos-relogio` (`RelogioFalso`, `semente::para_cada`); `fila_sorteada_bate_com_a_semente` |
| 62.4 | Vigia de travamento do gateway e do daemon: mede quanto tempo o laço principal f… | `zylos_relogio::vigia` no gateway (`/health/detalhada` campo `vigia`) e no daemon; 13 testes do crate |
| 63.15 | Vigia do vigia, opcional | `apps/zylos-daemon/src/vigia.rs`: `ZYLOS_VIGIA_URL`, sinal só com gateway rodando e saúde recente; sem configuração nada sai |
| C17 | Aviso de prioridade alta quando o gateway fica 2 ciclos sem batimento | `apps/zylos-daemon/src/sentinela.rs`, `apps/zylos-daemon/src/aviso_sistema.rs`; no app, `ouvir_sinal` em `apps/zylos-desktop/src-tauri/src/gateway.rs` |

## Ver também

- [RB-zylos-desktop-app: App Desktop Tauri v2 (F19)](rb-zylos-desktop-app.md)
- [Runbook: zylos-daemon — Supervisor do Gateway](zylos-daemon.md)
