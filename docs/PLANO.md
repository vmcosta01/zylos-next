# Plano de implementação do zylos-next: do esqueleto ao agente que trabalha sozinho

29/11/2026 · baseado no `master` (commit `ac34505`, CI verde) e no relatório [gap-analysis-zylos-next-2026-11-29.md](historico/gap-analysis-2026-11-29.md)


> **Plano antigo, já cumprido (F0 a F12, versão 1.0.0).** O plano em vigor é o [PLANO-100](PLANO-100.md) e o andamento está no [TRACKRECORD](TRACKRECORD.md). Este texto fica como registro do desenho original.

---

## 0. Resumo em uma página

**Onde estamos.** O zylos-next tem 50 crates e 5 apps (~190 mil linhas de Rust), com segurança, auditoria, aprovação humana, relay VNC, cofre, integrações SaaS e um cockpit de ~50 painéis. O que falta é o **motor**: hoje o `zylos-pensar` faz uma pergunta ao LLM e devolve texto, sem ferramentas, sem histórico e sem memória. O navegador é simulado, a busca web só tem provedor falso, e a sandbox não é usada pelo gateway.

**Para onde vamos.** Um agente que pensa, usa ferramentas reais, mostra cada passo ao vivo, pede aprovação quando o risco exige, retoma depois de cair e registra custo e qualidade de cada execução. Depois disso vêm os recursos que os concorrentes vendem como produto: planejador com subagentes (deepagents), crawler (crawl4AI), editor visual que executa (langflow), "empresa" de agentes (paperclip) e avaliação contínua (langsmith/smithtune).

**A tese competitiva.** Nenhum concorrente junta as três coisas abaixo, e o zylos-next já tem a terceira pronta:
1. **Agente completo num binário só, em Rust**, rodando local no Windows sem Python nem Node. LangGraph, deepagents, crawl4AI e langflow exigem Python; CopilotKit e paperclip exigem Node.
2. **Cada passo visível e retomável**: streaming AG-UI e checkpoint em SQLite no mesmo motor, sem servidor extra (o LangGraph precisa do LangGraph Platform para isso; o langsmith é um SaaS separado).
3. **Governança de verdade em toda chamada de ferramenta**: aprovação por hash de equivalência, egress com detecção de dados sensíveis, livro de evidências assinado e sentinel. Nos concorrentes isso é opcional ou não existe.

**Ordem das fases** (cada fase entrega algo usável sozinha):

| Fase | Entrega | Duração estimada | Concorrente que ela supera |
|---|---|---|---|
| F0 | Higiene: README certo, documentos que dizem a verdade, aprovação unificada | 1 semana | (pré-requisito) |
| F1 | Laço de agente com chamada de ferramentas | 2 a 3 semanas | langchain, langgraph (núcleo) |
| F2 | Ferramentas reais: web, busca, arquivos, código, MCP | 3 a 4 semanas | vercel/sandbox, crawl4AI (base), ecc |
| F3 | Agente ao vivo no cockpit (AG-UI) | 2 semanas | CopilotKit OpenDuet/openmuse/OpenDots, OpenMausBot |
| F4 | Execução durável: checkpoint, pausa para aprovação, retomada | 2 semanas | langgraph (persistência + interrupt) |
| F5 | Rastro, custo e avaliação | 2 a 3 semanas | langsmith-cli, workshop, smithtune |
| F6 | Planejador, subagentes, sistema de arquivos do agente | 2 a 3 semanas | deepagents, grok-build |
| F7 | Crawler completo | 2 a 3 semanas | crawl4AI |
| F8 | Editor visual de fluxos que executa | 3 semanas | langflow |
| F9 | Empresa de agentes: papéis, metas, orçamento, catálogo de personas | 2 a 3 semanas | paperclip, agency-agents, ruflo |
| F10 | Memória com embeddings reais (RAG) | 2 semanas | ruflo, langchain (retrievers) |
| F11 | Extensões: testes de app mobile, agente de código, multimodelo | 3 a 4 semanas | maestro, grok-build, AnyModelBot |
| F12 | Release v1.0: E2E, benchmark público, empacotamento | 1 a 2 semanas | (lançamento) |

Total: **27 a 36 semanas** com uma pessoa e agentes de código, ou cerca de metade disso com F7 a F11 em paralelo depois de F4. O caminho crítico é **F0 → F1 → F2 → F3 → F4**. Tudo depois depende do laço de agente.

---

## 1. Estado de partida (o que o plano reaproveita)

| Peça existente | Onde | Estado | Papel no plano |
|---|---|---|---|
| Chamada a LLM nas línguas OpenAI e Anthropic | `crates/zylos-pensar/src/linguas.rs` (`montar`, `perguntar`, `extrair_uso`) | Real, testada, tira a chave de logs e erros | Base do F1: estendida para mensagens com ferramentas e streaming |
| Catálogo de provedores e bots (`bot.toml` + `ALMA.md`) | `zylos-pensar/src/provedores.rs`, `bots.rs` | Real | Bot ganha `[ferramentas]` e `[limites]` no `bot.toml` |
| Chaves do Hermes (`.env`) | `zylos-pensar/src/chaves.rs` | Real | Sem mudança |
| Conversas persistidas | `apps/zylos-gateway/src/threads_api.rs` (SQLite) | Real | Histórico do agente vem daqui |
| Tipos AG-UI (TEXT_MESSAGE_*, TOOL_CALL_*, RUN_*, STEP_*, STATE_*) | `crates/zylos-ag-ui/src/lib.rs` + `encode_event` | Tipos prontos, ninguém emite | F3 passa a emitir de verdade |
| EventBus + SSE | `crates/zylos-live-comm` | Real | Transporte do F3 |
| Sandbox Docker (`start`, `exec`, `stop`, limites de CPU e memória, `NetworkMode`) | `crates/zylos-sandbox/src/docker_sandbox.rs`, `crates/zylos-docker` | Real, mas fora do gateway | Ferramenta `codigo.executar` no F2 |
| Sandbox WASM (wasmtime, snapshot e restauração) | `zylos-sandbox/src/wasm_sandbox.rs` | Real, fora do gateway | Ferramentas de terceiros isoladas no F2 |
| Aprovação humana | **três implementações**: `zylos-approval` (store SQLite), `zylos-hitl` (tiers e hash de equivalência), `zylos-task-durability/approval_hash.rs` | Real, mas duplicada | Unificar no F0, usar no F1/F4 |
| Egress (detecção de dados sensíveis no texto que sai) | `crates/zylos-egress` (`EgressChecker::check`) | Real | Filtro obrigatório antes de qualquer ferramenta que envia dados para fora |
| Livro de evidências com Merkle e assinatura | `crates/zylos-evidence-ledger` | Real | Cada chamada de ferramenta vira uma entrada (F5) |
| Leases de tarefa, resultado tri-estado (sucesso, falha, desconhecido) | `zylos-task-durability`, `zylos-hitl::Outcome` | Real | Base do checkpoint do F4 |
| Tabela de preços do operador | `apps/zylos-gateway/src/precos.rs` (`ZYLOS_PRECOS_FILE`) | Real | Custo por passo no F5 |
| Integrações Slack, Notion, Linear, Composio, OAuth, cofre AES-GCM | `crates/zylos-integrations`, `zylos-vault` | Real | Viram ferramentas no F2 |
| Skills (registry, contratos, eval flywheel, minerador, trajetórias) | `crates/zylos-skills` | Estrutura real, sem execução de LLM real | Avaliação real no F5, skills como ferramentas no F2 |
| Painéis: chat, DAG do swarm, HITL, evidências, skills, analytics | `apps/zylos-cockpit/src/components/*` | Reais, alimentados por dados parciais | Recebem dados verdadeiros a partir do F3 |
| Navegador headless | `crates/zylos-browser/src/headless.rs` | **Simulado** (inventa título e tempo de carga) | Substituído por CDP real no F2/F7 |
| Busca web | `crates/zylos-search-mcp` | **Só Mock/Failing** | Provedores reais no F2 |
| `/api/v1/orchestrate` | `apps/zylos-gateway/src/orchestrate_api.rs` | **Respostas de demonstração** | Reescrito sobre o motor no F6 |

