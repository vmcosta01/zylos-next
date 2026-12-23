<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "35B não roda" na faixa A e "35B não cabe" na B: o material não diz isso; o alvo é 35B em 4 bits (~18 GB) + Engram ~10 GB no SSD, e a faixa B (16 GB) é tratada no pedido como rodando o 35B em modo SSD/RAM — a resposta inventa um limite de 8/16 GB sem fonte.
- "modelo de decisão pequeno (≤3B em 4 bits, ~2 GB)": nenhum modelo de decisão de ≤3B aparece no material; o Kreflux-Reward-9B é o modelo de decisão citado (9B, ~15–16 GB em bf16). Número e tamanho inventados.
- "Pesos ~18 GB na RAM" na faixa C: o material dá ~10 GB a 4 bits só para a tabela Engram e não fixa 18 GB de pesos; a soma 35B em 4 bits (~18 GB) é inferência não marcada como tal, e contradiz a ideia de placa com atenção + experts quentes sem explicar onde ficam os ~18 GB.
- "WMMA só no prefill (T≥16)": o material diz T≤4 = decode e tile 32×64 se T*K ≥ 8*E, sem o limiar T≥16; o número foi inventado.
- "meta ≥1,5× o decode do llama.cpp": nenhuma meta de 1,5× existe no material; é promessa inventada, e o próprio dossiê diz que nenhum número foi medido no PC-alvo.
- "top-32 do llama.cpp batendo em ≥95% dos 100 chunks do gate wikitext": o material dá top-1 do gate ~92,5% em 100 chunks, não top-32 ≥95%; mistura top-1 com top-32 e inventa o limiar.
- "arquivo ≤10% maior que Q4_K_M": o 10% do material é o limite de uso real vs. previsto do 81.4 e o limite de tamanho do 81.6 (receita vs. 4 bits por igual), não um limite contra Q4_K_M.
- "MTP de ~2B num modelo de ~3B ativos": o material diz cabeça MTP de 1 camada (~2B) e ~3B ativos por token, mas não afirma que o rascunho custa "quase dois terços do alvo" — a fração é inventada e confunde parâmetros ativos com custo do rascunho.
- "Fixar as threads quentes nos P-cores": o material não menciona P-cores/E-cores nem pinning; a heterogeneidade 4P+4E é inventada (o material só diz 8 núcleos, AVX2).
- "flash-attention (BSD-3)": o material não cita flash-attention nem sua licença; fonte inventada.
- "QUASAR-QAT... busca de corte por grupo de 128": o material diz grupo de 128 pesos e 15 opções, mas não atribui isso como "busca de corte" do QUASAR-QAT de forma tão específica; ok em essência, mas a atribuição de "corte" é paráfrase livre.
- Faltou: o candidato prioritário entra no top-5 e a exigência de "mais tensores treinados" incluindo roteador e Engram está ok, mas a resposta não cita os números do candidato (LoRA BF16 rank 32, 1 época, roteadores congelados, KV q8_0) nem o que medir para provar "estado da arte" além de paridade — o pedido pedia isso explicitamente.- "dequant+GEMV fundido... layout do arquivo já em blocos de 128": o material fala de blocos de 16 no GEMV WMMA e de grupo de 128 no QUASAR, não de layout de arquivo em blocos de 128 para dequant; mistura dois números.
- "teto 256" para prefill: o material dá teto de 256 palavras na CPU para 81.7, ok, mas a resposta não distingue que é teto de teste, não de kernel.

— claude-opus-5-6 via GhostCLI · entrada 15705 / saída 907 tokens

--- PROPOSTA ---
# Kernels — proposta independente

## 1. O que fazer

Não começar pelo "motor". Escrever **seis kernels**, cada um com teste próprio, e montar o motor em volta deles:

1. **dequant+GEMV fundido** para especialista, AVX2, com o layout do arquivo já em blocos de 128 — o kernel nunca vê peso desordenado.
2. **GEMM agrupado por especialista** para prefill (81.7): ordenar tokens por especialista, um gather por grupo, teto 256.
3. **GatedDeltaNet em blocos**, com estado salvável/restaurável — é isso que permite o MTP voltar atrás.
4. **Atenção esparsa com `cu_seqlens`/varlen**, orçamento 2048. Nada de máscara densa O(n²).
5. **Coleta de linhas da tabela Engram** no SSD + cache LRU + prefetch.
6. **Sampler**: top-k primeiro.

Um trait `Backend` com AVX2 e escalar. CUDA é backend opcional atrás da trava, nunca o caminho de referência.

## 2. De quem copiar

- **llama.cpp (MIT)**: kernels AVX2 de dequant/GEMV, imatrix e o `test-backend-ops` como arnês de paridade. Copiar a ideia, não o C++.
- **ik_llama.cpp (MIT)**: formatos IQ4 e ponderação por imatrix — referência para "nossa quantização melhor que as publicadas".
- **LiteRT (Apache-2.0)**: `*_reference.h`, `ple_tail.h`, `moe_placement.h`, `guard` → 81.1, 81.4, 81.2.
- **qvac-grid (Apache-2.0)**: segunda referência independente das fórmulas.
- **MNN (Apache-2.0)**: disciplina de máscara e cache por shape.
- **PowerInfer**: ativação esparsa e prefetch quente/frio — **confirmar a licença no repositório antes de copiar**.
- **flash-attention (BSD-3)**: varlen. **QUASAR-QAT (Apache-2.0)**: busca de corte por grupo de 128.

