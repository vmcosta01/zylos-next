# 📚 Runbooks — Zylos-Next

**Última Atualização:** 25 de dezembro de 2026
**Cobertura:** Fase 0 → Fase 7, mais o Plano 100% (F14–F22, F27A)
**Estrutura:** 3 níveis por runbook (Senior / Pleno / Júnior)

O zylos-next é um sistema de agentes de IA em Rust, de uso pessoal de UMA pessoa que não programa. Ele roda no PC Windows dela: gateway local em `127.0.0.1:3000`, daemon, CLI `zylos`, cockpit web, desktop Tauri e app Android. Não existe equipe, plantão, Kubernetes, Helm, nuvem, staging ou produção separada. Os "níveis" dos runbooks são profundidade de leitura: quem não programa lê o **Nível Júnior** (passos com comandos exatos) e pode pedir ao próprio agente zylos para executar o procedimento.

---

## 🗂️ Índice de Runbooks

### Runbooks de Fase

| Fase | Arquivo | Crate(s) | Testes | Status |
|------|---------|----------|--------|--------|
| **0** | [`runbooks/fase0-core-foundation.md`](fase0-core-foundation.md) | Workspace Cargo, toolchain | ✅ | Completo |
| **1** | [`arquivo/operacao/runbooks/fase1-bot-system.md`](../arquivo/operacao/runbooks/fase1-bot-system.md) | `zylos-pensar` | 21/21 ✅ | Completo |
| **2** | [`runbooks/fase2-memory-system.md`](./fase2-memory-system.md) | `zylos-memory-system` | 28/28 ✅ | Completo |
| **3** | [`runbooks/fase3-live-comm.md`](./fase3-live-comm.md) | `zylos-live-comm`, `zylos-mobile` | 20/20 ✅ | Completo |
| **3** | [`runbooks/fase3-verification-proof.md`](./fase3-verification-proof.md) | `zylos-verification` | 42/42 ✅ | Completo |
| **4** | [`runbooks/fase4-sandbox-isolation.md`](./fase4-sandbox-isolation.md) | `zylos-sandbox`, `zylos-search-mcp` | 21/21 ✅ | Completo |
| **5** | [`runbooks/fase5-skills-registry.md`](./fase5-skills-registry.md) | `zylos-skills` | 107/107 ✅ | Completo |
| **6** | [`runbooks/fase6-live-communication.md`](./fase6-live-communication.md) | `zylos-live-comm`, `zylos-cockpit` | 60/60 ✅ | Completo |

### Runbooks de Sprint (Fase 4)

| Sprint | Arquivo | Tópico | Status |
|--------|---------|--------|--------|
| 4.2.1 | [`arquivo/operacao/runbooks/browser-headless-anti-detect.md`](../arquivo/operacao/runbooks/browser-headless-anti-detect.md) | Navegador headless | 7/7 ✅ |
| 4.2.2 | [`runbooks/webmcp-spec-compliance.md`](./webmcp-spec-compliance.md) | Conformidade WebMCP | 6/6 ✅ |
| 4.2.3 | [`runbooks/parallel-search-mcp.md`](./parallel-search-mcp.md) | Parallel Search MCP (`zylos-search-mcp`) | 8/8 ✅ |

### Runbooks de Crate/App Individual

| Componente | Arquivo | Tipo | Status |
|------------|---------|------|--------|
| `zylos-gateway` | [`runbooks/zylos-gateway.md`](./zylos-gateway.md) | App (API gateway) | ✅ |
| `zylos-browser` | [`runbooks/zylos-browser.md`](./zylos-browser.md) | Crate (navegador via CDP/WebMCP) | ✅ |
| `zylos-mobile` | [`runbooks/zylos-mobile.md`](./zylos-mobile.md) | Crate (Mobile MCP) | ✅ |
| `zylos-vlm-ocr` | [`runbooks/vlm-ocr-sidecar.md`](vlm-ocr-sidecar.md) | Crate (OCR sidecar) | ✅ |
| `zylos-swarm-orchestrator` | [`runbooks/zylos-swarm-orchestrator.md`](./zylos-swarm-orchestrator.md) | Crate (orquestração multi-agente) | ✅ |
| `zylos-goals` | [`runbooks/zylos-goals.md`](./zylos-goals.md) | Crate (OKR e milestones) | ✅ |
| `zylos-personalities` | [`runbooks/zylos-personalities.md`](./zylos-personalities.md) | Crate (personalidades de agentes) | ✅ |
| `zylos-egress` | [`runbooks/rb-zylos-egress.md`](./rb-zylos-egress.md) | Crate (verificador de egress) | ✅ |

