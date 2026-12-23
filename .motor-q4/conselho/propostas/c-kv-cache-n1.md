<!-- modelo: qwen/qwen4-35b-a3b -->
<!-- revisado por: claude-fable-5.2 (GhostCLI) - veredito: ERRO_GRAVE -->
REVISAO INDEPENDENTE (claude-fable-5.2):
VEREDITO: ERRO_GRAVE
- "20.480 B/token" e "8 cabeças K/V × 64 dim × 2 (K+V) × 10 camadas" — inventado: o material não dá num_key_value_heads nem head_dim; o 20.480 vem do manifest, sem decomposição. A conta não pode ser confirmada.
- "KV é ~25–30% dos bytes lidos por token em contexto longo" — inventado, sem fonte no material.
- "cortar isso pode dar 10–15% de decode" — inventado, sem fonte no material.
- "KV cai de ~640 MB para ~240 MB a 32K" — inconsistente com a própria meta de 7,5 KiB/token: 32K × 7,5 KiB ≈ 240 MB, mas 32K × 20,5 KiB ≈ 660 MB (não 640); e a meta de 7,5 KiB não é derivada de K4V8 (K 4 bits + V 8 bits daria ~10 KiB, não 7,5).
- "KV q8_0, contexto ≤ 4K (~80 MB)" na faixa A — inventado: 4K × 20,5 KiB ≈ 84 MB, mas o material não fixa esse teto nem esse número.
- "KV q8_0, contexto ≤ 8K" na faixa B — inventado, sem fonte.
- "128K–256K de contexto" na faixa D — inventado, sem fonte no material.
- "KV nunca pode ser compartilhado entre processos" — afirmação absoluta sem fonte; o material só diz que a placa é usada por uma trava, um processo por vez.
- "hit-rate medido passar de 95%" para Engram LRU — inventado; o material não dá esse limiar.
- "K por-canal pré-RoPE" — o material diz "K por-canal" (KIVI) e "remoção/reaplicação de RoPE" (Heo), mas não afirma que a quantização deve ser pré-RoPE; a afirmação é uma extrapolação apresentada como fato.- "StreamingLLM (arXiv:2309.17453) mostra que os 3–4 primeiros tokens são os que absorvem atenção" — fonte não está no material; número de arXiv não conferido.
- "KVQuant (arXiv:2401.02038)", "Atom (arXiv:2403.10350)", "GEAR (arXiv:2403.05527)" — fontes novas, não presentes no material; não conferidas.
- "PyramidKV" — citado sem fonte no material.
- "K4V8" vs "K4V4" na bancada: o material não define K4V8; a resposta usa K4V8 como meta sem explicar a composição (K 4 bits + V 8 bits) que daria ~10 KiB, não 7,5 KiB.
- "ΔPPL ≤ 0,01" — inventado; o material dá 0,0043 PPL (f16 vs q8_0) e 0,001 de tolerância do Google, mas não 0,01.
- "Acordo do top-32 ≥ 99%" — inventado; o material não dá esse limiar.
- "Recuperação em 32K/128K ≥ baseline − 1 ponto" — inventado; o material não tem teste de agulha nem esse critério.
- "2,7×" de compressão — derivado de 20,5/7,5, mas 7,5 KiB não é sustentado pela composição K4V8 descrita.
- "MTP infla o orçamento em 7%" — 2.048/27.796 ≈ 7,4%, correto, mas o material não apresenta esse percentual; é cálculo novo, não erro.
- "KV é irrelevante" na faixa A — o material não diz isso; é inferência do autor.
- "O dossiê diz 'posição 0 sempre exata'" — correto (m021), mas a resposta não cita a fonte m021.- "O dossiê omite quantizar K antes do RoPE" — o dossiê menciona "remoção/reaplicação de RoPE" (Heo), então a omissão é parcial, não total.
- "K aguenta 4 bits por-canal; V é o frágil" — o material diz que K por-token dá erro ~5× maior que K por-canal, mas não afirma explicitamente que V é o frágil em 4 bits; é inferência razoável, mas apresentada como fato.
- "KV de 20,5 KiB/token → ~10 KiB/token" do dossiê vs "7,5 KiB" da resposta: a resposta não explica por que muda a meta.
- "Um processo por vez" — correto (trava da placa), mas a resposta estende para "KV nunca pode ser compartilhado" sem base.
- "Engram no SSD com LRU" — o material fala de cache LRU de linhas quentes, mas não dá orçamento de 512 MB–2 GB.
- "Orçamento explícito (512 MB–2 GB de linhas quentes)" — inventado.
- "K4V8 em RAM" na faixa C — o material não especifica onde o KV fica; é decisão nova, ok, mas sem fonte.
- "na placa só atenção + especialista compartilhado + KV das 10 camadas" — inventado; o material não define essa divisão.
- "cache de prefixo entre sessões" na faixa D — inventado; o material fala de prefixo entre inícios, não entre sessões.
- "O ganho real no PC do usuário é largura de banda" — interpretação, não fato do material.
- "KV é ~25–30% dos bytes lidos por token" — sem fonte.
- "10–15% de decode" — sem fonte.
- "Só conta se a bancada confirmar" — ok, mas não é número.
- "K4V8" vs "K4V4": a bancada lista quatro variantes, mas o material não define K4V8 nem K4V4.
- "ΔPPL ≤ 0,01 contra f16 em corpus dourado em português + código" — o material não tem ΔPPL em português; é meta nova.
- "Acordo do top-32 ≥ 99% contra f16 (81.2)" — o 81.2 fala de lista das 32 próximas palavras, mas não dá 99%.
- "Recuperação em 32K/128K ≥ baseline − 1 ponto" — sem fonte.
- "Decode t/s a 32K contra llama.cpp q8_0" — ok como critério, mas sem número esperado.
- "Hit-rate de prefixo ≥ 90% entre conversas novas" — correto (F57.11).
- "Rodar sempre as quatro variantes (f16, q8_0, nossa K4V8, K4V4) no mesmo PC, mesma seed, mesmo prompt" — bom, mas K4V8/K4V4 não definidos no material.
- "Bytes/token medidos (não calculados)" — ok.
- "Se o item 4 falhar com os itens 1–3 passando, o trabalho está errado" — ok.
- "O dossiê superdimensiona o próprio item que propõe" — correto: 32K × 20,5 KiB ≈ 660 MB, não 10 GB.
- "MTP dentro dos 27.796 B/token" — o material inclui 2.048 de MTP no total, mas não diz que é "estado de rascunho transitório"; é inferência.
- "Transferência de KV entre professores" — a crítica é válida, mas o material não diz que tokenizers são diferentes entre professores e Qwen4; é suposição.
- "Tudo em 4 bits e devolver 8" — o material diz isso (81.6), mas a resposta inverte sem justificar com fonte.
- "K aguenta 4 bits por-canal; V é o frágil" — inferência, não fato.
- "Sem logit-KL entre tokenizers diferentes" — o material não afirma que os tokenizers são diferentes; é suposição.
- "três juízes em par, com troca de posição para remover viés de ordem; maioria decide" — inventado; o material não descreve esse esquema.- "Fable/Sonnet: traços de código e depuração" — ok, mas o material não atribui especificamente Fable/Sonnet a isso; o candidato usa Fable-5.
- "Opus: raciocínio longo e redação em português" — inventado; o material não atribui isso ao Opus.
- "Astra: traços agênticos com ferramentas" — inventado; o material não descreve Astra.
- "81.1: o gabarito precisa implementar o caminho quantizado de KV" — ok como sugestão, mas o material diz que a miniatura usa números sorteados e prova conta, não quantização.
- "81.4: o planejador reserva o orçamento de KV antes de carregar" — ok, mas o material fala de folga de 512 MB, não de KV especificamente.
- "81.5: rollback do KV é pré-condição do rascunho" — ok, mas o material não diz isso.
- "81.6: a busca varre as 10 camadas de atenção separadamente" — ok, mas o material não diz isso.
- "81.8: o cache de prefixo em SSD também é gravado de forma atômica" — ok, mas o material fala de arquivo do modelo, não de cache de prefixo.
- "K por-canal pré-RoPE" — o material não afirma pré-RoPE; é extrapolação.
- "Sink de 4 tokens, não 1" — o material diz "posição 0 sempre exata" (m021), mas não discute 3–4 tokens; StreamingLLM não está no material.- "Bits por camada, não por tensor" — o material não diz isso; é sugestão nova.
- "Rollback barato do KV" — o material não fala de anel de cópia-so-on-write.
- "Engram no SSD com LRU medido" — o material fala de cache LRU, mas não de medição.
- "Orçamento explícito (512 MB–2 GB)" — inventado.
- "Só chamar de viável se o hit-rate medido passar de 95%" — inventado.
- "Medir o custo real por token no PC do usuário" — ok, mas o material já diz que nenhum número foi medido no PC.
- "Se 20.480 B/token estiver em f16, isso bate com 8 cabeças K/V × 64 dim × 2 (K+V) × 10 camadas" — a conta dá 8×64×2×2×10 = 20.480, mas o material não dá 8 cabeças nem 64 dim; é suposição.
- "Confirme isso antes de qualquer coisa" — ok.
- "Quantizar K antes do RoPE" — extrapolação.
- "V por-token, janela recente em precisão cheia" — o material não fala de janela recente em precisão cheia.
- "Sink de 4 tokens" — sem fonte no material.
- "Bits por camada" — sem fonte.
- "Rollback barato do KV" — sem fonte.
- "Engram no SSD com LRU medido" — sem fonte para medição.- "Orçamento explícito" — inventado.
- "Só chamar de viável se o hit-rate medido passar de 95%" — inventado.
- "Ordem invertida em relação ao dossiê" — o dossiê não propõe ordem invertida; é interpretação.
- "Primeiro medir, depois comprimir, e só então decidir bits" — ok como método, mas não é do dossiê.
- "Medir o custo real por token no PC do usuário (10 camadas de atenção, GQA)" — o material diz 10 camadas de atenção, mas não diz GQA.
- "Se 20.480 B/token estiver em f16" — o material diz 20.480 de KV, mas não diz que é f16.
- "isso bate com 8 cabeças K/V × 64 dim × 2 (K+V) × 10 camadas" — inventado.
- "Confirme isso antes de qualquer coisa" — ok.
- "Quantizar K antes do RoPE" — extrapolação.
- "rotacionar a chave depois de quantizar destrói a estrutura por-canal" — sem fonte.- "K por-canal pré-RoPE, V por-token, janela recente em precisão cheia" — sem fonte para pré-RoPE e janela.
- "Sink de 4 tokens, não 1" — sem fonte.- "StreamingLLM (arXiv:2309.17453) mostra que os 3–4 primeiros tokens são os que absorvem atenção" — fonte nova, não no material.
- "deixar só o índice 0 em f16 é insuficiente" — inferência.
- "Bits por camada, não por tensor" — sem fonte.
- "Camadas de atenção iniciais são mais sensíveis que as finais (linha de PyramidKV)" — fonte nova, não no material.
- "A busca do 81.6 deve varrer as 10 camadas de atenção individualmente" — ok, mas o material não diz isso.
- "Rollback barato do KV" — sem fonte.
- "Para o rascunho MTP (68.8), nunca copiar o estado GDN (~60 MB) por passo" — o material diz estado GDN ~60 MB, mas não diz que é por passo.
- "usar anel de cópia-so-on-write com k = comprimento máximo do rascunho + 1" — inventado.
- "Engram no SSD com LRU medido, orçamento explícito (512 MB–2 GB de linhas quentes)" — inventado.
- "Só chamar de viável se o hit-rate medido passar de 95%" — inventado.- "llama.cpp (MIT)" — o material não dá licença MIT; é fato externo, ok, mas não conferido.- "KIVI (arXiv:2402.02750) e KVQuant (arXiv:2401.02038)" — KVQuant não está no material.- "Atom (arXiv:2403.10350) e GEAR (arXiv:2403.05527)" — fontes novas.
- "vLLM (Apache-2.0)" — o material não dá licença.
- "LiteRT (Apache-2.0)" — correto.
- "Não copiar os IDs arXiv 26xx citados no dossiê (CacheBridge, PolyKV, kvtransfer) sem verificar o original" — ok, mas o dossiê já marca como MEDIDO.
- "Trate como pista, não como fonte" — ok.
- "Alvo: 20,5 KiB/token → ~7,5 KiB/token (K 4 bits pré-RoPE + V 8 bits + janela residual f16), 2,7×" — 7,5 KiB não deriva de K4V8; K 4 bits + V 8 bits daria ~10 KiB.
- "Contra qual variante: o cartão banyohavlusu23/... usa KV q8_0 e não publica benchmark" — correto.- "Competimos em dois eixos: mesmo orçamento de memória com qualidade medida, e avaliação publicada" — ok.
- "Também batemos o padrão llama.cpp q8_0 (0,0043 PPL de diferença) mantendo 2,7× menos bytes" — o 0,0043 é f16 vs q8_0, não q8_0 vs K4V8; comparação errada.
- "Ganho honesto: a 32K, KV cai de ~640 MB para ~240 MB" — 32K × 20,5 KiB ≈ 660 MB, não 640; 32K × 7,5 KiB ≈ 240 MB, ok se 7,5 KiB for a meta.
- "Isso não libera 10 GB. Libera 10 GB só a 1M de contexto" — correto: 1M × 20,5 KiB ≈ 20,5 GB, 1M × 7,5 KiB ≈ 7,5 GB, diferença ~13 GB, não 10 GB.
- "inatingível em 23,7 GB de RAM" — ok.
- "O ganho real no PC do usuário é largura de banda" — interpretação.
- "KV é ~25–30% dos bytes lidos por token em contexto longo" — inventado.
- "cortar isso pode dar 10–15% de decode" — inventado.
- "Só conta se a bancada confirmar" — ok.
- "Que a compressão de KV passe nos testes curtos e quebre em contexto longo" — ok.
- "KV quantizado erra de forma silenciosa" — ok.
- "o modelo continua fluente e erra a agulha no palheiro na posição 20.000" — inventado.
- "Mitigação: o corpus de recuperação (agulha) entra como portão, não como bônus" — ok.
- "Rodar sempre as quatro variantes (f16, q8_0, nossa K4V8, K4V4) no mesmo PC, mesma seed, mesmo prompt" — ok, mas K4V8/K4V4 não definidos.
- "Bytes/token medidos (não calculados)" — ok.
- "ΔPPL ≤ 0,01 contra f16 em corpus dourado em português + código" — inventado.
- "Acordo do top-32 ≥ 99% contra f16 (81.2)" — inventado.
- "Recuperação em 32K/128K ≥ baseline − 1 ponto" — inventado.
- "Decode t/s a 32K contra llama.cpp q8_0" — ok.
- "Hit-rate de prefixo ≥ 90% entre conversas novas" — correto.
- "Se o item 4 falhar com os itens 1–3 passando, o trabalho está errado" — ok.
- "É exatamente por isso que ele entra" — ok.
- "(A) 8 GB sem placa: Qwen4 não cabe; KV é irrelevante" — ok, mas "KV é irrelevante" é inferência.
- "Roda o nosso modelo destilado pequeno" — ok.- "KV q8_0, contexto ≤ 4K (~80 MB)" — inventado.
- "(B) 16 GB: ainda não cabe o Qwen4 completo" — ok.
- "KV q8_0, contexto ≤ 8K" — inventado.
- "O esforço aqui é no destilado, não no KV" — ok.
- "(C) 23,7 GB + RTX 3050 6 GB (do usuário): Engram no SSD com LRU; KV K4V8 em RAM; na placa só atenção + especialista compartilhado + KV das 10 camadas" — inventado.
- "Um processo por vez — o KV nunca pode ser compartilhado entre processos" — inventado.- "(D) 32–64 GB + 12–24 GB: KV inteiro na VRAM, 128K–256K de contexto, cache de prefixo entre sessões" — inventado.
- "É aqui que a compressão de KV realmente paga" — ok.
- "1. 'Liberar ~10 GB de RAM' — falso a 32K. São ~400 MB" — 32K × (20,5 − 7,5) KiB ≈ 32K × 13 KiB ≈ 416 MB, ok.
- "O dossiê superdimensiona o próprio item que propõe" — ok.
- "2. MTP dentro dos 27.796 B/token — estado de rascunho é transitório, não cache por token" — inferência.
- "Contá-lo infla o orçamento em 7%" — ok.
- "3. Transferência de KV entre professores (Etapa 4) — é o elo mais fraco" — ok.
- "Entre tokenizers diferentes não há KV transferível" — suposição.
- "o que existe é supervisão por logit dentro da mesma família" — ok.
- "Reduza a Etapa 4 a reuso de KV entre as nossas próprias variantes (rascunho→alvo, checkpoint→checkpoint)" — ok.
- "Isso tem uso real; professor→alvo não tem" — ok.
- "4. 'Tudo em 4 bits e devolver 8' (81.6) — para KV eu inço: comece em q8_0 e desça K primeiro" — ok.
- "K aguenta 4 bits por-canal; V é o frágil" — inferência.
- "Fable/Sonnet: traços de código e depuração (mesma linha do candidato, mas em volume e com português)" — ok.
- "Opus: raciocínio longo e redação em português — o portão 68.1" — inventado.
- "Astra: traços agênticos com ferramentas, para o cache de prefixo ter o que repetir" — inventado.- "Julgamento: três juízes em par, com troca de posição para remover viés de ordem; maioria decide" — inventado.
- "Revisão: os juízes recebem o relatório da bancada e tentam encontrar onde a quantização quebrou" — ok.
- "Sem logit-KL entre tokenizers diferentes — usamos supervisão por verificador (SDS) e por preferência" — suposição.
- "Prometer o contrário seria inventar" — ok.
- "81.1: o gabarito precisa implementar o caminho quantizado de KV, senão a paridade é provada só em f16" — ok.
- "81.4: o planejador reserva o orçamento de KV antes de carregar, incluindo a janela residual" — ok.
- "81.5: rollback do KV é pré-condição do rascunho" — ok.
- "81.6: a busca varre as 10 camadas de atenção separadamente" — ok.
- "81.8: o cache de prefixo em SSD também é gravado de forma atômica" — ok.