**Trabalho local ainda não enviado.** A pasta do Victor no Windows (`zylos-next`) tem mudanças em `apps/zylos-daemon` (`main.rs`, `Cargo.toml` e um `local_guard.rs` novo). A primeira tarefa do F0 é enviar isso numa branch e fazer merge antes de qualquer outra coisa, para não haver conflito. (O gateway já tem um `local_guard.rs`; é preciso conferir se o do daemon duplica o dele.)

**O que já estava pendente no `TASKS.md`** (E2E, benchmark, release notes, tag v1.0.0, Sprint 6.2 do cockpit com SSR, PWA e i18n) foi encaixado assim: E2E, benchmark, release notes e tag vão para o F12; SSR, PWA e i18n do cockpit entram no F3 (só o necessário para o chat ao vivo) e no F12 (o resto). A tag v1.0.0 **não** deve sair antes do F4: sem agente real, um "1.0" passaria uma impressão falsa.

---

## 2. Arquitetura alvo

```
                        ┌──────────────── zylos-cockpit (Leptos) ────────────────┐
                        │ Chat ao vivo · Rastro · Aprovações · Editor de fluxos   │
                        │ Empresa de agentes · Avaliações · Crawler               │
                        └──────────────▲───────────────────────┬──────────────────┘
                               SSE AG-UI│                       │REST
┌───────────────────────────── zylos-gateway (Axum) ─────────────▼──────────────────┐
│ /api/v1/execucoes  /api/v1/rastros  /api/v1/ferramentas  /api/v1/crawl  /fluxos    │
└───────────┬───────────────────────────────────────────────────────────────────────┘
            │
   ┌────────▼─────────┐  usa   ┌──────────────────┐  usa  ┌────────────────────────┐
   │  zylos-agente    │───────▶│  zylos-pensar    │──────▶│ OpenAI / Anthropic /   │
   │  (NOVO)          │        │  (estendido:     │       │ NVIDIA / OpenRouter /  │
   │  laço, estado,   │        │  ferramentas e   │       │ Ollama / LM Studio     │
   │  limites, plano, │        │  streaming)      │       └────────────────────────┘
   │  subagentes      │
   └──┬──────┬────────┘
      │      │ chama
      │  ┌───▼─────────────────────────────────────────────────────────────┐
      │  │ zylos-ferramentas (NOVO): trait Ferramenta + registro           │
      │  │  web.ler  web.buscar  navegador.*  arquivos.*  codigo.executar  │
      │  │  mcp.*  integracoes.*  skills.*  memoria.*  agente.delegar      │
      │  └───┬──────────────┬──────────────┬──────────────┬───────────────┘
      │      │ antes        │ antes        │ depois       │ executa em
      │  ┌───▼────┐   ┌─────▼─────┐  ┌─────▼──────┐  ┌────▼─────────────┐
      │  │approval│   │  egress   │  │ evidence-  │  │ sandbox Docker / │
      │  │(único) │   │           │  │ ledger     │  │ WASM / navegador │
      │  └────────┘   └───────────┘  └────────────┘  └──────────────────┘
      │ grava
  ┌───▼──────────────────────────────────────────────┐
  │ zylos-rastro (NOVO): execuções, passos, spans,   │
  │ custo, checkpoints · SQLite WAL · export OTLP    │
  └──────────────────────────────────────────────────┘
```

**Por que três crates novos e não tudo no `zylos-pensar`.** O `zylos-pensar` continua sendo "falar com o provedor" (puro, testável sem rede). `zylos-agente` é o laço e não conhece HTTP de provedor. `zylos-ferramentas` não conhece LLM. `zylos-rastro` é usado por todos e não depende de nenhum. Assim cada um é testado isoladamente com dublês, como o repositório já faz (`tests/provedor_falso.rs`).

**Convenção de nomes.** O código recente usa português (`perguntar`, `linguas`, `chaves`, `Segredo`). O plano mantém isso nos crates novos: `Execucao`, `Passo`, `Ferramenta`, `Rastro`.

---

## F0. Higiene e fundação (1 semana)

**Objetivo.** Começar o trabalho novo sobre uma base que não engana ninguém, nem pessoas nem agentes de código que leem o repositório.

### Tarefas

| # | Tarefa | Arquivos | Estimativa |
|---|---|---|---|
| 0.1 | Enviar as mudanças locais do `zylos-daemon` (branch `chore/daemon-local-guard`), conferir se `local_guard.rs` duplica o do gateway e, se duplicar, mover para um crate comum | `apps/zylos-daemon/*`, `apps/zylos-gateway/src/local_guard.rs` | 0,5 dia |
| 0.2 | Corrigir o README: URL de clone (`vmcosta01/zylos-next`), exemplos que compilam (virar `examples/*.rs` checados no CI com `cargo check --examples`), seção "O que funciona hoje / o que é experimental" | `README.md`, `examples/` (novo) | 1 dia |
| 0.3 | Mover os 40+ HANDOFF, AUDIT e PLAN da raiz para `docs/historico/` com um índice. Deixar na raiz só README, ARCHITECTURE, SECURITY, CONTRIBUTING, LICENSE, AGENTS.md | raiz, `docs/historico/` | 0,5 dia |
| 0.4 | Reescrever `MEMORY.md` e `TASKS.md` com o estado verdadeiro (sem "0 gaps", sem "100%"); este plano vira a fonte de verdade | `MEMORY.md`, `TASKS.md` | 0,5 dia |
| 0.5 | Marcar código simulado de forma explícita: `HeadlessBrowser` e `MockProvider` ganham `#[cfg(any(test, feature = "simulado"))]` ou nome `Simulado*`; o `/orchestrate` passa a responder `501` nos despachos de demonstração até o F6 | `zylos-browser`, `zylos-search-mcp`, `orchestrate_api.rs` | 1 dia |
| 0.6 | **Unificar aprovação**: `zylos-approval` vira o único dono (store + tiers + hash de equivalência); `zylos-hitl` e `zylos-task-durability` passam a reexportar dele. Testes existentes dos três continuam passando | `crates/zylos-approval`, `zylos-hitl`, `zylos-task-durability/src/approval_hash.rs` | 1,5 dia |
| 0.7 | Ligar `RUSTFLAGS=-Dwarnings` no CI (hoje está comentado) e resolver os avisos de dependência de workspace sem uso | `.github/workflows/ci.yml`, `Cargo.toml` | 0,5 dia |

### Critérios de aceite
- `cargo check --examples` passa no CI; o README não tem nenhum trecho de código que não compile.
- `grep -rn "100%\|0 gaps" *.md` na raiz não encontra nada.
- Existe uma única struct `ApprovalRequest` pública no workspace.
- CI verde com `-Dwarnings`.

### Riscos
- Unificar a aprovação pode quebrar telas do cockpit que leem formatos diferentes. Mitigação: manter os formatos JSON das rotas atuais e só trocar a implementação por trás; teste de contrato de cada rota antes e depois.

---

## F1. Laço de agente com chamada de ferramentas (2 a 3 semanas)

**Objetivo.** Um bot consegue receber uma tarefa, decidir chamar ferramentas, ver os resultados e continuar até terminar, dentro de limites de passos, tempo e dinheiro.

**Concorrentes:** langchain (`AgentExecutor`/`create_agent`), langgraph (`create_react_agent`), deepagents (núcleo).
**Como supera:** limites de custo em dólares nativos (os concorrentes limitam só passos), aprovação antes da ferramenta perigosa já dentro do laço (no langgraph é preciso montar `interrupt` à mão) e zero dependência de Python.

### 1A. Extensão do `zylos-pensar`: conversa com ferramentas

Novo módulo `crates/zylos-pensar/src/conversa.rs`:

```rust
/// Uma mensagem da conversa, independente do provedor.
pub enum Mensagem {
    Sistema(String),
    Usuario(Vec<Parte>),
    Assistente { partes: Vec<Parte>, chamadas: Vec<ChamadaFerramenta> },
    ResultadoFerramenta { id_chamada: String, conteudo: Vec<Parte>, erro: bool },
}

pub enum Parte { Texto(String), Imagem { mime: String, base64: String } }

pub struct ChamadaFerramenta { pub id: String, pub nome: String, pub argumentos: serde_json::Value }

/// O que o modelo pode usar: nome, descrição e JSON Schema dos argumentos.
pub struct DefinicaoFerramenta { pub nome: String, pub descricao: String, pub esquema: serde_json::Value }

pub struct PedidoConversa<'a> {
    pub provedor: &'a Provedor, pub modelo: &'a str, pub chave: &'a Segredo,
    pub mensagens: &'a [Mensagem], pub ferramentas: &'a [DefinicaoFerramenta],
    pub escolha: EscolhaFerramenta,       // Auto | Nenhuma | Obrigatoria | Especifica(String)
    pub max_tokens: u32, pub temperatura: Option<f32>, pub tempo_limite: Duration,
}

pub struct RespostaConversa {
    pub partes: Vec<Parte>, pub chamadas: Vec<ChamadaFerramenta>,
    pub motivo_parada: MotivoParada,     // Fim | Ferramenta | LimiteTokens | Recusa
    pub uso: Option<Uso>,                // entrada, saída, cache lido, cache escrito
}

pub async fn conversar(cliente: &reqwest::Client, p: PedidoConversa<'_>) -> Result<RespostaConversa, ErroProvedor>;
pub fn conversar_em_fluxo(cliente: &reqwest::Client, p: PedidoConversa<'_>)
    -> impl Stream<Item = Result<PedacoFluxo, ErroProvedor>>;   // TextoDelta, ChamadaInicio, ArgsDelta, ChamadaFim, Uso, Fim
```

Tradução por língua (em `linguas.rs`, funções `montar_conversa` e `extrair_conversa`):

| Conceito | OpenAI chat | Anthropic messages |
|---|---|---|
| Ferramentas | `tools: [{type:"function", function:{name, description, parameters}}]` | `tools: [{name, description, input_schema}]` |
| Chamada na resposta | `choices[0].message.tool_calls[].function.{name, arguments(string JSON)}` | `content[] {type:"tool_use", id, name, input}` |
| Resultado | mensagem `role:"tool"`, `tool_call_id` | bloco `tool_result` dentro de mensagem `user`, `is_error` |
| Motivo de parada | `finish_reason: "tool_calls"` | `stop_reason: "tool_use"` |
| Streaming | SSE `data:` com `delta.tool_calls[i].function.arguments` | SSE `content_block_start/delta(input_json_delta)/stop` |
| Cache de prompt | automático | `cache_control: {type:"ephemeral"}` no sistema e nas ferramentas |

Provedores extras compatíveis com a língua OpenAI entram só por `provedores.toml` (OpenRouter, Ollama `http://localhost:11434/v1`, LM Studio, Groq, xAI). Para localhost, `endereco_aceito` precisa aceitar `http://127.0.0.1` e `http://localhost`, com aviso no log.

Dependências novas: `eventsource-stream` (ler SSE do provedor), `futures`. Versões a conferir na implementação.

### 1B. Crate novo `crates/zylos-agente`

```rust
pub struct Execucao {
    pub id: Ulid, pub bot: String, pub conversa_id: Option<String>,
    pub estado: EstadoExecucao,          // Pendente | Rodando | AguardandoAprovacao | Pausada | Concluida | Falhou | Cancelada
    pub mensagens: Vec<Mensagem>, pub passos: Vec<Passo>,
    pub limites: Limites, pub gasto: Gasto,
    pub criada_em: DateTime<Utc>, pub atualizada_em: DateTime<Utc>,
}

pub struct Limites {
    pub max_passos: u32,                 // padrão 25
    pub max_segundos: u64,               // padrão 600
    pub max_custo_usd: Option<f64>,      // sem tabela de preços = só passos e tempo
    pub max_tokens_contexto: u32,        // dispara resumo/compactação ao chegar em 80%
    pub max_chamadas_paralelas: u8,      // padrão 4
}

pub struct Passo {
    pub numero: u32, pub tipo: TipoPasso,   // Pensamento | ChamadaFerramenta | Resultado | Aprovacao | Compactacao
    pub inicio: DateTime<Utc>, pub fim: Option<DateTime<Utc>>,
    pub uso: Option<Uso>, pub custo_usd: Option<f64>, pub detalhe: serde_json::Value,
}

#[async_trait]
pub trait Observador: Send + Sync {          // F3 liga AG-UI aqui; F5 liga o rastro
    async fn evento(&self, e: &EventoAgente);
}

pub struct Agente { /* cliente, catalogo, registro de ferramentas, politica, observadores */ }

impl Agente {
    pub async fn executar(&self, pedido: PedidoExecucao, cancelar: CancellationToken) -> Result<Execucao, ErroAgente>;
    pub async fn retomar(&self, id: Ulid, decisao: Option<DecisaoAprovacao>) -> Result<Execucao, ErroAgente>; // F4
}
```

**O laço**, em pseudocódigo:

```
enquanto passo < max_passos e não cancelado e tempo < max_segundos:
    se tokens_estimados > 80% do contexto: compactar (resumir mensagens antigas, guardar original no rastro)
    resposta = conversar_em_fluxo(mensagens, ferramentas_permitidas_do_bot)   → observadores recebem cada pedaço
    acumular custo; se custo > max_custo_usd: parar com MotivoFim::Orcamento
    se resposta não tem chamadas: concluir
    para cada chamada (até max_chamadas_paralelas ao mesmo tempo, só se todas forem "somente leitura"):
        validar argumentos contra o JSON Schema  → erro vira ResultadoFerramenta{erro:true} (o modelo corrige)
        risco = politica.avaliar(ferramenta, argumentos)
        se risco exige aprovação: criar ApprovalRequest; estado = AguardandoAprovacao; gravar checkpoint; sair (F4 retoma)
        se a ferramenta envia dados para fora: egress.check(argumentos); achado sensível bloqueia ou pede aprovação
        resultado = ferramenta.executar(args, contexto) com timeout próprio
        truncar resultado grande (padrão 20 mil caracteres; o resto fica no arquivo do agente, F6)
        marcar conteúdo externo como não confiável (ver Segurança)
        mensagens += ResultadoFerramenta
    detectar laço: mesma ferramenta + mesmos argumentos 3 vezes seguidas → avisar o modelo; 5 vezes → parar
```

**Configuração no `bot.toml`** (compatível com os bots atuais; tudo opcional):

```toml
provedor = "anthropic"
modelo = "claude-sonnet-5-5"

[ferramentas]
permitidas = ["web.ler", "web.buscar", "arquivos.*", "codigo.executar"]
negadas = ["integracoes.slack.enviar"]

[limites]
max_passos = 30
max_custo_usd = 0.50

[aprovacao]
sempre = ["codigo.executar", "integracoes.*.enviar"]
nunca = ["web.ler"]
```

### 1C. Rotas no gateway (`apps/zylos-gateway/src/execucoes_api.rs`, novo)

| Método e rota | Corpo / resposta | Observação |
|---|---|---|
| `POST /api/v1/bots/:nome/executar` | `{tarefa, conversa_id?, limites?}` → `202 {execucao_id}` | Roda em background (`tokio::spawn` + `CancellationToken` guardado num `DashMap`) |
| `GET /api/v1/execucoes/:id` | estado, passos, gasto | |
| `GET /api/v1/execucoes?bot=&estado=&desde=` | lista paginada | |
| `POST /api/v1/execucoes/:id/cancelar` | `200` | |
| `POST /api/v1/bots/:nome/perguntar` | **continua igual** | Compatibilidade com o chat atual |

Autorização: mesmas regras de JWT e tenant que o restante do gateway (`api_auth.rs`); execução pertence a `(tenant, sub)`.

### Tarefas do F1

| # | Tarefa | Estimativa |
|---|---|---|
| 1.1 | Tipos `Mensagem`, `Parte`, `ChamadaFerramenta`, `DefinicaoFerramenta` + serialização | 1 dia |
| 1.2 | `montar_conversa`/`extrair_conversa` para OpenAI, com testes de JSON gravado (fixtures) | 1,5 dia |
| 1.3 | Idem para Anthropic, incluindo `cache_control` | 1,5 dia |
| 1.4 | Streaming SSE das duas línguas (`conversar_em_fluxo`) | 2 dias |
| 1.5 | Crate `zylos-agente`: estado, limites, laço, detecção de repetição, compactação simples | 3 dias |
| 1.6 | Trait `Observador` e eventos internos | 0,5 dia |
| 1.7 | Rotas `execucoes_api.rs` + registro em `lib.rs` + autorização | 1,5 dia |
| 1.8 | Ferramenta de exemplo `relogio.agora` e `matematica.calcular` (sem rede), para provar o laço antes do F2 | 0,5 dia |
| 1.9 | Testes (abaixo) e documentação `docs/agente.md` | 2 dias |

