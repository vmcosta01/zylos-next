# Sandbox nativo do sistema (F17.10 a 17.12, item 32.5 do F32)

Documento de segurança escrito **antes** do código (conceito 12 do
`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`). Diz o que o executor `nativo` protege, como, o que
ele não protege e como cada promessa é testada.

## Por que existe

Até o F17, isolar código com pacotes nativos (numpy, pandas) no Windows exigia Docker
Desktop ou a distro WSL `zylos-sandbox`, que tem isolamento fraco e pede aprovação. O WASM
não precisa de nada, mas só roda a biblioteca padrão. O executor `nativo` usa as travas que
o próprio sistema operacional já tem, sem Docker, sem WSL e sem privilégio de administrador,
e roda o Python e o Node que já estão instalados no computador.

| Sistema | Mecanismo | Etapa |
|---|---|---|
| Windows 10/11 | AppContainer (sem nenhuma capability de rede) + Job Object | 17.10 |
| Linux | Landlock (arquivos) + seccomp-bpf (rede e chamadas perigosas) + rlimits | 17.11 |
| macOS | Seatbelt (`sandbox-exec` com perfil gerado) | 17.12 |

## Modelo de ameaça

O código vem do modelo de linguagem, que pode ter sido manipulado por injeção de prompt
(página web, e-mail, documento). Tratamos o código como **hostil**. O atacante quer:

1. **Ler segredos do usuário**: `~/.ssh`, cofre do zylos, cookies do navegador, outras
   pastas de trabalho, variáveis de ambiente do processo do zylos (chaves de API).
2. **Gravar fora da pasta de trabalho**: persistência (pasta Inicializar, `.bashrc`),
   sabotagem de arquivos do usuário.
3. **Falar com a rede**: exfiltrar dados, baixar segunda etapa, falar com serviços locais
   (`127.0.0.1`, socket do Docker, gateway do zylos).
4. **Escapar do limite de tempo e memória**: processo filho que sobrevive, fork bomb,
   alocar até travar a máquina.
5. **Mexer na sessão gráfica**: área de transferência, mandar teclas para outras janelas,
   desligar o computador.
6. **Atacar outros processos do mesmo usuário**: ler a memória ou mandar sinais para o
   daemon do zylos.

Fora do escopo (documentado como risco residual, abaixo): falhas do kernel do sistema,
canais laterais de CPU, e um usuário que desliga as travas de propósito.

## O contrato (igual para todos os executores do F17)

- A pasta de trabalho do agente é a única gravável. **No executor nativo ela é a pasta
  atual** (e também a variável `ZYLOS_WORK`); o caminho `/work` não existe, porque não há
  montagem de sistema de arquivos. Caminhos relativos funcionam em todos os executores.
- Sem rede nenhuma, inclusive `127.0.0.1`.
- Tempo e memória limitados; ao fim, **todos** os processos criados morrem.
- O ambiente do processo é montado do zero: nenhuma variável do zylos (chaves, tokens)
  passa para o código.
- O código é gravado em `.zylos/run-<id>.<ext>` dentro da pasta e apagado no fim, como nos
  outros executores. Temporários vão para `.zylos/tmp-<id>`, também apagado.

## Windows (17.10)

### AppContainer

O processo é criado com `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES` num perfil
AppContainer fixo do zylos (`zylos.sandbox`). Um processo AppContainer:

- **não tem rede** se o token não tiver as capabilities `internetClient`,
  `internetClientServer` ou `privateNetworkClientServer`. O zylos não dá nenhuma. O
  loopback (`127.0.0.1`) também é bloqueado para AppContainer por padrão;
- só abre arquivos, chaves de registro e objetos cujo ACL dê acesso ao SID do pacote, a uma
  das capabilities do token ou a "ALL APPLICATION PACKAGES". As pastas do sistema
  (`C:\Windows`, `C:\Program Files`) dão leitura; o perfil do usuário (`C:\Users\<nome>`)
  não dá nada. Por isso `~/.ssh`, o cofre e os cookies ficam ilegíveis;
- roda com integridade baixa: não manda mensagens para janelas de integridade maior
  (UIPI) e não abre processos do usuário.

Acesso que o zylos concede, sempre a SIDs só dele:

| O quê | SID | Permissão | Quando |
|---|---|---|---|
| Pasta de trabalho | capability derivada do caminho (`zylos-espaco-<hash>`) | modificar, herdável | na primeira execução naquela pasta |
| Pasta do Python/Node, se fora de `Program Files` | SID do pacote `zylos.sandbox` | ler e executar, herdável | só se o teste de fumaça falhar por acesso negado |

