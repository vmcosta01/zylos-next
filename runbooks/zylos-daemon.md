# Runbook: zylos-daemon — Supervisor do Gateway

**Data:** 2026-12-15
**Gatilho:** o gateway não sobe, cai repetidamente, ou o serviço do daemon não inicia/para.
**Público:** você (a pessoa dona do sistema) e o próprio agente zylos, que executa estes passos. Não há equipe, plantão ou infraestrutura externa: tudo roda no seu PC (Windows), com o gateway local em `127.0.0.1:3000` e o servidor de estado do daemon em `127.0.0.1:9090`.

---

## 1. Visão Geral

O `zylos-daemon` é o serviço do sistema que mantém o `zylos-gateway` vivo. Ele **não reimplementa** o gateway: apenas o supervisiona — sobe o binário, vigia `GET /api/v1/health` em intervalo, reinicia em caso de queda, limita reinícios por janela de tempo e pede encerramento limpo (`POST /api/v1/sistema/encerrar`) quando o próprio daemon é parado.

**Componentes** (caminhos reais no repositório):

| Caminho | Papel |
|---|---|
| `apps/zylos-daemon/src/main.rs` | CLI (clap), servidor de estado em `/estado`, modos de execução |
| `apps/zylos-daemon/src/supervisor.rs` | Laço sobe/vigia/reinicia/atualiza (F20.1, F20.6); grava `~/.zylos/gateway.json` |
| `apps/zylos-daemon/src/servico.rs` | Serviço no Linux (systemd user) e macOS (LaunchAgent) |
| `apps/zylos-daemon/src/servico_windows.rs` | Serviço do Windows (SCM), o caso deste PC |
| `apps/zylos-daemon/src/processo.rs` | Encerramento seguro: só mata processo identificado como zylos |
| `apps/zylos-daemon/src/local_guard.rs` | Trava "só desta máquina" do servidor de estado |
| `apps/zylos-daemon/Cargo.toml` | Dependências do binário |

Pontos de integração: o daemon lê `ZYLOS_GATEWAY_BIN` e `ZYLOS_DADOS`, grava o anúncio em `~/.zylos/gateway.json` (lido pela CLI e pelo app desktop) e expõe `GET http://127.0.0.1:9090/estado` para o subcomando `zylos-daemon estado`.

---

## 2. Nível Sênior

**Decisões de arquitetura e por quê:**

- **Supervisor simples, não orquestrador.** O daemon é um processo único que supervisiona um único filho. Alternativa descartada: gerenciador de vários serviços — o gateway já tem tudo dentro de si; separar mais só adicionaria pontos de falha.
- **Espera exponencial entre reinícios:** 1, 2, 4, 8, 16 e depois 30 s (último valor se repete). Mais de **5 quedas em 10 minutos** (janela deslizante) e o supervisor desiste, ficando na situação `Falhou` com a frase do motivo no log. Isso evita laço infinito de crash.
- **Queda = processo saiu OU o health falhou 3 vezes seguidas.** Health com falha isolada não conta como queda — só a sequência.
- **Atualização coordenada (F20.6):** um binário novo colocado em `<dados>/atualizacao/` é detectado pela vigia; o supervisor pede backup (F18.4), encerra limpo, guarda o atual como `.anterior`, troca e sobe. Se o novo não subir, o anterior volta sozinho (rollback automático).
- **Segurança do servidor de estado:** escuta só em `127.0.0.1` e aplica a trava `so_desta_maquina` (recusa `Origin` de fora e `Host` estranho — proteção contra DNS rebinding e páginas maliciosas do navegador). Sem CORS de propósito. Limites conhecidos: não protege contra clientes que não sejam navegador forjando `Host`, e cabeçalhos duplicados passam — mesmas lacunas do gateway, medidas na auditoria de 2026-11-25.
- **Encerramento seguro de processos:** `processo.rs` identifica o dono do PID comparando o executável com os nomes esperados; nunca envia sinal a PID 0, PID 1 ou ao próprio processo, e recusa se não conseguir ler o executável. Evita matar processo alheio quando o sistema reaproveita um PID.
- **Trade-off da porta de estado:** se `9090` está ocupada, o servidor de estado apenas avisa e segue sem ele — o supervisor é o que importa. Consequência: `zylos-daemon estado` mostra só o estado do serviço, sem o do supervisor.

