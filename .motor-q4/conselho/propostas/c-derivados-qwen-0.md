<!-- modelo: claude-opus-5-5 -->
# Derivados do Qwen4-35B-A3B: o que fazer, e como provar

## 1. O que fazer

Não perseguir um único "melhor derivado". O alvo é o **nosso Qwen4-35B-A3B em 4 bits**, com motor próprio em Rust, treinado com professores da GhostCLI. A receita, em ordem:

1. **Gabarito primeiro (81.1).** Sem referência independente, não se sabe se o motor calcula certo. Portar as versões de conferência do LiteRT (memória das camadas, atenção esparsa, roteador, fórmula da tabela Engram) para um Qwen4 em miniatura com pesos sorteados, e apontar a primeira camada que diverge.
2. **Alarmes (81.2, 81.3).** Comparar a lista das 32 próximas palavras antes/depois de cada mudança; reprovar se a velocidade cair >7% ou a memória crescer >256 MB. Teste de conversa limpa: mesma pergunta duas vezes, sem fechar o programa, resposta idêntica.3. **Comprimir com QUASAR estendido ao MoE.** O código do QUASAR só cobre atenção e MLP densos — falta especialista e roteador. Estender a ele, com política de precisão: roteador, atenção, especialista compartilhado e embeddings em 8 bits; os 256 especialistas em 4 bits. Busca automática por parte (81.6) decide o que sobe para 8 bits.
4. **Ensinar sem esquecer (SDS + AES).** Destilação on-policy com freio de entropia (SDS) para português, ferramentas e estilo do zylos; reforço de concisão (AES) para cortar tokens de pensamento sem perder acerto.
5. **Laço de portões (SelfForge).** O modelo faz tarefas reais, o resultado é conferido de verdade (compila, testa, mede), e um peso só é promovido se passar em 60 tarefas + 240 de regressão.
6. **Motor (81.4, 81.7, 81.8).** Planejador de especialistas GPU/RAM com folga de 512 MB; leitura de textos longos agrupando palavras pelo mesmo especialista; arquivo gravado em provisório e trocado de uma vez só.
## 2. De quem copiar

| Técnica | Fonte | Licença |
|---|---|---|
| QUASAR-QAT (quantização aprendida) | QUASAR-QAT, arXiv 2608.13966 | Apache-2.0 |
| SDS (destilação on-policy) | arXiv 2608.07935 | — |
| AES (concisão) | arXiv 2611.11901 | — |
| Gabarito e planejador | google-ai-edge/litert, `trtllm/*_reference.h`, `compiler/moe_placement.h` | Apache-2.0 |
| Candidato prioritário | banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF | Apache-2.0; dados CC-BY-4.0 |
| Referência de fidelidade | Geode q4i | — |
| Referência de raciocínio | Swift-Qwen4-35B-A3B (ukisai) | — |

## 3. Número esperado e contra quem
**Meta: KL ≤ 0,08 e top-1 ≥ 93,5%** contra o BF16 original — o nível do **Geode q4i**, o melhor fidelidade publicada. **Meta de raciocínio: Terminal-Bench 2.1 ≥ 77,1%** (o Swift-Qwen4 subiu de 70,11% para ~77,12%) e **−48% de tokens de pensamento** (Swift: −54,2% na mediana). **Meta de decisão: BFCL ≥ 98,5** (nível do Clef). Se o nosso modelo bater esses três números ao mesmo tempo, é melhor que qualquer derivado publicado, porque nenhum deles tem os três juntos.

## 4. Principal risco

**A tabela Engram de ~20 B de parâmetros (~10 GB a 4 bits) não caber no orçamento de 23,7 GB de RAM + 6 GB de GPU sem travar.** Se ela ficar no SSD, o prefetch assíncrono e o cache LRU precisam funcionar; nenhum derivado publicado provou isso. Se falhar, o modelo fica lento demais para ser útil — e a compressão dos especialistas não resolve.

## 5. Como provar na bancada

Critério que falharia se o trabalho estivesse errado: **81.2 com compressão exagerada de propósito deve reprovar** (lista das 32 palavras muda além do limite, ou velocidade cai >7%). E **81.3**: segunda conversa sem fechar o programa deve dar resposta idêntica — se sobrar estado da primeira, reprova. Para o modelo: KL e top-1 contra o BF16, medidos no PC real, não no cartão do autor.

## 6. Faixas de máquina

- **(A) 8 GB de RAM, sem placa:** só o corpo MoE em 4 bits (~18 GB) não cabe — precisa de Engram no SSD e especialistas carregados sob demanda. Viável como leitura lenta, não como chat.
- **(B) 16 GB, sem placa ou placa pequena:** corpo em RAM, Engram no SSD com cache. É o mínimo para chat decente.
- **(C) 24 GB + RTX 3050 6 GB (o PC do usuário):** planejador 81.4 coloca os especialistas mais usados na GPU (com folga de 512 MB e trava de um processo por vez), o resto na RAM, Engram no SSD. É onde o 81.7 (leitura de 8 mil palavras) deve mostrar ganho.- **(D) 32–64 GB, placa de 12–24 GB:** Engram em RAM, especialistas quentes na GPU, KV em 8 bits. É onde o treino (LoRA rank 32–64) e a busca 81.6 rodam rápido.

## Professores GhostCLI

- **Opus:** professor principal de raciocínio e código — gera traços longos, soluções de referência e testes.
- **Fable:** professor de estilo e concisão — gera traços de código e depuração (como o candidato prioritário, mas com mais domínios e em português).
- **Sonnet:** juiz de qualidade e de português — pontua respostas, detecta vazamento de idioma.
- **GPT-6 Astra:** juiz de decisão e de formato — verifica tool-calls e formato de saída.
- **Nemotron:** professor de velocidade e formato — exemplos de respostas curtas.

**Como batemos o candidato prioritário:** traços próprios via GhostCLI (não só o dataset do Fable-5), vários professores em vez de um, mais tensores treinados (não só atenção + GatedDeltaNet + especialista compartilhado), mais de 1 época com validação, e **avaliação publicada** — o candidato não tem nenhum benchmark no cartão.

**Discordância com o dossiê:** o dossiê trata o Swift como "o melhor" e o Geode como "melhor fidelidade", mas nenhum dos dois é o Qwen4-35B-A3B em 4 bits com motor próprio — são pontos de partida, não resposta. E o tamanho total é 56,8 B (corpo + Engram), não 35 B: o "35 B" conta só o corpo MoE.

— claude-opus-5-6 via GhostCLI · entrada 13189 / saída 1633 tokens
