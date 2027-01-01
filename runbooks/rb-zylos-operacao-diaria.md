# Runbook — Operação Diária do Zylos-Next

**Data:** 2026-12-15 · **Escopo:** UMA pessoa que não programa, PC Windows, gateway local em `127.0.0.1:3000`. Não há equipe, plantão, Kubernetes, Slack, PagerDuty, Grafana, staging ou nuvem — nada disso existe no zylos e não faz parte deste documento.

## Visão Geral

Este runbook descreve o que fazer todos os dias (e quando algo dá errado) para manter o zylos-Next rodando no seu PC. O sistema é composto por:

- **`apps/zylos-gateway`** — o servidor local (`zylos-gateway`), que atende o cockpit e a CLI em `127.0.0.1:3000` e expõe as rotas `/api/v1/...`.
- **`apps/zylos-daemon`** — serviço que mantém o gateway vivo: sobe o binário, monitora `GET /api/v1/health` em intervalo, reinicia quando cai, limita reinícios por janela e pede encerramento limpo (`POST /api/v1/sistema/encerrar`).
- **`apps/zylos-cli`** — a linha de comando `zylos` (administração via API do gateway).
- **`apps/zylos-cockpit`** — o painel web (Leptos/WASM), servido pelo próprio gateway.
- **`crates/zylos-sentinel`** — scanner de saúde (AIOps): detectores puras, assinaturas normalizadas, log JSONL append-only, limite de 5 incidentes por hora por assinatura, regras de alerta em YAML (`src/alert_rules.rs`) e remediação com aprovação humana (`src/remediation.rs`).
- **`crates/zylos-approval`** e **`apps/zylos-gateway/src/approvals_api.rs`** — a caixa única de aprovações (HITL) que você decide no cockpit.
- **`apps/zylos-gateway/src/backup.rs`** — backup e restauração da pasta de dados.

## Nível Senior

**Decisões de arquitetura relevantes para a operação:**

| Tema | Decisão | Alternativa descartada |
|---|---|---|
| Saúde | Daemon só supervisiona e monitora `/api/v1/health`; não reimplementa nada | Daemon duplicando lógica do gateway (descartado) |
| Incidentes | Sentinel gera assinatura normalizada por causa-raiz, com rate limit por assinatura | Alertar a cada falha (tempestade de alertas) |
| Remediação | Modo padrão é **DryRun**: nada executa sozinho; ações destrutivas (`restart`, `scale`) sempre exigem aprovação humana, mesmo em modo `auto` | Auto-remediação sem freio |
| Backup | `.zip` com bancos copiados por `VACUUM INTO` + manifesto com `user_version` de cada banco; restaura só com o gateway parado | Backup a quente de arquivos SQLite soltos |
| Autenticação | Sem `ZYLOS_AUTH_SECRET`, rotas comuns ficam abertas só no modo local; decisões humanas só aceitam quem conecta pelo loopback (127.0.0.1/::1) | Expor a porta na rede |

**Trade-offs:** a remediação do Sentinel só sai do DryRun se a variável `SENTINEL_REMEDIATION_MODE` estiver definida (`dry_run` | `require_approval` | `auto`); valor ausente ou inválido volta para `dry_run` (fail-safe, em `crates/zylos-sentinel/src/remediation.rs`). O custo em dinheiro da Frota só aparece com a tabela de preços do operador (`ZYLOS_PRECOS_FILE`) — sem ela, `cost_usd` é `null`, não 0.

## Nível Pleno

**Comandos de build e teste** (quando você atualizar o código com ajuda do agente):

| O que | Comando | Esperado |
|---|---|---|
| Compilar tudo | `cargo build` | sem erro |
| Testes de um crate | `cargo test -p zylos-sentinel` | testes verdes |
| Índice de docs | `cargo xtask indice` | índice regenerado |
| Checagem de links | `cargo xtask links` | sem link quebrado |

**Variáveis de ambiente úteis (todas existem no código):**

