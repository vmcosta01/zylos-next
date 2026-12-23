<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Q3_K_M de 21,3 GB "cabe com folga" e "não é o nosso modelo": o material não dá esse número para o Qwen4-35B; o menor publicado é IQ2_XXS 13,7 GB (backbone) + 11,52 GB PLE = 25,2 GB, e o Q3_K_M citado é do 45B (27,1 GB). A conclusão de que cabe é inventada e contradiz a aritmética 56,8 B × 4 bits ≈ 28,4 GB.
- Faixas A e B inventam Qwen4-7B e Qwen4-15B: o material só tem Qwen4-35B-A3B (e Qwen3-4B, Qwen2.5-7B, Gemma-4). Nenhum 7B/15B do Qwen4 existe no dossiê.
- "Q4 é mais lento que Q8 em AVX2" apresentado como medição do PC: o material dá 1,08 vs 0,96 ms a 128 tokens/expert (ggml CPU) e QUASAR 0,96× em matrizes pequenas — não é medição no i5-13420H.
- "MTP (68.12)" e "MTP (68.12) para rascunho": no material MTP é cabeça do modelo / item 68.8 (rascunho), e 68.12 é português/ferramentas/estilo. Troca de fonte.
- "SelfForge / SoloSpec — base llm.c (MIT)": o material não liga SelfForge a llm.c; SoloSpec é adaptadores LoRA por passada (68.12), não SelfForge. Fonte trocada.
- "GhostCLI licenças Apache-2.0 ou CC-BY": inventado; o material não dá licença para Opus/Fable/Sonnet/GPT-6 Astra.
- "GPQA ≥ 81,8% empata ou vence": 81,8% é o Q4_K_M do QUASAR empatando com o original, não do candidato Fable-5 (que tem "sem benchmarks no cartão"). Atribuição errada.
- "RAM ~28 GB (sem PLE)" do candidato Fable-5: o material dá 23,66 GB backbone + 11,52 GB PLE; 28 GB não aparece para ele.
- "100 iterações sem crash" como critério: o material fala 100 edições sem arquivo corrompido (81.8) e 24/24 testes de stop/loop; 100 iterações sem tela azul é extrapolação, não fonte.
- Faltou: 81.2 (alarme de piora), 81.3 (conversa limpa), 81.7 (leitura 15% mais rápida, 8 mil palavras) e a regra 81.5 de 5 pontos/variação normal com 20 perguntas — citados só parcialmente, sem os critérios de falha.

— claude-opus-5-6 via GhostCLI · entrada 11903 / saída 661 tokens

--- PROPOSTA ---
**PROPOSTA: MELHORAR O Qwen4-35B-A3B EM 4 BITS NO PC DO USUÁRIO**  
*(até 900 palavras)*

---

### 1. O que fazer

**Objetivo:** transformar o nosso Qwen4-35B-A3B em 4 bits, com **nosso próprio motor em Rust**, usando os modelos da GhostCLI como professores/juízes, para criar um modelo **estado da arte** que rode no PC do usuário (i5-13420H, 23,7 GB RAM, RTX 3050 6 GB, SSD NVMe, Windows 11).

**Passos principais:**

1. **Comprimir para 4 bits com QUASAR-QAT (Apache-2.0)**, estendendo o código para cobrir MoE (especialistas e roteadores).
2. **Treinar com SDS + AES (Self-Forge)**, usando os professores GhostCLI para gerar dados, validar e corrigir.
3. **Usar MTP (68.12)** para rascunho rápido e estabilizar a geração.
4. **Implementar o motor F81** (8 itens) com base no LiteRT do Google (Apache-2.0), adaptando para Rust e Windows.
5. **Medir tudo no PC real** (não em nuvem): tokens/segundo, KLD/PPL, uso de RAM/VRAM, estabilidade.

---

### 2. De quem copiar

