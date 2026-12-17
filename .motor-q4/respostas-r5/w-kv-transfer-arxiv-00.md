<!-- modelo: claude-fable-5.2 -->
## 0. Aviso de escopo
O material entregue (`kv-transfer__arxiv.json`) contém **somente resumos de papers do arXiv** — não há repositórios GitHub, posts do r/LocalLLaMA nem threads do Hacker News, apesar do enunciado. Por isso, no item (2) uso como evidência "prática" os resultados de ablação e os **resultados negativos declarados pelos próprios autores**, que é o que existe de fato no material. Nenhum número abaixo foi estimado por mim.
---

## (1) Técnicas com números medidos

- **PolyKV** (arXiv 2604.24971): pool de KV **compartilhado e comprimido de forma assimétrica** — Keys int8 (q8_0) para estabilidade do softmax, Values com TurboQuant MSE (rotação FWHT + Lloyd-Max de 3 bits). Compressão estável de **2,91×**; em Llama-3-8B com 15 agentes e contexto de 4K: **19,8 GB → 0,45 GB (−97,7%)**, **+0,57% de PPL** e BERTScore F1 **0,928**. O delta de PPL **não cresce** com o número de agentes e inverte para **−0,26%** em 1.851 tokens coerentes.
- **Cross-Model KV Cache Transfer** (arXiv 2608.03893): Qwen3 14B→32B; **1 camada origem explica 56% da variância das keys e 32% dos values**; com múltiplas camadas, **79%/65%**. Mapper ridge por cabeça, com RoPE removida das keys e calibração de **500 sequências FineWeb-Edu de 1.024 tokens**. Retém **73–98%** da acurácia de prefill standalone em 4 de 6 pares; MLP não linear recupera **até +37 pp de HellaSwag** nos que falharam. **2,7–25× mais rápido que re-prefill**, estável em multi-turno.
- **Knowledge Packs** (arXiv 2604.03270): KV pré-computado injetado como conhecimento. Equivalência exata só com template correto — **template errado custa 6–7 pp**; com template correto, **zero divergências em 700 perguntas** (Qwen3-8B e Llama-3.1-8B) e **até 95% de economia de tokens**. Steering por delta contrastivo em values de camadas intermediárias (**33–66%**), direções quase ortogonais (cos≈0), combináveis a **α ≤ 0,7**.- **ReST-KV** (arXiv 2605.08840): eviction com reconstrução de saída por camada + suavização espaço-temporal. **+2,58% no LongBench e +15,2% no RULER** vs. baseline SOTA; **10,61× de redução de latência de decode em 128k**.- **SAFE-KV** (arXiv 2610.15186): composição não-prefixo em Qwen2.5-7B preserva só **47,2% (HotpotQA-500) / 37,8% (2Wiki-500)**; reparações com suffix-guided K2 restauram **99,8%/98,4%** (donor-copy) e **100,0%/98,4%** (suffix forwarding real). Sem reparo, é exato até 4 documentos e degrada em 16.
- **MoT** (arXiv 2607.28979): tradução KV entre Llama/Gemma/Qwen com roteamento por token + Context Correction Loss; acurácia média **57,6%**, F1 **0,42**, recuperando **95,0%/120,6%** do alvo nativo (1,5×/3,5× o melhor baseline).- **WKVQuant** (arXiv 2402.12065): o único do material que quantiza **pesos e KV juntos** — past-only quantization, quantização 2D do KV, regularização de reconstrução cross-block. Sem números absolutos no resumo.
- **KV-Cache Patching** (arXiv 2610.41480): patch de KV transfere comportamento (alemão, misalignment emergente); efeito concentra-se em **poucas posições-chave**, com system prompt e chat template desproporcionais. Sem números.
- **Elastic-Cache** (arXiv 2510.14973): refresh adaptativo "quando/onde" para **LLMs de difusão** (LLaDA), training-free.

---

## (2) O que se sustenta vs. o que falha

- Sustenta-se: compressão assimétrica de KV (PolyKV), reuso de KV com **reparo de sufixo** quando o prefixo mudou (SAFE-KV), e economia de tokens por Knowledge Pack **com template idêntico**.
- Falha claro: **2 dos 6 pares** de transferência cross-model degradam "sharply" (2608.03893) — não é universal. E o próprio SAFE-KV conclui, em estudo de **requisição única numa L40S**, que sua regra operacional **serve todo workload por full prefill** — ou seja, o reuso não se paga no cenário de usuário único.
- MoT tem números absolutos fracos (acurácia 57,6%).---

## (3) O que o zylos deveria copiar/combinar

1. **Assimetria K int8 / V 3-bit** de PolyKV como camada de KV na VRAM de 6 GB: é a única receita do material com redução de memória *e* custo de qualidade medido (+0,57% PPL).
2. **Knowledge Packs persistidos no NVMe**: system prompt, few-shot e "personas" do roteador viram KV pré-computado, economizando prefill a cada sessão. Copie também o **banco de 700 perguntas** como teste de regressão — é a defesa contra os 6–7 pp de template.
3. **Roteador**: se o roteador alternar entre variantes da **mesma família com KV head count e dim por head compatíveis**, o mapper ridge de 2608.03893 dá 2,7–25× menos prefill. Combine com o fallback MLP que recuperou +37 pp nos pares que quebraram.
4. **Long context**: eviction aprendida com reconstrução de saída (ReST-KV) — aqui eviction **melhora** qualidade em vez de só economizar, alinhado com 2605.09649 (retention gates globais, sem número no resumo).
5. **"Descompilador"**: use 2610.41480 como hipótese de ferramenta de inspeção/patch de KV nas posições-chave (system prompt/template). Trate como pesquisa, não como recurso.

---

## (4) Hype / não serve para este PC

- **Elastic-Cache**: é para LLMs de difusão (LLaDA); Qwen autoregressivo não se enquadra.
- **MoT**: 57,6% de acurácia não é base para um produto; e traduzir entre arquiteturas diferentes não resolve o gargalo de 56,8 B em 6 GB.
- **SAFE-KV / KV multi-agente (PolyKV, 15 agentes)**: o próprio SAFE-KV diz que, em requisição única, full prefill já serve. PolyKV vale só pela *técnica* de quantização, não pelo pool multi-agente.
- **Nada no material** mede MoE, offload de especialistas, streaming NVMe↔RAM↔VRAM, speculative decoding ou tok/s em hardware de consumidor. WKVQuant (2402.12065) é o único que toca em quantizar pesos junto com KV — é o ponto de partida real para os "~4 bits", e o resto precisa ser benchmarkado pelo próprio zylos.

— claude-fable-5.2 via GhostCLI · entrada 5993 / saída 4273 tokens
