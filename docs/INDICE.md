# Índice da documentação do zylos-next

Gerado por `cargo xtask indice` a partir de todos os `.md` do repositório. Não edite à mão: rode o comando de novo depois de criar, mover ou renomear um documento. A checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask` no CI) falha quando um link relativo aponta para um arquivo que não existe.

975 documentos. Por onde começar: [README](../README.md), [PRD](../PRD.md), [Arquitetura](../ARCHITECTURE.md), [Plano em vigor](PLANO-100.md), [Trackrecord](TRACKRECORD.md) e o [manifesto](CONCEITOS-DESENVOLVIMENTO-IA.md).

## Famílias do manifesto

Os documentos do [manifesto](CONCEITOS-DESENVOLVIMENTO-IA.md) em 5 famílias (crate `zylos-documentos`, também em `GET /api/v1/manifesto/documentos`). Operacionais e memória do projeto o zylos corrige sozinho depois do portão; contratos, plano e prova e o manifesto só com aprovação. Os runbooks YAML do SOAR e os playbooks SOAR em JSON entram nas contas.

| Família | Documentos | Tipos |
|---|---|---|
| Operacionais | 203 | runbook 79, runbook YAML 19, playbook 37, playbook SOAR (fluxo) 3, SOP 2, POP 39, POT 7, SOAR 17 |
| Memória do projeto | 36 | tarefas 1, decisões (ADR) 5, memória 2, changelog 1, handoff 27 |
| Contratos | 13 | PRD 1, arquitetura 2, design system 2, jornada (APP_FLOW) 1, segurança 2, spec 4, estrutura 1 |
| Plano e prova | 69 | plano 8, trackrecord 8, testes 1, avaliação 7, benchmark 8, auditoria 37 |
| Manifesto | 35 | manifesto 1, regras do agente 2, skill 32 |
| Referência (fora das famílias) | 641 | guias, README de pacote, pesquisa, histórico |

Obrigatórios da camada 5: todos presentes.

## Seções

- [Manifesto e regras do agente](#manifesto-e-regras-do-agente) (5)
- [Produto: o quê e por quê](#produto-o-quê-e-por-quê) (12)
- [Arquitetura, estrutura e design](#arquitetura-estrutura-e-design) (10)
- [Segurança e contratos](#segurança-e-contratos) (6)
- [Testes, avaliação e benchmarks](#testes-avaliação-e-benchmarks) (13)
- [Planos, tarefas, memória e trackrecord](#planos-tarefas-memória-e-trackrecord) (18)
- [Handoffs e auditorias](#handoffs-e-auditorias) (80)
- [Operação: runbooks](#operação-runbooks) (85)
- [Operação: playbooks e SOPs](#operação-playbooks-e-sops) (40)
- [Operação: POPs e POTs](#operação-pops-e-pots) (41)
- [Operação: SOAR](#operação-soar) (15)
- [Guias por tema](#guias-por-tema) (35)
- [Skills documentais](#skills-documentais) (32)
- [Crates, apps e exemplos](#crates-apps-e-exemplos) (105)
- [Pesquisa de concorrentes](#pesquisa-de-concorrentes) (377)
- [Cockpit v2 (redesenho)](#cockpit-v2-redesenho) (30)
- [Histórico (arquivado)](#histórico-arquivado) (52)
- [Outros documentos](#outros-documentos) (19)

## Manifesto e regras do agente

Como a IA e as pessoas trabalham neste projeto. Leia antes de qualquer mudança.

- [Regras do Agente — Zylos-Next v6.0](../AGENTS.md) · `AGENTS.md`
- [RULES.md — Zylos-Next Project Conventions & Boundaries](../RULES.md) · `RULES.md`
- [🧬 Conceitos de Desenvolvimento com IA — Manifesto Operacional (v3.1)](CONCEITOS-DESENVOLVIMENTO-IA.md) · `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
- [Contributing to Zylos-Next](CONTRIBUTING.md) · `docs/CONTRIBUTING.md`
- [Development Guide — Zylos-Next v6.0](DEVELOPMENT.md) · `docs/DEVELOPMENT.md`

## Produto: o quê e por quê

Visão, usuários, jornada e guias de uso.

- [APP_FLOW — Zylos-Next (cockpit web + app desktop)](../APP_FLOW.md) · `APP_FLOW.md`
- [Changelog](../CHANGELOG.md) · `CHANGELOG.md`
- [Product Requirements Document — Zylos-Next](../PRD.md) · `PRD.md`
- [Zylos-Next](../README.md) · `README.md`
- [FAQ — Zylos-Next](FAQ.md) · `docs/FAQ.md`
- [Migration Guide: Hermes v1 → Zylos-Next v6.0](MIGRATION.md) · `docs/MIGRATION.md`
- [Onboarding de Desenvolvedores — Setup Local + First PR](ONBOARDING_DEVS.md) · `docs/ONBOARDING_DEVS.md`
- [Onboarding de Operadores — Cockpit Zylos (Jornada de 4 Semanas)](ONBOARDING_OPERATORS.md) · `docs/ONBOARDING_OPERATORS.md`
- [Zylos-Next](README.md) · `docs/README.md`
- [Vídeo Tutorial (5 min): Workflows Principais do Cockpit Zylos](TUTORIAL_VIDEO.md) · `docs/TUTORIAL_VIDEO.md`
- [Guia do Usuário — Cockpit Zylos](USER_GUIDE.md) · `docs/USER_GUIDE.md`
- [Primeiro agente em 5 minutos](primeiro-agente.md) · `docs/primeiro-agente.md`

## Arquitetura, estrutura e design

Como os sistemas se conectam, decisões (ADR) e contrato visual.

- [Architecture — Zylos-Next](../ARCHITECTURE.md) · `ARCHITECTURE.md`
- [Architecture Decision Records — Zylos-Next v6.0](../DECISIONS.md) · `DECISIONS.md`
- [DESIGN_SYSTEM — Zylos-Next (cockpit Leptos, também usado dentro do app desktop)](../DESIGN_SYSTEM.md) · `DESIGN_SYSTEM.md`
- [Estrutura do Projeto — Zylos-Next](../PROJECT_STRUCTURE.md) · `PROJECT_STRUCTURE.md`
- [ADR-013: Backend de Storage do Analytics (SQLite vs DuckDB vs TimescaleDB)](ADR-013-analytics-storage.md) · `docs/ADR-013-analytics-storage.md`
- [ADR-014: `zylos-approval` é a implementação canônica de aprovação humana](ADR-014-aprovacao-canonica.md) · `docs/ADR-014-aprovacao-canonica.md`
- [Zylos-Next Architecture](ARCHITECTURE.md) · `docs/ARCHITECTURE.md`
- [DECISIONS — Fase 11 Unificada (A→B→C→D)](DECISIONS_FASE11.md) · `docs/DECISIONS_FASE11.md`
- [Decisões Arquiteturais — Fase 9 (Cockpit v2)](DECISIONS_FASE9.md) · `docs/DECISIONS_FASE9.md`
- [Zylos Cockpit Design System](DESIGN_SYSTEM.md) · `docs/DESIGN_SYSTEM.md`

## Segurança e contratos

Regras de segurança camada zero e contratos tipados das specs.

- [Segurança Camada Zero — Zylos-Next](../SECURITY.md) · `SECURITY.md`
- [Guia de segurança para operadores](seguranca.md) · `docs/seguranca.md`
- [Communication Contract — Zylos-Next v6.0 (Task 0.1.5)](../specs/COMMUNICATION-CONTRACT.md) · `specs/COMMUNICATION-CONTRACT.md`
- [Typed Contract — Zylos-Next v6.0](../specs/DESIGN.md) · `specs/DESIGN.md`
- [Goal Contract — Zylos-Next v6.0](../specs/GOAL-CONTRACT.md) · `specs/GOAL-CONTRACT.md`
- [Security Model — Zylos-Next v6.0 (Task 0.1.6)](../specs/SECURITY-MODEL.md) · `specs/SECURITY-MODEL.md`

## Testes, avaliação e benchmarks

Checklist de testes, métricas de agentes e resultados medidos.

- [EVALUATION — Zylos-Next](../EVALUATION.md) · `EVALUATION.md`
- [TESTING — Zylos-Next](../TESTING.md) · `TESTING.md`
- [Zylos-Next Benchmarks](BENCHMARKS.md) · `docs/BENCHMARKS.md`
- [Benchmark Release Profiles — ADR-011](BENCHMARK_RELEASE_PROFILES.md) · `docs/BENCHMARK_RELEASE_PROFILES.md`
- [Benchmarks](benchmarks/README.md) · `docs/benchmarks/README.md`
- [Bugs semeados (F25.1l)](benchmarks/bugs-semeados/README.md) · `docs/benchmarks/bugs-semeados/README.md`
- [Plano do teste duro de compactação (F57.7)](benchmarks/compactacao-dura/PLANO.md) · `docs/benchmarks/compactacao-dura/PLANO.md`
- [Nota de economia com travas (F57.12)](benchmarks/nota-economia.md) · `docs/benchmarks/nota-economia.md`
- [36.8 — paralelo × sequencial (20 skills sintéticas)](benchmarks/zylos-evolucao/modos.md) · `docs/benchmarks/zylos-evolucao/modos.md`
- [Benchmark Template — Zylos-Next](../evals/benchmarks/TEMPLATE.md) · `evals/benchmarks/TEMPLATE.md`
- [LLM-as-Judge Template — Zylos-Next](../evals/judges/TEMPLATE.md) · `evals/judges/TEMPLATE.md`
- [Dataset do otimizador de prompt (F25.1e)](../evals/otimizador/README.md) · `evals/otimizador/README.md`
- [Avaliação da busca (F22.6)](../evals/rag/RESULTADO.md) · `evals/rag/RESULTADO.md`

## Planos, tarefas, memória e trackrecord

O plano em vigor (fases F1 a F32), o board de tarefas e o histórico de entregas.

- [Memory — Zylos-Next v6.0](../MEMORY.md) · `MEMORY.md`
- [Task Board — Zylos-Next](../TASKS.md) · `TASKS.md`
- [Compliance Documental — Fase 9 (Cockpit v2)](DOCUMENT_COMPLIANCE_FASE9.md) · `docs/DOCUMENT_COMPLIANCE_FASE9.md`
- [Zylos-Gateway Competitive Gap Implementation Plan](IMPLEMENTATION_PLAN.md) · `docs/IMPLEMENTATION_PLAN.md`
- [Plano de Implementação Detalhado — Zylos Cockpit v2](IMPLEMENTATION_PLAN_DETAILED.md) · `docs/IMPLEMENTATION_PLAN_DETAILED.md`
- [Plano de Implementação — Fase 10 (Evolução do Cockpit v2)](IMPLEMENTATION_PLAN_FASE10.md) · `docs/IMPLEMENTATION_PLAN_FASE10.md`
- [Mega-Plano de Implementação — Fase 11 Unificada (A→B→C→D)](IMPLEMENTATION_PLAN_FASE11_MEGA.md) · `docs/IMPLEMENTATION_PLAN_FASE11_MEGA.md`
- [Module Documentation Status Tracker — Zylos-Next](MODULE_DOCUMENTATION_STATUS.md) · `docs/MODULE_DOCUMENTATION_STATUS.md`
- [Plano para o zylos-next ficar 100%: governança completa, app desktop de verdade e superioridade sobre os concorrentes](PLANO-100.md) · `docs/PLANO-100.md`
- [Plano de implementação do zylos-next: do esqueleto ao agente que trabalha sozinho](PLANO.md) · `docs/PLANO.md`
- [Plano Detalhado de Correção de Gaps — Zylos-Next v6](PLANO_CORRECAO_GAPS_FINAL.md) · `docs/PLANO_CORRECAO_GAPS_FINAL.md`
- [Zylos-Next Retrospective (50 Weeks)](RETROSPECTIVE.md) · `docs/RETROSPECTIVE.md`
- [Zylos-Next Roadmap v2.0 (Next 12 Months)](ROADMAP-v2.md) · `docs/ROADMAP-v2.md`
- [TRACKRECORD — Plano zylos 100% (F13 a F52)](TRACKRECORD.md) · `docs/TRACKRECORD.md`
- [Track Record — Fase 10 (Evolução do Cockpit v2)](TRACKRECORD_FASE10.md) · `docs/TRACKRECORD_FASE10.md`
- [TRACKRECORD_FASE11.md](TRACKRECORD_FASE11.md) · `docs/TRACKRECORD_FASE11.md`
- [Track Record — Fase 9 (Cockpit v2)](TRACKRECORD_FASE9.md) · `docs/TRACKRECORD_FASE9.md`
- [Estado do zylos](estado.md) · `docs/estado.md`

## Handoffs e auditorias

Handoff de cada fase e as auditorias (juiz diferente do gerador).

- [Auditoria Adversarial — Zylos Cockpit v2 (Fases 1–4)](audits/fase9-audit-adversarial.md) · `docs/audits/fase9-audit-adversarial.md`
- [HANDOFF_3: Skills Registry & Eval Engine](handoffs/HANDOFF_3.md) · `docs/handoffs/HANDOFF_3.md`
- [HANDOFF_4: Daemon Lifecycle & Sandbox Isolation](handoffs/HANDOFF_4.md) · `docs/handoffs/HANDOFF_4.md`
- [HANDOFF_5: Live Communication & Cockpit Frontend](handoffs/HANDOFF_5.md) · `docs/handoffs/HANDOFF_5.md`
- [Handoff: Fase 6 → Fase 7B (Live Communication → CORTEX Patterns)](handoffs/HANDOFF_6.md) · `docs/handoffs/HANDOFF_6.md`
- [Handoff: Fase 7B → Fase 7C (CORTEX Patterns → External Patterns)](handoffs/HANDOFF_7.md) · `docs/handoffs/HANDOFF_7.md`
- [HANDOFF F13 — Fundação contínua](handoffs/HANDOFF_F13.md) · `docs/handoffs/HANDOFF_F13.md`
- [HANDOFF F14 — Governança no laço do agente](handoffs/HANDOFF_F14.md) · `docs/handoffs/HANDOFF_F14.md`
- [HANDOFF F15 — Aprovação única](handoffs/HANDOFF_F15.md) · `docs/handoffs/HANDOFF_F15.md`
- [HANDOFF F16 — Identidade e isolamento por tenant](handoffs/HANDOFF_F16.md) · `docs/handoffs/HANDOFF_F16.md`
- [HANDOFF F17 — Executar código sem Docker](handoffs/HANDOFF_F17.md) · `docs/handoffs/HANDOFF_F17.md`
- [HANDOFF F18 — Estado persistente e gateway servindo o cockpit](handoffs/HANDOFF_F18.md) · `docs/handoffs/HANDOFF_F18.md`
- [HANDOFF F19 — App desktop completo](handoffs/HANDOFF_F19.md) · `docs/handoffs/HANDOFF_F19.md`
- [HANDOFF F21 — SOAR real de ponta a ponta](handoffs/HANDOFF_F21.md) · `docs/handoffs/HANDOFF_F21.md`
- [HANDOFF F22 — Memória semântica local (ONNX)](handoffs/HANDOFF_F22.md) · `docs/handoffs/HANDOFF_F22.md`
- [HANDOFF F23 — Cockpit sem casca](handoffs/HANDOFF_F23.md) · `docs/handoffs/HANDOFF_F23.md`
- [HANDOFF F24 — Destino dos crates órfãos](handoffs/HANDOFF_F24.md) · `docs/handoffs/HANDOFF_F24.md`
- [HANDOFF F28 — Provedores locais e integrações abertas](handoffs/HANDOFF_F28.md) · `docs/handoffs/HANDOFF_F28.md`
- [HANDOFF F30 — Code mode](handoffs/HANDOFF_F30.md) · `docs/handoffs/HANDOFF_F30.md`
- [HANDOFF F31 — Projetos com coordenador (lotes 1 e 2)](handoffs/HANDOFF_F31.md) · `docs/handoffs/HANDOFF_F31.md`
- [HANDOFF F34 — 34.1 e 34.2 (P0)](handoffs/HANDOFF_F34.md) · `docs/handoffs/HANDOFF_F34.md`
- [Handoff Fase 10 — Evolução do Cockpit v2 (Completa)](handoffs/HANDOFF_FASE10.md) · `docs/handoffs/HANDOFF_FASE10.md`
- [HANDOFF — Fase 8: Audit Compliance & Advanced Governance](handoffs/HANDOFF_FASE8.md) · `docs/handoffs/HANDOFF_FASE8.md`
- [Handoff Fase 9 — Cockpit v2 (Fases 1–4 Completas)](handoffs/HANDOFF_FASE9.md) · `docs/handoffs/HANDOFF_FASE9.md`
- [Handoff: Fase 6 → Fase 7B (Live Communication → CORTEX Patterns)](handoffs/fase6-to-7b-handoff.md) · `docs/handoffs/fase6-to-7b-handoff.md`
- [Handoff: Fase 7B → Fase 7C (CORTEX Patterns → External Patterns)](handoffs/fase7b-to-7c-handoff.md) · `docs/handoffs/fase7b-to-7c-handoff.md`
- [Handoff: Fase 8 → Fase 9 (Cockpit v2)](handoffs/fase8-to-9-handoff.md) · `docs/handoffs/fase8-to-9-handoff.md`
- [Auditoria isolada pós-correção da análise do CÓRTEX (v2)](../evals/audits/cortex-analise-audit-v2.md) · `evals/audits/cortex-analise-audit-v2.md`
- [Auditoria da análise do CÓRTEX (v1)](../evals/audits/cortex-analise-audit.md) · `evals/audits/cortex-analise-audit.md`
- [Auditoria da proposta "Como o CÓRTEX auditava e orquestrava" (v1)](../evals/audits/cortex-orquestracao-audit.md) · `evals/audits/cortex-orquestracao-audit.md`
- [Auditoria 2: verificação pós-correção (índice, links e skills)](../evals/audits/docs-indice-audit-v2.md) · `evals/audits/docs-indice-audit-v2.md`
- [Auditoria 1: índice, checagem de links e skills documentais](../evals/audits/docs-indice-audit.md) · `evals/audits/docs-indice-audit.md`
- [Auditoria adversarial — F17 Executar código sem Docker](../evals/audits/f17-audit.md) · `evals/audits/f17-audit.md`
- [Auditoria isolada da F21 (SOAR real de ponta a ponta), segunda rodada](../evals/audits/f21-audit-v2.md) · `evals/audits/f21-audit-v2.md`
- [Auditoria F21 v3 (juiz isolado, sem ter escrito o código)](../evals/audits/f21-audit-v3.md) · `evals/audits/f21-audit-v3.md`
- [Auditoria adversarial da F21 (SOAR real de ponta a ponta)](../evals/audits/f21-audit.md) · `evals/audits/f21-audit.md`
- [Auditoria adversarial — F22 Memória semântica local (ONNX)](../evals/audits/f22-audit.md) · `evals/audits/f22-audit.md`
- [Auditoria F23 "Cockpit sem casca", segunda auditoria independente (v2)](../evals/audits/f23-audit-v2.md) · `evals/audits/f23-audit-v2.md`
- [Auditoria F23 "Cockpit sem casca" (juiz independente)](../evals/audits/f23-audit.md) · `evals/audits/f23-audit.md`
- [Auditoria Adversarial v2 — Fases 0 e 1 (Zylos-Next)](../evals/audits/fase0-fase1-audit-v2.md) · `evals/audits/fase0-fase1-audit-v2.md`
- [Auditoria Adversarial v3 — Zylos-Next Fases 0 e 1 (GLM-5.3-Flash)](../evals/audits/fase0-fase1-audit-v3-glm.md) · `evals/audits/fase0-fase1-audit-v3-glm.md`
- [Auditoria Adversarial v3 — Fases 0 e 1 (Zylos-Next)](../evals/audits/fase0-fase1-audit-v3-minimax.md) · `evals/audits/fase0-fase1-audit-v3-minimax.md`
- [Auditoria Adversarial — Fases 0 e 1 Zylos-Next v6.0](../evals/audits/fase0-fase1-audit.md) · `evals/audits/fase0-fase1-audit.md`
- [Auditoria Adversarial — Fase 2 (MEMORY_SYSTEM)](../evals/audits/fase2-audit-adversarial-minimax.md) · `evals/audits/fase2-audit-adversarial-minimax.md`
- [Auditoria Adversarial Independente — Zylos-Next (Fases 0–2)](../evals/audits/fase2-audit-adversarial-v4-independent.md) · `evals/audits/fase2-audit-adversarial-v4-independent.md`
- [Auditoria Adversarial — Fase 4 (SANDBOX_ISOLATION)](../evals/audits/fase4-audit-adversarial.md) · `evals/audits/fase4-audit-adversarial.md`
- [Auditoria Isolada — Fase 4 (SANDBOX_ISOLATION)](../evals/audits/fase4-audit-isolated.md) · `evals/audits/fase4-audit-isolated.md`
- [Auditoria Adversarial — Fase 5 (SKILLS_REGISTRY)](../evals/audits/fase5-audit-adversarial.md) · `evals/audits/fase5-audit-adversarial.md`
- [Auditoria Isolada — Fase 5 (SKILLS_REGISTRY)](../evals/audits/fase5-audit-isolated.md) · `evals/audits/fase5-audit-isolated.md`
- [Auditoria Adversarial — Fase 6: LIVE_COMMUNICATION](../evals/audits/fase6-audit-adversarial.md) · `evals/audits/fase6-audit-adversarial.md`
- [Auditoria Isolada — Fase 6: LIVE_COMMUNICATION](../evals/audits/fase6-audit-isolated.md) · `evals/audits/fase6-audit-isolated.md`
- [Fase 7 — Final Verification Report](../evals/audits/fase7-final-verification.md) · `evals/audits/fase7-final-verification.md`
- [Auditoria Adversarial — Fase 7B (CORTEX Patterns)](../evals/audits/fase7b-audit-adversarial.md) · `evals/audits/fase7b-audit-adversarial.md`
- [Auditoria Isolada — Fase 7B (Pós-Correção)](../evals/audits/fase7b-audit-isolated.md) · `evals/audits/fase7b-audit-isolated.md`
- [Auditoria Adversarial — Fase 7C do Zylos-Next](../evals/audits/fase7c-audit-adversarial.md) · `evals/audits/fase7c-audit-adversarial.md`
- [Verificação Isolada — Fase 7C (Zylos-Next)](../evals/audits/fase7c-audit-isolated.md) · `evals/audits/fase7c-audit-isolated.md`
- [Auditoria v2: higiene do manifesto, F16 no master (commits 5e209b5 + 7129633)](../evals/audits/higiene-manifesto-audit-f16-v2.md) · `evals/audits/higiene-manifesto-audit-f16-v2.md`
- [Auditoria v3: higiene do manifesto, F16 no master (commits 5e209b5, 7129633 e 3137dfb)](../evals/audits/higiene-manifesto-audit-f16-v3.md) · `evals/audits/higiene-manifesto-audit-f16-v3.md`
- [Auditoria v4: higiene do manifesto, F16 no master (commit abf7e31)](../evals/audits/higiene-manifesto-audit-f16-v4.md) · `evals/audits/higiene-manifesto-audit-f16-v4.md`
- [Auditoria: higiene do manifesto, F16 no master (commit 5e209b5)](../evals/audits/higiene-manifesto-audit-f16.md) · `evals/audits/higiene-manifesto-audit-f16.md`
- [Auditoria v2: higiene do manifesto (verificação pós-correção)](../evals/audits/higiene-manifesto-audit-v2.md) · `evals/audits/higiene-manifesto-audit-v2.md`
- [Auditoria v3: higiene do manifesto (verificação pós-correção da v2)](../evals/audits/higiene-manifesto-audit-v3.md) · `evals/audits/higiene-manifesto-audit-v3.md`
- [Auditoria: higiene do manifesto (commit 4e472ba)](../evals/audits/higiene-manifesto-audit.md) · `evals/audits/higiene-manifesto-audit.md`
- [Competitive Analysis: Zylos-Next vs. State-of-the-Art Agent Ecosystems](../evals/competitive-analysis-copilotkit-openmaus.md) · `evals/competitive-analysis-copilotkit-openmaus.md`
- [Zylos-Next Competitive Analysis & Gap Report](../evals/competitive-analysis-report.md) · `evals/competitive-analysis-report.md`
- [Exemplos do langflow](../evals/langflow/README.md) · `evals/langflow/README.md`
- [Auditoria Externa Comparativa — Zylos-Next v6.0 vs Ecossistema Open Source](../reports/EXTERNAL_AUDIT_2026-11-11.md) · `reports/EXTERNAL_AUDIT_2026-11-11.md`
- [Relatório de Auditoria de Compliance — IMPLEMENTATION_PLAN_FASE8.md](../reports/FASE8_COMPLIANCE_AUDIT.md) · `reports/FASE8_COMPLIANCE_AUDIT.md`
- [11.11.1 — OWASP Top 10 (revisão estática do gateway)](../reports/fase11-security/11.11.1-owasp-top10.md) · `reports/fase11-security/11.11.1-owasp-top10.md`
- [Pentest Dinâmico OWASP Top 10 — zylos-gateway](../reports/fase11-security/11.11.1-pentest-dinamico.md) · `reports/fase11-security/11.11.1-pentest-dinamico.md`
- [11.11.2 — Revisão da implementação JWT](../reports/fase11-security/11.11.2-jwt-review.md) · `reports/fase11-security/11.11.2-jwt-review.md`
- [11.11.3 — Validação do filtro de egress](../reports/fase11-security/11.11.3-egress-validation.md) · `reports/fase11-security/11.11.3-egress-validation.md`
- [11.11.4 — Threat model STRIDE (componentes Fase 11)](../reports/fase11-security/11.11.4-stride-threat-model.md) · `reports/fase11-security/11.11.4-stride-threat-model.md`
- [11.11.5 — Auditoria de dependências](../reports/fase11-security/11.11.5-dependency-audit.md) · `reports/fase11-security/11.11.5-dependency-audit.md`
- [11.11.6 — Revisão de capability tokens](../reports/fase11-security/11.11.6-capability-tokens.md) · `reports/fase11-security/11.11.6-capability-tokens.md`
- [11.11.7 — CORS / CSP / headers de segurança](../reports/fase11-security/11.11.7-cors-csp-headers.md) · `reports/fase11-security/11.11.7-cors-csp-headers.md`
- [11.11.8 — Remediação de findings](../reports/fase11-security/11.11.8-remediation.md) · `reports/fase11-security/11.11.8-remediation.md`
- [11.11.9 — Auditoria adversarial (tentativa de refutar cada correção)](../reports/fase11-security/11.11.9-adversarial-audit.md) · `reports/fase11-security/11.11.9-adversarial-audit.md`
- [Fase 11.11 — Auditoria final de segurança (índice)](../reports/fase11-security/README.md) · `reports/fase11-security/README.md`
- [Engenharia Reversa: QwenPaw (AgentScope)](../reports/qwenpaw-reverse-engineering.md) · `reports/qwenpaw-reverse-engineering.md`