---

## 3. Nível Pleno

### Modos de execução

| Comando | O que faz |
|---|---|
| `zylos-daemon rodar` (ou nenhum argumento) | Primeiro plano; Ctrl+C/SIGTERM param |
| `zylos-daemon servico-windows` | Modo oculto, invocado pelo SCM do Windows (escondido no `--help`) |
| `zylos-daemon instalar` | Instala como serviço do sistema |
| `zylos-daemon remover` | Remove o serviço |
| `zylos-daemon iniciar` / `zylos-daemon parar` | Liga e desliga o serviço |
| `zylos-daemon estado` | Mostra o estado do serviço e, se o daemon está de pé, o do supervisor; aceita `--json` |

### Variáveis de ambiente relevantes

| Variável | Papel |
|---|---|
| `ZYLOS_DADOS` | Pasta de dados (padrão `~/.zylos`); é o cwd do gateway |
| `ZYLOS_DAEMON_CONFIG` | Caminho do TOML (padrão `<dados>/daemon.toml`) |
| `ZYLOS_GATEWAY_BIN` | Caminho do binário do gateway (senão, o do lado do executável do daemon) |

Precedência do binário do gateway: argumento de config > `ZYLOS_GATEWAY_BIN` > ao lado do `.exe` do daemon. Precedência do TOML: argumento > `ZYLOS_DAEMON_CONFIG` > `<dados>/daemon.toml`.

### Checklist operacional

- [ ] Serviço instalado: `zylos-daemon estado` mostra o serviço `zylos` em execução.
- [ ] Anúncio existe: `~/.zylos/gateway.json` com porta, pid e versão.
- [ ] Gateway responde: `curl http://127.0.0.1:3000/api/v1/health` devolve `ok`.
- [ ] Estado do supervisor: `curl http://127.0.0.1:9090/estado` devolve o estado do supervisor e a versão do daemon.
- [ ] Pasta de atualização vazia quando não há atualização pendente: `<dados>/atualizacao/`.

### Problemas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `estado` mostra serviço parado | Serviço não instalado ou SCM recusou iniciar | Rodar terminal como administrador e `zylos-daemon iniciar`; erro 1069 = falta do direito "logon como serviço" (o instalador concede via LSA) |
| Supervisor em `Falhou` | Mais de 5 quedas em 10 minutos | Ver o log do daemon (duplicado para stderr e arquivo em `<dados>`); corrigir a causa da queda do gateway antes de reiniciar o serviço |
| `zylos-daemon estado` sem o estado do supervisor | Porta 9090 ocupada por outro processo | Identificar o ocupante; o daemon continua supervisionando, só o endpoint falhou |
| Gateway não sobe | Binário não encontrado em `ZYLOS_GATEWAY_BIN` nem ao lado do daemon | Conferir o caminho no `daemon.toml` |
| Gateway sobe mas health não responde no prazo | Gateway lento ou travado na inicialização | Aumentar o prazo de health no `daemon.toml` |

---

## 4. Nível Júnior — Passo a passo

Cada passo diz o que fazer, o comando e o que se espera ver.

**Passo 1 — Verificar se o daemon está de pé.**
Entrada: nada. Comando: `zylos-daemon estado`. Saída esperada: o estado do serviço (ex.: `Em execução`) e, se o servidor de estado respondeu, também o estado do supervisor (ex.: `Rodando`) e a versão. Com `--json`, um objeto com `servico`, `supervisor` e `gateway_json`.

**Passo 2 — Verificar o gateway diretamente.**
Entrada: gateway instalado. Comando: `curl http://127.0.0.1:3000/api/v1/health`. Saída esperada: `ok` (HTTP 200).

**Passo 3 — Verificar o anúncio do gateway.**
Entrada: nada. Comando: abrir `~/.zylos/gateway.json`. Saída esperada: JSON com porta, pid e versão. O arquivo só aparece depois que o gateway respondeu ao health.

