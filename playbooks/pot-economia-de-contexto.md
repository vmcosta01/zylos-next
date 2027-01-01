# POT: economia de contexto
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-contexto.md

## 1. Propósito
Medir se o zylos gasta menos tokens de entrada por tarefa, sem perder o que o
modelo precisa para acertar. A medida usa os itens do pacote que já têm código.

## 2. Quando executar
Rode quando mudar algo que corta contexto: esquema, descrição, poda, CCR,
compactação, dobras ou a F52. Rode também antes de ligar um item novo.

## 3. Procedimento
1. Rode os testes de base, sem modelo:
`cargo test -p zylos-agente --lib contexto`
`cargo test -p zylos-agente --test laco compact`
`cargo test -p zylos-gateway --test execucoes_api contexto_e_compactar`
2. Veja o que vai ao modelo em cada ferramenta:
`cargo run -p zylos-agente --example descricoes_curtas`
3. Meça a busca em saídas grandes, sem modelo:
`cargo run -p zylos-exemplos --example 20_busca_contexto`
4. Meça a compactação dura, sem modelo (códigos, prosa, negação, mudança e erro sem aviso; para
medir a 44.5 ou a 44.6, ponha `ZYLOS_ESTADO_COMPACTO` ou `ZYLOS_LEMBRANCA` em
`ZYLOS_COMPACTACAO_CHAVES`, uma por vez):
`cargo run -p zylos-exemplos --example 21_compactacao_dura`
   Para a medição maior, só com fatos que mudam depois, use um arquivo de saída por mudança:
`ZYLOS_COMPACTACAO_PLANO=mudanca ZYLOS_COMPACTACAO_SAIDA=<ARQUIVO> cargo run -p zylos-exemplos --example 21_compactacao_dura`
   Se parar no meio (código 3: o provedor sumiu), o mesmo comando continua de onde parou, com o mesmo
executável: guarde uma cópia dele e rode por ela.
5. Meça as dobras, sem modelo:
`cargo run -p zylos-exemplos --example 19_dobras_turnos`
6. Meça a F52, sem modelo:
`cargo run -p zylos-exemplos --example 24_f52_ab`
7. Com modelo real, repita os exemplos 19, 20, 21 e 24 com `ZYLOS_BOT` definido.
8. Leia a economia de uma execução pelo terminal:
`zylos-cli doutor --economia <EXECUCAO>`
`zylos-cli contexto ler --execucao <EXECUCAO> <CHAVE>`
9. Veja o custo por bot:
`zylos-cli custo --bot <BOT>`

## 4. O que é medido
| Medida | De onde vem | O que mostra |
|---|---|---|
| Tokens de entrada por tarefa | exemplos 19, 20, 21 e 24 | quanto o modelo leu |
| Acertos | exemplos 19, 20 e 24 | se a economia tirou informação |
| Voltadas e chamadas de ferramenta | exemplo 24_f52_ab | se o modelo precisou voltar |
| Bytes produzidos e enviados por ferramenta | `GET /api/v1/execucoes/:id/economia` | onde o corte acontece |
| Diferença em tokens e US$ por envio | `GET /api/v1/execucoes/:id/economia` | ganho por ferramenta |
| Ocupação por parte do contexto | `/contexto` no chat | o que ocupa a janela |
| Maior resultado | `/contexto` no chat | o que mais pesa |
| Saída guardada inteira e em ordem | `zylos-cli contexto ler` | se nada se perdeu |

## 5. Metas
- Tokens por tarefa ≤ LangGraph. Origem: item 25.2.
- Meta de −30% de tokens na busca (44.1). Origem: item 44.1. Ainda não atingida.
- Braço com dobras com ≥20% menos tokens de entrada e sem cair o acerto (56.4).
Origem: exemplo 19_dobras_turnos.
- ≥ 60% de redução em 50 execuções reais (F39.21). Origem: docs/f39-urgentes.md.
Só se mede com modelo real, no PC.
- Saídas pequenas não pioram mais de 1% (57.12). Origem: nota_economia.rs.
- Tarefas pequenas gastam no máximo 102% do antes (57.12). Origem: nota_economia.rs.
- Nenhuma tarefa passa a falhar (57.12). Origem: nota_economia.rs.
- Poda por bot: 5 execuções sem uso (52.3). Origem: f52_poda.rs.
- Envelope: limite duro de 2,5x o p90 do bot (52.4). Origem: f52_estagnacao.rs.
- Juiz: certeza de 0,7 ou mais (52.5). Origem: f52_juiz.rs.
- Estado de 2 KB na compactação (44.5). Origem: estado_compacto.rs.
- Lembrança só com nota no percentil 75 ou acima (44.6). Origem: lembranca.rs.