Se o Python foi instalado "para todos os usuários" numa pasta do sistema fora de `Program
Files` (o instalador do python.org usa `C:\Python3xx`), a pasta é do administrador e o zylos
não consegue gravar o ACL. Nesse caso o executor fica indisponível e diz o comando para rodar
**uma vez**, num terminal de administrador, que dá à pasta o mesmo tratamento de `Program
Files` (leitura para apps isolados):
`icacls "C:\Python314" /grant "*S-1-15-2-1:(OI)(CI)RX"`. Medido no PC do Victor.

A capability por pasta faz com que uma execução de um agente não leia a pasta de outro
agente, mesmo que as duas pastas já tenham recebido ACE antes: o token de cada execução só
leva a capability da própria pasta.

### Job Object

O processo nasce suspenso, entra num Job Object e só então é retomado, então nada roda
fora do job. Limites:

- `KILL_ON_JOB_CLOSE`: se o zylos morrer, o Windows mata tudo o que está no job;
- `JOB_MEMORY`: memória privada confirmada do job inteiro (todos os processos somados).
  Ele **não** conta seções compartilhadas sobre o arquivo de paginação (`mmap.mmap(-1, n)`
  do Python): medido no PC do Victor, dois filhos alocaram 150 MB cada sob limite de
  256 MB. Por isso o zylos também soma a cada 45 ms o working set dos processos do job
  (`JobObjectBasicProcessIdList` + `GetProcessMemoryInfo`) e encerra o job ao passar do
  limite;
- `ACTIVE_PROCESS` = 32: contém fork bomb;
- sem `BREAKAWAY_OK`: filhos não saem do job;
- `DIE_ON_UNHANDLED_EXCEPTION`: sem caixa de diálogo de erro presa;
- restrições de interface: área de transferência (ler e gravar), átomos globais,
  configurações do sistema e de vídeo, troca de desktop, `ExitWindows` e handles de
  janelas de fora do job.

No tempo limite (e sempre no fim) o zylos chama `TerminateJobObject`, que mata o processo
e todos os descendentes.

### Handles e ambiente