## Operação: runbooks

Procedimentos técnicos passo a passo para operar e recuperar o sistema.

- [Runbook: Deploy & CI/CD — Pipeline de Build, Test e Release](runbooks/deploy-cicd.md) · `docs/runbooks/deploy-cicd.md`
- [Runbook: Onboarding e Offboarding de Desenvolvedores](runbooks/dev-onboarding-offboarding.md) · `docs/runbooks/dev-onboarding-offboarding.md`
- [Runbook: Monitoring & Observability — Métricas, Logs e Alertas](runbooks/monitoring-observability.md) · `docs/runbooks/monitoring-observability.md`
- [Zylos-Next Operational Runbook](runbooks/operational-runbook.md) · `docs/runbooks/operational-runbook.md`
- [Runbook: zylos-cli — Operação e Troubleshooting](runbooks/zylos-cli.md) · `docs/runbooks/zylos-cli.md`
- [Runbook: zylos-cockpit — Operação e Troubleshooting](runbooks/zylos-cockpit.md) · `docs/runbooks/zylos-cockpit.md`
- [Runbook: zylos-daemon — Operação e Troubleshooting](runbooks/zylos-daemon.md) · `docs/runbooks/zylos-daemon.md`
- [📚 Runbooks & Playbooks — Zylos-Next (Fases 0–7)](../runbooks/README.md) · `runbooks/README.md`
- [Runbook de Backup e Restore — Zylos-Next](../runbooks/backup-restore.md) · `runbooks/backup-restore.md`
- [Runbook: Browser Headless Anti-Detect (Task 4.2.1)](../runbooks/browser-headless-anti-detect.md) · `runbooks/browser-headless-anti-detect.md`
- [Runbook de Canary Deployment — Zylos-Next](../runbooks/canary-deployment.md) · `runbooks/canary-deployment.md`
- [Runbook: Zylos Cerebelo — Orquestração de Workflows Multi-Agente](../runbooks/cerebelo-orchestration.md) · `runbooks/cerebelo-orchestration.md`
- [Runbook: Build & Distribuição de Instaladores Desktop](../runbooks/desktop-installer-build.md) · `runbooks/desktop-installer-build.md`
- [Runbook: Zylos Evidence Ledger — Registro Imutável de Evidências](../runbooks/evidence-ledger.md) · `runbooks/evidence-ledger.md`
- [Runbook: Fases 0-3 — Foundation, Core Orchestration, Verification, Live Communication](../runbooks/fase0-3-foundation.md) · `runbooks/fase0-3-foundation.md`
- [Fase 0: Core Foundation — Runbook Zylos-Next](../runbooks/fase0-core-foundation.md) · `runbooks/fase0-core-foundation.md`
- [Runbook & Playbook: Fase 0 — FOUNDATION (Toolchain + Estrutura)](../runbooks/fase0-foundation.md) · `runbooks/fase0-foundation.md`
- [Runbook & Playbook: Fase 1 — BOT_SYSTEM (Lifecycle + DAG + P2P)](../runbooks/fase1-bot-system.md) · `runbooks/fase1-bot-system.md`
- [Fase 1: Memory System — Runbook Zylos-Next](../runbooks/fase1-memory-system.md) · `runbooks/fase1-memory-system.md`
- [Fase 2: Bot System — Runbook Zylos-Next](../runbooks/fase2-bot-system.md) · `runbooks/fase2-bot-system.md`
- [Runbook & Playbook: Fase 2 — MEMORY_SYSTEM (ContextGraph + VectorStore + Reranker)](../runbooks/fase2-memory-system.md) · `runbooks/fase2-memory-system.md`
- [Runbook: Fase 3 — LIVE_COMM_SYSTEM (AG-UI Streaming + Event Bus + Mobile MCP)](../runbooks/fase3-live-comm.md) · `runbooks/fase3-live-comm.md`
- [Runbook & Playbook: Fase 3 — VERIFICATION_PROOF (Ground Enum + Proof Engine + Panel Adversarial)](../runbooks/fase3-verification-proof.md) · `runbooks/fase3-verification-proof.md`
- [Runbook: Fases 4-7B — Sandbox, Skills, Search, CORTEX Patterns](../runbooks/fase4-7b-sandbox-skills-cortex.md) · `runbooks/fase4-7b-sandbox-skills-cortex.md`
- [Fase 4: Sandbox Isolation — Runbook Zylos-Next](../runbooks/fase4-sandbox-isolation.md) · `runbooks/fase4-sandbox-isolation.md`
- [Fase 5: Skills Registry — Runbook Zylos-Next](../runbooks/fase5-skills-registry.md) · `runbooks/fase5-skills-registry.md`
- [Runbook — Fase 6: LIVE_COMMUNICATION](../runbooks/fase6-live-communication.md) · `runbooks/fase6-live-communication.md`
- [Fase 6: SOAR Orchestration — Runbook Zylos-Next](../runbooks/fase6-soar-orchestration.md) · `runbooks/fase6-soar-orchestration.md`
- [Fase 7A: Proof Verification — Runbook Zylos-Next](../runbooks/fase7a-proof-verification.md) · `runbooks/fase7a-proof-verification.md`
- [Fase 7B: Task Durability — Runbook Zylos-Next](../runbooks/fase7b-task-durability.md) · `runbooks/fase7b-task-durability.md`
- [Runbook: Fase 7C — Padrões Externos (HITL, Triage, Sentinel, Approval)](../runbooks/fase7c-external-patterns.md) · `runbooks/fase7c-external-patterns.md`
- [Fase 7C: Sentinel AIOps — Runbook Zylos-Next](../runbooks/fase7c-sentinel-aiops.md) · `runbooks/fase7c-sentinel-aiops.md`
- [Runbook: Finance CSV Skill — Operação e Troubleshooting](../runbooks/finance-csv-skill.md) · `runbooks/finance-csv-skill.md`
- [Runbook: Helm Chart Hardened Deployment — Zylos Gateway](../runbooks/helm-hardened-deployment.md) · `runbooks/helm-hardened-deployment.md`
- [Runbook: Parallel Search MCP (Task 4.2.3)](../runbooks/parallel-search-mcp.md) · `runbooks/parallel-search-mcp.md`
- [POP: CRDT Conflict Resolution (pop-crdt-conflict-resolve)](../runbooks/pop-crdt-conflict-resolve.md) · `runbooks/pop-crdt-conflict-resolve.md`
- [POP — Health Check Validation (Procedimento Operacional Padrão)](../runbooks/pop-health-check-validation.md) · `runbooks/pop-health-check-validation.md`
- [POP: Token Revoke (pop-token-revoke)](../runbooks/pop-token-revoke.md) · `runbooks/pop-token-revoke.md`
- [POP — WASM Build Troubleshoot (Procedimento Operacional Padrão)](../runbooks/pop-wasm-build-troubleshoot.md) · `runbooks/pop-wasm-build-troubleshoot.md`
- [POP — WASM Source Maps Upload para Sentry](../runbooks/pop-wasm-source-maps.md) · `runbooks/pop-wasm-source-maps.md`
- [Runbook: Zylos Proof — Verificação de Provas e Evidências](../runbooks/proof-verification.md) · `runbooks/proof-verification.md`
- [RB-Accessibility-Audit — Auditoria de Acessibilidade (WCAG 2.1 AA) do Cockpit](../runbooks/rb-accessibility-audit.md) · `runbooks/rb-accessibility-audit.md`
- [RB-Cockpit-Release — Runbook de Release do Cockpit Zylos](../runbooks/rb-cockpit-release.md) · `runbooks/rb-cockpit-release.md`
- [RB-Gateway-Reverse-Proxy — Reverse Proxy com TLS e WebSocket para o Gateway](../runbooks/rb-gateway-reverse-proxy.md) · `runbooks/rb-gateway-reverse-proxy.md`
- [Runbook: Notificações Slack (rb-notify-slack)](../runbooks/rb-notify-slack.md) · `runbooks/rb-notify-slack.md`
- [RB-Production-Incident-Response — Runbook de Resposta a Incidentes em Produção](../runbooks/rb-production-incident-response.md) · `runbooks/rb-production-incident-response.md`
- [RB-Sentinel-Threshold-Tuning — Runbook de Ajuste de Thresholds e Redução de Falsos Positivos](../runbooks/rb-sentinel-threshold-tuning.md) · `runbooks/rb-sentinel-threshold-tuning.md`
- [RB-012: WebRTC Relay — Troubleshooting e Monitoramento](../runbooks/rb-webrtc-relay.md) · `runbooks/rb-webrtc-relay.md`
- [RB-zylos-approval: Runbook Operacional](../runbooks/rb-zylos-approval.md) · `runbooks/rb-zylos-approval.md`
- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](../runbooks/rb-zylos-aprovacao-unica.md) · `runbooks/rb-zylos-aprovacao-unica.md`
- [RB-zylos-audit-log: Runbook Operacional](../runbooks/rb-zylos-audit-log.md) · `runbooks/rb-zylos-audit-log.md`
- [Runbook: zylos-auth (rb-zylos-auth)](../runbooks/rb-zylos-auth.md) · `runbooks/rb-zylos-auth.md`
- [RB-zylos-brief: Runbook Operacional](../runbooks/rb-zylos-brief.md) · `runbooks/rb-zylos-brief.md`
- [Runbook: zylos-channels](../runbooks/rb-zylos-channels.md) · `runbooks/rb-zylos-channels.md`
- [RB-zylos-computer-view: Runbook Operacional](../runbooks/rb-zylos-computer-view.md) · `runbooks/rb-zylos-computer-view.md`
- [RB-zylos-desktop-app: App Desktop Tauri v2 (F19)](../runbooks/rb-zylos-desktop-app.md) · `runbooks/rb-zylos-desktop-app.md`
- [Runbook: documentos do manifesto, deriva e correção (F33 trilha C)](../runbooks/rb-zylos-documentos.md) · `runbooks/rb-zylos-documentos.md`
- [RB-zylos-egress: Runbook Operacional](../runbooks/rb-zylos-egress.md) · `runbooks/rb-zylos-egress.md`
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](../runbooks/rb-zylos-executores-codigo.md) · `runbooks/rb-zylos-executores-codigo.md`
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../runbooks/rb-zylos-governanca-agente.md) · `runbooks/rb-zylos-governanca-agente.md`
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../runbooks/rb-zylos-memoria-semantica.md) · `runbooks/rb-zylos-memoria-semantica.md`
- [RB-zylos-model-config: Runbook Operacional](../runbooks/rb-zylos-model-config.md) · `runbooks/rb-zylos-model-config.md`
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](../runbooks/rb-zylos-servidor-mcp.md) · `runbooks/rb-zylos-servidor-mcp.md`
- [RB-zylos-soar: SOAR como fluxo com gatilho de incidente (F21)](../runbooks/rb-zylos-soar.md) · `runbooks/rb-zylos-soar.md`
- [RB-zylos-spaces: Runbook Operacional](../runbooks/rb-zylos-spaces.md) · `runbooks/rb-zylos-spaces.md`
- [Runbook: Zylos Resolver — Resolução de Conflitos Multi-Agente](../runbooks/resolver-conflicts.md) · `runbooks/resolver-conflicts.md`
- [Runbook: Zylos Sentinel — AIOps e Detecção de Anomalias](../runbooks/sentinel-aiops.md) · `runbooks/sentinel-aiops.md`
- [Runbook SOAR — Resposta Automatizada a Incidentes de Segurança](../runbooks/soar-incident-response.md) · `runbooks/soar-incident-response.md`
- [Runbook & Playbook: VLM-OCR Sidecar (SVG Parser + Visual Verification)](../runbooks/vlm-ocr-sidecar.md) · `runbooks/vlm-ocr-sidecar.md`
- [Runbook: Web Research Skill Adapters — Operação](../runbooks/web-research-adapters.md) · `runbooks/web-research-adapters.md`
- [Runbook: WebMCP Spec Compliance (Task 4.2.2)](../runbooks/webmcp-spec-compliance.md) · `runbooks/webmcp-spec-compliance.md`
- [Runbook — zylos-browser (Browser Headless Anti-Detect + WebMCP)](../runbooks/zylos-browser.md) · `runbooks/zylos-browser.md`
- [Runbook: zylos-cli — operação e problemas comuns](../runbooks/zylos-cli.md) · `runbooks/zylos-cli.md`
- [Runbook: Zylos Cockpit — Frontend WASM, PWA e Temas](../runbooks/zylos-cockpit.md) · `runbooks/zylos-cockpit.md`
- [Runbook — zylos-core (Tipos Compartilhados e Traits)](../runbooks/zylos-core.md) · `runbooks/zylos-core.md`
- [Runbook: Zylos Daemon — Diagnóstico e Recuperação](../runbooks/zylos-daemon.md) · `runbooks/zylos-daemon.md`
- [Runbook: zylos-desktop (Fase 8 Update)](../runbooks/zylos-desktop-fase8.md) · `runbooks/zylos-desktop-fase8.md`
- [Runbook: Zylos Desktop — Tauri App, IPC e Gateway Embed](../runbooks/zylos-desktop.md) · `runbooks/zylos-desktop.md`
- [Runbook — zylos-docker (Sandbox Docker com Approval Workflow)](../runbooks/zylos-docker.md) · `runbooks/zylos-docker.md`
- [Runbook — zylos-gateway (API Gateway Consolidada)](../runbooks/zylos-gateway.md) · `runbooks/zylos-gateway.md`
- [Runbook — zylos-goals (Sistema de Metas e OKRs)](../runbooks/zylos-goals.md) · `runbooks/zylos-goals.md`
- [Runbook — zylos-mobile (Mobile MCP Server)](../runbooks/zylos-mobile.md) · `runbooks/zylos-mobile.md`
- [Runbook — zylos-personalities (Sistema de Personalidades de Agentes)](../runbooks/zylos-personalities.md) · `runbooks/zylos-personalities.md`
- [Runbook — zylos-swarm-orchestrator (Orquestração Multi-Agente)](../runbooks/zylos-swarm-orchestrator.md) · `runbooks/zylos-swarm-orchestrator.md`
- [Runbook — zylos-vlm-ocr (VLM OCR Sidecar)](../runbooks/zylos-vlm-ocr.md) · `runbooks/zylos-vlm-ocr.md`

