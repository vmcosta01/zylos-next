# Product Requirements Document — Zylos-Next

Atualizado em 2027-01-01 · base master aed44e66

> Este PRD descreve o produto **como ele é hoje** e o que falta para a 2.0, pelo
> [plano 100%](docs/PLANO-100.md). O andamento de cada tarefa vem do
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
- **Comportamento atual:** usa o Zylos no próprio PC (`zylos-next`), pelo app
  desktop e pela CLI, com provedores remotos e locais; usa Claude Code e Hermes em paralelo.
- **Consequência para o produto:** Windows é plataforma de primeira classe (job de CI Windows
  desde o F13.1); o aviso do SmartScreen é aceito porque o sistema é, por enquanto, só para uso
  dele (decisão 2 do TRACKRECORD).

### Persona 2: equipe pequena que roda o gateway como servidor (3 a 10 pessoas)
- **Dor:** precisa de vários usuários com papéis, isolamento por tenant e trilha de auditoria.
- **Comportamento atual:** a F16 está **no master desde o #80** e passou
  pela auditoria de fase ([f16-audit](evals/audits/f16-audit.md)): identidade em todo pedido,
  tenant e dono em execuções, threads, fluxos e demais stores, arquivos e cofre por tenant, tokens
  pessoais, cotas e auditoria de acesso (ver [SECURITY.md](./SECURITY.md) §3.0, que também lista as
  exceções conhecidas, como a visão do computador e o barramento de eventos). Limite que continua valendo: o `local_guard`
  recusa `Host` que não seja desta máquina, então o gateway exposto na rede ainda depende de
  como o proxy reescreve o `Host` [VERIFICAR].

## 3. Features Core

A situação de cada área (estável, beta, experimental ou adiada), com o que já funciona e o que falta,
fica em [docs/estado.md](docs/estado.md), gerado de `docs/estado.toml` e conferido por teste. Aqui fica
só o que o produto é, para não haver duas listas. Fluxos do usuário: [APP_FLOW.md](./APP_FLOW.md).

| Área | Onde mora |
|---|---|
| Laço do agente | `crates/zylos-agente` |
| Execução durável | `crates/zylos-agente/src/duravel.rs` |
| Ao vivo (AG-UI) | `apps/zylos-gateway/src/agui_api.rs` |
| Ferramentas nativas | `crates/zylos-ferramentas` |
| Execução de código | `crates/zylos-sandbox/src/executor_nativo.rs`, `crates/zylos-sandbox/src/executor_wasm.rs` |
| MCP | `apps/zylos-gateway/src/mcp_servidor_api.rs` |
| Governança (egress e livro de evidências) | `crates/zylos-agente/src/governanca.rs`, `apps/zylos-gateway/src/livro.rs` |
| Aprovação | `apps/zylos-gateway/src/caixa_aprovacoes.rs` |
| Vários usuários (tenants) | `apps/zylos-gateway/src/identidade.rs` |
| Rastro, custo e avaliação | `apps/zylos-gateway/src/rastro_api.rs`, `apps/zylos-gateway/src/otimizacoes_api.rs` |
| Rastreador de sites | `crates/zylos-rastreador` |
| Documentos (RAG) | `crates/zylos-rag` |
| Fluxos visuais | `apps/zylos-gateway/src/fluxos_api.rs` |
| Projetos e empresa de bots | `crates/zylos-empresa`, `apps/zylos-gateway/src/projetos_api.rs` |
| Canais | `apps/zylos-gateway/src/canais_nativos.rs` |
| SOAR | `apps/zylos-gateway/src/soar_api.rs` |
| Evolução dos bots | `crates/zylos-evolucao` |
| PRs cuidados pelo zylos | `crates/zylos-prs` |
| Mods | `crates/zylos-mods` |
| Jurídico | `crates/zylos-juridico` |
| Sala de reunião | `apps/zylos-gateway/src/sala_api.rs` |
| Cockpit web | `apps/zylos-cockpit` |
| App desktop | `apps/zylos-desktop/src-tauri` |
| Daemon | `apps/zylos-daemon/src/supervisor.rs` |
| Imagem Docker | `Dockerfile`, `apps/zylos-gateway/src/cockpit_servido.rs` |
| Provedores locais | `crates/zylos-pensar/src/descoberta.rs` |
| Agentes de código, ACP e A2A | `crates/zylos-ferramentas/src/agentes_externos/mod.rs`, `crates/zylos-acp`, `crates/zylos-a2a` |
| Celular | `apps/zylos-gateway/src/celular/mod.rs`, `crates/zylos-celular-canal`, `crates/zylos-celular-tunel` |
| Motor local próprio | `crates/zylos-motor` |
| Testes de app iOS | não existe ainda |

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
- Manifesto [Conceitos-Desenvolvimento-IA v4.1](docs/CONCEITOS-DESENVOLVIMENTO-IA.md).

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
motivo) e tag `v2.0.0` criada pelo Victor. Em 2027-01-01 não está pronta.

