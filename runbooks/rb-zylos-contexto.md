# Runbook: janela de contexto, compactação, retenção de saída de ferramentas, busca em saídas antigas, economia de tokens (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-avaliacao`, `crates/zylos-sandbox`, `crates/zylos-ferramentas`, `apps/zylos-cockpit`, `apps/zylos-gateway`, `apps/zylos-cli`

## 1. O que é

A janela de contexto é o espaço que o modelo vê a cada volta. O zylos manda menos do que o registro conhece, sem perder oque o modelo precisa para acertar. O esquema vai compacto, a descrição vai curta e o resultado antigo fica menor. Quando a conversa passa do limite, o zylos poda, grava na memória e só então compacta.

Saída grande de ferramenta não some. O texto inteiro vai para um depósito e o modelo recebe uma visão compacta com um marcador. Ele pede trechos exatos quando precisa. A busca em saídas antigas procura no que já saiu da conversa, inclusive no depósito e no que a compactação arquivou. A economia por ferramenta mostra quanto cada ferramenta produziu e quanto foi ao modelo.

## 2. Nível Júnior: passo a passo — para quem não programa: o que fazer, o que deve aparecer, quando parar e pedir ajuda.

### Ver o que ocupa a janela

1. Abra o chat do bot que está trabalhando.
2. Digite `/contexto`.
3. Deve aparecer quanto cada parte ocupa: instruções, ferramentas, mensagens, resultados de ferramentas e raciocínio. Deve aparecer o total contra o limite e o maior resultado.
4. Se a execução não estiver em andamento, o chat explica isso. Nesse caso, pare e comece uma tarefa antes de tentar de novo.

### Compactar antes do próximo passo

1. No chat, com o bot trabalhando, digite `/compactar`.
2. Para dizer o que manter, digite `/compactar` seguido do que importa. Exemplo: `/compactar os números do teste`.
3. A compactação acontece antes do próximo passo. O foco vai junto ao resumo.
4. Se o bot não estiver trabalhando, pare e peça ajuda. O comando vale só para a execução em andamento.

### Ler uma saída guardada inteira

1. No terminal, rode `zylos-cli contexto ler <CHAVE> --execucao <EXECUCAO>`.
2. Use `--a-partir-de <A_PARTIR_DE>` para ler uma página por vez.
3. Use `--tudo` para ler todas as páginas seguidas. As páginas juntas são o texto exato.
4. Se a chave estiver errada, pare e confira o marcador `<<ccr:CHAVE>>` que o modelo recebeu.

### Ver a economia de uma execução

1. No terminal, rode `zylos-cli doutor --economia <EXECUCAO>`.
2. Deve aparecer quanto cada ferramenta e cada subagente produziu e quanto foi ao modelo.
3. Se não aparecer nada, confira se a execução já terminou. Pare e peça ajuda se continuar vazio.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
| --- | --- |
| `zylos-cli contexto ler <CHAVE> --execucao <EXECUCAO>` | Mostra a saída guardada `<<ccr:CHAVE>>` de uma execução |
| `zylos-cli doutor --economia <EXECUCAO>` | Diagnóstico com a economia por ferramenta da execução |
| `zylos-cli custo` | Quanto as execuções do agente gastaram |
| `zylos-cli execucao descrever <ID>` | Mostra os detalhes de uma execução pelo id |

### Variáveis

