<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Faixa A inventada: "Apenas Qwen4-35B em 8 bits" — com 8 GB de RAM o modelo de 35B nem em 4 bits cabe (só a tabela Engram é ~10 GB a 4 bits); 8 bits seria ~35 GB. O material não sustenta nada rodando em A.
- Faixa D inventada: "toda a tabela Engram na placa" — a tabela é ~10 GB a 4 bits; placa de 12 GBnão comporta tabela + modelo + KV. Não está no material.
- Números inventados sem fonte: decode ≥7 tok/s, prefill ≥150 tok/s, "KLD < 0,001" (o 0,001 do material é erro máximo de contas, não KLD), "manter nota ≥ 81,8%" em GPQA/Terminal-Bench/LiveCodeBench (81,8% é só GPQA do Q4_K_M).
- "NVFP4 não funciona" na 3050: o material diz que roda com ativações Q8, só compactação de pesos, sem ganho de tensor core — não "não funciona".
- "MTP rende 83% de aceitação" atribuído ao dossie: 83% é do QUASAR; o PC do usuário mediu 86% e ficou mais lento. Confundiu as duas medições.- Faltou: SoloSpec, SDS e AES como itens nomeados (só aparecem como "SelfForge, SDS, AES" na lista de cópia, sem explicação); QUASAR-QAT citado sem os números-chave (41,0 vs 41,1; 93% vs 53%; 70,1%→77,1%; 189/240 vs 174/240); 81.4/81.5/81.6/81.7/81.8 sem detalhes (folga 512 MB, 5 pontos, 15% em 8 mil, 4 KB, SHA-256); faixas A–D do pedido original não foram tratadas como "o que roda" com base no material — foram preenchidas com palpites.
- "24 GB RAM" no lugar de 23,7 GB (menor, mas impreciso); assinatura "claude-opus-5-6" copiada do modelo errado (o autor é poolside/laguna-xs-2.1).

— claude-opus-5-6 via GhostCLI · entrada 15416 / saída 522 tokens

--- PROPOSTA ---
**PROPOSTA PARA OS KERNELS DO NOSSO QWEN4-35B-A3B**  
*(até 900 palavras, português simples)*

---

### 1. O que fazer

Construir um **motor próprio em Rust** para rodar o **Qwen4-35B-A3B em 4 bits** no PC do usuário (i5-13420H, 24 GB RAM, RTX 3050 6 GB). O motor deve:

- Suportar **quantização 4 bits** nos especialistas e **8 bits** no roteador, atenção e embeddings.
- Lidar com a **tabela Engram (~20 B)** lendo do SSD sob demanda, com cache de linhas mais usadas.
- Usar **prefetch de experts** para equilibrar CPU, RAM e GPU.
- Incluir **cabeça MTP** para rascunho rápido.
- Ter **testes de paridade** com o gabarito (81.1) e **alarmes de regressão** (81.2, 81.3).

O objetivo é **melhorar o modelo**, não só adaptar um existente.

---

### 2. De quem copiar

**Repositórios/artigos com licença aberta:**

- **llama.cpp** (MIT): referência para GGUF, quantização Q4_K_M, KV cache Q8_0, prefix caching.
- **loopy** (MIT/Apache): gabarito de paridade para Qwen4.
- **qvac-grid** (Apache-2.0): segunda fonte independente para conferir fórmulas.
- **LiteRT** (Apache-2.0): partes de código para gabarito, planejamento de memória e quantização automática.
- **QUASAR-QAT** (Apache-2.0): técnica de compressão com QAT para 4 bits.
- **SelfForge, SDS, AES**: artigos e métodos para treino contínuo.

---

### 3. Número esperado vs. variantes publicadas

- **Meta:** rodar o Qwen4-35B-A3B em 4 bits com **velocidade ≥ 7 tok/s no decode** e **prefill ≥ 150 tok/s** no PC do usuário.
- **Concorrente:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0), sem benchmarks no cartão.
- **Nosso diferencial:** usar **vários professores (GhostCLI)**, treinar em **português**, publicar **avaliação real**, e ter **motor próprio com gabarito**.

---

### 4. Principal risco

**O modelo pode perder qualidade em português ou matemática** se a compressão e o treino forem mal feitos. O risco maior é **não medir no PC real** e confiar em números teóricos.

---

### 5. Como provar na bancada

**Critério de falha:** se o modelo:

- Perder **mais de 5 pontos % no GPQA ou Terminal-Bench**.
- Caíra **mais de 7% na velocidade** ou subir **mais de 256 MB de RAM**.
- Gerar **respostas diferentes em perguntas repetidas** (81.3).
- Não passar no **teste de paridade kernel a kernel** (81.1).

---

### 6. O que roda em cada faixa de máquina

| Faixa | Hardware | O que roda |
|-------|----------|------------|
| **A** | 8 GB RAM, sem placa | Apenas Qwen4-35B em 8 bits (roteador, atenção, embeddings). Especialistas em CPU. |
| **B** | 16 GB RAM ou placa pequena | Qwen4-35B em 4 bits (especialistas), roteador em 8 bits. Parte dos experts na RAM. |
| **C** | 24 GB + RTX 3050 6 GB | Qwen4-35B em 4 bits com **tabela Engram no SSD**, **MTP ativado**, **prefetch de experts**. |
| **D** | 32–64 GB, placa 12–24 GB | Qwen4-35B em 4 bits com **toda a tabela Engram na placa**, **MTP otimizado**, **velocidade máxima**. |

---

### Discordo do dossie quando...

O dossie diz que **MTP rende 83% de aceitação**, mas no PC do usuário, **86% de aproveitamento ainda deixou o motor mais lento**. Isso é um erro de cálculo: **a velocidade, não a taxa, é o critério final**. O dossie também fala que **NVFP4 é o futuro**, mas na RTX 3050 (sm_86), **NVFP4 não funciona** — só INT4/AVX2 dá ganho real.

---

### Como os professores entram (GhostCLI)

- **Opus e Fable:** geram **traços de codificação e debugging** (dados para treino).
- **Sonnet:** gera **dados em português**.
- **GPT-6 Astra:** revisa e julga respostas.
- **Destilação:** o professor gera a resposta; o aluno aprende imitando.
- **Julgamento:** juízes medem qualidade, velocidade e regressão.

---

### O que medimos para provar estado da arte

1. **Paridade de logits** com llama.cpp (KLD < 0,001).
2. **GPQA, Terminal-Bench, LiveCodeBench** — manter nota ≥ 81,8%.
3. **Velocidade no PC real** (tok/s no decode e prefill).
4. **Zero regressões** no laço de 240 tarefas.
5. **Publicação de resultados** (não apenas números teóricos).

---

### Conclusão

O plano é **melhorar o Qwen4-35B-A3B com nosso próprio motor**, aprendendo com llama.cpp, loopy, LiteRT e GhostCLI. O foco é **medir no PC real**, não copiar teoria. O candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` é bom, mas **não tem benchmarks no cartão** e **não usa português**. Nosso diferencial é **professor múltiplo, avaliação pública e motor próprio**.

— *claude-opus-5-6 via GhostCLI*

— poolside/laguna-xs-2.1 via NVIDIA · entrada 18157 / saída 1672 tokens