**Passo 4 — Serviço não está instalado? Instalar.**
Entrada: terminal aberto **como administrador**. Comando: `zylos-daemon instalar` (a senha da conta pode ser lida da entrada padrão; pode-se informar uma conta específica, ex.: `.\maria`). Saída esperada: mensagem de instalação ok; conferir com `zylos-daemon estado`.

**Gate de decisão:** só continue para os passos de recuperação se o Passo 1 mostra o serviço parado OU o supervisor em `Falhou`. Se está tudo rodando, o problema está no gateway: siga [runbooks/zylos-gateway.md](zylos-gateway.md) e, se for reiniciar o gateway manualmente, o procedimento de [playbooks/pop-gateway-restart.md](../playbooks/pop-gateway-restart.md).

**Passo 5 — Reiniciar o serviço depois de corrigir a causa.**
Entrada: terminal como administrador. Comandos: `zylos-daemon parar` e depois `zylos-daemon iniciar`. Saída esperada: mensagens de parada e início; `zylos-daemon estado` volta a mostrar em execução.

**Passo 6 — Gateway caiu e o supervisor está em `Falhou`.**
O supervisor desistiu por excesso de quedas (5 em 10 minutos). Corrija a causa (log do daemon, duplicado para stderr e para arquivo na pasta de dados; o daemon repassa cada linha do stdout/stderr do gateway). Depois rode o Passo 5. Saída esperada: o supervisor sobe o gateway de novo, com as esperas 1, 2, 4, 8, 16, 30 s entre tentativas, e volta a `Rodando` quando o health responde.

**Passo 7 — Atualização do gateway.**
Entrada: binário novo. Comando: copiar o novo binário para a pasta `<dados>/atualizacao/`. Saída esperada: na próxima rodada da vigia, o supervisor faz backup (F18.4), encerra limpo, guarda o binário atual como `.anterior`, troca e sobe. Se o novo não subir, o anterior volta sozinho — sem ação sua.

**Passo 8 — Remover o serviço (só se não quer mais o daemon).**
Entrada: terminal como administrador. Comando: `zylos-daemon remover`. Saída esperada: o serviço é parado e removido.

**Escalonamento:** não existe ticket, plantão nem equipe. Se os passos acima não resolverem, a fonte de verdade são os documentos do próprio sistema: rode pela CLI `zylos` os subcomandos `Instrucoes` e `Diagnostico`, e consulte `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.

**Validação final:**
- [ ] `zylos-daemon estado` → serviço em execução e supervisor `Rodando`.
- [ ] `curl http://127.0.0.1:3000/api/v1/health` → `ok`.
- [ ] `~/.zylos/gateway.json` existe e o pid responde.

---

## 5. Referências Cruzadas

- Código: `apps/zylos-daemon/src/main.rs`, `apps/zylos-daemon/src/supervisor.rs`, `apps/zylos-daemon/src/servico_windows.rs`, `apps/zylos-daemon/src/servico.rs`, `apps/zylos-daemon/src/processo.rs`, `apps/zylos-daemon/src/local_guard.rs`.
- Gateway supervisionado: `apps/zylos-gateway/src/main.rs` (rota `/api/v1/health` e `POST /api/v1/sistema/encerrar`).
- Backup usado na atualização (F18.4): módulo `apps/zylos-gateway/src/backup.rs` (comandos `zylos-gateway dados backup` e `zylos-gateway dados restaurar`); procedimento completo em [runbooks/backup-restore.md](backup-restore.md).
- Runbook irmão do gateway: [runbooks/zylos-gateway.md](zylos-gateway.md).
- Runbook da CLI, que descobre o gateway pelo anúncio: [runbooks/zylos-cli.md](zylos-cli.md).
- Playbook pai: [arquivo/operacao/playbooks/deploy-release.md](../arquivo/operacao/playbooks/deploy-release.md) (instalação e atualização) e [arquivo/operacao/playbooks/disaster-recovery.md](../arquivo/operacao/playbooks/disaster-recovery.md) (queda prolongada).
- Arquivo de máquina executável: [runbooks/zylos-daemon.md](zylos-daemon.md), no formato de `crates/zylos-documentos/src/runbook.rs` (o caminho `runbooks/zylos-daemon.runbook.yaml` não existe; o arquivo executável vive em `docs/soar/runbooks/`).
- Workflow SOAR correspondente: [docs/soar/runbooks/live-comm-gateway.runbook.yaml](../docs/soar/runbooks/live-comm-gateway.runbook.yaml) (estado do gateway para o painel).
- Índice: atualizar `runbooks/README.md` e `docs/INDICE.md` (`cargo xtask indice`; conferir links com `cargo xtask links`).

