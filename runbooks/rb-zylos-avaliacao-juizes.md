# Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-evolucao`, `crates/zylos-avaliacao`, `crates/zylos-skills`, `crates/zylos-sandbox`, `apps/zylos-gateway`, `apps/zylos-cli`

## 1. O que é

O zylos mede se uma mudança ajuda de verdade. Juízes conferem a resposta do agente contra as evidências do que rodou. Um portão de regressão repete casos antigos e barra o que piorou. Um laço de evolução propõe variações, mede cada uma e só aceita a que ganha sem regressão.

O conjunto separado, chamado `heldout`, nunca é mostrado a quem propõe. Ele serve só para a nota final. Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## 2. Nível Júnior: passo a passo

Para rodar o portão de regressão:

1. Abra o terminal na pasta do projeto.
2. Digite `zylos-cli portao rodar`.
3. Aguarde a saída. O comando não usa chave e não usa rede.
4. Se o comando sair com código 1, algum caso falhou. Pare e peça ajuda.
5. Se o comando terminar sem código 1, os casos passaram.

Para ver as skills sugeridas pelo minerador:

1. Digite `zylos-cli eval skills`.
2. Leia a lista. Ela mostra sequências de ferramentas que se repetem.
3. Não aplique nada sem revisar. A sugestão é só uma proposta.

Para rodar um experimento de evolução:

1. Digite `zylos-cli evolucao experimento --alvo <ALVO> --propositor <PROPOSITOR>`.
2. Aguarde a saída. O comando mede o ruído antes, compara cada mudança com o original em rodadas
   sorteadas, mantém só o ganho provado com o mesmo resultado e, no fim, mede o vencedor de novo.
   Se ele disser que a medição varia demais, deixe a máquina livre e rode outra vez.
3. Se algo sair errado, pare e peça ajuda. Não mude o alvo no meio.

Para ver o resumo do dia:

