<!-- modelo: nvidia/nemotron-3.5-super-vl-120b-a12b -->
<!-- revisado por: claude-sonnet-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-sonnet-5-5):
VEREDITO: ERRO_GRAVE
- Inventou que o adendo de 23/12 proíbe a base "sem travas" (abliteration) da geração 4 do SelfForge — o material só diz "não copiar isso" no qwen4-proprio, sem data/proibição formal; e a resposta repete a afirmação como se fosse regra do adendo.
- Inventou "loopy" como referência independente em 81.1— o material fala em "projeto que não chegou a bater os resultados do original", sem nome loopy.
- Afirmou que o candidato banyohavlusu23 é "top-5 não comprovado" e que o alvo é "bater" GPQA/AIME/Terminal-Bench — o pedido diz que ele entra no top-5 da bancada, mas não define esses números como metas do nosso modelo; o dossiê usa GPQA 86,6/AIME 90,83/Terminal-Bench 77,12 como referências do estado da arte, não como garantia.- Troca de fonte: atribui a QUASAR-QAT os artigos 2608.13966, 2608.07935 e 2611.11901 juntos — o material lista 2608.13966 como QUASAR, 2608.07935 como SDS e 2611.11901 como AES, métodos distintos, não todos do QUASAR.
- Faltou o item 81.7 (agrupar tokens por expert, leitura 8 mil palavras, 15% mais rápido) — o pedido exige os 8 itens da F81, a resposta só lista 7.
- Faltou mencionar que o ganho de velocidade do 81.7 é desconhecido e que o llama.cpp já faz parte disso, e que a miniatura do Google não inclui especialistas (só conferidos em teste separado).
- Afirmou "corpo ~35 B + tabela ~20 B" como fato fechado, mas o material marca divergência 35 B vs 56,8 B e diz que a soma explica os dois números — a resposta trata como resolvido sem citar a divergência no item 1 (só no item 7).
- Inventou que o professor de português é "corpus dourado 68.1" com juiz Opus 5.5 — o material diz corpus dourado 68.1 entra como portão, mas não atribui juiz Opus 5.5 a ele; o dossiê atribui juiz Opus 5.5 ao português, mas a resposta não distingue o que é medido vs alegado.
- Não mediu/nao citou que nenhum professor GhostCLI foi medido por capacidade no pacote — a resposta assume papéis (Opus juiz, Fable código, Sonnet raciocínio, GPT-6 memória) sem marcar como hipótese, quando o dossiê diz explicitamente que não há mapa professor→capacidade executado.

— claude-sonnet-5-5 via GhostCLI · entrada 10908 / saída 625 tokens

--- PROPOSTA ---
**Proposta professor-por-parte: nosso Qwen4-35B-A3B a 4 bits, com motor próprio**

**1. O que fazer**

Transformar o nosso Qwen4-35B-A3B (corpo ~35 B + tabela Engram/PLE de ~20 B só na camada 2) num modelo próprio a 4 bits, com motor de inferência próprio em Rust (zylos), sem colocar LiteRT dentro do sistema. Ordem das quatro transformações:

- **QUASAR (compressão):** destilar o original 16 bits para uma cópia 4 bits. A cada passo, escolher por grupo de 128 pesos o melhor “corte” entre 15 opções, dando mais peso aos pesos sensíveis. Estender o código público (que cobre atenção e MLP densos) para os 256 especialistas e o roteador do MoE. Opcional: rotação Hadamard antes de comprimir.
- **SDS (ensino sem esquecer):** treino on-policy com LoRA. O modelo gera sozinho; o professor corrige e um “freio” puxa de volta quando ele erra cedo.
- **AES (pensar menos):** reforço que premia a resposta curta correta e desestimula hesitações (“maybe”, “wait”) só nas longas. Metade dos tokens com mesma qualidade é quase o dobro de velocidade na CPU.
- **SelfForge (melhorar sozinho):** laço noturno com tarefas reais do zylos, SFT + DPO e portão de promoção (60 tarefas + 240 de regressão). Não copiar a base “sem travas” (abliteration) da geração 4 do SelfForge — o adendo de 23/12 proíbe.

O motor precisa: ler a tabela Engram do SSD sob demanda com cache de linhas quentes; salvar/restaurar estado das 30 camadas recorrentes; atenção esparsa de 2.048 tokens; precisão mista (8 bits em roteador, atenção, especialista compartilhado e embeddings; 4 bits ou menos nos 256 especialistas); cabeça MTP como primeiro rascunhador; adaptadores SoloSpec ligáveis/desligáveis por passada; planejador de placa com folga de 512 MB; gravação atômica e conferência de arquivo.

**2. De quem copiar (repositório/artigo, licença)**

- **QUASAR-QAT** (código e artigos 2608.13966, 2608.07935, 2611.11901, Apache-2.0): base da compressão, mas não cobre MoE — nós estendemos.
- **loyal-6gb** (patch): rotação Hadamard e política de precisão (quente em 8 bits, frio em 4).
- **Swift-Qwen4 / SelfForge** (fichas): SDS, AES e laço de promoção com portão.
- **google-ai-edge/litert** (bb5f52c3, Apache-2.0): apenas referência de gabarito e memória (F81). Não entra no zylos: é C++, quebra a regra do Rust, e não há prova de ganho na RTX 3050.
- **Candidato a bater:** banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0; dados DSFFGFG456, CC-BY-4.0). É top-5 não comprovado: não publica benchmarks no cartão.