## Operação: playbooks e SOPs

Respostas estratégicas a incidentes e procedimentos operacionais padrão.

- [Playbook Estratégico — Zylos-Next v6.0](../PLAYBOOK.md) · `PLAYBOOK.md`
- [Playbook: Capacity Planning — Escala Horizontal de Agentes](playbooks/capacity-planning.md) · `docs/playbooks/capacity-planning.md`
- [Playbook: Disaster Recovery — Recuperação de Desastres e Perda Total](playbooks/disaster-recovery.md) · `docs/playbooks/disaster-recovery.md`
- [Zylos-Next On-Call Playbook](playbooks/on-call-playbook.md) · `docs/playbooks/on-call-playbook.md`
- [Playbook: Security Incident Response — Zylos-Next](playbooks/security-incident-response.md) · `docs/playbooks/security-incident-response.md`
- [Playbook: Stakeholder Communication — Comunicação Externa e Interna](playbooks/stakeholder-communication.md) · `docs/playbooks/stakeholder-communication.md`
- [Playbook: Vendor & Dependency Pivot — Plano B para Crates Críticos](playbooks/vendor-dependency-pivot.md) · `docs/playbooks/vendor-dependency-pivot.md`
- [📚 Playbooks Estratégicos — Zylos-Next](../playbooks/README.md) · `playbooks/README.md`
- [Playbook de Auditoria Adversarial — Zylos-Next](../playbooks/adversarial-audit.md) · `playbooks/adversarial-audit.md`
- [Playbook: Resposta a Anomalias AIOps — Sentinel](../playbooks/aiops-anomaly-response.md) · `playbooks/aiops-anomaly-response.md`
- [Playbook: Estratégia de Resolução de Conflitos Multi-Agente](../playbooks/conflict-resolution.md) · `playbooks/conflict-resolution.md`
- [Playbook de Deploy e Release — Zylos-Next](../playbooks/deploy-release.md) · `playbooks/deploy-release.md`
- [Playbook de Disaster Recovery — Zylos-Next](../playbooks/disaster-recovery.md) · `playbooks/disaster-recovery.md`
- [Playbook: Cadeia de Custódia de Evidências](../playbooks/evidence-chain-of-custody.md) · `playbooks/evidence-chain-of-custody.md`
- [Playbook de Incident Response SOAR — Zylos-Next](../playbooks/incident-response-soar.md) · `playbooks/incident-response-soar.md`
- [Playbook de Resposta a Incidentes — Zylos-Next](../playbooks/incident-response.md) · `playbooks/incident-response.md`
- [Playbook de Onboarding de Desenvolvedores — Zylos-Next](../playbooks/onboarding-devs.md) · `playbooks/onboarding-devs.md`
- [PB: Analytics Dashboard e Relatórios Preset](../playbooks/pb-analytics-preset-reports.md) · `playbooks/pb-analytics-preset-reports.md`
- [PB-001: Configuração de Approval Gates HITL](../playbooks/pb-approval-gate-setup.md) · `playbooks/pb-approval-gate-setup.md`
- [Playbook: Auth Setup (pb-auth-setup)](../playbooks/pb-auth-setup.md) · `playbooks/pb-auth-setup.md`
- [PB-Axiom-Logging-Setup — Configuração de Logs Estruturados no Gateway](../playbooks/pb-axiom-logging-setup.md) · `playbooks/pb-axiom-logging-setup.md`
- [Playbook: Migração de Channels para SQLite (Fase 10.1)](../playbooks/pb-channels-migration.md) · `playbooks/pb-channels-migration.md`
- [PB-Cloudflare-Pages-Setup — Configuração de Deploy Preview e Produção](../playbooks/pb-cloudflare-pages-setup.md) · `playbooks/pb-cloudflare-pages-setup.md`
- [PB-005: Configuração do Computer View Panel](../playbooks/pb-computer-view-setup.md) · `playbooks/pb-computer-view-setup.md`
- [Playbook: CRDT Onboarding (pb-crdt-onboarding)](../playbooks/pb-crdt-onboarding.md) · `playbooks/pb-crdt-onboarding.md`
- [PB-E2E-Test-Setup — Configuração e Execução de Testes E2E Browser Headless](../playbooks/pb-e2e-test-setup.md) · `playbooks/pb-e2e-test-setup.md`
- [PB-002: Gerenciamento de Regras de Egress](../playbooks/pb-egress-rules-management.md) · `playbooks/pb-egress-rules-management.md`
- [Playbook: Legacy System Sync (pb-legacy-sync)](../playbooks/pb-legacy-sync.md) · `playbooks/pb-legacy-sync.md`
- [PB-004: Configuração de Tier Strategy e Modelos](../playbooks/pb-model-tier-strategy.md) · `playbooks/pb-model-tier-strategy.md`
- [PB-003: Configuração do Morning Brief Generator](../playbooks/pb-morning-brief-config.md) · `playbooks/pb-morning-brief-config.md`
- [PB-Sentinel-Rules-Authoring — Guia de Criação de Regras de Alerta YAML](../playbooks/pb-sentinel-rules-authoring.md) · `playbooks/pb-sentinel-rules-authoring.md`
- [PB-Sentry-Integration — Configuração de Error Tracking no Gateway e Cockpit](../playbooks/pb-sentry-integration.md) · `playbooks/pb-sentry-integration.md`
- [PB-006: Onboarding de Spaces e Documentos](../playbooks/pb-spaces-onboarding.md) · `playbooks/pb-spaces-onboarding.md`
- [PB-010: Configuração do WebRTC Relay para Phone Relay](../playbooks/pb-webrtc-setup.md) · `playbooks/pb-webrtc-setup.md`
- [Playbook: Skill Evolution Lifecycle (Fase 8)](../playbooks/skill-evolution-lifecycle.md) · `playbooks/skill-evolution-lifecycle.md`
- [SOAR Workflow: Guardrail Enforcement Automation (Fase 8)](../playbooks/soar-guardrail-enforcement.md) · `playbooks/soar-guardrail-enforcement.md`
- [SOAR Workflow: Zylos-Next Incident Response & Automation](../playbooks/soar-workflows.md) · `playbooks/soar-workflows.md`
- [SOP — Deploy Seguro com Canary (Standard Operating Procedure)](../playbooks/sop-canary-deploy.md) · `playbooks/sop-canary-deploy.md`
- [SOP — Triagem de Incidentes (Standard Operating Procedure)](../playbooks/sop-incident-triage.md) · `playbooks/sop-incident-triage.md`
- [Playbook: Governança de Orquestração de Workflows](../playbooks/workflow-orchestration.md) · `playbooks/workflow-orchestration.md`

## Operação: POPs e POTs

POP (Procedimento Operacional Padrão) por componente e POT (Procedimento Operacional Técnico) de tuning e benchmark.

- [POP: Recuperação de Dados de Canais](pop-channel-recovery.md) · `docs/pop-channel-recovery.md`
- [POP: Skill Save & Validation (Fase 10.4)](pops/pop-skill-save-validation.md) · `docs/pops/pop-skill-save-validation.md`
- [POT: Evolução de Schema de Channels](pot-channels-schema-evolution.md) · `docs/pot-channels-schema-evolution.md`
- [POP-ANALYTICS-002: Exportar Analytics (CSV e PDF)](../playbooks/pop-analytics-export.md) · `playbooks/pop-analytics-export.md`
- [POP-ANALYTICS-001: Construir Filtros de Analytics](../playbooks/pop-analytics-filter-builder.md) · `playbooks/pop-analytics-filter-builder.md`
- [POP-ANALYTICS-003: Política de Retenção de Analytics](../playbooks/pop-analytics-retention-policy.md) · `playbooks/pop-analytics-retention-policy.md`
- [POP-001: Decidir Approval Gate](../playbooks/pop-approval-decide.md) · `playbooks/pop-approval-decide.md`
- [POP-004: Exportar Audit Log](../playbooks/pop-audit-log-export.md) · `playbooks/pop-audit-log-export.md`
- [POP — Backup e Restore do Banco de Dados (Procedimento Operacional Padrão)](../playbooks/pop-backup-restore.md) · `playbooks/pop-backup-restore.md`
- [POP-005: Regenerar Morning Brief](../playbooks/pop-brief-regenerate.md) · `playbooks/pop-brief-regenerate.md`
- [POP-007: Controle Emergencial de Computer View](../playbooks/pop-computer-control-emergency.md) · `playbooks/pop-computer-control-emergency.md`
- [POP-Critical-CSS-Extraction — Caminho Crítico de Renderização do Cockpit](../playbooks/pop-critical-css-extraction.md) · `playbooks/pop-critical-css-extraction.md`
- [POP — Atualizar o App Desktop e Voltar à Versão Anterior (Procedimento Operacional Padrão)](../playbooks/pop-desktop-atualizacao.md) · `playbooks/pop-desktop-atualizacao.md`
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](../playbooks/pop-desktop-controle-computador-emergencia.md) · `playbooks/pop-desktop-controle-computador-emergencia.md`
- [POP — Gerenciamento de Sandbox Docker (Procedimento Operacional Padrão)](../playbooks/pop-docker-sandbox.md) · `playbooks/pop-docker-sandbox.md`
- [POP-002: Reportar e Corrigir Falso Positivo de Egress](../playbooks/pop-egress-false-positive.md) · `playbooks/pop-egress-false-positive.md`
- [POP — Consulta e Exportação do Evidence Ledger (Procedimento Operacional Padrão)](../playbooks/pop-evidence-ledger-query.md) · `playbooks/pop-evidence-ledger-query.md`
- [POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)](../playbooks/pop-evidencias-verificacao-independente.md) · `playbooks/pop-evidencias-verificacao-independente.md`
- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](../playbooks/pop-executor-wsl-preparar.md) · `playbooks/pop-executor-wsl-preparar.md`
- [POP — Restart Seguro do Gateway (Procedimento Operacional Padrão)](../playbooks/pop-gateway-restart.md) · `playbooks/pop-gateway-restart.md`
- [POP-Guardrail-Rule-Update — Atualização de Regras de Guardrail (T8.5.5)](../playbooks/pop-guardrail-rule-update.md) · `playbooks/pop-guardrail-rule-update.md`
- [POP-Image-Optimization — Ícones, WebP e Lazy Loading do Cockpit](../playbooks/pop-image-optimization.md) · `playbooks/pop-image-optimization.md`
- [POP — Conectar um Cliente MCP ao zylos (Procedimento Operacional Padrão)](../playbooks/pop-mcp-conectar-cliente.md) · `playbooks/pop-mcp-conectar-cliente.md`
- [POP — Trocar o Modelo de Embeddings e Reindexar Coleções (Procedimento Operacional Padrão)](../playbooks/pop-memoria-trocar-modelo-reindexar.md) · `playbooks/pop-memoria-trocar-modelo-reindexar.md`
- [POP-006: Fallback de Modelo Indisponível](../playbooks/pop-model-fallback.md) · `playbooks/pop-model-fallback.md`
- [POP-003: Password Masking no Transcript](../playbooks/pop-password-masking.md) · `playbooks/pop-password-masking.md`
- [POP-012: Parada Emergencial do WebRTC Relay](../playbooks/pop-relay-emergency-stop.md) · `playbooks/pop-relay-emergency-stop.md`
- [POP-Relay-Token-Revoke — Revogação de Tokens do Relay Server (T8.6.3)](../playbooks/pop-relay-token-revoke.md) · `playbooks/pop-relay-token-revoke.md`
- [POP-Resource-Hints — Preload, Preconnect e Cache do Cockpit](../playbooks/pop-resource-hints.md) · `playbooks/pop-resource-hints.md`
- [POP — Investigação de Alertas do Sentinel (Procedimento Operacional Padrão)](../playbooks/pop-sentinel-alert-investigation.md) · `playbooks/pop-sentinel-alert-investigation.md`
- [POP — Integração Sentinel → Axiom (Ingestão de Métricas em Tempo Real)](../playbooks/pop-sentinel-axiom-integration.md) · `playbooks/pop-sentinel-axiom-integration.md`
- [POP-Skill-Contract-Validation — Validação de Skill Contracts (T8.4.1)](../playbooks/pop-skill-contract-validation.md) · `playbooks/pop-skill-contract-validation.md`
- [POP — Ligar uma origem de incidentes ao SOAR (F21)](../playbooks/pop-soar-ligar-origem.md) · `playbooks/pop-soar-ligar-origem.md`
- [POP-008: Recuperação de Página Deletada em Spaces](../playbooks/pop-space-page-recovery.md) · `playbooks/pop-space-page-recovery.md`
- [POP: Resetar Layout da Topologia do Swarm](../playbooks/pop-topology-reset-layout.md) · `playbooks/pop-topology-reset-layout.md`
- [POT: Benchmark de Performance do Analytics](../playbooks/pot-analytics-performance-benchmark.md) · `playbooks/pot-analytics-performance-benchmark.md`
- [POT-Lighthouse-Baseline — Procedimento de Auditoria Lighthouse do Cockpit](../playbooks/pot-lighthouse-baseline.md) · `playbooks/pot-lighthouse-baseline.md`
- [POT-005: WebRTC Relay Quality Tuning](../playbooks/pot-relay-quality-tuning.md) · `playbooks/pot-relay-quality-tuning.md`
- [POT — WASM Dependency Audit (Otimização de Tamanho)](../playbooks/pot-wasm-dependency-audit.md) · `playbooks/pot-wasm-dependency-audit.md`
- [POT-WASM-Size-Optimization — Otimização de Tamanho do Bundle WASM](../playbooks/pot-wasm-size-optimization.md) · `playbooks/pot-wasm-size-optimization.md`
- [POT: CRDT Sync Tuning (pot-crdt-sync-tuning)](../runbooks/pot-crdt-sync-tuning.md) · `runbooks/pot-crdt-sync-tuning.md`

## Operação: SOAR

Orquestração de resposta a incidentes: arquitetura, fluxos e runbooks em YAML.

- [Runbook Authoring Guide for Zylos SOAR](soar/RUNBOOK_AUTHORING_GUIDE.md) · `docs/soar/RUNBOOK_AUTHORING_GUIDE.md`
- [SOAR Zylos — Security Orchestration, Automation and Response](soar/SOAR_ARCHITECTURE.md) · `docs/soar/SOAR_ARCHITECTURE.md`
- [SOAR: Analytics Auto-Improvement Feedback Loop](soar/soar-analytics-auto-improvement.md) · `docs/soar/soar-analytics-auto-improvement.md`
- [SOAR: Approval Timeout Response](soar/soar-approval-timeout.md) · `docs/soar/soar-approval-timeout.md`
- [SOAR: Audit Anomaly Detection Response](soar/soar-audit-anomaly.md) · `docs/soar/soar-audit-anomaly.md`
- [SOAR: Auth Breach Response (soar-auth-breach)](soar/soar-auth-breach.md) · `docs/soar/soar-auth-breach.md`
- [SOAR: Channel Data Loss Response](soar/soar-channel-data-loss.md) · `docs/soar/soar-channel-data-loss.md`
- [SOAR: Computer Control Breach Response](soar/soar-computer-control-breach.md) · `docs/soar/soar-computer-control-breach.md`
- [SOAR: Egress Block Response](soar/soar-egress-block-response.md) · `docs/soar/soar-egress-block-response.md`
- [SOAR — Incident → Notify → Ticket → Doc Workflow](soar/soar-incident-notification-workflow.md) · `docs/soar/soar-incident-notification-workflow.md`
- [SOAR — Production Alerts Workflow](soar/soar-production-alerts.md) · `docs/soar/soar-production-alerts.md`
- [SOAR: Relay Latency Alert Response](soar/soar-relay-latency-alert.md) · `docs/soar/soar-relay-latency-alert.md`
- [SOAR — Auto-Remediação Gated do Sentinel](soar/soar-sentinel-auto-remediation.md) · `docs/soar/soar-sentinel-auto-remediation.md`
- [SOAR: Test-Run (Dry-Run) de Runbooks](soar/test-run-documentation.md) · `docs/soar/test-run-documentation.md`
- [Playbooks SOAR de exemplo (F21.7)](../playbooks/soar/README.md) · `playbooks/soar/README.md`

## Guias por tema

Documentação de referência de cada área do produto.

- [Deployment Guide](DEPLOYMENT.md) · `docs/DEPLOYMENT.md`
- [Roteiro: teste supervisionado da entrada remota (enigo)](ROTEIRO-TESTE-ENIGO.md) · `docs/ROTEIRO-TESTE-ENIGO.md`
- [A2A no zylos (Agent2Agent 1.0)](a2a.md) · `docs/a2a.md`
- [Agentes de código e ACP no zylos](acp.md) · `docs/acp.md`
- [O agente do zylos](agente.md) · `docs/agente.md`
- [Canais: o bot responde fora do cockpit](canais.md) · `docs/canais.md`
- [Inventário das abas do cockpit](cockpit-abas.md) · `docs/cockpit-abas.md`
- [Code mode: o bot escreve um programa em vez de chamar ferramenta por ferramenta](codigo-modo.md) · `docs/codigo-modo.md`
- [Coordenação de agentes e sessões longas (F34.3 e F34.19)](coordenacao-e-sessao-longa.md) · `docs/coordenacao-e-sessao-longa.md`
- [Documentos e memória por significado (RAG)](documentos.md) · `docs/documentos.md`
- [Empresa de agentes (F9)](empresa.md) · `docs/empresa.md`
- [Execução de código (com e sem Docker)](execucao-codigo.md) · `docs/execucao-codigo.md`
- [F39 grupo A: economia de contexto e tokens](f39-grupo-a.md) · `docs/f39-grupo-a.md`
- [F39: os 7 itens urgentes (P0)](f39-urgentes.md) · `docs/f39-urgentes.md`
- [Referência das ferramentas](ferramentas.md) · `docs/ferramentas.md`
- [Fila de PRs do zylos (37.1)](fila-de-prs.md) · `docs/fila-de-prs.md`
- [Fluxos visuais (F8)](fluxos.md) · `docs/fluxos.md`
- [Ganchos: regras que rodam sozinhas no laço do agente (F37.3)](ganchos.md) · `docs/ganchos.md`
- [Google Workspace no zylos-next](google-workspace.md) · `docs/google-workspace.md`
- [Grafos (F25.1c)](grafos.md) · `docs/grafos.md`
- [Integrações abertas: HTTP, OpenAPI e Composio](integracoes-abertas.md) · `docs/integracoes-abertas.md`
- [Painel de Integrações do Cockpit (T11.8.6)](integrations-cockpit-panel.md) · `docs/integrations-cockpit-panel.md`
- [Testes de Integração Sandbox — Slack / Notion / Linear (T11.8.7)](integrations-sandbox-tests.md) · `docs/integrations-sandbox-tests.md`
- [O zylos como servidor MCP (F27A)](mcp.md) · `docs/mcp.md`
- [Testes de app móvel](mobile.md) · `docs/mobile.md`
- [Modelo e raciocínio no chat (F37.23 e F37.24)](modelo-e-raciocinio.md) · `docs/modelo-e-raciocinio.md`
- [Mods do zylos (F41)](mods.md) · `docs/mods.md`
- [Orquestradores: herdr e Orca](orquestradores.md) · `docs/orquestradores.md`
- [Porta do GitHub (F43: 43.1, 43.2, 43.3, 43.7)](porta-github.md) · `docs/porta-github.md`
- [Provedores locais e fichas prontas](provedores-locais.md) · `docs/provedores-locais.md`
- [Rastreador de sites (F7)](rastreador.md) · `docs/rastreador.md`
- [Sandbox nativo do sistema (F17.10 a 17.12, item 32.5 do F32)](sandbox-nativo.md) · `docs/sandbox-nativo.md`
- [API de sandbox](sandbox.md) · `docs/sandbox.md`
- [Modo sem tela e uso como biblioteca (F37.20)](sem-tela-e-biblioteca.md) · `docs/sem-tela-e-biblioteca.md`
- [Lint de escrita das skills (F44.9)](skills-lint.md) · `docs/skills-lint.md`

