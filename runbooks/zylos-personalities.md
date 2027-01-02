# Runbook — zylos-personalities (Personalidades de Agentes)

**Versão:** 2.0
**Data:** 2026-12-15
**Crate:** `crates/zylos-personalities`
**Dependências:** `sqlx`, `serde`, `serde_json`, `serde_yaml`, `chrono`, `uuid`, `sha2`, `hex`, `zylos-migracoes`

---

## 1. Visão Geral

O `zylos-personalities` guarda as identidades dos agentes: uma personalidade diz como o agente fala e decide.

- **Divisões funcionais** (`Division`): Engineering, Research, Operations, Creative, Security, Management, Support e Custom.
- **Estilo de comunicação** (`CommunicationStyle`): tom, verbosidade, emojis, idioma, formato e proatividade.
- **Traços, domínios de expertise e preferências de colaboração** (`BehavioralTrait`, `ExpertiseDomain`, `CollaborationPreference`).
- **Módulos extras:** `roles` (8 papéis de negócio, `EmployeeRole`), `routine_catalog` (rotinas por papel), `guardrails` (regras de bloqueio/aprovação), `plan_first_gate` (plano aprovado antes de executar) e `rate_limiter` (token bucket por papel/employee).
- **Persistência:** SQLite via `zylos-migracoes` (versão pela `PRAGMA user_version`).

O `zylos-gateway` expõe as personalidades nas rotas `GET /personalities`, `GET /personalities/:slug`, `GET /personalities/divisions` e `GET /personalities/stats` (ver `apps/zylos-gateway/src/personalities_api.rs`). O seletor do cockpit recebe a lista de divisões em `GET /api/v1/contrato` (`Division::TODAS`).

---

## 2. Nível Senior — Arquitetura e Decisões

### 2.1 Por que divisões com taxonomia fechada?

| Alternativa | Por que foi rejeitada |
|-------------|----------------------|
| Tags livres | Sem estrutura; difícil navegar |
| Papéis rígidos | Não captura nuances de personalidade |
| Lista plana | Escala mal sem categorização |

O enum `Division` é fechado, mas tem a variante `Custom` para definições livres, e tags completam a busca.

### 2.2 Fingerprint determinístico

`PersonalityProfile::fingerprint()` calcula um SHA-256 sobre os campos estáveis do conteúdo. Campos voláteis (`id`, `created_at`, `updated_at`, `schema_version`) não entram. Mudança no fingerprint = mudança substancial na personalidade. O mesmo padrão existe no `zylos-swarm-orchestrator` (`Task::fingerprint`).

### 2.3 Banco em memória

`PersonalityRegistry::open(":memory:")` usa uma única conexão que nunca é reciclada. Com um pool de várias conexões, as tabelas existiriam só em uma delas ("no such table"). Teste de regressão cobre isso.

### 2.4 Migrações

O banco segue o padrão do `zylos-migracoes` (F18.3): migrações em ordem, versão na `PRAGMA user_version`, cada uma numa transação. Um banco criado antes desse padrão abre na versão nova sem perder dados.

### 2.5 Trade-offs

| Aspecto | Decisão | Motivo |
|---------|---------|--------|
| Storage | SQLite | Consistente com o resto do sistema |
| YAML | `load_from_dir` aceita perfis em YAML | Fácil de escrever à mão |
| Busca | `PersonalityQuery` com filtros opcionais (divisão, tag, texto, ativo, paginação) | Simples e suficiente para uso pessoal |
| Guardrails | Regras declarativas avaliadas por prioridade; sem regra = permitir | A primeira regra que combina decide |
| Rate limit | Token bucket por role/employee, override individual > role > default | Previsível e barato |

---

## 3. Nível Pleno — Operação

### 3.1 Build e testes

| Passo | Comando | Esperado |
|-------|---------|----------|
| Conferir compilação | `cargo check -p zylos-personalities` | `Finished` sem erros |
| Rodar testes | `cargo test -p zylos-personalities` | `test result: ok` (contagem real no final da saída; não há número fixo citado nos fatos) |
| Índice de documentos | `cargo xtask indice` | documento entra no índice |
| Checagem de links | `cargo xtask links` | sem links quebrados |

### 3.2 API pública do crate

```rust
use zylos_personalities::{PersonalityRegistry, PersonalityProfile, Division, PersonalityQuery};

let registry = PersonalityRegistry::open(&caminho).await?; // ou ":memory:"
registry.seed_defaults().await?; // semeia as personalidades padrão se a tabela está vazia
registry.create(&profile).await?;
let p = registry.get_by_slug("slug").await?;
let achados = registry.query(&PersonalityQuery::default()).await?;
let divisoes = registry.list_divisions().await?; // HashMap<String, usize>
let stats = registry.stats().await?; // PersonalityStats: total, ativos, por divisão e por tag
registry.load_from_dir(&pasta).await?; // perfis de arquivos YAML
```

### 3.3 Rotas do gateway

| Rota | O que devolve |
|------|---------------|
| `GET /personalities` | as personalidades registradas |
| `GET /personalities/:slug` | uma personalidade pelo slug |
| `GET /personalities/divisions` | as divisões com contagem |
| `GET /personalities/stats` | estatísticas (`PersonalityStats`) |

Exemplo:

| Passo | Comando | Esperado |
|-------|---------|----------|
| Conferir se responde | `curl http://127.0.0.1:3000/personalities/stats` | JSON com totais |

