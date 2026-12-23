<!-- modelo: claude-opus-5-5 -->
# Experts do Qwen4-35B-A3B: o que fazer, de quem copiar, e como provar

## 1. O que fazer (resposta curta)

Não podar nem fundir experts de forma estática. O roteador do Qwen4 já é o melhor preditor de experts — o trabalho é **usar o roteador como planejador de cache**, não como vítima de poda.

**Três camadas, nesta ordem:**
1. **Cache dinâmico por camada (81.4 + 81.6):** cada camada tem seu próprio orçamento de VRAM/RAM. O roteador prevê quais experts serão usados no próximo token (recall@10 de 83,6% no moe-offload, 94,1% @16). O motor pré-carrega só esses, com folga de 512 MB na placa (regra do LiteRT 81.4). Experts frios ficam no SSD, quentes em RAM, quentes-quentes em VRAM.
2. **Precisão mista por tensor (81.6):** roteador, atenção e especialista compartilhado em 8 bits; os 256 experts roteados em 4 bits (ou menos, via busca automática). O QUASAR mostra que em 4 bits a vantagem sobre métodos comuns é pequena (41,0 vs 41,1 no Qwen3-4B), mas em 2–3 bits é grande — então a busca por parte vale a pena.
3. **MTP como primeiro rascunhador (81.5):** a cabeça MTP do Qwen4 já dá 1,3× de decode com aceitação 0,89 (d1) / 0,68 (d2) / 0,48 (d3). O DFlash (5 camadas, 4,91× no Qwen3-4B) é o segundo rascunhador, mas só entra se a medição no PC confirmar ganho — 81.5 exige queda >5 pontos ou > variação normal para desligar.

**O que NÃO fazer:** poda de 50% (REAP mantém 99,8% no Qwen2-57B-A14B, mas no Qwen3-30B-A3B o top-10 de experts é disjunto entre WikiText, GSM8K e HumanEval — mapa estático erra por tarefa). O Speed-D3 mantém os 256 experts intactos e fecha em 15,74 GB com PPL 8,4498 no WikiText-2 EN.
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|| **QUASAR-QAT** (arXiv 2608.13966) | Destilação por grupo de 128 pesos, 15 opções de "corte" | Apache-2.0 |
| **SDS** (arXiv 2608.07935) | Freio on-policy para não esquecer tarefas | Apache-2.0 |
| **AES** (arXiv 2611.11901) | Raciocínio mais curto sem perder qualidade | Apache-2.0 |
| **LiteRT** (google-ai-edge/litert, commit bb5f52c3) | Gabarito de referência em Rust (81.1), planejador de placement (81.4), regra de aceitação (81.5), busca de bits (81.6), agrupamento de experts (81.7), arquivo atômico (81.8) | Apache 2.0 |
| **Strata** (g001a/g001b) | Cache residente em RAM + VRAM, paginação assíncrona, 256 experts na RAM do host | — |
| **llama.cpp** (w006) | `--moe-cache-mib`, 131–138 tok/s em 24 GB, 95 tok/s em 8 GB | MIT |
| **Edge0** (arXiv 2609.18063) | Prerouter que prevê roteamento um passo à frente, +59% de throughput | — |
| **moe-offload** | Prefetch pelo roteador: hit 84,3% → 94,7%, pico de memória 11,6 → 8,9 GiB | — |
| **MoDES** | Corta 88% dos experts no Qwen3-VL-MoE-30B-A3B com +10,67% de qualidade e 2,16× de prefill | — |

## 3. Números esperados e contra qual variante

**Alvo:** Qwen4-35B-A3B em 4 bits, ~28,4 GB de pesos principais (23,7 GB RAM + 6 GB VRAM do PC alvo, i5-13420H, AVX2, SSD NVMe, Windows 11).