## Skills documentais

As skills que os bots carregam antes de escrever cada tipo de documento.

- [Glossário Zylos-Next v6.0](../skills/GLOSSARY.md) · `skills/GLOSSARY.md`
- [Skills do zylos](../skills/README.md) · `skills/README.md`
- [Acceptance Criteria Author Skill](../skills/acceptance-criteria-author/SKILL.md) · `skills/acceptance-criteria-author/SKILL.md`
- [Access Control Author Skill](../skills/access-control-author/SKILL.md) · `skills/access-control-author/SKILL.md`
- [Agents Rules Author Skill](../skills/agents-rules-author/SKILL.md) · `skills/agents-rules-author/SKILL.md`
- [AIOps & Observability Skill](../skills/aiops-observability/SKILL.md) · `skills/aiops-observability/SKILL.md`
- [Anti-Slop Filter Skill](../skills/anti-slop-filter/SKILL.md) · `skills/anti-slop-filter/SKILL.md`
- [APP_FLOW Author Skill](../skills/app-flow-author/SKILL.md) · `skills/app-flow-author/SKILL.md`
- [Architecture Author Skill](../skills/architecture-author/SKILL.md) · `skills/architecture-author/SKILL.md`
- [Continuous Monitoring Skill](../skills/continuous-monitoring/SKILL.md) · `skills/continuous-monitoring/SKILL.md`
- [Dashboard Author Skill](../skills/dashboard-author/SKILL.md) · `skills/dashboard-author/SKILL.md`
- [Design System Author Skill](../skills/design-system-author/SKILL.md) · `skills/design-system-author/SKILL.md`
- [Handoff Author Skill](../skills/handoff-author/SKILL.md) · `skills/handoff-author/SKILL.md`
- [Implementation Plan Author Skill](../skills/implementation-plan-author/SKILL.md) · `skills/implementation-plan-author/SKILL.md`
- [Isolated Audit Skill](../skills/isolated-audit/SKILL.md) · `skills/isolated-audit/SKILL.md`
- [Mordida Protocol Skill](../skills/mordida-protocol/SKILL.md) · `skills/mordida-protocol/SKILL.md`
- [Playbook Author Skill](../skills/playbook-author/SKILL.md) · `skills/playbook-author/SKILL.md`
- [POP Author Skill](../skills/pop-author/SKILL.md) · `skills/pop-author/SKILL.md`
- [POT Author Skill](../skills/pot-author/SKILL.md) · `skills/pot-author/SKILL.md`
- [PRD Author Skill](../skills/prd-author/SKILL.md) · `skills/prd-author/SKILL.md`
- [Professional Loop Skill](../skills/professional-loop/SKILL.md) · `skills/professional-loop/SKILL.md`
- [Project Memory Author Skill](../skills/project-memory-author/SKILL.md) · `skills/project-memory-author/SKILL.md`
- [Project Structure Author Skill](../skills/project-structure-author/SKILL.md) · `skills/project-structure-author/SKILL.md`
- [Review Prompts Skill](../skills/review-prompts/SKILL.md) · `skills/review-prompts/SKILL.md`
- [Runbook Builder Skill](../skills/runbook-builder/SKILL.md) · `skills/runbook-builder/SKILL.md`
- [SOAR Orchestration Skill](../skills/soar-orchestration/SKILL.md) · `skills/soar-orchestration/SKILL.md`
- [SOP Author Skill](../skills/sop-author/SKILL.md) · `skills/sop-author/SKILL.md`
- [Spec Author Skill](../skills/spec-author/SKILL.md) · `skills/spec-author/SKILL.md`
- [Staged Deploy Author Skill](../skills/staged-deploy-author/SKILL.md) · `skills/staged-deploy-author/SKILL.md`
- [Subagent-Driven Development Skill](../skills/subagent-driven-dev/SKILL.md) · `skills/subagent-driven-dev/SKILL.md`
- [Fan-out paralelo de subagentes com git worktrees (escrita em código)](../skills/subagent-driven-dev/references/parallel-worktree-fanout.md) · `skills/subagent-driven-dev/references/parallel-worktree-fanout.md`
- [Testing Checklist Author Skill](../skills/testing-checklist-author/SKILL.md) · `skills/testing-checklist-author/SKILL.md`

## Crates, apps e exemplos

README de cada pacote do workspace.

- [zylos-cli](../apps/zylos-cli/README.md) · `apps/zylos-cli/README.md`
- [zylos-cockpit](../apps/zylos-cockpit/README.md) · `apps/zylos-cockpit/README.md`
- [zylos-daemon](../apps/zylos-daemon/README.md) · `apps/zylos-daemon/README.md`
- [Zylos desktop](../apps/zylos-desktop/README.md) · `apps/zylos-desktop/README.md`
- [zylos-gateway](../apps/zylos-gateway/README.md) · `apps/zylos-gateway/README.md`
- [zylos-adapters](../crates/zylos-adapters/README.md) · `crates/zylos-adapters/README.md`
- [zylos-agent-shield](../crates/zylos-agent-shield/README.md) · `crates/zylos-agent-shield/README.md`
- [zylos-approval](../crates/zylos-approval/README.md) · `crates/zylos-approval/README.md`
- [Origem](../crates/zylos-assimilator/tests/fixtures/hermes_docx_read/ORIGEM.md) · `crates/zylos-assimilator/tests/fixtures/hermes_docx_read/ORIGEM.md`
- [Origem](../crates/zylos-assimilator/tests/fixtures/hermes_pptx_read/ORIGEM.md) · `crates/zylos-assimilator/tests/fixtures/hermes_pptx_read/ORIGEM.md`
- [Origem](../crates/zylos-assimilator/tests/fixtures/hermes_xlsx_read/ORIGEM.md) · `crates/zylos-assimilator/tests/fixtures/hermes_xlsx_read/ORIGEM.md`
- [Origem](../crates/zylos-assimilator/tests/fixtures/hermes_xlsx_to_csv/ORIGEM.md) · `crates/zylos-assimilator/tests/fixtures/hermes_xlsx_to_csv/ORIGEM.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_core/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_core/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_edu/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_edu2/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu2/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_edu3/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu3/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_curves/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_curves/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_render/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_edu_render/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_mhs/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_mhs/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti_leitor/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_nifti_leitor/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_shared/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_shared/original/NOTICE.md`
- [NOTICE.md](../crates/zylos-assimilator/tests/fixtures/qwen_mm_video2note/original/NOTICE.md) · `crates/zylos-assimilator/tests/fixtures/qwen_mm_video2note/original/NOTICE.md`
- [zylos-audit-log](../crates/zylos-audit-log/README.md) · `crates/zylos-audit-log/README.md`
- [zylos-auth](../crates/zylos-auth/README.md) · `crates/zylos-auth/README.md`
- [zylos-browser-persistent](../crates/zylos-browser-persistent/README.md) · `crates/zylos-browser-persistent/README.md`
- [zylos-browser-takeover](../crates/zylos-browser-takeover/README.md) · `crates/zylos-browser-takeover/README.md`
- [zylos-browser](../crates/zylos-browser/README.md) · `crates/zylos-browser/README.md`
- [zylos-channels](../crates/zylos-channels/README.md) · `crates/zylos-channels/README.md`
- [zylos-computer-view](../crates/zylos-computer-view/README.md) · `crates/zylos-computer-view/README.md`
- [zylos-documentos](../crates/zylos-documentos/README.md) · `crates/zylos-documentos/README.md`
- [zylos-egress](../crates/zylos-egress/README.md) · `crates/zylos-egress/README.md`
- [Bots prontos](../crates/zylos-empresa/bots-prontos/LEIA-ME.md) · `crates/zylos-empresa/bots-prontos/LEIA-ME.md`
- [Arquiteto de Workflows](../crates/zylos-empresa/bots-prontos/arquiteto-workflows/ALMA.md) · `crates/zylos-empresa/bots-prontos/arquiteto-workflows/ALMA.md`
- [Auditor de Acessibilidade](../crates/zylos-empresa/bots-prontos/auditor-acessibilidade/ALMA.md) · `crates/zylos-empresa/bots-prontos/auditor-acessibilidade/ALMA.md`
- [Automatizador de Desktop](../crates/zylos-empresa/bots-prontos/automatizador-desktop/ALMA.md) · `crates/zylos-empresa/bots-prontos/automatizador-desktop/ALMA.md`
- [Automatizador de Navegador](../crates/zylos-empresa/bots-prontos/automatizador-navegador/ALMA.md) · `crates/zylos-empresa/bots-prontos/automatizador-navegador/ALMA.md`
- [Avaliador de Agentes](../crates/zylos-empresa/bots-prontos/avaliador-agentes/ALMA.md) · `crates/zylos-empresa/bots-prontos/avaliador-agentes/ALMA.md`
- [Coletor de Evidência QA](../crates/zylos-empresa/bots-prontos/coletor-evidencia-qa/ALMA.md) · `crates/zylos-empresa/bots-prontos/coletor-evidencia-qa/ALMA.md`
- [Companheiro de Cuidado a Idosos](../crates/zylos-empresa/bots-prontos/companheiro-cuidado-idosos/ALMA.md) · `crates/zylos-empresa/bots-prontos/companheiro-cuidado-idosos/ALMA.md`
- [Construtor de Modelo DCF](../crates/zylos-empresa/bots-prontos/construtor-modelo-dcf/ALMA.md) · `crates/zylos-empresa/bots-prontos/construtor-modelo-dcf/ALMA.md`
- [Consultor de Mudança Organizacional](../crates/zylos-empresa/bots-prontos/consultor-mudanca-organizacional/ALMA.md) · `crates/zylos-empresa/bots-prontos/consultor-mudanca-organizacional/ALMA.md`
- [Criador de Equipes de Bots](../crates/zylos-empresa/bots-prontos/criador-equipes-bots/ALMA.md) · `crates/zylos-empresa/bots-prontos/criador-equipes-bots/ALMA.md`
- [Depurador Sistemático](../crates/zylos-empresa/bots-prontos/depurador-sistematico/ALMA.md) · `crates/zylos-empresa/bots-prontos/depurador-sistematico/ALMA.md`
- [Designer anti-slop de interfaces](../crates/zylos-empresa/bots-prontos/designer-interfaces/ALMA.md) · `crates/zylos-empresa/bots-prontos/designer-interfaces/ALMA.md`
- [Documentador Técnico](../crates/zylos-empresa/bots-prontos/documentador-tecnico/ALMA.md) · `crates/zylos-empresa/bots-prontos/documentador-tecnico/ALMA.md`
- [Gestor de Documentos da Casa](../crates/zylos-empresa/bots-prontos/documentos-casa/ALMA.md) · `crates/zylos-empresa/bots-prontos/documentos-casa/ALMA.md`
- [Engenheiro Mobile](../crates/zylos-empresa/bots-prontos/engenheiro-mobile/ALMA.md) · `crates/zylos-empresa/bots-prontos/engenheiro-mobile/ALMA.md`
- [Entrevistador de Marca](../crates/zylos-empresa/bots-prontos/entrevistador-marca/ALMA.md) · `crates/zylos-empresa/bots-prontos/entrevistador-marca/ALMA.md`
- [Escritor de Artigos](../crates/zylos-empresa/bots-prontos/escritor-artigos/ALMA.md) · `crates/zylos-empresa/bots-prontos/escritor-artigos/ALMA.md`
- [Estrategista de Campanha Multicanal](../crates/zylos-empresa/bots-prontos/estrategista-campanha-multicanal/ALMA.md) · `crates/zylos-empresa/bots-prontos/estrategista-campanha-multicanal/ALMA.md`
- [Gerente de Operações](../crates/zylos-empresa/bots-prontos/gerente-operacoes/ALMA.md) · `crates/zylos-empresa/bots-prontos/gerente-operacoes/ALMA.md`
- [Gerente de Produto](../crates/zylos-empresa/bots-prontos/gerente-produto/ALMA.md) · `crates/zylos-empresa/bots-prontos/gerente-produto/ALMA.md`
- [Humanizador de Texto](../crates/zylos-empresa/bots-prontos/humanizador-texto/ALMA.md) · `crates/zylos-empresa/bots-prontos/humanizador-texto/ALMA.md`
- [Investigador OSINT de Registros Públicos](../crates/zylos-empresa/bots-prontos/investigador-osint/ALMA.md) · `crates/zylos-empresa/bots-prontos/investigador-osint/ALMA.md`
- [Loop de Verificação](../crates/zylos-empresa/bots-prontos/loop-verificacao/ALMA.md) · `crates/zylos-empresa/bots-prontos/loop-verificacao/ALMA.md`
- [Modelador Financeiro Integrado](../crates/zylos-empresa/bots-prontos/modelador-financeiro-integrado/ALMA.md) · `crates/zylos-empresa/bots-prontos/modelador-financeiro-integrado/ALMA.md`
- [Monitor de Inteligência Competitiva](../crates/zylos-empresa/bots-prontos/monitor-competitivo/ALMA.md) · `crates/zylos-empresa/bots-prontos/monitor-competitivo/ALMA.md`
- [Onboarding de Codebase](../crates/zylos-empresa/bots-prontos/onboarding-codebase/ALMA.md) · `crates/zylos-empresa/bots-prontos/onboarding-codebase/ALMA.md`
- [Operador de Celular Android](../crates/zylos-empresa/bots-prontos/operador-celular-android/ALMA.md) · `crates/zylos-empresa/bots-prontos/operador-celular-android/ALMA.md`
- [Otimizador de SEO Técnico](../crates/zylos-empresa/bots-prontos/otimizador-seo-tecnico/ALMA.md) · `crates/zylos-empresa/bots-prontos/otimizador-seo-tecnico/ALMA.md`
- [Painel de Dados Interativo](../crates/zylos-empresa/bots-prontos/painel-dados/ALMA.md) · `crates/zylos-empresa/bots-prontos/painel-dados/ALMA.md`
- [Pesquisador Profundo](../crates/zylos-empresa/bots-prontos/pesquisador-profundo/ALMA.md) · `crates/zylos-empresa/bots-prontos/pesquisador-profundo/ALMA.md`
- [Planejador de Viagens](../crates/zylos-empresa/bots-prontos/planejador-viagens/ALMA.md) · `crates/zylos-empresa/bots-prontos/planejador-viagens/ALMA.md`
- [Preparador de Consultas de Saúde](../crates/zylos-empresa/bots-prontos/preparador-saude/ALMA.md) · `crates/zylos-empresa/bots-prontos/preparador-saude/ALMA.md`
- [Revisor de Código](../crates/zylos-empresa/bots-prontos/revisor-codigo/ALMA.md) · `crates/zylos-empresa/bots-prontos/revisor-codigo/ALMA.md`
- [Revisor de Segurança](../crates/zylos-empresa/bots-prontos/revisor-seguranca/ALMA.md) · `crates/zylos-empresa/bots-prontos/revisor-seguranca/ALMA.md`
- [Fluxo TDD](../crates/zylos-empresa/bots-prontos/tdd-workflow/ALMA.md) · `crates/zylos-empresa/bots-prontos/tdd-workflow/ALMA.md`
- [Tradutor Técnico para Leigos](../crates/zylos-empresa/bots-prontos/tradutor-tecnico/ALMA.md) · `crates/zylos-empresa/bots-prontos/tradutor-tecnico/ALMA.md`
- [Tutor Personalizado](../crates/zylos-empresa/bots-prontos/tutor-personalizado/ALMA.md) · `crates/zylos-empresa/bots-prontos/tutor-personalizado/ALMA.md`
- [zylos-evidence-ledger](../crates/zylos-evidence-ledger/README.md) · `crates/zylos-evidence-ledger/README.md`
- [zylos-evolucao](../crates/zylos-evolucao/README.md) · `crates/zylos-evolucao/README.md`
- [NOTICE.md](../crates/zylos-ferramentas/src/edu_render/NOTICE.md) · `crates/zylos-ferramentas/src/edu_render/NOTICE.md`
- [zylos-goals](../crates/zylos-goals/README.md) · `crates/zylos-goals/README.md`
- [zylos-independent-verifier](../crates/zylos-independent-verifier/README.md) · `crates/zylos-independent-verifier/README.md`
- [zylos-integrations](../crates/zylos-integrations/README.md) · `crates/zylos-integrations/README.md`
- [zylos-live-comm](../crates/zylos-live-comm/README.md) · `crates/zylos-live-comm/README.md`
- [zylos-memory-sync](../crates/zylos-memory-sync/README.md) · `crates/zylos-memory-sync/README.md`
- [zylos-memory-system](../crates/zylos-memory-system/README.md) · `crates/zylos-memory-system/README.md`
- [zylos-mobile](../crates/zylos-mobile/README.md) · `crates/zylos-mobile/README.md`
- [curto.md](../crates/zylos-mods/exemplos/guarda/estilos/curto.md) · `crates/zylos-mods/exemplos/guarda/estilos/curto.md`
- [zylos-panel](../crates/zylos-panel/README.md) · `crates/zylos-panel/README.md`
- [zylos-personalities](../crates/zylos-personalities/README.md) · `crates/zylos-personalities/README.md`
- [zylos-provado](../crates/zylos-provado/README.md) · `crates/zylos-provado/README.md`
- [zylos-redteam](../crates/zylos-redteam/README.md) · `crates/zylos-redteam/README.md`
- [zylos-sandbox](../crates/zylos-sandbox/README.md) · `crates/zylos-sandbox/README.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-core/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-core/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-edu-render/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-edu-render/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-edu/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-edu/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-edu2/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-edu2/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-edu3/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-edu3/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-mhs/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-mhs/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-nifti/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-nifti/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-shared/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-shared/NOTICE.md`
- [NOTICE.md](../crates/zylos-sandbox/plugins/qwen-mm-video2note/NOTICE.md) · `crates/zylos-sandbox/plugins/qwen-mm-video2note/NOTICE.md`
- [zylos-search-mcp](../crates/zylos-search-mcp/README.md) · `crates/zylos-search-mcp/README.md`
- [zylos-sentinel](../crates/zylos-sentinel/README.md) · `crates/zylos-sentinel/README.md`
- [zylos-skills](../crates/zylos-skills/README.md) · `crates/zylos-skills/README.md`
- [zylos-swarm-orchestrator](../crates/zylos-swarm-orchestrator/README.md) · `crates/zylos-swarm-orchestrator/README.md`
- [zylos-vault](../crates/zylos-vault/README.md) · `crates/zylos-vault/README.md`
- [zylos-verification](../crates/zylos-verification/README.md) · `crates/zylos-verification/README.md`
- [zylos-vlm-ocr](../crates/zylos-vlm-ocr/README.md) · `crates/zylos-vlm-ocr/README.md`
- [Exemplos](../examples/README.md) · `examples/README.md`
- [@zylos/agui](../sdk/typescript/agui/README.md) · `sdk/typescript/agui/README.md`
- [@zylos/sandbox](../sdk/typescript/sandbox/README.md) · `sdk/typescript/sandbox/README.md`

