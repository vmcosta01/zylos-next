# Runbook: zylos-cli — operação e problemas comuns

**Versão:** 1.1
**Data:** 2026-11-29
**Gatilho:** comando da CLI falha, ou é preciso acompanhar uma execução pelo terminal
**Pré-requisitos:** `zylos-cli --version` e um gateway no ar (`ZYLOS_GATEWAY_URL`, padrão `http://localhost:3000`)

---

## 1. Comandos

| Comando | O que faz |
|---|---|
| `zylos-cli status` | Saúde do gateway e dos subsistemas |
| `zylos-cli bot executar <bot> "<tarefa>"` | Dá a tarefa ao bot, mostra cada ferramenta chamada e pergunta no terminal quando o bot pede aprovação ou faz uma pergunta |
| `zylos-cli bot executar <bot> "<tarefa>" --sem-esperar` | Só inicia e imprime o id da execução |
| `zylos-cli bot decidir <execucao> [--recusar] [--motivo ...]` | Aprova ou recusa o que a execução espera |
| `zylos-cli bot responder <execucao> "<resposta>"` | Responde a pergunta da execução (`humano.perguntar`) |
| `zylos-cli bot perguntar <bot> "<pergunta>"` | Pergunta simples, sem ferramentas |
| `zylos-cli task status <execucao>` | Estado, resposta, pendências e gasto de uma execução |
| `zylos-cli task cancel <execucao>` | Cancela a execução |
| `zylos-cli task submit <spec.yaml>` | Envia um DAG para `/api/v1/orchestrate` |
| `zylos-cli rastros listar\|ver\|exportar` | Execuções e seus spans (OpenTelemetry) |
| `zylos-cli custo --desde 7d` | Gasto por bot, dia e ferramenta |
| `zylos-cli eval ...` | Datasets e experimentos A/B |
| `zylos-cli agent list` / `agent inspect <id>` | Agentes registrados no orquestrador |
| `zylos-cli logs --tail N` | Acompanha os eventos do gateway ao vivo (0 = até Ctrl+C) |
| `zylos-cli crawl <url>` | Rastreia um site nesta máquina |
| `zylos-cli mobile ...` | Fluxos de teste YAML num Android |

Fora de um terminal (CI, script), `bot executar` não pergunta nada: quando a execução para à
espera de uma pessoa, imprime o comando `bot decidir` ou `bot responder` e sai com código 2.

## 2. Login

- **Gateway sem `ZYLOS_AUTH_SECRET` (modo local):** nada a fazer. Quem está na mesma máquina
  (conexão pelo 127.0.0.1) pode aprovar; a autoria fica `local:<nome>`.
  `ZYLOS_APROVACAO_LOCAL=0` no gateway desliga isso.
- **Gateway com `ZYLOS_AUTH_SECRET`:** pegue um token e passe com `--token` ou `ZYLOS_TOKEN`:

```bash
export ZYLOS_TOKEN=$(curl -s -X POST http://127.0.0.1:3000/api/v1/auth/login \
  -H "authorization: Bearer $ZYLOS_AUTH_BOOTSTRAP_TOKEN" -H 'content-type: application/json' \
  -d '{"user_id":"eu","tenant_id":"local","roles":["admin"]}' | jq -r .access_token)
zylos-cli custo
```

Aprovar exige papel `admin`.

## 3. Problemas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `token ausente` | Gateway com `ZYLOS_AUTH_SECRET` e CLI sem token | Seção 2 |
| `HTTP 403: aprovação exige papel admin` | Token sem `admin` | Gere o token com `roles: ["admin"]` |
| `HTTP 503: sem ZYLOS_AUTH_SECRET, só quem está nesta máquina...` | Aprovação vinda de outra máquina com o gateway em modo local | Aprove da própria máquina, ou configure `ZYLOS_AUTH_SECRET` |
| `não deu para falar com o gateway` | Gateway fora do ar ou URL errada | `curl $ZYLOS_GATEWAY_URL/gateway/health` |
| Execução parada em `aguardando_aprovacao` | Ninguém decidiu | `zylos-cli task status <id>` e `zylos-cli bot decidir <id>` |

## 4. Validação final

- [ ] `zylos-cli status` responde `healthy`
- [ ] `zylos-cli bot executar <bot> "Quanto é 2 * 21?"` termina com a resposta
- [ ] Um bot com `[aprovacao] sempre = [...]` para, pergunta e segue depois do "s"
- [ ] `zylos-cli rastros listar` mostra a execução

## 5. Referências

- `docs/agente.md` (execuções, aprovação, limites)
- `docs/seguranca.md` (modo local e login)