## 6. Out of Scope

**Fora do escopo por decisão registrada** (TRACKRECORD, "Decisões aplicadas"):
- Assinatura de código no Windows (19.D4 ➖): sem compra de certificado; o aviso do SmartScreen
  fica enquanto o sistema for só do Victor. O caminho por segredos no `release.yml` continua pronto.
- Interface desktop separada do cockpit: o protótipo SolidJS foi removido (19.A1); a única
  interface é o cockpit Leptos.
- Assinatura Claude/ChatGPT como cérebro ligada por padrão: só como opção desligada (decisão 10).
- Código de sistema novo em TypeScript, JavaScript ou Python (regra "tudo em Rust").
- Kubernetes operator e SDKs de nuvem específicos (AWS/GCP/Azure) — mantido da v6.0.

**Ainda não pronto ou não concluído:** as tarefas abertas de cada fase estão no
[TRACKRECORD](docs/TRACKRECORD.md) (🟡 é código pronto à espera de prova, ⬜ é não começado), e as áreas
que não são estáveis, em [docs/estado.md](docs/estado.md). Em 2027-01-01, no `master` aed44e66, eram
1.224 tarefas: 831 ✅, 365 🟡 e 24 ⬜. O que mais pesa para a 2.0:
- **F26** (qualidade, segurança e release 2.0): 4 tarefas não começadas, entre elas os benchmarks (26.7)
  e a própria release (26.9).
- **F68** (motor local próprio): 8 das 15 tarefas não começadas, o maior bloco.
- **19.D5**: o instalador de macOS fica sem assinatura, por falta de conta Apple Developer.
- **F22**: o reordenador tem licença não comercial, mantido para uso pessoal por decisão do Victor
  (ADR-058); trocar antes de qualquer uso comercial ([f22-audit](evals/audits/f22-audit.md)).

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
| Tarefas do plano prontas | 831 de 1.224 ✅ em 2027-01-01 | todas ✅ ou ➖ | tabela por fase do TRACKRECORD |
| Vulnerabilidades em dependências | `cargo deny` bloqueante no CI, 8 exceções com motivo em `deny.toml` | 0 exceções sem tarefa | 13.9, 13.11 |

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
- Aprovação pela notificação do sistema (19.B3), pelo cockpit, pela CLI e, com a conta vinculada, pelo
  Telegram (15.8).

**Performance** — as metas medidas estão na §7; requisitos de latência de gateway e de memória
por agente aguardam a F26.7.

## Referências
- [ARCHITECTURE.md](./ARCHITECTURE.md) · [SECURITY.md](./SECURITY.md) · [PROJECT_STRUCTURE.md](./PROJECT_STRUCTURE.md)
- [APP_FLOW.md](./APP_FLOW.md) · [docs/PLANO-100.md](docs/PLANO-100.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md) · [docs/PLANO.md](docs/PLANO.md)
- [docs/IMPLEMENTATION_PLAN.md](docs/IMPLEMENTATION_PLAN.md) (não há `IMPLEMENTATION_PLAN.md` na raiz; o plano em curso é o PLANO-100)
- [Manifesto Conceitos-Desenvolvimento-IA v4.1](docs/CONCEITOS-DESENVOLVIMENTO-IA.md)