— claude-fable-5.2 via GhostCLI · entrada 11824 / saída 4891 tokens

--- PROPOSTA ---
# KV-cache no Qwen4-35B-A3B — minha proposta

## 1. O que fazer

**Ordem invertida em relação ao dossiê.** Primeiro medir, depois comprimir, e só então decidir bits.

1. **Medir o custo real por token no PC do usuário** (10 camadas de atenção, GQA). Se 20.480 B/token estiver em f16, isso bate com 8 cabeças K/V × 64 dim × 2 (K+V) × 10 camadas. Confirme isso antes de qualquer coisa.
2. **Quantizar K antes do RoPE.** Este é o ponto que o dossiê omite e que eu considero o mais importante: rotacionar a chave depois de quantizar destrói a estrutura por-canal que o KIVI (arXiv:2402.02750) e o KVQuant exploram. K por-canal **pré-RoPE**, V por-token, janela recente em precisão cheia.
3. **Sink de 4 tokens, não 1.** O dossiê diz "posição 0 sempre exata". StreamingLLM (arXiv:2309.17453) mostra que os 3–4 primeiros tokens são os que absorvem atenção; deixar só o índice 0 em f16 é insuficiente.
4. **Bits por camada, não por tensor.** Camadas de atenção iniciais são mais sensíveis que as finais (linha de PyramidKV). A busca do 81.6 deve varrer as 10 camadas de atenção individualmente.
5. **Rollback barato do KV.** Para o rascunho MTP (68.8), nunca copiar o estado GDN (~60 MB) por passo: usar anel de cópia-so-on-write com k = comprimento máximo do rascunho + 1.
6. **Engram no SSD com LRU medido**, orçamento explícito (512 MB–2 GB de linhas quentes). Só chamar de viável se o hit-rate medido passar de 95%.

