# O agente do zylos

O agente recebe uma tarefa e repete o ciclo pensar → usar ferramenta → observar até responder sem pedir ferramenta, ou até bater num limite. O código fica em `crates/zylos-agente` (o laço), `crates/zylos-ferramentas` (o contrato e as ferramentas) e `crates/zylos-pensar/src/conversa.rs` (a conversa com o provedor nas línguas OpenAI e Anthropic).

## Configurar um bot

Tudo é opcional e cabe no `bot.toml` que já existe:

```toml
provedor = "anthropic"
modelo = "claude-sonnet-5-5"

[ferramentas]
permitidas = ["matematica.*", "relogio.agora"]   # vazio = o bot só conversa
negadas = []                                      # vence permitidas

[limites]
max_passos = 25        # voltas do modelo
max_segundos = 600     # tempo ativo (a espera por aprovação não conta)
max_custo_usd = 0.50   # só vale com ZYLOS_PRECOS_FILE

[aprovacao]
sempre = ["integracoes.*.enviar"]   # sempre pede aprovação humana
nunca = ["web.ler"]                 # nunca pede (sempre vence nunca)

[modelos]
reserva = ["openrouter/anthropic/claude-sonnet", "ollama/llama3.1"]  # se o principal cair
resumo = "openai/gpt-4o-mini"                                         # barato, para compactar
```

Em `[modelos]`, cada alvo é `"provedor"` (com o modelo padrão dele) ou `"provedor/modelo"`.
Quando o principal cai (fora do ar, sem cota, chave recusada, modelo inexistente ou tempo
esgotado), a mesma volta vai para a próxima reserva, e a execução segue nela. Um pedido
recusado como malformado (400, 413, 422) não troca, porque outro provedor recusaria igual.
Cada passo do rastro diz quem respondeu, e o custo usa o preço desse modelo. Uma reserva
mal configurada fica de fora com um aviso no log.

### Roteador (`rotear`)

Com `rotear = "ordem" | "custo" | "latencia" | "tarefa"` em `[modelos]`, o roteador escolhe a
cada volta qual dos modelos (o principal e as reservas) responde:

- `ordem`: o principal, depois as reservas (como sem `rotear`).
- `custo`: o mais barato primeiro, pelo preço de `ZYLOS_PRECOS_FILE` (sem preço vai por último).
- `latencia`: o mais rápido primeiro (média móvel do tempo de resposta).
- `tarefa`: volta leve (conversa curta sem resultado de ferramenta para ler) vai ao mais
  barato; o resto segue a ordem.

A saúde dos modelos vale para a instalação inteira: um modelo que caiu fica de lado por 30 s e
as próximas execuções nem tentam nele. `GET /api/v1/modelos/telemetria` mostra, por modelo,
latência, quedas, respostas e se está de lado, e, por bot, o acerto do cache de prompt
(`tokens_cache_lido` sobre o total de entrada, somando o cache que a Anthropic conta fora da
entrada).

Com `resumo`, a compactação do contexto não só apaga os resultados antigos de ferramentas:
pede ao modelo barato um resumo dos fatos úteis e guarda o resumo no lugar. O custo do
resumo entra no gasto da execução.

Os padrões usam pontos como separador: `*` casa um segmento (`integracoes.*.enviar`), no fim casa um ou mais (`arquivos.*`) e sozinho casa tudo.

Sem regra em `[aprovacao]`, decide o efeito da ferramenta: leitura, rede e escrita dentro do espaço de trabalho não pedem aprovação; o que muda algo fora da máquina (`escrita_externa`) ou não tem volta (`irreversivel`) pede.

## Usar pela API

```bash
# começa (202 com o id)
curl -X POST http://127.0.0.1:3000/api/v1/bots/meu-bot/executar \
  -H 'content-type: application/json' \
  -d '{"tarefa":"Quanto é (17*23)+sqrt(144) e que horas são em Brasília?"}'

curl http://127.0.0.1:3000/api/v1/execucoes/<id>            # estado, passos, mensagens, gasto
curl 'http://127.0.0.1:3000/api/v1/execucoes?bot=meu-bot&estado=concluida'
curl -X POST http://127.0.0.1:3000/api/v1/execucoes/<id>/cancelar
curl -X POST http://127.0.0.1:3000/api/v1/execucoes/<id>/decidir \
  -H 'content-type: application/json' -d '{"aprovar":true,"motivo":"ok"}'
```

O pedido pode trazer `limites` (`max_passos`, `max_segundos`, `max_custo_usd`), que só apertam os do bot. A `ALMA.md` do bot nunca sai na resposta.

Estados: `pendente`, `rodando`, `aguardando_aprovacao`, `concluida`, `falhou`, `cancelada`. O `motivo_fim` diz por quê: `resposta`, `limite_passos`, `limite_tempo`, `orcamento`, `repeticao`, `cancelada`, `erro_provedor` ou `recusa`.

## O que o laço garante

- **Argumento inválido** (fora do JSON Schema da ferramenta) volta ao modelo como erro, para ele corrigir.
- **Ferramenta desconhecida ou não permitida** volta como erro com a lista das disponíveis.
- **Mesma chamada repetida**: na 3ª vez seguida o modelo recebe um aviso; na 5ª a execução para.
- **Resultado grande** é cortado em 20 mil caracteres, com aviso.
- **Conteúdo da rede e de servidores MCP** (inclusive mensagens de erro deles) chega ao modelo marcado como não confiável, dentro de uma cerca `<conteudo_externo_MARCADOR origem="ferramenta">` … `</conteudo_externo_MARCADOR>`. O marcador tem 128 bits e é sorteado a cada chamada (F32.1, `zylos_egress::cerca`), então uma página não consegue fechar a cerca escrevendo `</conteudo_externo>`: o fechamento forjado continua sendo dado. Escrever o fechamento da cerca é por si só um sinal de injeção (`cerca_forjada`, 3 pontos), e o resultado suspeito vai na cerca `<dados_nao_confiaveis_MARCADOR>` com aviso. O marcador fica no passo (`detalhe.cerca`).
- **Contexto cheio**: ao passar de 80% do limite estimado, os resultados de ferramenta mais antigos são trocados por um aviso.
- **Chamadas de leitura** da mesma volta rodam em paralelo (até 4).
- **Provedor instável**: 429, 5xx e erro de rede são repetidos até 3 vezes com espera crescente.
- **Cancelamento** interrompe a volta do modelo ou a ferramenta em andamento.
- **A chave do provedor** nunca aparece em erro, log ou resposta.
- **Aprovação por equivalência**: ferramentas que declaram campos de equivalência (as de envio usam `destino`) não pedem aprovação de novo para a mesma chamada na mesma execução, mesmo com conteúdo diferente.

