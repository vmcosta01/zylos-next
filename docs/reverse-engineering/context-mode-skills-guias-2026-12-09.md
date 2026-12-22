# context-mode, skills de prompt, guias do Notion e checklist dos 7 testes — o que o zylos deve aproveitar

Data: 2026-12-09. Fontes lidas: mksglu/context-mode (código @143b33c, licença Elastic-2.0), Liamrjohnston/hook-master-skill e follow-up-master-skill (MIT), guias TRIM, TEAM e WARM no Notion, PDF "The 7-Test Checklist" (Algo Operator). affectui.com já foi analisado na rodada de 03/12 (F38), não repeti.

Revisão: Opus 5.5 (12 apontamentos, todos aplicados) e GLM-5.3 (duplicações com o plano: 44.3, 44.4, 44.5, 44.10 e 44.11 foram marcados como extensão de itens existentes).

Método: o código foi lido por modelos da GhostCLI (GPTAstra para índice/busca/compactação e ferramentas/ganchos, GLM-5.3 para política/adaptadores e para as skills). A comparação com o zylos foi feita pelo GPTAstra e conferida por grep no master (800fd47) e nos PRs abertos #171 (F39 grupo A) e #222 (F43). Achados brutos: `docs/reverse-engineering/context-mode-achados-2026-12-09.md`.

## Resumo em 5 linhas

1. O context-mode faz no Claude Code o que o zylos já começou a fazer por dentro: saída grande de ferramenta vai para um depósito e o modelo recebe só um pedaço (zylos: `ccr.rs` + `contexto.recuperar`, F39.18 `contexto.recuperar_faixa`, F40.4 cabeça+cauda, F39.24 fidelidade da compactação).
2. O que ele tem e o zylos não: **busca ranqueada em tudo o que já saiu na sessão** (SQLite FTS5 + trigram + correção de digitação), **trechos literais escolhidos pelo pedido**, **resumo de JSON/log grande mostrando só o que é raro**, **estado determinístico de 2 KB depois da compactação** e **lembrança "empurrada" no próximo pedido**.
3. As duas skills de prompt não servem pelo assunto (vídeo curto e vendas), mas o **método de escrita** delas é bom e barato de copiar para as skills do zylos.
4. O guia "Team Folder" traz um formato de resumo diário que o zylos ainda não tem: **a quem eu devo / o que espera minha decisão / o que mudou, cada item com a fonte**.
5. O PDF dos 7 testes é sobre trading, mas as regras valem para os laços de melhoria do zylos (F33, F36, F43): **fatia de teste selada aberta uma vez, contar quantas variantes foram tentadas, vizinhos também precisam funcionar, conferir em outro conjunto**.

## O que o zylos já tem (não propor de novo)

