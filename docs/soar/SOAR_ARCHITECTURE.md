# SOAR Zylos — Arquitetura de Orquestração, Automação e Resposta

**Versão:** 2.1
**Data:** 15 de dezembro de 2026
**Escopo:** o que o SOAR do zylos-next faz hoje, no código, no PC de uma pessoa que não programa
**Documento-fonte:** este arquivo (`docs/soar/SOAR_ARCHITECTURE.md`)

---

## 1. Visão Geral

O zylos-next é um sistema de agentes de IA em Rust que roda no seu PC: o gateway local em `127.0.0.1:3000`, o daemon que mantém o gateway vivo, a CLI `zylos-cli`, o cockpit web e o app Android. O SOAR é a parte do zylos que cuida de segurança do dia a dia sozinho: ele recebe eventos, guarda os modelos e playbooks, e pode executar remediações — sempre com você no controle das ações de risco.

O fluxo é simples: uma **origem** manda um evento → o gateway guarda o evento → um **playbook** diz o que fazer → quando a ação é sensível, uma **aprovação** chega até você (cockpit, desktop, CLI ou Telegram) antes de executar.

## 2. Componentes (caminhos reais no código)

- `crates/zylos-sentinel` — o scanner de saúde (AIOps). Detectores são funções puras; métricas canônicas em `crates/zylos-sentinel/src/metrics.rs` (`cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent`, `queue_depth`); regras de alerta em YAML em `crates/zylos-sentinel/src/alert_rules.rs`; remediação em `crates/zylos-sentinel/src/remediation.rs`. Log append-only em JSONL (`sentinel.jsonl`), com limite de incidentes por assinatura (padrão: 5 por hora) e sanitização de dados sensíveis (`sanitize_for_output`, `privacy_hash`).
- `arquivo/modulos/zylos-live-comm/soar_bridge.rs` — a ponte entre o barramento de eventos (`EventBus`) e o SOAR. O mesmo barramento publica eventos de aprovação (`approvals.requested`, `approvals.resolved`) que o cockpit e o desktop acompanham.
- `crates/zylos-panel` — painel adversarial determinístico: votação de juízes com filtro de auto-julgamento, detector de falso-sucesso, guardrail e `aggregate_votes` (uma refutação aterrada derruba a maioria).
- `crates/zylos-approval` — os pedidos de aprovação (HITL). Um único tipo e um único store; cada pedido tem prazo (`expires_at`) e decisão.
- `apps/zylos-gateway` — as rotas SOAR (seção 4 abaixo).
- `apps/zylos-cli` — o subcomando `zylos soar` (seção 5 abaixo).

Variável de configuração: `ZYLOS_SOAR_DIR` define a pasta dos dados do SOAR.

## 3. Eventos de segurança

Os eventos de segurança ficam no gateway e podem ser consultados por `GET /soar/events` (lista) e `GET /soar/events/:id` (detalhe de um evento). A forma de registrar um evento novo pelo HTTP não está exposta numa rota confirmada: o que existe no código é a ação `SubmitEvent` do subcomando `zylos soar` (com um `event_path`), que submete um evento a partir de um arquivo. Use-a para criar eventos; confira o caminho exato com `zylos soar -h`.

O `EventBus` do `zylos-live-comm` distribui os eventos para os inscritos (cockpit, desktop, app), com estratégias de contrapressão, replay, filtro por tópico e letras mortas (DLQ) quando um inscrito não acompanha.

O `zylos-sentinel` roda os detectores num ciclo periódico (`scan_interval_secs`, padrão 120 s) e escreve tudo em `sentinel.jsonl`. Falhas repetidas do mesmo tipo viram a mesma assinatura de incidente (`IncidentSignature`) e são limitadas, para não virar tempestade de alertas.

## 4. Rotas do gateway

- `GET /soar/events` — lista os eventos registrados.
- `GET /soar/events/:id` — detalhe de um evento.
- `GET /soar/playbooks` — lista os playbooks disponíveis.
- `GET /soar/execucoes` — lista as execuções SOAR.
- `GET /soar/modelos` — lista os modelos disponíveis para o SOAR.
- `POST /soar/modelos/:id/instalar` — instala um modelo.
- `GET /soar/origens` — lista as origens de eventos aceitas.
- `DELETE /soar/origens/:origem` — remove uma origem.

