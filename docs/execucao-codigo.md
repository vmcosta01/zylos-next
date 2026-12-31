# Execução de código (com e sem Docker)

O agente executa código com `codigo.executar`. Desde a F17 ele não depende mais do Docker:
o zylos escolhe o primeiro **executor** disponível numa escada configurável. Sem Docker, o
executor `nativo` (F17.10 a 17.12) roda o Python e o Node já instalados dentro das travas do
próprio sistema (AppContainer no Windows, Landlock + seccomp no Linux, Seatbelt no macOS);
sem nada disso, Python e JavaScript rodam em WebAssembly sem instalar nada.

## A escada

| Executor | Quando existe | Isolamento | O que roda |
|---|---|---|---|
| `docker` | o daemon responde e está no modo de contêineres **Linux** | forte: contêiner sem rede, sistema de arquivos só leitura, `/tmp` em memória, sem capacidades, `no-new-privileges`, memória, CPU e processos limitados | Python, Node, Bash, pacotes nativos |
| `podman` | `podman` no PATH e `podman info` responde (no Windows/macOS, `podman machine start`) | igual ao Docker, rootless quando possível | igual |
| `nativo` | Python/Node instalados e o teste de fumaça passa (a sandbox não alcança `127.0.0.1` nem lê um arquivo de prova fora da pasta) | forte: Windows com AppContainer sem capacidades de rede + Job Object; Linux com Landlock + seccomp + rlimits; macOS com Seatbelt; só a pasta de trabalho gravável; tempo, memória e processos cortados; ambiente montado do zero. Detalhes e riscos em [sandbox-nativo.md](sandbox-nativo.md) | Python e Node do computador, com os pacotes instalados neles (numpy, pandas...); sem Bash |
| `wsl` | Windows com a distro `zylos-sandbox` (veja abaixo) | **fraco**: VM do WSL compartilhada; sem rede (namespace próprio), sem discos do Windows, usuário sem privilégio | Python, Node, Bash, pacotes instalados na distro |
| `wasm` | sempre | forte: WebAssembly/WASI sem sockets; só `/work` visível; memória e tempo cortados | Python 3.12 (só biblioteca padrão), JavaScript (QuickJS, sem módulos do Node) |

Ordem padrão: `ZYLOS_CODIGO_EXECUTORES=docker,podman,nativo,wasm`. O resultado de cada chamada diz
qual executor rodou (`executor: wasm`).

O `wsl` **não** entra na escada padrão porque o isolamento é mais fraco. No Windows ele vira
uma ferramenta própria, `codigo.executar_wsl`, que **pede aprovação humana** antes de cada
execução. Quem quiser usá-lo sem aprovação acrescenta `wsl` em `ZYLOS_CODIGO_EXECUTORES`.

Quando só o WASM existe e o código precisa de mais (por exemplo `import numpy`, ou Bash), a
ferramenta devolve um erro claro para o modelo: "numpy não está disponível neste executor;
instale o Docker Desktop (ou o Podman) ou, no Windows, rode `zylos-cli sandbox preparar-wsl`
e use `codigo.executar_wsl`".

## Ambiente por conversa (F34.23)

No executor `docker`, o código de uma conversa encontra de volta o que gravou em `~`
(`/casa`, também em `ZYLOS_CASA`), mesmo em outra resposta. A pasta fica no computador, em
`~/.zylos/ambientes/`, com um nome que não revela a conversa, e é separada por conta, dono, bot
e conversa. Conversa temporária e execução avulsa continuam com contêiner descartável.

- O contêiner também fica de pé entre as chamadas da mesma resposta e desce de nível quando
  ninguém o usa: **quente**, **congelado** (`docker pause`) e **parado** (`docker stop`). Cada
  resposta tem a sua pasta de trabalho, então a resposta seguinte ganha outro contêiner, com a
  mesma pasta pessoal.