## Economia de tokens

Desde o F25.2 o laço manda ao modelo menos do que o registro conhece, sem perder validação
(o registro continua validando com o esquema completo). Tudo fica em
`crates/zylos-agente/src/economia.rs`:

- **Esquema compacto**: vão só `type`, `properties`, `required`, `enum`, `items` e descrições
  curtas. Palavras que só servem para validar (`minLength`, `maxLength`, `pattern`,
  `additionalProperties`, `title`...) ficam do lado do zylos.
- **Descrição curta**: só a primeira frase da descrição (até 160 caracteres). Quando o modelo
  erra os argumentos, o erro volta com a descrição e o esquema completos.
- **Nome curto**: `matematica.calcular` vira `calcular` no fio quando nenhuma outra ferramenta
  da volta termina igual (`arquivos.ler` e `web.ler` mantêm a categoria). O laço traduz de
  volta, então rastro, aprovação e evidência usam sempre o nome interno.
- **Carregamento preguiçoso**: com mais de 16 ferramentas, o modelo vê as essenciais
  (`plano`, `agente`, `humano`, `matematica`) e `ferramentas.abrir`, que lista as outras
  categorias e as abre quando ele pede. As categorias abertas ficam na execução e valem nas
  retomadas.
- **Resultados antigos menores**: resultado de ferramenta com mais de 2.000 caracteres que já
  ficou duas voltas para trás vira começo e fim com um aviso.
- **Prefixo estável**: as ferramentas vão sempre na mesma ordem e `tool_choice: auto` (o
  padrão da OpenAI) não é mandado, para o cache de prompt da OpenAI e da Anthropic acertar.

`ZYLOS_ECONOMIA_TOKENS=0` desliga tudo isso (para comparar ou diagnosticar). Benchmark em
`docs/benchmarks/README.md`: 223 tokens por tarefa contra 226 do LangGraph (eram 350).

## Escrever uma ferramenta

```rust
use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

struct Eco(Perfil);

impl Eco {
    fn novo() -> Self {
        Eco(Perfil::novo(
            "texto.eco",
            "Devolve o texto recebido.",
            json!({"type":"object","properties":{"texto":{"type":"string"}},"required":["texto"]}),
            Efeito::Leitura,
        ))
    }
}

#[async_trait]
impl Ferramenta for Eco {
    fn perfil(&self) -> &Perfil { &self.0 }
    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        Ok(Saida::texto(a["texto"].as_str().unwrap_or_default()))
    }
}
```

Registre com `Registro::registrar`. O nome precisa ter só letras minúsculas, números, `_` e pontos.

## Limitações atuais

- As execuções ficam em memória (até 500) e somem quando o gateway reinicia. A fase F4 grava checkpoints no SQLite.
- A aprovação é decidida por `POST /execucoes/:id/decidir`. A ligação com a fila de aprovações (`zylos-approval`, ADR-014) vem na F4.
- Sem streaming por enquanto; os eventos ao vivo para o cockpit vêm na F3.

## Espaço de trabalho

Cada execução ganha uma pasta própria em `~/.zylos/espacos/<id>` (ou `ZYLOS_ESPACOS_DIR`); com login, as execuções de outro tenant ficam em `~/.zylos/espacos/.tenants/<tenant>/<id>`. As ferramentas `arquivos.listar`, `arquivos.ler`, `arquivos.escrever`, `arquivos.editar` (troca de trecho exato) e `arquivos.procurar` só enxergam essa pasta: caminho absoluto, `..`, nome reservado do Windows (`CON`, `NUL`...) e link simbólico para fora são recusados.

## Web

- `web.buscar` usa os provedores escolhidos por `ZYLOS_BUSCA_PROVEDORES` (padrão: SearXNG mais os que tiverem chave). SearXNG em `ZYLOS_SEARXNG_URL` (padrão `http://127.0.0.1:8888`, com `json` em `search.formats`); Brave, Tavily e Exa por `BRAVE_API_KEY`, `TAVILY_API_KEY` e `EXA_API_KEY`. Os resultados de vários provedores são juntados e deduplicados.
- `web.ler` devolve o conteúdo principal da página em Markdown, com links numerados. Só http/https, até 5 MB e 5 redirecionamentos, respeita `robots.txt` e bloqueia endereços internos (loopback, rede privada, 169.254.169.254 e afins) em cada salto. `ZYLOS_WEB_PERMITIR_PRIVADOS=1` libera a rede interna.

Para subir um SearXNG local:

```bash
docker run -d -p 8888:8080 -e SEARXNG_SETTINGS_PATH=/etc/searxng/settings.yml searxng/searxng
# depois habilite json em search.formats no settings.yml do contêiner
```

## Executar código

`codigo.executar` roda Python (`python:3.12-slim`), Node (`node:22-slim`) ou Bash num contêiner Docker descartável: rede desligada, 1 CPU, 512 MB, 256 processos, tempo-limite de 60 s (máximo 300) e no máximo 2 execuções ao mesmo tempo. O espaço de trabalho é montado em `/work`, e o que o código grava lá aparece como artefato. Sem Docker, a ferramenta responde que o Docker não está disponível. As imagens podem ser trocadas com `ZYLOS_CODIGO_IMAGEM_PYTHON`, `_NODE` e `_BASH`.

## Servidores MCP (o zylos como cliente)

Ferramentas de qualquer servidor MCP entram no catálogo como `mcp.<servidor>.<ferramenta>`. A configuração fica em `~/.zylos/mcp.toml` (ou no arquivo de `ZYLOS_MCP_FILE`):

```toml
[[servidor]]
nome = "arquivos"
comando = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/tmp"]
efeito = "escrita_local"          # efeito padrão das ferramentas deste servidor

[[servidor]]
nome = "remoto"
url = "https://exemplo.com/mcp"   # HTTP "streamable" (JSON ou SSE)
cabecalhos = { Authorization = "Bearer ..." }
efeitos = { apagar_tudo = "irreversivel" }   # efeito por ferramenta
```