Remediações do Sentinel: as rotas confirmadas nos fatos são `GET /sentinel/remediations`, `POST /sentinel/remediations/:id/approve`, `POST /sentinel/remediations/:id/reject` e `POST /api/v1/sentinel/remediations/:id/approve` (esta última com o prefixo `/api/v1`). Não assuma equivalência entre os dois grupos: só a rota de aprovar existe nos dois formatos.

Uma remediação só executa sozinha se a regra YAML permitir (`gated: false` e dentro do limite `max_auto_executions`); caso contrário, espera sua aprovação.

## 5. Como você usa no dia a dia (CLI)

O subcomando `zylos soar` reúne as operações. Entre as variantes existentes na CLI estão `List` (listar), `ListPlaybooks` (listar os playbooks), `Submit` (submeter com um `spec_path`) e `SubmitEvent` (submeter um evento de um `event_path`). Para ver as opções exatas da sua versão, rode:

zylos soar -h

O que se espera ver: a ajuda do subcomando, listando as ações disponíveis. As outras operações (aprovar, rejeitar, ver histórico de execuções) hoje são feitas pelas rotas do gateway via cockpit — não existe ainda um subcomando da CLI para cada uma delas.

Para as decisões que chegam até você, use o cockpit (lista de aprovações) ou, no terminal, `zylos aprovacoes` (`Chave` para cadastrar sua chave local e `Assinar <id>` para aprovar com assinatura Ed25519; o gateway confere com `ZYLOS_APROVACAO_CHAVES` e, se `ZYLOS_APROVACAO_ASSINADA=1`, exige a assinatura).

## 6. Regras de alerta (YAML)

Uma regra do `zylos-sentinel` tem este formato (campos vindos de `crates/zylos-sentinel/src/alert_rules.rs`):

  name: high-error-rate
  description: "Taxa de erro acima do limite"
  metric: error_rate_percent
  operator: ">"
  threshold: 1.0
  window_minutes: 5
  severity: SEV-2
  cooldown_minutes: 15
  remediation:
    action: none
    gated: true

O motor carrega as regras de um arquivo YAML (`load_from_file`), avalia contra as métricas do snapshot e respeita o tempo de espera (`cooldown_minutes`) antes de disparar a mesma regra de novo. Severidades possíveis vêm do enum `AlertSeverity`, e cada severidade tem um tempo de resposta esperado.

## 7. O que NÃO existe ainda

Para não inventar: não existe ainda comando `zylos soar halt` (kill switch) na CLI; não existe integração com Prometheus, Grafana, SIEM externo ou EDR; não existe armazenamento em nuvem do log de auditoria; não existe editor visual de playbooks no cockpit; e não existe um campo de assinatura HMAC no evento SOAR (a assinatura criptográfica existente hoje é a das decisões de aprovação, no `zylos-approval`/`zylos-assinatura`).

## 8. Verificação

Como saber que está funcionando:

1. `zylos soar -h` mostra as ações do subcomando, incluindo `List`, `ListPlaybooks`, `Submit` e `SubmitEvent`.
2. `GET /soar/playbooks` responde com a lista de playbooks (pode ser vazia no primeiro uso).
3. Um evento criado com `zylos soar SubmitEvent` aparece em `GET /soar/events`, e o detalhe de cada um está em `GET /soar/events/:id`.
4. O arquivo `sentinel.jsonl` na pasta de saída do Sentinel cresce a cada ciclo de varredura, com entradas `scan_complete` e, quando algo falha, `incident`.
5. Remediações com `gated: true` aparecem em `GET /sentinel/remediations` aguardando decisão, e só executam depois de `POST /sentinel/remediations/:id/approve`.

## 9. Documentos relacionados

- Índice geral dos documentos: `docs/INDICE.md` (atualizado por `cargo xtask indice`, checado por `cargo xtask links`).
- Conceitos e manifesto: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.
- Runbooks: o formato `.runbook.yaml` e seus campos obrigatórios estão definidos em `crates/zylos-documentos/src/runbook.rs`; os runbooks do repositório ficam ao lado dos documentos que descrevem.

## Ver também

- [Playbook: Estratégia de Resolução de Conflitos Multi-Agente](../../playbooks/conflict-resolution.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](../../playbooks/soar-guardrail-enforcement.md)