### Testes
- **Unitários com provedor falso** (servidor `axum` local que responde roteiros fixos, estendendo `tests/provedor_falso.rs`): resposta só texto; uma chamada; duas chamadas paralelas; argumento inválido e correção; limite de passos; limite de custo; repetição; cancelamento no meio; provedor devolve 429 e 500 (repetição com espera crescente, no máximo 3 vezes); timeout.
- **Fixtures reais**: um JSON gravado de cada provedor com `tool_use`/`tool_calls`, para pegar mudança de formato.
- **Propriedade** (`proptest`, já no workspace): qualquer sequência de pedaços de streaming remonta a mesma resposta que a versão sem streaming.
- **Teste ao vivo opcional** (`#[ignore]`, roda com `ZYLOS_TESTE_AO_VIVO=1`): tarefa "quanto é 17*23 e que horas são" num provedor real.

### Critérios de aceite
- Um bot com `matematica.calcular` resolve "(17*23)+sqrt(144)" chamando a ferramenta, nos dois provedores.
- Execução com `max_custo_usd = 0.001` para com motivo `Orcamento` e o gasto registrado bate com `precos.rs`.
- Cancelar uma execução em andamento termina em até 2 segundos.
- Nenhum log nem erro contém a chave (teste que procura a chave falsa em toda saída).

### Riscos
- **Diferenças sutis entre provedores** (argumentos como string na OpenAI, objeto na Anthropic; IDs; chamadas paralelas). Mitigação: fixtures gravadas + teste de propriedade.
- **Modelos compatíveis com OpenAI que implementam ferramentas pela metade** (alguns via Ollama). Mitigação: campo `suporta_ferramentas` na ficha do provedor; se falso, o agente recusa com mensagem clara.

---

## F2. Ferramentas reais (3 a 4 semanas)

**Objetivo.** O agente consegue ler a web, buscar, mexer em arquivos do seu espaço de trabalho, executar código isolado, usar qualquer servidor MCP e acionar as integrações que já existem.

**Concorrentes:** vercel/sandbox (código isolado), crawl4AI (leitura de página para LLM), ecc e langchain (catálogo de ferramentas), CopilotKit (ações).
**Como supera:** toda ferramenta passa por aprovação, egress e livro de evidências automaticamente; sandbox local (Docker/WASM) sem conta em nuvem; MCP de entrada e de saída no mesmo binário.

### 2A. Crate novo `crates/zylos-ferramentas`

```rust
#[async_trait]
pub trait Ferramenta: Send + Sync {
    fn definicao(&self) -> DefinicaoFerramenta;            // nome, descrição, JSON Schema
    fn perfil(&self) -> Perfil;                            // abaixo
    async fn executar(&self, args: serde_json::Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta>;
}

pub struct Perfil {
    pub efeito: Efeito,             // SomenteLeitura | EscreveLocal | EscreveExterno | Irreversivel
    pub envia_para_fora: bool,      // liga o egress
    pub conteudo_externo: bool,     // marca o resultado como não confiável
    pub tempo_limite: Duration,
    pub categoria_aprovacao: ActionCategory,   // de zylos-approval
}

pub struct Contexto { pub execucao_id: Ulid, pub tenant: String, pub espaco: EspacoTrabalho, pub cancelar: CancellationToken, pub rastro: SpanRastro }

pub struct Saida { pub partes: Vec<Parte>, pub artefatos: Vec<Artefato>, pub metadados: serde_json::Value }

pub struct Registro { /* HashMap<String, Arc<dyn Ferramenta>>, curingas "arquivos.*" */ }
```

A política padrão: `SomenteLeitura` roda direto; `EscreveLocal` roda direto dentro do espaço do agente; `EscreveExterno` pede aprovação na primeira vez por hash de equivalência (aprovação de "enviar no canal #x" vale para mensagens equivalentes durante a execução); `Irreversivel` pede sempre.

### 2B. Catálogo de ferramentas da primeira leva

| Nome | O que faz | Implementação | Efeito |
|---|---|---|---|
| `web.ler` | Baixa a URL e devolve Markdown limpo (título, texto principal, links numerados) | `reqwest` + extração do conteúdo principal (crate `dom_smoothie`, porta do Readability) + HTML para Markdown (`htmd`). Respeita `robots.txt` (`texting_robots`). Limite de 5 MB e de redirecionamentos; bloqueia IPs privados (proteção contra SSRF) a não ser que o operador libere | SomenteLeitura, externo |
| `web.buscar` | Busca na web e devolve título, URL e trecho | Provedores reais no `zylos-search-mcp`: Brave Search API, Tavily, Exa, SearXNG (auto-hospedado, sem chave). Fan-out e deduplicação que já existem continuam | SomenteLeitura, externo |
| `navegador.abrir`, `.clicar`, `.digitar`, `.ler`, `.captura` | Navegador real controlado pelo agente | CDP com `chromiumoxide`, usando Chrome ou Edge já instalado no Windows; perfil persistente vem do `zylos-browser-persistent`; o painel de takeover (`zylos-browser-takeover`) passa a mostrar o navegador real | Varia; `digitar` em formulário de login pede aprovação |
| `arquivos.ler`, `.escrever`, `.listar`, `.procurar`, `.editar` | Espaço de trabalho do agente | Pasta por execução em `~/.zylos/espacos/<execucao>`; caminhos normalizados e presos à pasta; `editar` por trecho exato (como o Edit do Claude Code), com diff no rastro (`similar`) | EscreveLocal |
| `codigo.executar` | Roda Python, Node, Bash ou Rust | `DockerSandbox` existente: imagem por linguagem, rede desligada por padrão (`NetworkMode::None`), CPU e memória limitadas, timeout, espaço montado em `/work` | EscreveLocal (rede ligada = EscreveExterno) |
| `codigo.executar_wasm` | Roda módulo WASM de terceiro | `WasmSandbox` existente | SomenteLeitura |
| `mcp.<servidor>.<ferramenta>` | Qualquer ferramenta de qualquer servidor MCP | Cliente MCP com o SDK oficial em Rust (`rmcp`), transporte stdio e HTTP streamable; servidores declarados em `~/.zylos/mcp.toml`; cada ferramenta MCP herda perfil `EscreveExterno` até o operador classificar | Configurável |
| `integracoes.slack.*`, `.notion.*`, `.linear.*`, `.composio.*` | Ações das integrações existentes | Adaptador fino sobre `zylos-integrations`; tokens saem do `zylos-vault` | EscreveExterno |
| `skills.<id>` | Executa uma skill do registry | Skill com contrato vira ferramenta; skill em Python (ex.: `skills/finance-csv`) roda via `codigo.executar` | Do contrato |
| `memoria.lembrar`, `.buscar` | Grava e busca na memória do agente | `zylos-memory-system` (busca por palavra até o F10) | EscreveLocal |
| `humano.perguntar` | Faz uma pergunta ao operador e espera | Usa o mesmo mecanismo de pausa do F4 | Pausa |

**O gateway como servidor MCP.** O `zylos-mobile` já tem um servidor MCP. No F2 ele passa a expor o registro inteiro de ferramentas (com a mesma política), para que Claude Code, Cursor ou Hermes usem as ferramentas do zylos com governança. Isso é o que o ecc faz com hooks, mas aqui com aprovação e evidência.

### 2C. Rotas

| Rota | Função |
|---|---|
| `GET /api/v1/ferramentas` | Lista com definição, perfil e de onde vem (nativa, MCP, integração, skill) |
| `POST /api/v1/ferramentas/:nome/testar` | Executa fora de um agente (só admin), útil no editor do F8 |
| `GET/POST/DELETE /api/v1/mcp/servidores` | Cadastra servidores MCP |

### Tarefas do F2