| Ideia do context-mode | No zylos |
| --- | --- |
| Saída grande guardada sem perda, modelo pede trechos | `crates/zylos-agente/src/ccr.rs` (`contexto.recuperar` com `de/ate` e `busca` dentro de um depósito) |
| Ler de volta por faixa o que foi podado | F39.18 `arquivo_contexto.rs`, `contexto.recuperar_faixa` (PR #171) |
| Observação antiga vira começo + fim | F40.4 `observacoes.rs` |
| Compactação que não inventa | F39.24 `fidelidade.rs` (PR #171); F39.25 planejado |
| Gancho que falha não derruba o laço | `zylos-ganchos` (`se_falhar`), F37.3, F39.52 |
| Handoff em disco sem modelo na compactação | C10 planejado (F31/F20) |
| Contar custo/tokens real | 25.2, F39.45 |
| Doutor | `zylos doutor` (17.8, 28.10) |
| Cortar skills sem uso | curador com contadores (32.6, F40.10) |

## O que falta (proposta F44, 12 itens)

Prioridade: P0 = muda o dia a dia já; P1 = importante; P2 = depois.

| Item | O que fazer | Por que | De onde | Prioridade |
| --- | --- | --- | --- | --- |
| 44.1 | **Busca ranqueada em tudo o que saiu na sessão.** Todo depósito do CCR, arquivo podado (F39.18) e página lida passa a ser indexado num SQLite FTS5 por execução (`unicode61 remove_diacritics 2`, o mesmo do `zylos-rag/src/indice.rs`) + tabela trigram para nomes de função, caminhos e pedaços de palavra. Ferramenta `contexto.buscar {consultas[], escopo: execucao/projeto, depois?}` devolve 5 trechos por consulta (como o context-mode; configurável) com paginação, objetos JSON inteiros quando a fonte é JSON, e, sem resultado, diz em que escopo e quantas fontes procurou. Só quando não acha nada tenta corrigir digitação (vocabulário da própria tabela FTS5, distância ≤ 2 em palavras ≥ 5 letras). Tokenizador sem o `porter` do context-mode, que só serve para inglês. Antes de indexar, o texto passa pelo mesmo filtro de segredos do egress, para a busca nunca devolver chave ou senha em trecho literal. Fusão das listas por RRF (k = 60), a sessão atual antes da antiga. Os depósitos deixam de expirar em 30 min enquanto a execução existir | Hoje o modelo só acha um trecho se lembrar a chave do depósito; depois de compactar, perde o caminho. Com busca, encontra "aquele erro de ontem" por palavras | context-mode `store/fts.ts`, `schema.ts` | P0 |
| 44.2 | **Trecho literal escolhido pelo pedido.** Quando uma saída passa de 16 KB, além da visão cabeça/cauda do CCR, mostrar os 1-3 blocos que mais casam com a intenção do passo (palavras do último pedido do usuário + campo opcional `intencao` em `codigo.executar`, `comando.executar` e `arquivos.ler` sem faixa). Trecho sempre literal: a janela é escolhida entre blocos inteiros por BM25 (k1 = 1,2, b = 0,75; nomes de função e caminhos pesam 2), prosa ≤ 800 B, código ≤ 2 KB com "[linhas a-b de N]" | O pedaço que importa costuma estar no meio, e cabeça+cauda não o mostra | `tools/execute.ts`, `store/snippet.ts`, "askedWords" | P0 |
| 44.3 | **Fatiamento que respeita a estrutura (amplia o 22.4, não é item à parte no RAG).** Pedaços de até 4 KB. Markdown nunca corta título (cada pedaço leva o caminho "A > B > C"), bloco de código grande é dividido repetindo a abertura e o fechamento, HTML vira texto legível com tabelas e listas, corte nunca no meio de caractere. Linha de log ou JSON é guardada junto com as linhas-pai da indentação, para a busca devolver a linha com o contexto dela. Usado por 44.1 e pelo RAG | Pedaço sem título ou código quebrado confunde o modelo e a busca | `index/chunk.ts`, `html-text.ts` | P1 |
| 44.4 | **Resumo de forma para JSON e log grandes (vira o jeito de fazer o F39.22).** Lista JSON com ≥ 20 objetos parecidos ou log repetitivo vira: cabeçalho com contagens ("1.240 linhas, 1.198 iguais ao modelo X") + só as linhas raras e os extremos numéricos. Entra como um modo do CCR e alimenta a bateria adversarial do F39.22 | Em log de teste, 99% é ruído igual; o erro é a linha diferente | `index/shape.ts` (minerador estilo Drain) | P1 |
| 44.5 | **Estado de 2 KB depois da compactação, sem modelo (é o C10 detalhado, não item novo).** Ao compactar, montar um bloco determinístico com: último pedido do usuário (sempre), erros ainda abertos (cada chamada ganha uma chave canônica: ferramenta + argumentos normalizados, sem espaços extras nem caminhos relativos; o erro some quando a mesma chave passa depois), arquivos editados com contagem, decisões (a última vence), fontes indexadas. Pontuação simples (erro 900, pedido 500, edição 400, índice 200, cai pela metade a cada 4 turnos). Linha maior que 640 B vira ponteiro para `contexto.recuperar`. Nunca corta no meio. Implementa o C10 | O modelo volta da compactação sabendo onde estava sem pagar um resumo, e o mesmo histórico dá sempre o mesmo bloco (testável) | `compaction/candidates.ts`, `score.ts`, `render.ts` | P1 |
| 44.6 | **Lembrança empurrada no próximo pedido.** Depois de uma compactação, a cada novo pedido do usuário buscar (44.1) no histórico anterior as linhas que casam com o pedido e injetar só as que passam de uma nota mínima (calibrada no conjunto de aceite, começando no percentil 75 das notas), cada linha no máximo uma vez por execução, para não repetir o que já voltou ao contexto | O modelo raramente pede memória por conta própria (o próprio F40.10 mede isso); empurrar resolve sem custo de modelo | `compaction/recall.ts` | P1 |
| 44.7 | **Painel de economia por ferramenta.** Para cada ferramenta e cada subagente: bytes produzidos, bytes que foram ao modelo, diferença, em tokens aproximados e em dinheiro. Aparece no rastro, no cockpit e no `zylos doutor`. Recorte por ferramenta do que o F39.45 mede no total | Mostra onde o contexto vaza e é a régua dos aceites de 44.1-44.6 | `tools/stats.ts` | P1 (a contagem de bytes vem antes de 44.1; a tela pode vir depois) |
| 44.8 | **Aposta perdida.** Se o modelo precisou paginar uma saída compactada para achar o que queria, a próxima leitura igual na mesma execução vem inteira | Evita o vai e vem de 3-4 chamadas quando a compactação errou o pedaço | ADR-0027, `store/lost-bet.ts` | P2 |
| 44.9 | **Regras de escrita de skill, conferidas por teste.** O lint de skills do `zylos-skills` passa a cobrar: regras invioláveis no topo, passo final de autoconferência, rótulo de origem para todo número ("(seu)", "(estimativa)", "[a preencher]"), arquivos de referência separados (exemplo trabalhado, casos de borda, créditos com licença). Skills de diagnóstico usam um conjunto fechado de causas, cada uma com sinais, ação e o que evitar, e exigem citação literal como prova | Skill bem escrita erra menos e não inventa dado; vira regra objetiva em vez de gosto | hook-master e follow-up-master (MIT) | P2 |
| 44.10 | **Formato fixo para o conselho da 34.11.** Fluxo reutilizável: N revisores com papéis fixos dão veredito com citação exata, depois um "conselho" devolve exatamente 3 mudanças ranqueadas com antes/depois, custo e "o que não fazer". Usa modelos diferentes da GhostCLI para os papéis (regra do projeto: revisor ≠ autor) | Dá forma fixa às revisões de várias lentes que o zylos já faz (F42, lotes da fila), e a saída fica comparável | viewer-panel + the-council | P2 |
| 44.11 | **Resumo "o que precisa de mim" em três listas (formato novo para o 31.6 e a tela da F43).** No resumo diário e na volta do usuário (F31.6, tela "precisa de você" da F43): a quem eu devo resposta, o que espera minha decisão, o que mudou; no máximo 5 por lista, cada item com link da fonte, conferindo respostas para não listar o que já foi feito; nunca envia nada sozinho | Formato curto que se lê em 30 segundos e que se confere pela fonte | TEAM Folder, skill /catch-up | P1 |
| 44.12 | **Portão anti-sorte nos laços de melhoria** (F33, 34.18, F36, F43 43.14): (a) separar uma fatia de casos selada que só é aberta uma vez, no fim, e registrar quando abriu; (b) registrar quantas variantes foram tentadas e exigir ganho maior quanto mais tentativas; (c) um ajuste só vale se os vizinhos (parâmetro um pouco acima e abaixo) também melhorarem; (d) conferir o ganho num segundo conjunto de tarefas antes de manter; (e) reamostrar os casos (bootstrap, 1.000 reamostras com semente fixa) e decidir pelo pior cenário provável (percentil 10 da melhora), não pela média; (f) a melhora tem que sobreviver com o custo em tokens contado 1,5 vez (o teste 4 do PDF); (g) melhora grande demais de uma vez dispara auditoria antes de aceitar. Complementa 36.1-36.3 e 43.15, que já cuidam de seletor cego, gabarito isolado e medição selada | Laço que testa 1.000 variantes sempre acha uma que "funciona" por sorte; o autor do PDF viu 1 estratégia aprovada falhar em 28 de 28 mercados. Isso fecha a porta para o zylos "aprender" ruído | PDF dos 7 testes (todos) | P1 |

Ficaram de fora de propósito: os bloqueios de leitura grande do context-mode (o zylos controla as próprias ferramentas e o CCR já resolve), o aviso de atualização do Team Folder (o desktop já tem atualizador), o spool de escrita quando o SQLite está ocupado (o zylos já usa `busy_timeout` em 4 lugares; só vale se aparecer erro real), e expor 44.1 para Claude Code e Codex pelo `zylos mcp` (bom, mas depois de 44.1 provar ganho).

## Ordem sugerida

44.1 e 44.2 primeiro (juntos, mesmo crate, ~5 dias), depois 44.3 e 44.4 (~3 dias), 44.5 e 44.6 (~4 dias, fecham o C10), 44.12 (~3 dias, antes do laço noturno da F43 rodar de verdade), 44.11 (~2 dias), e por fim 44.7-44.10 (~4 dias). Total ~21 dias de trabalho.

## Aceite (como saber que deu certo)

- 44.1/44.2: numa execução longa gravada, 20 perguntas sobre saídas antigas; o modelo acha o trecho certo em ≥ 18 com ≤ 2 chamadas, e os tokens enviados caem ≥ 30% contra o master.
- 44.4: log de 5.000 linhas com 3 erros diferentes: o resumo mostra os 3 erros e cabe em 2 KB.
- 44.5: o mesmo histórico gera o mesmo bloco byte a byte; depois de compactar, o modelo continua a tarefa sem reler arquivos já editados em ≥ 8 de 10 execuções.
- 44.12: 40 casos com semente fixa; propositor falso que só gera ruído (variação de ±5% na nota): nenhuma "melhora" aceita em 50 rodadas; uma melhora real semeada de +15% é aceita em ≥ 9 de 10 rodadas.
- 44.5 medido com 44.6 desligado, para saber quanto cada um ajuda.

## Licença

context-mode é Elastic-2.0: pode-se estudar e reimplementar as ideias; não se copia o código nem se oferece como serviço hospedado. Tudo acima é reescrita própria em Rust. As skills são MIT; os padrões de escrita entram com crédito em `docs/creditos`.