| Variável | Para que serve |
| --- | --- |
| `ZYLOS_COMPACTAR_OCIOSO_MIN` | Muda os minutos da compactação ociosa. Padrão 5. `0` desliga. |
| `ZYLOS_MINIFICAR` | Minificação do que vai ao modelo: desligado, leve (padrão), medio ou alto. |
| `ZYLOS_ESTADO_COMPACTO` | Liga o estado de 2 KB depois da compactação. `1` liga. Desligado por padrão. |
| `ZYLOS_LEMBRANCA` | Liga a lembrança empurrada depois da compactação. `1` liga. Desligado por padrão. |
| `ZYLOS_LEMBRANCA_PERCENTIL` | Calibra o percentil da nota RRF para a lembrança entrar. Padrão 75. |
| `ZYLOS_RETENCAO` | Política de retenção de resultado por ferramenta. |
| `ZYLOS_F52_PODA` | Poda de ferramentas por uso real. `sombra` só anuncia, `0` desliga. |
| `ZYLOS_F52_ENVELOPE` | Liga o envelope de passos da F52.4. Em sombra por padrão. |
| `ZYLOS_DOBRAS` | Liga ou desliga os turnos dobráveis. `0` desliga. |
| `ZYLOS_GRAFO_TRABALHO` | Liga ou desliga o grafo de trabalho. `0` desliga. |
| `ZYLOS_ESTIMADOR` | `0` volta à ordem de posição na compactação. |
| `ZYLOS_COMPACTAR_TETO_VARIACAO` | Teto de variação do resumo na compactação. Padrão 0,7. |
| `ZYLOS_COMPACTAR_PISO_CASAMENTO` | Piso de casamento do resumo na compactação. Padrão 0,1. |
| `ZYLOS_NOTURNO_EXECUCOES` | Pasta para a lista de casos do CCR adversarial. |
| `ZYLOS_BUSCA_SAIDA` | Arquivo de saída do exemplo de busca em saídas antigas. Padrão `target/busca-contexto.jsonl`. |
| `ZYLOS_F52_SAIDA` | Arquivo de saída do A/B da F52. Padrão `target/f52-ab.jsonl`. |
| `ZYLOS_DOBRAS_SAIDA` | Arquivo de saída do exemplo de dobras. Padrão `target/dobras-turnos.jsonl`. |
| `ZYLOS_COMPACTACAO_SAIDA` | Arquivo de saída do teste duro de compactação. Padrão `target/compactacao-dura.jsonl`. |

### Rotas

| Rota | Para que serve |
| --- | --- |
| `GET /api/v1/execucoes/:id/contexto` | Relatório de quanto cada parte ocupa na janela |
| `POST /api/v1/execucoes/:id/compactar` | Compacta com foco. Responde 202. Responde 409 se a execução já terminou. |
| `GET /api/v1/execucoes/:id/economia` | Bytes produzidos e enviados por ferramenta |
| `GET /api/v1/execucoes/:id/contexto/:chave?a_partir_de=N` | Saída guardada `<<ccr:chave>>`, inteira e em ordem, uma página por vez |
| `GET /api/v1/custos` | Custo e tokens por bot, dia, modelo e ferramenta |
| `GET /api/v1/fatos/:bot` | Fatos do projeto que a F52 aprendeu para o bot |
| `DELETE /api/v1/fatos/:bot/:id` | Esquece um fato. Ele não é reaprendido. |

### Ferramentas

| Ferramenta | Para que serve |
| --- | --- |
| `contexto.recuperar` | Pede trechos exatos de uma saída guardada no depósito |
| `contexto.recuperar_faixa` | Lê de volta texto podado ou compactado por faixa |
| `contexto.buscar` | Busca em tudo o que as ferramentas devolveram nesta execução |
| `contexto.dobrar` | Dobra um resultado antigo numa linha |
| `contexto.desdobrar` | Desdobra um resultado dobrado sem perda |
| `ferramentas.abrir` | Lista as categorias e abre as ferramentas que o modelo pedir |
| `memoria.lembrar` | Grava uma nota na memória |
| `memoria.buscar` | Busca notas na memória |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| `/contexto` diz que não há execução em andamento | Nenhuma execução está rodando agora | Comece uma tarefa e rode de novo |
| `/compactar` não compacta | A execução já terminou | Compacte antes do próximo passo, com o bot trabalhando |
| A API de compactar responde 409 | A execução já terminou | Use uma execução em andamento |
| O modelo não vê uma ferramenta | Carregamento preguiçoso com mais de 16 ferramentas | O modelo abre a categoria com `ferramentas.abrir` |
| Uma ferramenta sumiu da lista | Poda por uso real: 5 execuções seguidas sem uso | Chame a ferramenta podada. O laço volta a mandar todas |
| O erro real sumiu da visão compacta | A saída tinha mais da metade das linhas de erro | A visão não compacta quando mais da metade é erro |
| A lembrança não aparece depois da compactação | `ZYLOS_LEMBRANCA` desligado por padrão | Ligue com `ZYLOS_LEMBRANCA=1` |
| O estado de 2 KB não aparece | `ZYLOS_ESTADO_COMPACTO` desligado por padrão | Ligue com `ZYLOS_ESTADO_COMPACTO=1` |
| A saída guardada não é achada | A chave expirou: 30 min sem uso ou 4 h no máximo | Peça a ferramenta de novo |
| O contexto passa de 50% sem compactar | A compactação ociosa espera 5 minutos sem chamada | Aguarde ou rode `/compactar` |