| # | Tarefa | Estimativa |
|---|---|---|
| 2.1 | Crate `zylos-ferramentas`: trait, perfil, registro, curingas, política padrão | 2 dias |
| 2.2 | Integração no laço: validação de schema (`jsonschema`, já usado no `zylos-skills`), aprovação, egress, evidência, truncamento | 2 dias |
| 2.3 | `web.ler` com Readability, Markdown, robots, proteção contra SSRF | 3 dias |
| 2.4 | Provedores reais de busca (Brave, Tavily, Exa, SearXNG) + escolha por configuração | 2 dias |
| 2.5 | Espaço de trabalho e ferramentas `arquivos.*` | 2 dias |
| 2.6 | `codigo.executar` sobre `DockerSandbox` (imagens `python:3.12-slim`, `node:22-slim`), com fila e limite de contêineres simultâneos | 3 dias |
| 2.7 | Navegador real via CDP; trocar o `HeadlessBrowser` simulado; ligar takeover | 4 dias |
| 2.8 | Cliente MCP (`rmcp`), `mcp.toml`, descoberta e reconexão | 3 dias |
| 2.9 | Adaptadores de integrações e skills | 2 dias |
| 2.10 | Gateway como servidor MCP das ferramentas | 1,5 dia |
| 2.11 | Testes e documentação | 3 dias |

### Testes
- `web.ler`: servidor local com páginas de teste (artigo com propaganda, página só JavaScript, PDF, 404, redirecionamento em laço, página gigante, `robots.txt` proibindo). Teste de SSRF: `http://127.0.0.1`, `http://169.254.169.254`, DNS que resolve para IP privado.
- `arquivos.*`: tentativa de sair da pasta com `../`, link simbólico, caminho absoluto, nome reservado do Windows (`CON`, `NUL`).
- `codigo.executar`: código em laço infinito (timeout), estouro de memória, tentativa de rede com rede desligada, arquivo criado aparece no espaço. Roda no CI do Linux (Docker disponível no GitHub Actions).
- MCP: servidor MCP de exemplo em stdio dentro dos testes.
- Navegador: teste `#[ignore]` local (precisa de Chrome), mais teste de unidade do protocolo com respostas CDP gravadas.

### Critérios de aceite
- Tarefa "procure a versão mais recente do tokio e me diga a data de lançamento" conclui com `web.buscar` + `web.ler`, com fontes citadas.
- Tarefa "baixe este CSV, calcule a média da coluna X com Python e salve um gráfico" conclui com `codigo.executar` e o PNG aparece como artefato.
- Uma ferramenta MCP externa (ex.: servidor de sistema de arquivos oficial) aparece em `/ferramentas` e é usada por um bot.
- Enviar mensagem no Slack cria pedido de aprovação; recusada, o agente segue sem enviar e explica.

### Riscos
- **Docker no Windows** (Docker Desktop pode não estar instalado ou ligado). Mitigação: `codigo.executar` detecta (`ping`) e cai para WASM (Python via `python.wasm`) com aviso; documentar.
- **Sites que bloqueiam robôs.** Mitigação: `web.ler` tenta HTTP simples primeiro e, se o conteúdo vier vazio ou bloqueado, sugere ao agente `navegador.abrir` (o F7 automatiza isso).
- **Injeção de prompt vinda de páginas.** Ver seção de segurança transversal.

---

## F3. O agente ao vivo no cockpit (2 semanas)

**Objetivo.** No cockpit, a pessoa vê o agente pensar, escrever, chamar ferramentas e esperar aprovação, em tempo real, e pode parar ou aprovar ali mesmo.

**Concorrentes:** CopilotKit (OpenDuet, openmuse, OpenDots) e OpenMausBot, que vivem do protocolo AG-UI.
**Como supera:** mesmo protocolo AG-UI (qualquer front-end CopilotKit consegue se conectar ao zylos), mas com o agente, o rastro e a aprovação no mesmo servidor Rust, sem runtime Node intermediário.

### Mapeamento de eventos

| Evento interno do agente | Evento AG-UI (`zylos-ag-ui`) |
|---|---|
| Início da execução | `RUN_STARTED {thread_id, run_id}` |
| Início de passo | `STEP_STARTED {step_name: "passo 3"}` |
| Pedaço de texto do modelo | `TEXT_MESSAGE_START` / `TEXT_MESSAGE_CONTENT {delta}` / `TEXT_MESSAGE_END` |
| Chamada de ferramenta | `TOOL_CALL_START {tool_call_id, tool_call_name}` / `TOOL_CALL_ARGS {delta}` / `TOOL_CALL_END` |
| Resultado da ferramenta | `CUSTOM {name: "zylos.resultado_ferramenta", value}` (e `TOOL_CALL_RESULT` se a versão do protocolo adotada já tiver) |
| Pedido de aprovação | `CUSTOM {name: "zylos.aprovacao_pendente", value: {approval_id, ferramenta, resumo, risco}}` |
| Estado (gasto, passo, plano do F6) | `STATE_SNAPSHOT` no início e `STATE_DELTA` (JSON Patch) a cada mudança |
| Fim | `RUN_FINISHED` ou `RUN_ERROR {message, code}` |

### Rotas
- `GET /api/v1/execucoes/:id/eventos` (SSE): manda o histórico já gravado e depois os eventos novos, com `id:` em cada evento para o navegador reconectar com `Last-Event-ID` sem perder nada.
- `POST /api/v1/agui/run` compatível com o `HttpAgent` do AG-UI: recebe `{threadId, runId, messages, tools, state}` e responde em SSE. É isso que permite plugar um front-end CopilotKit no zylos.

### Cockpit
- `chat_panel.rs` passa a usar `executar` + SSE em vez de `perguntar` (com chave para o modo antigo).
- Componentes novos: `cartao_ferramenta.rs` (nome, argumentos formatados, resultado recolhível, tempo, custo), `cartao_aprovacao.rs` (aprovar, recusar, aprovar sempre para esta execução), barra de execução (passo atual, gasto, botão parar).
- `hitl_approval_panel.rs` recebe as aprovações pendentes de todas as execuções.
- Do Sprint 6.2 entra agora só o que o chat ao vivo precisa: renderização incremental de Markdown sem travar e reconexão do SSE. SSR, PWA offline e i18n completo ficam no F12.

### Tarefas, testes e aceite

| # | Tarefa | Estimativa |
|---|---|---|
| 3.1 | Observador AG-UI no `zylos-agente` + gravação dos eventos (para replay) | 2 dias |
| 3.2 | Rota SSE com replay e `Last-Event-ID` | 1,5 dia |
| 3.3 | Rota compatível com o `HttpAgent` do AG-UI | 2 dias |
| 3.4 | Cockpit: chat em fluxo, cartões de ferramenta e aprovação, botão parar | 4 dias |
| 3.5 | Testes | 1,5 dia |

- **Testes:** contrato de cada evento contra o esquema JSON do AG-UI; reconexão no meio da execução não duplica nem perde eventos; dois navegadores na mesma execução recebem o mesmo fluxo; teste E2E com Playwright (já disponível no ambiente de CI) abrindo o cockpit, mandando tarefa e vendo o cartão da ferramenta.
- **Aceite:** primeira palavra na tela em menos de 1,5 s depois do primeiro token do provedor; aprovar no cockpit retoma a execução; um exemplo CopilotKit oficial conectado ao `/agui/run` conversa com um bot do zylos.

---

## F4. Execução durável: checkpoint, pausa e retomada (2 semanas)

**Objetivo.** Uma execução sobrevive a queda do gateway, a reinício do Windows e a uma aprovação que demora horas.

**Concorrente:** langgraph (checkpointer + `interrupt` + time travel).
**Como supera:** checkpoint embutido em SQLite sem configurar nada, retomada idempotente com o resultado tri-estado que o repositório já tem (`Succeeded/Failed/Unknown`), e "viagem no tempo" com bifurcação a partir de qualquer passo.

### Modelo de dados (SQLite WAL, `~/.zylos/execucoes.db`, dentro do `zylos-rastro`)