| Variável | Para quê |
|---|---|
| `ZYLOS_GATEWAY_URL` | Endereço que a CLI usa para achar o gateway |
| `ZYLOS_AUTH_SECRET` | Liga login obrigatório (≥ 32 bytes) nas rotas `/api/v1` |
| `ZYLOS_APROVACAO_LOCAL` | `0` fecha decisões de aprovação pelo loopback no modo local |
| `SENTINEL_REMEDIATION_MODE` | Modo da remediação do Sentinel (`dry_run`/`require_approval`/`auto`) |
| `ZYLOS_ANALYTICS_DB`, `ZYLOS_ANALYTICS_RETENTION_DAYS` | Banco e retenção do analytics (padrão 90 dias) |
| `ZYLOS_PRECOS_FILE` | Tabela de preços para o custo em US$ |
| `ZYLOS_EVENT_BUS_CAPACITY` | Capacidade do barramento de eventos |
| `ZYLOS_COTA_CUSTO_DIARIO_USD` | Teto diário de custo por tenant |

**Checklist diário:**

1. Gateway de pé: conferir `GET /api/v1/health` (rota detalhada: `GET /health/detalhada`). Se vier `ok` ou um corpo de status, está bom; se a rota não responder, veja o Nível Júnior.
2. O que os bots fizeram: `GET /api/v1/fleet/metrics` → perguntas, falhas, taxa de sucesso e latência por bot.
3. Aprovações pendentes: abrir o cockpit e a caixa de aprovações (`GET /api/v1/aprovacoes?estado=pendente`) e decidir o que está esperando você.
4. Remediações propostas pelo Sentinel: `GET /api/v1/sentinel/remediations` no cockpit; aprovar ou recusar cada uma (`POST /api/v1/sentinel/remediations/:id/approve` / `POST /api/v1/sentinel/remediations/:id/reject`).
5. Backup do dia: `zylos-gateway dados backup` → `.zip` em `<pasta>/backups/zylos-<AAAAMMDD-HHMMSS>.zip`. Guarde o `.zip` e a senha do cofre com cuidado: o backup leva o `cofre.senha`. Ele leva também os bots, mesmo quando ficam fora da pasta de dados, como no app.

**Problemas comuns:**

| Sintoma | Provável causa | O que fazer |
|---|---|---|
| `/api/v1/health` não responde | Gateway caiu | O daemon reinicia sozinho; se persistir, feche os processos `zylos-gateway` e rode `zylos-gateway` de novo (ver Passo 1) |
| Bot com estado `error` no cockpit | Provedor, chave ou rede | Veja o detalhe no painel de bots; confira a chave do provedor |
| Execução parada | Aprovação pendente ou pergunta ao humano | Decida em `/api/v1/aprovacoes` ou responda em `POST /api/v1/execucoes/:id/responder` |
| Remediação não executa | Modo `dry_run` (padrão) | É o comportamento seguro; mude `SENTINEL_REMEDIATION_MODE` só se souber o que faz |

## Nível Júnior

Passo a passo do dia, em ordem. Cada passo diz o que fazer, o comando exato e o que se espera ver.

**Passo 1 — Ligar o sistema.**
Entrada: PC ligado. Ação: inicie o `zylos-gateway` (pelo atalho/terminal que você usa; o binário fica no projeto) e o daemon `zylos-daemon` passa a vigiar automaticamente a rota `GET /api/v1/health`, reiniciando o gateway se ele cair. **Não existe ainda** um script de start/stop para Windows: os scripts `scripts/zylos-start.sh` e `scripts/zylos-stop.sh` são de ambiente Unix (WSL/Git Bash) e `scripts/e2e-servico-windows.ps1` é teste E2E, não rotina. Saída esperada: o terminal do gateway mostra o servidor ouvindo em `127.0.0.1:3000`.

**Passo 2 — Conferir a saúde.**
Entrada: gateway de pé. Ação: abra `http://127.0.0.1:3000/api/v1/health` no navegador (ou `curl http://127.0.0.1:3000/api/v1/health`). Saída esperada: a rota responde sem erro de conexão; para o estado detalhado dos subsistemas, use `http://127.0.0.1:3000/health/detalhada`. Se a rota não responder, espere alguns segundos (o daemon reinicia sozinho) e tente de novo.

**Passo 3 — Abrir o cockpit.**
Entrada: navegador. Ação: abra o cockpit servido pelo gateway (mesma porta, `127.0.0.1:3000`). Saída esperada: o painel carrega e mostra bots, execuções e aprovações.

**Passo 4 — Ver o que os bots fizeram.**
Entrada: cockpit aberto. Ação: veja a Frota em `GET /api/v1/fleet/metrics` (o cockpit já mostra isso). Saída esperada: perguntas, falhas, taxa de sucesso e latência por bot. `cost_usd` só aparece com `ZYLOS_PRECOS_FILE` configurado; sem ele é `null` e está tudo bem.