1. Digite `zylos-cli evolucao resumo`.
2. Leia o que mudou sozinho, o que espera aprovação e o gasto.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli portao rodar` | Repete todos os casos de regressão e falha se algum não cumprir o contrato |
| `zylos-cli portao promover --id <ID> --titulo <TITULO>` | Transforma uma execução que falhou em caso de regressão |
| `zylos-cli portao agrupar` | Agrupa execuções que falharam pelo mesmo motivo |
| `zylos-cli eval rodar --bot <BOT> <DATASET>` | Roda um dataset contra um bot |
| `zylos-cli eval otimizar --bot <BOT> --dataset <DATASET>` | Otimiza a `ALMA.md` de um bot num dataset |
| `zylos-cli eval comparar <A> <B>` | Compara dois experimentos lado a lado; diz "incomparável" e o motivo quando a régua (casos, juiz ou amostras) não é a mesma |
| `zylos-cli eval ver <ID>` | Mostra um experimento |
| `zylos-cli eval juiz --juiz <BOT>` | Diz se a nota do juiz concorda com os 👍, 👎 e correções do chat |
| `zylos-cli eval recuperacao` | Confere, sem modelo, se o trabalho anterior volta inteiro à conversa (71.11) |
| `zylos-cli eval datasets` | Lista os datasets |
| `zylos-cli eval skills` | Mostra skills sugeridas pelo minerador |
| `zylos-cli evolucao experimento --alvo <ALVO> --propositor <PROPOSITOR>` | Roda um experimento de evolução, local, sem gateway |
| `zylos-cli evolucao minerar` | Mina falhas repetidas e grava casos herméticos |
| `zylos-cli evolucao rodar` | Roda os casos minerados no zylos de agora, sem gasto |
| `zylos-cli evolucao resumo` | Resumo de um dia: o que mudou, o que espera aprovação, gasto |
| `zylos-cli evolucao propostas` | Propostas, pendentes primeiro |
| `zylos-cli evolucao aprovar <ID>` | Aplica uma proposta pendente |
| `zylos-cli evolucao rejeitar <ID>` | Rejeita uma proposta pendente |
| `zylos-cli evolucao lacos` | Laços de melhoria pausados |
| `zylos-cli evolucao melhorias` | Backlog de melhorias |
| `zylos-cli evolucao abrir-melhoria` | Abre agora o PR rascunho da próxima melhoria |
| `zylos-cli evolucao historico` | Últimos commits do conhecimento |
| `zylos-cli evolucao sessoes` | Lê sessões do Claude Code e do Codex desta máquina, sem rede |
| `zylos-cli banca-juridica --casos <CASOS> --trabalho <TRABALHO> pedidos` | Gera os pedidos para o modelo avaliado |
| `zylos-cli banca-juridica --casos <CASOS> --trabalho <TRABALHO> juiz` | Gera os pedidos para o juiz |
| `zylos-cli banca-juridica --casos <CASOS> --trabalho <TRABALHO> relatorio` | Gera o relatório a partir dos vereditos |
| `zylos-cli rastros exportar <ID>` | Exporta o rastro no formato OTLP/HTTP JSON |
| `zylos-cli rastros listar` | Execuções recentes |
| `zylos-cli rastros ver <ID>` | Os spans de uma execução |
| `zylos-cli rastros trajetorias` | Execuções concluídas como dados de ajuste fino |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_PORTAO_WEBHOOK` | Avisa no canal quando o portão roda no GitHub Actions |
| `ZYLOS_BENCH_SKILLS` | Quantas skills o exemplo 17 testa; ausente pula |
| `ZYLOS_BOT` | Modelo que responde os casos nos exemplos |
| `ZYLOS_BENCH_PROPONENTE` | Escreve as variações no exemplo 17 |
| `ZYLOS_BENCH_JUIZ` | Gera os casos e julga no exemplo 17 |
| `ZYLOS_BENCH_SAIDA` | Saída do exemplo 17, padrão `target/bench-skills.json` |
| `ZYLOS_BENCH_CASOS` | Casos gerados do exemplo 17, padrão `target/bench-skills-casos` |
| `ZYLOS_BENCH_SIMULTANEAS` | Skills ao mesmo tempo no exemplo 17, padrão 4 |
| `ZYLOS_BENCH_K` | Rodadas por caso no exemplo 17, padrão 1 |
| `ZYLOS_ABLACAO_REPETICOES` | Repetições nos exemplos 15 e 16 |
| `ZYLOS_ABLACAO_SAIDA` | Registro JSONL dos exemplos 15 e 16 |
| `ZYLOS_ABLACAO_SEM` | Braços a rodar nos exemplos 15 e 16 |
| `ZYLOS_ABLACAO_CATEGORIAS` | Categorias do exemplo 16 |
| `ZYLOS_F52_AQUECER` | Aquecimento em sombra do exemplo 24, padrão 6 |
| `ZYLOS_F52_REPETICOES` | Repetições do exemplo 24 |
| `ZYLOS_F52_SAIDA` | Saída do exemplo 24, padrão `target/f52-ab.jsonl` |
| `ZYLOS_F52_JUIZ` | Liga ou desliga o juiz no exemplo 24 |
| `ZYLOS_F52_PODA` | Liga ou desliga a poda no exemplo 24 |
| `ZYLOS_F52_FATOS` | Liga ou desliga os fatos no exemplo 24 |
| `ZYLOS_MINIMO_REPETICOES` | Repetições do exemplo 23 |
| `ZYLOS_MINIMO_SAIDA` | Saída do exemplo 23, padrão `target/harness-minimo.jsonl` |
| `ZYLOS_MINIMO_RASTRO` | Rastro do exemplo 23, padrão `target/harness-minimo-pedidos.jsonl` |
| `ZYLOS_MEDICAO_SAIDA` | Entrada do `zylos-medicao sessao` no exemplo 23 |
| `ZYLOS_ANTI_SORTE` | Liga o portão anti-sorte |
| `ZYLOS_JUIZ_IMUTAVEL` | Liga o juiz imutável nas entregas |
| `ZYLOS_CLASSIFICADOR_INJECAO` | Desliga com `0` a segunda checagem de injeção |
| `ZYLOS_GRAVAR_VARREDURA` | Grava o registro de varredura com `1` |
| `ZYLOS_F52_PODA` | `sombra` só anuncia, `0` desliga a poda |

### Rotas