```sql
CREATE TABLE execucoes (
  id TEXT PRIMARY KEY, tenant TEXT NOT NULL, dono TEXT NOT NULL, bot TEXT NOT NULL,
  conversa_id TEXT, estado TEXT NOT NULL, limites_json TEXT NOT NULL,
  gasto_usd REAL, tokens_entrada INTEGER, tokens_saida INTEGER,
  pai_id TEXT REFERENCES execucoes(id),          -- subagentes (F6) e bifurcações
  bifurcada_de_passo INTEGER,
  lease_dono TEXT, lease_ate TEXT,               -- reaproveita a ideia de lease do zylos-task-durability
  criada_em TEXT NOT NULL, atualizada_em TEXT NOT NULL
);
CREATE TABLE checkpoints (
  execucao_id TEXT NOT NULL REFERENCES execucoes(id), passo INTEGER NOT NULL,
  mensagens_zst BLOB NOT NULL,                   -- mensagens serializadas e comprimidas (zstd)
  estado_json TEXT NOT NULL,                     -- plano, arquivos, contadores
  criado_em TEXT NOT NULL, PRIMARY KEY (execucao_id, passo)
);
CREATE TABLE chamadas_ferramenta (
  id TEXT PRIMARY KEY, execucao_id TEXT NOT NULL, passo INTEGER NOT NULL,
  ferramenta TEXT NOT NULL, argumentos_json TEXT NOT NULL, hash_equivalencia TEXT NOT NULL,
  resultado TEXT,                                -- 'sucesso' | 'falha' | 'desconhecido'
  saida_json TEXT, aprovacao_id TEXT, inicio TEXT, fim TEXT
);
CREATE TABLE eventos (execucao_id TEXT, seq INTEGER, tipo TEXT, corpo_json TEXT, PRIMARY KEY (execucao_id, seq));
```

### Regras
- Checkpoint depois de cada resposta do modelo e depois de cada resultado de ferramenta (o custo é baixo: uma linha comprimida).
- **Ao subir**, o gateway procura execuções `Rodando` com lease vencido e retoma do último checkpoint.
- **Ferramenta interrompida no meio**: se o perfil é `SomenteLeitura`, executa de novo; se tem efeito e o resultado é `desconhecido`, não repete sozinho: pergunta ao humano (já existe `needs_human_confirmation` no `zylos-hitl`). Isso evita mandar o mesmo e-mail duas vezes.
- **Aprovação**: estado `AguardandoAprovacao`, sem tarefa presa na memória. A decisão (`POST /api/v1/aprovacoes/:id/decidir`, rota existente) chama `Agente::retomar`.
- **Viagem no tempo**: `POST /api/v1/execucoes/:id/bifurcar {passo, mensagem_editada?}` cria uma execução filha a partir daquele checkpoint.
- Retenção: checkpoints intermediários apagados 30 dias depois do fim (configurável); o último fica sempre.

### Tarefas, testes e aceite

| # | Tarefa | Estimativa |
|---|---|---|
| 4.1 | Esquema, migrações e repositório no `zylos-rastro` | 2 dias |
| 4.2 | Checkpoint no laço e `retomar` | 2 dias |
| 4.3 | Recuperação na subida com lease | 1,5 dia |
| 4.4 | Regra do resultado desconhecido | 1 dia |
| 4.5 | Bifurcação + tela de linha do tempo no cockpit | 2,5 dias |
| 4.6 | Testes | 1 dia |

- **Testes de caos:** matar o processo (`kill -9`) em cada ponto do laço (antes da chamada ao modelo, durante o streaming, durante a ferramenta, depois do resultado) e conferir que a retomada chega ao mesmo fim, sem repetir efeito externo.
- **Aceite:** execução com aprovação pendente sobrevive a reinício do gateway e conclui depois de aprovada; nenhum efeito externo duplicado nos testes de caos; bifurcar no passo 3 produz uma execução nova com os passos 1 a 3 iguais.

---

## F5. Rastro, custo e avaliação (2 a 3 semanas)

**Objetivo.** Ver exatamente o que cada execução fez, quanto custou e se ficou bom, e melhorar prompts e skills com base nisso.

**Concorrentes:** langsmith-cli e langsmith-agent-lifecycle-workshop (rastros, datasets, avaliações), smithtune (ajuste de prompts a partir de rastros).
**Como supera:** tudo local e de graça (langsmith é SaaS pago por rastro), rastros com prova de integridade pelo livro de evidências, e exportação OpenTelemetry para quem já tem Grafana, Langfuse ou Phoenix.

### Modelo
- **Span** por chamada de modelo e por chamada de ferramenta, com os atributos das convenções semânticas GenAI do OpenTelemetry (`gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`), mais `zylos.custo_usd`, `zylos.aprovacao_id`, `zylos.hash_evidencia`.
- Tabela `spans (id, execucao_id, pai_id, nome, tipo, inicio, fim, atributos_json, entrada_ref, saida_ref)`; entradas e saídas grandes ficam em arquivos com hash.
- Exportação opcional OTLP (`opentelemetry`, `opentelemetry-otlp`) ligada por `ZYLOS_OTLP_ENDPOINT`.

### Avaliação
- **Datasets**: `POST /api/v1/datasets` e "adicionar ao dataset" a partir de qualquer execução (entrada + saída esperada ou critérios).
- **Avaliadores**: exato, contém, regex, JSON Schema, "LLM como juiz" com rubrica (o `EvalFlywheel` do `zylos-skills` já tem `judge_prompt`; agora ele chama o `zylos-pensar` de verdade) e o painel adversarial existente (`zylos-panel`) como juiz de segunda opinião.
- **Experimentos**: rodar um dataset contra (bot, modelo, prompt) A e B, com resultado lado a lado, custo e tempo; `zylos-cli eval rodar <dataset> --bot X --comparar Y`.
- **Ajuste (estilo smithtune)**: a partir de rastros com nota ruim, o agente "otimizador" propõe uma nova `ALMA.md` ou nova descrição de ferramenta; o experimento confirma se melhora antes de qualquer troca, e a troca passa por aprovação.
- **Skills que evoluem de verdade**: o minerador (`zylos-skills/src/miner.rs`) e as trajetórias (`trajectory.rs`) passam a ler rastros reais para sugerir skills novas.

### Cockpit
- Tela **Rastro**: árvore de spans com linha do tempo (estilo Gantt), filtro por ferramenta, tokens e custo por span, botão "bifurcar daqui" (F4) e "adicionar ao dataset".
- **Frota** (`fleet_auditor.rs`) passa a mostrar custo real por bot, por dia e por ferramenta.
- Tela **Avaliações**: datasets, experimentos e comparação.

### CLI
`zylos-cli rastros listar|ver|exportar`, `zylos-cli eval ...`, `zylos-cli custo --desde 7d`.

### Tarefas (resumo)
Spans e gravação (2 dias) · exportação OTLP (1,5 dia) · tela de rastro (3 dias) · datasets e avaliadores (3 dias) · experimentos A/B (2 dias) · otimizador de prompt (2 dias) · minerador sobre rastros reais (1,5 dia) · CLI (1 dia) · testes (2 dias).

### Aceite
- Toda execução tem rastro completo; a soma dos custos dos spans bate com o gasto da execução.
- Um experimento A/B com 20 casos roda pela CLI e mostra nota, custo e tempo de cada lado.
- Um coletor OTLP de teste recebe os spans com os atributos GenAI.

---

## F6. Planejador, subagentes e sistema de arquivos do agente (2 a 3 semanas)

**Objetivo.** Tarefas longas: o agente faz um plano, divide o trabalho entre subagentes com contexto limpo, guarda resultados intermediários em arquivos e junta tudo no fim.

**Concorrentes:** deepagents (ferramenta de todo list, subagentes, sistema de arquivos virtual, prompts longos) e grok-build (agente de código que planeja e edita).
**Como supera:** subagentes rodam em paralelo de verdade (tarefas Tokio, não chamadas sequenciais), cada subagente tem orçamento próprio descontado do pai, e tudo aparece na mesma árvore de rastro e no DAG do cockpit.

### Ferramentas novas
- `plano.escrever {itens:[{id, descricao, estado}]}` e `plano.atualizar`. O plano vai no `STATE_SNAPSHOT/DELTA` do AG-UI, então o cockpit mostra a lista de tarefas mudando ao vivo.
- `agente.delegar {perfil, tarefa, ferramentas?, limites?}` cria uma execução filha (`pai_id`) com histórico limpo e devolve só o resumo final ao pai. Vários `delegar` na mesma resposta rodam em paralelo (até `max_subagentes`, padrão 4).
- Perfis de subagente em `~/.zylos/bots/<bot>/subagentes/*.toml` (pesquisador, programador, revisor), cada um com sua `ALMA.md`.
- O espaço de trabalho do F2 vira o "sistema de arquivos do agente": pai e filhos compartilham a mesma pasta, com uma subpasta por filho.