## Complemento de 2026-12-25: daemon, serviço e processos

### Como usar (passo a passo simples)

1. Verifique o estado do serviço com `zylos-cli servico estado`. Se o serviço não estiver instalado, instale com `zylos-cli servico instalar` (no Windows, rode o terminal como administrador).
2. Se o serviço estiver parado, inicie com `zylos-cli servico iniciar`. Para parar, use `zylos-cli servico parar`. Para remover, use `zylos-cli servico remover`.
3. Confira o gateway com `curl http://127.0.0.1:3000/api/v1/health`. A resposta esperada é `ok`.
4. Se o gateway cair, o supervisor tenta de novo com esperas de 1, 2, 4, 8, 16 e 30 segundos. Se houver mais de 5 quedas em 10 minutos, o supervisor desiste e fica em `falhou`.
5. Para atualizar o gateway, coloque o binário novo em `<dados>/atualizacao/`. O supervisor faz backup, encerra limpo, guarda o atual como `.anterior`, troca e sobe. Se o novo não subir, o anterior volta sozinho.
6. Para desligar tudo de forma limpa, use `zylos-cli desinstalar`. Ele desliga o daemon depois da resposta em curso e tira só as entradas do zylos das configurações de outros programas.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli servico estado` | Mostra se o serviço está instalado e rodando, e como está o gateway |
| `zylos-cli servico instalar` | Instala o zylos como serviço do sistema |
| `zylos-cli servico iniciar` | Inicia o serviço já instalado |
| `zylos-cli servico parar` | Para o serviço |
| `zylos-cli servico remover` | Para e remove o serviço |
| `zylos-cli desinstalar` | Tira o zylos desta máquina |
| `zylos-cli doutor` | Diagnóstico desta máquina e integridade dos bancos |
| `zylos-cli mcp inscrever <CLIENTE>` | Põe o zylos como servidor MCP na config de outro programa |

| Variável | Papel |
|---|---|
| `ZYLOS_DADOS` | Pasta de dados (padrão `~/.zylos`) |
| `ZYLOS_DAEMON_BIN` | Caminho do binário `zylos-daemon` |
| `ZYLOS_PESADOS_MAX` | Máximo de processos pesados ao mesmo tempo (padrão 3) |
| `ZYLOS_GATEWAY_URL` | Endereço do gateway, quando não há `--gateway-url` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Serviço parado | Serviço não instalado ou sem permissão | Rode o terminal como administrador e use `zylos-cli servico iniciar` |
| Supervisor em `falhou` | Mais de 5 quedas em 10 minutos | Corrija a causa da queda do gateway e inicie o serviço de novo |
| Gateway sobe, mas o health não responde | Gateway lento ou travado na inicialização | Confira o log do daemon e corrija a causa antes de reiniciar |
| Execução terminada ainda segura | Execução terminada ainda segura | Confira o estado da execução com `zylos-cli execucao listar` |
| Filhos vivos ao encerrar | Filho trabalhando quando o agente para | O daemon dá mais prazo; aguarde o encerramento |

### Limites e riscos

- O serviço do Windows roda na conta do usuário, não em `LocalSystem`, para ler as chaves no Gerenciador de Credenciais.
- O supervisor desiste após 5 quedas em 10 minutos e fica em `falhou`.
- A atualização coordenada só troca se houver backup; sem backup, o novo binário vira `.recusado`.
- O orçamento de processos pesados é de 3 por padrão; builds e testes juntos podem esperar vaga.
- O encerramento limpo distingue parada limpa, interrupção por sinal e prazo estourado (códigos 0, 4 e 5).
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 20.1 | Supervisor sobe o gateway, vigia o health e reinicia com espera crescente | `apps/zylos-daemon/src/supervisor.rs` |
| 20.2 | Serviço do Windows com partida automática atrasada e ações de falha | `apps/zylos-daemon/src/servico_windows.rs` |
| 20.3 | systemd de usuário e LaunchAgent do macOS | `apps/zylos-daemon/src/servico.rs` |
| 20.4 | Rotação de log diária, guarda 14 dias | `apps/zylos-daemon/src/supervisor.rs` |
| 20.6 | Atualização coordenada com backup e volta ao anterior | `apps/zylos-daemon/src/supervisor.rs` |
| F39.50 | Parada limpa, interrupção e prazo estourado com códigos distintos | `apps/zylos-gateway/src/encerramento.rs` |
| 57.1 | Escrita segura em arquivos de config de outros programas | `apps/zylos-cli/src/mcp_inscrever.rs` |
| 57.2 | `zylos-cli doutor` confere bancos com `PRAGMA integrity_check` | `crates/zylos-migracoes/src/saude.rs` |
| 57.4 | Remoção limpa com marcador `parar-daemon` | `apps/zylos-cli/src/desinstalar.rs` |
| 62.12 | Detector de vazamento de execuções terminadas | `apps/zylos-gateway/src/execucoes_api.rs` |
| 63.19 | Não encerrar agente com filho trabalhando | `apps/zylos-daemon/src/processo.rs` |
| 65.1 | Árvore de processos some inteira no Windows e no unix | `crates/zylos-processos/src/arvore.rs` |
| 65.2 | Orçamento único de processos pesados | `crates/zylos-sandbox/src/pesados.rs` |

## Complemento de 2026-12-25: identidade do processo no supervisor

### Como usar (passo a passo simples)

1. Rode `zylos-daemon estado` para ver o serviço e o supervisor.
2. Se o supervisor estiver em `Falhou`, corrija a causa da queda do gateway antes de reiniciar o serviço.
3. Com o terminal como administrador, rode `zylos-daemon parar` e depois `zylos-daemon iniciar`.
4. Confira de novo com `zylos-daemon estado`.

O encerramento do gateway é feito pelo supervisor, não por você. O supervisor
só envia sinais a um processo que ele reconhece como zylos, comparando o
executável com os nomes esperados. Se o PID foi reaproveitado por outro
programa, o supervisor não envia sinal a ele.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-daemon estado` | Mostra o estado do serviço e do supervisor |
| `zylos-daemon parar` | Para o serviço |
| `zylos-daemon iniciar` | Liga o serviço |

| Variável | O que faz |
|---|---|
| `ZYLOS_TESTE_DORMIR` | Variável de teste do módulo de processo |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O supervisor não encerra o gateway | O processo não foi reconhecido como zylos | Confira o executável do PID e rode `zylos-daemon estado` |
| O supervisor não envia sinal a um processo | O PID foi reaproveitado por outro programa | Não force o encerramento; deixe o supervisor vigiar |
| O gateway não sobe | O binário não foi encontrado | Confira `ZYLOS_GATEWAY_BIN` |

### Limites e riscos

- O código não oferece um comando para pausar ou retomar o processo.
- O código não oferece um comando para encerrar um processo pelo grupo.
- O encerramento seguro depende de ler o executável do processo.
- Se o executável não puder ser lido, o supervisor não envia sinal.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 75.7 | Identidade de processo no supervisor: pid + marca de início + grupo do processo, pausado e retomada antes de encerrar | `apps/zylos-daemon/src/processo.rs` |

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [POP — Investigação de Alertas do Sentinel (Procedimento Operacional Padrão)](../playbooks/pop-sentinel-alert-investigation.md)
- [RB-zylos-relogio-vigia: Vigia de travamento e testes com semente (F62.1 e F62.4)](rb-zylos-relogio-vigia.md)