## 4. Nível Sênior: decisões, limites e riscos.

A conta do relatório usa a mesma estimativa do laço: caracteres divididos por 4. O relatório bate com o que dispara a compactação automática. A compactação automática dispara a 80% do limite. A compactação pedida desce à metade do que a execução ocupa, ou a 40% do limite se for menos. A ociosa compacta para 40% antes de seguir, quando o modelo não é chamado há 5 minutos e a execução passa de 50% do limite.

O esquema compacto mantém a validação completa do lado de cá. Só `type`, `properties`, `required`, `enum`, `items` e descrição curta vão ao modelo. Quando o modelo erra os argumentos, o erro traz a descrição completa e o esquema inteiro. O nome curto só vale quando nenhuma outra ferramenta da volta termina igual. `arquivos.ler` e `web.ler` mantêm a categoria.

O depósito do CCR guarda o texto inteiro por hash sha256 truncado. A visão compacta tem cabeçalho com o marcador, começo, fim e todas as linhas de erro ou aviso, até 60. O depósito esquece o que ficou 30 min sem uso e tudo depois de 4 h. A vida máxima é 8 vezes o tempo ocioso. O teto do depósito é 500 MB.

A retenção por ferramenta tem teto duro de 200.000 bytes e limite padrão de 12.000. A saída de comando que falhou não passa pela visão resumida: chega inteira até o limite e, acima dele, com o começo e o fim literais. O corte guarda 1/3 do começo e 2/3 do fim, sem partir linha. Até 512 KB de cada fluxo, a saída inteira fica no depósito.

A busca em saídas antigas monta o índice da própria execução a cada busca, em SQLite em memória. Ela vive exatamente enquanto a execução existir e nunca mistura execuções. Os textos passam pelo filtro de segredos do egress antes de entrar no índice. Cinco trechos por página. A resposta vazia diz em quantas fontes procurou.

O estado de 2 KB é determinístico: o mesmo histórico gera o mesmo bloco, byte a byte. A seleção é gulosa até 2048 bytes. Linha maior que 640 bytes vira ponteiro. Nada é cortado no meio. A lembrança empurrada só entra com nota RRF no percentil 75 ou acima, cada trecho uma vez por execução, no máximo 3 trechos e 2048 bytes.

A poda de ferramentas sai depois de 5 execuções seguidas sem uso. Usada uma vez, fica para sempre. As categorias de leitura, edição, terminal, busca e esqueleto do agente nunca saem. A cada 20 execuções uma vai com a lista inteira.

O envelope de passos é o p90 dos passos das execuções que deram certo no projeto, com limite duro de 2,5 vezes. O juiz de preso só julga um resumo, sem conteúdo de arquivo nem resultado de ferramenta. Com certeza de 0,7 ou mais, o laço manda um recado curto. O juiz nunca para a execução sozinho.