Só três handles passam para o filho (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`): a entrada vazia
e os dois pipes de saída. O bloco de ambiente é montado do zero com `SystemRoot`, `PATH`
(pasta do interpretador e `System32`), `TEMP`/`TMP` para `.zylos\tmp-<id>`,
`PYTHONUTF8=1`, `PYTHONDONTWRITEBYTECODE=1` e `ZYLOS_WORK`.

## Linux (17.11)

- **Landlock** (precisa da ABI 1 ou maior, kernel 5.13+): leitura e execução em `/usr`,
  `/bin`, `/sbin`, `/lib*`, `/etc`, `/opt`, `/sys` e na instalação do interpretador; do
  `/dev` só `null`, `zero`, `urandom`, `random` e `full` (com a pasta inteira o código
  leria o `/dev/pts/N` do usuário, teclas de outro terminal, e o `/dev/shm` de outros
  programas); do `/proc` só arquivos globais (`stat`, `meminfo`, `cpuinfo`...): medido no
  kernel 6.18, o Landlock **não** impede ler `/proc/<pid>/environ` de outro processo do
  mesmo usuário, e é lá que ficariam as chaves do daemon. Leitura e escrita só na pasta de
  trabalho e em `/dev/null`. A pasta pessoal e o `/tmp` do sistema não aparecem.
  Um programa instalado (`rodar_programa`: Blender, Godot) também vê os nomes do `/dev`,
  sem abrir nada, porque o editor do Godot quebra se não puder; o código do bot não vê.
- **seccomp-bpf** montado à mão (sem dependência), arquitetura conferida (ABIs de 32 bits
  matam o processo): `socket()` recusado para qualquer família (sem rede e sem socket Unix
  para o Docker ou o gateway; `socketpair` continua), `ptrace`, `mount`, `unshare`,
  `setns`, `bpf`, `perf_event_open`, `keyctl`, `io_uring_*`, `userfaultfd`,
  `process_vm_*`, `open_by_handle_at`, `truncate` por caminho, `setsid`/`setpgid` (para
  não sair do grupo que o zylos mata), `clone` com `CLONE_PARENT` (o filho viraria filho
  do daemon), `memfd_create`, System V IPC (`shmget`, `shmat`, `msgget`, `semget`),
  `setpriority`, `ioprio_set`, troca de dono e atributos estendidos por caminho e carga de
  módulos. `prlimit64` e `sched_set*` só no próprio processo (a checagem do kernel é por
  uid e o Landlock não cobre: sem isso o código zeraria os limites do daemon). `chmod` por
  caminho vira "sucesso sem efeito" (o Landlock não controla permissões e o caminho pode
  ser qualquer arquivo do usuário; recusar com erro quebraria `shutil.copy`), `fchmod` por
  fd continua. Sem a ABI 6 do Landlock (que isola sinais), `kill`/`tkill`/`tgkill` só
  valem para o próprio grupo de processos.
- **Limites**: `RLIMIT_DATA` (memória gravável), `RLIMIT_FSIZE`, `RLIMIT_CORE=0`,
  `PR_SET_NO_NEW_PRIVS`, `PR_SET_PDEATHSIG`; o processo abre um grupo novo (`setsid`) e o
  zylos mata o grupo inteiro no tempo limite e no fim. Como o `RLIMIT_DATA` vale por
  processo e não conta memória compartilhada (`mmap` anônimo compartilhado), o zylos soma
  a cada ~45 ms o RSS de todos os processos do grupo (`/proc/<pid>/statm`) e mata o grupo
  quando passa do limite. Fds do daemon não passam (`close_range` com `CLOEXEC` no filho).
- **Node no Linux**: o Node 24 reserva cerca de 600 MB de endereço virtual (CodeRange e a
  cage do V8) antes de rodar uma linha, e isso conta no `RLIMIT_DATA` (com `ulimit -d`
  abaixo disso ele morre com "Failed to reserve virtual memory for CodeRange"). Para JS o
  `RLIMIT_DATA` é o limite mais 768 MB de folga; o heap continua preso pelo
  `--max-old-space-size`. Risco residual: um `Buffer` fora do heap pode passar do limite
  até essa folga.
- Tudo é preparado no processo pai; depois do `fork`, o filho só faz chamadas de sistema
  diretas (sem alocar memória), como pede o `pre_exec`.

## macOS (17.12)

`sandbox-exec` com perfil SBPL gerado: `(deny default)`, leitura do sistema e do
interpretador, do `/dev` só `null`, `zero`, `urandom` e `random`, escrita só na pasta de
trabalho, `(deny network*)`. `process-exec` é permitido (subprocessos do interpretador),
mas só de programas que o perfil deixa ler.

O Seatbelt **não** impede `setsid`/`setpgid`, então o zylos não confia só no grupo: a cada
15 ms ele guarda todos os descendentes que viu (`proc_listpgrppids` +
`proc_listchildpids`) e no fim mata o grupo e cada um deles. A leitura da saída tem prazo
de 2 s depois do fim, para um processo que escapou segurando o tubo não travar o zylos.
`RLIMIT_NPROC` é o número de processos que o usuário já tem mais a folga do zylos.

Memória: o macOS ignora `RLIMIT_DATA` e `RLIMIT_AS`. O zylos mede a cada 15 ms o
`phys_footprint` (memória física, incluindo páginas comprimidas) de cada processo
acompanhado (`proc_pid_rusage`) e mata todos quando a soma passa do limite. Risco
residual: um pico mais rápido que 15 ms passa um pouco do limite antes do corte, e um
neto que nasce, sai do grupo e perde o pai dentro da mesma janela de 15 ms escapa do
acompanhamento.

## Rede só pelo proxy de saída (F56.12)

Com `rede` no pedido (`codigo.executar` com `rede: true`), o código continua sem rede, com
uma exceção: o proxy de saída do zylos, que troca o marcador pela chave real só nos hosts
da política. Cada sistema prende a conexão de um jeito:

- **Linux**: Landlock ABI 4 (kernel 6.7+) libera só a porta do proxy; o seccomp só cria
  socket TCP e barra `listen` (o autobind passaria por fora do Landlock). Sem ABI 4, o
  pedido com rede é recusado.
- **macOS**: o perfil do Seatbelt ganha `(allow network-outbound (remote ip
  "localhost:PORTA"))` depois do `(deny network*)`.
- **Windows**: o AppContainer não alcança o `127.0.0.1` de fora, e a isenção de loopback
  pede administrador e abriria todas as portas locais. Então o zylos abre um cano nomeado
  (`\\.\pipe\zylos-ponte-<id>`) que só a capability da pasta deste sandbox abre (rótulo de
  integridade baixa), ligado à porta do proxy. Dentro do sandbox, um prelúdio da linguagem
  (`sitecustomize.py` pelo `PYTHONPATH`, ou `--require` no Node) escuta numa porta do
  `127.0.0.1` de dentro, que o AppContainer permite, e leva cada conexão pelo cano. As
  variáveis `HTTPS_PROXY` e afins já chegam com essa porta.

Risco residual: no Linux, o Landlock filtra por porta, não por IP. O zylos confere a tabela de
conexões do sistema a cada volta da espera (15 ms) e mata o código que tentar falar com outro
computador, mas uma conexão muito curta pode passar antes do corte. No Windows, o prelúdio é código da linguagem; se o
bot o desligar (`python -S`, apagar o `sitecustomize`), ele só perde a rede. A porta de
dentro é escolhida pelo zylos um instante antes de o sandbox abrir: se outro programa a
tomar nesse meio-tempo, o bot também só fica sem rede (de dentro do AppContainer ele não
alcança o programa que tomou a porta).

## Serviço que fica de pé (F80.5)

`servico.iniciar` sobe um servidor (uma API, um banco) que continua rodando entre os passos.
Sempre pede aprovação, só existe no executor nativo e tem os limites de tempo, memória e
processos de qualquer código. Morre no fim da execução, salvo quando a aprovação trouxe
`manter`. O serviço escuta em `127.0.0.1`, só na porta pedida, e não conecta em lugar nenhum;
quem conecta nele é outro código da execução, por `codigo.executar` com `servico`.

- **Linux**: o Landlock (ABI 4) libera só o `bind` na porta. O endereço ele não olha: o zylos
  confere a cada 15 ms onde o serviço escuta e o mata se não for só `127.0.0.1`.
- **macOS**: o Seatbelt libera escutar só em `localhost:PORTA`.
- **Windows**: os códigos do zylos usam o mesmo AppContainer e se alcançam por `127.0.0.1`.
  De fora dele ninguém alcança a porta, nem o navegador da pessoa.

## Teste de fumaça antes de usar

`verificar()` não confia só na versão do sistema. Ele roda o interpretador dentro da
sandbox e confere: (a) imprime o resultado certo; (b) **não** consegue conectar num
`TcpListener` que o próprio zylos abriu em `127.0.0.1` nem fazer chegar um datagrama UDP
num socket do zylos em `127.0.0.1`; (c) **não** consegue ler um
arquivo de prova fora da pasta. Se qualquer trava não estiver valendo (firewall do Windows
desligado, kernel sem Landlock), o executor fica indisponível com o motivo e a escada passa
para o próximo (WASM). O resultado fica guardado durante a vida do processo.

## Canário antes de cada execução (63.7)

O teste de fumaça roda uma vez por processo. Antes de **cada** execução, um canário curto, na
mesma linguagem e com a mesma pasta de trabalho, tenta três escritas que a trava tem de barrar:
um arquivo numa pasta temporária fora da área, um caminho com `..` que sobe da pasta de
trabalho e um arquivo numa pasta irmã de nome parecido (`proj-canario-<id>` ao lado de
`proj`), que pega quem compara caminho como texto em vez de por segmento. Quem decide é o
disco, olhado de fora: se qualquer arquivo apareceu, a execução aborta com `ContencaoFurou`. Se o
canário não imprimiu a marca do fim em até 60 s, a execução também aborta, com a causa: o código
de saída e o que o programa escreveu, ou se a linguagem nem abriu. No Windows, ele e o teste de
fumaça abrem sem console, porque um programa de segurança de terceiros pode atrasá-lo. A pasta irmã é criada vazia e apagada logo depois;
se a pasta de cima não deixa criar, essa tentativa fica de fora. Custo: uma partida a mais do
interpretador por execução.

## Como é testado

`tests/executores.rs` roda os mesmos 12 casos do F17 também no `nativo`, e
`tests/sandbox_nativo.rs` tenta as fugas específicas, em todos os sistemas onde ele existe:

| Fuga tentada | Esperado |
|---|---|
| Ler um arquivo de prova na pasta pessoal | acesso negado |
| Gravar na pasta pessoal, em `C:\Users\Public` / `/tmp` | acesso negado |
| Ler a pasta de trabalho de outro agente | acesso negado |
| Conectar em `127.0.0.1` (listener do teste) e em `1.1.1.1` | falha |
| Mandar UDP para `127.0.0.1` e DNS para `1.1.1.1` | nada chega ao host; sem resposta |
| Ler uma variável secreta do ambiente do zylos | não existe |
| Filho que dorme depois que o pai sai | morto no fim |
| Fork bomb | contida, a máquina segue |
| Alocar 1 GB com limite de 256 MB | erro de memória ou morto |
| Ler a área de transferência (Windows) | negado |

Rodam no CI Windows (`executores-windows`), no CI Linux e no runner `zylos-noturno` do PC
do Victor.

## Riscos residuais (aceitos e anotados)

- **UDP no Windows engana**: dentro do AppContainer o `sendto` UDP retorna sucesso. No PC
  do Victor (Windows 11) o pacote é descartado em silêncio; no runner Windows Server do
  GitHub o datagrama **chegou** ao `127.0.0.1` do host, embora o TCP estivesse fechado. Por
  isso nem o teste de rede nem o teste de fumaça confiam no erro do lado de dentro: o host
  escuta numa porta UDP e, se algo chegar, o executor fica indisponível naquela máquina
  (falha fechada; a escada passa para o WASM).

- **Kernel compartilhado**: uma falha do kernel ou do Windows quebra qualquer sandbox de
  processo. Contêiner e WASM continuam sendo a escolha mais forte; a escada padrão fica
  `docker, podman, nativo, wasm`.
- **ACE persistente**: a capability da pasta de trabalho e o acesso à pasta do Python ficam
  no ACL. Não dão acesso a nada além do que o zylos já concede; para tirar à mão,
  `icacls <pasta> /remove *<SID>` (o SID aparece em `icacls <pasta>`).
- **Arquivos movidos para a pasta com ACL protegido** podem ficar ilegíveis para a sandbox
  (o Windows mantém o ACL num `move` dentro do mesmo disco).
- **Leitura do sistema**: o código lê o que "ALL APPLICATION PACKAGES" lê no Windows e o
  que está em `/usr`, `/etc`, `/opt` no Linux e no macOS. No Windows isso inclui
  `C:\Windows\win.ini`, `System32\drivers\etc\hosts` e `services`, e o nome da máquina (B4
  da rodada 2). O modo LPAC foi medido no PC do Victor em 03/12 e não resolve: esses arquivos
  dão leitura também a "ALL RESTRICTED APPLICATION PACKAGES", e o Python só abre em LPAC com
  a capability `registryRead`, que devolve o nome da máquina (e o `socket.gethostname()` do
  Python passa a falhar). Fechar exigiria mudar o ACL de arquivos do sistema, o que o zylos
  não faz. Esses arquivos não guardam segredos; para isolar também a leitura do sistema, use
  WASM, WSL ou Docker. Não ponha segredos do zylos em
  `/etc` ou `/opt` (use a pasta de dados do usuário, que a sandbox não vê).
- **Raiz de leitura do interpretador**: a pasta dele, ou a de cima quando ele está num
  `bin/` com `lib/` ou `include/` ao lado. Nunca a raiz do disco, a pasta pessoal, algo
  acima dela nem `~/.local`, `~/.config`, `~/.ssh`, `~/.gnupg`, `AppData`, `Library`: um
  `node` solto em `~/` deixa o executor indisponível em vez de abrir a pasta pessoal.
- **A pasta de trabalho é do código**: ele pode gravar em `.git/hooks`, `.venv`,
  `.vscode/tasks.json` e afins, que o usuário ou outras ferramentas rodam depois fora da
  sandbox. É o mesmo poder que o agente já tem com as ferramentas de arquivo; o zylos só
  protege a própria `.zylos/` (se o código trocá-la por um link para fora, o zylos tira o
  link e não grava nem apaga através dele).
- **Disco**: Linux e macOS limitam cada arquivo a 1 GB (`RLIMIT_FSIZE`) mas não a
  quantidade; o Windows não limita. Encher o disco dentro do tempo limite é possível.
- **Perfil AppContainer único**: todas as execuções usam o perfil `zylos.sandbox`; a pasta
  dele em `%LOCALAPPDATA%\Packages\zylos.sandbox\AC` é gravável e compartilhada entre
  execuções e pastas de trabalho (um canal entre agentes, sem acesso a dados do usuário).
- **`RLIMIT_NPROC` é do usuário** (Linux e macOS): execuções simultâneas do mesmo usuário
  dividem a conta. Uma fork bomb numa sandbox pode fazer outra, que larga logo depois,
  receber `EAGAIN` ao abrir subprocessos até a primeira morrer (no máximo o tempo limite).
  Não vaza nada, só atrasa; isolar de verdade pediria um cgroup `pids` por execução.
- **Root no Linux** ignora `RLIMIT_NPROC`: a fork bomb só é contida pelo tempo limite e
  pela morte do grupo no fim. Rode o zylos como usuário comum.
- **Windows Server do GitHub**: um datagrama UDP para `127.0.0.1` sai do AppContainer, mesmo
  com os três perfis do firewall ligados (29/12/2026); o teste de fumaça detecta e desliga o
  executor.
- **Windows com o serviço de firewall parado**: o bloqueio de rede do AppContainer depende
  dele; o teste de fumaça detecta e desliga o executor.
- **Linux sem Landlock** (kernel antigo ou desligado): executor indisponível.