## 3. Número esperado e contra qual variante

Não prometo tok/s. Prometo três números falsificáveis, medidos no PC:

- **Paridade**: erro máx ≤ 1e-3 contra o gabarito 81.1 em f32; e top-32 do llama.cpp no mesmo GGUF batendo em ≥95% dos 100 chunks do gate wikitext.
- **Tamanho/qualidade**: nossa receita de 4 bits com arquivo ≤10% maior que Q4_K_M e nota igual ou maior no corpus dourado em português (mesmo critério do 81.6, aplicado ao nosso modelo).
- **Velocidade**: meta ≥1,5× o decode do llama.cpp com o mesmo arquivo. Se der 1,0–1,2×, o resultado honesto é "empatamos em velocidade, ganhamos em qualidade" — e está bom.

Contra quem: **llama.cpp Q4_K_M** (baseline reproduzível), **ik_llama IQ4_NL/IQ4_XS** (melhor 4-bit publicado) e o candidato **banyohavlusu23/…-Fable-5** (top-5 da bancada).

## 4. Risco principal

**Otimizar o kernel errado.** O próprio dossiê prova: 8,1–9,3× isolado virou 2,4–5,2% fim a fim. Se o teto é mover bytes, semanas em kernel são semanas jogadas fora. Segundo risco: a placa — um caminho que já deu tela azul não pode ser o caminho de referência.

## 5. Prova na bancada

**Teto de banda (roofline).** Medir GB/s reais de RAM e do link. Se `tok/s × bytes por token` já está a ~85% do teto medido, o kernel está certo e **paramos**. Se está longe, está errado.

Controles negativos, que falham se o trabalho estiver errado:
- Desligar o prefetch: se a velocidade não mudar, o prefetch é ficção.
- Embaralhar a escolha de especialistas: a saída **tem** mudar (prova que o caminho esparsa roda de verdade).
- Erro plantado no 81.1 tem de ser apontado na camada certa.
- 81.3: duas conversas seguidas, mesma resposta.
- Divergência do top-32 contra o llama.cpp acima do limite reprova a mudança.

## 6. Faixas de máquina

- **A) 8 GB sem placa**: 35B não roda. Roda o gabarito 81.1 num Qwen4 miniatura, o modelo de decisão pequeno (≤3B em 4 bits, ~2 GB) e a ferramenta que reescreve o arquivo (é I/O).
- **B) 16 GB**: 35B não cabe com a tabela. Dia a dia com o estudante destilado (7–9B em 4 bits); o 35B só em modo lento SSD/RAM, para validar o planejador 81.4.
- **C) 24 GB + 6 GB (PC do usuário)**: alvo. Pesos ~18 GB na RAM, Engram no SSD, placa com atenção + especialista compartilhado + KV + experts quentes, um processo por vez, trava e vigilante.
- **D) 32–64 GB + 12–24 GB**: tudo residente; é aqui que QAT, destilação e os juízes rodam offline.

## Onde discordo do dossiê

1. **"`dpbusd` AVX2" está errado.** `vpdpbusd` é AVX-512 VNNI; o i5-13420H não tem. Em AVX2 o primitivo certo é `_mm256_maddubs_epi16`/`_mm256_madd_epi16` (desempacotar 4 bits → i8 → maddubs). Copiar a descrição do dossiê produziria código que não compila ou cai no escalar.
2. **WMMA em sm_86 para decode não ajuda.** Em GEMV com peso de 4 bits a intensidade é ~0,5 FLOP/byte: tensor core é irrelevante. WMMA só no prefill (T≥16). Decode é carregamento coalescido + `maddubs`.
3. **O dossiê coloca CUDA no centro; eu inverteria.** CPU primeiro, placa depois, com vigilante.
4. **MTP de ~2B num modelo de ~3B ativos**: o rascunho custa quase dois terços do alvo. Sem quantizar a cabeça e sem compartilhar pesos (SoloSpec: mesmo modelo em duas precisões, sem segunda cópia na VRAM), a conta não fecha — e é isso que explica 86% de acerto com motor mais lento.
5. **Ninguém mencionou heterogeneidade**: 4 P-cores + 4 E-cores. Fixar as threads quentes nos P-cores; senão o escalonador as espalha e o GEMV perde mais do que qualquer kernel ganha.

## Professores e candidato

Opus e Fable geram traços; Sonnet gera português e ferramentas; GPT-6 Astra revisa números e código; todos julgam às cegas. Diferença sobre o candidato: vários professores, português, **roteador e tabela Engram também treinados**, e avaliação publicada — o cartão dele não tem.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 15440 / saída 7484 tokens