### O `/api/v1/orchestrate` reescrito
O DAG declarativo existente passa a executar nós do tipo `agente` (um bot com uma tarefa), `ferramenta` (chamada direta) e `condicao`, usando o motor. Os despachos de demonstração somem. Isso também prepara o F8.

### Modo programador (cobre grok-build)
Perfil `programador` com `arquivos.*`, `codigo.executar`, `git.status/diff/commit` (nova ferramenta sobre `git` dentro do espaço) e `testes.rodar`. O espaço pode apontar para um repositório local com aprovação explícita da pasta.

### Aceite
- "Pesquise três concorrentes de X e escreva um relatório comparativo" gera plano, três subagentes em paralelo e um relatório em Markdown no espaço, com o DAG visível no cockpit.
- O orçamento total (pai + filhos) nunca passa do limite do pai.
- Subagente que falha não derruba o pai: o pai recebe o erro como resultado e decide.

---

## F7. Crawler completo (2 a 3 semanas)

**Objetivo.** Igualar e passar o crawl4AI: rastrear sites inteiros, extrair dados estruturados e entregar Markdown pronto para LLM.

**Como supera:** binário único sem Python nem Playwright para instalar, cache e retomada de rastreamento pelo mesmo checkpoint do F4, extração estruturada validada por JSON Schema, e o rastreamento pode ser uma ferramenta do agente ou um serviço por API.

### Funcionalidades
- **Busca de página em dois níveis**: HTTP simples primeiro; se a página precisa de JavaScript (heurística: pouco texto, `<noscript>`, framework detectado) cai para o navegador CDP do F2.
- **Rastreamento**: BFS, DFS e "melhor primeiro" (pontuação por relevância a uma consulta), com profundidade, máximo de páginas, filtros de URL (glob e regex), mesmo domínio ou não, leitura de `sitemap.xml`, `robots.txt` e limite por domínio (`governor`).
- **Saídas**: Markdown limpo, Markdown "ajustado" (só o trecho relevante à consulta, por BM25), links internos e externos, imagens com texto alternativo, tabelas, metadados (OpenGraph, JSON-LD).
- **Extração estruturada**: por seletores CSS/XPath (sem LLM, barato) ou por LLM com JSON Schema (o resultado é validado e, se falhar, o modelo corrige).
- **Cache** por URL + ETag/Last-Modified; reexecução só busca o que mudou.
- **Sessões**: login com perfil persistente do `zylos-browser-persistent`; credenciais do cofre; captcha ou 2FA vira `humano.perguntar` com takeover do navegador.

### API
`POST /api/v1/crawl {url, modo, profundidade, max_paginas, filtros, extracao?}` → `202 {crawl_id}`; `GET /api/v1/crawl/:id` (progresso e resultados); `GET /api/v1/crawl/:id/eventos` (SSE). Ferramenta do agente: `web.rastrear`. CLI: `zylos-cli crawl <url> --profundidade 2 --saida pasta/`.

### Aceite
- Benchmark contra o crawl4AI em 50 páginas fixas (documentação, blog, e-commerce, página só JavaScript): mesma ou maior cobertura de texto principal, medida por sobreposição com um gabarito, e tempo total menor.
- Rastreamento de 500 páginas interrompido no meio retoma sem rebuscar o que já foi.

---

## F8. Editor visual de fluxos que executa (3 semanas)

**Objetivo.** Montar fluxos arrastando blocos no cockpit e executá-los com o motor real, como no langflow.

**Como supera:** o fluxo é o mesmo DAG do `/orchestrate` (texto versionável em TOML/JSON, revisável em PR), executa com checkpoint, aprovação e rastro, e roda no mesmo binário.

### Blocos
Entrada (texto, arquivo, webhook, agenda), Agente (bot + ferramentas), Ferramenta, Condição, Laço sobre lista, Juntar, Humano (aprovação/pergunta), Saída (texto, arquivo, integração).

### Implementação
- Formato `Fluxo { id, versao, nos: Vec<No>, arestas: Vec<Aresta>, entradas_schema, saidas_schema }` em `crates/zylos-fluxos` (novo), validado (ciclos via `petgraph`, tipos de porta compatíveis).
- O `swarm_dag_panel.rs`/`tasks_dag.rs` do cockpit viram editor (arrastar, ligar portas, painel de propriedades gerado do JSON Schema de cada bloco).
- Execução: cada nó vira passo do motor; o cockpit pinta o nó em execução, concluído ou com erro, ao vivo, pelo SSE.
- Rotas: `GET/POST/PUT/DELETE /api/v1/fluxos`, `POST /api/v1/fluxos/:id/executar`, `GET /api/v1/fluxos/:id/versoes`.
- Agendamento (cron) e gatilho por webhook reaproveitam o `scheduler.rs` do `zylos-skills`.
- Importação de fluxos simples do langflow (JSON) como conveniência: mapeia os componentes equivalentes e avisa os que não existem.

### Aceite
- Um fluxo "a cada manhã, rastreie 3 sites, resuma com um agente e mande no Slack após aprovação" é montado só pela interface e roda pela agenda.
- O mesmo fluxo exportado em TOML, editado à mão e importado de volta, continua igual na tela.

---

## F9. Empresa de agentes (2 a 3 semanas)

**Objetivo.** Organizar vários bots como uma equipe com papéis, chefe, metas e orçamento, como paperclip, com um catálogo de personas prontas como agency-agents, e coordenação de enxame como ruflo.

**Como supera:** cada "funcionário" é um agente real com rastro, orçamento e aprovação; as metas usam o `zylos-goals` e o custo vem do F5; o catálogo de personas é testado por avaliações antes de ir para o catálogo.

### Funcionalidades
- **Organograma**: `~/.zylos/empresas/<nome>/empresa.toml` com cargos, quem responde a quem e ferramentas por cargo. Tela no cockpit (reaproveita `employee_governance_panel.rs` e `agent_avatars.rs`).
- **Metas e tarefas**: metas do `zylos-goals` viram tarefas atribuídas a cargos; o "chefe" (um agente) quebra metas em tarefas e delega com `agente.delegar`.
- **Pulso (heartbeat)**: cada funcionário acorda em horário configurado, vê suas tarefas e trabalha; resultado fica no quadro.
- **Orçamento** mensal por empresa e por cargo, com corte automático e aviso.
- **Catálogo de personas**: 30 a 50 perfis em `personas/` (pesquisador, redator, revisor de código, analista financeiro, SRE...), cada um com `ALMA.md`, ferramentas sugeridas e um dataset de avaliação mínimo. O `zylos-personalities` existente vira o carregador.
- **Enxame (ruflo)**: modos de coordenação além do chefe: "votação" (N agentes respondem, o painel adversarial `zylos-panel` decide) e "debate" (dois agentes se contestam e um juiz conclui).

### Aceite
- Uma empresa de 4 cargos recebe a meta "publicar um post técnico por semana" e produz o rascunho com pesquisa, escrita e revisão, dentro do orçamento, com aprovação antes de publicar.

---

## F10. Memória com embeddings reais (2 semanas)

**Objetivo.** Busca semântica de verdade na memória e em documentos (RAG), local.

**Como supera:** embeddings locais sem serviço externo (o ruflo e o langchain dependem de provedores ou de Python), com o grafo de contexto e a detecção de contradição que o `zylos-memory-system` já tem.

### Implementação
- Trait `Embeddings` com dois backends: local (`fastembed`, ONNX, modelo multilíngue pequeno, roda em CPU no Windows) e remoto (rota `/embeddings` da língua OpenAI).
- Os embeddings passam a ser gerados ao gravar (`memoria.lembrar`, documentos importados, páginas do crawler) e guardados no `VectorStore` existente (em memória para poucos itens; LanceDB, que já é dependência, para muitos).
- Busca híbrida: BM25 + vetor com fusão por posição recíproca (RRF), e depois o `BriefAwareReranker` existente.
- Ingestão de documentos: PDF, DOCX, Markdown, HTML em pedaços com sobreposição; ferramenta `documentos.buscar`.
- O `/api/v1/orchestrate memory/consolidate` de demonstração é substituído pela consolidação real sobre o banco do tenant.

### Aceite
- Em um conjunto de 200 perguntas sobre a documentação do próprio repositório, a busca híbrida acerta o trecho certo entre os 5 primeiros em pelo menos 85% dos casos (medido no F5).

---

## F11. Extensões (3 a 4 semanas, em paralelo)