### 3.4 Variáveis de ambiente

| Variável | Papel |
|----------|-------|
| `ZYLOS_PERSONALITIES_DB` | caminho do banco SQLite de personalidades (única variável citada nos fatos) |

Variáveis como caminho padrão ou chave de seed específica do crate não existem nos fatos: o caminho vem do argumento de `PersonalityRegistry::open`.

### 3.5 Checklist operacional

- [ ] Banco abre sem erro e fica na última versão (`PRAGMA user_version`).
- [ ] Seed rodou se a tabela estava vazia (checar `stats.total`).
- [ ] Slugs são únicos (create com slug repetido devolve erro).
- [ ] Fingerprint muda só quando campos estáveis mudam.

### 3.6 Troubleshooting

| Sintoma | Causa provável | O que fazer |
|---------|----------------|-------------|
| "no such table" | `:memory:` com pool de várias conexões | usar `open` com arquivo, ou a conexão única do crate |
| Erro de slug duplicado | slug já existe | buscar com `get_by_slug` antes de `create`, ou usar `update` |
| Divisão desconhecida ao ler linha | valor gravado não parseia | o crate devolve erro de leitura, não inventa valor |
| Personalidade não aparece no gateway | rota errada ou gateway parado | conferir `GET /personalities` e `GET /api/v1/health` |

---

## 4. Nível Júnior — Passo a passo

Cada passo abaixo é executado pelo próprio agente zylos ou pela pessoa no terminal. **Gate:** só siga para o passo seguinte se o anterior tiver o resultado esperado.

**Passo 1 — Conferir compilação.**
Entrada: repositório na máquina. Comando: `cargo check -p zylos-personalities`. Saída esperada: `Finished` sem erros. Se der erro, pare e leia a primeira mensagem de erro.

**Passo 2 — Rodar os testes.**
Comando: `cargo test -p zylos-personalities`. Saída esperada: `test result: ok`. Se algum teste falhar, pare e registre o nome do teste que falhou.

**Gate de decisão:** com os testes verdes, pode seguir para os passos de uso. Com testes vermelhos, não use o crate para nada.

**Passo 3 — Conferir o gateway.**
Comando: `curl http://127.0.0.1:3000/api/v1/health`. Saída esperada: resposta de sucesso. Se o gateway não responde, o problema é do gateway, não das personalidades.

**Passo 4 — Ver as personalidades.**
Comando: `curl http://127.0.0.1:3000/personalities/stats`. Saída esperada: JSON com o total de perfis, quantos ativos e a distribuição por divisão e tag.

**Passo 5 — Ver uma personalidade.**
Comando: `curl http://127.0.0.1:3000/personalities/<slug>` (troque `<slug>` por um slug do passo 4). Saída esperada: JSON com divisão, estilo de comunicação, traços e tags.

### 4.1 Quando pedir ajuda

- Teste falhando de forma constante → anotar o nome do teste e a mensagem antes de mudar qualquer código.
- Banco em versão antiga → não editar o arquivo SQLite à mão; deixar o `zylos-migracoes` aplicar as migrações na abertura.
- Dúvida de rota → conferir na lista de rotas do gateway; não inventar caminho.

### 4.2 Glossário

| Termo | Definição |
|-------|-----------|
| **Divisão** | categoria funcional que agrupa personalidades (Engineering, Research, Operations, Creative, Security, Management, Support, Custom) |
| **Perfil** | `PersonalityProfile`: identidade completa de um agente |
| **Estilo de comunicação** | tom, verbosidade, emojis, idioma, formato e proatividade |
| **Fingerprint** | SHA-256 do conteúdo estável, para detectar mudanças |
| **Seed** | personalidades padrão inseridas automaticamente se a tabela estiver vazia |
| **Slug** | identificador único de cada personalidade, usado nas rotas |
| **Guardrail** | regra que permite, bloqueia ou exige aprovação para uma ação de um papel |
| **Plan-first gate** | exige um plano aprovado por humano antes de executar uma rotina sensível |

---

## 5. Referências Cruzadas

- **Código:** `crates/zylos-personalities/src/lib.rs`, `crates/zylos-personalities/src/roles.rs`, `arquivo/modulos/zylos-personalities/guardrails.rs`, `arquivo/modulos/zylos-personalities/plan_first_gate.rs`, `arquivo/modulos/zylos-personalities/rate_limiter.rs`, `crates/zylos-personalities/src/routine_catalog.rs`
- **Rotas no gateway:** `apps/zylos-gateway/src/personalities_api.rs`
- **Migrações:** `crates/zylos-migracoes`
- **Contrato com o cockpit:** `crates/zylos-contrato` (divisões em `GET /api/v1/contrato`)
- **Índice de documentos:** `docs/INDICE.md` (atualizar com `cargo xtask indice`)

Nenhum playbook pai ou workflow SOAR correspondente a este crate foi confirmado nos fatos: se existirem, ligue-os aqui depois de conferir o caminho real.

## Ver também

- [POP — Atualização de Regras de Guardrail (Procedimento Operacional Padrão)](../playbooks/pop-guardrail-rule-update.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](../playbooks/soar-guardrail-enforcement.md)
- [Runbook — zylos-goals (Sistema de Metas e OKRs)](zylos-goals.md)
- [Runbook — zylos-swarm-orchestrator (Orquestração Multi-Agente)](zylos-swarm-orchestrator.md)
