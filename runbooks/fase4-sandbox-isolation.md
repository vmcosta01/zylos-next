# Fase 4: Sandbox Isolation — Runbook Zylos-Next

Data: 2026-12-15. Este runbook descreve o que o código faz hoje, para UMA pessoa que
não programa e para o próprio agente zylos que executa o procedimento.

## Visão Geral

O `crates/zylos-sandbox` isola a execução de código que o agente precisa rodar no seu
PC. Ele não é um programa que você abre: é uma parte do `zylos-gateway` (que roda em
`127.0.0.1:3000`) e serve de base para os executores de código e para os plugins
WebAssembly de skills.

O que existe hoje no código:

- **Sandbox WASM** (`wasmtime` 36.0.24 e `wasmtime-wasi`): roda componentes WebAssembly
com memória e combustível (fuel) limitados, com instantâneo (snapshot) para pausar e
retomar.
- **Sandbox Docker** (`bollard`): um contêiner por execução, com limites de CPU e
memória e `auto_remove` (o contêiner se apaga sozinho no fim).
- **Sandbox nativo por sistema** (`nativo_windows.rs`, `nativo_linux.rs`,
`nativo_macos.rs`): no Windows usa AppContainer + Job Object (F17.10); no Linux,
Landlock + seccomp; no macOS, Seatbelt.
- **Sandbox WSL** (`executor_wsl.rs`) para rodar Linux dentro do Windows.
- **Níveis de isolamento** (`niveis.rs`, `niveis_docker.rs`): a regra que escolhe qual
executor usar para cada comando.
- **Plugins de skill WASM** (`plugin_skill.rs`): cada plugin é um componente do mundo
`zylos:skill/skill` (definido em `crates/zylos-sandbox/wit/skill.wit`) que recebe um
JSON e devolve um JSON, podendo pedir `host::http` e `host::email` ao gateway.
- **Saída vigiada**: o `zylos-egress` é o injetor do proxy de saída (F56.12); os
executores gravam o recibo de saída antes de enviar dados para fora.
- **Rotas no gateway**: `/sandboxes`, `/sandboxes/:id`, `/sandboxes/:id/arquivos`,
`/sandboxes/:id/exec`, `/sandboxes/:id/instantaneo`, `/sandboxes/:id/renovar`.

O que NÃO existe mais (não procure): navegador "anti-detect", impressão digital de
navegador, contexto por agente e loja de perfis — na F24 foram para
`arquivo/modulos/` (o navegador de verdade hoje é o CDP do `crates/zylos-browser`).
O benchmark de `crates/zylos-sandbox/benches/sandbox.rs` é só um marcador de lugar
(`sandbox_placeholder`): não há números de desempenho medidos para citar.

### Componentes

- `crates/zylos-sandbox/src/lib.rs` — junção do crate.
- `crates/zylos-sandbox/src/executor.rs`, `executor_wasm.rs`, `executor_nativo.rs`,
`executor_conteiner.rs`, `executor_wsl.rs` — os executores.
- `crates/zylos-sandbox/src/niveis.rs`, `niveis_docker.rs` — escolha do executor.
- `crates/zylos-sandbox/src/docker_sandbox.rs` — ciclo de vida do contêiner Docker.
- `crates/zylos-sandbox/src/wasm_sandbox.rs` — WASM com snapshot/resume.
- `crates/zylos-sandbox/src/plugin_skill.rs` — plugins de skill WASM.
- `crates/zylos-sandbox/src/sandboxes.rs` — gerência das sandboxes vivas.
- `crates/zylos-sandbox/src/segredos.rs` — segredos dentro da sandbox.
- `crates/zylos-sandbox/plugins/` — plugins reais (ex.: `divisao`, `hermes-xlsx-csv`,
`hermes-docx-read`, `qwen-mm-*`).
- `crates/zylos-sandbox/wit/skill.wit` — contrato do mundo `zylos:skill/skill`.

## Nível Senior

Decisões e trocas (trade-offs) que o código fez:

| Decisão | Escolha | Alternativa descartada | Motivo |
|---|---|---|---|
| Motor WASM | `wasmtime` 36.0.24 com fuel e limite de memória | rodar script direto no PC | loop infinito e acesso a arquivo ficam barrados pelo motor |
| Contêiner | `bollard` (API assíncrona do Docker) | chamar a CLI `docker` | sem processo extra, controle de limites por cgroups |
| Nativo | APIs do próprio sistema (AppContainer/Job Object, Landlock, Seatbelt) | só Docker | funciona sem Docker instalado |
| Plugin de skill | componente WASM do mundo `zylos:skill/skill` | porte chamado como processo | o host controla rede e e-mail (`host::http`, `host::email`) |
| Saída de dados | recibo de egress antes do envio (`zylos-egress`) | confiar no porte | segredo nunca sai sem recibo |

Pontos de extensão: um executor novo entra como mais um módulo em `src/` e uma regra
em `niveis.rs`; um provedor de busca não é assunto deste crate (fica em
`crates/zylos-search-mcp`); OCR fica em `crates/zylos-vlm-ocr`.

Modelo de segurança: o padrão é negar. A sandbox WASM nasce sem rede e sem sistema de
arquivo, salvo o que `host::http` libera pelo gateway; o Docker usa limites de CPU e
memória e rede controlada; o nativo usa o isolamento do próprio sistema operacional.

## Nível Pleno

### Compilar e testar



```bash
  cargo build -p zylos-sandbox
  cargo test -p zylos-sandbox
  cargo xtask plugins
  cargo test -p xtask


```

Esperado: build sem erro; testes do crate passam; `cargo xtask plugins` compila os
plugins para `wasm32-unknown-unknown` e grava os componentes em
`crates/zylos-sandbox/tests/plugins/` (ex.: `divisao.wasm`, `hermes-xlsx-csv.wasm`);
`cargo test -p xtask` passa inclusive a checagem de links.

Os plugins vivem FORA do workspace (cada pasta em `plugins/` tem o próprio
`[workspace]` vazio no `Cargo.toml`): por isso a compilação deles é feita pelo
`cargo xtask plugins`, não pelo build normal.

### Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_SANDBOX_API` | endereço da API de sandbox externa, quando usada |
| `ZYLOS_SANDBOX_HOST` | host das sandboxes |
| `ZYLOS_SANDBOX_IMAGENS` | imagens Docker permitidas |
| `ZYLOS_SANDBOX_MAX_POR_TENANT` | teto de sandboxes ao mesmo tempo por tenant |
| `ZYLOS_SANDBOX_TTL_MAX_S` | tempo de vida máximo de uma sandbox (segundos) |
| `ZYLOS_CODIGO_EXECUTORES` | quais executores de código estão ligados |
| `ZYLOS_CODIGO_IMAGEM_PYTHON` / `ZYLOS_CODIGO_IMAGEM_NODE` / `ZYLOS_CODIGO_IMAGEM_BASH` | imagens Docker de cada runtime |
| `ZYLOS_CODIGO_MEMORIA_MB` | limite de memória por execução |
| `ZYLOS_CODIGO_MAX_ARTEFATO_MB` | tamanho máximo de artefato produzido |
| `ZYLOS_EXIGIR_DOCKER` | exigir Docker para o executor de código |
| `ZYLOS_EXIGIR_NATIVO` | exigir o executor nativo |

### Rotas HTTP (gateway em `127.0.0.1:3000`)

| Rota | Método | O que faz |
|---|---|---|
| `/sandboxes` | POST | cria uma sandbox |
| `/sandboxes/:id` | GET | consulta o estado de uma sandbox |
| `/sandboxes/:id/arquivos` | GET | lista os arquivos da sandbox |
| `/sandboxes/:id/exec` | POST | executa um comando dentro dela |
| `/sandboxes/:id/instantaneo` | POST | tira um instantâneo (snapshot) |
| `/sandboxes/:id/renovar` | POST | renova o tempo de vida |

Checklist operacional:

1. Gateway de pé: `GET /api/v1/health` responde.
2. Docker de pé (só se for usar contêiner): `docker info` responde.
3. Plugins compilados: `crates/zylos-sandbox/tests/plugins/` tem os `.wasm`.
4. Rotas respondem com JSON (ver passo a passo abaixo).