| Item | Concorrente | O que fazer | Aceite |
|---|---|---|---|
| **Testes de app mobile** | maestro | Ferramentas `mobile.*` sobre ADB (Android) e `xcrun simctl` (iOS, só no Mac): tocar, digitar, rolar, capturar tela, ler árvore de acessibilidade. Fluxos de teste em YAML no estilo "toque em 'Entrar', espere 'Bem-vindo'", que um agente escreve a partir de uma descrição e o executor roda sem LLM depois. Captura vai para o `zylos-vlm-ocr` para asserções visuais | Fluxo de login num app de exemplo Android roda no emulador do CI |
| **Agente de código completo** | grok-build | Expande o perfil `programador` do F6: entender repositório (mapa de símbolos com `tree-sitter`), editar vários arquivos, rodar testes, abrir PR via integração GitHub | Corrige um bug semeado num repositório de teste e o teste passa |
| **Multimodelo e roteamento** | AnyModelBot | `zylos-router` escolhe modelo por tarefa (barato para resumo, forte para planejamento), com fallback quando um provedor falha e telemetria de acerto de cache (já listada como gap) | Queda simulada de um provedor não interrompe a execução |
| **Canais** | AnyModelBot, awesome-grok-bot | Bots respondem em Telegram, Discord, WhatsApp (oficial), Feishu e WeChat (já existem) usando o motor, com a mesma aprovação | Bot responde no Telegram usando ferramenta |
| **Visualização de dados multimodais** | rerun | Ferramenta `grafico.criar` (gera Vega-Lite) e visualizador de séries e imagens das execuções no cockpit; não é um concorrente direto, então só o necessário para dados que os agentes produzem | Agente gera gráfico a partir de CSV e ele aparece no chat |
| **Interface gerada pelo agente** | hallmark, CopilotKit | Agente devolve "componentes" (tabela, formulário, gráfico) que o cockpit desenha, via `CUSTOM` do AG-UI | Agente pede dados por um formulário desenhado no chat |

---

## F12. Release v1.0 (1 a 2 semanas)

- **E2E** (`tests/zylos-e2e`): 10 cenários de ponta a ponta (do `TASKS.md` e deste plano) contra provedor falso no CI e contra provedor real toda noite.
- **Benchmark público** em `docs/benchmarks/`: memória por agente parado e ativo, tempo até o primeiro token, custo por tarefa, comparação de crawler com o crawl4AI, comparação de laço com um agente LangGraph equivalente (mesmo modelo, mesmas tarefas), com scripts para qualquer um repetir.
- **Cockpit** (restante do Sprint 6.2): SSR com hidratação, PWA offline para leitura de rastros, i18n pt-BR/en.
- **Empacotamento**: instalador Windows do `zylos-desktop` (Tauri) com gateway embutido, imagem Docker, Helm chart (já existe a pasta `helm/`), `cargo install`.
- **Release notes**, `CHANGELOG.md`, tag `v1.0.0`.
- **Documentação**: guia "primeiro agente em 5 minutos", referência das ferramentas, guia de segurança para operadores.

---

## Segurança transversal (vale para todas as fases)

| Ameaça | Defesa | Onde |
|---|---|---|
| Injeção de prompt vinda de página, arquivo ou resultado de MCP | Conteúdo externo vai envolvido em marcação de "dados não confiáveis" e nunca no papel de sistema; ferramentas com efeito externo pedem aprovação mesmo quando "o texto mandou"; detector de instruções suspeitas no resultado (reaproveita `zylos-agent-shield`) baixa a confiança e avisa no rastro | F1/F2 |
| Vazamento de dados para fora | `EgressChecker` em todo argumento de ferramenta com `envia_para_fora`; bloqueio de chaves, CPF, cartões e segredos do cofre | F2 |
| SSRF e acesso à rede interna | `web.ler`/crawler bloqueiam IP privado, link-local e metadados de nuvem, depois de resolver o DNS | F2/F7 |
| Fuga da sandbox | Docker sem rede por padrão, usuário não root, sistema de arquivos só leitura exceto `/work`, `--pids-limit`; WASM sem WASI de rede | F2 |
| Fuga do espaço de trabalho | Caminhos canônicos presos à pasta; links simbólicos recusados | F2 |
| Custo descontrolado | Limites por execução, por bot, por empresa e por dia; corte duro | F1/F5/F9 |
| Repetição de efeito após queda | Resultado tri-estado e confirmação humana para `desconhecido` | F4 |
| Chaves em logs | Teste que procura a chave falsa em toda saída, em todas as fases | F1 em diante |
| Servidor MCP malicioso | MCP novo entra com perfil `EscreveExterno` e precisa ser classificado pelo operador; processos stdio rodam com ambiente mínimo | F2 |

---

## Sequência de PRs sugerida (pequenos e revisáveis)

1. `chore/daemon-local-guard` (as mudanças locais do Windows)
2. `docs/readme-verdadeiro` (0.2 a 0.4)
3. `refactor/aprovacao-unica` (0.6)
4. `chore/simulados-explicitos` + `-Dwarnings` (0.5, 0.7)
5. `feat/pensar-conversa-ferramentas` (1.1 a 1.4)
6. `feat/agente-laco` (1.5, 1.6, 1.8)
7. `feat/gateway-execucoes` (1.7)
8. `feat/ferramentas-base` (2.1, 2.2, 2.5)
9. `feat/web-ler-e-buscar` (2.3, 2.4)
10. `feat/codigo-executar` (2.6)
11. `feat/mcp-cliente-servidor` (2.8, 2.10)
12. `feat/navegador-cdp` (2.7)
13. `feat/integracoes-e-skills-como-ferramentas` (2.9)
14. `feat/agui-ao-vivo` (F3)
15. `feat/execucao-duravel` (F4)
16. `feat/rastro-e-custo`, `feat/avaliacoes` (F5)
17. Daí em diante, um PR por bloco de cada fase.

Cada PR: testes novos passando, CI verde, nada de código simulado sem marcação, e `docs/` atualizado na mesma PR.

---

## Métricas de sucesso

| Métrica | Meta na v1.0 |
|---|---|
| Tarefas do conjunto de referência (30 tarefas de pesquisa, dados e código) concluídas corretamente | ≥ 80% com um modelo de ponta |
| Memória do gateway com 10 agentes parados | < 150 MB |
| Tempo do pedido ao primeiro token na tela | < 1,5 s além da latência do provedor |
| Execuções com rastro completo | 100% |
| Efeitos externos duplicados nos testes de caos | 0 |
| Sobreposição de texto principal no benchmark de crawler | ≥ crawl4AI |
| Custo por tarefa igual ou menor que o de um agente LangGraph equivalente | sim, medido no benchmark |

---

## Decisões que dependem do Victor

1. **Provedor de busca padrão**: Brave (chave grátis com limite), Tavily, Exa ou SearXNG próprio (sem chave, mais trabalho de operar). Recomendação: SearXNG como padrão sem custo + Brave opcional.
2. **Modelo padrão dos bots novos**: um modelo de ponta para planejamento e um barato para resumo e subagentes.
3. **Docker Desktop no Windows**: se não estiver instalado, `codigo.executar` cai para WASM, que é mais limitado (sem pacotes nativos de Python).
4. **Licença do catálogo de personas**: escrever do zero ou adaptar de projetos abertos com licença compatível (conferir a licença de cada um antes).
5. **Até onde ir no F11**: maestro e rerun são produtos de nicho; dá para pular sem afetar o núcleo.

---

## Premissas e limites deste plano

- As estimativas consideram uma pessoa trabalhando com agentes de código, no ritmo dos últimos PRs do repositório (#23 a #43 em cerca de 2 dias). Servem para ordenar o trabalho, não como prazo.
- A comparação com os concorrentes usa o que conheço de cada projeto até meados de 2026; não reli os repositórios deles para este plano. Antes de começar cada fase, vale ler o README atual do concorrente daquela fase para ajustar os critérios de "supera".
- Nomes de crates externos (`eventsource-stream`, `dom_smoothie`, `htmd`, `texting_robots`, `chromiumoxide`, `rmcp`, `fastembed`, `opentelemetry-otlp`, `governor`, `similar`, `tree-sitter`) precisam ter versão e licença conferidas no `deny.toml` na hora de adicionar.
- Nada foi alterado no repositório para escrever este plano.
