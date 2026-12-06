# Orquestradores: herdr e Orca

O herdr e o Orca rodam vários agentes de código (Claude Code, Codex, Gemini...) lado a lado.
O herdr usa painéis no terminal e o Orca usa uma worktree para cada agente. Os dois têm uma CLI
que outro programa pode comandar. O zylos transforma essa CLI em ferramentas para os bots: um bot
pode abrir agentes, mandar pedidos a eles, acompanhar o trabalho e fechar.

Código: `crates/zylos-ferramentas/src/orquestradores.rs`. Testes: `crates/zylos-ferramentas/tests/orquestradores.rs`
(usa binários falsos que imitam as duas CLIs).

## Ferramentas

| Ferramenta | Ações | Aprovação |
|---|---|---|
| `orquestrador.herdr.ver` | `status`, `agentes`, `paineis`, `ler`, `esperar` | não |
| `orquestrador.herdr.agir` | `abrir`, `pedir`, `fechar` | sim, conta como saída da máquina |
| `orquestrador.orca.ver` | `status`, `worktrees`, `terminais`, `ler`, `esperar` | não |
| `orquestrador.orca.agir` | `criar`, `enviar`, `fechar` | sim, conta como saída da máquina |

As ferramentas `agir` pedem aprovação por padrão: o texto vai para um agente que pode ler e
mudar arquivos e usar a rede. Uma ação de `agir` mandada para a ferramenta `ver` é recusada antes
de rodar qualquer coisa.

- herdr `abrir` roda em dois passos: `workspace create --no-focus --cwd=<pasta>` e depois
  `agent start --kind=<agente> --pane=<painel> -- <nome>`.
- herdr `pedir` usa `agent prompt --wait --timeout=<ms>`, então volta com o agente parado.
- Orca `criar` usa `worktree create --json --setup=run --name --agent --prompt`.
- `esperar` tem um prazo (`segundos`). O processo é encerrado no prazo mais 30 s, ou quando a
  execução é cancelada.

## Configuração

- `ZYLOS_HERDR_BIN` e `ZYLOS_ORCA_BIN`: caminho do binário (padrão `herdr` e `orca` no `PATH`).
  As ferramentas aparecem sempre; sem o binário, a chamada volta com um erro dizendo que ele não
  foi encontrado.
- O Orca precisa do app aberto ou de `orca serve` rodando.
- A pasta padrão é a pasta de trabalho do bot. Uma `pasta` passada na chamada precisa ser absoluta.

## Proteções

- Os comandos vão como lista de argumentos, sem shell.
- Nomes, alvos e ids só aceitam letras, números e `-_.:/@`, e não podem começar com `-`.
- Todo texto livre (pedido, prompt) vai depois de `--` (herdr) ou como `--opcao=valor` (Orca),
  então nunca vira outra opção da CLI.
- A saída guardada tem limite. O resto é lido e descartado, para o processo não travar.

## Limites

- Conferido contra a documentação das CLIs em 2026-12-01 (herdr.dev/tui/docs/cli-reference e
  orca.dev/docs/cli/reference). Ainda falta rodar com o herdr e o Orca de verdade no PC do Victor.
- O agente aberto pelo orquestrador roda com as permissões que o herdr ou o Orca derem a ele. O
  zylos aprova a ação, mas não controla o que o agente faz depois.