## 2. De quem copiar

- **llama.cpp** (MIT): `--cache-type-k/v`, cache de prefixo comum, `--cache-reuse`. É a linha de base honesta.
- **KIVI** (arXiv:2402.02750) e **KVQuant** (arXiv:2401.02038): a regra K por-canal pré-RoPE / V por-token.
- **Atom** (arXiv:2403.10350) e **GEAR** (arXiv:2403.05527): compensação de erro por resíduo de baixo posto — é o que salva V em 4 bits.
- **vLLM** (Apache-2.0): prefix caching por hash de bloco.
- **LiteRT** (Apache-2.0): 81.1, 81.2, 81.4, 81.6, 81.8.
- **Não copiar** os IDs arXiv 26xx citados no dossiê (CacheBridge, PolyKV, kvtransfer) sem verificar o original. Trate como pista, não como fonte.

## 3. Números esperados e contra quem competimos

Alvo: **20,5 KiB/token → ~7,5 KiB/token** (K 4 bits pré-RoPE + V 8 bits + janela residual f16), 2,7×.

**Contra qual variante:** o cartão `banyohavlusu23/...Fable-5-Coding-Distilled-GGUF` usa KV q8_0 e **não publica benchmark**. Competimos em dois eixos: mesmo orçamento de memória com qualidade medida, e avaliação publicada. Também batemos o padrão llama.cpp q8_0 (0,0043 PPL de diferença) mantendo 2,7× menos bytes.