Sem `efeito`, as ferramentas do servidor contam como escrita externa e pedem aprovação. O servidor que não conecta aparece com a falha em `GET /api/v1/mcp/servidores` e não derruba os outros.

| Rota | O que faz |
|---|---|
| `GET /api/v1/ferramentas` | Catálogo: nome, descrição, efeito, origem (nativa, mcp, integração) e esquema |
| `GET /api/v1/mcp/servidores` | Servidores do arquivo e o estado de cada um (valores de `env` e `cabecalhos` nunca saem) |
| `POST /api/v1/mcp/servidores` | Acrescenta um servidor ao arquivo e conecta |
| `DELETE /api/v1/mcp/servidores/:nome` | Tira do arquivo e desconecta |
| `POST /api/v1/mcp/recarregar` | Lê o arquivo de novo e reconecta |

## O zylos como servidor MCP

`POST /api/v1/mcp` fala MCP (HTTP "streamable", respostas JSON). Claude Code, Cursor e outros clientes usam as ferramentas do zylos por ali:

```bash
claude mcp add --transport http zylos http://127.0.0.1:3000/api/v1/mcp
```

Só as ferramentas que não pedem aprovação podem ser chamadas direto; as outras respondem com erro explicando que precisam de um bot. Cada sessão MCP ganha o próprio espaço de trabalho (`mcp-<sessão>`). Com `ZYLOS_MCP_TOKEN` definido, o cliente precisa mandar `Authorization: Bearer <token>`.

## Integrações como ferramentas

Com o token no ambiente, cada integração vira três ferramentas:

| Variável | Ferramentas |
|---|---|
| `SLACK_BOT_TOKEN` | `integracoes.slack.enviar`, `.listar_conversas`, `.listar_usuarios` |
| `NOTION_TOKEN` | `integracoes.notion.enviar` (comentário na página), `.listar_conversas`, `.listar_usuarios` |
| `LINEAR_TOKEN` | `integracoes.linear.enviar` (comentário na issue), `.listar_conversas`, `.listar_usuarios` |

`enviar` é escrita externa e pede aprovação; aprovada uma vez, vale para outras mensagens ao mesmo destino na mesma execução. Para dar todas a um bot: `permitidas = ["integracoes.*"]` em `[ferramentas]`.

## Cofre por tenant

Com login (`ZYLOS_AUTH_SECRET`), cada tenant guarda as próprias chaves num cofre só dele (`~/.zylos/cofres/<tenant>.db`, ou `ZYLOS_COFRES_DIR`; AES-256-GCM, com a senha derivada da senha da instalação, `ZYLOS_COFRE_SENHA` ou `~/.zylos/cofre.senha`, e do nome do tenant):

```bash
curl -X PUT .../api/v1/cofre/OPENAI_API_KEY -d '{"valor": "sk-..."}'   # dono ou admin do tenant
curl .../api/v1/cofre                                                  # só os nomes, nunca os valores
curl -X DELETE .../api/v1/cofre/OPENAI_API_KEY
```

- A chave do provedor vem primeiro do cofre do tenant de quem pediu a execução; sem ela lá, vale a da instalação.
- Os tokens de integração (`SLACK_BOT_TOKEN`, `NOTION_TOKEN`, `LINEAR_TOKEN`) de outro tenant vêm só do cofre dele: o Slack da instalação não aparece para ele. O tenant local usa os dois.
- Os valores do cofre entram no egress da execução e nunca saem numa chamada. Nomes com `ZYLOS_` (configuração da instalação) são recusados.
- `ZYLOS_TENANT_INSTALACAO`: com login, o tenant cujo dono ou admin cuida da instalação (provedores, segurança, Hermes). Sem ela, só o tenant `local`.

## Tokens pessoais

Para a CLI, scripts e clientes MCP: `POST /api/v1/tokens {"nome": "cli", "escopos": ["ler", "escrever"], "expira_em_dias": 90}` devolve um `zyl_pat_...` uma vez só (só o hash fica em `~/.zylos/tokens.db`, ou `ZYLOS_TOKENS_DB`). O token age como quem o criou (mesmo tenant e dono, no máximo os mesmos papéis); com só `ler`, só faz `GET`. `GET /api/v1/tokens` lista (sem o valor) e `DELETE /api/v1/tokens/:id` revoga. Um token pessoal não cria outro. Na CLI, `zylos-cli login` lê o token da entrada padrão, confere no gateway e grava em `~/.zylos/cli.toml`; `zylos-cli logout` apaga. No cockpit, aba **Tokens e cofre**.

## Cotas por tenant

Além dos limites do bot e da empresa, cada tenant pode ter `max_simultaneas` (execuções de topo pendentes ou rodando; subagentes não ocupam vaga) e `max_custo_diario_usd` (custo das execuções criadas hoje, UTC; uma execução nova só começa se sobra, e o que sobra vira o teto dela). Passou da cota, o pedido leva `429` com o motivo. Padrão para todos: `ZYLOS_COTA_SIMULTANEAS` e `ZYLOS_COTA_CUSTO_DIARIO_USD`; por tenant: `PUT /api/v1/cotas/:tenant {"max_simultaneas": 3, "max_custo_diario_usd": 5}` (quem administra a instalação; fica em `~/.zylos/cotas.json` ou `ZYLOS_COTAS_ARQUIVO`). `GET /api/v1/cotas` mostra ao tenant a cota e o uso dele.

## Auditoria de acesso

Login (sucesso e falha), criar e revogar token pessoal, decisões de aprovação, revogação de regra, cofre e cotas ficam registrados com tenant, quem, ação, caminho e status, inclusive as tentativas negadas. Nunca o corpo do pedido nem um segredo. `GET /api/v1/auditoria?acao=login&limite=100` (dono ou admin do tenant; `?todos=1` para quem administra a instalação). Banco: `~/.zylos/auditoria.db` (`ZYLOS_AUDITORIA_DB`).

## Memória

`memoria.lembrar {texto, etiquetas?}` guarda um fato; `memoria.buscar {consulta, etiqueta?, limite?}` procura por palavras (sem acento, por começo de palavra); `memoria.esquecer {id}` apaga. Cada bot tem a sua memória, e um bot não vê nem apaga a de outro. Fica em `~/.zylos/memoria/memoria.db` (ou em `ZYLOS_MEMORIA_DIR`) e sobrevive a reinícios. A busca também acha por significado com o modelo local (`zylos modelos baixar`, ver [documentos.md](documentos.md)): "locação da sala comercial" acha o que foi guardado sobre o aluguel. Só entram lembranças perto da melhor, para não trazer fatos sem relação.

