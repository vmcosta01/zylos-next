# Runbook: Fases 4–7B — Sandbox, Skills, Search e Verificação (padrões CORTEX)

## Visão Geral

Este runbook cobre os módulos das fases 4 a 7B do zylos-next, um sistema de agentes de IA em Rust que roda no PC de uma só pessoa (gateway local em `127.0.0.1:3000`, gerenciado pela CLI `zylos` e pelo cockpit web). Assunto do runbook:

- **Sandbox de execução** (`crates/zylos-sandbox`): execução isolada de código em WASM (wasmtime), Docker, WSL, executores nativos por sistema (AppContainer + Job Object no Windows, Landlock + seccomp no Linux, Seatbelt no macOS), além de plugins WASM de skills portadas pelo assimilador.
- **Skills** (`crates/zylos-skills`): registro de skills com contrato formal, eval flywheel, grafo de evolução, glossário, lint de escrita e exportação.
- **Busca paralela** (`crates/zylos-search-mcp`): motor de busca com fan-out para vários provedores, deduplicação por URL e fusão por score. Provedores reais: SearXNG (padrão, sem chave), Brave, Tavily e Exa.
- **Verificação e painel adversarial** (`crates/zylos-verification` e `crates/zylos-panel`): níveis de certeza (`Ground`), provas com evidências, guardrail de falso-sucesso e agregação de votos de juízes com refutação aterrada.

Este documento é a operação desses módulos pelo próprio agente zylos e pelo dono (que não programa). Não existe equipe, plantão nem infraestrutura em nuvem.

## Nível Sênior

Decisões de arquitetura que explicam por que o sistema é do jeito que é:

| Decisão | Alternativa rejeitada | Motivo |
|---|---|---|
| WASM (wasmtime 36) como executor padrão de plugins/skills | Rodar scripts Python de fora | O componente WASM é portado para Rust pelo `zylos-assimilator` e roda isolado, sem confiar no porte; sem dependência de runtime instalado |
| Sandbox nativo por sistema operacional para processos | Só Docker | O PC do dono é Windows; Docker pode não estar instalado. O código tem `nativo_windows.rs` (AppContainer + Job Object), `nativo_linux.rs` e `nativo_macos.rs`, além de `executor_wsl.rs` e `executor_conteiner.rs` |
| SearXNG auto-hospedado como provedor de busca padrão | Exigir chave de API paga | Sem chave, sem custo e sem rede externa obrigatória (`ZYLOS_SEARXNG_URL`, padrão `http://127.0.0.1:8888`) |
| Prova formal pequena e pura | Prova de tudo | `crates/zylos-verification` guarda `Ground` (Observado, Confirmado, Crido), `Proof` e `Guardrail`; o painel (`zylos-panel`) é determinístico, só `serde`, e agrega votos com regra de refutação |

Modelo de segurança do sandbox: toda execução de código de fora passa por níveis de isolamento (`crates/zylos-sandbox/src/niveis.rs`), com cofre de segredos (`segredos.rs`) injetado pelo proxy de egress (`zylos-egress`). Plugins WASM só falam com o host pelo mundo `zylos:skill/skill` (WIT em `crates/zylos-sandbox/wit/skill.wit`), que expõe `host::http` e `host::email` controlados.

## Nível Pleno

### Comandos de build e teste

```bash
cargo test -p zylos-sandbox
cargo test -p zylos-search-mcp
cargo test -p zylos-skills
cargo test -p zylos-panel
cargo test -p zylos-verification
cargo clippy --workspace -- -D warnings
```

Para compilar os plugins WASM de skills (fora do workspace):

```bash
cargo xtask plugins
```

Isso compila para `wasm32-unknown-unknown` e grava os componentes em `crates/zylos-sandbox/tests/plugins/` (ex.: `divisao.wasm`, `hermes-docx-read.wasm`, `hermes-xlsx-csv.wasm`, `hermes-pptx-read.wasm`).

### Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_SANDBOX_API` | Endereço da API de sandboxes |
| `ZYLOS_SANDBOX_HOST` | Host dos containers de sandbox |
| `ZYLOS_SANDBOX_IMAGENS` | Imagens de container permitidas |
| `ZYLOS_SANDBOX_MAX_POR_TENANT` | Limite de sandboxes simultâneas |
| `ZYLOS_SANDBOX_TTL_MAX_S` | Tempo de vida máximo de uma sandbox |
| `ZYLOS_BUSCA_PROVEDORES` | Lista de provedores de busca, separada por vírgula (`searxng,brave,tavily,exa`); sem ela, usa SearXNG e os que tiverem chave |
| `ZYLOS_SEARXNG_URL` | Endereço do SearXNG (padrão `http://127.0.0.1:8888`) |
| `ZYLOS_SKILLS_DIR` / `ZYLOS_SKILLS_PATH` | Onde ficam as skills |
| `ZYLOS_SKILLS_EXIGIR_ASSINATURA` | Exige assinatura Ed25519 da skill antes de carregar |
| `BRAVE_API_KEY`, `TAVILY_API_KEY`, `EXA_API_KEY` | Chaves dos provedores de busca opcionais |

O SearXNG precisa ter `json` em `search.formats` no `settings.yml` dele.

### Rotas do gateway

| Rota | O que faz |
|---|---|
| `POST /sandboxes` | Cria uma sandbox |
| `GET /sandboxes/:id` | Consulta uma sandbox |
| `POST /sandboxes/:id/exec` | Executa um comando dentro dela |
| `GET /sandboxes/:id/arquivos` | Lista arquivos da sandbox |
| `POST /sandboxes/:id/instantaneo` | Tira um instantâneo (snapshot) |
| `POST /sandboxes/:id/renovar` | Renova o tempo de vida |
| `GET /skills/instaladas` | Lista skills instaladas |
| `GET /skills/instaladas/:nome` | Detalhe de uma skill |
| `POST /skills/from-cli` | Gera skill a partir do `--help` de uma CLI (`zylos-cli-skill-gen`) |
| `POST /skills/:nome/assimilate` | Inicia a assimilação de uma skill de fora em código Rust nativo |
| `POST /skills/:nome/assimilate/porte` e `/instalar` | Continua o fluxo do assimilador |
| `GET /skills/contracts` | Lista os contratos formais das skills |
| `GET /skills/sugeridas` | Skills sugeridas |
| `GET /ok/search` e `GET /semjson/search` | Busca |

### Subcomandos da CLI

- `zylos sandbox` — operar sandboxes (criar, listar, executar).
- `zylos skills` — listar, ler e validar skills.

Erros comuns:

| Erro | Causa | Correção |
|---|---|---|
| SearXNG devolve HTML em vez de JSON | `json` fora de `search.formats` no `settings.yml` | Acrescentar `json` aos formatos e reiniciar o SearXNG |
| Provedor de busca falha mas a busca volta parcial | Comportamento esperado do fan-out | Ver `SearchMeta.provider_timings` na resposta para achar o provedor lento |
| `AllProvidersFailed` | Todos os provedores caíram ou timeout | Conferir `ZYLOS_SEARXNG_URL` e as chaves de API |
| Skill recusada no carregamento | Lint de escrita (`crates/zylos-skills/src/escrita.rs`) bloqueou, ou assinatura exigida ausente | Rodar `zylos skills validar <pasta>` e ler os achados; assinar com `zylos assinar <pasta>` |
| Container Docker não sobe | Docker Desktop desligado | Iniciar o Docker Desktop e tentar de novo, ou usar executor nativo/WSL |

## Nível Júnior: passo a passo

Cada passo diz o que fazer, o comando e o que se espera ver.