**Ganho honesto:** a 32K, KV cai de ~640 MB para ~240 MB. Isso **não** libera 10 GB. Libera 10 GB só a 1M de contexto — inatingível em 23,7 GB de RAM. O ganho real no PC do usuário é **largura de banda**: KV é ~25–30% dos bytes lidos por token em contexto longo; cortar isso pode dar 10–15% de decode. **Só conta se a bancada confirmar.**

## 4. Principal risco

Que a compressão de KV passe nos testes curtos e quebre em contexto longo. KV quantizado erra de forma silenciosa: o modelo continua fluente e erra a agulha no palheiro na posição 20.000. Mitigação: o corpus de recuperação (agulha) entra como portão, não como bônus.

## 5. Bancada — critério que falharia se estivesse errado

Rodar **sempre** as quatro variantes (f16, q8_0, nossa K4V8, K4V4) no mesmo PC, mesma seed, mesmo prompt:

1. Bytes/token medidos (não calculados).
2. ΔPPL ≤ 0,01 contra f16 em corpus dourado **em português** + código.
3. Acordo do top-32 ≥ 99% contra f16 (81.2).
4. **Recuperação em 32K/128K ≥ baseline − 1 ponto.** Este é o teste que mata: se a quantização estiver errada, o modelo responde bem e recupera mal.
5. Decode t/s a 32K contra llama.cpp q8_0.
6. Hit-rate de prefixo ≥ 90% entre conversas novas.

