### 2026-12-08 — Correções achadas no aceite com modelo real (rodada 1)

Defeitos que a rodada de aceite com modelo real achou (registro completo no PR da rodada, o
#210). Cada correção foi conferida de novo no
mesmo PC, com modelo real (NVIDIA Nemotron), depois do teste automático.

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.8 / F40.3 | Tarefa cumprida terminava `falhou / sem_evidencia`: o aviso da verificação antes de encerrar entra como fala da pessoa e o juiz só olhava as chamadas depois dele | As notas do próprio laço (verificação, antes de encerrar, objetivo, conselho, formato, aviso) não abrem turno novo para o juiz | `cargo test -p zylos-agente --lib aviso_antes_de_encerrar` (mordida: com a regra antiga falha na asserção da escrita, sha conferido antes e depois); com modelo real o pedido com `--objetivo` terminou `concluida` |
| 37.11 | `/comando` do usuário só expandia no cockpit; `zylos -p`, canais e ACP mandavam o `/nome` cru ao modelo | `POST .../executar` expande os comandos do bot e da casa com a mesma regra do cockpit | `cargo test -p zylos-gateway --lib comandos_api` (4 ok); `zylos -p "/sauda Ana"` devolveu o texto do comando |
| 27.14 / 27.10 | No Windows o Codex do npm (`codex.cmd`) não era achado (`program not found`) | O caminho padrão de `claude` e `codex` varre o PATH na ordem do `PATHEXT` | `cargo test -p zylos-ferramentas --lib programa_padrao`; `zylos doutor` mostra `codex-cli 0.147.0: pronto` |
| 27.21 | No ACP o raciocínio do modelo saía como `agent_message_chunk` e a resposta final repetia | Raciocínio vai como `agent_thought_chunk`; o texto da resposta não inclui as partes `raciocinio` | `cargo test -p zylos-cli raciocinio_nao_vira_resposta`; prompt ACP real mandou um pensamento e um só `144` |
| 37.20 | Linhas `mensagem` do `--saida fluxo` vinham sem o texto | Campo `texto` em cada linha (sem o raciocínio) | `zylos -p ... --saida fluxo` traz `"texto":"pronto"` |
| F22 (RAG) | Com um ambiente sem a casa, a pasta dos modelos de embedding virava `.zylos\modelos` relativo à pasta atual | Cai na casa do processo antes do caminho relativo | `cargo test -p zylos-rag --lib pasta_padrao` |

Clippy `-D warnings` limpo em zylos-rag, zylos-ferramentas, zylos-cli e zylos-gateway (todos os
alvos) e na lib do zylos-agente. Rust: ok.

#### Rodada 2 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.14 | No Windows `testes.rodar` num projeto npm dava "program not found" (`npm` é `npm.cmd`); a prévia do app (`npm run dev`) tinha o mesmo problema | `NPM` = `npm.cmd` no Windows; `pytest` usa `python` no Windows (o `python3` costuma ser o atalho da loja) | `cargo test -p zylos-ferramentas --lib descobre_o_corredor` e `previa`; com modelo real, `testes.rodar` foi para o fundo e terminou com `FIM-LENTO`, código 0 |
| F40.4, F40.10, F40.12 | Memória experiencial, catálogo da memória e limites do ambiente nunca chegavam ao modelo nas execuções do gateway (só `Agente::executar` chamava esses passos; o gateway usa `executar_existente`) | `executar` passa a chamar `executar_existente`, que faz os três passos | `cargo test -p zylos-agente --test laco limites_do_ambiente` (mordida: sem a correção os dois falham; sha conferido antes e depois); pelo eco, o pedido ao provedor passou a levar o bloco `[limites do ambiente]` |

#### Rodada 3 (mesmo dia)

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 30.10 | O benchmark `11_codigo_modo` "completo" (padrão de 20 tarefas) media só 17: `20.div_ceil(3)` = 7 cortava 3 das 10 tarefas de vários passos | Com 20 ou mais, roda todas | Depois da correção, as tarefas 13, 14 e 15 rodaram com o modelo real nos dois modos |

#### Code mode só quando a execução pede (30.10, decisão do dono em 2026-12-08)

**Quando compensa** (58 pares tarefa × modelo das medições com Nemotron Lightning, Super e
Ultra): o programa sempre visível gastou de +18% a +24% de tokens em todas as tarefas com até 10
chamadas pequenas (resultados de menos de 1.000 caracteres) e economizou de 62% a 97% quando
apareceram resultados grandes (páginas de catálogo de mais de 15.000 caracteres) ou mais de 10
chamadas. A regra implementada: `programa.*` fica fora da lista do modelo até um resultado de
ferramenta com 8.000 caracteres ou mais, ou 12 chamadas de ferramenta; quando liga, o modelo
recebe um aviso e fica ligado até o fim (estado na execução, sobrevive à compactação).
`modo = "auto"` passa a ser isso; `"sempre"` não muda.

**Medida de novo** (`11_codigo_modo`, 20 tarefas, 3 modos; Nemotron 3.5 Lightning completo):

| Grupo | Modo | Acerto | Tokens | Voltas | Tempo |
|---|---|---|---|---|---|
| um passo | direto | 5/5 | 7152 | 2 | 2,1 s |
| | sempre | 5/5 | +21% | +0% | +60% |
| | **sob demanda** | 5/5 | **+0%** | +0% | −1% |
| vários passos | direto | 9/10 | 23454 | 6 | 6,9 s |
| | sempre | 9/10 | +8% | −8% | +6% |
| | **sob demanda** | 8/10 | **−26%** | **−25%** | +17% |
| dados grandes | direto | 3/5 | 81529 | 10 | 42,1 s |
| | sempre | 4/5 | −17% | −10% | −28% |
| | **sob demanda** | 4/5 | **−51%** | **−30%** | **−45%** |

Com o Nemotron Ultra (um passo e vários passos medidos antes do limite de taxa da NVIDIA): um
passo +0% de tokens no sob demanda (contra +21% no sempre), vários passos −4% com 10/10 de
acerto. Os dados grandes com Ultra e Super pararam no limite de taxa da NVIDIA (HTTP 429) e
ficam para outra medição.

Contra a meta da F30: **um passo cumpre** (+0%, meta até +10%); **dados grandes cumpre** no
Lightning (−51% de tokens, −30% de voltas, −45% de tempo, acerto 4/5 contra 3/5); vários passos
melhora (−26% de tokens, −25% de voltas) mas não chega aos −50%.

Testes: `cargo test -p zylos-agente --lib programa_sob_demanda` e `--test programa
programa_sob_demanda_so_aparece_quando_a_execucao_pede` (mordida: sem o filtro, o teste falha em
"antes de qualquer sinal, sem programa"). Revisão independente (Nemotron Ultra): o apontamento
de que a compactação podia esconder o programa de novo foi aceito e corrigido (estado
`programa_ligado` na execução); os demais não se aplicavam (limiares não são configuráveis
pelo operador).

#### Benchmark do code mode com os 10 modelos da GhostCLI (2026-12-09)

`11_codigo_modo`, 20 tarefas, 1 repetição, 3 modos (direto, programa sempre visível, sob demanda),
cada modelo da lista atual da GhostCLI. Total de tokens de entrada das 20 tarefas:

| Modelo | Direto (mil tokens) | Sempre | Sob demanda |
|---|---|---|---|
| claude-opus-5-5 | 604 | 273 (-55%) | 487 (-19%) |
| claude-sonnet-5 | 1065 | 250 (-77%) | 356 (-67%) |
| claude-sonnet-5-5 | 673 | 270 (-60%) | 381 (-43%) |
| claude-fable-5.2 | 597 | 261 (-56%) | 423 (-29%) |
| z-ai/glm-5.3 | 610 | 250 (-59%) | 319 (-48%) |
| z-ai/glm-5.3-flash | 432 | 285 (-34%) | 449 (4%) |
| tencent/Hy4-preview | 864 | 297 (-66%) | 522 (-40%) |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | 640 | 264 (-59%) | 467 (-27%) |
| XiaomiMiMo/MiMo-V2.6-Pro | 626 | 308 (-51%) | 424 (-32%) |
| gpt-6-astra | 496 | 277 (-44%) | 379 (-24%) |

Por grupo (variação contra o direto, mediana):

| Modelo | Grupo | Acerto direto / sempre / sob demanda | Tokens sempre | Tokens sob demanda | Tempo sob demanda |
|---|---|---|---|---|---|
| claude-opus-5-5 | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -15% |
| claude-opus-5-5 | vários passos | 8/10 / 8/10 / 9/10 | +16% | +1% | +19% |
| claude-opus-5-5 | dados grandes | 3/5 / 5/5 / 5/5 | -83% | -50% | -14% |
| claude-sonnet-5 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -21% |
| claude-sonnet-5 | vários passos | 7/10 / 10/10 / 10/10 | -16% | +0% | -4% |
| claude-sonnet-5 | dados grandes | 4/5 / 5/5 / 5/5 | -83% | -56% | -34% |
| claude-sonnet-5-5 | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -2% |
| claude-sonnet-5-5 | vários passos | 9/10 / 9/10 / 10/10 | +15% | -1% | +11% |
| claude-sonnet-5-5 | dados grandes | 5/5 / 5/5 / 5/5 | -83% | -52% | +21% |
| claude-fable-5.2 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -41% |
| claude-fable-5.2 | vários passos | 9/10 / 9/10 / 10/10 | +13% | -1% | +2% |
| claude-fable-5.2 | dados grandes | 4/5 / 5/5 / 4/5 | -83% | -62% | -39% |
| z-ai/glm-5.3 | um passo | 5/5 / 5/5 / 5/5 | +17% | +0% | -52% |
| z-ai/glm-5.3 | vários passos | 9/10 / 9/10 / 8/10 | -14% | -25% | -22% |
| z-ai/glm-5.3 | dados grandes | 5/5 / 5/5 / 5/5 | -86% | -75% | -35% |
| z-ai/glm-5.3-flash | um passo | 5/5 / 5/5 / 5/5 | +17% | +0% | +120% |
| z-ai/glm-5.3-flash | vários passos | 8/10 / 10/10 / 9/10 | +18% | 0% | -6% |
| z-ai/glm-5.3-flash | dados grandes | 4/5 / 5/5 / 5/5 | -54% | -24% | -49% |
| tencent/Hy4-preview | um passo | 5/5 / 5/5 / 5/5 | +15% | 0% | -78% |
| tencent/Hy4-preview | vários passos | 8/10 / 8/10 / 8/10 | +17% | +1% | +25% |
| tencent/Hy4-preview | dados grandes | 4/5 / 5/5 / 5/5 | -69% | +2% | -11% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | +78% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | vários passos | 9/10 / 9/10 / 9/10 | +16% | +0% | -7% |
| deepseek-ai/DeepSeek-V4.1-Flash-1017 | dados grandes | 5/5 / 5/5 / 5/5 | -89% | -20% | -71% |
| XiaomiMiMo/MiMo-V2.6-Pro | um passo | 5/5 / 5/5 / 5/5 | +16% | +0% | -10% |
| XiaomiMiMo/MiMo-V2.6-Pro | vários passos | 7/10 / 9/10 / 9/10 | +55% | +36% | +2% |
| XiaomiMiMo/MiMo-V2.6-Pro | dados grandes | 4/5 / 5/5 / 5/5 | -83% | -64% | -34% |
| gpt-6-astra | um passo | 5/5 / 5/5 / 5/5 | +16% | 0% | +108% |
| gpt-6-astra | vários passos | 8/10 / 8/10 / 9/10 | -20% | +0% | +104% |
| gpt-6-astra | dados grandes | 5/5 / 5/5 / 5/5 | -82% | -48% | -8% |

claude-opus-5-5: acerto direto 16/20, sempre 18/20, sob demanda 19/20
claude-sonnet-5: acerto direto 16/20, sempre 20/20, sob demanda 20/20
claude-sonnet-5-5: acerto direto 19/20, sempre 19/20, sob demanda 20/20
claude-fable-5.2: acerto direto 18/20, sempre 19/20, sob demanda 19/20
z-ai/glm-5.3: acerto direto 19/20, sempre 19/20, sob demanda 18/20
z-ai/glm-5.3-flash: acerto direto 17/20, sempre 20/20, sob demanda 19/20
tencent/Hy4-preview: acerto direto 17/20, sempre 18/20, sob demanda 18/20
deepseek-ai/DeepSeek-V4.1-Flash-1017: acerto direto 19/20, sempre 19/20, sob demanda 19/20
XiaomiMiMo/MiMo-V2.6-Pro: acerto direto 16/20, sempre 19/20, sob demanda 19/20
gpt-6-astra: acerto direto 18/20, sempre 18/20, sob demanda 19/20

**Leitura:** o sob demanda cumpre o que prometeu nas tarefas de um passo (0% contra +15% do
sempre, em todos os modelos) e empata nas de vários passos, mas **nas de dados grandes deixa
muito na mesa**: o sempre economiza de 54% a 89%, o sob demanda de 20% a 75% (o Hy4 até gasta
+2%), porque só liga depois de ler a primeira página grande, que continua no contexto nas voltas
seguintes. Somando as 20 tarefas, o sempre gastou menos que o sob demanda em todos os 10 modelos
(−34% a −77% contra +4% a −67%). Com esta mistura de tarefas, o ganho de ~1.000 tokens por
tarefa simples não paga os 20 a 60 mil a mais de cada tarefa de dados grandes. Decisão aberta
para o dono (ver o PR).

**Decisão do dono (2026-12-09): opção 2, code mode sempre visível.** O gateway deixou de usar o
sob demanda; `modo = "auto"` volta a mostrar `programa.*` desde a primeira volta. A variante sob
demanda continua na biblioteca e no benchmark (modo `sob_demanda`) para nova medição.
