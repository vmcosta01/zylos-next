<!-- modelo: claude-opus-5-5 -->
# KV-cache no Qwen4-35B-A3B: proposta para o nosso modelo

## 1. O que fazer

**Não é um cache de KV comum. É um cache de prefixo com três camadas, desenhado para o Qwen4 híbrido (30 camadas recorrentes + 10 de atenção esparsa).**

- **Camada quente (RAM):** K em INT8 por canal, V em 4 bits por token (regra KIVI: K porcanal, V por token). Posição 0 sempre em f16 (token-sink). Meta: 20,5 KiB/token → ~10 KiB/token.
- **Camada fria (SSD):** prefixo estável (system prompt, ferramentas, LoRA do candidato) gravado em arquivo próprio, com checksum rápido (primeiros/últimos 4 KB por parte, F81.8). Só vale para prefixo — nunca para decode token a token (o `giga` mostra ~18× de lentidão quando o tensor sai da VRAM).
- **Camada de estado (RAM pinada):** estado recorrente Gated DeltaNet de ~60 MB por estado, guardado em RAM pinada para que o rascunho MTP possa voltar atrás sem recalcular (F81.1/F81.2).
**Regra de ouro:** o KV só é reutilizado quando o prefixo é idêntico byte a byte (F57.11: ≥90% de reaproveitamento entre conversas novas). Se mudar 1 frase no system prompt, o cache é invalidado do byte 0 — medido no llama.cpp: 48 s de prefill vs. 0,6 s.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|| **KIVI** (arXiv:2402.02750) | K por canal, V por token; 2 bits derruba GSM8K de 13,50 → 5,76 | — |
| **CacheBridge** (arXiv:2611.12062) | Mapa ridge por camada + refino KL; qualidade nativa dentro do IC 95% | — |
| **Sisyphbaous-DT-Project** | K INT8 + V Q4_0, slot 1.056 → 816 B, KV 5,16 → 3,98 GiB | — |
| **LiteRT** (google-ai-edge/litert, Apache-2.0) | Gabarito de referência em Rust (81.1), planejador de colocação (81.4), busca de bits (81.6) | Apache-2.0 |

## 3. Números esperados

- **Qualidade:** KLD médio ≤ 0,000362 (barra do fork g002b) e retenção ≥ 97,6% (melhor par NVIDIA, Qwen3 14B→32B). KIVI: 63,53/28,60 (CoQA/TruthfulQA) a 2 bits vs. 66,37/29,53 em 16 bits.
- **Velocidade:** decode ≥ 15,5 t/s em 32K de contexto (Ember, RTX 8 GB) com KV q4_0. kvbridge: 4,4× warm em 16K (1270 ms → 290 ms), mas só 1,48× em cold (858 vs. 1270 ms).
- **Memória:** KV de 20,5 KiB/token → ≤ 10 KiB/token; prefixo frio de 512K: 5,16 → 3,98 GiB (−1,18 GiB).

**Contra quem:** o candidato `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem a tabela Engram, via `--ple`; KV q8_0; **sem benchmarks no cartão**). Ele é o nosso ponto de partida, não o teto: nós treinamos mais tensores, usamos vários professores (Opus, Fable, Sonnet, GPT-6 Astra) e publicamos a avaliação.

## 4. Principal risco

**Nenhum método publicado foi testado num MoE de 35B com atenção híbrida e tabela Engram de ~20,5 B.** O CacheBridge foi testado em modelos densos; o kvbridge só em 16K. O mapa ridge pode falhar nas 30 camadas lineares (Gated DeltaNet) — o `cache_compat.py` exige `num_key_value_heads`/`head_dim` idênticos, e nenhuma fonte transfere KV entre camadas lineares e de atenção. **Mitigação:** F81.1 (gabarito em Rust) mede camada por camada; se o mapa falhar, caímos para KIVI puro (K por canal, V por token) sem perder o resto do plano.

## 5. Como provar na bancada
**Critério que falharia se o trabalho estivesse errado:**

1. **Qualidade:** KLD médio ≤ 0,000362 e retenção ≥ 97,6% (NVIDIA). Se o KV q4_0 derrubar GSM8K abaixo de 13,50 (valor KIVI a 2 bits), o plano falha.
2. **Velocidade:** decode ≥ 15,5 t/s em 32K (Ember). Se o cache frio for mais lento que o prefill completo, a camada SSD é descartada (F81.7: ≥15% mais rápido ou some).
3. **Cache:** hit-rate de prefixo ≥ 90% entre conversas novas (F57.11). Se `cache_read_tokens` for 0 em mais de 10% das chamadas, o prefixo não está estável.
4. **Português:** corpus dourado em português (68.1) como portão — sem ele, a destilação pode piorar o português.
5. **Sem regressão:** 60 tarefas + 240 de regressão (SelfForge). Se o rascunho MTP cair mais de 5 pontos ou do desvio (F81.5), ele é desligado.

## 6. Faixas de máquina| Faixa | Configuração | O que roda ||---|---|---|
| **A** | 8 GB RAM, sem placa | Só CPU, KV q8_0, sem tabela Engram (SSD). Estado GDN em RAM. |
| **B** | 16 GB, sem placa ou placa pequena | KV K8V4, prefixo frio em SSD, MTP desligado (CPU mais lenta que o alvo). |
| **C** | 24 GB + RTX 3050 6 GB (PC do usuário) | Planejador 81.4: especialistas quentes na placa, frios na RAM; KV ~10 KiB/token; MTP ligado só se ≥15% mais rápido. |
| **D** | 32–64 GB, placa 12–24 GB | CacheBridge completo, KV q4_0, MTP sempre ligado, busca de bits 81.6. |

**Regra de ouro para todas as faixas:** o motor é Rust, o arquivo é atômico (F81.8), e nenhum número do Google é promessa — é ponto de partida.

— claude-opus-5-6 via GhostCLI · entrada 9276 / saída 1614 tokens