## 6. Registro
Guarde a saída literal de cada comando. Nunca estime número.
Guarde a linha de cada execução em `ZYLOS_BUSCA_SAIDA`, `ZYLOS_DOBRAS_SAIDA`,
`ZYLOS_COMPACTACAO_SAIDA` e `ZYLOS_F52_SAIDA`, quando o exemplo escrever nela.
Guarde também o placar e a decisão do exemplo 21 e a tabela por braço dos
exemplos 19, 20 e 24. Anote a data e o bot usado.

## 7. Armadilhas
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- A estimativa de tokens é caracteres / 4. Ela vale para o relatório bater
com o que dispara a compactação automática.
- O histórico guardado nunca muda na minificação. Só a cópia que vai ao
provedor muda.
- O CCR guarda a saída inteira no depósito. A visão compacta não é a saída.
- A poda de ferramentas é ligada por padrão. Com `ZYLOS_F52_PODA=sombra` ela
só anuncia. Com `ZYLOS_F52_PODA=0` ela desliga.
- O estado de 2 KB está ligado por padrão. Com `ZYLOS_ESTADO_COMPACTO=0` ele
desliga. A lembrança está desligada por padrão. Ligue com `ZYLOS_LEMBRANCA=1`.
- A compactação ociosa age acima de 50% do limite, após 5 minutos sem chamada.
`ZYLOS_COMPACTAR_OCIOSO_MIN` muda os minutos. `0` desliga.
- O código não oferece um comando para medir economia sem rodar um exemplo.

## 8. Itens cobertos
- 25.2: Eficiência de tokens: tokens por tarefa ≤ LangGraph | ✅
- 35.8: Contexto em 3 camadas: poda de resultados, gravar na memória e só
então compactar | 🟡
- 37.6: `/contexto` e `/compactar [foco]` no chat e pela API | ✅
- F39.5: Sessões longas gastam menos tokens por um jeito simples e
previsível, sem alterar nada do histórico guardado | ✅
- F39.21: Saídas grandes sem perda (`<<ccr:...>>` + `contexto.recuperar`) | ✅
- F39.22: A compressão para de "engolir" erros reais e não perde o item
importante em listas grandes | ✅
- F39.41: Respostas longas não estouram a janela | ✅
- 44.1: `contexto.buscar`: depósitos do CCR, textos podados e páginas
lidas | 🟡
- 44.2: Trecho literal pela intenção | ✅
- 44.3: Fatiamento por estrutura | ✅
- 44.4: Resumo de forma para JSON e log grandes | ✅
- 44.5: Estado de 2 KB na compactação, sem modelo | 🟡
- 44.6: Lembrança empurrada depois da compactação | 🟡
- 44.7: Economia por ferramenta e subagente | ✅
- 52.2: Detectores sem modelo alimentados por `assinaturas.rs` | ✅
- 52.3: Poda de ferramentas por uso real entre execuções | ✅
- 52.4: Estagnação e envelope | 🟡
- 52.6: Modo sombra | ✅
- 56.4: Turnos dobráveis e reversíveis comandados pelo modelo | ✅
- 57.7: Teste duro de compactação | ✅
- 57.9: Ler de volta saída guardada inteira e em ordem | ✅
- 57.10: Decisão reconhecida pela forma | 🟡
- 57.12: Nota de economia com travas | ✅
- 80.1: Corrigir o corte da saída | ✅

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](../runbooks/rb-zylos-avaliacao-juizes.md)
- [Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)](../runbooks/rb-zylos-contexto.md)