## Perguntar à pessoa

Com `humano.perguntar` liberado no bot, o modelo pode fazer uma pergunta (com opções, se quiser). A execução para em `aguardando_resposta` até alguém responder:

```bash
curl -X POST localhost:3000/api/v1/execucoes/$ID/responder -d '{"resposta": "Recife", "quem": "ana"}' -H 'content-type: application/json'
```

`POST /decidir` com `{"aprovar": false, "motivo": "..."}` encerra a espera sem resposta; o modelo recebe o motivo e segue. Outras chamadas da mesma volta rodam depois da resposta, menos as que pediriam aprovação (o modelo é avisado para pedir de novo).

### Formulários, tabelas e gráficos no chat

Com `campos`, `humano.perguntar` vira um formulário no cockpit (tipos `texto`, `longo`,
`numero`, `escolha`, `booleano` e `data`, com `obrigatorio`), e a resposta chega ao modelo como
JSON `{nome: valor}`. Pela API, mande esse JSON como texto em `resposta`.

`grafico.criar {tipo, x, y, serie?, titulo?}` com `dados` (lista de objetos), `csv` ou
`arquivo` (CSV ou JSON do espaço de trabalho) monta um gráfico Vega-Lite (barra, linha, área,
dispersão ou pizza). `interface.tabela` mostra linhas como tabela. As duas chegam ao cockpit
como `CUSTOM zylos.interface` no fluxo AG-UI e aparecem no chat; o cockpit desenha o gráfico
em SVG, sem biblioteca externa. Qualquer cliente AG-UI pode usar o mesmo `vega_lite`.

## Skills

Uma skill é uma pasta com `SKILL.md` (cabeçalho com `name:` e `description:`) ou com `skill.json`. O bot vê o catálogo com `skills.listar`, lê as instruções com `skills.ler` e, quando a skill tem código, copia a pasta para o espaço de trabalho com `skills.copiar` e roda com `codigo.executar`. As pastas procuradas são `ZYLOS_SKILLS_DIR` (várias, separadas como no PATH) ou `~/.zylos/skills` e `./skills`. Skill nova aparece sem reiniciar.

## Navegador

Quando `web.ler` não basta (página que depende de JavaScript, login, formulário), o bot usa um navegador de verdade: `navegador.abrir {url}`, `navegador.ler`, `navegador.clicar {seletor | texto_visivel}`, `navegador.digitar {seletor | texto_visivel, texto, enter?}`, `navegador.tecla`, `navegador.captura` e `navegador.fechar`. O zylos usa o Chrome, o Edge ou o Chromium já instalados, sem janela; cada execução tem a sua aba (até 4 abertas ao mesmo tempo).

- `digitar` pede aprovação; aprovada uma vez, vale para o mesmo campo na mesma execução.
- Endereços internos são bloqueados na URL pedida e na URL final, como em `web.ler`. Um redirecionamento no meio do caminho para a rede interna ainda é carregado pelo navegador antes da checagem; quem precisa de isolamento total deve rodar o gateway numa máquina sem acesso à rede interna.
- `ZYLOS_CHROME` aponta o executável; `ZYLOS_NAVEGADOR_PERFIL` guarda logins e cookies numa pasta; `ZYLOS_NAVEGADOR_JANELA=1` mostra a janela; `ZYLOS_CHROME_SEM_SANDBOX=1` desliga o sandbox do Chrome (já desligado como root e em CI).

## Ao vivo (AG-UI)

