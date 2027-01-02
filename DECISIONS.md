# Architecture Decision Records — Zylos-Next v6.0

## ADR-001: Rust como Linguagem Única do Runtime
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Ecossistemas existentes (Python/Node) consomem >200MB RAM por agente idle; necessidade de <30MB e safety guarantees em produção.
- **Decisão:** Rust 1.82+ para todos os 6 sistemas core e apps.
- **Consequências:** Curva de aprendizado maior; performance 5-10x melhor que Python; memory safety sem GC; toolchain madura (cargo, clippy, rustfmt).
- **Alternativas Rejeitadas:** Go (sem generics robustos para DAGs), Zig (ecossistema imaturo), C++ (memory safety insuficiente).

## ADR-002: SQLite WAL como Storage Principal
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Necessidade de ACID + portabilidade + zero-config para até 50 agentes simultâneos.
- **Decisão:** rusqlite 0.32 com modo WAL ativado via pragma.
- **Consequências:** Single-writer limit (~1000 writes/sec); suficiente para escala alvo; backup = cópia de arquivo; migrações via SQL puro.
- **Alternativas Rejeitadas:** PostgreSQL (overhead operacional), DuckDB (OLAP não OLTP), Redis (persistência frágil).

## ADR-003: WASM (wasmtime) para Sandboxing de Tools
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Tools de terceiros não podem comprometer o host; isolamento forte obrigatório.
- **Decisão:** wasmtime 25.0 com snapshot/resume e capability-based permissions.
- **Consequências:** Overhead ~10ms cold start; isolamento de memória/filesystem/rede garantido; ecosystem WASI crescente.
- **Alternativas Rejeitadas:** Docker apenas (muito pesado por tool), gVisor (Linux-only), Firecracker (VM overhead excessivo).

## ADR-004: Leptos para Cockpit Web (WASM Frontend)
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Frontend deve rodar no browser sem Node.js build step; SSR nativo desejável.
- **Decisão:** Leptos 0.7 com sinais reativos e SSR.
- **Consequências:** 20% mais rápido que Yew; fine-grained reactivity; mesma linguagem do backend (Rust).
- **Alternativas Rejeitadas:** Yew (mais lento, hooks model), Dioxus (menos maduro), React/WASM (bundle gigante).

## ADR-005: petgraph + SQLite para Context Graph
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Memory system precisa de grafo persistente com queries eficientes e rerank.
- **Decisão:** petgraph 0.6 em memória + persistência via SQLite WAL; F1-score target 0.800.
- **Consequências:** Grafo carregado sob demanda; queries <1ms p95; serialização customizada para nós/arestas.
- **Alternativas Rejeitadas:** Neo4j (dependência externa pesada), Apache AGE (PostgreSQL lock-in), in-memory only (perda de dados).

## ADR-006: Tokio JoinSet + CancellationToken para Lifecycle
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** Agentes devem ter spawn/kill/suspend graceful sem leaks.
- **Decisão:** Tokio JoinSet para gerenciar tarefas concorrentes + CancellationToken hierárquico.
- **Consequências:** Shutdown ordenado; cancellation safety documentada por função; zero goroutine leaks.
- **Alternativas Rejeitadas:** async-std (menos adoption), smol (features insuficientes), OS threads (overhead 100x).

## ADR-007: Axum + Tower para API Gateway
- **Status:** Aprovado
- **Data:** 2026-10-30
- **Contexto:** REST + WebSocket + SSE em único binário; middleware chain flexível.
- **Decisão:** Axum 0.7 com Tower 0.5 service layer.
- **Consequências:** Type-safe routing; middleware composável (auth, rate-limit, tracing); HTTP/2 nativo.
- **Alternativas Rejeitadas:** Actix-web (actor model desnecessário), Warp (filters complexos), Rocket (sync-first legacy).

## ADR-013: SQLite + rollup horário para Analytics
- **Status:** Aprovado
- **Data:** 2026-11-17
- **Contexto:** Analytics Dashboard (Fase 11.10) precisa de load < 2 s com 30 dias / 1M+ eventos, sem serviços externos.
- **Decisão:** SQLite (rusqlite bundled) com rollup horário materializado na ingestão; detalhes em [docs/ADR-013-analytics-storage.md](docs/ADR-013-analytics-storage.md).
- **Consequências:** Load medido 549 ms com 1.02M eventos; filtros sobre eventos brutos (dimensão/latência) ficam acima de 500 ms em 30 dias.
- **Alternativas Rejeitadas:** DuckDB (dependência nativa pesada), TimescaleDB (exige PostgreSQL).