- Quando a chamada termina, tudo o que o código deixou em segundo plano morre.
- Duas chamadas ao mesmo tempo na mesma conversa: a segunda roda num contêiner descartável, com
  a mesma pasta pessoal.
- Sem uso por 7 dias, a pasta é apagada. Ela não entra no backup e não tem limite de tamanho.
- O contêiner continua **sem rede**. Código que precisa de rede e de chave (`rede=true`) roda no
  executor `nativo`, onde o proxy de saída troca o marcador pela chave só a caminho do host
  permitido (F56.12): a chave nunca entra no lugar onde o código roda.
- Só o gateway liga os ambientes; `ZYLOS_AMBIENTES=0` volta ao contêiner descartável.

## Diagnóstico

```
zylos-cli doutor            # texto
zylos-cli --format json doutor
curl http://localhost:3000/api/v1/sistema/executores
```

Lista cada executor, se está disponível, por quê, o que fazer para ligar, o que ele roda e
qual executor vai rodar cada linguagem agora. O assistente inicial do desktop (F19) mostra o
mesmo diagnóstico.

O `doutor` mostra também, em "Modelos locais", cada servidor de modelo sem chave que responde
(pronto, carregando, dormindo ou com erro) e, numa linha só, os desligados.

## Runtimes WebAssembly

Baixados e compilados em segundo plano quando o gateway sobe (se o WASM está na escada) ou,
se ainda faltarem, na primeira execução, para `~/.zylos/runtimes/` (ou `ZYLOS_RUNTIMES_DIR`), com
**SHA-256 fixado no código**; arquivo com hash diferente é recusado e apagado.

