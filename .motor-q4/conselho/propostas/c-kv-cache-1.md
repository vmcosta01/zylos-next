<!-- modelo: gpt-6-astra -->
# KV-cache no nosso Qwen4-35B-A3B: proposta em português simples

## 1. O que fazer

**Não tratar "KV em 4 bits" como um número só.** O dossiê acerta ao separar K e V, mas erra ao prometer que q4_0 é quase grátis para tudo. A regra que proponho para o nosso motor (F81):

- **K em INT8 por canal** (regra KIVI: chave porcanal, não por token — erro de attention score ~5× menor que por token, arXiv:2402.02750). **V em 4 bits por token** (K8V4, Sisyphbaous-DT-Project: slot de 1.056 → 816 B, KV pinado de 512K de 5,16 → 3,98 GiB). Posição 0 sempre em fp16 (token-sink).
- **Prefixo quente em RAM pinada, prefixo frio no SSD.** O estado recorrente GDN (60 MB) fica em RAM; só as 10 camadas de atenção softmax precisam de KV por token (~20,5 KiB/token no total, ~20,5 KiB de KV puro). SSD só para prefixo frio (system prompt), nunca para decode token a token — o `giga` mostra ~18× de latência quando o tensor sai da VRAM para RAM.
- **Cache de prefixo byte a byte** (F37.7/F57.11): instruções e ferramentas idênticas entre inícios; `cache_control` no sistema, nas ferramentas e na última mensagem (máx. 4 marcas). Meta: hit-rate ≥ 90% entre conversas novas, `cache_read_tokens` só emitido quando `u.cache_lido > 0`.
- **Transferência de KV entre professores** (81.4/81.5): mapa ridge por camada (CacheBridge, arXiv:2611.12062) do professor (Opus/Fable/Sonnet/GPT-6) para o aluno Qwen4, com calibração de ~500 sequências FineWeb-Edu de 1.024 tokens. Regra de aceitação: só reprovar o rascunho se a queda for maior que 5 pontos ou o desvio, o que for maior (81.5).

## 2. De quem copiar

- **KIVI** (arXiv:2402.02750) — regra K-por-canal / V-por-token.
- **CacheBridge** (arXiv:2611.12062) — mapa linear por camada + refino por auto-destilação com perda KL; qualidade nativa dentro do IC 95%.
- **LiteRT / F81** (Apache-2.0, google-ai-edge/litert) — gabarito em Rust (81.1), planejador de placement (81.4), busca automática de bits (81.6), arquivo atômico (81.8).
- **llama.cpp** (MIT) — referência de q8_0: diferença de 0,0043 PPL vs. f16 (sammcj, thread #5932).

## 3. Número esperado e contra qual variante

- **Qualidade:** KLD médio ≤ 0,000362 (barra do fork g002b) e retenção ≥ 97,6% (melhor par NVIDIA, Qwen3 14B→32B). Contra o candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0, LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados, dados CC-BY-4.0, sem benchmarks no cartão): nosso alvo é **superar em português** (corpus dourado 68.1 como portão) e com **mais tensores treinados** (não só atenção/GDN/compartilhado).
- **Velocidade:** decode ≥ 15,5 t/s em 32K de contexto (Ember, RTX 8 GB) — ponto de partida, não promessa; medição no PC do usuário decide.
- **Memória:** KV de 20,5 KiB/token → ≤ 10 KiB/token (K8V4), liberando ~10 GB de RAM para prefixo frio.

## 4. Principal risco

**Nenhum método publicado foi testado num MoE de 35B com atenção híbrida e tabela Engram de ~20,5 B.** O CacheBridge foi testado em modelos densos; o `cache_compat.py` exige `num_key_value_heads`/`head_dim` idênticos. O mapa ridge pode falhar nas 30 camadas GDN (estado fixo, não KV por token) e na camada 2 com PLE. **Medir primeiro, prometer depois** — os números do Google são ponto de partida, não garantia.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Gabarito:** cada peça bate com o gabarito Rust dentro de erro máximo pré-definido (0,001 nas contas de precisão normal); um erro posto de propósito é apontado na camada certa.
2. **81.2 — Alarme palavra por palavra:** reprova se a lista das 32 próximas palavras mudar além do limite, se o texto se separar antes da oitava palavra, se houver repetição, se a velocidade cair > 7% ou a memória crescer > 256 MB.
3. **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, deve dar a mesma resposta.
4. **81.5 — Regra justa:** só reprovar o rascunho se a queda for maior que 5 pontos ou o desvio, o que for maior (mínimo 20 perguntas; na CPU medimos 86% de aceitação, mas o rascunho ficou mais lento que o alvo).
5. **81.8 — Arquivo atômico:** interromper a gravação em vários pontos sempre deixa um arquivo inteiro e utilizável.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que roda ||---|---|---|| **A** — 8 GB RAM, sem placa | CPU apenas | Qwen4 em 4 bits, KV q8_0, sem prefixo quente; estado GDN em RAM; PLE no SSD |
| **B** — 16 GB sem placa ou placa pequena | CPU + GPU pequena | KV K8V4 (K INT8, V 4 bits), prefixo quente em RAM, PLE no SSD |
| **C** — 24 GB + placa de 6 GB (PC do usuário) | i5-13420H, 23,7 GB, RTX 3050 6 GB, SSD NVMe, Windows 11 | Planejador 81.4: especialistas quentes na placa (folga de 512 MB), resto em RAM; KV ≤ 10 KiB/token; cache de prefixo ≥ 90% |
| **D** — 32–64 GB, placa de 12–24 GB | GPU maior | CacheBridge completo, MTP com aceitação medida, PLE em RAM, busca automática de bits (81.6) |

**Como cada professor entra (GhostCLI):** Opus — gerar traços de código e julgar qualidade; Fable — gerar dados de codificação/depuração (CC-BY-4.0); Sonnet — gerar dados de português e ferramentas; GPT-6 Astra — julgar português e revisar. **Medimos:** KLD, retenção, hit-rate de prefixo, aceitação do rascunho, velocidade em t/s no PC real, e portões 60 tarefas + 240 de regressão (SelfForge).

— gpt-6.3-astra via GhostCLI · entrada 9177 / saída 1695 tokens