### Runbooks do Plano 100% (F14–F22, desde 2026-11-29)

| Fase | Arquivo | Componentes | POPs | Status |
|------|---------|-------------|------|--------|
| **F14** Governança no laço | [`rb-zylos-governanca-agente.md`](./rb-zylos-governanca-agente.md) | `zylos-egress`, `zylos-agente`, livro (`livro.rs`), `zylos-cli evidencias` | [`pop-evidencias-verificacao-independente.md`](../playbooks/pop-evidencias-verificacao-independente.md) | ✅ (14.8 visual 🟡) |
| **F15** Aprovação única | [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md) | `zylos-approval`, rotas `/aprovacoes`, regras, prazo, lote, Sentinela | [`pop-approval-decide.md`](../playbooks/pop-approval-decide.md) | 🔵 (15.8 ⬜) |
| **F62** Vigia e sementes | [`rb-zylos-relogio-vigia.md`](./rb-zylos-relogio-vigia.md) | `zylos-relogio`, vigia de travamento no gateway e no daemon, testes com semente | — | 🔵 |
| **F17** Código sem Docker | [`rb-zylos-executores-codigo.md`](./rb-zylos-executores-codigo.md) | `zylos-sandbox` (executores WASM/Podman/WSL), `zylos-cli doutor` | [`pop-executor-wsl-preparar.md`](../playbooks/pop-executor-wsl-preparar.md) | ✅ |
| **F19** App desktop | [`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md) | `apps/zylos-desktop` (Tauri v2), atualizador, logs, diagnóstico, cofre, `computador.*` | [`pop-desktop-atualizacao.md`](../playbooks/pop-desktop-atualizacao.md), [`pop-desktop-controle-computador-emergencia.md`](../playbooks/pop-desktop-controle-computador-emergencia.md) | 🔵 36/42 |
| **F21** SOAR real | [`rb-zylos-soar.md`](./rb-zylos-soar.md) | `soar_api.rs` (incidentes, webhook HMAC, ações `soar.*`), `zylos-fluxos::expressao`, gatilho `incidente` | [`pop-soar-ligar-origem.md`](../playbooks/pop-soar-ligar-origem.md) | 🔵 auditoria pendente |
| **F22** Memória semântica | [`rb-zylos-memoria-semantica.md`](./rb-zylos-memoria-semantica.md) | `zylos-rag` (embeddings locais ou remotos, reordenador BM25, busca híbrida) | [`pop-memoria-trocar-modelo-reindexar.md`](../playbooks/pop-memoria-trocar-modelo-reindexar.md) | ✅ 88% top-5 |
| **F27A** Servidor MCP | [`rb-zylos-servidor-mcp.md`](./rb-zylos-servidor-mcp.md) | `zylos-mcp-servidor`, rota `/mcp`, `zylos-cli mcp` | [`pop-mcp-conectar-cliente.md`](../playbooks/pop-mcp-conectar-cliente.md) | 🟡 27.1–27.7 entregues |
| **F94** Arquivos do Office, PDF e design | [`rb-zylos-arquivos-office.md`](./rb-zylos-arquivos-office.md) | `zylos-pdf`, plugins `craft-*`, `documentos.*` | — | 🟡 |

Status de cada tarefa: [`docs/TRACKRECORD.md`](../docs/TRACKRECORD.md). Desenho: [`docs/PLANO-100.md`](../docs/PLANO-100.md).

Marcados como desatualizados por fases mais novas (nota no topo do arquivo): `zylos-desktop.md`, `zylos-desktop-fase8.md`, `desktop-installer-build.md`, `fase7b-task-durability.md`, `fase7c-external-patterns.md`, `rb-zylos-approval.md` (aponta para o F15), `soar-incident-response.md` e `fase6-soar-orchestration.md` (F21).

### Runbooks por assunto (F23 a F83, desde 2026-12-25)

Cada item do plano aponta o documento dele em [`docs/deriva/documentos-por-item.txt`](../docs/deriva/documentos-por-item.txt), conferido por `cargo xtask documentos`.

| Arquivo | Assunto |
|---------|---------|
| [`rb-zylos-chat.md`](./rb-zylos-chat.md) | conversa no cockpit e CLI: fila de orientações, editar/refazer, anexos, reações, não lidas, avisos, mensagens de erro ao usuário, resposta cortada |
| [`rb-zylos-projetos.md`](./rb-zylos-projetos.md) | projetos com coordenador (Empresa), conversas, subagentes, tarefas, check-ins, pedidos à pessoa |
| [`rb-zylos-modelos-e-gasto.md`](./rb-zylos-modelos-e-gasto.md) | provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento |
| [`rb-zylos-contexto.md`](./rb-zylos-contexto.md) | janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens |
| [`rb-zylos-retomada.md`](./rb-zylos-retomada.md) | checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz |
| [`rb-zylos-fluxos.md`](./rb-zylos-fluxos.md) | fluxos, gatilhos, rotinas, etapas com contrato, execução em leque |
| [`rb-zylos-spec.md`](./rb-zylos-spec.md) | especificar antes de programar, questionário, objetivo e plano |
| [`rb-zylos-agentes-externos.md`](./rb-zylos-agentes-externos.md) | delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório |
| [`rb-zylos-integracoes.md`](./rb-zylos-integracoes.md) | HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores |
| [`rb-zylos-mcp-cliente.md`](./rb-zylos-mcp-cliente.md) | usar servidores MCP de terceiros: instalar, aprovar, login, falhas |
| [`rb-zylos-rastreador.md`](./rb-zylos-rastreador.md) | raspagem, rastreio, pesquisa na web, pesquisa profunda |
| [`rb-zylos-mapa-codigo.md`](./rb-zylos-mapa-codigo.md) | mapa de código, LSP, revisão de código, modo programador, code mode |
| [`rb-zylos-mods.md`](./rb-zylos-mods.md) | mods do zylos |
| [`rb-zylos-respostas-ferramentas.md`](./rb-zylos-respostas-ferramentas.md) | o que as ferramentas devolvem ao bot: diferença depois de editar, serviço ligado, tempo esgotado, imagens |
| [`rb-zylos-skills.md`](./rb-zylos-skills.md) | skills: criar, instalar, quarentena, assinatura, varredura |
| [`rb-zylos-contratos-word.md`](./rb-zylos-contratos-word.md) | contratos em Word, minutas, comparação |
| [`rb-zylos-prazos-e-processos.md`](./rb-zylos-prazos-e-processos.md) | prazos, DJEN, processos, autos, sigilo, prescrição |
| [`rb-zylos-sala-reuniao.md`](./rb-zylos-sala-reuniao.md) | sala de reunião própria, cifragem, visitantes |
| [`rb-zylos-verificacao-visual.md`](./rb-zylos-verificacao-visual.md) | conferência visual de telas e do que foi entregue |
| [`rb-zylos-memoria-do-bot.md`](./rb-zylos-memoria-do-bot.md) | memória, fatos, perfil, notas, sincronização |
| [`rb-zylos-avaliacao-juizes.md`](./rb-zylos-avaliacao-juizes.md) | juízes, portão de regressão, bateria, experimentos, medição de harness |
| [`rb-zylos-controle-computador.md`](./rb-zylos-controle-computador.md) | controle do mouse, teclado e tela do PC |
| [`rb-zylos-cacador-noturno.md`](./rb-zylos-cacador-noturno.md) | caçador de falhas, laço noturno, zylos que melhora o próprio código |
| [`rb-zylos-risco-e-vazamento.md`](./rb-zylos-risco-e-vazamento.md) | risco de comandos, repositório hostil, segredos, recibos de saída, injeção |
| [`rb-zylos-motor-local.md`](./rb-zylos-motor-local.md) | modelo local e motor próprio, medições na placa |
| [`rb-zylos-multimodal.md`](./rb-zylos-multimodal.md) | imagem, vídeo, voz, OCR, checagens de material |

### Runbooks Específicos de Task

| Task | Arquivo | Tópico | Status |
|------|---------|--------|--------|
| VLM OCR | [`runbooks/vlm-ocr-sidecar.md`](./vlm-ocr-sidecar.md) | Parser SVG + motor OCR | 17/17 ✅ |

---

## 🎯 Como Usar Este Índice

### Se você é a pessoa que usa o zylos (não programa)
Comece pelo **Nível Júnior** de cada runbook. Lá cada passo diz o que fazer, o comando exato (na CLI `zylos` ou no `cargo`) e o que se espera ver. Pode também pedir ao próprio agente zylos: "siga o runbook X, nível júnior". Se um comando não existir, o runbook diz "não existe ainda" em vez de inventar.

### Se você está mantendo o sistema (você ou o agente)
O **Nível Pleno** traz comandos de build e teste (`cargo test -p <crate>`, `cargo xtask <tarefa>`), variáveis `ZYLOS_*` e checklists. O **Nível Senior** explica as decisões de arquitetura, alternativas rejeitadas e trade-offs — leia quando algo parecer estranho antes de mudar.

---

## 🔗 Dependências Entre Fases

```
Fase 0 (Foundation)
↓
Fase 1 (zylos-pensar) ─────────────────────┐
↓·····································│
Fase 2 (zylos-memory-system) ←─────────────┤
↓·····································│
Fase 3 (zylos-verification) ←──────────────┤
↓·····································│
Fase 4 (zylos-sandbox) ←───────────────────┘
```

**Regra:** cada fase depende da anterior estar completa e auditada. Não pule fases.

---

## 📋 Convenções

### Estrutura de Cada Runbook
Todo runbook segue exatamente esta estrutura (skill `runbook-builder`):
1. **Visão Geral** — contexto para todos os níveis
2. **Nível Senior** — arquitetura, decisões, benchmarks
3. **Nível Pleno** — comandos de build/teste, variáveis de ambiente, checklists
4. **Nível Júnior** — execução guiada passo a passo, glossário, quando pedir ajuda
5. **Referências Cruzadas** — links para o plano, o playbook pai e o SOAR (quando houver)

### Nomenclatura
- Runbooks de fase: `fase{N}-{nome-sistema}.md`
- Runbooks de crate/app: `zylos-{crate}.md` ou `rb-zylos-{tema}.md`
- Runbooks de task: `{nome-tarefa}.md`
- Auditorias: `evals/audits/fase{N}-audit{-v2}.md`

### Status
- ✅ Completo — runbook escrito e validado
- ⏳ Pendente — runbook escrito, mas auditoria ou testes faltando
- ❌ Bloqueado — dependência externa não resolvida

---

## 📊 Métricas Globais

| Métrica | Valor |
|---------|-------|
| Runbooks de fase | 8 |
| Runbooks de sprint | 3 |
| Runbooks de crate/app | 8 |
| Runbooks do plano 100% | 7 (F14–F22, F27A) |
| Runbooks por assunto | 25 |
| Runbooks de task | 1 |
| **Total neste índice** | **52** |
| Apps documentados | 4 (`zylos-gateway`, `zylos-cli`, `zylos-daemon`, `zylos-cockpit`, via runbooks próprios e de fase) |
| Níveis de profundidade | 3 (Senior/Pleno/Júnior) |
| Total de testes cobertos | 280+ |

---

## 🔄 Manutenção

Atualize este índice sempre que:
- Um novo runbook for criado (na mesma sessão, pela skill `runbook-builder`)
- Uma fase for concluída ou revisada
- Os números de testes mudarem

Depois de editar, rode `cargo xtask indice` (recarrega o índice de documentos) e `cargo xtask links` (confere os links relativos; também roda em `cargo test -p xtask`). O documento novo entra em `docs/INDICE.md`.

---

## 🔗 Playbooks e POPs Relacionados

Runbooks são guias operacionais ("como fazer"). As decisões ficam nos playbooks e os procedimentos padronizados nos POPs de `playbooks/`. Os POPs citados nas tabelas acima são os vínculos atuais. Todo runbook de troubleshooting deve apontar o playbook pai correspondente, e todo runbook de crate deve apontar seu POP, quando existir.

---

## ⚠️ Gaps Conhecidos

Componentes antes listados como stub estão implementados e testados:

- ✅ `zylos-swarm-orchestrator` — decomposição de tarefas, DAG de dependências, agendamento
- ✅ `zylos-goals` — modelo OKR, milestones, watchers cron, log de auditoria
- ✅ `zylos-personalities` — taxonomia de divisões, estilos de comunicação, traços
- ✅ `zylos-search-mcp` — fan-out paralelo, merge por score, dedupe por URL; provedores reais em `reais.rs` (SearXNG padrão em `http://127.0.0.1:8888`, configurado por `ZYLOS_BUSCA_PROVEDORES` e `ZYLOS_SEARXNG_URL`)

Quem confere a cobertura: `cargo xtask cobertura` (todo pacote tem documento; exceções em `docs/deriva/sem-runbook.txt`) e `cargo xtask documentos` (todo item do plano com código aponta o documento dele).