A nota de economia tem travas. M1 reprocessa execuções gravadas sem modelo. Só saídas acima de 4 KB entram, em faixas. Saídas pequenas não podem piorar mais de 1%. M2 usa modelo real: nenhuma tarefa pode passar a falhar, tarefa que falha conta economia zero ou negativa, tarefas pequenas gastam no máximo 102% do antes. O hash da régua trava a nota: mudar a régua exige revisar e trocar o hash.

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. A poda de resultados, a gravação na memória e a compactação em três camadas estão nesse grupo. A busca em saídas antigas está nesse grupo: a meta de menos 30% de tokens não foi atingida na rodada real. O estado de 2 KB e a lembrança empurrada estão nesse grupo: desligados por padrão até passar no teste duro de compactação no PC. O envelope de passos está nesse grupo: em sombra por padrão. A decisão reconhecida pela forma está nesse grupo: pronta e ligada ao estado, falta ligar à memória.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| C4 | Releitura igual devolve "já lido"; leitura sem faixa é cortada em 20 KB | `crates/zylos-agente/src/leituras.rs` |
| C5 | Só as 3 últimas imagens da conversa vão ao modelo | `crates/zylos-agente/src/imagens_pedido.rs` |
| F39.17 | Estimador de relevância escolhe quais resultados antigos saem primeiro do contexto | `crates/zylos-agente/src/estimador.rs` |
| F39.18 | O texto compactado fica guardado inteiro; dá para recuperar uma faixa ou buscar nele | `crates/zylos-agente/src/arquivo_contexto.rs` e `crates/zylos-agente/src/busca_contexto.rs` |
| F39.24 | Mede quanto do conteúdo original sobreviveu ao resumo | `crates/zylos-agente/src/fidelidade.rs` |
| F39.25 | Resumo que perdeu demais ganha uma segunda tentativa mais literal; se inventar, é recusado | `crates/zylos-agente/src/lib.rs` |
| 25.2 | Eficiência de tokens: tokens por tarefa ≤ LangGraph | `crates/zylos-agente/src/economia.rs` |
| 35.8 | Contexto em 3 camadas: poda de resultados, gravar na memória e só então compactar | PR merged no master |
| 37.6 | `/contexto` e `/compactar [foco]` no chat e pela API; compactação ociosa | `crates/zylos-agente/src/contexto.rs` |
| F39.5 | Sessões longas gastam menos tokens por um jeito simples e previsível, sem alterar nada do histórico guardado | `crates/zylos-agente/src/minificar.rs` |
| F39.21 | Saídas grandes sem perda | `crates/zylos-agente/src/ccr.rs` |
| F39.22 | A compressão para de "engolir" erros reais e não perde o item importante em listas grandes | `crates/zylos-agente/tests/ccr_adversarial.rs` |
| F39.41 | Respostas longas não estouram a janela: o resultado gigante vira resumo/memória, a conversa segue sem travar | `crates/zylos-agente/src/retencao.rs` |
| 44.1 | `contexto.buscar`: depósitos do CCR, textos podados e páginas lidas | `crates/zylos-agente/src/busca_contexto.rs` |
| 44.2 | Trecho literal pela intenção: saída > 16 KB mostra também 1-3 blocos inteiros | `crates/zylos-agente/src/trechos.rs` |
| 44.3 | Fatiamento por estrutura: pedaços ≤ 4 KB, Markdown não cruza título | `crates/zylos-agente/src/trechos.rs` |
| 44.4 | Resumo de forma para JSON e log grandes | `crates/zylos-agente/src/forma.rs` |
| 44.5 | Estado de 2 KB na compactação, sem modelo | `crates/zylos-agente/src/estado_compacto.rs` |
| 44.6 | Lembrança empurrada: depois da compactação, cada pedido novo busca no histórico | `crates/zylos-agente/src/lembranca.rs` |
| 44.7 | Economia por ferramenta e subagente: bytes produzidos, bytes enviados, diferença | `crates/zylos-agente/src/economia_ferramentas.rs` |
| 44.8 | Aposta perdida: se o modelo paginou uma saída compactada, a próxima leitura igual | `crates/zylos-agente/src/retencao.rs` |
| 52.2 | Detectores sem modelo alimentados por `assinaturas.rs` | `crates/zylos-agente/src/f52_detectores.rs` |
| 52.3 | Poda de ferramentas por uso real entre execuções | `crates/zylos-agente/src/f52_poda.rs` |
| 52.4 | Estagnação e envelope: fração de falhas que repetem uma anterior | `crates/zylos-agente/src/lib.rs` |
| 52.6 | Modo sombra: calcula e registra sem agir | `apps/zylos-cockpit/src/components/f52_painel.rs` |
| 56.4 | Turnos dobráveis e reversíveis comandados pelo modelo + grafo de trabalho | `crates/zylos-agente/src/dobras.rs` |
| 57.7 | Teste duro de compactação como condição para ligar 44.5, 44.6 e 56.4 | `crates/zylos-avaliacao/src/compactacao_dura.rs` |
| 57.9 | Ler de volta saída guardada inteira e em ordem | `apps/zylos-gateway/src/rastro_api.rs` |
| 57.10 | Decisão reconhecida pela forma, não por palavras | `crates/zylos-agente/src/decisao_forma.rs` |
| 57.12 | Nota de economia com travas | `crates/zylos-avaliacao/src/nota_economia.rs` |
| 80.1 | Corrigir o corte da saída: 1/3 do começo e 2/3 do fim | `crates/zylos-sandbox/src/saida.rs` |
