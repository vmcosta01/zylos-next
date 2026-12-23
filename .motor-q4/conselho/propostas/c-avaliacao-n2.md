<!-- modelo: poolside/laguna-xs-2.1 -->
<!-- revisado por: claude-opus-5-5 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-opus-5-5):
VEREDITO: ERRO_GRAVE
- "117k downloads" do Fable-5: inventado — o material atribui 117.407 downloads a mradermacher, não ao candidato banyohavlusu23.
- "modelo + tabela Engram (~28 GB)": errado — 28 GB é o total do modelo (56,8 B × 4 bits); a tabela Engram sozinha é ~20,5 B de parâmetros (~10 GB a 4 bits), já dentro do total.
- "KLD ≤ 0,01" como alvo geral: inventado — o material dá KLD < 0,01 só como padrão do Heretic 2.0; o alvo de Q4_K_M é ≤ 0,04.
- "Yanyun233 Q4-Mixed (KLD 0,00746)": incompleto/enganoso — o material dá faixa 0,00746–0,01177 por domínio, não um único valor.
- "BSOD da RTX 3050 — precisamos trava explícita (81.4)": fonte trocada — a trava é do pedido original; 81.4 é o planejador de alocação de especialistas, não a trava de um processo por vez.
- "4 bits é suficiente" como afirmação do dossiê: inventado — o material não afirma isso; a contradição real é "4 bits é suficiente" vs "4 bits perde qualidade".
- Faixas A/B: "roda só o motor sem Engram" / "carrega modelo comprimido sem Engram" — inventado; o material não diz que o modelo roda em 8/16 GB sem Engram, e o total a 4 bits (~28 GB) já excede essas RAMs.
- "≥ 15% mais rápido que baseline no PC": o 15% do material é o critério do 81.7 (leitura de 8 mil palavras), não um alvo geral de velocidade.
- Faltou: SoloSpec, MTP, QUASAR, SDS e AES como requisitos obrigatórios do adendo; o papel distinto de cada professor (Opus/Fable/Sonnet/GPT-6 Astra) e o que medir para provar estado da arte; e a comparação com o candidato (LoRA rank 32, 1 época, roteadores congelados, KV q8_0, --ple).

— claude-opus-5-6 via GhostCLI · entrada 14029 / saída 502 tokens

--- PROPOSTA ---
**1. O que fazer**  
Vamos transformar o Qwen4-35B-A3B em 4 bits com o nosso próprio motor Rust, seguindo a fase F81 “Motor que se confere sozinho”. Primeiro, criamos o gabarito (81.1) para conferir o motor. Depois, implementamos alarmes de piora (81.2) e teste de conversa limpa (81.3). Em seguida, o planejador de especialistas (81.4) e a regra justa para o rascunho (81.5) garantem estabilidade. A busca automática de bits (81.6) otimiza a compressão, e a leitura mais rápida (81.7) e o arquivo resistente (81.8) completam o motor. Tudo isso com os professores GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) gerando dados e julgando resultados.

**2. De quem copiar**  
Copiamos do **LiteRT do Google** (Apache-2.0) para o gabarito (81.1), alocar especialistas (81.4) e o arquivo resistente (81.8). Para compressão, usamos o **QUASAR-QAT** (Apache-2.0) e o **Swift-Qwen4**. Para dados e julgamento, usamos os professores GhostCLI: Opus 5.5, Fable 5.2, Sonnet 5.5 e GPT-6 Astra.

**3. Número esperado e comparação**  
Esperamos KLD ≤ 0,01 e perplexidade dentro de 5% do BF16. Em benchmarks (GPQA, GSM8K, HumanEval), superar o candidato banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF (sem benchmarks) e o Yanyun233 Q4-Mixed (KLD 0,00746). Velocidade: ≥ 15% mais rápido que baseline no PC do usuário.

**4. Principal risco**  
O risco maior é **thrashing de memória**: o modelo + tabela Engram (~28 GB) pode exceder os 23,7 GB de RAM, causando travamento. A placa RTX 3050 também pode causar BSOD se usada sem travas.

**5. Como provar na bancada**  
Prova crítica: se o KLD > 0,01 ou a perplexidade subir > 5% do BF16, o trabalho falha. Outro teste: se o modelo não passar no teste de conversa limpa (81.3) ou causar alarme de piora (81.2), está errado.

**6. Faixas de máquina**  
- **(A) 8 GB RAM sem placa**: roda só o motor sem Engram; modelo completo não cabe.  
- **(B) 16 GB sem placa ou placa pequena**: carrega modelo comprimido (4 bits) sem Engram; parte do KV em SSD.  
- **(C) 24 GB + RTX 3050 6 GB**: modelo completo com Engram em SSD + cache; risco de thrashing se não houver planejamento (81.4).  
- **(D) 32-64 GB + placa 12-24 GB**: roda tudo na RAM, sem streaming; ideal para benchmarks.

**Discordância do dossiê**  
O dossiê afirma que “4 bits é suficiente”, mas o candidato Fable-5 não tem benchmarks. Isso é risco: sem medição, não sabemos se 4 bits aguenta o MoE. Além disso, o dossiê não considera o BSOD da RTX 3050 — precisamos trava explícita (81.4). O número de “downloads” do Fable-5 (117k) não prova qualidade — popularidade ≠ estado da arte. Finalmente, o dossiê confunde “velocidade alegada” (3090/4090) com “velocidade real” (PC do usuário). Medimos no i5-13420H, não em GPU de datacenter.

— poolside/laguna-xs-2.1 via NVIDIA · entrada 16149 / saída 1053 tokens
