---
name: soar-orchestration
description: "Design SOAR workflows, event schemas and rules."
version: 1.0.0
author: Victor M. Costa, Hermes Agent
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
platforms: [linux, macos, windows]
metadata:
  zylos:
    tags: [soar, security, orchestration, automation, zylos-next]
    related_skills: [runbook-builder, playbook-author, sop-author, pop-author, aiops-observability]
---

# SOAR Orchestration Skill

## Overview
Projeta e implementa componentes do SOAR Zylos: event intake, auto-triage, playbook orchestrator, runbook executor e audit trail. Segue arquitetura definida em `docs/soar/SOAR_ARCHITECTURE.md`.

## When to Use
- Criar/modificar workflow SOAR (WF-001, WF-002, WF-003)
- Definir schema de evento de segurança
- Implementar regra de auto-triage
- Configurar integração entre playbook YAML e runbook executável
- Auditar cadeia de custódia ou evidence store

Don't use for: escrever runbook/playbook/SOP/POP (use skills específicas: `runbook-builder`, `playbook-author`, `sop-author`, `pop-author`), configurar dashboard (use aiops-observability).

## Prerequisites
- `docs/soar/SOAR_ARCHITECTURE.md` lido e compreendido
- `docs/soar/runbook-schema.yaml` disponível
- Runbooks YAML criados em `docs/soar/runbooks/`

## Procedure
1. **Event schema:** seguir `ZylosSecurityEvent` struct; normalizar todas as fontes.
2. **Auto-triage:** regras determinísticas (sem LLM); severidade × categoria → ação.
3. **Playbook YAML:** máquina de estados com states/next/conditions; approval gates para ações críticas.
4. **Runbook executor:** implementar `SoarRunnable` trait; validate_preconditions + execute + rollback.
5. **Audit trail:** append-only + HMAC-SHA256; timestamp UTC ms; hash estado anterior/posterior.
6. **Kill switch:** `zylos soar halt` paralisa automação em <2s.

## Pitfalls
- LLM em auto-triage = não determinístico; usar só para enriquecimento
- Playbook sem approval gate em ação destrutiva = risco inaceitável
- Audit trail sem assinatura = inadmissível legalmente
- Rate limiting ausente = loop infinito de automação
- Secrets em texto plano no YAML = vulnerabilidade crítica
- Trigger expressions must use serde-serialized field values (e.g. `snake_case`), not Rust enum variant names — `event.category == "breach"` matches but `"Breach"` silently fails because `#[serde(rename_all = "snake_case")]` controls the wire format.
- Implement `std::fmt::Display` on any enum passed to `IncidentContext` or used in trigger evaluation — `to_string()` requires it and the compiler error only surfaces at the call site, not the definition.
- Use `BoxFuture<'a, Result<T>>` return types on async trait methods to keep `SoarRunnable` dyn-compatible — bare `async fn` in traits is not object-safe and prevents `Box<dyn SoarRunnable>` registry storage.
- Test structs constructing `ZylosSecurityEvent` directly must use `received_at`, not `timestamp` — the field was renamed and direct struct construction bypasses the `new()` constructor that would catch it.
- Bind temporary values to named `let` variables before passing mutable references to constructors — Rust drops temporaries at the end of the statement, causing E0716 when the borrow outlives the expression.
- Check return types before chaining `.unwrap()` on method calls — void-returning methods (like `register_playbook`) cause E0599; only chain on `Result` or `Option`.
- Add `tower = { version = "0.5", features = ["util"] }` to `[dev-dependencies]` when using axum's `Router::oneshot()` in tests — the `ServiceExt` trait providing `oneshot` lives in tower, not axum, and is not re-exported.
- Orchestrator holding `Arc<RwLock<State>>` cannot pass `&mut state.audit_trail` through a read lock — use a local `AuditTrail` instance per execution or redesign with interior mutability (`Mutex<AuditTrail>` inside the shared state).

## No zylos
- **Onde o resultado mora:** `docs/soar/` e `playbooks/soar/`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler soar-orchestration` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Verification
Eventos normalizados em <500ms; triagem >95% precisa [regra]; audit trail 100% assinado; kill switch <2s; dry-run passa.