## ADR-014: `zylos-approval` como aprovação canônica
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Contexto:** Havia quatro implementações sobrepostas de aprovação humana (`zylos-approval`, `zylos-hitl`, `zylos-task-durability/approval_hash.rs`, `zylos-live-comm`). Detalhes em [docs/ADR-014-aprovacao-canonica.md](docs/ADR-014-aprovacao-canonica.md).
- **Decisão:** `zylos-approval` é a única implementação; agente e gateway falam só com ela.
- **Consequências:** Executado no F15 ([#77](https://github.com/vmcosta01/zylos-next/pull/77), [#79](https://github.com/vmcosta01/zylos-next/pull/79)): `zylos-hitl` saiu do workspace, `approval_hash.rs` removido, rotas únicas `/api/v1/aprovacoes` com aliases depreciados; `crates/zylos-approval/tests/arquitetura.rs` falha com um segundo `struct ApprovalRequest`.
- **Alternativas Rejeitadas:** manter as quatro implementações (sem fonte única de verdade para pausar e retomar execuções).

> **ADRs 044 em diante:** decisões do plano zylos 100% ([docs/PLANO-100.md](docs/PLANO-100.md)) registradas em [docs/TRACKRECORD.md](docs/TRACKRECORD.md) ("Decisões aplicadas" e log cronológico). A numeração começa em 044 porque documentos antigos do repositório já citam ADRs até 043 sem que estejam neste arquivo. As 13 decisões da seção 9 do plano (ADR-045 a ADR-057) foram aplicadas como a recomendação do plano: o Victor pediu para seguir sem responder a cada uma.

## ADR-044: Tudo em Rust
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Contexto:** O Victor lembrou que o sistema é todo em Rust. Levantamento no `master`: runtime já em Rust; fora dele, protótipo SolidJS do desktop, 2 arquivos JS de carga do cockpit, 8 scripts Python de skills, 6 scripts de benchmark e 5 scripts de desenvolvimento.
- **Decisão:** Todo código do sistema (gateway, CLI, daemon, desktop, cockpit, crates, testes e ferramentas de desenvolvimento) é Rust. Exceções, e só estas: (a) código que os bots executam como convidado (`codigo.executar`, scripts de skills, Python/JS em WASM do F17); (b) a cola mínima do navegador para carregar o WASM do cockpit (`sw.js`, `extras-loader.js`); (c) scripts que rodam os concorrentes nos benchmarks. SDKs de outras linguagens (F25) só como clientes finos gerados da API, fora do sistema. Toda PR é auditada contra a regra ("Rust: ok").
- **Consequências:** Regra 7 do TRACKRECORD e tarefa 13.10 ([#61](https://github.com/vmcosta01/zylos-next/pull/61)): scripts viraram o crate `xtask`, o provedor falso virou o exemplo `modelo_falso` do `zylos-e2e`; o teste `tudo_em_rust` falha com `.py/.ts/.tsx/.js` fora das exceções; o SolidJS saiu no 19.A1 ([#59](https://github.com/vmcosta01/zylos-next/pull/59)).
- **Alternativas Rejeitadas:** manter scripts de desenvolvimento em Python/JS ao lado do runtime.

## ADR-045: Sem compra de assinatura de código; aviso do SmartScreen aceito (decisão 2)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Contexto:** Instalador do Windows sem assinatura mostra o aviso do SmartScreen. Opções do plano: Azure Trusted Signing (~US$ 10/mês), certificado OV (~US$ 200 a 400/ano) ou nenhum. macOS exige conta Apple (US$ 99/ano).
- **Decisão:** Nenhuma compra. A assinatura fica configurável por segredos no `release.yml` (Azure Trusted Signing ou certificado); sem segredo, o build sai sem assinar e com aviso. O Victor decidiu manter o aviso do SmartScreen "por enquanto o sistema é só para mim"; 19.D4 sai do escopo até isso mudar.
- **Consequências:** 19.D4 = ➖ no TRACKRECORD; o aceite "instalador assinado" do F19 fica aberto; macOS assinado (19.D5) espera a conta Apple. O caminho por segredos continua pronto.
- **Alternativas Rejeitadas:** Azure Trusted Signing e certificado OV (custo sem necessidade enquanto o uso é pessoal).

## ADR-046: Desktop = Tauri v2 com o cockpit Leptos como interface única (decisão 1)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Contexto:** O app desktop era um protótipo SolidJS + Tauri separado do cockpit (PLANO-100, 19.0).
- **Decisão:** Tauri v2 em Rust carregando o cockpit Leptos; app SolidJS removido.
- **Consequências:** Feito no 19.A1 ([#59](https://github.com/vmcosta01/zylos-next/pull/59)): SolidJS, `package.json`, Vite, TypeScript e o crate `zylos-desktop` apagados; build sem Node (`trunk` + `cargo tauri`).
- **Alternativas Rejeitadas:** manter duas interfaces (desktop e cockpit).

## ADR-047: Daemon vira serviço do sistema que supervisiona o gateway (decisão 3)
- **Status:** Aprovado (não implementado: F20 ⬜)
- **Data:** 2026-11-29
- **Decisão:** O `zylos-daemon` vira serviço do sistema (Windows, systemd, launchd) que supervisiona o gateway (F20).
- **Consequências:** 19.A4 espera o arquivo escrito pelo serviço; aceite do F20: `zylos-daemon instalar` + reboot deixa o gateway de pé sem login.
- **Alternativas Rejeitadas:** remover o daemon em favor do "iniciar com o Windows" do desktop.

## ADR-048: Controle do computador entra na 2.0, desligado por padrão e com aprovação (decisão 4)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Decisão:** F19.G entra na 2.0, por último no F19, desligado por padrão e com aprovação.
- **Consequências:** Feito no [#75](https://github.com/vmcosta01/zylos-next/pull/75) (19.G1 a 19.G3): ferramentas `computador.*` só registradas com o controle ligado, aprovação por padrão, Esc global para parar, regras por bot e títulos bloqueados (senhas, bancos, Pix).
- **Alternativas Rejeitadas:** deixar para depois da 2.0.

## ADR-049: SOAR fundido com os fluxos (decisão 5)
- **Status:** Aprovado (condicionado ao protótipo do 21.4; F21 ⬜)
- **Data:** 2026-11-29
- **Decisão:** Playbook = fluxo com gatilho de incidente, depois do protótipo do 21.4.
- **Alternativas Rejeitadas:** manter um motor de SOAR separado.

## ADR-050: Multi-réplica (26.5) no F26, depois do resto (decisão 6)
- **Status:** Aprovado (não implementado)
- **Data:** 2026-11-29
- **Decisão:** O modo servidor com várias réplicas é feito no F26, depois do resto. O isolamento por tenant (F16) entra de qualquer jeito.
- **Alternativas Rejeitadas:** fazer a multi-réplica agora.

## ADR-051: Embedding local `multilingual-e5-small` como padrão, `bge-m3` opcional (decisão 7)
- **Status:** Substituído em parte pelo ADR-058 (o padrão entregue no F22 é o e5-large)
- **Data:** 2026-11-29
- **Decisão:** `multilingual-e5-small` como padrão; `bge-m3` opcional.
- **Alternativas Rejeitadas:** `bge-m3` como padrão (~5 vezes maior).

## ADR-052: Identificador `dev.zylos.desktop`; `python.wasm` baixado na primeira vez (decisão 8)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Decisão:** Identificador do app `dev.zylos.desktop`; `python.wasm` baixado na primeira execução com hash fixo.
- **Consequências:** `identifier` no 19.E5 ([#59](https://github.com/vmcosta01/zylos-next/pull/59)); runtime CPython WASI baixado sob demanda para `~/.zylos/runtimes` com SHA-256 conferido (17.3, [#60](https://github.com/vmcosta01/zylos-next/pull/60)) e fora do pacote (19.E7).
- **Alternativas Rejeitadas:** embutir o `python.wasm` no instalador (+25 MB).

## ADR-053: Todos os blocos do F25 entram; maestro iOS e rerun por último (decisão 9)
- **Status:** Aprovado (F25 ⬜)
- **Data:** 2026-11-29
- **Decisão:** Todos os blocos do F25 entram na 2.0; maestro iOS e rerun ficam por último.
- **Alternativas Rejeitadas:** deixar maestro iOS e rerun fora da 2.0.

## ADR-054: Assinatura Claude/ChatGPT como cérebro, desligada por padrão (decisão 10)
- **Status:** Aprovado (27.13 ⬜)
- **Data:** 2026-11-29
- **Decisão:** A opção de usar a assinatura do Claude/ChatGPT como cérebro existe, desligada por padrão e com aviso sobre os termos de uso de cada assinatura.
- **Alternativas Rejeitadas:** não oferecer a opção.

## ADR-055: Ferramentas que pedem aprovação no MCP esperam a aprovação no zylos (decisão 11)
- **Status:** Aprovado (27.3 ⬜)
- **Data:** 2026-11-29
- **Decisão:** Pelo MCP, ferramenta que pede aprovação espera a decisão no zylos (mantém a governança).
- **Alternativas Rejeitadas:** continuar recusando essas ferramentas no MCP.

## ADR-056: ACP antes de A2A (decisão 12)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Decisão:** No F27C, ACP primeiro.
- **Alternativas Rejeitadas:** A2A primeiro (agentes remotos entre empresas).

## ADR-057: `http://` na rede interna por opt-in na ficha (decisão 13)
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Decisão:** Provedor em `http://` na rede interna só com `rede_interna = true` na ficha, com aviso.
- **Consequências:** Feito no 28.2 ([#57](https://github.com/vmcosta01/zylos-next/pull/57)): IP interno sem opt-in recebe 422; nome interno que resolve para fora é recusado; aviso na API e no CLI.
- **Alternativas Rejeitadas:** aceitar só com Tailscale/VPN.

## ADR-058: F22 com e5-large + reordenador jina-v2 como padrão
- **Status:** Aprovado
- **Data:** 2026-11-30
- **Contexto:** O Victor decidiu segurar o PR do F22 até 85% no top 5 das 200 perguntas. Medidas: hashing 54,5% (medida inicial; o CI oficial do #62 deu 53,5%), e5-small 72%, e5-large 77%, jina-v2 com e5-small 82%, jina-v2 com e5-large 88%.
- **Decisão:** Padrão e5-large (562 MB) + reordenador jina-v2 (280 MB, CC-BY-NC-4.0, uso não comercial; decisão do Victor em 2026-12-01: manter o jina-v2 como padrão enquanto o uso for pessoal; trocar por reordenador com licença comercial antes de qualquer uso comercial, ver [f22-audit A4](evals/audits/f22-audit.md)); `ZYLOS_MODELO_EMBEDDINGS=e5-small` e `ZYLOS_REORDENADOR=nenhum` deixam mais leve.
- **Consequências:** 88,0% no top 5 no CI do [#62](https://github.com/vmcosta01/zylos-next/pull/62) (`64eabe2`), 2,5 s por consulta; ~0,4 s por par num núcleo. A licença do jina-v2 não é comercial.
- **Alternativas Rejeitadas:** e5-small sozinho (72%); mmarco-mMiniLMv2, bge-reranker-v2-m3 e e5-base (travaram no tract, mais de 2 h sem resultado).

## ADR-059: Noturno pela GhostCLI num runner no PC do Victor
- **Status:** Aprovado
- **Data:** 2026-11-30
- **Contexto:** OpenAI e Anthropic diretos recusaram por falta de crédito; a chave da GhostCLI só aceita IPs autorizados.
- **Decisão:** Claude e GPT vêm pela GhostCLI (as contas diretas saem do noturno), e o `noturno.yml` roda num runner do GitHub no PC do Victor (rótulo `zylos-noturno`). O workflow nunca roda em PR e usa pasta temporária para bots e `.env`.
- **Consequências:** Ajustes de ambiente no runner em [#71](https://github.com/vmcosta01/zylos-next/pull/71), [#73](https://github.com/vmcosta01/zylos-next/pull/73), [#74](https://github.com/vmcosta01/zylos-next/pull/74), [#76](https://github.com/vmcosta01/zylos-next/pull/76), [#78](https://github.com/vmcosta01/zylos-next/pull/78). 13.7 segue 🟡.
- **Alternativas Rejeitadas:** runners hospedados do GitHub (IP não autorizado na GhostCLI).

## ADR-060: WSL fora da escada padrão de executores
- **Status:** Aprovado
- **Data:** 2026-11-29
- **Contexto:** O WSL2 tem isolamento mais fraco que WASM e contêiner.
- **Decisão:** A escada padrão é `docker`, `podman`, `wasm`; o WSL vira a ferramenta `codigo.executar_wsl` (pede aprovação) ou entra na escada se o usuário puser `wsl` em `ZYLOS_CODIGO_EXECUTORES`.
- **Consequências:** F17 ([#60](https://github.com/vmcosta01/zylos-next/pull/60), [#63](https://github.com/vmcosta01/zylos-next/pull/63)).
- **Alternativas Rejeitadas:** WSL como executor automático na escada.

## ADR-061: ACP completo nos dois sentidos no F27
- **Status:** Aprovado (F27 ⬜)
- **Data:** 2026-11-30
- **Contexto:** O Victor pediu o ACP além do MCP.
- **Decisão:** O F27C passa a ter o ACP em Rust (`crates/zylos-acp`): o zylos como agente dentro do Zed e de outros editores (27.15, 27.20 a 27.24) e como cliente de Claude Code, Codex e Gemini CLI (27.16, 27.25, 27.26), mais configuração dos editores (27.27) e conformidade (27.28).
- **Consequências:** Nove tarefas novas (189 → 198); F27 estimado em 16 a 21 dias ([#65](https://github.com/vmcosta01/zylos-next/pull/65)).

## ADR-062: Detector de injeção no `zylos-egress`, não no `zylos-agent-shield`
- **Status:** Aprovado
- **Data:** 2026-11-30
- **Contexto:** O plano (14.7) dizia reaproveitar o `zylos-agent-shield`, que não tem detector de injeção e puxa `sqlx`.
- **Decisão:** O detector fica em `crates/zylos-egress/src/injecao.rs` (6 sinais com pontos, limiar 3; suspeito vai embrulhado em `<dados_nao_confiaveis>`).
- **Consequências:** Desvio registrado no TRACKRECORD (14.7, [#64](https://github.com/vmcosta01/zylos-next/pull/64)).
- **Alternativas Rejeitadas:** `zylos-agent-shield` (sem detector e com dependência pesada).

## ADR-063: Playbook SOAR é um fluxo com gatilho de incidente
- **Status:** Aprovado
- **Data:** 2026-12-01
- **Contexto:** O F21 (PLANO-100, tarefa 21.4) pedia decidir entre manter o motor de máquina de estados do `zylos-soar` ou fundir com os fluxos do F8, que já têm versões, execução durável, nós de agente e de aprovação (F15).
- **Decisão:** Um playbook SOAR é um fluxo (`zylos-fluxos`) com `incidente: {filtro}`. Incidentes (webhook HMAC por origem, `POST /soar/events`, egress e Sentinela) são gravados por tenant e lançam os fluxos cujo filtro casa. Condições usam a linguagem própria `zylos_fluxos::expressao` (sem funções, sem acesso fora do contexto). Ações `soar.*` são nós `ferramenta`; as que revogam no cofre exigem nó `humano` aprovado antes. A trilha de auditoria é o livro de evidências do gateway (chave no cofre); `[soar] audit_key` saiu da config.
- **Consequências:** Um motor só; o gateway não carrega mais o `zylos-soar` (o crate fica como biblioteca, já usando a mesma linguagem de condições). Playbooks YAML antigos em `playbooks/*.yaml` não são mais carregados no boot.
- **Alternativas Rejeitadas:** Manter dois motores (duplica execução, aprovação e trilha); `evalexpr` para condições (traz funções e atribuição).

## ADR-064: Uso de material externo na F71

Data: 2026-12-24
Status: Aprovado (F71)

Contexto: a F71 usa ideias de projetos e artigos externos. Os trechos abaixo registram a licença de cada fonte e o que foi feito com ela.

Decisão: beads (github.com/steveyegge/beads) é MIT. O que se aproveitou, recuperação no arranque e compactação reversível, foi reescrito em Rust. Trecho copiado exigiria o aviso MIT junto, e nenhum foi copiado.

Decisão: rlm (github.com/alexzhang13/rlm) é MIT e o artigo dele é CC BY 4.0. Qualquer porte leva o aviso e a citação. Nenhum trecho foi copiado.

Decisão: WikiSkill (Tang et al., arXiv 2608.27454) é CC BY 4.0. Prompt copiado literal levaria a origem no comentário do módulo. Os prompts da F71 foram escritos aqui.

Decisão: arXiv 2605.06365 não declara licença de conteúdo, só a de submissão. Não se copia nem se parafraseia trecho dele no repositório. Só se cita como conceito. O commit f6cc8679 que ele cita vem sem endereço de repositório, então não foi conferido.

Consequência: a revisão de diff procura trecho copiado. Nenhuma dependência nova veio desses projetos.

## ADR-065: Teste de carga e relatório diário único voltam ao guia
- **Status:** Aprovado
- **Data:** 2027-01-01
- **Contexto:** A versão 4.0.0 do guia de desenvolvimento com IA deixou de fora duas exigências da 3.1.0.
- **Decisão:** O Victor pediu a volta das duas: teste de carga (conceito #10) e conferência diária com relatório único (conceito #11).
- **Consequências:** O guia passa à versão 4.2.0. As duas ficam marcadas como LACUNA até virarem itens do plano com código.

## Referências
- [Manifesto Conceito #7](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) — Documentos Vivos
- [ARCHITECTURE.md](./ARCHITECTURE.md) para detalhes técnicos de cada decisão