## Pesquisa de concorrentes

Engenharia reversa e comparação com os concorrentes.

- [Zylos-Gateway Competitive Gap Analysis](COMPETITIVE_GAP_ANALYSIS.md) · `docs/COMPETITIVE_GAP_ANALYSIS.md`
- [Relatório de Gaps: Runbooks & Playbooks Zylos-Next vs. Melhores Práticas de Mercado](GAPS_ANALYSIS_RUNBOOKS_PLAYBOOKS.md) · `docs/GAPS_ANALYSIS_RUNBOOKS_PLAYBOOKS.md`
- [Relatório de Engenharia Reversa: Morphic AI Search Engine](MORPHIC_REVERSE_ENGINEERING_REPORT.md) · `docs/MORPHIC_REVERSE_ENGINEERING_REPORT.md`
- [Plano Suplementar de Correção de Gaps — Zylos-Next v6.0](SUPPLEMENTAL_GAP_CORRECTION_PLAN.md) · `docs/SUPPLEMENTAL_GAP_CORRECTION_PLAN.md`
- [QwenLM/Qwen-MM-Plugins — relatório espectro](reverse-engineering/QwenLM__Qwen-MM-Plugins-report.md) · `docs/reverse-engineering/QwenLM__Qwen-MM-Plugins-report.md`
- [affectUI (site e repositório): leitura factual](reverse-engineering/affectui-web.md) · `docs/reverse-engineering/affectui-web.md`
- [agency-agents — descrição factual (engenharia reversa por leitura de fonte)](reverse-engineering/agency-agents-report.md) · `docs/reverse-engineering/agency-agents-report.md`
- [Relatório de engenharia reversa por leitura: vercel-labs/agent-browser](reverse-engineering/agent-browser-report.md) · `docs/reverse-engineering/agent-browser-report.md`
- [Relatório de engenharia reversa por leitura: rinadelph/Agent-MCP](reverse-engineering/agent-mcp-report.md) · `docs/reverse-engineering/agent-mcp-report.md`
- [Relatório de engenharia reversa por leitura: OrchestratorInc/agent-orchestrator](reverse-engineering/agent-orchestrator-report.md) · `docs/reverse-engineering/agent-orchestrator-report.md`
- [Relatório de engenharia reversa por leitura: buildermethods/agent-os](reverse-engineering/agent-os-buildermethods-report.md) · `docs/reverse-engineering/agent-os-buildermethods-report.md`
- [Relatório de engenharia reversa por leitura: rivet-dev/agentos](reverse-engineering/agentos-report.md) · `docs/reverse-engineering/agentos-report.md`
- [Relatório de engenharia reversa por leitura: SapienXai/AgentOS](reverse-engineering/agentos-sapienxai-report.md) · `docs/reverse-engineering/agentos-sapienxai-report.md`
- [Relatório de engenharia reversa por leitura: The-Swarm-Corporation/AgentOS](reverse-engineering/agentos-swarmcorp-report.md) · `docs/reverse-engineering/agentos-swarmcorp-report.md`
- [4 guias da Altari: o que serve para o zylos (2026-12-10)](reverse-engineering/altari-guias-2026-12-10.md) · `docs/reverse-engineering/altari-guias-2026-12-10.md`
- [google/anneal — análise de código e proposta F58 (2026-12-12)](reverse-engineering/anneal-2026-12-12.md) · `docs/reverse-engineering/anneal-2026-12-12.md`
- [Relatório de engenharia reversa por leitura: goodnight000/api-anything](reverse-engineering/api-anything-report.md) · `docs/reverse-engineering/api-anything-report.md`
- [Relatório de engenharia reversa por leitura: tencentqqgylab/appagent](reverse-engineering/appagent-report.md) · `docs/reverse-engineering/appagent-report.md`
- [Relatório Revisado: Lacunas da Arquitetura de Bots do Zylos vs Concorrentes](reverse-engineering/arquitetura-bots-lacunas-2026-12-02.md) · `docs/reverse-engineering/arquitetura-bots-lacunas-2026-12-02.md`
- [Relatório consolidado: artigos e páginas sobre harness (rodada F34, seção 1.16)](reverse-engineering/artigos-harness-report.md) · `docs/reverse-engineering/artigos-harness-report.md`
- [Relatório de engenharia reversa por leitura: aiming-lab/AutoHarness](reverse-engineering/autoharness-aiming-report.md) · `docs/reverse-engineering/autoharness-aiming-report.md`
- [Relatório de engenharia reversa por leitura: tigerless-labs/autoharness](reverse-engineering/autoharness-report.md) · `docs/reverse-engineering/autoharness-report.md`
- [Relatório de engenharia reversa por leitura: HKUDS/AutoMemory](reverse-engineering/automemory-report.md) · `docs/reverse-engineering/automemory-report.md`
- [Relatório de engenharia reversa por leitura: HKUDS/AutoSwarm](reverse-engineering/autoswarm-report.md) · `docs/reverse-engineering/autoswarm-report.md`
- [awesome-grok-bot: relatório factual](reverse-engineering/awesome-grok-bot-report.md) · `docs/reverse-engineering/awesome-grok-bot-report.md`
- [Bots prontos dos concorrentes: catálogo para o zylos (2026-12-02)](reverse-engineering/bots-prontos-2026-12-02.md) · `docs/reverse-engineering/bots-prontos-2026-12-02.md`
- [Relatório de engenharia reversa por leitura: boxlite-ai/boxlite](reverse-engineering/boxlite-report.md) · `docs/reverse-engineering/boxlite-report.md`
- [Engenharia Reversa: browser-use](reverse-engineering/browser-use-report.md) · `docs/reverse-engineering/browser-use-report.md`
- [agentgateway/agentgateway — relatório espectro](reverse-engineering/catalogo/agentgateway__agentgateway-report.md) · `docs/reverse-engineering/catalogo/agentgateway__agentgateway-report.md`
- [agentscope-ai/agentscope — relatório espectro](reverse-engineering/catalogo/agentscope-ai__agentscope-report.md) · `docs/reverse-engineering/catalogo/agentscope-ai__agentscope-report.md`
- [ai-openshell/openshell — relatório espectro](reverse-engineering/catalogo/ai-openshell__openshell-report.md) · `docs/reverse-engineering/catalogo/ai-openshell__openshell-report.md`
- [andrewyng/openworker — relatório espectro](reverse-engineering/catalogo/andrewyng__openworker-report.md) · `docs/reverse-engineering/catalogo/andrewyng__openworker-report.md`
- [banteg/takopi — relatório espectro](reverse-engineering/catalogo/banteg__takopi-report.md) · `docs/reverse-engineering/catalogo/banteg__takopi-report.md`
- [barnett-studios/cxpak — relatório espectro](reverse-engineering/catalogo/barnett-studios__cxpak-report.md) · `docs/reverse-engineering/catalogo/barnett-studios__cxpak-report.md`
- [browser-use/terminal — relatório espectro](reverse-engineering/catalogo/browser-use__terminal-report.md) · `docs/reverse-engineering/catalogo/browser-use__terminal-report.md`
- [deepseek-ai/deepseek-harness — relatório espectro](reverse-engineering/catalogo/deepseek-ai__deepseek-harness-report.md) · `docs/reverse-engineering/catalogo/deepseek-ai__deepseek-harness-report.md`
- [entireio/cli — relatório espectro](reverse-engineering/catalogo/entireio__cli-report.md) · `docs/reverse-engineering/catalogo/entireio__cli-report.md`
- [Itens F39 — lista consolidada](reverse-engineering/catalogo/f39-consolidado.md) · `docs/reverse-engineering/catalogo/f39-consolidado.md`
- [ferax564/codixing — relatório espectro](reverse-engineering/catalogo/ferax564__codixing-report.md) · `docs/reverse-engineering/catalogo/ferax564__codixing-report.md`
- [headroomlabs-ai/headroom — relatório espectro](reverse-engineering/catalogo/headroomlabs-ai__headroom-report.md) · `docs/reverse-engineering/catalogo/headroomlabs-ai__headroom-report.md`
- [hmbown/codewhale — relatório espectro](reverse-engineering/catalogo/hmbown__codewhale-report.md) · `docs/reverse-engineering/catalogo/hmbown__codewhale-report.md`
- [infinri/writ — relatório espectro](reverse-engineering/catalogo/infinri__writ-report.md) · `docs/reverse-engineering/catalogo/infinri__writ-report.md`
- [intelligencedev/manifold — relatório espectro](reverse-engineering/catalogo/intelligencedev__manifold-report.md) · `docs/reverse-engineering/catalogo/intelligencedev__manifold-report.md`
- [jcodesmore/ai-website-cloner-template — relatório espectro](reverse-engineering/catalogo/jcodesmore__ai-website-cloner-template-report.md) · `docs/reverse-engineering/catalogo/jcodesmore__ai-website-cloner-template-report.md`
- [josephschmitt/monocle — relatório espectro](reverse-engineering/catalogo/josephschmitt__monocle-report.md) · `docs/reverse-engineering/catalogo/josephschmitt__monocle-report.md`
- [Catálogo — links 001 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-001.md) · `docs/reverse-engineering/catalogo/links-001.md`
- [Catálogo — links 002 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-002.md) · `docs/reverse-engineering/catalogo/links-002.md`
- [Catálogo — links 003 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-003.md) · `docs/reverse-engineering/catalogo/links-003.md`
- [Catálogo — links 004 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-004.md) · `docs/reverse-engineering/catalogo/links-004.md`
- [Catálogo — links 005 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-005.md) · `docs/reverse-engineering/catalogo/links-005.md`
- [Catálogo — links 006 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-006.md) · `docs/reverse-engineering/catalogo/links-006.md`
- [Catálogo — links 007 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-007.md) · `docs/reverse-engineering/catalogo/links-007.md`
- [Catálogo — links 008 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-008.md) · `docs/reverse-engineering/catalogo/links-008.md`
- [Catálogo — links 009 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-009.md) · `docs/reverse-engineering/catalogo/links-009.md`
- [Catálogo — links 010 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-010.md) · `docs/reverse-engineering/catalogo/links-010.md`
- [Catálogo — links 011 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-011.md) · `docs/reverse-engineering/catalogo/links-011.md`
- [Catálogo — links 012 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-012.md) · `docs/reverse-engineering/catalogo/links-012.md`
- [Catálogo — links 013 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-013.md) · `docs/reverse-engineering/catalogo/links-013.md`
- [Catálogo — links 014 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-014.md) · `docs/reverse-engineering/catalogo/links-014.md`
- [Catálogo — links 015 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-015.md) · `docs/reverse-engineering/catalogo/links-015.md`
- [Catálogo — links 016 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-016.md) · `docs/reverse-engineering/catalogo/links-016.md`
- [Catálogo — links 017 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-017.md) · `docs/reverse-engineering/catalogo/links-017.md`
- [Catálogo — links 018 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-018.md) · `docs/reverse-engineering/catalogo/links-018.md`
- [Catálogo — links 019 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-019.md) · `docs/reverse-engineering/catalogo/links-019.md`
- [Catálogo — links 020 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-020.md) · `docs/reverse-engineering/catalogo/links-020.md`
- [Catálogo — links 021 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-021.md) · `docs/reverse-engineering/catalogo/links-021.md`
- [Catálogo — links 022 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-022.md) · `docs/reverse-engineering/catalogo/links-022.md`
- [Catálogo — links 023 (sites, artigos, discussões e papers)](reverse-engineering/catalogo/links-023.md) · `docs/reverse-engineering/catalogo/links-023.md`
- [Catálogo — lote 001](reverse-engineering/catalogo/lote-001.md) · `docs/reverse-engineering/catalogo/lote-001.md`
- [Catálogo — lote 002](reverse-engineering/catalogo/lote-002.md) · `docs/reverse-engineering/catalogo/lote-002.md`
- [Catálogo — lote 003](reverse-engineering/catalogo/lote-003.md) · `docs/reverse-engineering/catalogo/lote-003.md`
- [Catálogo — lote 004](reverse-engineering/catalogo/lote-004.md) · `docs/reverse-engineering/catalogo/lote-004.md`
- [Catálogo — lote 005](reverse-engineering/catalogo/lote-005.md) · `docs/reverse-engineering/catalogo/lote-005.md`
- [Catálogo — lote 006](reverse-engineering/catalogo/lote-006.md) · `docs/reverse-engineering/catalogo/lote-006.md`
- [Catálogo — lote 007](reverse-engineering/catalogo/lote-007.md) · `docs/reverse-engineering/catalogo/lote-007.md`
- [Catálogo — lote 008](reverse-engineering/catalogo/lote-008.md) · `docs/reverse-engineering/catalogo/lote-008.md`
- [Catálogo — lote 009](reverse-engineering/catalogo/lote-009.md) · `docs/reverse-engineering/catalogo/lote-009.md`
- [Catálogo — lote 010](reverse-engineering/catalogo/lote-010.md) · `docs/reverse-engineering/catalogo/lote-010.md`
- [Catálogo — lote 011](reverse-engineering/catalogo/lote-011.md) · `docs/reverse-engineering/catalogo/lote-011.md`
- [Catálogo — lote 012](reverse-engineering/catalogo/lote-012.md) · `docs/reverse-engineering/catalogo/lote-012.md`
- [Catálogo — lote 013](reverse-engineering/catalogo/lote-013.md) · `docs/reverse-engineering/catalogo/lote-013.md`
- [Catálogo — lote 014](reverse-engineering/catalogo/lote-014.md) · `docs/reverse-engineering/catalogo/lote-014.md`
- [Catálogo — lote 015](reverse-engineering/catalogo/lote-015.md) · `docs/reverse-engineering/catalogo/lote-015.md`
- [Catálogo — lote 016](reverse-engineering/catalogo/lote-016.md) · `docs/reverse-engineering/catalogo/lote-016.md`
- [Catálogo — lote 017](reverse-engineering/catalogo/lote-017.md) · `docs/reverse-engineering/catalogo/lote-017.md`
- [Catálogo — lote 018](reverse-engineering/catalogo/lote-018.md) · `docs/reverse-engineering/catalogo/lote-018.md`
- [Catálogo — lote 019](reverse-engineering/catalogo/lote-019.md) · `docs/reverse-engineering/catalogo/lote-019.md`
- [Catálogo — lote 020](reverse-engineering/catalogo/lote-020.md) · `docs/reverse-engineering/catalogo/lote-020.md`
- [Catálogo — lote 021](reverse-engineering/catalogo/lote-021.md) · `docs/reverse-engineering/catalogo/lote-021.md`
- [Catálogo — lote 022](reverse-engineering/catalogo/lote-022.md) · `docs/reverse-engineering/catalogo/lote-022.md`
- [Catálogo — lote 023](reverse-engineering/catalogo/lote-023.md) · `docs/reverse-engineering/catalogo/lote-023.md`
- [Catálogo — lote 024](reverse-engineering/catalogo/lote-024.md) · `docs/reverse-engineering/catalogo/lote-024.md`
- [Catálogo — lote 025](reverse-engineering/catalogo/lote-025.md) · `docs/reverse-engineering/catalogo/lote-025.md`
- [Catálogo — lote 026](reverse-engineering/catalogo/lote-026.md) · `docs/reverse-engineering/catalogo/lote-026.md`
- [Catálogo — lote 027](reverse-engineering/catalogo/lote-027.md) · `docs/reverse-engineering/catalogo/lote-027.md`
- [Catálogo — lote 028](reverse-engineering/catalogo/lote-028.md) · `docs/reverse-engineering/catalogo/lote-028.md`
- [Catálogo — lote 029](reverse-engineering/catalogo/lote-029.md) · `docs/reverse-engineering/catalogo/lote-029.md`
- [Catálogo — lote 030](reverse-engineering/catalogo/lote-030.md) · `docs/reverse-engineering/catalogo/lote-030.md`
- [Catálogo — lote 031](reverse-engineering/catalogo/lote-031.md) · `docs/reverse-engineering/catalogo/lote-031.md`
- [Catálogo — lote 032](reverse-engineering/catalogo/lote-032.md) · `docs/reverse-engineering/catalogo/lote-032.md`
- [Catálogo — lote 033](reverse-engineering/catalogo/lote-033.md) · `docs/reverse-engineering/catalogo/lote-033.md`
- [Catálogo — lote 034](reverse-engineering/catalogo/lote-034.md) · `docs/reverse-engineering/catalogo/lote-034.md`
- [Catálogo — lote 035](reverse-engineering/catalogo/lote-035.md) · `docs/reverse-engineering/catalogo/lote-035.md`
- [Catálogo — lote 036](reverse-engineering/catalogo/lote-036.md) · `docs/reverse-engineering/catalogo/lote-036.md`
- [Catálogo — lote 037](reverse-engineering/catalogo/lote-037.md) · `docs/reverse-engineering/catalogo/lote-037.md`
- [Catálogo — lote 038](reverse-engineering/catalogo/lote-038.md) · `docs/reverse-engineering/catalogo/lote-038.md`
- [Catálogo — lote 039](reverse-engineering/catalogo/lote-039.md) · `docs/reverse-engineering/catalogo/lote-039.md`
- [Catálogo — lote 040](reverse-engineering/catalogo/lote-040.md) · `docs/reverse-engineering/catalogo/lote-040.md`
- [Catálogo — lote 041](reverse-engineering/catalogo/lote-041.md) · `docs/reverse-engineering/catalogo/lote-041.md`
- [Catálogo — lote 042](reverse-engineering/catalogo/lote-042.md) · `docs/reverse-engineering/catalogo/lote-042.md`
- [Catálogo — lote 043](reverse-engineering/catalogo/lote-043.md) · `docs/reverse-engineering/catalogo/lote-043.md`
- [Catálogo — lote 044](reverse-engineering/catalogo/lote-044.md) · `docs/reverse-engineering/catalogo/lote-044.md`
- [Catálogo — lote 045](reverse-engineering/catalogo/lote-045.md) · `docs/reverse-engineering/catalogo/lote-045.md`
- [Catálogo — lote 046](reverse-engineering/catalogo/lote-046.md) · `docs/reverse-engineering/catalogo/lote-046.md`
- [Catálogo — lote 047](reverse-engineering/catalogo/lote-047.md) · `docs/reverse-engineering/catalogo/lote-047.md`
- [Catálogo — lote 048](reverse-engineering/catalogo/lote-048.md) · `docs/reverse-engineering/catalogo/lote-048.md`
- [Catálogo — lote 049](reverse-engineering/catalogo/lote-049.md) · `docs/reverse-engineering/catalogo/lote-049.md`
- [Catálogo — lote 050](reverse-engineering/catalogo/lote-050.md) · `docs/reverse-engineering/catalogo/lote-050.md`
- [Catálogo — lote 051](reverse-engineering/catalogo/lote-051.md) · `docs/reverse-engineering/catalogo/lote-051.md`
- [Catálogo — lote 052](reverse-engineering/catalogo/lote-052.md) · `docs/reverse-engineering/catalogo/lote-052.md`
- [Catálogo — lote 053](reverse-engineering/catalogo/lote-053.md) · `docs/reverse-engineering/catalogo/lote-053.md`
- [Catálogo — lote 054](reverse-engineering/catalogo/lote-054.md) · `docs/reverse-engineering/catalogo/lote-054.md`
- [Catálogo — lote 055](reverse-engineering/catalogo/lote-055.md) · `docs/reverse-engineering/catalogo/lote-055.md`
- [Catálogo — lote 056](reverse-engineering/catalogo/lote-056.md) · `docs/reverse-engineering/catalogo/lote-056.md`
- [Catálogo — lote 057](reverse-engineering/catalogo/lote-057.md) · `docs/reverse-engineering/catalogo/lote-057.md`
- [Catálogo — lote 058](reverse-engineering/catalogo/lote-058.md) · `docs/reverse-engineering/catalogo/lote-058.md`
- [Catálogo — lote 059](reverse-engineering/catalogo/lote-059.md) · `docs/reverse-engineering/catalogo/lote-059.md`
- [Catálogo — lote 060](reverse-engineering/catalogo/lote-060.md) · `docs/reverse-engineering/catalogo/lote-060.md`
- [Catálogo — lote 061](reverse-engineering/catalogo/lote-061.md) · `docs/reverse-engineering/catalogo/lote-061.md`
- [Catálogo — lote 062](reverse-engineering/catalogo/lote-062.md) · `docs/reverse-engineering/catalogo/lote-062.md`
- [Catálogo — lote 063](reverse-engineering/catalogo/lote-063.md) · `docs/reverse-engineering/catalogo/lote-063.md`
- [Catálogo — lote 064](reverse-engineering/catalogo/lote-064.md) · `docs/reverse-engineering/catalogo/lote-064.md`
- [Catálogo — lote 065](reverse-engineering/catalogo/lote-065.md) · `docs/reverse-engineering/catalogo/lote-065.md`
- [Catálogo — lote 066](reverse-engineering/catalogo/lote-066.md) · `docs/reverse-engineering/catalogo/lote-066.md`
- [Catálogo — lote 067](reverse-engineering/catalogo/lote-067.md) · `docs/reverse-engineering/catalogo/lote-067.md`
- [Catálogo — lote 068](reverse-engineering/catalogo/lote-068.md) · `docs/reverse-engineering/catalogo/lote-068.md`
- [Catálogo — lote 069](reverse-engineering/catalogo/lote-069.md) · `docs/reverse-engineering/catalogo/lote-069.md`
- [Catálogo — lote 070](reverse-engineering/catalogo/lote-070.md) · `docs/reverse-engineering/catalogo/lote-070.md`
- [Catálogo — lote 071](reverse-engineering/catalogo/lote-071.md) · `docs/reverse-engineering/catalogo/lote-071.md`
- [Catálogo — lote 072](reverse-engineering/catalogo/lote-072.md) · `docs/reverse-engineering/catalogo/lote-072.md`
- [Catálogo — lote 073](reverse-engineering/catalogo/lote-073.md) · `docs/reverse-engineering/catalogo/lote-073.md`
- [Catálogo — lote 074](reverse-engineering/catalogo/lote-074.md) · `docs/reverse-engineering/catalogo/lote-074.md`
- [Catálogo — lote 075](reverse-engineering/catalogo/lote-075.md) · `docs/reverse-engineering/catalogo/lote-075.md`
- [Catálogo — lote 076](reverse-engineering/catalogo/lote-076.md) · `docs/reverse-engineering/catalogo/lote-076.md`
- [Catálogo — lote 077](reverse-engineering/catalogo/lote-077.md) · `docs/reverse-engineering/catalogo/lote-077.md`
- [Catálogo — lote 078](reverse-engineering/catalogo/lote-078.md) · `docs/reverse-engineering/catalogo/lote-078.md`
- [Catálogo — lote 079](reverse-engineering/catalogo/lote-079.md) · `docs/reverse-engineering/catalogo/lote-079.md`
- [Catálogo — lote 080](reverse-engineering/catalogo/lote-080.md) · `docs/reverse-engineering/catalogo/lote-080.md`
- [Catálogo — lote 081](reverse-engineering/catalogo/lote-081.md) · `docs/reverse-engineering/catalogo/lote-081.md`
- [Catálogo — lote 082](reverse-engineering/catalogo/lote-082.md) · `docs/reverse-engineering/catalogo/lote-082.md`
- [Catálogo — lote 083](reverse-engineering/catalogo/lote-083.md) · `docs/reverse-engineering/catalogo/lote-083.md`
- [Catálogo — lote 084](reverse-engineering/catalogo/lote-084.md) · `docs/reverse-engineering/catalogo/lote-084.md`
- [Catálogo — lote 085](reverse-engineering/catalogo/lote-085.md) · `docs/reverse-engineering/catalogo/lote-085.md`
- [Catálogo — lote 086](reverse-engineering/catalogo/lote-086.md) · `docs/reverse-engineering/catalogo/lote-086.md`
- [Catálogo — lote 087](reverse-engineering/catalogo/lote-087.md) · `docs/reverse-engineering/catalogo/lote-087.md`
- [Catálogo — lote 088](reverse-engineering/catalogo/lote-088.md) · `docs/reverse-engineering/catalogo/lote-088.md`
- [Catálogo — lote 089](reverse-engineering/catalogo/lote-089.md) · `docs/reverse-engineering/catalogo/lote-089.md`
- [Catálogo — lote 090](reverse-engineering/catalogo/lote-090.md) · `docs/reverse-engineering/catalogo/lote-090.md`
- [Catálogo — lote 091](reverse-engineering/catalogo/lote-091.md) · `docs/reverse-engineering/catalogo/lote-091.md`
- [Catálogo — lote 092](reverse-engineering/catalogo/lote-092.md) · `docs/reverse-engineering/catalogo/lote-092.md`
- [Catálogo — lote 093](reverse-engineering/catalogo/lote-093.md) · `docs/reverse-engineering/catalogo/lote-093.md`
- [Catálogo — lote 094](reverse-engineering/catalogo/lote-094.md) · `docs/reverse-engineering/catalogo/lote-094.md`
- [Catálogo — lote 095](reverse-engineering/catalogo/lote-095.md) · `docs/reverse-engineering/catalogo/lote-095.md`
- [Catálogo — lote 096](reverse-engineering/catalogo/lote-096.md) · `docs/reverse-engineering/catalogo/lote-096.md`
- [Catálogo — lote 097](reverse-engineering/catalogo/lote-097.md) · `docs/reverse-engineering/catalogo/lote-097.md`
- [Catálogo — lote 098](reverse-engineering/catalogo/lote-098.md) · `docs/reverse-engineering/catalogo/lote-098.md`
- [Catálogo — lote 099](reverse-engineering/catalogo/lote-099.md) · `docs/reverse-engineering/catalogo/lote-099.md`
- [Catálogo — lote 801](reverse-engineering/catalogo/lote-801.md) · `docs/reverse-engineering/catalogo/lote-801.md`
- [Catálogo — lote 802](reverse-engineering/catalogo/lote-802.md) · `docs/reverse-engineering/catalogo/lote-802.md`
- [Catálogo — lote 803](reverse-engineering/catalogo/lote-803.md) · `docs/reverse-engineering/catalogo/lote-803.md`
- [Catálogo — lote 804](reverse-engineering/catalogo/lote-804.md) · `docs/reverse-engineering/catalogo/lote-804.md`
- [Catálogo — lote 805](reverse-engineering/catalogo/lote-805.md) · `docs/reverse-engineering/catalogo/lote-805.md`
- [Catálogo — lote 806](reverse-engineering/catalogo/lote-806.md) · `docs/reverse-engineering/catalogo/lote-806.md`
- [Catálogo — lote 807](reverse-engineering/catalogo/lote-807.md) · `docs/reverse-engineering/catalogo/lote-807.md`
- [Catálogo — lote 808](reverse-engineering/catalogo/lote-808.md) · `docs/reverse-engineering/catalogo/lote-808.md`
- [Catálogo — lote 809](reverse-engineering/catalogo/lote-809.md) · `docs/reverse-engineering/catalogo/lote-809.md`
- [Catálogo — lote 810](reverse-engineering/catalogo/lote-810.md) · `docs/reverse-engineering/catalogo/lote-810.md`
- [Catálogo — lote 811](reverse-engineering/catalogo/lote-811.md) · `docs/reverse-engineering/catalogo/lote-811.md`
- [Catálogo — lote 812](reverse-engineering/catalogo/lote-812.md) · `docs/reverse-engineering/catalogo/lote-812.md`
- [Catálogo — lote extra 02 (pedidos diretos)](reverse-engineering/catalogo/lote-extra-02.md) · `docs/reverse-engineering/catalogo/lote-extra-02.md`
- [Catálogo — lote extra 03 (pedidos diretos: relatórios completos e retriagem)](reverse-engineering/catalogo/lote-extra-03.md) · `docs/reverse-engineering/catalogo/lote-extra-03.md`
- [Catálogo — lote extra 04 (clonagem de sites)](reverse-engineering/catalogo/lote-extra-04.md) · `docs/reverse-engineering/catalogo/lote-extra-04.md`
- [mahanaicoach/ai-site-cloner — relatório espectro](reverse-engineering/catalogo/mahanaicoach__ai-site-cloner-report.md) · `docs/reverse-engineering/catalogo/mahanaicoach__ai-site-cloner-report.md`
- [memodb-io/memobase — relatório espectro](reverse-engineering/catalogo/memodb-io__memobase-report.md) · `docs/reverse-engineering/catalogo/memodb-io__memobase-report.md`
- [microsoft/agent-governance-toolkit — relatório espectro](reverse-engineering/catalogo/microsoft__agent-governance-toolkit-report.md) · `docs/reverse-engineering/catalogo/microsoft__agent-governance-toolkit-report.md`
- [microsoft/llmlingua — relatório espectro](reverse-engineering/catalogo/microsoft__llmlingua-report.md) · `docs/reverse-engineering/catalogo/microsoft__llmlingua-report.md`
- [mistralai/mistral-vibe — relatório espectro](reverse-engineering/catalogo/mistralai__mistral-vibe-report.md) · `docs/reverse-engineering/catalogo/mistralai__mistral-vibe-report.md`
- [mostlygeek/llama-swap — relatório espectro](reverse-engineering/catalogo/mostlygeek__llama-swap-report.md) · `docs/reverse-engineering/catalogo/mostlygeek__llama-swap-report.md`
- [open-multi-agent/open-multi-agent — relatório espectro](reverse-engineering/catalogo/open-multi-agent__open-multi-agent-report.md) · `docs/reverse-engineering/catalogo/open-multi-agent__open-multi-agent-report.md`
- [ordewell/ordewell — relatório espectro](reverse-engineering/catalogo/ordewell__ordewell-report.md) · `docs/reverse-engineering/catalogo/ordewell__ordewell-report.md`
- [primeintellect-ai/prime-agent — relatório espectro](reverse-engineering/catalogo/primeintellect-ai__prime-agent-report.md) · `docs/reverse-engineering/catalogo/primeintellect-ai__prime-agent-report.md`
- [QwenLM/Qwen-MM-Plugins — relatório espectro](reverse-engineering/catalogo/qwenlm__qwen-mm-plugins-report.md) · `docs/reverse-engineering/catalogo/qwenlm__qwen-mm-plugins-report.md`
- [shvmvrshny/memex — relatório espectro](reverse-engineering/catalogo/shvmvrshny__memex-report.md) · `docs/reverse-engineering/catalogo/shvmvrshny__memex-report.md`
- [smartcomputer-ai/agent-os — relatório espectro](reverse-engineering/catalogo/smartcomputer-ai__agent-os-report.md) · `docs/reverse-engineering/catalogo/smartcomputer-ai__agent-os-report.md`
- [temporalio/temporal — relatório espectro](reverse-engineering/catalogo/temporalio__temporal-report.md) · `docs/reverse-engineering/catalogo/temporalio__temporal-report.md`
- [topoteretes/cognee-rs — relatório espectro](reverse-engineering/catalogo/topoteretes__cognee-rs-report.md) · `docs/reverse-engineering/catalogo/topoteretes__cognee-rs-report.md`
- [triggerdotdev/trigger.dev — relatório espectro](reverse-engineering/catalogo/triggerdotdev__trigger.dev-report.md) · `docs/reverse-engineering/catalogo/triggerdotdev__trigger.dev-report.md`
- [zjunlp/lightrsi (TokenPilot) — relatório espectro](reverse-engineering/catalogo/zjunlp__lightrsi-report.md) · `docs/reverse-engineering/catalogo/zjunlp__lightrsi-report.md`
- [AppAgent](reverse-engineering/celular/AppAgent.md) · `docs/reverse-engineering/celular/AppAgent.md`
- [MobileAgent](reverse-engineering/celular/MobileAgent.md) · `docs/reverse-engineering/celular/MobileAgent.md`
- [Open-AutoGLM](reverse-engineering/celular/Open-AutoGLM.md) · `docs/reverse-engineering/celular/Open-AutoGLM.md`
- [android_world](reverse-engineering/celular/android_world.md) · `docs/reverse-engineering/celular/android_world.md`
- [Comparativo dos agentes de celular (2026-12-11)](reverse-engineering/celular/comparativo-agentes-celular-2026-12-11.md) · `docs/reverse-engineering/celular/comparativo-agentes-celular-2026-12-11.md`
- [midscene](reverse-engineering/celular/midscene.md) · `docs/reverse-engineering/celular/midscene.md`
- [mobile-mcp](reverse-engineering/celular/mobile-mcp.md) · `docs/reverse-engineering/celular/mobile-mcp.md`
- [mobile-use](reverse-engineering/celular/mobile-use.md) · `docs/reverse-engineering/celular/mobile-use.md`
- [mobilerun-portal](reverse-engineering/celular/mobilerun-portal.md) · `docs/reverse-engineering/celular/mobilerun-portal.md`
- [mobilerun](reverse-engineering/celular/mobilerun.md) · `docs/reverse-engineering/celular/mobilerun.md`
- [phone-use](reverse-engineering/celular/phone-use.md) · `docs/reverse-engineering/celular/phone-use.md`
- [Relatório de engenharia reversa por leitura: anthropics/claude-code-action](reverse-engineering/claude-code-action-report.md) · `docs/reverse-engineering/claude-code-action-report.md`
- [O que o Claude Code faz e o zylos ainda não faz (2026-12-03)](reverse-engineering/claude-code-paridade-2026-12-03.md) · `docs/reverse-engineering/claude-code-paridade-2026-12-03.md`
- [Relatório de engenharia reversa por leitura: nyldn/claude-octopus](reverse-engineering/claude-octopus-report.md) · `docs/reverse-engineering/claude-octopus-report.md`
- [Relatório de engenharia reversa por leitura: HKUDS/CLI-Anything](reverse-engineering/cli-anything-report.md) · `docs/reverse-engineering/cli-anything-report.md`
- [codegraph: relatório factual de engenharia reversa](reverse-engineering/codegraph-report.md) · `docs/reverse-engineering/codegraph-report.md`
- [CodeRabbit — análise para o zylos (2026-12-10)](reverse-engineering/coderabbit-2026-12-10.md) · `docs/reverse-engineering/coderabbit-2026-12-10.md`
- [CodeWiki: relatório factual de engenharia reversa](reverse-engineering/codewiki-report.md) · `docs/reverse-engineering/codewiki-report.md`
- [Codex (openai/codex): relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/codex-report.md) · `docs/reverse-engineering/codex-report.md`
- [Comparação do zylos com a nova leva de concorrentes (2026-12-01)](reverse-engineering/comparacao-zylos-2026-12-01.md) · `docs/reverse-engineering/comparacao-zylos-2026-12-01.md`
- [Comparação do zylos com a rodada de concorrentes de 2026-12-02](reverse-engineering/comparacao-zylos-2026-12-02.md) · `docs/reverse-engineering/comparacao-zylos-2026-12-02.md`
- [Achados do código do context-mode (mksglu/context-mode @143b33c, 2026-12-09, Elastic-2.0)](reverse-engineering/context-mode-achados-2026-12-09.md) · `docs/reverse-engineering/context-mode-achados-2026-12-09.md`
- [context-mode por completo: o que ainda falta no zylos depois da F44](reverse-engineering/context-mode-completo-2026-12-12.md) · `docs/reverse-engineering/context-mode-completo-2026-12-12.md`
- [context-mode, skills de prompt, guias do Notion e checklist dos 7 testes — o que o zylos deve aproveitar](reverse-engineering/context-mode-skills-guias-2026-12-09.md) · `docs/reverse-engineering/context-mode-skills-guias-2026-12-09.md`
- [Projetos do Claude × zylos (2026-12-08)](reverse-engineering/conversas-claude-2026-12-08.md) · `docs/reverse-engineering/conversas-claude-2026-12-08.md`
- [crewAI: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/crewai-report.md) · `docs/reverse-engineering/crewai-report.md`
- [Relatório de engenharia reversa por leitura: joschonarth/crm-system](reverse-engineering/crm-system-report.md) · `docs/reverse-engineering/crm-system-report.md`
- [Sala de reunião própria no zylos (base de ideias: CrossDesk)](reverse-engineering/crossdesk-sala-reuniao-2026-12-10.md) · `docs/reverse-engineering/crossdesk-sala-reuniao-2026-12-10.md`
- [Engenharia Reversa: langchain-ai/deepagents](reverse-engineering/deepagents-report.md) · `docs/reverse-engineering/deepagents-report.md`
- [Relatório de engenharia reversa por leitura: melgarafael/DeskcommCRM](reverse-engineering/deskcommcrm-report.md) · `docs/reverse-engineering/deskcommcrm-report.md`
- [dioxus: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/dioxus-report.md) · `docs/reverse-engineering/dioxus-report.md`
- [dsh-superagent (DeepSeek) e "Karpathy loop": o que o zylos deve construir](reverse-engineering/dsh-superagent-karpathy-loop-2026-12-09.md) · `docs/reverse-engineering/dsh-superagent-karpathy-loop-2026-12-09.md`
- [Relatório factual — affaan-m/ecc](reverse-engineering/ecc-report.md) · `docs/reverse-engineering/ecc-report.md`
- [Relatório: elephant-goldfish-model (EGM) × zylos-next (2026-12-10)](reverse-engineering/elephant-goldfish-model-2026-12-10.md) · `docs/reverse-engineering/elephant-goldfish-model-2026-12-10.md`
- [elephant-goldfish-model (EGM): relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/elephant-goldfish-model-report.md) · `docs/reverse-engineering/elephant-goldfish-model-report.md`
- [Encaixe 25.1n: hallmark, smithtune, raven, rerun e os demais](reverse-engineering/encaixe-25-1n-2026-12-02.md) · `docs/reverse-engineering/encaixe-25-1n-2026-12-02.md`
- [Produtos fechados: notas da pesquisa web (2026-12-01)](reverse-engineering/fechados-web-2026-12-01.md) · `docs/reverse-engineering/fechados-web-2026-12-01.md`
- [Concorrentes fechados — notas da web (rodada de 2026-12-02)](reverse-engineering/fechados-web-2026-12-02.md) · `docs/reverse-engineering/fechados-web-2026-12-02.md`
- [Fichas dos concorrentes — rodada do espectro de 2026-12-01](reverse-engineering/fichas-concorrentes-2026-12-01.md) · `docs/reverse-engineering/fichas-concorrentes-2026-12-01.md`
- [Fichas dos concorrentes — rodada do espectro de 2026-12-02](reverse-engineering/fichas-concorrentes-2026-12-02.md) · `docs/reverse-engineering/fichas-concorrentes-2026-12-02.md`
- [Relatório de engenharia reversa por leitura: firecrawl/firecrawl](reverse-engineering/firecrawl-report.md) · `docs/reverse-engineering/firecrawl-report.md`
- [Gemini CLI: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/gemini-cli-report.md) · `docs/reverse-engineering/gemini-cli-report.md`
- [goose / oi-kit: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/goose-report.md) · `docs/reverse-engineering/goose-report.md`
- [graphify: relatório factual de engenharia reversa](reverse-engineering/graphify-report.md) · `docs/reverse-engineering/graphify-report.md`
- [grok-build: descrição factual](reverse-engineering/grok-build-report.md) · `docs/reverse-engineering/grok-build-report.md`
- [Ideias do gstack e do pstack para o zylos (proposta F54, 2026-12-11)](reverse-engineering/gstack-pstack-2026-12-11.md) · `docs/reverse-engineering/gstack-pstack-2026-12-11.md`
- [PDFs 5 e 6: o que serve para o zylos (2026-12-10)](reverse-engineering/guias-claude-novidades-2026-12-10.md) · `docs/reverse-engineering/guias-claude-novidades-2026-12-10.md`
- [Engenharia Reversa: Hallmark v2.0.0](reverse-engineering/hallmark-report.md) · `docs/reverse-engineering/hallmark-report.md`
- [harness2 — relatório de engenharia reversa](reverse-engineering/harness2-report.md) · `docs/reverse-engineering/harness2-report.md`
- [herdr: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/herdr-report.md) · `docs/reverse-engineering/herdr-report.md`
- [Hermes Agent: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/hermes-agent-report.md) · `docs/reverse-engineering/hermes-agent-report.md`
- [hermes-mobile: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/hermes-mobile-report.md) · `docs/reverse-engineering/hermes-mobile-report.md`
- [icm-architect (RinDig): o que é e o que o zylos deve aproveitar](reverse-engineering/icm-architect-2026-12-09.md) · `docs/reverse-engineering/icm-architect-2026-12-09.md`
- [Integrações com Google, Meta e Telegram — o que existe e o que o zylos deve construir](reverse-engineering/integracoes-google-meta-telegram-2026-12-11.md) · `docs/reverse-engineering/integracoes-google-meta-telegram-2026-12-11.md`
- [Relatório de engenharia reversa por leitura: 1jehuang/jcode](reverse-engineering/jcode-report.md) · `docs/reverse-engineering/jcode-report.md`
- [Engenharia Reversa: LangChain Docs (langchain-ai/docs)](reverse-engineering/langchain-docs-report.md) · `docs/reverse-engineering/langchain-docs-report.md`
- [Engenharia Reversa: LangChainJS](reverse-engineering/langchainjs-report.md) · `docs/reverse-engineering/langchainjs-report.md`
- [Engenharia Reversa: LangGraph](reverse-engineering/langgraph-report.md) · `docs/reverse-engineering/langgraph-report.md`
- [Lições Extraídas de Engenharia Reversa — Consolidação Completa (31 Relatórios)](reverse-engineering/licoes-consolidadas-31-relatorios.md) · `docs/reverse-engineering/licoes-consolidadas-31-relatorios.md`
- [Engenharia Reversa: LangSmith Agent Lifecycle Workshop](reverse-engineering/lifecycle-workshop-report.md) · `docs/reverse-engineering/lifecycle-workshop-report.md`
- [7 links novos para o zylos (10/12/2026)](reverse-engineering/links-skills-2026-12-10.md) · `docs/reverse-engineering/links-skills-2026-12-10.md`
- [Relatório de engenharia reversa por leitura: Tencent/LoopForge](reverse-engineering/loopforge-report.md) · `docs/reverse-engineering/loopforge-report.md`
- [Relatório de engenharia reversa por leitura: mobile-dev-inc/maestro](reverse-engineering/maestro-report.md) · `docs/reverse-engineering/maestro-report.md`
- [mattpocock/skills: relatório factual de engenharia reversa](reverse-engineering/mattpocock-skills-report.md) · `docs/reverse-engineering/mattpocock-skills-report.md`
- [Relatório de engenharia reversa por leitura: lastmile-ai/mcp-agent](reverse-engineering/mcp-agent-report.md) · `docs/reverse-engineering/mcp-agent-report.md`
- [Relatório de engenharia reversa por leitura: activeing123/mcptoon](reverse-engineering/mcptoon-report.md) · `docs/reverse-engineering/mcptoon-report.md`
- [Relatório de engenharia reversa por leitura: arunv3rma/MeMo](reverse-engineering/memo-arunv3rma-report.md) · `docs/reverse-engineering/memo-arunv3rma-report.md`
- [Relatório de engenharia reversa por leitura: openverse-ai/MEMO](reverse-engineering/memo-openverse-report.md) · `docs/reverse-engineering/memo-openverse-report.md`
- [Relatório de engenharia reversa por leitura: MemTensor/memos-api-mcp](reverse-engineering/memos-api-mcp-report.md) · `docs/reverse-engineering/memos-api-mcp-report.md`
- [F41 — Mods do zylos (aprovada pelo Victor em 2026-12-06)](reverse-engineering/mods-claude-2026-12-06.md) · `docs/reverse-engineering/mods-claude-2026-12-06.md`
- [Relatório de engenharia reversa por leitura: SonicloudTech/mouse-mcp](reverse-engineering/mouse-mcp-report.md) · `docs/reverse-engineering/mouse-mcp-report.md`
- [NanoClaw: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/nanoclaw-report.md) · `docs/reverse-engineering/nanoclaw-report.md`
- [Relatório de engenharia reversa por leitura: h4ckf0r0day/obscura](reverse-engineering/obscura-report.md) · `docs/reverse-engineering/obscura-report.md`
- [Relatório de engenharia reversa por leitura: TencentCloud/Octop](reverse-engineering/octop-report.md) · `docs/reverse-engineering/octop-report.md`
- [Relatório de engenharia reversa por leitura: Osmantic/ODS](reverse-engineering/ods-report.md) · `docs/reverse-engineering/ods-report.md`
- [OpenBot (CopilotKit): relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/openbot-report.md) · `docs/reverse-engineering/openbot-report.md`
- [OpenClaw: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/openclaw-report.md) · `docs/reverse-engineering/openclaw-report.md`
- [opencode: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/opencode-report.md) · `docs/reverse-engineering/opencode-report.md`
- [Relatório de engenharia reversa por leitura: 0xranx/OpenContext](reverse-engineering/opencontext-report.md) · `docs/reverse-engineering/opencontext-report.md`
- [OpenDots — descrição factual (engenharia reversa por leitura de código)](reverse-engineering/opendots-report.md) · `docs/reverse-engineering/opendots-report.md`
- [OpenDuet: engenharia reversa factual](reverse-engineering/openduet-report.md) · `docs/reverse-engineering/openduet-report.md`
- [Relatório de engenharia reversa por leitura: SeeRay11/OpenFlow](reverse-engineering/openflow-report.md) · `docs/reverse-engineering/openflow-report.md`
- [OpenHuman: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/openhuman-report.md) · `docs/reverse-engineering/openhuman-report.md`
- [OpenMausBot: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/openmausbot-report.md) · `docs/reverse-engineering/openmausbot-report.md`
- [Relatório factual: CopilotKit/openmuse (produto "OpenFuse")](reverse-engineering/openmuse-report.md) · `docs/reverse-engineering/openmuse-report.md`
- [Relatório de engenharia reversa por leitura: mvschwarz/openrig](reverse-engineering/openrig-report.md) · `docs/reverse-engineering/openrig-report.md`
- [Relatório de engenharia reversa por leitura: tracer-cloud/opensre](reverse-engineering/opensre-report.md) · `docs/reverse-engineering/opensre-report.md`
- [openworker — a parte nova em Rust (harness/, skill de construtor, stt/) — 2026-12-09](reverse-engineering/openworker-harness-2026-12-09.md) · `docs/reverse-engineering/openworker-harness-2026-12-09.md`
- [Orca: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/orca-report.md) · `docs/reverse-engineering/orca-report.md`
- [Relatório de engenharia reversa por leitura: SoMarkAI/OXR](reverse-engineering/oxr-report.md) · `docs/reverse-engineering/oxr-report.md`
- [Relatório de engenharia reversa por leitura: pacote de método (backnotprop/pstack, caldoai/skills, mattpocock/skills, DeadInternetStudios/100x-engineer-skill, shadcn/improve)](reverse-engineering/pacote-metodo-report.md) · `docs/reverse-engineering/pacote-metodo-report.md`
- [Paperclip (paperclipai/paperclip): descrição factual](reverse-engineering/paperclip-report.md) · `docs/reverse-engineering/paperclip-report.md`
- [Papers e artigos de 2026-12-04: o que o zylos deve implementar](reverse-engineering/papers-2026-12-04.md) · `docs/reverse-engineering/papers-2026-12-04.md`
- [picoclaw: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/picoclaw-report.md) · `docs/reverse-engineering/picoclaw-report.md`
- [ponytail: relatório factual de engenharia reversa](reverse-engineering/ponytail-report.md) · `docs/reverse-engineering/ponytail-report.md`
- [Relatório de engenharia reversa por leitura: HKUDS/RAG-Anything](reverse-engineering/rag-anything-report.md) · `docs/reverse-engineering/rag-anything-report.md`
- [codex.md](reverse-engineering/rascunhos-ghost/codex.md) · `docs/reverse-engineering/rascunhos-ghost/codex.md`
- [Relatório de Engenharia Reversa: crewai](reverse-engineering/rascunhos-ghost/crewai.md) · `docs/reverse-engineering/rascunhos-ghost/crewai.md`
- [dioxus.md](reverse-engineering/rascunhos-ghost/dioxus.md) · `docs/reverse-engineering/rascunhos-ghost/dioxus.md`
- [Relatório de Engenharia Reversa: elephant-goldfish-model](reverse-engineering/rascunhos-ghost/elephant-goldfish-model.md) · `docs/reverse-engineering/rascunhos-ghost/elephant-goldfish-model.md`
- [gemini-cli.md](reverse-engineering/rascunhos-ghost/gemini-cli.md) · `docs/reverse-engineering/rascunhos-ghost/gemini-cli.md`
- [goose.md](reverse-engineering/rascunhos-ghost/goose.md) · `docs/reverse-engineering/rascunhos-ghost/goose.md`
- [herdr.md](reverse-engineering/rascunhos-ghost/herdr.md) · `docs/reverse-engineering/rascunhos-ghost/herdr.md`
- [hermes-agent.md](reverse-engineering/rascunhos-ghost/hermes-agent.md) · `docs/reverse-engineering/rascunhos-ghost/hermes-agent.md`
- [hermes-mobile.md](reverse-engineering/rascunhos-ghost/hermes-mobile.md) · `docs/reverse-engineering/rascunhos-ghost/hermes-mobile.md`
- [nanoclaw.md](reverse-engineering/rascunhos-ghost/nanoclaw.md) · `docs/reverse-engineering/rascunhos-ghost/nanoclaw.md`
- [Relatório de Engenharia Reversa: OpenBot](reverse-engineering/rascunhos-ghost/openbot.md) · `docs/reverse-engineering/rascunhos-ghost/openbot.md`
- [openclaw.md](reverse-engineering/rascunhos-ghost/openclaw.md) · `docs/reverse-engineering/rascunhos-ghost/openclaw.md`
- [opencode.md](reverse-engineering/rascunhos-ghost/opencode.md) · `docs/reverse-engineering/rascunhos-ghost/opencode.md`
- [Relatório de Engenharia Reversa — Repositório `openhuman`](reverse-engineering/rascunhos-ghost/openhuman.md) · `docs/reverse-engineering/rascunhos-ghost/openhuman.md`
- [orca.md](reverse-engineering/rascunhos-ghost/orca.md) · `docs/reverse-engineering/rascunhos-ghost/orca.md`
- [picoclaw.md](reverse-engineering/rascunhos-ghost/picoclaw.md) · `docs/reverse-engineering/rascunhos-ghost/picoclaw.md`
- [trustclaw.md](reverse-engineering/rascunhos-ghost/trustclaw.md) · `docs/reverse-engineering/rascunhos-ghost/trustclaw.md`
- [Relatório de Engenharia Reversa — ZeroClaw](reverse-engineering/rascunhos-ghost/zeroclaw.md) · `docs/reverse-engineering/rascunhos-ghost/zeroclaw.md`
- [Raven: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/raven-report.md) · `docs/reverse-engineering/raven-report.md`
- [Relatório por leitura: rerun-build/rerun (rodada de 2026-12-02)](reverse-engineering/rerun-build-report.md) · `docs/reverse-engineering/rerun-build-report.md`
- [Rodada de análise de 2026-12-03: comparação com o zylos e proposta F38](reverse-engineering/rodada-2026-12-03.md) · `docs/reverse-engineering/rodada-2026-12-03.md`
- [Ideias de 40 repositórios para o zylos (proposta F56, 2026-12-11)](reverse-engineering/rodada-40-repos-2026-12-11.md) · `docs/reverse-engineering/rodada-40-repos-2026-12-11.md`
- [01-StartupHakk_OpenMonoAgent.ai.md](reverse-engineering/rodada-40-repos/01-StartupHakk_OpenMonoAgent.ai.md) · `docs/reverse-engineering/rodada-40-repos/01-StartupHakk_OpenMonoAgent.ai.md`
- [02-agent-infra_sandbox.md](reverse-engineering/rodada-40-repos/02-agent-infra_sandbox.md) · `docs/reverse-engineering/rodada-40-repos/02-agent-infra_sandbox.md`
- [03-zed-industries_gpui.md](reverse-engineering/rodada-40-repos/03-zed-industries_gpui.md) · `docs/reverse-engineering/rodada-40-repos/03-zed-industries_gpui.md`
- [04-vercel-labs_ui.md](reverse-engineering/rodada-40-repos/04-vercel-labs_ui.md) · `docs/reverse-engineering/rodada-40-repos/04-vercel-labs_ui.md`
- [05-langbot-app_langbot.md](reverse-engineering/rodada-40-repos/05-langbot-app_langbot.md) · `docs/reverse-engineering/rodada-40-repos/05-langbot-app_langbot.md`
- [06-Dpro-at_Girru.md](reverse-engineering/rodada-40-repos/06-Dpro-at_Girru.md) · `docs/reverse-engineering/rodada-40-repos/06-Dpro-at_Girru.md`
- [07-agentverse-os_AgentVerse-OS.md](reverse-engineering/rodada-40-repos/07-agentverse-os_AgentVerse-OS.md) · `docs/reverse-engineering/rodada-40-repos/07-agentverse-os_AgentVerse-OS.md`
- [08-citrolabs_ego-lite.md](reverse-engineering/rodada-40-repos/08-citrolabs_ego-lite.md) · `docs/reverse-engineering/rodada-40-repos/08-citrolabs_ego-lite.md`
- [09-kalil0321_reverse-api-engineer.md](reverse-engineering/rodada-40-repos/09-kalil0321_reverse-api-engineer.md) · `docs/reverse-engineering/rodada-40-repos/09-kalil0321_reverse-api-engineer.md`
- [10-andrew-babo_muse4ai.md](reverse-engineering/rodada-40-repos/10-andrew-babo_muse4ai.md) · `docs/reverse-engineering/rodada-40-repos/10-andrew-babo_muse4ai.md`
- [11-Fission-AI_openspec.md](reverse-engineering/rodada-40-repos/11-Fission-AI_openspec.md) · `docs/reverse-engineering/rodada-40-repos/11-Fission-AI_openspec.md`
- [12-scoutapp_corral.md](reverse-engineering/rodada-40-repos/12-scoutapp_corral.md) · `docs/reverse-engineering/rodada-40-repos/12-scoutapp_corral.md`
- [13-keyuraghao_corral.md](reverse-engineering/rodada-40-repos/13-keyuraghao_corral.md) · `docs/reverse-engineering/rodada-40-repos/13-keyuraghao_corral.md`
- [14-walidboulanouar_loop-engineering.md](reverse-engineering/rodada-40-repos/14-walidboulanouar_loop-engineering.md) · `docs/reverse-engineering/rodada-40-repos/14-walidboulanouar_loop-engineering.md`
- [15-lamalab-org_corral.md](reverse-engineering/rodada-40-repos/15-lamalab-org_corral.md) · `docs/reverse-engineering/rodada-40-repos/15-lamalab-org_corral.md`
- [16-hnet-hnetgpt-hcli.md](reverse-engineering/rodada-40-repos/16-hnet-hnetgpt-hcli.md) · `docs/reverse-engineering/rodada-40-repos/16-hnet-hnetgpt-hcli.md`
- [17-agentscope-ai_QwenPaw.md](reverse-engineering/rodada-40-repos/17-agentscope-ai_QwenPaw.md) · `docs/reverse-engineering/rodada-40-repos/17-agentscope-ai_QwenPaw.md`
- [18-only-cli_oc.md](reverse-engineering/rodada-40-repos/18-only-cli_oc.md) · `docs/reverse-engineering/rodada-40-repos/18-only-cli_oc.md`
- [19-voltagent_voltagent.md](reverse-engineering/rodada-40-repos/19-voltagent_voltagent.md) · `docs/reverse-engineering/rodada-40-repos/19-voltagent_voltagent.md`
- [20-NVlabs_nanolize.md](reverse-engineering/rodada-40-repos/20-NVlabs_nanolize.md) · `docs/reverse-engineering/rodada-40-repos/20-NVlabs_nanolize.md`
- [21-trailhq_Trail-Code.md](reverse-engineering/rodada-40-repos/21-trailhq_Trail-Code.md) · `docs/reverse-engineering/rodada-40-repos/21-trailhq_Trail-Code.md`
- [22-microsoft_FreeHand.md](reverse-engineering/rodada-40-repos/22-microsoft_FreeHand.md) · `docs/reverse-engineering/rodada-40-repos/22-microsoft_FreeHand.md`
- [23-spencermarx_open-code-review.md](reverse-engineering/rodada-40-repos/23-spencermarx_open-code-review.md) · `docs/reverse-engineering/rodada-40-repos/23-spencermarx_open-code-review.md`
- [24-alibaba_open-code-review.md](reverse-engineering/rodada-40-repos/24-alibaba_open-code-review.md) · `docs/reverse-engineering/rodada-40-repos/24-alibaba_open-code-review.md`
- [25-crmne_zapfast.md](reverse-engineering/rodada-40-repos/25-crmne_zapfast.md) · `docs/reverse-engineering/rodada-40-repos/25-crmne_zapfast.md`
- [26-openvetta_open-vetta.md](reverse-engineering/rodada-40-repos/26-openvetta_open-vetta.md) · `docs/reverse-engineering/rodada-40-repos/26-openvetta_open-vetta.md`
- [27-croffasia_itsaplan.md](reverse-engineering/rodada-40-repos/27-croffasia_itsaplan.md) · `docs/reverse-engineering/rodada-40-repos/27-croffasia_itsaplan.md`
- [28-bingreeky_JIT.md](reverse-engineering/rodada-40-repos/28-bingreeky_JIT.md) · `docs/reverse-engineering/rodada-40-repos/28-bingreeky_JIT.md`
- [29-N1nEmAn_sapper-v2.md](reverse-engineering/rodada-40-repos/29-N1nEmAn_sapper-v2.md) · `docs/reverse-engineering/rodada-40-repos/29-N1nEmAn_sapper-v2.md`
- [30-PawanOsman_OpenCursor.md](reverse-engineering/rodada-40-repos/30-PawanOsman_OpenCursor.md) · `docs/reverse-engineering/rodada-40-repos/30-PawanOsman_OpenCursor.md`
- [31-KevRojo_Dulus.md](reverse-engineering/rodada-40-repos/31-KevRojo_Dulus.md) · `docs/reverse-engineering/rodada-40-repos/31-KevRojo_Dulus.md`
- [32-asymptote-labs_agent-beacon.md](reverse-engineering/rodada-40-repos/32-asymptote-labs_agent-beacon.md) · `docs/reverse-engineering/rodada-40-repos/32-asymptote-labs_agent-beacon.md`
- [33-joacod_self-context.md](reverse-engineering/rodada-40-repos/33-joacod_self-context.md) · `docs/reverse-engineering/rodada-40-repos/33-joacod_self-context.md`
- [34-XMUDeepLIT_Self-Context.md](reverse-engineering/rodada-40-repos/34-XMUDeepLIT_Self-Context.md) · `docs/reverse-engineering/rodada-40-repos/34-XMUDeepLIT_Self-Context.md`
- [35-Agoragentic_agoragentic-desktop.md](reverse-engineering/rodada-40-repos/35-Agoragentic_agoragentic-desktop.md) · `docs/reverse-engineering/rodada-40-repos/35-Agoragentic_agoragentic-desktop.md`
- [36-ai-openshell_openshell.md](reverse-engineering/rodada-40-repos/36-ai-openshell_openshell.md) · `docs/reverse-engineering/rodada-40-repos/36-ai-openshell_openshell.md`
- [37-joshbotz_contextOS-personal.md](reverse-engineering/rodada-40-repos/37-joshbotz_contextOS-personal.md) · `docs/reverse-engineering/rodada-40-repos/37-joshbotz_contextOS-personal.md`
- [38-cosmicstack-labs_mercury-agent-skills.md](reverse-engineering/rodada-40-repos/38-cosmicstack-labs_mercury-agent-skills.md) · `docs/reverse-engineering/rodada-40-repos/38-cosmicstack-labs_mercury-agent-skills.md`
- [Rodada de repositórios urgentes e novos concorrentes (02/12/2026)](reverse-engineering/rodada-urgentes-2026-12-02.md) · `docs/reverse-engineering/rodada-urgentes-2026-12-02.md`
- [Relatório de engenharia reversa por leitura: google-research/rrsi](reverse-engineering/rrsi-report.md) · `docs/reverse-engineering/rrsi-report.md`
- [rscode → zylos: o que vale copiar (análise de 2026-12-14)](reverse-engineering/rscode-2026-12-14.md) · `docs/reverse-engineering/rscode-2026-12-14.md`
- [ruflo: relatório factual de engenharia reversa](reverse-engineering/ruflo-report.md) · `docs/reverse-engineering/ruflo-report.md`
- [Relatório de engenharia reversa por leitura: RunMaestro/Maestro (AGPL-3.0: só ideias)](reverse-engineering/runmaestro-maestro-report.md) · `docs/reverse-engineering/runmaestro-maestro-report.md`
- [Relatório de engenharia reversa por leitura: erkamyaman/rust-anything](reverse-engineering/rust-anything-report.md) · `docs/reverse-engineering/rust-anything-report.md`
- [Relatório de engenharia reversa por leitura: zaakirio/rustyfile](reverse-engineering/rustyfile-report.md) · `docs/reverse-engineering/rustyfile-report.md`
- [Relatório de engenharia reversa por leitura: gelenmedya/rustyfiles](reverse-engineering/rustyfiles-report.md) · `docs/reverse-engineering/rustyfiles-report.md`
- [Relatório de engenharia reversa por leitura: deeplethe/sandstorm](reverse-engineering/sandstorm-report.md) · `docs/reverse-engineering/sandstorm-report.md`
- [Relatório de engenharia reversa por leitura: tomascupr/sandstorm](reverse-engineering/sandstorm-tomascupr-report.md) · `docs/reverse-engineering/sandstorm-tomascupr-report.md`
- [Relatório de engenharia reversa por leitura: yusufkaraaslan/Skill_Seekers](reverse-engineering/skill-seekers-report.md) · `docs/reverse-engineering/skill-seekers-report.md`
- [Relatório de engenharia reversa por leitura: slimtoolkit/slim](reverse-engineering/slim-report.md) · `docs/reverse-engineering/slim-report.md`
- [Engenharia Reversa: langchain-ai/smithtune](reverse-engineering/smithtune-report.md) · `docs/reverse-engineering/smithtune-report.md`
- [Análise do github/spec-kit para o zylos (2026-12-14)](reverse-engineering/spec-kit-2026-12-14.md) · `docs/reverse-engineering/spec-kit-2026-12-14.md`
- [Relatório de engenharia reversa por leitura: strands-agents/harness-sdk](reverse-engineering/strands-harness-sdk-report.md) · `docs/reverse-engineering/strands-harness-sdk-report.md`
- [Relatório de engenharia reversa por leitura: agent-substrate/substrate](reverse-engineering/substrate-report.md) · `docs/reverse-engineering/substrate-report.md`
- [superpowers: relatório factual de engenharia reversa](reverse-engineering/superpowers-report.md) · `docs/reverse-engineering/superpowers-report.md`
- [TokenEconomizer (Microsoft) — análise e proposta F52](reverse-engineering/tokeneconomizer-2026-12-10.md) · `docs/reverse-engineering/tokeneconomizer-2026-12-10.md`
- [Relatório de engenharia reversa por leitura: jwuthri-cloud/Tracely-ai](reverse-engineering/tracely-ai-report.md) · `docs/reverse-engineering/tracely-ai-report.md`
- [TrustClaw: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/trustclaw-report.md) · `docs/reverse-engineering/trustclaw-report.md`
- [Relatório: vercel/sandbox (descrição factual)](reverse-engineering/vercel-sandbox-report.md) · `docs/reverse-engineering/vercel-sandbox-report.md`
- [Relatório de engenharia reversa por leitura: Lemxy/WinRust](reverse-engineering/winrust-report.md) · `docs/reverse-engineering/winrust-report.md`
- [zeroclaw: relatório factual de engenharia reversa (lente de repositório)](reverse-engineering/zeroclaw-report.md) · `docs/reverse-engineering/zeroclaw-report.md`

