# Runbook: terminais vivos (`crates/zylos-terminais`, F32.13)

## Para que serve

Agentes de linha de comando de terceiros (Claude Code, Codex ou qualquer programa) rodam num terminal de verdade (PTY) que vive no serviço do zylos, não na janela. Fechar a janela não mata o terminal. O painel mostra "esperando você" quando o agente para numa pergunta. Essa detecção usa um manifesto de padrões para cada agente.

## Estado

- Lote 1 (#442, no master): o crate `zylos-terminais` com o buffer da saída, a detecção pelo manifesto, o PTY (portable-pty) e o gerente dos terminais.
- Lote 2:
  - o daemon serve `GET/POST /terminais`, `DELETE /terminais/:id`, `GET /terminais/:id/saida?desde=&max=`, `POST /terminais/:id/entrada` (até 64 KiB) e `POST /terminais/:id/tamanho`, só nesta máquina (trava local do daemon);
  - o gateway repassa tudo em `/api/v1/terminais...` só para quem é administrador;
  - o cockpit mostra o painel "Terminais ao vivo" na aba Subagentes, com o selo "N esperando você".

## Configuração

- `terminais_programas` no arquivo de configuração do daemon: os programas que podem ser abertos (padrão `["claude", "codex"]`). Outro programa recebe 403.
- Manifestos extras: arquivos `.toml` em `<pasta de dados>/terminais/manifestos`.
- O gateway acha o daemon pela porta em `ZYLOS_DAEMON_PORTA_ESTADO` (padrão 3916). Daemon fora do ar = 503.

## Problemas comuns

- **O estado fica em "trabalhando" mesmo com a pergunta na tela.** O manifesto do agente não tem o padrão daquela pergunta. Para corrigir:
  1. Crie um arquivo `.toml` na pasta de manifestos extras, com `nome`, `programas`, `esperando` (regex) e `ocioso_s`.
  2. Feche o terminal e abra de novo.
- **Saída antiga sumiu.** O buffer guarda só o último 1 MiB de cada terminal. Quando isso acontece, a leitura avisa com `perdeu = true`.
- **Limite de terminais.** O gerente aceita no máximo 16 terminais (o daemon responde 429). Para abrir outro, feche um.
- **O painel diz que não conseguiu ler.** Veja se o daemon está rodando (`zylos-cli doutor`) e se a porta do daemon bate com `ZYLOS_DAEMON_PORTA_ESTADO` no gateway.

## Complemento de 2026-12-25: terminais

### Como usar (passo a passo simples)

1. Abra o cockpit e vá à aba Subagentes.
2. No painel "Terminais ao vivo", veja os programas abertos pelo serviço de fundo.
3. Se um terminal mostrar o selo "esperando você", o agente parou numa pergunta.
4. Para fechar um terminal, use o botão de fechar do painel.
5. Se o painel disser que não conseguiu ler, confira se o daemon está rodando.
6. Rode `zylos-cli doutor` para ver o estado desta máquina.
7. Se o painel continuar sem ler, confira se a porta do daemon bate com `ZYLOS_DAEMON_PORTA_ESTADO` no gateway.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e a integridade dos bancos do zylos |

| Variável | O que faz |
|---|---|
| `ZYLOS_DAEMON_PORTA_ESTADO` | Porta do daemon usada pelo gateway. Padrão: 3916. |

| Rota | Onde fica | O que faz |
|---|---|---|
| `/terminais` | daemon | Lista e abre terminais vivos. |
| `/terminais/:id` | daemon | Fecha o terminal de um id. |
| `/terminais/:id/entrada` | daemon | Envia entrada ao terminal. Até 64 KiB. |
| `/terminais/:id/saida` | daemon | Lê a saída do terminal. |
| `/terminais/:id/tamanho` | daemon | Muda o tamanho do terminal. |
| `/api/v1/terminais` | gateway | Repassa os terminais ao daemon. Só para administrador. |
| `/api/v1/terminais/:id` | gateway | Repassa a ação do id ao daemon. |
| `/api/v1/terminais/:id/entrada` | gateway | Repassa a entrada ao daemon. |
| `/api/v1/terminais/:id/saida` | gateway | Repassa a leitura ao daemon. |
| `/api/v1/terminais/:id/tamanho` | gateway | Repassa o tamanho ao daemon. |
| `/api/v1/fundo` | gateway | Lista os processos em segundo plano do tenant. |
| `/api/v1/fundo/:execucao/:id/parar` | gateway | Para um processo em segundo plano. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O painel diz que não conseguiu ler. | O daemon não está rodando. | Rode `zylos-cli doutor` e veja o estado. |
| O painel diz que não conseguiu ler. | A porta do daemon não bate com a do gateway. | Confira `ZYLOS_DAEMON_PORTA_ESTADO` no gateway. |
| O gateway responde 503. | O daemon está fora do ar. | Ligue o daemon e tente de novo. |
| O estado fica em "trabalhando" mesmo com a pergunta na tela. | O manifesto do agente não tem o padrão daquela pergunta. | Crie um arquivo `.toml` na pasta de manifestos extras e feche e abra o terminal de novo. |
| Saída antiga sumiu. | O buffer guarda só o último 1 MiB de cada terminal. | A leitura avisa com `perdeu = true`. |
| Não abre outro terminal. | O gerente aceita no máximo 16 terminais. | Feche um terminal e abra outro. |
| Programa recusado com 403. | O programa não está na lista `terminais_programas`. | Adicione o programa à lista na configuração do daemon. |
| Texto de modelo ou ferramenta mostra marcas estranhas. | O texto não passou pela limpeza de tela. | O código limpa o texto antes de mostrar. |

### Limites e riscos

- O daemon é o dono dos PTYs. Fechar a janela não mata o terminal.
- As rotas do daemon ficam sob a trava "só desta máquina" do `/estado`.
- Só abrem programas da lista `terminais_programas` da configuração.
- As rotas não aceitam variáveis de ambiente.
- O gateway só repassa para quem é administrador.
- O id do terminal é conferido antes (`t-<número>`), para não montar caminho arbitrário no daemon.
- O buffer guarda só o último 1 MiB de cada terminal.
- O gerente aceita no máximo 16 terminais.
- Os itens 🟡 têm código pronto, mas ainda sem prova em uso real.
- Os processos em segundo plano morrem quando passam do tempo-limite, quando a execução é cancelada ou quando ela termina.
- O processo em segundo plano guarda as últimas 5 000 linhas, com 2 000 caracteres por linha.
- No máximo 4 processos rodando por execução.
- Os processos terminados somem da lista depois de uma hora.
- A limpeza de tela tira sequências ANSI, controles C0/C1, retorno de carro sozinho e controles bidi.
- A linha de comando `633;E` só é confiável quando traz o código secreto gerado na abertura do terminal.
- Uma marca maior que 10 MiB é descartada.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 32.13 | Terminais vivos para agentes de terceiros (PTY persistente, detecção por manifest) | `crates/zylos-terminais`, `apps/zylos-daemon/src/terminais_api.rs`, `apps/zylos-gateway/src/terminais_api.rs` e `apps/zylos-cockpit/src/components/terminais.rs` |
| 37.14 | Processos em segundo plano: `testes.rodar` vai para o fundo sozinho depois de `esperar_s`, linhas novas e fim chegam ao modelo a cada volta (Monitor), `processo.ler/parar/listar`, parados no fim da execução; API `/api/v1/fundo` e cartões no chat. Falta: lista de subagentes rodando com espiar/responder | `crates/zylos-ferramentas/src/fundo.rs`, `apps/zylos-gateway/src/fundo_api.rs` e `apps/zylos-cockpit/src/components/processos_fundo.rs` |
| 58.5 | Limpeza de terminal/tela para todo texto vindo de modelo ou ferramenta (ANSI CSI… | `crates/zylos-egress/src/tela.rs` |
| 59.5 | Receita do terminal de agente (dentro da 32.13): leitor das marcas OSC 633/133 q… | `crates/zylos-acp/src/terminal.rs` |

## Complemento de 2026-12-25: terminal que sabe quando o comando acabou

### Como usar (passo a passo simples)

1. Abra o cockpit e vá à aba Subagentes.
2. No painel "Terminais ao vivo", escolha um terminal aberto.
3. Envie o comando pela rota `POST /terminais/:id/rodar`.
4. Aguarde a marca de fim na saída do terminal.
5. Confira o código de saída e a pasta na marca.
6. Se a marca não aparecer, rode `zylos-cli doutor` e veja o estado.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli doutor` | Diagnóstico desta máquina: executores de código, agentes de código externos e a integridade dos bancos do zylos |

| Rota | Onde fica | O que faz |
|---|---|---|
| `POST /terminais/:id/rodar` | `crates/zylos-terminais/src/comando.rs` | Roda um comando e sabe quando ele acabou, com o código de saída e a pasta. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O comando não mostra quando acabou. | A marca de fim ainda não apareceu na saída. | Aguarde a marca e confira o código de saída e a pasta. |
| A marca aparece partida em duas. | O eco do terminal mostra a marca partida em duas. | Só a saída de verdade casa com a marca. |
| O painel diz que não conseguiu ler. | O daemon não está rodando. | Rode `zylos-cli doutor` e veja o estado. |

### Limites e riscos

- O item é 🟡: o código está pronto, mas ainda sem prova em uso real.
- Testado com `sh` de verdade. O aceite é PowerShell e cmd no PC.
- O aceite é PowerShell e cmd no PC.
- O texto digitado termina com uma linha que imprime a marca, o código de saída e a pasta.
- Só a saída de verdade casa com a marca, porque o eco mostra a marca partida em duas.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 76.9 | Terminal que sabe quando o comando acabou, em que pasta está e se deu certo | `crates/zylos-terminais/src/comando.rs` |

## Ver também

- [RB-zylos-egress: Runbook Operacional](rb-zylos-egress.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
