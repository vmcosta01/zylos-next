### 2026-12-08 — Correções achadas no aceite com modelo real (rodada 1)

Defeitos que a rodada de aceite com modelo real achou (registro completo no PR da rodada, o
#210). Cada correção foi conferida de novo no
mesmo PC, com modelo real (NVIDIA Nemotron), depois do teste automático.

| Item | Defeito | Correção | Evidência |
|---|---|---|---|
| 37.8 / F40.3 | Tarefa cumprida terminava `falhou / sem_evidencia`: o aviso da verificação antes de encerrar entra como fala da pessoa e o juiz só olhava as chamadas depois dele | As notas do próprio laço (verificação, antes de encerrar, objetivo, conselho, formato, aviso) não abrem turno novo para o juiz | `cargo test -p zylos-agente --lib aviso_antes_de_encerrar` (mordida: com a regra antiga falha na asserção da escrita, sha conferido antes e depois); com modelo real o pedido com `--objetivo` terminou `concluida` |
| 37.11 | `/comando` do usuário só expandia no cockpit; `zylos -p`, canais e ACP mandavam o `/nome` cru ao modelo | `POST .../executar` expande os comandos do bot e da casa com a mesma regra do cockpit | `cargo test -p zylos-gateway --lib comandos_api` (4 ok); `zylos -p "/sauda Victor"` devolveu o texto do comando |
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