## Cockpit v2 (redesenho)

Estudos e especificações do redesenho do cockpit.

- [APP_FLOW — Zylos Cockpit v2.0](cockpit-v2-redesign/APP_FLOW.md) · `docs/cockpit-v2-redesign/APP_FLOW.md`
- [APP_FLOW: Zylos Cockpit v2.1](cockpit-v2-redesign/APP_FLOW_v2.1.md) · `docs/cockpit-v2-redesign/APP_FLOW_v2.1.md`
- [Architecture — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/ARCHITECTURE.md) · `docs/cockpit-v2-redesign/ARCHITECTURE.md`
- [ASTRA-FASE2-LOG.md](cockpit-v2-redesign/ASTRA-FASE2-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE2-LOG.md`
- [Zylos Cockpit v2.0 — Fase 2: Layout Shell + Translucency](cockpit-v2-redesign/ASTRA-FASE2-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE2-PROMPT.md`
- [ASTRA-FASE3-LOG.md](cockpit-v2-redesign/ASTRA-FASE3-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE3-LOG.md`
- [Zylos Cockpit v2.0 — Fase 3: Spring Animation System](cockpit-v2-redesign/ASTRA-FASE3-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE3-PROMPT.md`
- [ASTRA-FASE4-LOG.md](cockpit-v2-redesign/ASTRA-FASE4-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE4-LOG.md`
- [Zylos Cockpit v2.0 — Fase 4: Inline Approval Cards (ADR-001)](cockpit-v2-redesign/ASTRA-FASE4-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE4-PROMPT.md`
- [ASTRA-FASE5-LOG.md](cockpit-v2-redesign/ASTRA-FASE5-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE5-LOG.md`
- [Zylos Cockpit v2.0 — Fase 5: VNC Stream + Fallback (ADR-003)](cockpit-v2-redesign/ASTRA-FASE5-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE5-PROMPT.md`
- [ASTRA-FASE6-LOG.md](cockpit-v2-redesign/ASTRA-FASE6-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE6-LOG.md`
- [Zylos Cockpit v2.0 — Fase 6: Command Palette (ADR-009)](cockpit-v2-redesign/ASTRA-FASE6-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE6-PROMPT.md`
- [ASTRA-FASE7-LOG.md](cockpit-v2-redesign/ASTRA-FASE7-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE7-LOG.md`
- [Zylos Cockpit v2.0 — Fase 7: AgentCard + Toast + Polish](cockpit-v2-redesign/ASTRA-FASE7-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE7-PROMPT.md`
- [ASTRA-FASE8-LOG.md](cockpit-v2-redesign/ASTRA-FASE8-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-FASE8-LOG.md`
- [Zylos Cockpit v2.0 — Fase 8: Acessibilidade + Performance](cockpit-v2-redesign/ASTRA-FASE8-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-FASE8-PROMPT.md`
- [ASTRA-LOG.md](cockpit-v2-redesign/ASTRA-LOG.md) · `docs/cockpit-v2-redesign/ASTRA-LOG.md`
- [Zylos Cockpit v2.0 Implementation — GPT Astra Prompt](cockpit-v2-redesign/ASTRA-PROMPT.md) · `docs/cockpit-v2-redesign/ASTRA-PROMPT.md`
- [Decisions — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/DECISIONS.md) · `docs/cockpit-v2-redesign/DECISIONS.md`
- [Design System — Zylos Cockpit v2.0](cockpit-v2-redesign/DESIGN_SYSTEM.md) · `docs/cockpit-v2-redesign/DESIGN_SYSTEM.md`
- [Design System: Zylos Cockpit v2.1](cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md) · `docs/cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md`
- [Evaluation — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/EVALUATION.md) · `docs/cockpit-v2-redesign/EVALUATION.md`
- [Handoff — Fase 1: Design System Unificado](cockpit-v2-redesign/HANDOFF_fase1.md) · `docs/cockpit-v2-redesign/HANDOFF_fase1.md`
- [Implementation Plan — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/IMPLEMENTATION_PLAN.md) · `docs/cockpit-v2-redesign/IMPLEMENTATION_PLAN.md`
- [Desempenho do wasm do cockpit: o que pesa e o que dá para ganhar](cockpit-v2-redesign/PERFORMANCE_WASM.md) · `docs/cockpit-v2-redesign/PERFORMANCE_WASM.md`
- [PRD — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/PRD.md) · `docs/cockpit-v2-redesign/PRD.md`
- [Zylos Cockpit v2.0 Redesign — Planning Artifacts](cockpit-v2-redesign/README.md) · `docs/cockpit-v2-redesign/README.md`
- [Security — Zylos Cockpit v2.0 Frontend](cockpit-v2-redesign/SECURITY.md) · `docs/cockpit-v2-redesign/SECURITY.md`
- [Testing — Zylos Cockpit v2.0 Redesign](cockpit-v2-redesign/TESTING.md) · `docs/cockpit-v2-redesign/TESTING.md`

## Histórico (arquivado)

Documentos de fases antigas, mantidos para consulta.

- [arquivo/](../arquivo/README.md) · `arquivo/README.md`
- [zylos-a2m](../arquivo/crates/zylos-a2m/README.md) · `arquivo/crates/zylos-a2m/README.md`
- [zylos-ag-ui](../arquivo/crates/zylos-ag-ui/README.md) · `arquivo/crates/zylos-ag-ui/README.md`
- [zylos-bot-system](../arquivo/crates/zylos-bot-system/README.md) · `arquivo/crates/zylos-bot-system/README.md`
- [zylos-brief](../arquivo/crates/zylos-brief/README.md) · `arquivo/crates/zylos-brief/README.md`
- [zylos-cerebelo](../arquivo/crates/zylos-cerebelo/README.md) · `arquivo/crates/zylos-cerebelo/README.md`
- [zylos-core](../arquivo/crates/zylos-core/README.md) · `arquivo/crates/zylos-core/README.md`
- [zylos-docker](../arquivo/crates/zylos-docker/README.md) · `arquivo/crates/zylos-docker/README.md`
- [zylos-learn](../arquivo/crates/zylos-learn/README.md) · `arquivo/crates/zylos-learn/README.md`
- [zylos-model-config](../arquivo/crates/zylos-model-config/README.md) · `arquivo/crates/zylos-model-config/README.md`
- [zylos-proof](../arquivo/crates/zylos-proof/README.md) · `arquivo/crates/zylos-proof/README.md`
- [zylos-resolver](../arquivo/crates/zylos-resolver/README.md) · `arquivo/crates/zylos-resolver/README.md`
- [zylos-router](../arquivo/crates/zylos-router/README.md) · `arquivo/crates/zylos-router/README.md`
- [zylos-soar](../arquivo/crates/zylos-soar/README.md) · `arquivo/crates/zylos-soar/README.md`
- [zylos-spaces](../arquivo/crates/zylos-spaces/README.md) · `arquivo/crates/zylos-spaces/README.md`
- [zylos-task-durability](../arquivo/crates/zylos-task-durability/README.md) · `arquivo/crates/zylos-task-durability/README.md`
- [zylos-templates](../arquivo/crates/zylos-templates/README.md) · `arquivo/crates/zylos-templates/README.md`
- [zylos-triage](../arquivo/crates/zylos-triage/README.md) · `arquivo/crates/zylos-triage/README.md`
- [ALMA.md](exemplos/bots/investigador/ALMA.md) · `docs/exemplos/bots/investigador/ALMA.md`
- [ALMA.md](exemplos/bots/pesquisa-profunda/ALMA.md) · `docs/exemplos/bots/pesquisa-profunda/ALMA.md`
- [ALMA.md](exemplos/bots/pesquisador-web/ALMA.md) · `docs/exemplos/bots/pesquisador-web/ALMA.md`
- [ALMA.md](exemplos/bots/programador/ALMA.md) · `docs/exemplos/bots/programador/ALMA.md`
- [ALMA.md](exemplos/bots/testador-mobile/ALMA.md) · `docs/exemplos/bots/testador-mobile/ALMA.md`
- [Commit convencional](exemplos/skills/codigo/commit-convencional/SKILL.md) · `docs/exemplos/skills/codigo/commit-convencional/SKILL.md`
- [Depurar uma falha](exemplos/skills/codigo/depurar-falha/SKILL.md) · `docs/exemplos/skills/codigo/depurar-falha/SKILL.md`
- [Escrever testes](exemplos/skills/codigo/escrever-testes/SKILL.md) · `docs/exemplos/skills/codigo/escrever-testes/SKILL.md`
- [Refatorar sem quebrar](exemplos/skills/codigo/refatorar-seguro/SKILL.md) · `docs/exemplos/skills/codigo/refatorar-seguro/SKILL.md`
- [Revisar o diff](exemplos/skills/codigo/revisar-diff/SKILL.md) · `docs/exemplos/skills/codigo/revisar-diff/SKILL.md`
- [Analytics — Benchmark de Performance (T11.10.8)](fase11-reports/analytics-benchmark.md) · `docs/fase11-reports/analytics-benchmark.md`
- [Relatório: Benchmark de sincronização CRDT (T11.9.7 / T11.9.8)](fase11-reports/crdt-sync-benchmark.md) · `docs/fase11-reports/crdt-sync-benchmark.md`
- [Lighthouse Baseline — Zylos Cockpit (T11.5.1)](fase11-reports/lighthouse-baseline.md) · `docs/fase11-reports/lighthouse-baseline.md`
- [Lighthouse Final — Zylos Cockpit (T11.5.7)](fase11-reports/lighthouse-final.md) · `docs/fase11-reports/lighthouse-final.md`
- [Lighthouse Mobile Performance — 2026-11-18](fase11-reports/lighthouse-mobile-2026-11-18.md) · `docs/fase11-reports/lighthouse-mobile-2026-11-18.md`
- [Relatório de Auditoria: Fases 4-6 do zylos-next](historico/FASE4-6_AUDIT_REPORT.md) · `docs/historico/FASE4-6_AUDIT_REPORT.md`
- [Gap Analysis: Master Plan Expandido vs Implementação Atual](historico/GAP_ANALYSIS_FASE7B_7C.md) · `docs/historico/GAP_ANALYSIS_FASE7B_7C.md`
- [Handoff da Fase 0 — Zylos-Next v6.0](historico/HANDOFF_0.md) · `docs/historico/HANDOFF_0.md`
- [Handoff da Fase 1 — Zylos-Next v6.0](historico/HANDOFF_1.md) · `docs/historico/HANDOFF_1.md`
- [HANDOFF — Fase 10: SOAR Engine (zylos-soar)](historico/HANDOFF_10.md) · `docs/historico/HANDOFF_10.md`
- [HANDOFF_2.md — Fase 2 (MEMORY_SYSTEM)](historico/HANDOFF_2.md) · `docs/historico/HANDOFF_2.md`
- [HANDOFF_3 — LIVE_COMM_SYSTEM → Fase 4](historico/HANDOFF_3.md) · `docs/historico/HANDOFF_3.md`
- [HANDOFF_4 — SANDBOX_ISOLATION → Fase 5](historico/HANDOFF_4.md) · `docs/historico/HANDOFF_4.md`
- [HANDOFF_5 — SKILLS_REGISTRY → Fase 6](historico/HANDOFF_5.md) · `docs/historico/HANDOFF_5.md`
- [HANDOFF_6 — LIVE_COMMUNICATION → Fase 7](historico/HANDOFF_6.md) · `docs/historico/HANDOFF_6.md`
- [HANDOFF_7 — Integração E2E e Release v1.0](historico/HANDOFF_7.md) · `docs/historico/HANDOFF_7.md`
- [Implementation Plan — Zylos-Next v6.0](historico/IMPLEMENTATION_PLAN.md) · `docs/historico/IMPLEMENTATION_PLAN.md`
- [Implementation Plan — Fase 8: Auditoria Externa Remediation](historico/IMPLEMENTATION_PLAN_FASE8.md) · `docs/historico/IMPLEMENTATION_PLAN_FASE8.md`
- [Índice Consolidado — Engenharia Reversa Zylos-Next](historico/REVERSE_ENGINEERING_INDEX.md) · `docs/historico/REVERSE_ENGINEERING_INDEX.md`
- [zylos-next: mapa do que existe, o que é de verdade e o que falta (29/11/2026)](historico/gap-analysis-2026-11-29.md) · `docs/historico/gap-analysis-2026-11-29.md`
- [Engenharia Reversa: Langflow vs Zylos-Next](historico/langflow-reverse-engineering-report.md) · `docs/historico/langflow-reverse-engineering-report.md`
- [Engenharia Reversa: Macro (macro-inc/macro)](historico/macro-reverse-engineering-report.md) · `docs/historico/macro-reverse-engineering-report.md`
- [Zylos v1.0.0](release-notes/v1.0.0.md) · `docs/release-notes/v1.0.0.md`
- [Zylos-Next Training Materials](training/TRAINING-MATERIALS.md) · `docs/training/TRAINING-MATERIALS.md`

## Outros documentos

Arquivos que ainda não têm seção própria.

- [O que o CÓRTEX tem que o zylos-next deveria ter](../analises/cortex-2026-12-01.md) · `analises/cortex-2026-12-01.md`
- [Como o CÓRTEX auditava e orquestrava, e o que levar para o zylos](../analises/cortex-auditoria-orquestracao-2026-12-02.md) · `analises/cortex-auditoria-orquestracao-2026-12-02.md`
- [APP_FLOW — F29 Celular](f29-celular/APP_FLOW.md) · `docs/f29-celular/APP_FLOW.md`
- [Arquitetura — F29 Celular](f29-celular/ARQUITETURA.md) · `docs/f29-celular/ARQUITETURA.md`
- [Decisões — F29 Celular (ADRs)](f29-celular/DECISOES.md) · `docs/f29-celular/DECISOES.md`
- [Plano de implementação — F29 Celular](f29-celular/PLANO.md) · `docs/f29-celular/PLANO.md`
- [PRD — F29 Celular (app Android ligado ao desktop e bots no celular)](f29-celular/PRD.md) · `docs/f29-celular/PRD.md`
- [Revisão A — juiz z-ai/glm-5.3 (GhostCLI), rodada 1](f29-celular/REVISAO-A.md) · `docs/f29-celular/REVISAO-A.md`
- [Revisão B — juiz gpt-6-astra (GhostCLI), lote B (29.B1–B6)](f29-celular/REVISAO-B.md) · `docs/f29-celular/REVISAO-B.md`
- [Revisão do lote C (juiz ≠ autor)](f29-celular/REVISAO-C.md) · `docs/f29-celular/REVISAO-C.md`
- [F29 etapa D: revisão independente](f29-celular/REVISAO-D.md) · `docs/f29-celular/REVISAO-D.md`
- [Segurança — F29 Celular (camada zero)](f29-celular/SEGURANCA.md) · `docs/f29-celular/SEGURANCA.md`
- [F29 etapa D: lista de tarefas pequenas](f29-celular/TAREFAS-D.md) · `docs/f29-celular/TAREFAS-D.md`
- [TESTES — F29 Celular](f29-celular/TESTES.md) · `docs/f29-celular/TESTES.md`
- [Como conferir o livro de evidências sem o zylos (F39.32)](formatos/evidencias-verificacao.md) · `docs/formatos/evidencias-verificacao.md`
- [Manual de comportamentos do zylos](manual-zylos/README.md) · `docs/manual-zylos/README.md`
- [Pós-incidentes](pos-incidentes/README.md) · `docs/pos-incidentes/README.md`
- [Rodada do red-team — 2026-12-13 (F58.15)](redteam/rodada-2026-12-13.md) · `docs/redteam/rodada-2026-12-13.md`
- [Registros de trilha por PR](trackrecord.d/README.md) · `docs/trackrecord.d/README.md`