`GET /api/v1/execucoes/:id/eventos` é um fluxo SSE no protocolo [AG-UI](https://docs.ag-ui.com): `RUN_STARTED`, `STEP_STARTED`, `TEXT_MESSAGE_*`, `TOOL_CALL_*`, `TOOL_CALL_RESULT`, `STATE_SNAPSHOT`/`STATE_DELTA` (gasto) e, no fim, `RUN_FINISHED` ou `RUN_ERROR`. Pedidos de aprovação e perguntas chegam como `CUSTOM` (`zylos.aprovacao_pendente`, `zylos.pergunta`) com a rota para decidir ou responder. O fluxo manda primeiro o que já aconteceu; cada evento tem `id:`, e reconectar com `Last-Event-ID` (ou `?desde=N`) continua do ponto.

`POST /api/v1/agui/:bot/run` (ou `/api/v1/agui/run` com `forwardedProps.bot`) aceita o `RunAgentInput` do `HttpAgent` do AG-UI e responde no mesmo fluxo. Um front-end CopilotKit aponta para essa URL e conversa com o bot. `threadId` vira a conversa, `runId` vira o id da execução, e `forwardedProps.limites` aperta os limites.

O que o CopilotKit manda além da conversa também vale (F25.1j):

- `tools` (ferramentas do frontend, `useCopilotAction`): o modelo as vê junto com as do bot. Quando chama uma, a execução termina com `TOOL_CALL_START/ARGS/END` e `RUN_FINISHED`; o cliente roda a ferramenta e manda o resultado como mensagem `tool` no próximo pedido, e o agente continua dali.
- `state` (estado compartilhado, `useCoAgent`): vai no `STATE_SNAPSHOT` (junto com `gasto`, `plano` e `pendentes`, que são do zylos) e no prompt de sistema. O modelo muda chaves com `estado.atualizar`, e cada mudança sai num `STATE_DELTA`.
- `context` (`useCopilotReadable`): vai no prompt de sistema.

O pacote fino `@zylos/agui` (`sdk/typescript/agui`) monta o `HttpAgent` para o `CopilotRuntime`; o README tem o exemplo Next.js + React e o teste com os clientes oficiais.

```bash
curl -N localhost:3000/api/v1/agui/calc/run -H 'content-type: application/json' \
  -d '{"threadId":"t1","runId":"r1","messages":[{"id":"1","role":"user","content":"Quanto é 2+2?"}]}'
```

Por enquanto o texto do modelo chega inteiro em um `TEXT_MESSAGE_CONTENT` por volta (o streaming pedaço a pedaço do provedor vem depois).

## Execução durável

O gateway grava cada execução num SQLite (`~/.zylos/execucoes.db`, ou o caminho em `ZYLOS_EXECUCOES_DB`; `ZYLOS_EXECUCOES_DB=desligado` desliga). A cada passo fica um checkpoint, e os eventos AG-UI também ficam guardados para replay. Execuções terminadas há mais de 30 dias são apagadas na subida.

Quando o gateway reinicia:

- as que esperavam aprovação ou resposta voltam esperando, e `/decidir` ou `/responder` continuam valendo;
- as que estavam rodando seguem do último checkpoint. Chamadas de leitura que ficaram sem resultado rodam de novo; chamadas com efeito (escrever, enviar, apagar) **não** são repetidas sozinhas: a execução para em `aguardando_aprovacao` com o aviso de que talvez já tenham rodado, e uma pessoa decide;
- o fluxo `/eventos` manda de novo tudo o que já tinha acontecido.

`POST /api/v1/execucoes/:id/bifurcar` com `{"passo": N, "mensagem": "..."}` cria uma execução nova a partir do checkpoint do passo `N` (a `mensagem`, opcional, entra como nova fala do usuário). A nova guarda `origem: {execucao_id, passo}`. Serve para testar outro caminho sem refazer o começo.

### Caixa de aprovações e linha do tempo

Cada pausa por aprovação também vira um pedido em `/api/v1/approvals`, então aparece na Inbox e no painel de Aprovações HITL do cockpit, com a categoria tirada do efeito da ferramenta (`send_message`, `delete_resource`...). Decidir ali destrava a execução; decidir pela execução fecha o pedido na caixa. "Sempre permitir" cria a regra de sempre: da próxima vez, o mesmo bot com a mesma ferramenta segue sem parar. Depois de reiniciar, a execução se liga de novo ao pedido que já estava aberto.

A aba **Execuções** do cockpit lista as execuções, mostra os passos de cada uma (pensamento, ferramenta, aprovação, compactação, com custo) e tem "Bifurcar daqui" em cada passo, com uma mensagem nova opcional.

## Rastro e custo

`GET /api/v1/execucoes/:id/rastro` devolve a execução como spans: um raiz (`invoke_agent <bot>`) e um por passo (`chat <modelo>`, `execute_tool <ferramenta>`, aprovação, compactação), com os atributos GenAI do OpenTelemetry (`gen_ai.system`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens`, `gen_ai.tool.name`) e `zylos.custo_usd`. A soma dos custos dos passos é o gasto da execução. `/rastro/otlp` dá o mesmo no formato OTLP/HTTP JSON.

Com `ZYLOS_OTLP_ENDPOINT` (ou `OTEL_EXPORTER_OTLP_ENDPOINT`), cada execução que termina é enviada para o coletor (`<endpoint>/v1/traces`): Jaeger, Grafana Tempo, Langfuse, Phoenix. `OTEL_EXPORTER_OTLP_HEADERS` (`authorization=Bearer x`) e `OTEL_SERVICE_NAME` valem.

`GET /api/v1/custos?dias=7&bot=x` soma custo, tokens e chamadas por bot, por dia, por modelo e por ferramenta (com erros e tempo).

## Avaliações

Um dataset é uma lista de casos: `entrada`, `esperado` (opcional) e `criterios`. Critérios: `exato`, `contem`, `nao_contem`, `regex`, `json_schema` e `juiz` (um modelo lê a rubrica e dá nota de 0 a 10). Sem critério e com `esperado`, vale `contem` do esperado. A nota do caso é a média dos critérios.

```bash
curl localhost:3000/api/v1/datasets -H 'content-type: application/json' -d '{
  "nome": "contas",
  "casos": [
    {"entrada": "quanto é 2+2?", "esperado": "4"},
    {"entrada": "explique juros compostos", "criterios": [{"tipo": "juiz", "rubrica": "explica com um exemplo numérico"}]}
  ]}'
```

`POST /api/v1/datasets/:id/casos {"execucao_id": "..."}` transforma uma execução em caso (a tarefa vira a entrada e a resposta o esperado). No cockpit: aba Execuções, "Adicionar ao dataset".

Um experimento roda cada caso em cada lado (de 1 a 4 bots) e compara nota, custo e tempo: `POST /api/v1/experimentos {"dataset": "...", "lados": [{"bot": "a"}, {"bot": "b"}], "juiz": "bot-juiz"}`. Cada rodada é uma execução normal, com rastro. Uma execução que para pedindo aprovação é cancelada e conta como falha. Tudo fica em `~/.zylos/avaliacoes` (`ZYLOS_AVALIACOES_DIR`).

Pela CLI:

```bash
zylos eval datasets
zylos eval rodar <dataset> --bot a --comparar b --juiz juiz
zylos custo --desde 30d
zylos rastros listar --bot a
zylos rastros ver <execucao>
zylos rastros exportar <execucao> > rastro.json
zylos eval importar casos.jsonl --nome contas      # JSONL (entrada, esperado?, criterios?) ou CSV (entrada,esperado)
zylos eval comparar <experimento-a> <experimento-b>
```

### Otimizador de prompt

`POST /api/v1/otimizacoes {"bot": "a", "dataset": "...", "rodadas": 2, "variacoes": 3, "propositor": "b?", "juiz": "c?"}` melhora a `ALMA.md` do bot no dataset (F25.1e, o equivalente do smithtune). O laço separa os casos em treino e validação (60/40, semente fixa), avalia a ALMA atual no treino, mostra ao modelo propositor (por padrão o do próprio bot) os casos em que ela errou e pede variações; cada variação roda no treino e a melhor vira a atual se ganhar. No fim, a original e a melhor rodam na validação, que o otimizador não viu enquanto escolhia: `ganho_pontos` é a diferença ali, de 0 a 100. `explicacao` diz o que mudou (linhas novas e tiradas, e os casos que melhoraram ou pioraram). Cada avaliação é uma execução normal, com rastro, que troca só a ALMA.

`POST /api/v1/otimizacoes/:id/aplicar` grava a melhor ALMA no bot, só se ela ganhou na validação, e guarda a anterior em `ALMA.md.anterior-<data>` (pede quem administra a instalação).

```bash
zylos eval otimizar --bot atendente --dataset <id> --rodadas 2 --variacoes 3 --aplicar
```

Dataset de exemplo e benchmark com modelo de verdade: `evals/otimizador/` e o workflow "Benchmark do otimizador".

### Minerador de skills

`GET /api/v1/skills/sugeridas?minimo=3` lê as execuções do tenant, acha sequências de 2 a 6 ferramentas que se repetem em pelo menos `minimo` execuções diferentes e devolve cada uma com um `SKILL.md` pronto para revisar (passos e tarefas em que apareceu). `zylos eval skills --salvar ./sugeridas` grava os arquivos.

### Rastros em Langfuse, Phoenix e outros

O rastro de cada execução sai em OTLP/HTTP, que o Langfuse, o Phoenix (Arize), o Jaeger, o Tempo e o Honeycomb recebem:

- Ao vivo, para todas as execuções: `ZYLOS_OTLP_ENDPOINT` e `OTEL_EXPORTER_OTLP_HEADERS` no gateway. Langfuse: `ZYLOS_OTLP_ENDPOINT=https://cloud.langfuse.com/api/public/otel` e `OTEL_EXPORTER_OTLP_HEADERS="Authorization=Basic <base64 de pk:sk>"`. Phoenix: `ZYLOS_OTLP_ENDPOINT=http://localhost:6006`.
- Uma execução de cada vez, pela CLI: `zylos rastros exportar <execucao> --enviar <endpoint> --cabecalhos "Authorization=Basic ..."`.

## Plano e subagentes

Tarefas longas ficam melhores com um plano e ajuda. Libere no bot:

```toml
[ferramentas]
permitidas = ["plano.*", "agente.delegar", "web.*", "arquivos.*"]
```

- `plano.escrever {itens: [{descricao, id?, estado?}]}` e `plano.atualizar {id, estado}` mantêm a lista de passos da execução (`pendente`, `fazendo`, `feito`, `cancelado`). O plano vai no estado AG-UI (`STATE_DELTA /plano`), e o chat do cockpit mostra a lista mudando.
- `agente.delegar {tarefa, perfil?, max_passos?}` cria um subagente: uma execução filha (`pai_id`) com a conversa limpa, que devolve só o resultado. `perfil` é o nome de outro bot (pesquisador, revisor...); sem ele, o próprio bot. Várias delegações na mesma resposta rodam em paralelo.
- Orçamento: cada filha recebe o que sobra do custo do pai dividido pelas delegações daquela volta, e o custo dela entra no pai. Pai mais filhos nunca passam do `max_custo_usd` do pai.
- Uma filha que falha não derruba o pai: o resultado volta como erro e o pai decide. Filhas podem delegar de novo, até dois níveis.
- A pasta da filha fica dentro da pasta do pai (`<pai>/subagentes/<filha>`), então o pai lê o que os filhos escreveram.
- Cada filha é uma execução normal: aparece na aba Execuções, tem rastro, e uma aprovação pedida por ela vai para a caixa. O pai espera.
- O contexto da filha não volta ao pai: só a resposta final, cortada em 12.000 caracteres (com o id da execução onde está a inteira). As páginas, buscas e tentativas da filha ficam nela.

### Pesquisa profunda com citações conferidas

```toml
[pesquisa]
min_fontes = 20   # fontes distintas lidas e citadas
max_rodadas = 2   # quantas vezes o relatório volta ao modelo
```

Com `[pesquisa]`, o relatório final só é aceito quando cada `[n]` do texto tem a linha
`[n] título — URL` na lista de fontes, cada URL da lista foi lida com `web.ler` (pelo próprio bot
ou por um subagente) e há pelo menos `min_fontes` fontes assim. Senão, o relatório volta ao
modelo com o que falta: citação sem entrada, URL que ninguém leu (inventada) ou fontes de menos.
A execução guarda o resultado em `citacoes` (`ok`, `fontes_validas`, `nao_lidas`, `rodadas`) e as
URLs lidas em `fontes_lidas`; a filha passa as dela ao pai.

Perfis prontos: `docs/exemplos/bots/pesquisa-profunda` (planeja, delega um tema por subagente,
escreve o relatório) e `docs/exemplos/bots/pesquisador-web` (busca, lê e devolve só os achados com
a URL). `cargo run -p zylos-e2e --example bench_pesquisa -- medir ghostcli <modelo>` roda os dois
numa web local de 30 páginas; o workflow "Benchmark de pesquisa profunda" compara com o
deepagents no mesmo modelo.

### Instantâneos do espaço por passo

Antes da primeira ferramenta que escreve no espaço (efeito `escrita_local`), o agente guarda o
estado inicial (passo 0); depois de cada passo que escreveu, guarda o novo estado se algo mudou.
O conteúdo fica uma vez só (por sha256) em `<espaços>/.instantaneos`, e o passo ganha
`instantaneo` com os arquivos novos, alterados e removidos (o cockpit mostra um selo).
`target`, `node_modules`, `.git`, ambientes virtuais e arquivos acima de 2 MB ficam de fora.

- `GET /api/v1/execucoes/{id}/instantaneos`: os passos que mudaram o espaço.
- `GET /api/v1/execucoes/{id}/instantaneos/{passo}`: os arquivos como estavam no passo.
- `GET /api/v1/execucoes/{id}/instantaneos/{passo}/arquivo?caminho=`: um arquivo no passo.
- `GET /api/v1/execucoes/{id}/diff?de=&ate=`: diff unificado entre dois passos.
- `POST /api/v1/execucoes/{id}/instantaneos/{passo}/restaurar`: volta o espaço ao passo (com a
  execução parada). Apaga o que não existia, a não ser que o instantâneo tenha passado de 5.000
  arquivos.

### Capturas quadro a quadro

Toda imagem que uma ferramenta devolve (tela do navegador, do computador ou do celular) vai
para um arquivo em `<espaços>/.capturas/<execução>/`, e o passo ganha `capturas` com os nomes.
Imagens acima de 8 MB, tipos que não são PNG, JPEG, WebP ou GIF e o que passar de 2.000 quadros
por execução ficam só na conversa.

- `GET /api/v1/execucoes/{id}/quadros`: os quadros em ordem (passo, ferramenta, instante desde o
  começo, arquivo) e as métricas de cada passo no mesmo eixo (duração e tokens).
- `GET /api/v1/execucoes/{id}/quadros/{arquivo}`: a imagem.

No cockpit, a execução aberta mostra o visor embaixo do rastro: um quadro por vez (botões,
barra deslizante e setas do teclado) e a linha do tempo dos passos, com a altura de cada passo
igual ao total de tokens e uma linha no instante do quadro. Clicar num passo pula para o quadro
dele.

### Trajetórias para ajuste fino

As execuções que deram certo viram exemplos de treino no formato de chat com ferramentas da
OpenAI (`{"messages": [...], "tools": [...]}`, uma linha por exemplo), que Fireworks, Together,
OpenAI e o `trl` leem. É o primeiro passo do smithtune (dataset → triagem → preparo), sem sair
do zylos e sem mandar nada para fora. O treino em si não roda aqui.

- `GET /api/v1/trajetorias?bot=&validacao=0.1&semente=&aceitar_erros=&limite=`: devolve
  `treino`, `validacao`, `manifesto` (de onde veio cada exemplo) e `descartadas` (com o motivo).
- `zylos-cli rastros trajetorias --saida pasta [--bot b] [--validacao 0.1] [--semente s]`
  grava `treino.jsonl`, `validacao.jsonl` e `manifesto.json`.

Fica de fora: execução não concluída ou com aprovação pendente, histórico compactado no meio
(a conversa guardada não é a que o modelo viu), egress que achou segredo ou dado pessoal ou
suspeita de injeção, e ferramenta que falhou (a não ser com `aceitar_erros`). Imagens viram
`[imagem]`. A divisão treino/validação é pelo hash do id com a semente: a mesma execução cai
sempre do mesmo lado.

## Fluxos no orquestrador (`POST /api/v1/orchestrate`)

O DAG declarativo roda no mesmo motor das execuções. Tipos de nó novos:

| `subsystem` | `action` | `payload` | Saída |
|---|---|---|---|
| `agente` | nome do bot | `tarefa`, `limites?`, `espera_segundos?` | `execucao_id`, `estado`, `resposta`, `custo_usd`, `passos` |
| `ferramenta` | nome da ferramenta | os argumentos | `texto`, `dados` |
| `condicao` | qualquer (`se`) | `valor` e um de `igual`, `diferente`, `contem`, `maior`, `menor`, `existe` | `resultado`, `valor` |

- Strings do `payload` aceitam `{{no.campo}}` (ex.: `{{pesquisa.resposta}}`, `{{conta.dados.x}}`).
  Se a string é só o marcador, entra o valor JSON inteiro.
- Nós sem dependência entre si rodam em paralelo; o resultado sai na ordem das dependências.
- Quem depende de uma `condicao` falsa é pulado (`"skipped": true`, conta em `skipped`), e o
  que depende dele também. Um nó com `"ramo": false` roda só quando a condição deu falso.
- `ferramenta` só chama ferramenta que não pede aprovação. Para as outras use um nó `agente`:
  a pausa aparece na caixa de aprovações e o fluxo espera.
- Os despachos de demonstração (`memory.consolidate`, `skills.eval_status`,
  `verification.proof_validate`, `sandbox.wasm_check`) saíram.

## Modo programador

Ferramentas novas no gateway:

- `git.status`, `git.diff` (leitura) e `git.commit` (escreve no espaço; cria o repositório se
  faltar). O `git` não sobe para um repositório acima do espaço, não roda hooks, fsmonitor nem
  diff externo, e nunca pede senha. Sem identidade configurada, o commit sai como
  "Agente Zylos <agente@zylos.local>".
- `testes.rodar`: descobre o corredor (`cargo test`, `npm test`, `pytest`, `go test`, `make test`)
  e aceita `filtro`. Roda o código do repositório nesta máquina, fora de sandbox, então pede
  aprovação (efeito `escrita_externa`). O resultado traz `passou` e o fim da saída.

Para o agente de código ir do bug ao pull request:

- `codigo.mapa`: funções, tipos e classes de cada arquivo, com a linha (Rust, Python,
  JavaScript/TypeScript, Go, Java/Kotlin/C# e Ruby). Ignora `target`, `node_modules`, `.git`
  e afins; `consulta` filtra pelo nome. O agente acha onde mexer sem ler o repositório todo.
- `arquivos.editar_varios`: várias trocas em vários arquivos numa chamada, tudo ou nada.
  Se uma edição não casar, nenhum arquivo muda e o erro diz qual edição falhou.
- `git.ramo`: cria ou troca de ramo.
- `git.enviar`: `git push -u` do ramo atual, nunca com força. Com `ZYLOS_GITHUB_TOKEN`, a
  autenticação vai por variável de ambiente do git, nunca pela linha de comando, e a chave é
  apagada de qualquer saída.
- `github.abrir_pr`: abre o pull request do ramo atual no repositório do `origin`, como
  rascunho por padrão. `ZYLOS_GITHUB_API` troca o endereço da API (GitHub Enterprise).

`git.enviar` e `github.abrir_pr` têm efeito `escrita_externa` e pedem aprovação. O teste
`crates/zylos-agente/tests/programador.rs` mostra o caminho inteiro: num repositório com um
bug semeado, o agente roda os testes (falham), corrige, roda de novo (passam), cria o ramo,
faz commit, envia e abre o PR.

Um bot pode trabalhar num repositório local com `[espaco] pasta = "..."` no `bot.toml`. A pasta
precisa estar dentro de `ZYLOS_PASTAS_APROVADAS` (lista no formato do `PATH`); senão a execução é
recusada com 403. Nesse modo a execução e as filhas usam a mesma pasta. Exemplo pronto em
`docs/exemplos/bots/programador/`.

### Regras do repositório, pré-commit e skills de código

```toml
[programador]
regras = true
pre_commit = ["cargo fmt --check", "cargo clippy -- -D warnings"]
```

- Com `regras`, o `AGENTS.md` e o `CLAUDE.md` da raiz do espaço entram no prompt de sistema
  no começo da execução, marcados como regras do projeto (valem abaixo das instruções do
  sistema e das permissões). Quando o agente mexe num arquivo de uma subpasta que tem as
  próprias regras, elas vão junto do resultado dessa chamada, uma vez por arquivo. A execução
  guarda em `regras_lidas` o que foi lido. Cada arquivo entra com até 8.000 caracteres.
- `pre_commit` roda cada comando com `codigo.executar` (Bash no sandbox, espaço em `/work`)
  antes de cada `git.commit`. Um que sai com código diferente de zero barra o commit e a saída
  volta ao modelo. Por baixo são ganchos `antes_ferramenta`, então o bot precisa ter
  `codigo.executar`. O `git.commit` continua sem rodar os hooks do próprio repositório
  (`--no-verify`): código do repositório não roda fora do sandbox.
- As skills também vêm do repositório: `.zylos/skills`, `.agents/skills` e `.claude/skills`
  dentro do espaço aparecem em `skills.listar`, depois das instaladas (uma do repositório
  nunca toma o lugar de uma instalada com o mesmo nome).
- `docs/exemplos/skills/codigo` tem cinco skills de código para copiar para `~/.zylos/skills`
  (ou apontar `ZYLOS_SKILLS_DIR`): escrever testes, revisar o diff, commit convencional,
  refatorar com segurança e depurar uma falha.

O benchmark `docs/benchmarks/regras-repositorio` tem 10 tarefas em que a regra está só no
`AGENTS.md` (duas numa subpasta): cabeçalho SPDX, docstring, logging em vez de print, não
tocar em `vendor/`, CHANGELOG, linha de 79, teste para cada função nova, Conventional Commits,
snake_case e anotações de tipo. `cargo run -p zylos-e2e --example bench_regras -- ghostcli
<modelo>` roda as 10 e confere sozinho; o workflow "Benchmark de regras do repositório" roda
no runner do PC.

### Ganchos do ciclo de vida

`[[ganchos]]` no `bot.toml` roda uma ação antes ou depois de cada ferramenta e quando o
modelo diz que terminou, como os hooks do ruflo e do ecc:

```toml
[[ganchos]]
quando = "depois_ferramenta"          # antes_ferramenta | depois_ferramenta | ao_concluir
ferramentas = ["arquivos.*"]          # só estas (vazio = todas); não vale em ao_concluir
executar = "testes.rodar_isolado"
argumentos = { comando = "cargo fmt --check" }
bloquear = true

[[ganchos]]
quando = "antes_ferramenta"
ferramentas = ["git.push"]
aviso = "Nunca faça push direto; abra um PR."
bloquear = true
```

- O gancho chama uma ferramenta **do próprio bot**, com as permissões dele. Ferramenta que
  pede aprovação não roda por gancho (conta como falha, com o motivo), e a governança do
  egress vale igual. Um gancho só com `aviso` falha quando tem `bloquear`: é assim que se
  proíbe uma chamada.
- A ferramenta do gancho falha quando dá erro ou devolve `passou: false` / `falhou: true`.
- Com `bloquear`: antes, a falha impede a chamada e o motivo volta ao modelo; depois, a saída
  do gancho vai junto do resultado e o resultado conta como erro; ao concluir, a resposta
  volta ao modelo com a saída (até 3 vezes). Sem `bloquear`, a falha só vai junto do
  resultado e fica no passo.
- Nos argumentos, `{{ferramenta}}` vira o nome da chamada e `{{resposta}}` a resposta final.
- Cada passo guarda os ganchos que rodaram em `detalhe.ganchos`; os de conclusão ganham um
  passo `ganchos.ao_concluir`. No máximo 16 ganchos por bot.

### Piso de design (`design.conferir`)

`design.conferir` confere as páginas HTML/CSS do espaço, na linha do Hallmark, em três níveis:

- **Piso** (nunca se libera): contraste abaixo de 4,5:1, foco invisível (`outline: none` sem
  `:focus-visible`), animação sem `prefers-reduced-motion`, página sem viewport ou sem `lang`,
  imagem sem `alt`, campo sem rótulo.
- **Reflexo** (vícios de página gerada por IA): gradiente roxo-azul, caixa alta espaçada,
  `transition: all`, formulário sem envio, `width: 100vw`.
- **Acabamento**: cores soltas sem tokens (`--cor`).

Reflexo e acabamento se liberam com `ignorar: [{regra, motivo}]`. A saída traz `passou` e os
achados com arquivo e linha, então a ferramenta serve de gancho que barra a resposta:

```toml
[[ganchos]]
quando = "ao_concluir"
executar = "design.conferir"
argumentos = { caminho = "site" }
bloquear = true
```

### Laço "testa, corrige, testa" e revisão do diff

A seção `[programador]` do `bot.toml` liga o laço e a revisão:

```toml
[programador]
testar = "testes.rodar"      # ou "testes.rodar_isolado"
max_rodadas = 3              # padrão 3, no máximo 10
revisar_edicoes = true       # cada edição pede aprovação com o diff
```

- Com `testar`, a resposta final só é aceita depois de os testes passarem. Se o agente editou
  arquivos e quer terminar, o zylos roda a ferramenta de `testar` sozinho; se falhar, a saída
  volta ao modelo com o pedido de corrigir. Sem edição desde a última falha, o modelo recebe um
  lembrete em vez de outra rodada igual. Depois de `max_rodadas`, a resposta é aceita como está.
- A rodada automática respeita as regras de `[aprovacao]`: se a ferramenta pede aprovação, a
  execução pausa como qualquer outra chamada. A aprovação vale para as rodadas seguintes da
  mesma chamada.
- Se o modelo já rodou os testes e passaram, o laço não roda de novo.
- `arquivos.escrever` e `arquivos.editar` devolvem o diff unificado (formato do `git diff`) em
  `dados.diff`, e a linha do tempo do cockpit mostra o diff colorido em cada passo.
- Com `revisar_edicoes`, as duas ferramentas entram em `[aprovacao] sempre`. O pedido de
  aprovação traz `previas` (id da chamada → diff calculado sem gravar nada), e o cockpit mostra
  o diff antes de a pessoa aprovar. O evento AG-UI `zylos.aprovacao_pendente` leva o mesmo campo.

`testes.rodar_isolado` roda os testes no sandbox do F17 (contêiner sem rede, o espaço em
`/work`). Como o código do repositório não roda nesta máquina, não pede aprovação. Precisa de
Docker ou Podman; o WASM não roda Bash. Sem `pytest` no contêiner, os testes Python caem no
`python3 -m unittest discover`.

O benchmark `docs/benchmarks/bugs-semeados` tem 10 bugs num pacote Python com testes
`unittest`. `cargo run -p zylos-e2e --example bench_bugs -- ghostcli <modelo>` conserta cada um
numa cópia com o modo programador, aprova as edições conferindo a prévia e verifica que o teste
do bug e a suíte inteira passam e que nada em `tests/` mudou. O workflow "Benchmark do agente de
código" roda isso no runner do PC. A delegação para Claude Code ou Codex é do F27B.