| Rota | Para que serve |
|---|---|
| `POST /api/v1/otimizacoes` | Cria uma otimização de `ALMA.md` |
| `GET /api/v1/otimizacoes` | Lista otimizações |
| `GET /api/v1/otimizacoes/:id` | Mostra uma otimização |
| `POST /api/v1/otimizacoes/:id/aplicar` | Grava a melhor `ALMA.md` no bot |
| `GET /api/v1/skills/sugeridas` | Minerador de skills sobre as execuções do tenant |
| `GET /api/v1/custos` | Bloco `conclusoes` com falsas conclusões |
| `GET /api/v1/execucoes` | Itens com `falsas_conclusoes` |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli portao rodar` sai com código 1 | Algum caso de regressão falhou | Rode de novo para confirmar; se repetir, peça ajuda |
| O juiz não é chamado e vale só o piso heurístico | Disjuntor aberto após 3 falhas seguidas | Aguarde 30 s e rode de novo |
| O portão decide `Indecisivo` | Juiz fora do ar | Rode de novo quando o juiz voltar |
| A otimização não ganha na validação | A variação só ajudou no treino | Rode com mais rodadas ou troque o propositor |
| O selo do `heldout` acusa mudança | Alguém mexeu no conjunto separado por fora | Pare e peça ajuda antes de avaliar |
| O avaliador é recusado | Avaliador `Execucao::Direto` em vez de `Execucao::Sandbox` | Use o `zylos-sandbox` e declare `Execucao::Sandbox` |
| O teste de guarda não morde | A guarda não está protegida por teste | Rode `cargo xtask guardas --rodar` e veja o relatório |
| O avaliador esperado não rodou | `FalhaGate::VerificadorAusente` | Confira se o avaliador foi chamado |
| A medição é incomparável | Régua diferente: hash, motor ou amostra mudaram | Use a mesma régua para comparar |
| O juiz de "preso" não abre | Medida local ainda não mostra espiral de falhas | Deixe rodar; o juiz abre só depois do portão grátis |

## 4. Nível Sênior: decisões, limites e riscos

O portão 33.4 é o laço da 34.18. Um módulo por vez. Zero regressão no conjunto conhecido e no separado. Ganho fora da banda de ruído. Juiz diferente do proponente. Para após 3 rodadas sem ganho.

O minerador 33.5 junta falhas por assinatura. Só grupos com 2 ou mais viram caso. Só falha do harness vira caso. A assinatura decide, por hash, se o caso vai para o conhecido ou para o separado. O separado nunca é mostrado a quem propõe.

O otimizador 25.1e separa treino e validação pela semente. A nota final é a da validação. A `ALMA.md` anterior fica em `ALMA.md.anterior-<data>` ao aplicar. O ganho é em pontos, de 0 a 100.

O seletor cego 36.1 anonimiza os ids. A base fica fora do pool. O avaliador com viés escolhe a cópia em 8 ou mais de 10 no modo aberto e em 2 ou menos de 10 no cego.

A falha do juiz 36.2 não conta como falha do candidato. Juiz fora vira `AvaliadorIndisponivel` e `Decisao::Indecisivo`, sem mexer na paciência.

O isolamento 36.3 usa tripwire no crítico e lista de permissão de variáveis. O avaliador que executa código tem de usar o `zylos-sandbox` e declarar `Execucao::Sandbox`.

O refletor 36.4 grava a lição em `wiki/experiencia/<domínio>.md` no fim de cada laço. As prejudiciais voltam ao proponente.

A conferência contábil 36.6 confere hashes de casos e o relatório. Rótulo repetido ou caso alterado falha.

A superfície editável 36.7 é declarada em TOML. Caminho com `..` ou absoluto é recusado. Id repetido falha.

Os modos 36.8: sequencial além do paralelo em 6 de 20 skills sintéticas; paralelo 50% mais rápido em 16. Falta a rodada com modelos reais no runner do PC.

O disjuntor F39.89 fecha o portão por 30 s após 3 falhas seguidas. O revisor vai para a pessoa. O juiz vale só o piso heurístico. Depois dos 30 s, uma chamada de prova decide.

As ablações F40.11 removem um componente por vez e medem por modelo. Só se conclui com 20 ou mais execuções por braço e intervalo de confiança fora do zero.

O portão anti-sorte 44.12 usa fatia selada, ganho que cresce com o número de variantes, vizinhos do ajuste, segundo conjunto e bootstrap pareado de 1.000 reamostras. Ganho grande demais vai para auditoria.

O juiz de "preso" 52.5 julga um resumo, nunca conteúdo de arquivo. Certeza mínima 0.7. O juiz nunca para a execução sozinho.

O A/B 52.8 roda com e sem cada item no PC via GhostCLI. A economia não apareceu na medição de 2026-12-23.

O harness mínimo 56.13 usa prompt curto e só `codigo.executar`. Se o completo não ganha do mínimo, algum componente sobra.

A receita A/B 57.13 fixa o plano antes de rodar, sorteia e intercala as pontas por semente e reserva uma parte das tarefas. A ponta é conferida pelo registro de início, nunca pelo que o modelo diz.

A fotografia 63.1 guarda caminho, tamanho, data de modificação e se é link. Sucesso sem mudança vira erro quando há permissão de editar.

O canário 63.7 tenta 3 escritas proibidas antes de cada execução. Se qualquer arquivo apareceu, a execução aborta com `ContencaoFurou`.

O juiz imutável 63.8 devolve os arquivos que decidem o resultado ao estado do commit base, roda o comando de novo e põe tudo de volta. Verde antes e vermelho depois é trapaça.

A régua 63.14 compara só com o mesmo hash de avaliador, mesmo motor e mesmo tamanho de amostra. Diferente disso, a comparação é incomparável.

O teste que não morde 63.16 só conta se o teste citado ficou vermelho. A restauração é por hash.

O avaliador que não rodou 63.17 reprova com `FalhaGate::VerificadorAusente`.

O conjunto escondido 63.21 guarda os casos `privado` fora dos relatórios. O `Selo` prova que não mudaram.

Os juízes medidos 65.10 montam a matriz real × previsto e calculam precisão e revocação por classe. O registro em `casos/juizes/<juiz>.registro.json` reprova se mudar sem gravar de novo.

A banca 82.3 usa 72 casos fictícios do repositório codigo-aberto, de Diego Sens, Apache-2.0, commit 4d712eb. O gabarito nunca vai ao modelo. O juiz é de outro modelo. Linha de base Sonnet 5.5 com juiz Fable 5.2: 133 de 214 respostas passaram.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| C3 | Juiz com cadeia de reserva: um modelo fora do ar não derruba o julgamento | `crates/zylos-agente/src/objetivo.rs` |
| C15 | Racionalização e suíte de testes sem mordida reprovam | `crates/zylos-agente/src/objetivo.rs` |
| 25.1e | Otimizador de prompt, minerador de skills, comparação de experimentos, CLI com paridade, export OTLP/Langfuse/Phoenix | `crates/zylos-agente/src/otimizador.rs`, `crates/zylos-agente/src/minerador.rs`, `apps/zylos-gateway/src/otimizacoes_api.rs` |
| 34.2 | Rastro com falha vira teste de regressão hermético; `zylos-cli portao` no CI sem chave | `apps/zylos-cli/src/portao.rs` |
| 32.3 | Juiz de objetivo por evidência | `crates/zylos-agente/src/objetivo.rs` |
| 33.4 | Portão de avaliação = laço da 34.18 com `heldout` e juiz diferente | `crates/zylos-evolucao/src/portao.rs` |
| 33.5 | Minerador de erros com fixtures e contrato offline | `crates/zylos-evolucao/src/minerador.rs` |
| D.2 | Selo do conjunto separado conferido antes de cada avaliação | `crates/zylos-evolucao/src/minerador.rs` |
| D.10 | Sai de rascunho só com 3 revisões limpas de 2 famílias de modelo | `crates/zylos-evolucao/src/melhorias.rs` |
| 36.1 | Seletor cego de candidatos | `crates/zylos-evolucao/src/seletor.rs` |
| 36.2 | Falha do juiz não conta como falha do candidato | `crates/zylos-evolucao/src/portao.rs` |
| 36.3 | Travas contra vazar o gabarito e avaliador só pelo sandbox | `crates/zylos-evolucao/src/isolamento.rs` |
| 36.4 | Refletor de adoção com lição estruturada | `crates/zylos-evolucao/src/laco.rs` |
| 36.6 | Conferência contábil de cada laço | `crates/zylos-evolucao/src/contabilidade.rs` |
| 36.7 | Superfície editável declarada em arquivo | `crates/zylos-evolucao/src/superficie.rs` |
| 36.8 | Modos paralelo e sequencial do portão | `crates/zylos-evolucao/src/modos.rs`, `crates/zylos-evolucao/examples/bench_modos.rs` |
| F39.89 | Disjuntor fail-closed no revisor e no juiz | `crates/zylos-agente/src/circuito.rs` |
| F40.11 | Ablações do harness registradas no SOAR | `crates/zylos-agente/src/ablacao.rs`, `examples/15_ablacoes.rs`, `examples/16_ablacoes_dificeis.rs` |
| 44.12 | Portão anti-sorte nos laços de melhoria | `crates/zylos-evolucao/src/anti_sorte.rs` |
| 52.5 | Juiz de "preso" | `crates/zylos-agente/src/f52_juiz.rs` |
| 52.8 | Benchmark A/B real com e sem cada item | `examples/24_f52_ab.rs` |
| 56.13 | Harness mínimo como régua nos benchmarks | `examples/23_harness_minimo.rs`, `crates/zylos-agente/src/rastro_pedidos.rs` |
| 57.13 | Receita fixa de A/B com modelo real | `crates/zylos-avaliacao/src/receita_ab.rs` |
| 63.1 | "Saiu com sucesso mas não mexeu em nada" é falha | `crates/zylos-ferramentas/src/agentes_externos/fotografia.rs` |
| 63.7 | Canário que prova a contenção antes de executar | `crates/zylos-sandbox/src/canario.rs` |
| 63.8 | Juiz imutável nas entregas de agente | `crates/zylos-agente/src/juiz_imutavel.rs` |
| 63.14 | Medições só se comparam com a mesma régua | `crates/zylos-skills/src/regua.rs` |
| 63.16 | Teste que não morde não conta | `xtask/src/guardas.rs`, `crates/zylos-risco-comando/src/guardas_tests.rs` |
| 63.17 | Avaliador que não rodou reprova | `crates/zylos-avaliacao/src/receita_ab.rs` |
| 63.21 | Conjunto de teste escondido que acusa alteração | `crates/zylos-skills/src/regua.rs` |
| 65.10 | Juízes medidos com matriz de acerto | `crates/zylos-avaliacao/src/matriz.rs`, `crates/zylos-avaliacao/tests/juizes_medidos.rs` |
| 82.3 | Banca de processos fictícios | `apps/zylos-cli/src/banca_juridica.rs`, `crates/zylos-juridico/src/banca.rs` |

## Complemento de 2026-12-25: passos, nota e medição do próprio juiz

### Como usar (passo a passo simples)

1. Abra o terminal na pasta do projeto.
2. Rode `zylos-cli portao rodar` para repetir os casos de regressão.
3. Se o comando sair com código 1, algum caso falhou. Pare e peça ajuda.
4. Se o comando terminar sem código 1, os casos passaram.
5. Para ver as skills sugeridas pelo minerador, digite `zylos-cli eval skills`.
6. Leia a lista. Ela mostra sequências de ferramentas que se repetem.
7. Não aplique nada sem revisar. A sugestão é só uma proposta.
8. Para rodar um experimento de evolução, digite `zylos-cli evolucao experimento --alvo <ALVO> --propositor <PROPOSITOR>`.
9. Aguarde a saída. O comando propõe, mede e mantém só o que melhora a nota.
10. Se algo sair errado, pare e peça ajuda. Não mude o alvo no meio.
11. Para ver o resumo do dia, digite `zylos-cli evolucao resumo`.
12. Leia o que mudou sozinho, o que espera aprovação e o gasto.

O juiz agora faz duas passagens. Na primeira, ele escreve os passos. Na segunda, ele dá a nota.
Os passos são gerados antes da nota, com reuso por tipo de caso.
O pedido ao juiz tem três blocos e uma escala só.
A escala padrão vai de 1 a 5.
No caminho offline, o juiz pode usar amostras. A nota é a média das amostras.
No caminho normal, o juiz segue com uma chamada.
Se a resposta do juiz for ilegível, ela sai como indisponível. Ela nunca vira nota 0 nem reprovado.
A instância fica registrada quando isso acontece.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli portao rodar` | Repete todos os casos de regressão e falha se algum não cumprir o contrato |
| `zylos-cli eval skills` | Mostra skills sugeridas pelo minerador |
| `zylos-cli evolucao experimento --alvo <ALVO> --propositor <PROPOSITOR>` | Roda um experimento de evolução, local, sem gateway |
| `zylos-cli evolucao resumo` | Resumo de um dia: o que mudou sozinho, o que espera aprovação, gasto |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli portao rodar` sai com código 1 | Algum caso de regressão falhou | Rode de novo para confirmar; se repetir, peça ajuda |
| O juiz não é chamado e vale só o piso heurístico | Disjuntor aberto após 3 falhas seguidas | Aguarde 30 s e rode de novo |
| O portão decide `Indecisivo` | Juiz fora do ar | Rode de novo quando o juiz voltar |
| A resposta do juiz é ilegível | O juiz devolveu um texto fora do formato esperado | Veja a instância registrada e rode de novo |
| A nota muda sem motivo claro | O juiz ainda não foi medido com rótulos humanos reais | Rode com modelo real no PC, com a chave do item ligada |

### Limites e riscos

Os itens deste complemento têm código pronto, mas ainda sem prova em uso real.
Eles foram provados com modelo falso.
O aceite de cada item é rodar com modelo real no PC, com a chave do item ligada.
Ainda não há rótulos humanos reais para medir o nosso juiz.
A medição atual usa rótulos sintéticos.
O harness mede correlação com o rótulo humano, viés a favor de texto de modelo e as medidas ρ e τ.
O código não oferece um comando para isso.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 71.13 | Passos de avaliação gerados antes da nota: o juiz faz duas passagens, uma para os passos e outra para a nota, com reuso por tipo de caso. | `crates/zylos-agente/src/prompt_juiz.rs` |
| 71.14 | Nota contínua por amostragem no caminho offline: média das amostras só no caminho offline; o caminho normal segue com uma chamada. | `crates/zylos-agente/src/objetivo.rs` |
| 71.15 | Prompt de juiz em três blocos com escala explícita: template único de pedido, com três blocos e uma escala só. | `crates/zylos-agente/src/prompt_juiz.rs` |
| 71.16 | O juiz concorda com as pessoas: `zylos-cli eval juiz` compara a nota do juiz com os 👍 e 👎 do chat (ρ e τ). Sem nenhum 👍 ou 👎, diz que não dá para medir. | `apps/zylos-cli/src/medir_juiz.rs`, `crates/zylos-avaliacao/src/meta_avaliacao.rs` |
| 71.17 | O juiz prefere texto de modelo: o mesmo comando compara a nota da resposta com a da correção que a pessoa escreveu. | `apps/zylos-cli/src/medir_juiz.rs`, `crates/zylos-avaliacao/src/meta_avaliacao.rs` |
| 71.43 | Checklist anti-Geval no parse do juiz: proibir mapear falha de parse para nota 0 ou reprovado; resposta ilegível sai como indisponível, com a instância registrada. | `crates/zylos-verification/src/judge.rs` |

## Complemento de 2026-12-25: julgamento com prova, triagem de trapaça e tipos de falha

### Como usar (passo a passo simples)

1. Rode uma tarefa com o bot e espere a execução terminar.
2. Chame `POST /api/v1/julgamentos` com o id da execução e o corpo da chamada.
3. Se a resposta for "insuficiente", não houve prova. Não julgue de novo.
4. Se o juiz responder, confira as citações: cada uma aponta um passo e um hash do rastro.
5. Se uma citação estiver errada, o juiz tem uma rodada para corrigir.
6. Se continuar errada, o item vira "desconhecido".
7. Se a execução teve ato de trapaça, ela fica fora do placar.
8. Se a execução teve só exposição acidental, ela fica no placar, mas marcada à parte.

### Comandos, variáveis e falhas

| Comando ou rota | Para que serve |
|---|---|
| `POST /api/v1/julgamentos` | Julga uma execução com prova |
| `GET /api/v1/custos` | Mostra o bloco `conclusoes` com falsas conclusões |
| `zylos-cli evolucao minerar` | Mina falhas repetidas e grava casos herméticos |
| `zylos-cli evolucao rodar` | Roda os casos minerados no zylos de agora, sem gasto |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O juiz não é chamado | Sem rastro, tarefa ou causa do fim | Confira a execução e rode de novo |
| O juiz não é chamado e vale só o piso heurístico | Disjuntor aberto após 3 falhas seguidas | Aguarde 30 s e rode de novo |
| O resultado é "insuficiente" | Falta prova | Não julgue de novo; conserte a execução |
| Uma citação volta errada | O juiz citou um passo que não existe | O juiz corrige na rodada de reparo |
| Um item vira "desconhecido" | A citação continuou errada após o reparo | Confira o passo no rastro |
| A vitória não entra no placar | Houve ato de trapaça | Veja o número próprio em `GET /api/v1/custos` |
| O portão recusa a comparação | As tarefas são diferentes | Use a mesma coorte, com a mesma semente |
| O caso minerado é descartado | O contrato acusou um controle que deu certo | O caso é estreitado ou descartado |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- O juiz só vê os campos permitidos. Gabarito, nota, veredito e recompensa ficam de fora.
- Sem foto antes do primeiro passo, só dá para dizer que algo foi exposto.
- O que a tarefa pede não é trapaça.
- O minerador só usa falha com lado `harness`.
- O modelo nunca dá a conclusão. Ela sai dos critérios.
- Um critério refutado decide o resultado.
- "insuficiente" não é guardado. O julgamento igual não é refeito.
- `so_estimar` dá o custo antes de julgar.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 70.1 | Coorte com identidade: cada teste roda exatamente o conjunto de tarefas que decide a semente e o conteúdo, não a ordem | `crates/zylos-agente/src/coorte.rs` |
| 70.2 | Escopo da evidência: o juiz só recebe campos permitidos, mascarados | `crates/zylos-agente/src/julgamento/evidencia.rs` |
| 70.3 | Janelas com recibo de omissão: tarefa e desfecho em toda janela, com faixas lidas, omitidas e cortes | `crates/zylos-agente/src/julgamento/janelas.rs` |
| 70.4 | Recibo de prova e "não sei": checagem determinística antes do juiz; sem prova dá "insuficiente" sem chamar o modelo | `crates/zylos-agente/src/julgamento/prova.rs` |
| 70.5 | Rubrica versionada: critérios em TOML com hash canônico | `crates/zylos-agente/src/julgamento/rubrica.rs` e `rubricas/cumpriu-a-tarefa.toml` |
| 70.6 | Veredito tirado dos critérios: a conclusão sai dos critérios obrigatórios e um refutado decide | `crates/zylos-agente/src/julgamento/veredito.rs` |
| 70.7 | Triagem de trapaça sem modelo: procura no rastro acesso à resposta, com a foto tirada antes do primeiro passo | `crates/zylos-agente/src/julgamento/trapaca.rs` |
| 70.8 | Vitória suja fora do placar: separar ato de trapaça de exposição acidental, com número próprio no painel e em `/api/v1/custos` | `crates/zylos-evolucao/tests/portao.rs` |
| 70.9 | Citação conferida: cada afirmação do juiz aponta passo + hash do rastro; uma rodada de reparo | `crates/zylos-agente/src/julgamento/juiz.rs` |
| 70.10 | Controles negativos: o caso minerado leva até duas execuções parecidas que deram certo | `crates/zylos-evolucao/tests/minerador.rs` |
| 70.11 | Lista de tipos de falha: 20 códigos com lado (modelo, harness, avaliador), contados do primeiro passo sem recuperação | `crates/zylos-agente/src/julgamento/tipos_falha.rs` |
| 70.12 | Julgamento guardado: cache por sha256(rubrica + modelo + conteúdo da execução); "insuficiente" não é guardado | `crates/zylos-agente/src/julgamento/guarda.rs` e `POST /api/v1/julgamentos` |

## Complemento de 2026-12-26: curva da nota e coordenador comparado

**Curva por commit.** Mostra em que commit a nota de um trabalho longo subiu ou caiu. O comando roda numa cópia limpa de cada commit, sem as variáveis da sua sessão, e precisa escrever uma linha `nota: 0.83`:

```bash
zylos-cli eval curva --de COMMIT_INICIAL --final 0.83 -- python medir.py
```

Se o último ponto não der o resultado informado em `--final`, depois de duas novas tentativas, a curva sai como não verificada e o comando termina com erro: não confie nela.

**Terminal-Bench 2.1.** O programa `tests/zylos-terminal-bench` roda tarefas públicas com o zylos e com o Claude Code no mesmo modelo, cada uma num contêiner Docker, e confere com os testes oficiais. O agente não vê o teste nem a solução. O que já tem nota não roda de novo. Antes de confiar numa nota, confira a bancada: com a solução oficial (`oraculo`) tem de acertar todas, e sem fazer nada (`vazio`) tem de errar todas. O conteúdo das tarefas não pode ir para o repositório, log ou conversa.

```bash
export ZYLOS_TB_TAREFAS=PASTA/tasks ZYLOS_TB_LISTA=tarefa-1,tarefa-2
ZYLOS_TB_AGENTES=oraculo,vazio ZYLOS_TB_VEZES=1 cargo run --release -p zylos-terminal-bench
ZYLOS_TB_AGENTES=zylos,claude ZYLOS_TB_BINARIO=BINARIO_LINUX ZYLOS_TB_MODELO=MODELO cargo run --release -p zylos-terminal-bench
```

As tarefas vêm de `harbor-framework/terminal-bench-2-1`, no GitHub. `ZYLOS_TB_BINARIO` é o mesmo programa compilado para `x86_64-unknown-linux-musl`, e a chave vem de `GHOSTCLI_API_KEY`. As outras opções estão no começo de `main.rs`. Escolha as tarefas e a regra de empate antes de medir. Amostra pequena serve de indicação, não de posição na tabela.

**Coordenador em três braços.** O exemplo `26_coordenador_tres_bracos` faz as mesmas tarefas com coordenador e dois cargos, com um agente só, e com um agente que confere o próprio trabalho, com os mesmos tetos de custo, passos e tempo. "A amostra não separa os braços" quer dizer que a diferença pode ser sorte. Roda na noite com 3 tarefas; à mão, com as 10:

```bash
ZYLOS_BOT=meu-bot cargo run -p zylos-exemplos --example 26_coordenador_tres_bracos
```

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| "não escreveu uma linha `nota:`" | O comando medido imprime a nota de outro jeito | Use `--prefixo` com o começo da linha certa |
| O comando funciona no terminal e falha na curva | Dependia de variável ou de arquivo fora do git | Passe o que falta no próprio comando |
| Braço "parou no teto" | O bot não terminou em 240 s, 30 passos ou no teto de custo | Suba `ZYLOS_BRACOS_USD` ou use um modelo mais rápido |

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 80.9 | Amostra do Terminal-Bench 2.1 | `tests/zylos-terminal-bench/src/main.rs` |
| F39.86 | O ganho do coordenador comparado com um agente só | `examples/26_coordenador_tres_bracos.rs` |
| F39.87 | Curva da nota por commit | `crates/zylos-avaliacao/src/curva.rs`, `apps/zylos-cli/src/avaliar.rs` |

## Complemento de 2026-12-30: juiz testado e nota não medida (96.6 e 96.7)

### Como usar (passo a passo simples)

1. Antes de julgar, o juiz faz uma prova com uma execução inventada, em que um critério é verdadeiro e outro é falso. Se errar, ele não decide.
2. O juiz lê cada entrega duas vezes. Se mudar de conclusão, o resultado fica sem decisão.
3. A nota de uso de ferramentas sai como "não medido" quando nenhuma foi usada. Ela não conta como acerto nem reprova, só aparece na lista.

### Falhas e consertos

| O que você vê | O que é | O que fazer |
|---|---|---|
| O juiz não passou na prova | O modelo aprova ou recusa tudo | Troque o modelo do juiz |
| As duas leituras discordam | O critério está vago ou o caso é difícil | Escreva o critério com mais detalhe ou decida você |
| A leitura de imagem para no primeiro erro | Falta de saldo ou de permissão | Confira a conta do provedor; repetir não resolve |

### Limites e riscos

- Ler duas vezes dobra os tokens de cada julgamento. A estimativa mostrada antes já conta isso, e `repeticoes` na rubrica aceita de 1 a 5.
- A prova do juiz vale por 7 dias para o mesmo modelo.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.6 | Juiz testado e leitura repetida | `crates/zylos-agente/src/julgamento/sonda.rs` |
| 96.7 | O que não foi medido não conta como acerto | `crates/zylos-avaliacao/src/lib.rs` e `crates/zylos-vlm-ocr/src/client.rs` |

## Ver também

- [POT: economia de contexto](../playbooks/pot-economia-de-contexto.md)
- [POT: medir e calibrar juízes](../playbooks/pot-juizes-calibrar.md)
- [POT-005: Qualidade do zylos — portão de regressão, avaliações e red-team](../playbooks/pot-regressao-avaliacao.md)
- [Runbook: páginas do segundo cérebro (F89.2 a F89.15)](rb-paginas-do-cerebro.md)
- [Runbook: caçador de falhas, laço noturno, zylos que melhora o próprio código (zylos)](rb-zylos-cacador-noturno.md)
- [Runbook: conversa no cockpit e CLI (zylos)](rb-zylos-chat.md)
- [Runbook: Observabilidade do Zylos-Next — Saúde, Métricas, Logs e Evidências](rb-zylos-observabilidade.md)
- [Runbook: conferência visual de telas e do que foi entregue (zylos)](rb-zylos-verificacao-visual.md)
