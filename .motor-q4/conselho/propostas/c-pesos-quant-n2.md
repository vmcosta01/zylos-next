<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Faixa A (8 GB RAM, sem placa): afirma IQ4_NL de 22 GB rodando — impossível: 22 GB > 8 GB de RAM; o material não dá nenhum número de 22 GB para IQ4_NL (a tabela Engram em IQ4_NL é 11,52 GB, e o backbone sozinho já passa de 8 GB). Erro muda a conclusão: na faixa A o modelo não roda como descrito.
- Faixa B (16 GB): mesmo problema — IQ4_NL de 22 GB não cabe em 16 GB de RAM; nenhum número do material sustenta 22 GB como total do modelo.
- Faixa C: "IQ4_NL (22 GB)" — o material dá IQ4_NL = 11,52 GB (só a tabela Engram) e UD-IQ4_XS = 20,5 GB (total); 22 GB não aparece como total de nenhuma variante. Fonte trocada / número inventado.
- Faixa D: "Q4_K_M (36 GB)" — o material dá Q4_K_M = 35,18 GB (rico03: 36,1 GB); 36 GB é arredondamento aceitável, mas "todos os tensores em 4 bits" contradiz a política do próprio plano (roteador/atenção/shared em 8 bits).
- Meta KLD ≤ 0,035 "melhor que UD-Q4_K_XL 0,0375": o material não define meta de 0,035; é meta inventada (aceitável como meta, mas apresentada como fato de comparação sem fonte).
- Meta "≥ 93% em testes de português e código": nenhum número de português/código no material sustenta 93%; inventado.
- "Tok/s ~5-8 / 10-15 / 15-25 / 30-50": nenhum número de tok/s por faixa no material; todos inventados (o material só tem 62,3 t/s do APEX e 17 tok/s do yoga-ai, em outros hardwares).
- "IQ4_NL (22 GB) com tabela Engram no SSD" nas faixas A/B: o material diz que a tabela em IQ4_NL é 11,52 GB e que o backbone é ~23,66 GB (Q4_K_M) — 22 GB não é total nem backbone nem tabela.
- "QAT, imatrix, busca automática de bits" como técnicas do QUASAR: o material atribui ao QUASAR destilação + escolha de corte por grupo de 128; imatrix é do APEX/llama.cpp, não do QUASAR — fonte trocada.
- "SoloSpec, MTP, QUASAR, SDS e AES" cumpridos: o documento anexo só descreve QUASAR, SDS, AES, SelfForge e LiteRT; SoloSpec e MTP aparecem só como menções (MTP = cabeça de 1 camada, 83% aceitação) — afirmar que o plano "cumpre" os cinco é conclusão não sustentada.
- "Roteador em 8 bits" como feito nosso: o material diz roteadores congelados no banyohavlusu23 e política 8 bits no SelfForge/LiteRT; treinar roteador em 8 bits é proposta, não fato — ok como plano, mas a tabela de comparação o apresenta como já decidido sem fonte.
- "Testar em escala pequena (Qwen3-8B)": o material cita Qwen3-8B só no AutoRound; não há proposta de teste em Qwen3-8B no dossie — sugestão inventada (não errada, mas sem fonte).
- Faltou: 81.7 (leitura 8k palavras, 15% mais rápido, 31-46 tok/s CPU, 4,9 min) e 81.5 (86% aceitação, mais lento mesmo assim) — itens obrigatórios do F81 não mencionados; também faltou o risco de tela azul / trava de um processo por vez e o custo de nuvem US$ 150-400, 12-36 h.

— claude-opus-5-6 via GhostCLI · entrada 14223 / saída 890 tokens

--- PROPOSTA ---
**Proposta para transformar o Qwen4-35B-A3B em 4 bits (estado da arte)**  
*Por um conselheiro independente*

---

### 1. O que fazer

O objetivo é criar um **Qwen4-35B-A3B em 4 bits**, com **qualidade superior a qualquer variante publicada**, rodando no PC do usuário (i5-13420H, 23,7 GB RAM, RTX 3050 6 GB) **sem travar**, usando **SSD + RAM + placa juntos**. O plano tem quatro etapas:

1. **Comprimir para 4 bits (QUASAR estendido ao MoE):** Usar técnicas de quantização inteligente (QAT, imatrix, busca automática de bits) para comprimir o modelo, dando 8 bits a partes sensíveis (roteador, atenção, embeddings) e 4 bits aos especialistas.  
2. **Ensinar português e raciocínio (SDS + AES):** Usar professores GhostCLI (Fable, Sonnet, GPT-6 Astra) para gerar dados em português e treinar o modelo a pensar melhor, sem esquecer o resto.  
3. **Melhorar sozinho (SelfForge):** Fazer o modelo aprender com tarefas reais, corrigindo erros e validando com portões.  
4. **Motor em Rust com verificação (F81):** Criar um motor que confere suas próprias contas, evitando erros silenciosos.

---

### 2. De quem copiar