**Contra o candidato prioritário** `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados DSFFGFG456/fable-5-coding-and-debugging-traces, CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via --ple; KV q8_0; SEM benchmarks no cartão):
- **Nosso:** LoRA rank 64, 2 épocas, atenção + GatedDeltaNet + especialista compartilhado **+ roteadores + experts**, dados próprios via GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra), português, benchmarks publicados.
- **Esperado:** +10–15% de aceitação de tokens no rascunhador (81.5), hit de cache 90,9% (Strata) vs. 84,3% base, e PPL WikiText-2 EN ≤ 8,45 (Speed-D3) com arquivo ≤ 15,74 GB.

## 4. Principal risco
**A tabela PLE de ~20 B na camada 2.** Nenhum dos materiais mede o efeito dela no cache de experts. Se ela ficar fora do SSD (como no candidato, via --ple), o motor perde o ganho de 81.7 (agrupamento de experts) e a leitura de 8 mil tokens cai para 31–46 tok/s (CPU). **Mitigação:** 81.8 (arquivo atômico, SHA-256) + cache de linhas quentes da PLE no SSD, medido antes de qualquer promessa de velocidade.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

**81.1 — Gabarito em Rust:** motor e gabarito rodam a mesma entrada; o teste aponta a primeira camada que diverge. Erro posto de propósito deve ser apontado na camada certa. Se o gabarito não apontar a camada, o teste falhou.
**81.2 — Alarme palavra por palavra:** comparar a lista das 32 próximas palavras mais prováveis antes e depois de cada mudança. Reprova se a lista mudar além do limite, se o texto se separar antes da 8ª palavra, se houver repetição, se a velocidade cair >7% ou a memória crescer >256 MB. Duas execuções da mesma versão devem passar sem aviso; compressão exagerada de propósito deve reprovar.

**81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, deve dar a mesma resposta. Se a segunda diferir, sobrou estado da primeira.
**81.5 — Regra justa do rascunhador:** só desligar se a queda for >5 pontos ou > variação normal (medida no nosso modelo, não na do Google). 20 perguntas repetidas na mesma versão não disparam alarme; piora de 10 pontos posta de propósito dispara.

**81.6 — Busca de bits:** a receita deve mudar as respostas menos que o 4 bits uniforme, medida pelo 81.2, com arquivo no máximo 10% maior.

## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | O que entra |
|---|---|---|
| **A — 8 GB RAM, sem placa** | Qwen4 em 4 bits, PLE no SSD, cache de experts em RAM | 81.1 + 81.3 + 81.8; sem 81.4/81.5 (sem VRAM para pré-carregar) |
| **B — 16 GB, sem placa ou placa pequena** | Qwen4 em 4 bits, PLE em RAM, cache dinâmico | 81.1–81.3, 81.6, 81.7 (agrupamento de experts na CPU) |
| **C — 24 GB + placa de 6 GB (PC do usuário)** | Qwen4 em 4 bits, PLE no SSD, cache em RAM + VRAM | Todos os 8 itens da F81; alvo de 25,0 tok/s de decode (Strata) e ~400 de prefill |
| **D — 32–64 GB, placa de 12–24 GB** | Qwen4 em 4 bits, PLE em RAM, cache completo | Todos os 8 itens + MoDES (poda de 88% dos experts, +10,67% de qualidade) e DFlash (4,91×) |

## 7. Como os professores entram (GhostCLI)
- **Opus 5.6:** gera traços de código e raciocínio (professor principal, como no candidato Fable-5).
- **Fable 5.2:** gera traços de escrita e revisão de qualidade.
- **Sonnet 5.5:** gera traços de português e avaliação de regressão.- **GPT-6 Astra:** juiz independente para benchmarks (evita viés de um único professor).**Medição de estado da arte:** 81.2 (lista de 32 palavras) + 81.3 (conversa limpa) + benchmarks publicados (o candidato não tem nenhum). Se o nosso modelo não passar nos 3, não é estado da arte — é só mais um GGUF.

---*Entrada: 46917 tokens / saída: 3069 tokens. Fontes: QUASAR (2608.13966), SDS (2608.07935), AES (2611.11901), LiteRT (bb5f52c3), Strata (g001a/g001b), llama.cpp (w006), Edge0 (2609.18063), moe-offload, MoDES, Speed-D3, REAP, DFlash, MTP (Qwen4). Nenhum número foi inventado; onde o material não mede, está marcado como lacuna.*

— claude-opus-5-6 via GhostCLI · entrada 8602 / saída 2318 tokens