1. **Conferir que o gateway está de pé.** Entrada: nada. Comando: abrir `http://127.0.0.1:3000/api/v1/health` no navegador. Saída esperada: resposta de saúde sem erro.
2. **Listar skills instaladas.** Entrada: gateway de pé. Comando: `zylos skills listar`. Saída esperada: nomes e descrições das skills; nada listado significa que `ZYLOS_SKILLS_DIR` aponta para pasta vazia.
3. **Validar uma skill nova antes de instalar.** Entrada: pasta com `SKILL.md`. Comando: `zylos skills validar <pasta>`. Saída esperada: lista vazia de problemas (o lint bloqueia a skill se a última seção não for autoconferência ou se números não tiverem rótulo de origem).
4. **Criar uma sandbox e executar algo.** Entrada: gateway de pé. Comando: `zylos sandbox` (o subcomando mostra as opções) ou `POST /sandboxes` e depois `POST /sandboxes/:id/exec`. Saída esperada: identificador da sandbox e saída do comando executado; código de execução isolado do host.
5. **Verificar a busca paralela.** Entrada: SearXNG rodando em `http://127.0.0.1:8888`. Comando: `GET /ok/search?...` pelo navegador ou `zylos` com o subcomando de busca. Saída esperada: resultados mesclados com deduplicação por URL; se um provedor falhar, os outros ainda respondem (resultado parcial).
6. **Conferir o painel adversarial depois de uma tarefa.** Entrada: execução registrada. Comando: `cargo test -p zylos-panel` para a lógica, e olhar `PanelDecision` no uso do gateway (aprovado/não aprovado, refutações, votos filtrados por auto-julgamento). Saída esperada: decisão agregada; se `guardrail_deterministico` ou `detector_falso_sucesso` dispararam, a aprovação foi bloqueada de propósito — não force.
7. **Portar uma skill de fora (assimilador).** Entrada: código original de uma skill/CLI de fora. Comando: `POST /skills/:nome/assimilate`, conferir o porte com `POST /skills/:nome/assimilate/porte` e instalar com `POST /skills/:nome/assimilate/instalar`. Saída esperada: skill em Rust nativo com o SHA-256 do conteúdo fixado; mudou o conteúdo, repete o consentimento.
8. **Gate antes de instalar qualquer coisa nova.** Critério: skill validada pelo lint (passo 3), assinada se `ZYLOS_SKILLS_EXIGIR_ASSINATURA` estiver ligado, e testes do crate correspondente verdes. Se não passar, pare e não instale.

Regra de escalonamento (para o agente zylos): se um passo falhar duas vezes seguidas e a correção não estiver neste documento, registre a falha e pare; não invente comando que não existe. O que não existe ainda no código: runbook dedicado por plugin, e comando de CLI para o painel adversarial (o painel é usado pelo gateway e testado por `cargo test -p zylos-panel`).

## Referências Cruzadas

- Código: `crates/zylos-sandbox/` (executores em `src/`, plugins em `plugins/`, WIT em `wit/skill.wit`), `crates/zylos-search-mcp/src/` (`engine.rs`, `provider.rs`, `reais.rs`), `crates/zylos-skills/src/` (`contract.rs`, `escrita.rs`, `eval.rs`, `evolution.rs`), `crates/zylos-panel/src/lib.rs`, `crates/zylos-verification/`.
- Crates relacionados: `crates/zylos-assimilator` (porte de skills), `crates/zylos-cli-skill-gen` (skill de `--help`), `crates/zylos-assinatura` (assinatura Ed25519), `crates/zylos-egress` (proxy de saída do sandbox).
- Índice de documentos: `docs/INDICE.md` (atualizado com `cargo xtask indice`; links checados por `cargo xtask links`).
- Manifesto de documentos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.
- Playbook pai e workflow SOAR correspondentes: não existem ainda para esta fase.

## Ver também

- [POP — Sandboxes Docker para execução de código (Procedimento Operacional Padrão)](../playbooks/pop-docker-sandbox.md)
- [Fase 4: Sandbox Isolation — Runbook Zylos-Next](fase4-sandbox-isolation.md)