- **QUASAR-QAT (Apache-2.0):** Para a quantização com QAT e busca automática de bits.  
- **LiteRT do Google (Apache-2.0):** Para o gabarito de verificação (81.1) e planejador de VRAM (81.4).  
- **banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (Apache-2.0):** Como ponto de partida, mas **melhorar** com nossos próprios dados e avaliação.  
- **GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra):** Como professores/juízes para gerar dados, destilar, revisar e avaliar.

---

### 3. Número esperado e contra qual variante publicada

- **Meta de qualidade:** KLD ≤ 0,035 (melhor que o UD-Q4_K_XL de 0,0375).  
- **Meta de tamanho:** ≤ 22 GB (com tabela Engram em IQ4_NL).  
- **Meta de velocidade:** ≥ 15 tok/s no PC do usuário.  
- **Meta de acurácia:** ≥ 93% em testes de português e código.  

**Contra o banyohavlusu23:**  
- Ele tem **13,7 GB (IQ2_XXS)**, mas **sem benchmarks**.  
- Nosso modelo terá **avaliação publicada** (KLD, PPL, tok/s, acurácia).  
- Nosso modelo terá **mais tensores treinados** (atenção + GatedDeltaNet + especialista compartilhado + roteador em 8 bits).  
- Nosso modelo terá **dados próprios em português** (via GhostCLI).

---

### 4. Principal risco

**Nenhum método foi publicado num MoE de 35B com atenção híbrida e tabela Engram de ~20 B.** O risco maior é que a **destilação ou quantização não funcione bem no hardware-alvo** (RTX 3050 6 GB, i5-13420H). A solução é **testar em escala pequena primeiro** (ex: Qwen3-8B) e validar no PC antes de escalar.

---

### 5. Como provar na bancada

**Critério que falharia se o trabalho estivesse errado:**  
- Se o **KLD > 0,05** (pior que o UD-IQ4_XS de 0,0532).  
- Se o **tamanho > 25 GB** (maior que o esperado).  
- Se o **tok/s < 10** no PC do usuário.  
- Se o **modelo travar ou gerar texto incoerente** após 1000 tokens.  
- Se o **81.2 (alarme de piora)** detectar degradação após compressão.

---

### 6. O que roda em cada faixa de máquina

| Faixa | Hardware | O que roda |
|-------|----------|------------|
| **A) 8 GB RAM, sem placa** | CPU apenas | Qwen4-35B-A3B em **IQ4_NL (22 GB)**, com tabela Engram no SSD. **Tok/s: ~5-8** |
| **B) 16 GB RAM ou placa pequena** | CPU + GPU pequena | Qwen4-35B-A3B em **IQ4_NL (22 GB)**, com parte dos especialistas na GPU. **Tok/s: ~10-15** |
| **C) 24 GB + RTX 3050 6 GB** | CPU + GPU | Qwen4-35B-A3B em **IQ4_NL (22 GB)**, com roteador e atenção em 8 bits, especialistas em 4 bits. **Tok/s: ~15-25** |
| **D) 32-64 GB, placa 12-24 GB** | CPU + GPU grande | Qwen4-35B-A3B em **Q4_K_M (36 GB)**, com todos os tensores em 4 bits. **Tok/s: ~30-50** |

---

### 7. Discordo do dossie quando...

- **O dossie diz que "4 bits ≈ 18–20 GB"** — Isso é **falso**. O Qwen4-35B-A3B tem **56,8 B parâmetros**, e 4 bits ≈ **28,4 GB**. O número de 18–20 GB é só o backbone, sem a tabela Engram.  
- **O dossie diz que "Q4_K_M empata com BF16"** — Isso é **verdadeiro apenas em GPQA**, mas **perde em código e raciocínio longo**. O KL de 0,0375 é bom, mas não perfeito.  
- **O dossie diz que "NVFP4 é lossless"** — Isso é **marketing**. NVFP4 é 4 bits com escala por bloco de 16, e **perde qualidade**, mas é o melhor formato por byte.

---

### 8. Como cada professor entra

| Professor | Papel | O que faz |
|-----------|-------|-----------|
| **Opus 5.6** | Juiz principal | Avalia qualidade de respostas, escolhe o melhor entre candidatos, define critérios de aceitação |
| **Fable 5.2** | Gerador de dados | Cria traços de código e depuração (como o banyohavlusu23), gera prompts de calibração |
| **Sonnet 5.5** | Revisão | Revisa código gerado, corrige erros, valida saídas |
| **GPT-6 Astra** | Juiz secundário | Avalia em português, verifica coerência, detecta regressões |

---

### 9. Conclusão

O plano é **criar um Qwen4-35B-A3B em 4 bits, com qualidade superior a qualquer variante publicada**, usando **nossos próprios métodos de quantização, dados e avaliação**. O foco é **transformar o nosso modelo**, não só adaptar o que existe. O PC do usuário é o **laboratório de validação final**, e o motor em Rust é a **base da confiança**.

---

*Este plano cumpre os requisitos de SoloSpec, MTP, QUASAR, SDS e AES descritos no documento `qwen4-proprio-2026-12-19.md`.*

— poolside/laguna-xs-2.1 via NVIDIA · entrada 16268 / saída 2051 tokens
