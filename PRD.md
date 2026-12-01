# Product Requirements Document — Zylos-Next

Atualizado em 2026-12-01 · base master 82a7f56 (com o #80, F16)

> Este PRD descreve o produto **como ele é hoje** (release v1.0.0 + fases F13 a F28 do
> [plano 100%](docs/PLANO-100.md)) e o que falta para a 2.0. O andamento de cada tarefa vem do
> [TRACKRECORD](docs/TRACKRECORD.md), que é a fonte única de status; quando este documento e o
> TRACKRECORD divergirem, vale o TRACKRECORD. A versão anterior (v6.0, 2026-11-05) descrevia
> "6 sistemas core" e metas que o código nunca mediu; o que dela ainda é verdade foi mantido.

## 1. Visão do Produto

Zylos-Next é uma **plataforma de agentes escrita em Rust** que roda na máquina do usuário: um
gateway HTTP (Axum) com o laço do agente, um cockpit web (Leptos/WASM), uma CLI, um app desktop
(Tauri v2) e um daemon. O diferencial que o produto vende é **governança no laço**: toda chamada
de ferramenta passa por esquema → governança (egress) → aprovação humana → ferramenta, e vira uma
entrada assinada num livro de evidências persistente.

**Problema a resolver.** Os ecossistemas de agentes que o Victor usa (Hermes, CrewAI, LangGraph,
OpenHands) dependem de runtimes Python/Node, não têm aprovação humana única nem evidência
verificável de cada ação, e no Windows exigem Docker para executar código. O Zylos resolve isso
com binários Rust, aprovação e evidência nativas e execução de código sem Docker (WASM).

**Regra de produto "tudo em Rust"** (Victor, 2026-11-29; TRACKRECORD regra 7): todo código do
sistema é Rust. Exceções: código que os bots executam como convidado, a cola mínima do navegador
para carregar o WASM do cockpit (`sw.js`, `extras-loader.js`) e scripts que rodam concorrentes
em benchmarks.

## 2. Target Users Específicos

### Persona 1: Victor Costa — operador único, no Windows
- **Dor:** precisa delegar tarefas a bots sem perder o controle do que sai da máquina, sem
  instalar Docker/Python/Node, e com prova do que cada bot fez.
- **Comportamento atual:** usa o Zylos no próprio PC (`C:\Users\Paulo\zylos-next`), pelo app
  desktop e pela CLI, com provedores remotos e locais; usa Claude Code e Hermes em paralelo.
- **Consequência para o produto:** Windows é plataforma de primeira classe (job de CI Windows
  desde o F13.1); o aviso do SmartScreen é aceito porque o sistema é, por enquanto, só para uso
  dele (decisão 2 do TRACKRECORD).

### Persona 2: equipe pequena que roda o gateway como servidor (3 a 10 pessoas)
- **Dor:** precisa de vários usuários com papéis, isolamento por tenant e trilha de auditoria.
- **Comportamento atual:** a F16 está **no master desde o #80**: identidade em todo pedido,
  tenant e dono em execuções, threads, fluxos e demais stores, arquivos e cofre por tenant, tokens
  pessoais, cotas e auditoria de acesso (ver [SECURITY.md](./SECURITY.md) §3.0). **O isolamento
  por tenant é feito handler a handler; NÃO está garantido até a `f16-audit.md` e a `-v2`
  APPROVED.** Exceções conhecidas: computer-view inteiro, REST e WS (entrada remota e captura na
  máquina da instalação; `admin` de qualquer tenant assume a entrada, qualquer identidade vê a
  tela); `/api/v1/events` e `/api/v1/ws`, barramento global sem tenant; relay do computer-view
  esgotável com `session_id` inventado. A F16 não está "concluída" pelas regras do AGENTS.md. Limite que continua valendo: o `local_guard`
  recusa `Host` que não seja desta máquina, então o gateway exposto na rede ainda depende de
  como o proxy reescreve o `Host` [VERIFICAR].

## 3. Features Core

Estado conforme o TRACKRECORD em 2026-12-01. Fluxos do usuário: [APP_FLOW.md](./APP_FLOW.md).

| # | Feature | Onde mora | Estado |
|---|---|---|---|
| 1 | Laço do agente (pensar → ferramenta → observar), limites de passos/tempo/custo, plano, subagentes, modelo reserva | `crates/zylos-agente` | v1.0 |
| 2 | Execução durável: checkpoint em SQLite a cada passo, retomada após queda, bifurcar | `zylos-agente::duravel`, rotas `/execucoes` | v1.0; testes de caos com `kill -9` (13.8 ✅) |
| 3 | Governança no laço: trait `Governanca`, egress que varre argumentos de ferramentas que enviam dados para fora, detector de injeção no resultado, livro de evidências Ed25519 persistente, verificador independente (`zylos-verificar`) | `zylos-agente::governanca`, `zylos-egress`, `zylos-evidence-ledger`, `zylos-independent-verifier`, `apps/zylos-gateway/src/livro.rs` | F14: 9 de 10 ✅; 14.8 (painel do livro no cockpit) 🟡 aguarda conferência visual |
| 4 | Aprovação única: tipo canônico `zylos-approval`, rotas `/api/v1/aprovacoes`, regras lembradas, prazo e escalonamento, lote por equivalência | `crates/zylos-approval`, `caixa_aprovacoes.rs`, `approvals_api.rs` | F15: 8 de 9 ✅; 15.8 (aprovação fora do cockpit) ⬜ |
| 4b | Identidade e tenant: `Identidade { tenant, dono, papeis }` em todo pedido `/api/v1` não público; filtro por tenant aplicado handler a handler, **sem garantia de isolamento até a `f16-audit.md` e a `-v2` APPROVED**. Exceções conhecidas: computer-view inteiro, REST `/computer-view/sessions` e WS `/ws/computer-view/:session_id` (entrada e captura na máquina da instalação; `admin` de qualquer tenant assume a entrada, qualquer identidade vê a tela); `/api/v1/events` e `/api/v1/ws` (`zylos-live-comm`), barramento global sem tenant; relay do computer-view esgotável com `session_id` inventado (SECURITY §3.0). Também: arquivos e cofre por tenant, tokens pessoais `zyl_pat_` (`/api/v1/tokens`, `zylos-cli login`), cotas (`/api/v1/cotas`), auditoria de acesso (`/api/v1/auditoria`) | `apps/zylos-gateway/src/{identidade,tokens_pessoais,cofre_tenant,cotas,auditoria}.rs`, `crates/zylos-audit-log/src/acesso.rs` | F16: 9 de 9 ✅ e 3 aceites [x] no master desde o #80; falta a dupla auditoria de fase |
| 5 | Execução de código sem Docker: escada `docker,podman,wasm` (Python 3.12 e JavaScript em WASM), `codigo.executar_wsl` com aprovação no Windows | `crates/zylos-sandbox` (`executor*.rs`), `zylos-ferramentas::codigo` | F17: 9 de 9 ✅ (aceite no desktop depende do F19) |
| 6 | App desktop Tauri v2 com o cockpit Leptos, gateway embutido, bandeja, notificações com ação, deep links `zylos://`, atalhos, cofre do sistema, atualizador assinado, instalador NSIS/MSI, AppImage/.deb, Windows ARM64 | `apps/zylos-desktop/src-tauri` | F19: 36 de 42 ✅ (ver §6) |
| 7 | Controle do computador pelo agente (`computador.capturar_tela`, `clicar`, `digitar`, `tecla`, `listar_janelas`, `focar_janela`), desligado por padrão, com aprovação, barra de modo assistido e `Esc` global | `zylos-ferramentas::computador`, `apps/zylos-desktop/src-tauri/src/computador/` | 19.G1–G3 ✅ (#75) |
| 8 | Memória semântica local: embeddings ONNX (`multilingual-e5-large` por padrão, `-small` opcional) + reordenador `jina-reranker-v2-base-multilingual`, índice `sqlite-vec`, busca híbrida BM25 + cosseno | `crates/zylos-rag` | F22: 8 de 9 ✅ no TRACKRECORD (22.9 ⬜, nova no #80); auditoria #1 CHANGES_REQUIRED ([f22-audit](evals/audits/f22-audit.md)): 22.8 sem vigia de pasta, reordenador com licença não comercial |
| 9 | Provedores de IA por "ficha" (`openai_chat`/`anthropic_messages`), locais com chave opcional, `http://` na rede interna por opt-in, descoberta automática | `crates/zylos-pensar` (`provedores.rs`, `descoberta.rs`), rotas `/provedores` | F28A: 6 de 6 ✅; F28B (HTTP genérico, OpenAPI, Composio) ⬜ |
| 10 | Ferramentas nativas (arquivos, web, navegador, git/PR, memória, documentos, MCP cliente, Android) | `crates/zylos-ferramentas` | v1.0 |
| 11 | AG-UI por SSE, rastro com spans GenAI e exportação OTLP, custos, datasets e experimentos | `zylos-agente::{agui,rastro,avaliacao}`, rotas `/agui`, `/execucoes/:id/rastro/otlp`, `/custos`, `/datasets` | v1.0 (beta) |
| 12 | Fluxos visuais, empresa de bots, rastreador de sites, canais (Telegram + webhook) | `zylos-fluxos`, `zylos-empresa`, `zylos-rastreador`, `zylos-channels` | v1.0 (beta) |
| 13 | Servidor MCP por HTTP (`POST /api/v1/mcp`) | `mcp_servidor_api.rs` | v1.0; stdio, bots como ferramentas e ferramentas com aprovação são a F27 ⬜ |

## 4. Research Summary

- **v1.0.0 (F0 a F12, [docs/PLANO.md](docs/PLANO.md))**: laço com ferramentas, ferramentas
  reais, AG-UI, execução durável, rastro/custo/avaliação, subagentes, rastreador, fluxos,
  empresa, embeddings, extensões e release (tag `v1.0.0`).
- **Auditoria de 2026-11-29** (origem do [PLANO-100](docs/PLANO-100.md)): achou cinco travas de
  primeiro dia (corrigidas no PR #55), lacunas de integração (MCP, ACP, A2A, provedores locais)
  e promessas não cumpridas, quase todas na tese de governança (o laço não passava pelo egress
  nem pelo livro). O PLANO-100 também registra que parte da leva F0–F12 foi aceita com critérios
  mais fracos que o plano pedia; por isso a definição de pronto da §5 é mais dura.
- **Relatórios de engenharia reversa de concorrentes** em `docs/reverse-engineering/` alimentam
  a F25 (superioridade por concorrente).
- **Avaliação de RAG**: `evals/rag/` com 25 documentos e 200 perguntas; o teste
  `tests/avaliacao.rs` falha abaixo de 85% (22.6 ✅). Medida registrada no código: e5-large
  77% no top 5 sozinho e 88% com o reordenador (`crates/zylos-rag/src/embeddings_onnx.rs`).
- Manifesto [Conceitos-Desenvolvimento-IA v3.1](docs/CONCEITOS-DESENVOLVIMENTO-IA.md).

## 5. Definition of Done (DoD)

Vale a **definição de pronto da seção 1 do [PLANO-100](docs/PLANO-100.md)**: uma fase só está
pronta quando **todos** os itens abaixo valem para ela, e uma tarefa só vira ✅ no TRACKRECORD
depois de auditada com execução real (ler código não basta).

1. **Sem simulação escondida.** Nenhum `sample_*`, `"In production, this would..."`, `echo` no
   lugar de processo, chave `b"placeholder"` ou `TODO` no caminho de produção. Conferido pelo
   teste `examples/tests/regras.rs`, com a lista de exceções em
   `scripts/simulados_permitidos.txt` (13.5 ✅).
2. **Critério medido igual ao plano** (se o aceite fala em 200 perguntas, o teste roda 200).
3. **Teste que falha quando a funcionalidade some** — teste que só confere que uma struct
   existe não conta.
4. **Funciona nos três modos**: local sem login, local com `ZYLOS_AUTH_SECRET`, e servidor com
   vários tenants (o terceiro modo existe desde o #80, F16).
5. **Funciona no Windows** (job `test-windows` do `.github/workflows/ci.yml`).
6. **Documentação na mesma PR**, com `docs/ferramentas.md` regenerado quando ferramentas mudam.
7. **CI verde, sem `#[ignore]` novo sem motivo**; testes que dependem de Docker, rede ou
   provedor real pulam com mensagem.
8. **`cargo fmt --all` e clippy com `-D warnings`.**
9. **Rust: ok** — toda PR auditada contra a regra "tudo em Rust".

**DoD da release 2.0** (F26.9): todas as fases F13–F28 fechadas no TRACKRECORD (✅ ou ➖ com
motivo) e tag `v2.0.0` criada pelo Victor. Em 2026-12-01 não está pronta.

## 6. Out of Scope

**Fora do escopo por decisão registrada** (TRACKRECORD, "Decisões aplicadas"):
- Assinatura de código no Windows (19.D4 ➖): sem compra de certificado; o aviso do SmartScreen
  fica enquanto o sistema for só do Victor. O caminho por segredos no `release.yml` continua pronto.
- Interface desktop separada do cockpit: o protótipo SolidJS foi removido (19.A1); a única
  interface é o cockpit Leptos.
- Assinatura Claude/ChatGPT como cérebro ligada por padrão: só como opção desligada (decisão 10).
- Código de sistema novo em TypeScript, JavaScript ou Python (regra "tudo em Rust").
- Kubernetes operator e SDKs de nuvem específicos (AWS/GCP/Azure) — mantido da v6.0.

**Ainda não pronto ou não concluído (estado do `master` 82a7f56):**
- **F16** está no master desde o #80, com as 9 tarefas ✅ e os 3 aceites marcados no TRACKRECORD,
  mas **não está concluída**: falta a dupla auditoria de fase (`evals/audits/f16-audit.md` e
  `f16-audit-v2.md`).
- **22.9** (modelo local rápido em CPU sem AVX-512) ⬜: achado no #80, o e5-large no `tract` ficou
  cerca de 60 vezes mais lento num runner só com AVX2.
- **F18** estado persistente em tudo (ainda há stores em memória e caminhos `data/*.db`
  relativos) e gateway servindo o cockpit (hoje quem serve o cockpit é o desktop).
- **F20** daemon real: `apps/zylos-daemon` ainda não supervisiona o gateway.
- **F21** SOAR real (condições, webhook ligado ao executor, painel com dados reais).
- **F23** cockpit sem casca (abas com dados reais e teste de navegador por aba).
- **F24** destino dos crates órfãos (ver [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md)).
- **F25** superioridade por concorrente; **F26** qualidade, segurança e release 2.0.
- **F27** MCP por stdio com aprovação, agentes de código (Claude Code, Codex), ACP e A2A.
- **F28B** `http.requisitar`, importação de OpenAPI, Composio.
- Pendências das auditorias isoladas: F17 sem prova do aceite no desktop ([f17-audit](evals/audits/f17-audit.md));
  F22 com a vigia de pasta da 22.8 ausente e o reordenador com licença não comercial (mantido para uso pessoal por decisão do Victor, ADR-058; trocar antes de uso comercial) ([f22-audit](evals/audits/f22-audit.md)).
- Pendências abertas de fases em andamento: 13.11 (migrar `sqlx` 0.9 /
  `rusqlite` 0.41, hoje exceção RUSTSEC-2026-0459 no `deny.toml`), 14.8 🟡, 15.8 ⬜, e no F19:
  19.A3, 19.A4, 19.B7, 19.B8, 19.D5 (macOS sem conta Apple Developer) 🟡.

## 7. Métricas de Sucesso

Só entram métricas com medida registrada (baseline) e meta do plano. As metas da v6.0
(<30 MB por agente idle, 2400 tasks/s, <50 ms TTFD em DAG de 100 nós, 99,9% de workflows)
**nunca foram medidas** e saíram; voltam só quando a F26.7 (benchmarks de novo) as medir.

| Métrica | Baseline medido | Meta | Fonte |
|---|---|---|---|
| RAG: acerto no top 5 (200 perguntas) | 88% (e5-large + reordenador) | ≥ 85% (teste falha abaixo) | 22.6, `evals/rag/RESULTADO.md` |
| Instalador Windows | 25,2 MB | < 40 MB | 19.F5 |
| Chat utilizável após abrir o desktop (Windows) | 0,9 a 2,4 s | < 3 s | 19.F5 |
| Memória privada do desktop parado (Windows) | 162 a 164 MB | < 250 MB | 19.F5 |
| Parar o controle do computador com `Esc` | 0,9 s | "parada imediata" (o PLANO-100 19.G2 não fixa número) | 19.G2 |
| Tarefas do plano auditadas | ver TRACKRECORD (tabela por fase) | 198 de 198 (✅ ou ➖) | TRACKRECORD |
| Vulnerabilidades em dependências | `cargo deny` bloqueante no CI, 3 exceções com motivo em `deny.toml` | 0 exceções sem tarefa | 13.9, 13.11 |

## 8. Requisitos Funcionais, de UX e de Performance

**Funcionais (testáveis)**
- Toda chamada de ferramenta passa por esquema → `Governanca::antes` → aprovação humana →
  ferramenta → `Governanca::depois` (grava evidência). Veredito `Bloquear` não tem aprovação possível.
- Pedido de aprovação aparece numa só caixa (`GET /api/v1/aprovacoes`) e é decidido em
  `POST /api/v1/aprovacoes/:id/decidir`; decisão exige papel `admin` com segredo configurado, ou
  conexão pelo loopback no modo local.
- `codigo.executar` funciona num Windows sem Docker (executor `wasm`).
- O desktop sobe um gateway embutido em `127.0.0.1`, reinicia-o quando cai e o encerra ao sair.
- Binários: `zylos-gateway`, `zylos-cli`, `zylos-daemon`, `zylos-desktop`, `zylos-verificar`.

**UX**
- Interface em português; cockpit único no navegador e no desktop. Fluxos em [APP_FLOW.md](./APP_FLOW.md).
- Aprovação pela notificação do sistema (19.B3) e pelo cockpit; fora do cockpit/desktop é 15.8 ⬜.

**Performance** — as metas medidas estão na §7; requisitos de latência de gateway e de memória
por agente aguardam a F26.7.

## Referências
- [ARCHITECTURE.md](./ARCHITECTURE.md) · [SECURITY.md](./SECURITY.md) · [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md)
- [APP_FLOW.md](./APP_FLOW.md) · [docs/PLANO-100.md](docs/PLANO-100.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md) · [docs/PLANO.md](docs/PLANO.md)
- [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md) (não há `IMPLEMENTATION_PLAN.md` na raiz; o plano em curso é o PLANO-100)
- [Manifesto Conceitos-Desenvolvimento-IA v3.1](docs/CONCEITOS-DESENVOLVIMENTO-IA.md)
