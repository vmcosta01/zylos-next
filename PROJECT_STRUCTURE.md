# Estrutura do Projeto — Zylos-Next

Atualizado em 2026-12-01 · base master 82a7f56 (com o #80, F16)

> Mapa do repositório como ele está em 82a7f56, conferido com `ls` e `cargo metadata`. A versão
> de 2026-11-05 listava 8 crates e 3 apps; hoje o workspace tem **64 pacotes**: 55 crates em
> `crates/`, 5 apps (`zylos-gateway`, `zylos-cli`, `zylos-daemon`, `zylos-cockpit`,
> `zylos-desktop/src-tauri`), o E2E do desktop (`apps/zylos-desktop/e2e`), `tests/zylos-e2e`,
> `examples` e `xtask`. Ver [ARCHITECTURE.md](./ARCHITECTURE.md) e [AGENTS.md](./AGENTS.md).

## 1. Mapeamento para a estrutura do Conceito #21

O manifesto pede `src/agents`, `src/memory`, `src/workflows`, `src/tools`, `src/evaluation`,
`src/app`, `config`, `scripts`, `docs`. Num workspace Cargo essas pastas viram **crates**; a
separação memória × lógica do agente é feita por fronteira de crate.

| Pasta do Conceito #21 | Onde mora no zylos | Propósito |
|---|---|---|
| `src/agents/` | `crates/zylos-agente`, `crates/zylos-pensar`, `crates/zylos-personalities`, `crates/zylos-empresa` | Laço do agente, governança no laço, subagentes; provedores e definição de bots; personas; empresa de bots |
| `src/memory/` | `crates/zylos-rag`, `crates/zylos-memory-system`, `crates/zylos-memory-sync` | Busca semântica e híbrida (ONNX, `sqlite-vec`); memória do gateway; sincronização |
| `src/workflows/` | `crates/zylos-fluxos`, `crates/zylos-soar`, `crates/zylos-swarm-orchestrator` | Fluxos visuais; SOAR (casca até a F21); enxame/votação/debate |
| `src/tools/` | `crates/zylos-ferramentas`, `crates/zylos-sandbox`, `crates/zylos-browser`, `crates/zylos-rastreador`, `crates/zylos-search-mcp`, `crates/zylos-vlm-ocr`, `crates/zylos-integrations` | Registro de ferramentas e `Perfil`; executores de código; navegador; rastreador; busca; OCR; integrações SaaS |
| `src/evaluation/` | `zylos-agente::avaliacao`, `evals/`, `crates/zylos-independent-verifier`, `crates/zylos-verification` | Datasets e experimentos; avaliação de RAG (200 perguntas); verificador independente `zylos-verificar` |
| (governança) | `crates/zylos-egress`, `crates/zylos-evidence-ledger`, `crates/zylos-approval`, `crates/zylos-vault`, `crates/zylos-auth` | Egress e injeção; livro de evidências; aprovação canônica; cofre; JWT e papéis |
| `src/app/` | `apps/zylos-gateway`, `apps/zylos-cockpit`, `apps/zylos-desktop`, `apps/zylos-cli`, `apps/zylos-daemon` | Servidor, interface web, app desktop, CLI, daemon (casca até a F20) |
| `config/` | não há pasta única: `.env.example`, `deny.toml`, `rust-toolchain.toml`, `apps/zylos-desktop/src-tauri/tauri.conf.json`, `apps/zylos-cockpit/Trunk.toml`, `docker-compose.yml`, `helm/` | Configuração; em tempo de execução a configuração fica em `~/.zylos/` e na pasta de dados do desktop |
| `scripts/` | `xtask/` (Rust: `migrar-skills`, `icones`, `wasm-peso`, `capturas`) e `scripts/` | Automações. Scripts `.sh`/`.ps1` restantes em `scripts/`; a regra "tudo em Rust" (13.10) levou as ferramentas de desenvolvimento para o `xtask` |
| `docs/` | `docs/` + documentos canônicos na raiz | Documentação |

## 2. Árvore de diretórios (nível de propósito)

```
zylos-next/
├── Cargo.toml              # workspace (resolver 2), versão 1.0.0, rust-version 1.82
├── Cargo.lock
├── rust-toolchain.toml     # stable + clippy + rustfmt + rust-analyzer; alvo wasm32-unknown-unknown
├── deny.toml               # cargo deny (licenças e RUSTSEC), exceções com motivo
├── .env.example            # nomes das variáveis, sem valores
├── Dockerfile, docker-compose.yml
├── .github/workflows/      # ci, desktop-e2e, noturno, release, deploy-preview, deploy-prod, integrations-sandbox
│
├── PRD.md  ARCHITECTURE.md  SECURITY.md  PROJECT_STRUCTURE.md  DESIGN_SYSTEM.md
├── AGENTS.md  RULES.md  APP_FLOW.md  TESTING.md  EVALUATION.md
├── MEMORY.md  DECISIONS.md  TASKS.md  PLAYBOOK.md  CHANGELOG.md  README.md  LICENSE
│
├── apps/
│   ├── zylos-gateway/      # Axum; src/*_api.rs por área, livro.rs, caixa_aprovacoes.rs, api_auth.rs, local_guard.rs
│   ├── zylos-cockpit/      # Leptos 0.7 CSR + Trunk; src/, styles/, sw.js e extras-loader.js (exceção da regra Rust)
│   ├── zylos-desktop/
│   │   ├── src-tauri/      # Tauri v2: gateway.rs (sidecar), bandeja, notificacoes, deep_link, atalhos,
│   │   │                   # segredos (keyring), atualizacao, backup_gateway, diagnostico, computador/
│   │   └── e2e/            # E2E do app instalado (desktop-e2e.yml)
│   ├── zylos-cli/          # main.rs + doutor, evidencias, executar, avaliar, rastrear, mobile, http
│   └── zylos-daemon/       # casca (F20)
│
├── crates/                 # 39 crates zylos-* (lista e dono na §3)
├── arquivo/                # crates e módulos sem dono tirados do workspace na F24 (README explica)
├── examples/               # 9 exemplos que compilam e rodam no CI + tests/regras.rs (detector de simulação)
├── tests/zylos-e2e/        # testes de ponta a ponta do workspace
├── xtask/                  # ferramentas de desenvolvimento em Rust
├── scripts/                # scripts restantes e simulados_permitidos.txt
├── skills/                 # index.json, schemas/, skills de exemplo, GLOSSARY.md
├── specs/                  # DESIGN.md, GOAL-CONTRACT.md, COMMUNICATION-CONTRACT.md, SECURITY-MODEL.md
├── evals/                  # audits/, benchmarks/, judges/, rag/ (25 docs, 200 perguntas)
├── docs/                   # PLANO.md, PLANO-100.md, TRACKRECORD.md, ADRs, guias, reverse-engineering/
├── playbooks/  runbooks/   # procedimentos operacionais
├── reports/                # auditorias e relatórios externos
├── deploy/reverse-proxy/   # exemplo de proxy reverso
└── helm/zylos-gateway/     # chart do gateway [VERIFICAR se está em uso]
```

## 3. Crates: quem usa cada um

Conferido com `cargo metadata --no-deps` (dependências normais, sem `dev-dependencies`) a partir
dos cinco apps.

**Usados por algum app (35):** `zylos-adapters`, `zylos-agent-shield`, `zylos-agente`,
`zylos-analytics`, `zylos-approval`, `zylos-audit-log` (desde o #80, auditoria de acesso), `zylos-auth`, `zylos-browser`, `zylos-browser-takeover`,
`zylos-channels`, `zylos-computer-view`, `zylos-egress`, `zylos-empresa`,
`zylos-evidence-ledger`, `zylos-ferramentas`, `zylos-fluxos`, `zylos-goals`,
`zylos-integrations`, `zylos-live-comm`, `zylos-mcp-servidor` (F27.1), `zylos-memory-sync`, `zylos-memory-system`,
`zylos-pensar`, `zylos-personalities`, `zylos-rag`, `zylos-rastreador`, `zylos-sandbox`,
`zylos-search-mcp`, `zylos-sentinel`, `zylos-skills`, `zylos-soar`, `zylos-swarm-orchestrator`,
`zylos-vault`, `zylos-verification`, `zylos-vlm-ocr`.

**Reservados (3), sem dono mas com tarefa que vai ligá-los:** `zylos-router` (25.1k),
`zylos-panel` (25.1e), `zylos-mobile` (25.3 e F29). `zylos-hermes-adapter` foi apagado na
F27.7 (perfil Hermes do servidor MCP).
`zylos-independent-verifier` tem dono por ser o binário `zylos-verificar` (14.10).

**Arquivados (16) na F24:** em `arquivo/crates/`, fora do workspace: `zylos-a2m`, `zylos-ag-ui`,
`zylos-bot-system`, `zylos-brief`, `zylos-browser-persistent`, `zylos-cerebelo`, `zylos-core`,
`zylos-docker`, `zylos-learn`, `zylos-model-config`, `zylos-proof`, `zylos-resolver`,
`zylos-spaces`, `zylos-task-durability`, `zylos-templates`, `zylos-triage`. Destino de cada um
em [arquivo/README.md](arquivo/README.md). O teste `examples/tests/arquitetura.rs` impede que
volte a existir crate sem dono no workspace.

## 4. Dependências entre apps e crates (diretas)

```
zylos-gateway  → zylos-agente, zylos-pensar, zylos-ferramentas, zylos-approval, zylos-egress,
                 zylos-evidence-ledger, zylos-vault, zylos-auth, zylos-rag, zylos-fluxos,
                 zylos-empresa, zylos-rastreador, zylos-channels, zylos-computer-view, zylos-live-comm,
                 zylos-memory-system, zylos-soar, zylos-sentinel, zylos-analytics, zylos-skills, ...
zylos-cli      → zylos-evidence-ledger, zylos-ferramentas, zylos-rag, zylos-rastreador, zylos-sandbox
zylos-desktop  → zylos-egress  (fala com o gateway por HTTP; cockpit vem de apps/zylos-cockpit/dist)
zylos-cockpit  → nenhum crate zylos-* (fala com o gateway por HTTP/SSE)
zylos-daemon   → nenhum crate zylos-*
zylos-agente   → zylos-ferramentas, zylos-pensar, zylos-egress
zylos-ferramentas → zylos-sandbox, zylos-rag e zylos-memory-system (feature `memoria`), ...
```

Lista completa do gateway: `apps/zylos-gateway/Cargo.toml`. As linhas com `...` são parciais de
propósito; a fonte é o `Cargo.toml` de cada pacote.

## 5. Convenções de Organização
- **Crates:** `crates/zylos-<nome>/`; nomes novos em português são a regra nas fases recentes
  (`zylos-agente`, `zylos-ferramentas`, `zylos-pensar`, `zylos-fluxos`).
- **Apps:** binários em `apps/zylos-<nome>/`.
- **Tudo em Rust:** código de sistema novo só em Rust; exceções na regra 7 do TRACKRECORD.
- **Simulação:** nada de `sample_*`/placeholder fora de `#[cfg(test)]`, salvo o listado em
  `scripts/simulados_permitidos.txt` com motivo e issue; conferido por `examples/tests/regras.rs`.
- **Docs:** documentos canônicos do manifesto na raiz; andamento só no `docs/TRACKRECORD.md`.

## 6. O que falta (planejado)
- F24: destino dos 21 crates sem dono e teste de arquitetura "nenhum crate sem dono" (24.3).
- F18.1: diretório de dados único (hoje há caminhos `data/*.db` relativos e `~/.zylos/`).
- F20: `apps/zylos-daemon` virar serviço do sistema.
- F27: crate novo `zylos-acp` (27.15) — ainda não existe.

## Referências
- [Manifesto, Conceito #21](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) · [ARCHITECTURE.md](./ARCHITECTURE.md) · [AGENTS.md](./AGENTS.md)
- [DECISIONS.md](./DECISIONS.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md) · [docs/PLANO-100.md](docs/PLANO-100.md)