## Nível Júnior

Passo a passo para ver a sandbox funcionando. Cada passo diz o que fazer, o comando
exato e o que se espera ver.

**Passo 1 — conferir que o gateway está de pé.**
Comando: `curl http://127.0.0.1:3000/api/v1/health`
Esperado: uma resposta JSON de saúde (sem erro de conexão). Se der erro de conexão,
ligue o gateway antes de continuar.

**Passo 2 — criar uma sandbox.**
Comando: `curl -X POST http://127.0.0.1:3000/sandboxes`
Esperado: JSON com o `id` da sandbox criada. Guarde esse id para os próximos passos.

**Passo 3 — consultar a sandbox.**
Comando: `curl http://127.0.0.1:3000/sandboxes/SEU_ID`
Esperado: JSON com o estado atual (criada, tempo de vida restante).

**Passo 4 — rodar algo dentro dela.**
Comando: `curl -X POST http://127.0.0.1:3000/sandboxes/SEU_ID/exec -d "..."` (corpo no
formato que a rota pede).
Esperado: JSON com o resultado da execução. Se o comando tentar acessar algo proibido,
a resposta mostra o bloqueio — isso é a sandbox funcionando, não um defeito.

**Passo 5 — ver os arquivos.**
Comando: `curl http://127.0.0.1:3000/sandboxes/SEU_ID/arquivos`
Esperado: lista JSON dos arquivos que a execução deixou.

**Passo 6 — instantâneo e renovação.**
Comando: `curl -X POST http://127.0.0.1:3000/sandboxes/SEU_ID/instantaneo` e depois
`curl -X POST http://127.0.0.1:3000/sandboxes/SEU_ID/renovar`
Esperado: JSON confirmando o snapshot e o novo prazo de vida.

**Pela CLI.** O subcomando `zylos sandbox` (variante `Sandbox` da CLI) e o subcomando
`PrepararWsl` (prepara o WSL para o executor WSL no Windows) cobrem os mesmos
cuidados sem digitar curl. Use `zylos --help` para ver o uso exato da sua versão.

Problemas comuns:

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| criação de sandbox falha pedindo Docker | executor de contêiner escolhido e Docker desligado | ligue o Docker ou defina `ZYLOS_EXIGIR_NATIVO` |
| execução morre rápido | limite de memória ou de tempo atingido | ajuste `ZYLOS_CODIGO_MEMORIA_MB` ou revise o código executado |
| `cargo xtask plugins` falha | alvo `wasm32-unknown-unknown` não instalado | instale o alvo do Rust e rode de novo |
| plugin não aparece | componentes não compilados | rode `cargo xtask plugins` e confira `crates/zylos-sandbox/tests/plugins/` |

Regra de segurança (vale sempre): nunca desligue os limites da sandbox para "fazer
funcionar" — o limite que barrou a execução é o recurso funcionando.

## Referências Cruzadas

- Código: `crates/zylos-sandbox/` (src, plugins, wit, benches), `crates/zylos-egress/`
(proxy de saída e recibo), `crates/zylos-browser/` (navegador real via CDP),
`crates/zylos-search-mcp/` (busca), `crates/zylos-vlm-ocr/` (OCR).
- Executores de código que usam a sandbox: variáveis `ZYLOS_CODIGO_*` e rotas
`/sandboxes*` no gateway.
- Índice de documentos: `docs/INDICE.md` — rode `cargo xtask indice` ao mudar este
arquivo e `cargo xtask links` (ou `cargo test -p xtask`) para conferir os links.
- Índice de runbooks: `runbooks/README.md` — atualize a entrada desta fase na mesma
sessão em que editar este documento.
- Skill pai: `runbook-builder` (`skills/`), que define a estrutura de três níveis
usada aqui (Senior / Pleno / Júnior).

## Ver também

- [Runbook: Fases 4–7B — Sandbox, Skills, Search e Verificação (padrões CORTEX)](fase4-7b-sandbox-skills-cortex.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](rb-zylos-executores-codigo.md)
- [Runbook — zylos-browser (navegador real via CDP + WebMCP)](zylos-browser.md)
