# Como fazer o nosso próprio Qwen4-35B-A3B em 4 bits (e o motor para ele) — 19/12/2026

Pedido do Victor (18/12): aprender com QUASAR-QAT, Swift-Qwen4, loyal-6gb, SelfForge (e o LiteRT, visto antes) como transformar o nosso próprio Qwen4-35B-A3B em 4 bits e o que o motor precisa ter. Material lido: código do QUASAR-QAT (Apache-2.0), 3 artigos (2608.13966 QUASAR, 2608.07935 SDS, 2611.11901 AES), patch do loyal-6gb, fichas do Swift e do SelfForge, config oficial do Qwen4. Leitura por Opus 5.5 via GhostCLI (12 pedidos); números-chave conferidos nos originais. Respostas e pacotes de leitura ficam fora do repositório.

## 1. O modelo que vamos transformar (config oficial)
- 35B no total, 3B ativos por token; 40 camadas: 30 recorrentes (Gated DeltaNet) e 10 de atenção esparsa (com indexador que olha só 2.048 tokens).
- 256 especialistas por camada, 8 escolhidos + 1 compartilhado; cada especialista é pequeno (512).
- Tabela de n-gramas (PLE/engram) só na camada 2: ~20,5B parâmetros (~10 GB a 4 bits), mas cada token lê poucas linhas. Pode ficar no SSD.
- Cabeça MTP de 1 camada (~2B) para adiantar texto.

## 2. A receita: 4 transformações, nesta ordem

### Etapa A — Comprimir para 4 bits sem perder qualidade (do QUASAR)
- Como funciona: o modelo original (16 bits) é o professor; a cópia comprimida aprende a imitar as respostas dele (destilação), e a cada passo o compressor escolhe, por grupo de 128 pesos, o melhor "corte" entre 15 opções, dando mais peso aos números mais sensíveis (medidos de graça pelo próprio otimizador).
- Resultado deles: em 4 bits a vantagem sobre métodos comuns é pequena (Qwen3-4B: 41,0 vs 41,1 pontos); em 2-3 bits é grande. No Gemma-4 pequeno em GGUF 4 bits: metade do erro do QAT oficial do Google. Na ficha do Qwen4: o Q4_K_M deles empata com o original no GPQA (81,8%).
- O que falta no código deles e teremos que fazer: o código só comprime atenção e MLP densos; especialistas e roteador do MoE não estão cobertos.
- Política de precisão (SelfForge + LiteRT + loyal): roteador, atenção, especialista compartilhado e embeddings em 8 bits; só os 256 especialistas em 4 bits (ou menos). Opcional: girar os pesos (Hadamard, como o loyal) antes de comprimir para tirar valores extremos; custa pouco por token.
- Custo estimado (palpite do modelo, não do artigo): 8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12-36 h, US$ 150-400. No artigo: 600 milhões de tokens e 5 h para um modelo de 4B.

### Etapa B — Ensinar o que queremos sem esquecer o resto (SDS, base do Swift)
- O professor é o próprio modelo vendo a resposta certa; o aluno é o mesmo modelo sem ver a resposta, gerando sozinho. Ele aprende com o que ele mesmo escreveu (on-policy) e um "freio" puxa de volta para o caminho certo quando ele erra cedo.
- Resultado: mantém 93% da nota em matemática difícil depois de treinar outra tarefa (treino comum mantém só 53%). Feito com LoRA.
- Para nós: é o jeito do 68.12 de ensinar português, as ferramentas e o estilo do zylos com os professores da GhostCLI sem quebrar o resto.

### Etapa C — Pensar menos sem errar mais (AES, a outra metade do Swift)
- Treino por reforço: entre várias respostas certas, a mais curta vira a régua; nas mais longas, só as palavras de hesitação depois da régua ("maybe", "wait") são desestimuladas. Respostas erradas não são punidas por tamanho.
- Resultado: metade dos tokens com nota igual ou maior (7B: 74,1% → 75,2% com 47% menos texto). No Swift-Qwen4: Terminal-Bench 70,1% → ~77,1% com 48% menos tokens; só o MMLU-Pro caiu (84,9 → 84,5).
- Truque do Swift para o MoE: cortar texto nas partes de especialistas e manter a atenção presa ao original (para não estragar tarefas longas de agente).
- Para nós: é o item 68.13 (controle do raciocínio). Numa CPU, metade dos tokens é quase o dobro de velocidade.

### Etapa D — Melhorar sozinho, com portões (SelfForge)
- Laço: o modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), acertos e falhas viram novo treino (SFT + DPO), e um novo peso só é promovido se passar nos portões (60 tarefas + 240 de regressão). Gen-3.2: 189/240 contra 174/240 do original, zero regressões. Adaptador LoRA rank 64 (889 MB).
- Para nós: é o laço noturno (F43.14/15) aplicado ao modelo: tarefas do zylos, conferência real, promoção só com portão. Atenção: a geração 4 deles usou uma base "sem travas" (abliterated); não copiar isso.

## 3. O que o motor (68.4-68.10) precisa ter por causa disso
1. Tabela de n-gramas lida do SSD sob demanda (só camada 2), com cache das linhas mais usadas.
2. Estado das 30 camadas recorrentes salvo e restaurável (para o rascunho do 68.8 voltar atrás).
3. Atenção esparsa com indexador (orçamento de 2.048 tokens) nas 10 camadas de atenção.
4. Precisão mista por tensor (8 bits no que é sempre usado, 4 ou menos nos especialistas) e, se adotarmos, a rotação Hadamard nas entradas.
5. Ligar e desligar adaptadores LoRA por passada (SoloSpec, adaptadores do 68.12).
6. Usar a cabeça MTP que já vem no modelo como primeiro rascunhador (o QUASAR mede 83% de aceitação, 3,46 tokens por passo).

## 4. Proposta de ordem
1. 68.2 passa a medir o Qwen4 (com a tabela no SSD) além do Qwen3.6.
2. Etapa A (QUASAR estendido ao MoE) no lugar do 68.3 atual: uma rodada de nuvem.
3. Etapas B e C juntas (SDS + AES), com os professores da GhostCLI gerando os dados, no 68.11-68.13.
4. Etapa D quando o laço noturno estiver pronto.
Tudo o que roda na nuvem é treino (Python é permitido só fora do sistema); o motor e o formato ficam em Rust.

## 5. Riscos
- Nenhum desses métodos foi publicado num MoE de 35B, exceto o Swift (sem a receita completa) e o SelfForge (sem números de custo).
- Custos de nuvem são estimativas; precisam de uma rodada pequena primeiro.
- Destilação pode piorar o português se os dados forem só em inglês: o corpus dourado em português (68.1) entra como portão.