| Runtime | Origem | Tamanho | Licença | SHA-256 |
|---|---|---|---|---|
| `python-3.12.0.wasm` | [VMware Wasm Labs, webassembly-language-runtimes](https://github.com/vmware-labs/webassembly-language-runtimes/releases/tag/python%2F3.12.0%2B20231211-040d5a6) | 26 MB | PSF-2.0 (CPython), Apache-2.0 (build) | `e5dc5a39…f7a763` |
| `qjs-wasi-0.10.1.wasm` | [QuickJS-ng v0.10.1](https://github.com/quickjs-ng/quickjs/releases/tag/v0.10.1) | 1,4 MB | MIT | `7612b78d…6a7c` |

- `zylos-cli sandbox baixar-runtimes` baixa e compila os dois agora.
- Baixar e compilar contam no tempo limite da execução (N1): se não couberem, o preparo segue
  em segundo plano e a execução responde "preparando o Python pela primeira vez…", sem rodar
  o código. Num PC comum, o download leva minutos e a compilação, outros minutos.
- `ZYLOS_RUNTIMES_DOWNLOAD=0` proíbe o download (copie os arquivos para a pasta à mão).
- `ZYLOS_RUNTIME_PYTHON_URL` e `ZYLOS_RUNTIME_JS_URL` apontam para um espelho interno; o hash
  continua o mesmo.
- A compilação nativa do módulo fica em `runtimes/cache/`: a primeira execução do Python leva
  alguns segundos a mais (no build de release) e as seguintes começam rápido.
- Desempenho: Python em WASM é de 3 a 5 vezes mais lento que o nativo. Para tarefas de agente
  (contas, texto, CSV, JSON) isso é aceitável.

JavaScript no WASM roda no QuickJS com `--std`: `console.log`, `std` e `os` do QuickJS
existem; `require`, `fs` e `process` do Node não.

## WSL2 (Windows)

```
zylos-cli sandbox preparar-wsl            # baixa o Alpine 3.20.3 (hash conferido com o .sha256 oficial)
zylos-cli sandbox preparar-wsl --tar C:\caminho\alpine-minirootfs-3.20.3-x86_64.tar.gz
```

O preparo importa a distro `zylos-sandbox` em `~/.zylos/wsl/`, instala `python3`, `nodejs`,
`bash` e `util-linux`, cria o usuário `zylos` (uid 1000, sem sudo) e grava um `/etc/wsl.conf`
que desliga a montagem automática dos discos do Windows e a interoperabilidade (o código lá
dentro não vê `C:\` nem chama `.exe`). A rede só é usada no preparo.

Cada execução: `unshare --mount --net` (namespace sem rede), monta só a pasta de trabalho
em `/work` com `drvfs`, troca para o usuário `zylos` com `setpriv --no-new-privs`, limita a
memória com `prlimit` (fora do Node) e o tempo com `timeout -s KILL`.

## Outras ferramentas

- `codigo.executar_wasm`: roda um módulo `.wasm` (ou `.wat`) do espaço de trabalho, como
  programa WASI (`argv` opcional) ou chamando uma função exportada com argumentos numéricos
  (`{"modulo": "soma.wasm", "funcao": "soma", "argumentos": [2, 40]}` → `[42]`). Base para
  ferramentas de terceiros isoladas.

## Variáveis

| Variável | Padrão | Para quê |
|---|---|---|
| `ZYLOS_CODIGO_EXECUTORES` | `docker,podman,nativo,wasm` | ordem da escada (`docker`, `podman`, `nativo`, `wsl`, `wasm`) |
| `ZYLOS_NATIVO_PYTHON` / `ZYLOS_NATIVO_NODE` | procurados no PATH | caminho do interpretador que o `nativo` usa |
| `ZYLOS_EXIGIR_NATIVO` | desligado | só nos testes: `1` faz falhar em vez de pular quando o `nativo` não está disponível |
| `ZYLOS_TESTE_EXECUTORES` | todos os disponíveis | só nos testes: lista de executores que `tests/executores.rs` exercita |
| `ZYLOS_CODIGO_IMAGEM_PYTHON` / `_NODE` / `_BASH` | `python:3.12-slim`, `node:22-slim` | imagens do Docker/Podman |
| `ZYLOS_CODIGO_MEMORIA_MB` | `512` | memória por execução |
| `ZYLOS_CODIGO_MAX_ARTEFATO_MB` | `50` | arquivos maiores aparecem marcados na lista de artefatos |
| `ZYLOS_RUNTIMES_DIR` | `~/.zylos/runtimes` | onde ficam os runtimes WASM |
| `ZYLOS_RUNTIMES_DOWNLOAD` | ligado | `0` proíbe o download |
| `ZYLOS_RUNTIMES_ATRASO_S` | `60` | segundos que o gateway espera, depois de subir, para baixar e compilar os runtimes (não disputa o processador com a abertura da tela); `0` prepara na hora |
| `ZYLOS_AMBIENTES` | ligado | `0` desliga o ambiente por conversa |
| `ZYLOS_AMBIENTE_CONGELAR_S` / `_PARAR_S` | `120` / `1800` | segundos sem uso até congelar e até parar o contêiner |
| `ZYLOS_AMBIENTE_QUENTES` | `4` | quantos contêineres ficam quentes ao mesmo tempo |
| `ZYLOS_AMBIENTE_DIAS` | `7` | dias sem uso até a pasta da conversa ser apagada |

## Testes

`crates/zylos-sandbox/tests/ambientes.rs` prova o ambiente por conversa com Docker de verdade
(`ZYLOS_EXIGIR_DOCKER=1` faz falhar em vez de pular quando não há Docker).

`crates/zylos-sandbox/tests/executores.rs` roda os mesmos 12 casos (soma, média lendo arquivo,
gravação em `/work`, sem rede, loop infinito cortado, memória excessiva cortada, gravação fora
de `/work` recusada, código de saída e stderr, traceback, JavaScript, loop em JS, Bash) contra
cada executor disponível. O job `executores-windows` do CI roda no Windows sem Docker e prova
que o WASM executa Python e JavaScript.
