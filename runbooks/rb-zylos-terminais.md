# Runbook: terminais vivos (`crates/zylos-terminais`, F32.13)

## Para que serve

Agentes de linha de comando de terceiros (Claude Code, Codex ou qualquer programa) rodam num terminal de verdade (PTY) que vive no serviço do zylos, não na janela. Fechar a janela não mata o terminal. O painel mostra "esperando você" quando o agente para numa pergunta. Essa detecção usa um manifesto de padrões para cada agente.

## Estado

- Lote 1 (em andamento):
  - o crate `zylos-terminais` com o buffer da saída;
  - a detecção pelo manifesto;
  - o PTY (portable-pty);
  - o gerente dos terminais.
- Lote 2: endpoints no daemon, proxy no gateway e o aviso no cockpit.

## Problemas comuns

- **O estado fica em "trabalhando" mesmo com a pergunta na tela.** O manifesto do agente não tem o padrão daquela pergunta. Para corrigir:
  1. Crie um arquivo `.toml` na pasta de manifestos extras, com `nome`, `programas`, `esperando` (regex) e `ocioso_s`.
  2. Feche o terminal e abra de novo.
- **Saída antiga sumiu.** O buffer guarda só o último 1 MiB de cada terminal. Quando isso acontece, a leitura avisa com `perdeu = true`.
- **Limite de terminais.** O gerente aceita no máximo 16 terminais. Para abrir outro, feche um.
