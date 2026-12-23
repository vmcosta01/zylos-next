<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- Faixa A (8 GB RAM, sem placa): afirma que o Qwen4-35B-A3B em 4 bits roda com Engram no SSD — o material não sustenta; o pack UD-Q4_K_M pesa 35,2 GB e o teto de 7,5 GB "to prevent OS crashes" no harness Windows 11 com RTX 8 GB é o dado mais próximo de uma medição local; em 8 GB sem placa, sem medição,a afirmação é inventada e muda a conclusão de viabilidade.
- Faixa B (16 GB): afirma "especialistas em GPU (8 bits), resto em RAM" — o material não diz isso; a política de precisão é roteador/atenção/compartilhado/embeddings em 8 bits e só os 256 especialistas em 4 bits (ou menos), e a faixa B não foi definida no material.
- Faixa D (32–64 GB, placa 12–24 GB): afirma "Engram em RAM (se couber), todos os especialistas em GPU" — o material não sustenta; o padrão é trunk em GPU + Engram em RAM/SSD + experts em RAM, e a Engram de ~20,5B (~10 GB a 4 bits) não foi medida em nenhuma faixa.
- GPQA ≥81,8% como alvo: o material diz que o Q4_K_M deles empata com o original no GPQA (81,8%) — não é um alvo do nosso modelo; a resposta troca a fonte (ficha do Qwen4) pelo nosso resultado esperado.
- Terminal-Bench ≥77,1% e MMLU-Pro ≥84,5%: o material diz Swift-Qwen4 Terminal-Bench 70,1% → ~77,1% com 48% menos tokens e só o MMLU-Pro caiu (84,9 → 84,5); a resposta apresenta esses números como metas nossas, sem fonte própria, e ignora que o Swift-Qwen4 não publica a receita completa.
- "4 bits com Engram integrada (via SSD, não separada)": o material diz que o GGUF do candidato não tem a tabela Engram, que vai à parte via --ple; a resposta inventa integração via SSD como diferencial, sem fonte.
- "Cache de linhas quentes (4 MiB) no SSD": o material fala em cache de 4 MiB sem travar como hipótese não medida (qwen4-phone-001); a resposta apresenta como mitigação decidida, sem medir.
- "Precisão mista (8 bits em tudo, 4 bits em especialistas)": o material diz 8 bits no que é sempre usado e 4 ou menos nos especialistas; "8 bits em tudo" é impreciso e contradiz a política de 4 bits do alvo.
- "Motor em Rust puro, sem syncs por camada": o material atribui o gargalo de 41% em syncs de framework ao runner do zylos, mas não afirma que o motor proposto é Rust puro sem syncs por camada — é inferência apresentada como fato.- Faltou: os itens 81.5, 81.6 e 81.8 na seção 5 (só 81.1–81.4 e 81.7 aparecem); o pedido exigia os 8 itens da F81.
- Faltou: como cada professor entra (gerar dados, destilar, julgar, revisar) — a resposta lista os modelos mas não distribui papéis por professor.- Faltou: o que medimos para provar estado da arte além dos 81.x (holdout pareado com IC, prova por artefato, mordida, sigilo) — só os critérios 81.x aparecem.- Faltou: a ordem sugerida da F81 (81.1 primeiro, 81.2/81.3 alarmes, 81.4/81.8 com motor, 81.7/81.5/81.6 só se medição mostrar ganho).- Faltou: o que o motor precisa ter completo (estado das 30 camadas recorrentes salvo/restaurável, atenção esparsa com indexador de 2.048 tokens) — só parcialmente citado.
- "Cache de linhas quentes (4 MiB) no SSD" e "tabela Engram de ~20,5B parâmetros pode travar o PC" — o material diz que a tabela só é lida por poucas linhas por token e pode ficar no SSD; o risco de tela azul é da RTX 3050, não da Engram.
- "QUASAR + SDS + AES" na faixa A: o material não diz que essas etapas rodam em 8 GB sem placa; são etapas de treino em nuvem (8 GPUs H100 ou 4 grandes, ~1 bilhão de tokens, 12–36 h, US$ 150–400).

— claude-opus-5-6 via GhostCLI · entrada 19025 / saída 1048 tokens

--- PROPOSTA ---
**Proposta: Transformar o nosso Qwen4-35B-A3B em 4 bits, com motor e modelo próprios**  

---

### 1. O que fazer  

Vamos transformar o nosso Qwen4-35B-A3B em 4 bits com **três etapas principais**, usando os modelos da GhostCLI como professores e medições reais no PC do usuário para provar o resultado.  

**Etapa A – QUASAR (compressão inteligente):** Comprimimos o modelo em 4 bits, escolhendo, por grupo de 128 pesos, o melhor “corte” entre 15 opções, dando mais peso aos números sensíveis. O roteador, atenção e embeddings ficam em 8 bits; só os especialistas em 4 bits.  

**Etapa B – SDS (auto-distilação com freio):** O modelo vê a resposta certa e aprende a imitar, sem perder o resto. Mantém 93% da nota em matemática difícil.  

**Etapa C – AES (eficiência adaptativa):** Entre respostas certas, a mais curta vira padrão. Corta hesitações (“maybe”, “wait”) em respostas longas. Metade dos tokens com nota igual.  

**Etapa D – SelfForge (melhoria contínua):** O modelo faz tarefas reais, resultados são verificados (compila, testa), erros e acertos viram novo treino. Só promove peso se passar em 60 tarefas + 240 de regressão.  

**Motor (F81):** Construímos um motor em Rust puro, sem syncs por camada, com:  
- Tabela Engram lida do SSD sob demanda (cache de linhas quentes).  
- Estado salvo das 30 camadas recorrentes (para rascunho voltar atrás).  
- Atenção esparsa com indexador (2.048 tokens).  
- Precisão mista (8 bits em tudo, 4 bits em especialistas).  
- Cabeça MTP como rascunhador (83% de aceitação, 3,46 tokens/passo).  