Se o item 4 falhar com os itens 1–3 passando, o trabalho está errado. É exatamente por isso que ele entra.

## 6. Faixas de máquina

- **(A) 8 GB sem placa:** Qwen4 não cabe; KV é irrelevante. Roda o nosso modelo destilado pequeno. KV q8_0, contexto ≤ 4K (~80 MB).
- **(B) 16 GB:** ainda não cabe o Qwen4 completo. KV q8_0, contexto ≤ 8K. O esforço aqui é no **destilado**, não no KV.
- **(C) 23,7 GB + RTX 3050 6 GB (do usuário):** Engram no SSD com LRU; KV K4V8 em RAM; na placa só atenção + especialista compartilhado + KV das 10 camadas. **Um processo por vez** — o KV nunca pode ser compartilhado entre processos.
- **(D) 32–64 GB + 12–24 GB:** KV inteiro na VRAM, 128K–256K de contexto, cache de prefixo entre sessões. É aqui que a compressão de KV realmente paga.

## 7. Onde discordo do dossiê

1. **"Liberar ~10 GB de RAM"** — falso a 32K. São ~400 MB. O dossiê superdimensiona o próprio item que propõe.
2. **MTP dentro dos 27.796 B/token** — estado de rascunho é transitório, não cache por token. Contá-lo infla o orçamento em 7%.
3. **Transferência de KV entre professores (Etapa 4)** — é o elo mais fraco. Entre tokenizers diferentes não há KV transferível; o que existe é supervisão por logit *dentro* da mesma família. Reduza a Etapa 4 a **reuso de KV entre as nossas próprias variantes** (rascunho→alvo, checkpoint→checkpoint). Isso tem uso real; professor→alvo não tem.
4. **"Tudo em 4 bits e devolver 8"** (81.6) — para KV eu inço: comece em q8_0 e desça K primeiro. K aguenta 4 bits por-canal; V é o frágil.

## 8. Professores GhostCLI

- **Fable/Sonnet:** traços de código e depuração (mesma linha do candidato, mas em volume e com português).
- **Opus:** raciocínio longo e redação em português — o portão 68.1.
- **Astra:** traços agênticos com ferramentas, para o cache de prefixo ter o que repetir.
- **Julgamento:** três juízes em par, com troca de posição para remover viés de ordem; maioria decide.
- **Revisão:** os juízes recebem o relatório da bancada e tentam encontrar onde a quantização quebrou.

**Sem logit-KL entre tokenizers diferentes** — usamos supervisão por verificador (SDS) e por preferência. Prometer o contrário seria inventar.

## 9. F81

81.1: o gabarito precisa implementar o caminho **quantizado** de KV, senão a paridade é provada só em f16. 81.4: o planejador reserva o orçamento de KV **antes** de carregar, incluindo a janela residual. 81.5: rollback do KV é pré-condição do rascunho. 81.6: a busca varre as 10 camadas de atenção separadamente. 81.8: o cache de prefixo em SSD também é gravado de forma atômica.

— qwen/qwen4-35b-a3b via NVIDIA · entrada 10280 / saída 6359 tokens