**3. Número esperado e contra quem comparar**

Esperamos bater o candidato banyohavlusu23 em GPQA, AIME, Terminal-Bench, MBPP/HumanEval e, acima de tudo, em tok/s medido no i5-13420H + RTX 3050 6 GB, com KLD ≤ 0,05 vs o original 16 bits. Não prometo AIME 90,83 ou GPQA 86,6: são referências do dossiê, não metas realistas para 3 B ativos a 4 bits neste PC. A avaliação será publicada (diferente do candidato, que não publica benchmarks).

**4. Principal risco**

Destilação e quantização destruírem o português e o raciocínio, especialmente porque a tabela Engram de ~20 B fica no SSD e o PC tem 23,7 GB de RAM. Se a precisão mista errar, o modelo fica lento ou incoerente. Sem medição local, nenhum ganho vale.

**5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)**

- **Gabarito Rust (81.1):** segunda referência independente ao lado do loopy; aponta a primeira camada divergente. Falha se alguma peça estiver fora do erro máximo pré-definido (ex. 0,001).
- **Alarme de 32 palavras (81.2):** reprova se a lista das 32 próximas palavras mudar além do limite, o texto se separar antes da oitava palavra, houver repetição, velocidade cair >7% ou memória crescer >256 MB.
- **Conversa limpa (81.3):** mesma pergunta duas vezes sem fechar o programa deve dar mesma resposta. Falha se houver sobra de memória entre conversas (também é privacidade).
- **Planejador de placa (81.4):** nenhum plano simulado invade a folga de 512 MB; uso real na placa difere no máximo 10% do previsto.
- **Regra justa do rascunho (81.5):** só desliga o MTP/drafter se a queda de aceitação passar de 5 pontos ou da variação normal. Velocidade decide, não a taxa bruta.
- **Busca automática de bits (81.6):** começa em 4 bits e sobe para 8 só nas partes frágeis, medindo após cada mudança. Falha se o arquivo ficar >10% maior sem ganho de qualidade.
- **Arquivo que não se estraga (81.8):** gravação provisória + troca atômica; confere 4 KB de início e fim de cada parte. Falha se interromper a gravação deixar arquivo inutilizável.
- **Estado da arte:** bater o candidato banyohavlusu23 com avaliação aberta e KLD ≤ 0,05.

**6. O que roda em cada faixa de máquina**

- **(A) 8 GB RAM, sem placa:** não roda o Qwen4-35B inteiro. Só cabeça MTP/rascunho ou versão enxuta; tabela Engram no SSD, CPU apenas. Não é alvo.
- **(B) 16 GB, sem placa ou placa pequena:** CPU + offloading parcial; roda partes do corpo com tabela no SSD, lento. Serve para treino leve e teste de correção, não para uso fluente.
- **(C) 24 GB + placa 6 GB (PC do usuário):** alvo. Pesos do corpo em RAM, especialistas quentes na RTX 3050 (6 GB com folga 512 MB), tabela Engram no SSD com cache, motor Rust, precisão mista, MTP ativo. Tok/s só após medição no PC — não prometer números da nuvem.
- **(D) 32-64 GB + placa 12-24 GB:** mais especialistas na placa, maior cache da Engram, batch maior, treino LoRA local viável, MTP mais agressivo.

**7. Discordâncias do dossiê**

- Não trato “35 B total” como fato fechado: há divergência entre 35 B e 56,8 B; a tabela Engram de ~20 B não está claramente contada no total. Trato corpo e tabela como itens separados.
- Não copio abliteration/base “sem travas” (SelfForge gen-4); o adendo de 23/12 proíbe.
- Não afirmo que bateremos AIME 90,83/GPQA 86,6/Terminal-Bench 77,12 como garantia; são referências, não metas. O alvo é superar o candidato banyohavlusu23 com avaliação publicada.
- Não trato Qulac, ContextPipe, SVA, MV-Critic, Transparent-compact ou yasono-enpitsu como professores medidos: são candidatos não verificados no pacote. Só uso GhostCLI como juízes/geradores, com validação própria.
- Não uso LiteRT dentro do zylos (quebra a regra Rust e não há prova de ganho na RTX 3050); apenas como referência de gabarito (81.1).

**8. Como cada professor GhostCLI entra e o que medimos**

- **Opus 5.5:** juiz e revisor. Gera o corpus dourado em português, avalia saídas, decide promoção no portão. Medir: acordo do juiz com especialistas humanos, taxa de “não sei” calibrada.
- **Fable 5:** gera traços de código/debugging (dados de destilação, estilo fable-5-coding). Medir: HumanEval+/MBPP+/LiveCodeBench com IC95.
- **Sonnet:** raciocínio curto/adaptativo e agente/ferramentas (traços de planejamento e uso de terminal). Medir: tokens de raciocínio por tarefa, Terminal-Bench, BFCL v3, taxa de JSON válido.
- **GPT-6 Astra:** planejamento de longo horizonte e memória (traços de replanejamento e uso de memória externa). Medir: recall após 3 rodadas, taxa de plano seguido até o fim.

Todos geram dados, destilam, julgam e revisam; o nosso Qwen4 é o aluno. Prova de estado da arte: superar o candidato banyohavlusu23 nos mesmos benchmarks com avaliação aberta, KLD ≤ 0,05 e velocidade medida no PC alvo.

— private/nvidia/nemotron-3.5-super-120b-a12b via NVIDIA · entrada 9320 / saída 7685 tokens
