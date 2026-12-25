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