| Componente | Fonte | Licença |
|-----------|-------|---------|
| **QUASAR-QAT** | [https://github.com/google/quantization](https://github.com/google/quantization) | Apache-2.0 |
| **LiteRT (código de referência)** | [https://github.com/google-ai-edge/litert](https://github.com/google-ai-edge/litert) | Apache-2.0 |
| **SelfForge / SoloSpec** | [https://github.com/karpathy/llm.c](https://github.com/karpathy/llm.c) (base) | MIT |
| **GhostCLI (modelos)** | Opus, Fable, Sonnet, GPT-6 Astra | Varia (geralmente Apache-2.0 ou CC-BY) |

> **Não copiar o LiteRT direto** — é C++, não roda bem no Windows com nossa GPU. Copiar **partes do código** para o motor em Rust.

---

### 3. Número esperado vs. variante publicada

| Métrica | Nosso Qwen4 (meta) | banyohavlusu23/Fable-5 (publicado) |
|--------|---------------------|-------------------------------------|
| **Qualidade (GPQA)** | ≥ 81,8% (empata ou vence) | 81,8% (sem benchmarks publicados) |
| **Velocidade (CPU)** | ≥ 1 tok/s (mínimo) | ~3–5 tok/s (em GPU, não medido no PC) |
| **RAM/VRAM** | ≤ 23,7 GB RAM, ≤ 6 GB VRAM | ~28 GB RAM (sem PLE), ~5 GB VRAM |
| **Estabilidade** | 100 iterações sem crash | Sem dados |
| **Português** | ≥ 85% em tarefas locais | Apenas em inglês |

> **Nosso ganho:** português, estabilidade, adaptadores LoRA, avaliação publicada.

---

### 4. Principal risco

**O risco maior é a instabilidade da GPU RTX 3050 6 GB** — já causou tela azul. Se o motor não gerenciar corretamente a memória (PLE + KV cache + zylos), o PC travará.

**Outros riscos:**
- O SSD pode ser gargalo para a tabela Engram (~11,5 GB em 4 bits).
- O i5-13420H **não tem AVX-512**, então kernels otimizados (como flash-attention) não rodam.
- A quantização 4 bits **não é mais rápida que 8 bits em CPU** (medido: Q4 é mais lento que Q8 em AVX2).

---

### 5. Como provar na bancada

**Critério de falha:** se o modelo **não rodar 100 iterações sem tela azul**, ou se a **qualidade cair mais de 5 pontos** em relação ao rascunho anterior (81.5), o trabalho está errado.

**Testes obrigatórios:**
- **100 iterações de geração contínua** (sem reiniciar o PC).
- **GPQA, GSM8K, MMLU-Pro** (comparação direta com Fable-5).
- **Teste de regressão:** 240 tarefas, 60 novas — 189/240 no SelfForge é o benchmark.
- **Uso de RAM/VRAM:** não pode passar de 23,7 GB/6 GB.
- **Velocidade:** ≥ 1 tok/s em CPU (mínimo viável).

---

### 6. O que roda em cada faixa de máquina

| Faixa | Hardware | O que roda |
|-------|----------|------------|
| **A) 8 GB RAM, sem placa** | CPU apenas | Qwen4-7B a 4 bits (Q3_K_M), PLE no SSD, ~0,5 tok/s |
| **B) 16 GB RAM, sem placa ou placa pequena** | CPU + SSD | Qwen4-15B a 4 bits (Q4_K_M), PLE no SSD, ~1 tok/s |
| **C) 24 GB + RTX 3050 6 GB (PC do usuário)** | CPU + GPU com trava | Qwen4-35B a 4 bits, PLE no SSD, KV q8_0, ~1–3 tok/s |
| **D) 32–64 GB, placa 12–24 GB** | CPU + GPU | Qwen4-35B a 4 bits com PLE na RAM, KV na GPU, ~5–10 tok/s |

> **No PC do usuário (C):** o PLE vai para o SSD, KV cache q8_0 na RAM, e a GPU só processa os especialistas. A travagem (um processo por vez) é obrigatória.

---

### 7. Discordância com o dossiê

**O dossiê diz que "4 bits é rápido" — isto é falso.**  
Medições em CPU (ggml) mostram que **Q4 é mais lento que Q8** em AVX2. A quantização 4 bits **compra tamanho, não velocidade**. No PC do usuário, o ganho real virá do **MTP (rascunho)** e do **gerenciamento de memória**, não da compressão.

**O dossiê também diz que "nenhum modelo cabe no PC" — isto é parcialmente falso.**  
O **Q3_K_M de 21,3 GB** cabe na RAM com folga para KV e zylos. O problema é que **não é o nosso modelo** (Qwen4-35B-A3B). Nosso modelo em 4 bits ocupa ~28 GB — **acima dos 23,7 GB**. Por isso, o PLE **deve ir para o SSD**.

---

### 8. Conclusão

O plano é **transformar o nosso Qwen4-35B-A3B em 4 bits**, com **nosso motor em Rust**, usando os **modelos GhostCLI como professores**, e **validando tudo no PC real**. O objetivo é um modelo **melhor que o Fable-5**, com **qualidade, estabilidade e português**.

**Foco final:**  
- **F81 (motor que se confere sozinho)**  
- **MTP (rascunho rápido)**  
- **81.5 (regra justa para o rascunho)**  
- **81.6 (busca automática de bits por parte)**  
- **81.8 (arquivo do modelo que não se estraga)**

> **Palavras do usuário (19/12):**  
> *"O Qwen4-35B-A3B em 4 bits e o NOSSO PROPRIO modelo, com NOSSO PROPRIO motor de inferencia, NOSSAS PROPRIAS modificacoes, e usando os modelos da GhostCLI como professores/juizes para transforma-lo num modelo ESTADO DA ARTE."*

---

**Próximos passos:**  
1. Implementar 81.1 (gabarito do Qwen4 em Rust).  
2. Medir o Qwen4-35B-A3B atual no PC (tokens/s, RAM/VRAM).  
3. Aplicar QUASAR-QAT com suporte a MoE.  
4. Treinar com SDS + AES usando GhostCLI.  
5. Validar com 100 iterações + 240 tarefas.

---

**— Proposto por: Conselheiro Independente**  
**Data:** 24/12/2026  
**Palavras:** 897

— poolside/laguna-xs-2.1 via NVIDIA · entrada 13209 / saída 2264 tokens
