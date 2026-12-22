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