**Passo 5 — Decidir as aprovações pendentes.**
Entrada: há pedidos na caixa. Ação: no cockpit, abra a caixa de aprovações (`GET /api/v1/aprovacoes?estado=pendente`) e decida cada uma em `POST /api/v1/aprovacoes/:id/decidir` com `decisao: aprovar` ou `negar`. Se vários pedidos forem iguais, use `GET /api/v1/aprovacoes/grupos` e decida o grupo de uma vez em `POST /api/v1/aprovacoes/grupos/:hash/decidir`. Saída esperada: as execuções paradas continuam sozinhas.

**Passo 6 — Olhar o Sentinel.**
Entrada: cockpit aberto. Ação: veja métricas em `GET /api/v1/sentinel/metrics` e propostas em `GET /api/v1/sentinel/remediations`. Aprovar: `POST /api/v1/sentinel/remediations/:id/approve`; recusar: `POST /api/v1/sentinel/remediations/:id/reject`. Saída esperada: nenhuma proposta velha sem decisão (elas expiram após o TTL do gate).

**Passo 7 — Fazer o backup do dia.**
Entrada: gateway pode estar rodando (o backup usa `VACUUM INTO`, que funciona com o gateway de pé). Ação: `zylos-gateway dados backup`. Saída esperada: um `.zip` em `<pasta>/backups/zylos-<AAAAMMDD-HHMMSS>.zip`, com `manifesto.json` dentro.

**Passo 8 — Desligar o sistema (se for o caso).**
Entrada: fim do dia. Ação: **não existe ainda** um comando de desligar documentado para Windows; o encerramento limpo é feito pelo daemon com `POST /api/v1/sistema/encerrar`. Se o daemon estiver rodando, parar o daemon encerra o gateway de forma limpa; se não, feche o processo `zylos-gateway` pelo Gerenciador de Tarefas. Saída esperada: o terminal do gateway encerra sem erro.

**Gate (decisão) — restaurar um backup?**
Só restaure com o **gateway parado**. Comando: `zylos-gateway dados restaurar <arquivo.zip>`. O que acontece: o sistema confere o `manifesto.json`, recusa backup de versão mais nova do zylos, guarda a pasta atual em `<pasta>.antes-<data>` e só então extrai. Se algo der errado, a pasta antiga está ao lado para voltar.

**Quando pedir ajuda ao agente:** se um passo falhar e você não entender o motivo, copie a mensagem de erro para o cockpit e peça ao agente que investigue — ele pode ler os rastros em `GET /api/v1/execucoes/:id/rastro` e os eventos em `GET /api/v1/execucoes/:id/eventos`. Não mexa em banco SQLite à mão: não existe ainda um comando oficial para edição direta dos bancos, e a regra do projeto é que correções passem pelo zylos.

**O que NÃO existe ainda (não invente):**
- Comando único "instalar serviço do Windows" para o daemon.
- Script de start/stop para Windows (os `.sh` existem só para ambiente Unix).
- Página de `/gateway/ready` ou `/gateway/drain` (as rotas de saúde reais são `/api/v1/health` e `/health/detalhada`).
- Notificação por Slack/PagerDuty — fora do escopo do zylos.

## Referências Cruzadas

- Código: `apps/zylos-gateway` (rotas e backup em `src/backup.rs`), `apps/zylos-daemon` (supervisão), `apps/zylos-cli` (subcomandos), `apps/zylos-cockpit` (painel).
- Sentinel: `crates/zylos-sentinel` (`src/lib.rs`, `src/metrics.rs`, `src/alert_rules.rs`, `src/remediation.rs`).
- Aprovações: `crates/zylos-approval` e `apps/zylos-gateway/src/approvals_api.rs`.
- Migrações dos bancos: `crates/zylos-migracoes`.
- Documentos e deriva: `crates/zylos-documentos` (índice do manifesto em `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`).
- Playbook pai: não existe ainda um `playbooks/pop-*.md` dedicado à operação diária nos fatos do código — quando existir, ligue aqui.
- Workflow SOAR correspondente: `apps/zylos-gateway` expõe `GET /api/v1/soar/playbooks` e `GET /api/v1/soar/execucoes`; ainda não há um YAML de SOAR publicado para a rotina diária.
- Índice de runbooks: `runbooks/README.md` (atualizar na mesma sessão em que este arquivo for criado, conforme a skill `runbook-builder`).

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](rb-zylos-evolucao.md)
