# RB-zylos-executores-codigo: Execução de Código sem Docker (F17)

**Versão:** 1.0
**Data:** 2026-12-01
**Fase:** F17 — Executar código sem Docker, com o Windows em primeiro lugar (PRs #60 e #63)
**Componentes:** `crates/zylos-sandbox` (`executor.rs`, `executor_conteiner.rs`, `executor_wasm.rs`, `executor_wsl.rs`), `crates/zylos-ferramentas/src/codigo.rs` (`codigo.executar`, `codigo.executar_wasm`, `codigo.executar_wsl`), `apps/zylos-cli/src/doutor.rs`, `apps/zylos-gateway/src/ferramentas_api.rs` (`/sistema/executores`)
**Playbook Relacionado:** [`soar-guardrail-enforcement.md`](../playbooks/soar-guardrail-enforcement.md) (estratégia de contenção de código de agente)
**POPs Relacionados:** [`pop-executor-wsl-preparar.md`](../playbooks/pop-executor-wsl-preparar.md), [`pop-docker-sandbox.md`](../playbooks/pop-docker-sandbox.md) (só o caminho Docker)
**Plano:** [PLANO-100 §F17](../docs/PLANO-100.md#f17-executar-código-sem-docker-com-o-windows-em-primeiro-lugar-6-a-8-dias) · **Status:** [TRACKRECORD §F17](../docs/TRACKRECORD.md#f17--executar-código-sem-docker)

---

## 1. Visão Geral

`codigo.executar` roda Python, JavaScript e Bash escolhendo o **primeiro executor disponível que entende a linguagem**, numa escada configurável:

| Executor | Linguagens | Isolamento | Quando existe |
|---|---|---|---|
| `docker` | Python, Node, Bash | forte (rootfs só leitura, `/tmp` tmpfs, `cap_drop ALL`, `no-new-privileges`) | Docker com contêineres Linux (modo de contêineres Windows é recusado) |
| `podman` | Python, Node, Bash | forte (mesmos limites, via CLI) | `podman` no PATH |
| `wsl` | Python, Node, Bash | **mais fraco** (kernel da VM WSL compartilhado) — por isso fora da escada padrão e com ferramenta própria que pede aprovação | Windows com WSL2 e a distro `zylos-sandbox` preparada |
| `wasm` | Python (CPython 3.12 WASI), JavaScript (QuickJS-ng 0.10.1) | forte (wasmtime: memória por `StoreLimits`, tempo por epoch, só `/work` pré-aberto) | Sempre; runtime baixado sob demanda com SHA-256 conferido |

Escada padrão (`EXECUTORES_PADRAO`): `docker → podman → wasm`. O resultado sempre diz `executor: ...`. Arquivos de entrada/saída se comportam igual em todos (artefatos voltam ao espaço da execução; nada sobra em `.zylos/`).

Ferramentas:
- `codigo.executar` — usa a escada.
- `codigo.executar_comparado` — prova se um código ficou mais rápido que o original (98.7): mesma escada, 7 a 21 rodadas sorteadas, mesma saída exigida. O tempo é medido por dentro, sem a abertura do contêiner. Código perigoso em qualquer um dos dois lados pede aprovação.
- `codigo.executar_wasm` — roda um módulo WASI (`_start`) ou uma função exportada; caminho resolvido dentro do espaço (fuga `../` recusada).
- `codigo.executar_wsl` — usa o WSL direto; efeito "escrita externa", **pede aprovação** (caixa única, [`rb-zylos-aprovacao-unica.md`](./rb-zylos-aprovacao-unica.md)).

Diagnóstico: `zylos-cli doutor` (local, sem gateway) e `GET /api/v1/sistema/executores` (o mesmo JSON, pelo gateway; usado pelo assistente inicial e pelas Preferências do desktop).

---

## 2. Nível Senior

### 2.1 Decisões

| Decisão | Racional | Alternativa rejeitada |
|---|---|---|
| WASM como piso garantido | Funciona no Windows sem Docker e sem admin; isolamento forte por construção | Exigir Docker Desktop |
| Runtime WASM fora do pacote, baixado com hash fixo | `python.wasm` tem ~26 MB; não incha o instalador do desktop (19.E7) | Embutir no binário |
| WSL fora da escada padrão + aprovação | Kernel compartilhado com outras distros; `/mnt/wsl` visível (risco baixo anotado no 17.6) | Tratar WSL como Docker |
| Distro própria `zylos-sandbox` (Alpine 3.20.3) com `wsl.conf` sem automount e sem interop; cada execução em `unshare --mount --net`, `setpriv --no-new-privs`, `prlimit`, usuário `zylos` uid 1000 | Código não vê `C:\`, não chama `.exe`, não tem rede | Usar a distro do usuário |
| Docker em modo de contêineres Windows é recusado | As imagens e o isolamento assumem Linux | Tentar e falhar no meio |
| `import numpy` no WASM dá erro claro com o que fazer | O CPython WASI não tem extensões nativas | Erro cru de `ModuleNotFoundError` |

### 2.2 Evidência (TRACKRECORD F17)

- 17.1–17.9 ✅. 12 casos ok em Docker, Podman, WASM e WSL (`crates/zylos-sandbox/tests/executores.rs`).
- 17.6 auditado no Windows real (WSL 2.0, kernel 6.18): `preparar-wsl` em 5,6 s; isolamento 6/6; morte por SIGKILL volta `codigo_saida 9, morto: true` (#63).
- CI: job `executores-windows` (Windows sem Docker) roda os 12 casos no WASM, as ferramentas `codigo.*` e `zylos-cli doutor`.
- **Aberto:** aceite "média com Python" de ponta a ponta **no desktop** (depende do F19).

### 2.3 Limites padrão (`OpcoesCodigo::default`)

Memória 512 MB · 2 execuções simultâneas · tempo padrão 60 s, máximo 300 s · artefato máximo 50 MB.

---

## 3. Nível Pleno

### 3.1 Build e testes

```bash
cargo test -p zylos-sandbox --test executores --lib -- --nocapture       # 12 casos por executor disponível
cargo test -p zylos-ferramentas --features codigo --lib "codigo::" -- --nocapture
cargo run -q -p zylos-cli -- doutor
```

Testes de Docker pulam com mensagem quando não há Docker; com `ZYLOS_EXIGIR_DOCKER=1` a ausência vira falha (13.2).

### 3.2 Variáveis de ambiente

| Variável | Padrão | Efeito |
|---|---|---|
| `ZYLOS_CODIGO_EXECUTORES` | `docker,podman,wasm` | Ordem da escada (separador `,` `;` ou espaço). Conhecidos: `docker`, `podman`, `wsl`, `wasm`. Acrescentar `wsl` faz o `codigo.executar` usá-lo **sem** aprovação. Lista sem nenhum conhecido → aviso e padrão |
| `ZYLOS_CODIGO_IMAGEM_PYTHON` / `_NODE` / `_BASH` | imagens padrão do crate | Imagens de Docker/Podman |
| `ZYLOS_CODIGO_MEMORIA_MB` | 512 | Memória por execução (mín. 16) |
| `ZYLOS_CODIGO_MAX_ARTEFATO_MB` | 50 | Tamanho máximo de artefato |
| `ZYLOS_RUNTIMES_DIR` | `~/.zylos/runtimes` | Onde ficam `*.wasm` e o cache `.cwasm` |
| `ZYLOS_RUNTIMES_DOWNLOAD` | ligado | `0`/`false`/`nao`/`off` proíbe baixar (máquina sem internet) |
| `ZYLOS_RUNTIME_PYTHON_URL` / `ZYLOS_RUNTIME_JS_URL` | URLs oficiais | Espelho dos runtimes (o hash continua conferido) |

`~` = `USERPROFILE` ou `HOME`.

### 3.3 Comandos

```bash
zylos-cli doutor                       # texto: [ok]/[--] por executor, "como ligar", quem roda cada linguagem
zylos-cli --format json doutor         # o mesmo em JSON
zylos-cli sandbox baixar-runtimes      # baixa Python e JS WASM agora, conferindo o hash
zylos-cli sandbox preparar-wsl [--tar <alpine-minirootfs.tar.gz>]   # só Windows
curl -s http://127.0.0.1:3000/api/v1/sistema/executores
```

### 3.4 Troubleshooting

| Sintoma | Causa | Ação |
|---|---|---|
| `doutor` mostra `[--] docker: ...` | Docker parado/ausente | Normal sem Docker; a escada cai no WASM. Com Docker certo aparece `[ok] docker: o daemon do Docker respondeu (contêineres Linux)` |
| `doutor` mostra `[--] podman` com "como ligar: rode `podman machine start`" | Máquina do Podman parada | Rodar o comando sugerido ou ficar no WASM |
| `[--] podman` com "mudou desde que o zylos abriu" | O arquivo do Podman foi trocado com o zylos aberto | Se você atualizou o Podman, fechar e abrir o zylos; se não, conferir quem trocou o programa |
| Docker recusado no Windows | Docker Desktop em modo de contêineres Windows | Trocar para contêineres Linux ou ficar no WASM |
| Primeira execução WASM lenta (~74 s em debug) | Download + compilação do runtime | Esperado; as seguintes usam o cache `.cwasm` (~8 s em debug) |
| `ModuleNotFoundError` / `import numpy` falha | CPython WASI sem extensões nativas | Usar Docker/Podman/WSL para bibliotecas nativas; a mensagem diz o que fazer |
| "hash errado" / runtime recusado | Arquivo corrompido ou espelho com outro binário | Apagar o arquivo em `ZYLOS_RUNTIMES_DIR` e baixar de novo; conferir o espelho |
| Sem internet e sem runtime | `ZYLOS_RUNTIMES_DOWNLOAD=0` ou rede bloqueada | Copiar os `.wasm` para `ZYLOS_RUNTIMES_DIR` de outra máquina |
| `doutor`: `a distro zylos-sandbox não existe` | WSL não preparado | [`pop-executor-wsl-preparar.md`](../playbooks/pop-executor-wsl-preparar.md) |
| `o WSL só existe no Windows; instale com wsl --install --no-distribution` | WSL ausente | Instalar o WSL (exige admin/reinício) ou ficar no WASM |
| Bash sem executor | Bash não roda no WASM | `doutor` lista o motivo de cada executor; ligar Docker, Podman ou WSL |
| Laço infinito | Tempo esgotado | Volta `morto: true` (WSL: `codigo_saida 9`) |
| 10 testes de `screen_share` falham no Windows | `Command::new("echo")` nos testes (fora do F17, anotado no TRACKRECORD) | Ignorar para o F17 |

---

## 4. Nível Júnior

### 4.1 Saber o que esta máquina consegue rodar (1 min)
```bash
zylos-cli doutor
```
**Esperado (Windows sem Docker):** linha `ordem (ZYLOS_CODIGO_EXECUTORES): docker → podman → wasm`, `[--] docker`, `[--] podman`, `[ok] wasm`, e em "quem roda cada linguagem agora": `python: wasm`, `javascript: wasm`, `bash: nenhum`.

### 4.2 Deixar o Python WASM pronto antes da primeira tarefa (1–3 min)
```bash
zylos-cli sandbox baixar-runtimes
```
**Esperado:** uma linha `pronto: <caminho>` por runtime.

### 4.3 Forçar só WASM (para testar o caminho sem Docker)
Suba o gateway com:
```bash
ZYLOS_CODIGO_EXECUTORES=wasm zylos-gateway
```
(no PowerShell: `$env:ZYLOS_CODIGO_EXECUTORES = 'wasm'; zylos-gateway`)
**Esperado:** `GET /api/v1/sistema/executores` com `"escada": ["wasm"]`; tarefas de Python voltam `executor: wasm`.

### 4.4 Programa continua aberto depois de cancelar

Quem encerra o que um comando, um agente externo ou um servidor abriu é `crates/zylos-processos` (`arvore.rs`): Job Object no Windows, grupo de processos no Linux.

1. Procure no log do gateway o aviso `comando sem árvore de processos`: ele diz que o programa não entrou no grupo.
2. Confira se o que sobrou é mesmo filho do zylos (coluna do processo pai no Gerenciador de Tarefas ou `ps -o pid,ppid,pgid,comm`). Programa que se solta do grupo de propósito, como um serviço, não é encerrado.
3. Encerre à mão só o que for filho do zylos e registre o defeito com o nome do programa.

### 4.5 Quando escalar

| Situação | Para quem |
|---|---|
| Código saiu do `/work` ou acessou rede no WASM/WSL | Tech Lead (segurança), imediatamente |
| `preparar-wsl` falhou duas vezes | Pleno, com a saída do comando |
| Hash do runtime não confere com espelho oficial | Tech Lead |

---

## 5. Referências Cruzadas

- Código: `crates/zylos-sandbox/src/{executor,executor_conteiner,executor_wasm,executor_wsl}.rs`, `crates/zylos-ferramentas/src/codigo.rs`, `apps/zylos-cli/src/doutor.rs`, `apps/zylos-gateway/src/ferramentas_api.rs`
- Testes: `crates/zylos-sandbox/tests/executores.rs`; CI: job `executores-windows` em `.github/workflows/ci.yml`
- Plano: [PLANO-100 §F17](../docs/PLANO-100.md#f17-executar-código-sem-docker-com-o-windows-em-primeiro-lugar-6-a-8-dias) · Status: [TRACKRECORD §F17](../docs/TRACKRECORD.md#f17--executar-código-sem-docker)
- POP: [`pop-executor-wsl-preparar.md`](../playbooks/pop-executor-wsl-preparar.md)
- Runbook anterior de sandbox (Docker/WASM da Fase 4): [`fase4-sandbox-isolation.md`](./fase4-sandbox-isolation.md)
- Desktop (executores nas Preferências e no assistente): [`rb-zylos-desktop-app.md`](./rb-zylos-desktop-app.md)

## Complemento de 2026-12-25: sandbox e execução de código

### Como usar (passo a passo simples)
1. Rode `zylos-cli doutor` para ver o que esta máquina consegue rodar.
2. Se o Python ou o JavaScript em WASM ainda não estiverem prontos, rode `zylos-cli sandbox baixar-runtimes`.
3. No Windows, se o WSL ainda não estiver pronto, rode `zylos-cli sandbox preparar-wsl`.
4. Peça ao agente para rodar o código. Ele usa `codigo.executar` e escolhe o primeiro executor disponível da escada padrão `docker,podman,nativo,wasm`.
5. Para um módulo `.wasm`, o agente usa `codigo.executar_wasm`.
6. Para usar a distro WSL direto, o agente usa `codigo.executar_wsl` e pede aprovação.
7. Para ver o estado pelo gateway, abra `GET /api/v1/sistema/executores`.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli doutor` | Mostra os executores e o que falta ligar. |
| `zylos-cli sandbox baixar-runtimes` | Baixa Python e JavaScript em WASM e confere o hash. |
| `zylos-cli sandbox preparar-wsl` | Cria a distro WSL `zylos-sandbox` no Windows. |
| `zylos-cli prs jornada <NUMERO>` | Repete os passos da jornada do PR na sandbox e guarda a prova. |

| Variável | O que muda |
|---|---|
| `ZYLOS_CODIGO_EXECUTORES` | Ordem da escada. Padrão: `docker,podman,nativo,wasm`. |
| `ZYLOS_CODIGO_MEMORIA_MB` | Memória por execução. Padrão: 512. |
| `ZYLOS_CODIGO_MAX_ARTEFATO_MB` | Tamanho máximo de artefato. Padrão: 50. |
| `ZYLOS_RUNTIMES_DIR` | Onde ficam os runtimes WASM. Padrão: `~/.zylos/runtimes`. |
| `ZYLOS_RUNTIMES_DOWNLOAD` | Liga ou desliga o download dos runtimes. Padrão: ligado. |
| `ZYLOS_SANDBOX_MAX_POR_TENANT` | Máximo de sandboxes vivos por tenant. Padrão: 5. |
| `ZYLOS_SANDBOX_API` | Liga ou desliga a API de sandboxes. Padrão: ligado. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `doutor` mostra `[--] docker` | Docker parado ou ausente | Ligar o Docker ou ficar no WASM. |
| `doutor` mostra `[--] podman` | Máquina do Podman parada | Rodar `podman machine start` ou ficar no WASM. |
| Docker recusado no Windows | Modo de contêineres Windows | Trocar para contêineres Linux ou ficar no WASM. |
| Primeira execução WASM lenta | Download e compilação do runtime | Esperar. As seguintes usam o cache. |
| `import numpy` falha | CPython WASM não tem extensões nativas | Usar Docker, Podman, WSL ou o executor nativo. |
| `ModuleNotFoundError` | Biblioteca nativa ausente no WASM | Usar Docker, Podman, WSL ou o executor nativo. |
| Hash do runtime errado | Arquivo corrompido ou espelho com outro binário | Apagar o arquivo em `ZYLOS_RUNTIMES_DIR` e baixar de novo. |
| Sem internet e sem runtime | Download desligado ou rede bloqueada | Copiar os `.wasm` para `ZYLOS_RUNTIMES_DIR` de outra máquina. |
| `a distro zylos-sandbox não existe` | WSL não preparado | Rodar `zylos-cli sandbox preparar-wsl`. |
| Bash sem executor | Bash não roda no WASM | Ligar Docker, Podman, WSL ou o executor nativo. |
| Laço infinito | Tempo esgotado | O código é cortado e volta `morto: true`. |
| Código lê fora da pasta | Trava do executor nativo não valeu | O executor fica indisponível e a escada passa para o próximo. |

### Limites e riscos

- O código não tem rede e tem tempo e memória limitados.
- O espaço de trabalho aparece como `/work` nos executores que montam pasta.
- No Docker e no Podman, o código do pedido e a saída dele ficam em `/zylos-exec`, fora de `/work`: uma busca na pasta do projeto acha só os arquivos dele.
- No executor nativo, a pasta de trabalho é a pasta atual e a variável `ZYLOS_WORK`.
- O WSL tem isolamento mais fraco que o de um contêiner. Por isso `codigo.executar_wsl` pede aprovação.
- O WASM só roda a biblioteca padrão do Python e o JavaScript do QuickJS-ng.
- O executor nativo no Linux não usa `/proc` inteiro, porque ele vazaria o ambiente de outros processos.
- O executor nativo no macOS mede a memória a cada 15 ms. Um pico mais rápido pode passar um pouco do limite.
- O executor nativo no macOS pode perder um neto que nasce, sai do grupo e perde o pai na mesma janela de 15 ms.
- A API de sandboxes só publica portas em `127.0.0.1`.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 17.1 | Trait `Executor` e escada que escolhe o primeiro disponível que entende a linguagem | `crates/zylos-sandbox/src/executor.rs` |
| 17.2 | Docker e Podman com rede desligada e limites de CPU, memória e processos | `crates/zylos-sandbox/src/executor_conteiner.rs` |
| 17.3 | Executor WASM com Python 3.12 e hash conferido | `crates/zylos-sandbox/src/executor_wasm.rs` |
| 17.4 | Executor WASM com JavaScript pelo QuickJS-ng | `crates/zylos-sandbox/src/executor_wasm.rs` |
| 17.5 | Ferramenta `codigo.executar_wasm` para programa WASI ou função exportada | `crates/zylos-ferramentas/src/codigo.rs` |
| 17.6 | Executor WSL2 com distro `zylos-sandbox` e ferramenta `codigo.executar_wsl` | `crates/zylos-sandbox/src/executor_wsl.rs` |
| 17.7 | Resultado diz `executor: …` e explica o que não roda no WASM | `crates/zylos-ferramentas/src/codigo.rs` |
| 17.8 | Diagnóstico com `zylos-cli doutor` e `GET /api/v1/sistema/executores` | `apps/zylos-cli/src/doutor.rs` e `apps/zylos-gateway/src/ferramentas_api.rs` |
| 17.9 | Arquivos de entrada e saída iguais para todos os executores | `crates/zylos-ferramentas/src/codigo.rs` |
| 17.10 | Sandbox nativo no Windows com AppContainer e Job Object | `crates/zylos-sandbox/src/nativo_windows.rs` |
| 17.11 | Sandbox nativo no Linux com Landlock, seccomp e rlimits | `crates/zylos-sandbox/src/nativo_linux.rs` |
| 17.12 | Sandbox nativo no macOS com Seatbelt | `crates/zylos-sandbox/src/nativo_macos.rs` |
| 25.1f | API pública `/sandboxes` e SDK Rust | `crates/zylos-sandbox/src/sandboxes.rs` e `apps/zylos-gateway/src/sandboxes_api.rs` |
| 34.23 | Sandbox persistente com níveis e segredo só no proxy de saída | `crates/zylos-sandbox/src/niveis.rs` e `crates/zylos-sandbox/src/niveis_docker.rs` |
| 32.5 | Sandbox nativo do SO | `crates/zylos-sandbox/src/executor_nativo.rs` |
| F40.12 | Limites descritos ao agente e ferramenta `ambiente.relatar_fragilidade` | `crates/zylos-agente/src/limites_ambiente.rs` e `crates/zylos-ferramentas/src/ambiente.rs` |
| 58.1 | Higiene estática antes de executar código de PR ou subagente | `crates/zylos-repo-armadilha/src/diff.rs` |
| 78.7 | Conferir o que foi digitado no navegador e esconder valores de senha | `crates/zylos-browser/src/conferir_digitado.rs` e `crates/zylos-agente/src/valores_secretos.rs` |

## Complemento de 2026-12-26: quanto custa abrir a caixa isolada (17.13)

Medido com `cargo bench -p zylos-sandbox --bench sandbox` numa máquina Linux de 4 núcleos. "Abrir" é tudo o que não é o programa rodando: criar, conferir a contenção, fechar e apagar.

| Executor | Abrir, por execução | Parte do total num programa de 0,2 s |
| --- | --- | --- |
| nativo | 0,04 s (Python), 0,07 s (JavaScript) | 22% (Python) |
| WASM | 0,06 s (Python), 0,002 s (JavaScript) | 3% (Python) e 1,5% (JavaScript); o programa em si roda mais devagar |
| Docker | 0,47 s | 67% (Python) |

Antes desta medição cada execução no Docker esperava o prazo de 10 s do `docker stop`, duas vezes (a conferência e o programa), porque o processo principal do contêiner ignora o pedido de parar. O executor agora fecha na hora.

O Docker e o nativo passam do limite de 20% que o plano fixou para criar a caixa aquecida por conversa. Ela ainda não existe: falta medir no computador de uso, com o executor que ele escolhe.

| Variável do medidor | Papel |
| --- | --- |
| `ZYLOS_TESTE_EXECUTORES=nativo,docker` | Mede só estes |
| `ZYLOS_BENCH_RODADAS=5` | Quantas vezes repete cada caso (padrão 10) |
| `ZYLOS_BENCH_JSON=<ARQUIVO>` | Grava os números para comparar depois |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| Cada execução no Docker leva 20 s ou mais | Versão anterior a este conserto | Atualize o zylos |
| O caso "conversa" em JavaScript no WASM aparece com erro | O motor JavaScript do WASM não tem `require` | É esperado; use o caso Python |

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 17.13 | Medição da abertura e o fechamento na hora no Docker | `crates/zylos-sandbox/benches/sandbox.rs`, `crates/zylos-sandbox/src/executor_conteiner.rs` |

## Ver também

- [Runbook: o assimilador (zylos-assimilator)](rb-zylos-assimilador.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](rb-zylos-mapa-codigo.md)
