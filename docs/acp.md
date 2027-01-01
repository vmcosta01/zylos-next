# Agentes de código e ACP no zylos

O zylos conversa com agentes de código de duas formas. Na primeira, um bot do zylos **usa** agentes externos (Claude Code, Codex, Gemini CLI, Hermes Agent, Google Antigravity ou qualquer agente ACP). Na segunda, um bot do zylos **vira** um agente dentro do editor (Zed, JetBrains, Neovim, Emacs).

O ACP é o [Agent Client Protocol](https://agentclientprotocol.com), versão 1: JSON-RPC por stdio.

Para falar com agentes em outra máquina, pela rede, veja [a2a.md](a2a.md).

## 1. Bot do zylos dentro do editor

O editor abre `zylos-cli acp --bot <nome>`. O processo fala ACP com o editor e manda cada pergunta ao gateway (`POST /api/v1/bots/<nome>/executar`).

O resto continua sendo do zylos:
- as ferramentas, a memória e o rastro;
- o egress;
- as aprovações.

Cada pedido de aprovação do bot vira um pedido de permissão do editor, com três opções:

| Opção | O que faz |
| --- | --- |
| "Permitir uma vez" | aprova esta vez |
| "Sempre" | aprova e lembra a regra para o bot |
| "Recusar" | nega |

O motivo da decisão registra o editor (`decidido no editor (acp:<editor>, modo ...)`).

Quando o bot pede várias ferramentas juntas, o editor recebe uma pergunta só, com todas listadas, e a resposta vale para o lote inteiro.

Os modos de sessão são três:

| Modo | Comportamento |
| --- | --- |
| `perguntar` | recusa tudo que precisa de aprovação |
| `editar` (padrão) | pergunta ao editor |
| `autonomo` | aprova sozinho tudo que estiver pendente, inclusive o que sai da máquina (egress) |

As variáveis usadas são:
- `ZYLOS_GATEWAY_URL` (ou `--gateway-url`): o endereço do gateway (padrão `http://localhost:3000`);
- `ZYLOS_TOKEN`: o token pessoal quando o gateway pede login;
- `ZYLOS_ACP_BOT`: o bot, no lugar de `--bot`.

A conversa de cada sessão fica em `~/.zylos/acp/sessoes/<id>.json`, e `session/load` a reabre.

### Zed

Conferido em 2026-12-01 em zed.dev/docs/ai/external-agents.

Vá em Agent Settings > External Agents > Add Agent > Add Custom Agent, ou edite o `settings.json` (`~/.config/zed/settings.json`):

```json
{
  "agent_servers": {
    "zylos": {
      "type": "custom",
      "command": "zylos-cli",
      "args": ["acp", "--bot", "assistente"],
      "env": { "ZYLOS_GATEWAY_URL": "http://localhost:3000" }
    }
  }
}
```

### JetBrains (AI Assistant)

Conferido em 2026-12-01 na ajuda do AI Assistant 2026.3.

Vá em AI Chat > "..." > Add Custom Agent, ou edite `~/.jetbrains/acp.json`. Use o caminho completo do `zylos-cli` se o agente não abrir:

```json
{
  "default_mcp_settings": {},
  "agent_servers": {
    "zylos": {
      "command": "/caminho/para/zylos-cli",
      "args": ["acp", "--bot", "assistente"],
      "env": { "ZYLOS_GATEWAY_URL": "http://localhost:3000" }
    }
  }
}
```

### Neovim e Emacs

Os clientes ACP são estes:
- no Neovim: CodeCompanion, avante.nvim (`acp_providers`), agentic.nvim e hermes.nvim;
- no Emacs: agent-shell.

Todos abrem um comando com argumentos e ambiente, que aqui é `zylos-cli` com `acp --bot assistente`.

**Ainda não conferimos os nomes exatos dos campos de cada plugin na versão atual.** Siga a documentação do plugin (`:h avante-acp`; `C-h f agent-shell-make-agent-config` no Emacs) e use o mesmo comando.

No agent-shell, o processo começa com o ambiente mínimo. Passe `ZYLOS_GATEWAY_URL` e `ZYLOS_TOKEN` pelas variáveis do agente ou com `:inherit-env t`.

### Arquivos, terminal e servidores MCP do editor

Quando o editor empresta os arquivos dele (lê **e** grava), o bot trabalha na pasta aberta no editor, e não no espaço dele no gateway:

| O que o bot usa | Onde acontece |
| --- | --- |
| `arquivos.ler` | no texto aberto no editor, mesmo sem salvar; o que o editor não lê vem do disco |
| `arquivos.escrever` e `arquivos.editar` | no editor, que mostra a mudança |
| `arquivos.listar` e `arquivos.procurar` | na pasta do editor, só no que já foi salvo |
| `codigo.executar` | no terminal do editor, à vista da pessoa, se o editor tiver terminal |
| `mcp.editor_<servidor>.<ferramenta>` | nos servidores MCP que a pessoa ligou no editor (stdio e HTTP; SSE não) |

As regras do zylos continuam valendo, e antes de qualquer coisa chegar ao editor:
- **Aprovação.** Gravar, editar, rodar comando e usar servidor MCP pedem aprovação. O comando roda na máquina da pessoa, sem isolamento, com a rede e as permissões dela.
- **Egress e rastro.** Comandos e servidores MCP contam como saída da máquina, e tudo fica na execução.
- **Só o que o bot já pode.** Um bot sem `arquivos.escrever` não ganha a do editor. As ferramentas MCP do editor entram mesmo fora das permitidas, porque quem as ligou foi a pessoa; para barrar, use `negadas = ["mcp.editor_*"]`.
- **Sem troca escondida.** As ferramentas que agiriam na pasta do gateway (`git.*`, `testes.*`, `planilha.*` e outras) somem dessa conversa, a não ser que o bot já trabalhe na mesma pasta, na mesma máquina. Git, compilação e testes passam pelo terminal.
- **Editor fechado.** Se o editor some, a chamada falha com a explicação e nada é feito na pasta do gateway no lugar dele. Cada pedido vai ao editor no máximo uma vez.

Como funciona: ao abrir a sessão, o `zylos-cli acp` conecta os servidores MCP, anuncia ao gateway o que o editor oferece (`PUT /api/v1/editor/pontes/<id>`) e busca os pedidos das ferramentas por HTTP. A ponte é de quem a abriu: outra pessoa do mesmo gateway não a vê. Com um gateway antigo, sem essa rota, a conversa segue como antes, com as ferramentas do gateway.

### O que ainda falta

- **Editores reais.** Falta o teste manual com Zed, JetBrains, Neovim e Emacs reais no PC de uso.

## 2. Bots usando agentes de código

Ferramentas de código (todas pedem aprovação e contam como saída da máquina):

| Ferramenta | O que faz |
| --- | --- |
| `codigo.delegar_claude` | `claude -p` (Claude Code), lendo o fluxo `stream-json` |
| `codigo.delegar_codex` | `codex exec --json` |
| `codigo.delegar_acp` | qualquer agente ACP (`agente` = nome da ficha) |
| `codigo.aplicar_delegacao` | aplica na pasta real o diff de uma delegação, pelo id (o segundo aceite) |

Permissões (`permissoes`):
- `so_leitura`: o agente não muda nada na pasta. O Claude Code e o Codex pelas ferramentas próprias deles rodam nela com a escrita travada. Um agente ACP lê uma cópia descartável, porque alguns gravam sem perguntar. A cópia tem os arquivos como estão agora e o histórico do git, sem o que o git ignora, até 50 mil arquivos ou 1 GB. Se o agente gravar nela, o resultado avisa.
- `edicao` (padrão): o agente trabalha numa cópia `git worktree`. O resultado traz o diff e um id, e nada muda na pasta real sem `codigo.aplicar_delegacao`.
- `edicao_com_comandos`: além de editar, o agente pode rodar comandos.

No ACP, cada `session/request_permission` do agente é decidido por essas permissões. Antes do tipo, o zylos confere os caminhos do pedido (`locations`): qualquer caminho fora da pasta é recusado, até para leitura.

| Tipo do pedido | Quando passa |
| --- | --- |
| `read`, `search`, `think`, `fetch` | sempre |
| `edit`, `delete`, `move` | só com edição |
| o resto (`execute` e outros) | só com comandos |

Cada decisão aparece nos passos do resultado.

Outras proteções:
- **Ambiente limpo.** O agente recebe só as variáveis de que qualquer programa precisa (`PATH`, `HOME`, idioma, proxy) e as do próprio agente: `ANTHROPIC_`/`CLAUDE_` no Claude, `OPENAI_`/`CODEX_` no Codex, `GEMINI_`/`GOOGLE_` no Gemini, `HERMES_`/`NOUS_`/`OPENROUTER_` no Hermes e `ANTIGRAVITY_`/`GEMINI_`/`GOOGLE_` no Antigravity. Numa ficha, `herdar_env = ["PREFIXO_"]` escolhe quais passam. Nenhuma outra chega a ele, nem aos comandos que ele pede para rodar.
- **Opções seguras.** `modelo` e `retomar` só aceitam letras, números e `-_.:/@`, e nunca começam com `-`. Assim não viram outra opção da linha de comando.
- **Delegação presa ao bot.** O id da delegação tem uma parte aleatória, e só o bot que delegou pode aplicá-la com `codigo.aplicar_delegacao`. O diff guardado nos dados é cortado em 200 KB.
- **Abertura com prazo.** Abrir o agente ACP e a sessão tem até 2 minutos e respeita o cancelamento.

Limites que continuam (confira antes de usar com dados sensíveis):
- Em `so_leitura`, o Claude Code e o Codex podem **ler** fora da pasta, porque as ferramentas de leitura deles não têm limite de caminho. Só a escrita e os comandos ficam travados.
- A cópia de só leitura não é um isolamento. O agente roda com as permissões da pessoa: se ela liberou comandos nas configurações dele e ele souber um caminho de fora da cópia, pode gravar lá.
- Um agente ACP que pede permissão sem informar `locations` não passa pela conferência de caminho.
- A cópia `git worktree` divide a pasta `.git` (e os hooks) com o repositório real.
- O `codigo.aplicar_delegacao` aplica o diff guardado, sem conferir um hash dele.
- Processos netos que o agente deixar para trás não são encerrados.

**Como subagente:** `agente.delegar` com `destino = "acp:claude"` (ou `acp:codex`, `acp:gemini`, `acp:hermes`, `acp:antigravity`, ou outra ficha) vira uma chamada de `codigo.delegar_acp` só leitura. O bot precisa ter `codigo.delegar_acp` entre as ferramentas permitidas.

A resposta de uma delegação termina com a linha de retomada (por exemplo `codex resume ID`). Responder a essa mensagem no Telegram, ou colar a linha no pedido, continua a mesma sessão; linha de um agente num pedido para outro é recusada com a explicação.

Para ver o que está instalado e como ligar cada agente, use `zylos-cli doutor`.

### Fichas ACP: `~/.zylos/agentes_acp.toml`

Para usar outro caminho, defina `ZYLOS_AGENTES_ACP`. As fichas de fábrica, que seguem o registro oficial do ACP em 2026-09-03, são:
- `claude`: `npx --no @agentclientprotocol/claude-agent-acp@0.73.0`;
- `codex`: `npx --no @agentclientprotocol/codex-acp@1.8.0`;
- `gemini`: `gemini --acp`;
- `hermes`: `hermes acp` (Hermes Agent, da Nous Research; conferido em 2026-12-01 na documentação do Hermes);
- `antigravity`: `agy acp` (CLI do Google Antigravity; conferido em 2026-12-01 em antigravity.google/docs/cli/acp).

Para ligar os dois novos:
- **Hermes Agent.** Instale pelo script oficial e o extra `acp` (veja a página "ACP" da documentação do Hermes). Escolha o provedor com `hermes model`; as chaves ficam em `~/.hermes/.env`, que o próprio Hermes lê. Confira com `hermes acp --check`.
- **Antigravity.** Instale a CLI `agy` e faça o login uma vez, com `agy` interativo ou `agy acp --login`. A CLI guarda o login.

Os dois servem como ferramenta (`codigo.delegar_acp` com `agente = "hermes"` ou `"antigravity"`), como subagente (`destino = "acp:hermes"`) e como cérebro (`lingua = "agente_acp"`, `endereco = "hermes"`). Confira os termos de uso de cada um antes de usar como cérebro.

O Hermes também pode usar o zylos pelo outro lado, pelo perfil Hermes do servidor MCP (`zylos-cli mcp`). As duas direções não se misturam.

O zylos não baixa programa da internet sozinho: com `--no`, o `npx` só roda o adaptador que já está na máquina (instale com `npm install -g @agentclientprotocol/claude-agent-acp@0.73.0`). Quem quiser que ele baixe escreve uma ficha com `-y` no lugar de `--no`.

Uma ficha do arquivo com o mesmo nome substitui a de fábrica. Exemplo:

```toml
[[agente]]
nome = "meu-agente"
comando = "/opt/agente/bin/agente"
args = ["--acp"]
env = { MEU_AGENTE_LOG = "info" }
titulo = "Meu agente"
# pasta = "/sempre/aqui"   # opcional: pasta fixa em vez da pasta da tarefa
```

Um zylos também pode chamar outro zylos pelo ACP. A ficha abaixo está coberta por teste (`apps/zylos-cli/tests/acp_ida_e_volta.rs`):

```toml
[[agente]]
nome = "zylos-calc"
comando = "zylos-cli"
args = ["--gateway-url", "http://outra-maquina:3000", "acp", "--bot", "calc"]
```

## 3. Assinatura como cérebro (desligada por padrão)

Um bot pode pensar por um agente que a pessoa já tem logado na assinatura, sem chave de API. Um provedor com `lingua` de agente faz isso:

```toml provedores
# ~/.zylos/provedores.toml
[[provedor]]
nome = "assinatura-claude"
lingua = "agente_cli"     # claude -p / codex exec
endereco = "claude"       # ou "codex"

[[provedor]]
nome = "gemini-acp"
lingua = "agente_acp"     # qualquer agente ACP
endereco = "gemini"       # nome da ficha em agentes_acp.toml
```

No `bot.toml`, use `provedor = "assinatura-claude"`. O modelo é opcional e `padrao` usa o do agente.

**Para ligar, defina `ZYLOS_ASSINATURA_COMO_CEREBRO=1`.** Sem ela, o bot não começa e a mensagem diz como ligar.

Antes de ligar, confira se os termos de uso da sua assinatura (Claude Pro/Max, ChatGPT Plus/Pro, Google) permitem esse uso automatizado. Cada um tem regras próprias, e a responsabilidade é de quem liga.

Como funciona:
- **A cada volta**, o agente recebe as instruções do bot e a conversa, com permissão só de leitura e numa pasta vazia (`~/.zylos/cerebro-agente/<bot>`).
- **As ferramentas do zylos** vão descritas em texto. O agente responde com um bloco JSON e quem executa é o laço do zylos, então aprovação, egress e rastro continuam valendo.
- **As limitações** são três:
  - não há streaming por token nem controle fino de tokens;
  - o custo aparece só em uso (tokens informados pelo agente), não em dinheiro;
  - cada volta abre o agente de novo, o que é mais lento que uma API;
  - cancelar a execução não interrompe a volta que o agente já está pensando;
  - a conversa vai inteira na linha de comando, então conversas muito longas podem passar do limite do sistema.
