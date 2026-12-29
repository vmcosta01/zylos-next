# Code mode: o bot escreve um programa em vez de chamar ferramenta por ferramenta

Normalmente o modelo chama uma ferramenta, lê o resultado inteiro, chama a próxima, e assim
por diante. Cada resultado intermediário passa pelo contexto e custa tokens e uma volta do
modelo. No **code mode** (F30) o modelo escreve um programa curto, em JavaScript ou Python,
que chama as ferramentas como funções. O zylos roda o programa num sandbox sem rede, e só o
resultado final volta para o modelo.

```js
const pags = await Promise.all(urls.map(url => zylos.web.ler({ url })));
const precos = pags.map(p => p.texto.match(/R\$ ?([\d.,]+)/)?.[1]).filter(Boolean);
return { fontes: pags.length, precos };
```

```python
pags = zylos.paralelo([zylos.web.ler.pedido(url=u) for u in urls])
resultado = {"fontes": len(pags), "maior": max(len(p["texto"]) for p in pags)}
```

A ideia é a mesma de três referências:

- o [Strands CodeAct da AWS](https://builder.aws.com/content/3GX0kIJThfb93iJIQ7eGG4nh2Zx/introducing-strands-code-agent-codeact-as-the-action-paradigm-for-strands-agents), que mediu −78% de tokens de entrada e menos da metade do tempo num benchmark de dados;
- o [Code Mode da Cloudflare](https://blog.cloudflare.com/code-mode/);
- o ["code execution with MCP" da Anthropic](https://www.anthropic.com/engineering/code-execution-with-mcp), que mostrou um caso de 150 mil para 2 mil tokens.

## Como ligar

No `bot.toml`:

```toml bot
[codigo_modo]
modo = "auto"        # "auto" (padrão), "sempre" ou "nunca"
tempo_s = 30         # tempo do programa, sem contar as ferramentas (1 a 300)
max_chamadas = 50    # chamadas de ferramenta por programa (1 a 500)
```

- `auto` liga o code mode quando o modelo chama ferramentas de forma nativa e o provedor não é
  local (`ollama`, `llamacpp`, `lmstudio`, `jan`, `localai`, `vllm`, `gpt4all`). Ligado, o
  programa fica visível desde a primeira volta, mesmo quando o bot tem mais de 16 ferramentas
  e as outras categorias ficam fechadas em `ferramentas.abrir` (`docs/agente.md`, "Economia de
  tokens").
- **Por que sempre visível (decisão de 2026-12-09):** a descrição da ferramenta custa ~1.300 a
  1.500 tokens por pedido (+15% numa tarefa de um passo). Uma variante "sob demanda", que só
  mostrava o programa depois de um resultado de 8.000 caracteres ou de 12 chamadas, zerou esse
  custo, mas nos 10 modelos da GhostCLI gastou mais no total das 20 tarefas do benchmark: ela
  só ligava depois de ler a primeira página grande, que continuava no contexto. A variante
  segue na biblioteca (`Agente::com_programa_sob_demanda`) e no benchmark (modo
  `sob_demanda`), para medir de novo quando mudar. Esses números são de antes da economia de
  tokens (F25.2), que manda só a primeira frase da descrição: `programa.executar` e
  `programa.api` somam hoje cerca de 180 tokens por pedido (contados com o tokenizador do
  GPT-4o).
- **Medida de 2026-12-22, já com a economia de tokens** (4 modelos, 20 tarefas): o acerto foi
  de 80/80 com o code mode visível contra 66/80 no direto, com a diferença toda em dados
  grandes (20/20 contra 6/20). Os tokens enviados subiram de 9% a 24% contra o direto, em
  parte porque muitas execuções diretas pararam no teto de custo. Veja o registro do PR 476.
- `programa.*` em `[ferramentas] negadas` também desliga o code mode.

Com o code mode ligado, o bot ganha duas ferramentas:

| Ferramenta | O que faz |
|---|---|
| `programa.executar` | roda `{ linguagem: "javascript" \| "python", codigo }`. A descrição lista os namespaces disponíveis (`web (3), mcp.github (12)…`). |
| `programa.api` | sem argumentos, lista os namespaces; com `namespace` (ex.: `mcp.github`), devolve as assinaturas tipadas em TypeScript ou em Python (`linguagem`). |

As assinaturas são geradas dos esquemas JSON das ferramentas, inclusive das que vêm de
servidores MCP (`mcp.<servidor>.<ferramenta>` vira `zylos.mcp.<servidor>.<ferramenta>`).

## Modelos ajudantes (GhostCLI e outros) de dentro do programa

O programa pode consultar um modelo barato, por exemplo um da GhostCLI, para resumir,
classificar ou extrair dados em lote. Os modelos permitidos ficam no `bot.toml`:

```toml bot
[modelos]
# Os nomes mudam: veja os de hoje com `zylos-cli provedores modelos ghostcli`.
ajudantes = ["ghostcli/claude-sonnet-5-5"]
```

Com isso, o bot ganha a ferramenta `modelo.perguntar { prompt, sistema?, modelo? }`, que
responde numa volta só, sem ver a conversa nem as ferramentas. Se `modelo` não for passado,
vale o primeiro da lista. A ferramenta funciona direto e de dentro do programa:

```js
const resumos = await Promise.all(paginas.map(p =>
  zylos.modelo.perguntar({ sistema: "Resuma em uma frase.", prompt: p.texto })));
return resumos;
```

Os tokens e o custo de cada pergunta entram na conta da execução e no passo filho, e contam
para o `max_custo_usd`, que é conferido antes da próxima volta do modelo. O `max_chamadas`
do programa limita quantas perguntas um programa faz. O texto passa pelo egress antes de sair. A chave do
provedor fica no gateway, como a do cérebro principal.

Um bot cujo cérebro é a GhostCLI (`provedor = "ghostcli"`) já liga o code mode no modo
`auto`: ela chama ferramentas de forma nativa e não é um provedor local.

## O que o programa pode chamar

As mesmas ferramentas do bot, menos:

- as que pedem aprovação humana (efeito `escrita_externa` e `irreversivel`, ou o que a seção
  `[aprovacao]` mandar). O programa prepara tudo e o modelo chama essa ferramenta direto,
  fora do programa, com o cartão de aprovação de sempre. Com `[aprovacao] nunca` para uma
  ferramenta, ela passa a rodar dentro do programa;
- as internas do laço (`plano.*`, `agente.delegar`, `humano.perguntar`, `programa.*`).

**Cada chamada feita de dentro passa pelo mesmo caminho de uma chamada direta:** esquema,
egress (segredo e dado pessoal bloqueados ou levados para aprovação), a ferramenta e a
evidência no livro. No rastro da execução, cada uma vira um passo filho do passo do programa
(campo `pai`), e o cockpit mostra o código do programa e, abaixo, as chamadas dele. Os
argumentos bloqueados aparecem redigidos. Se o programa usou a rede, o resultado volta
marcado como conteúdo externo, como acontece com `web.*`.

### Documento enorme como variável (68.15)

`documentos.ler` chamado direto traz até 11 mil caracteres por vez. De dentro de um programa, traz de uma vez todas as partes pedidas, sem gastar conversa com o texto:

```js
const t = await zylos.documentos.ler({ caminho: "autos.pdf" });
return t.split("\n").filter(l => /multa di[áa]ria/i.test(l));
```

Lê PDF, DOCX, HTML, planilha e texto de até 200 MB. Num PDF, as páginas vêm separadas por `\f`: `t.split("\f")[7]` é a página 8. O que o programa recebeu conta como lido na conferência da resposta (`docs/agente.md`).

## Como o programa roda

- **Sandbox.** É o executor WASM da F17 (veja `docs/execucao-codigo.md`): QuickJS-ng para
  JavaScript e CPython 3.12 para Python, sem sockets, com só a pasta de trabalho visível como
  `/work`. O sandbox não tem chave nenhuma: as credenciais de MCP e de provedores ficam no
  gateway.
- **Ponte.** Cada `zylos.x.y(args)` vira uma linha JSON-RPC na saída do WASM. O gateway
  executa a chamada e responde pela entrada padrão, que bloqueia até a resposta chegar
  (`crates/zylos-sandbox/src/programa/`).
- **Paralelo.** No JavaScript, as chamadas feitas no mesmo tique (por exemplo, dentro de um
  `Promise.all`) vão num lote só, e o gateway roda o lote em paralelo (até 8 por vez). No
  Python, o lote é `zylos.paralelo([...pedido(...)])`.
- **Tempo.** O tempo das ferramentas não conta no `tempo_s` do programa: um laço infinito
  morre, mas uma busca lenta não. O tempo total (5 min) corta tudo.
- **Limites.** Há um limite de chamadas por programa (`max_chamadas`) e a saída impressa é
  cortada em 16 KB. O valor devolvido é cortado no limite de resultado do bot.
- **Erros.** O erro de uma ferramenta vira a exceção `ErroFerramenta` (com `.ferramenta`). O
  erro que o programa não trata volta para o modelo com a pilha, só com as linhas do programa
  dele e com o número de linha certo.

## O que volta para o modelo

```
Resultado:
{ "fontes": 6, "precos": ["12,90", "13,10"] }
Saída impressa:
parcial 42
(7 chamada(s) de ferramenta, 1 com erro, 840 ms)
```

## Quando usar e quando não usar

O prompt da ferramenta orienta o modelo assim:

- **Uma chamada só:** chamada direta.
- **Várias chamadas, laços, filtros ou dados grandes** (listas, páginas, planilhas): programa.
- **Ação que pede aprovação:** sempre direta, fora do programa.

## Medida

A meta da F30 (em `docs/PLANO-100.md`) é medida pelo exemplo
`11_codigo_modo` (`docs/benchmarks/README.md`, seção "Code mode"):

- tarefas de vários passos e com dados grandes: tokens de entrada −50% ou mais, turnos −30% ou mais e tempo −25% ou mais, sem perder acerto;
- tarefas de um passo: no máximo +10% de tokens.