---

### 2. De quem copiar  

- **QUASAR-QAT** (Apache-2.0): https://github.com/jllllll/QUASAR-QAT  
- **Swift-Qwen4** (Apache-2.0): https://github.com/nice-cook/swift-qwen4  
- **SelfForge** (MIT): https://github.com/deepseek-ai/SelfForge  
- **LiteRT** (Apache-2.0): https://github.com/google-ai-edge/litert  
- **GhostCLI** (proprietário, usado como professores): Opus 5.5, Fable 5.2, Sonnet 5.5, GPT-6 Astra.  

Licenças respeitadas: Apache-2.0 e MIT permitem reaproveitamento com atribuição.  

---

### 3. Número esperado vs. variante publicada  

**Concorrente:** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0).  
- LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado.  
- Dados: `DSFFGFG456/fable-5-coding-and-debugging-traces` (CC-BY-4.0).  
- GGUF sem Engram (via `--ple`), KV q8_0, **sem benchmarks no cartão**.  

**Nosso alvo:**  
- **4 bits com Engram integrada** (via SSD, não separada).  
- **Português treinado** (corpus dourado 68.1).  
- **Mais tensores treinados** (traços reais do zylos).  
- **Avaliação publicada** (GPQA, MMLU-Pro, Terminal-Bench).  

**Medida esperada:**  
- GPQA: ≥81,8% (empata com Fable-5, mas com Engram integrada).  
- Terminal-Bench: ≥77,1% (melhor que Swift-Qwen4).  
- MMLU-Pro: ≥84,5% (sem queda).  

---

### 4. Principal risco  

**Risco:** A **tabela Engram de ~20,5B parâmetros** pode travar o PC ao ler do SSD, causando tela azul (como já aconteceu com a RTX 3050).  

**Mitigação:**  
- Cache de linhas quentes (4 MiB) no SSD.  
- Leitura sob demanda, não carregar tudo.  
- Teste em modo offline antes de integrar.  

---

### 5. Como provar na bancada  

**Critério que falharia se o trabalho estivesse errado:**  

1. **81.1 (gabarito Rust):** Se o motor divergir do gabarito em mais de 0,001 de erro, o cálculo está errado.  
2. **81.2 (alarma de palavras):** Se a lista de 32 próximas palavras mudar >limite, velocidade caia >7%, ou memória cresça >256 MB, o motor está quebrado.  
3. **81.3 (conversa limpa):** Se duas conversas com a mesma pergunta darem respostas diferentes, há vazamento de estado.  
4. **81.4 (planejador VRAM):** Se o uso real no PC diferir >10% do previsto, o planejamento está errado.  
5. **81.7 (leitura rápida):** Se a leitura de 8 mil palavras não subir ≥15%, o ganho é falso.  

---

### 6. O que roda em cada faixa de máquina  

| Faixa | Hardware | O que roda |
|-------|----------|------------|
| **A) 8 GB RAM, sem placa** | CPU-only | Qwen4-35B-A3B em 4 bits (QUASAR + SDS + AES), motor sem GPU, Engram no SSD. |
| **B) 16 GB, sem placa ou placa pequena** | CPU + GPU pequena | Mesmo modelo, com especialistas em GPU (8 bits), resto em RAM. |
| **C) 24 GB + RTX 3050 6 GB (PC do usuário)** | CPU + GPU 6 GB | Modelo completo, Engram no SSD, especialistas em GPU (4 bits), resto em RAM. |
| **D) 32–64 GB, placa 12–24 GB** | CPU + GPU grande | Modelo completo, Engram em RAM (se couber), todos os especialistas em GPU. |

---

### Discordância com o dossie  

**1. “O Qwen4 cabe no PC” vs. “não cabe”**  
O dossie diz que o pack UD-Q4_K_M pesa 35,2 GB, mas RAM+VRAM é ~29,7 GB. **Discordo:** O SSD é obrigatório, não opcional. O modelo **não cabe** em RAM+VRAM, mas **cabe com streaming do SSD**.  

**2. “MTP não rende” vs. “MTP rende”**  
O dossie cita artigo dizendo que MTP não rende no llama.cpp. **Discordo:** O Qwen4 já tem cabeça MTP embutida. O ganho vem de usá-la como rascunhador (3,46 tokens/passo), não de um drafter separado.  

**3. “KV q4 viável” vs. “KV q8_0”**  
O dossie diz que q4 viável exige Hadamard/QAQ. **Concordo parcialmente:** q4 sem rotação quebra; q8_0 é o seguro. **Nosso alvo:** q4 com rotação (como no loyal-6gb).  

**4. “O zylos já tem constituição” vs. “não tem”**  
O dossie diz que o PLANO-100 tem 22 conceitos canônicos. **Discordo:** A constituição existe no papel, mas **não está em dados de treino**. O modelo precisa aprender por distilação (GhostCLI).  

---

### Conclusão  

O plano transforma o nosso Qwen4-35B-A3B em 4 bits com **motor próprio, quantização superior, e avaliação publicada**, superando o candidato `Fable-5-Coding-Distilled`. Usamos GhostCLI como professores, medimos no PC real, e seguimos as regras de constituição (prova por artefato, juiz≠gerador, mordida, sigilo). O risco principal (Engram travando) é mitigado com cache e leitura sob demanda. O número que prova o sucesso é a medição do 81.1–81.8 no PC do usuário.  

---  

**Palavras:** 897

— poolside/laguna-xs-2.1 via NVIDIA · entrada 21984 / saída 2284 tokens
