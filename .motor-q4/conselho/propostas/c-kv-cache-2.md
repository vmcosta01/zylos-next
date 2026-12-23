<!-- modelo: claude-sonnet-5-5 -->
# KV-cache no Qwen4-35B-A3B: proposta para o nosso modelo

## 1. O que fazer

**Não tratar o KV como um número só.** O Qwen4 tem três tipos de estado, e cada um pede um tratamento diferente:

1. **Camadas recorrentes (30 de 40):** estado fixo e pequeno, não cresce com o contexto. Não há KV para guardar — o custo é o estado GDN em RAM pinada (~60 MB por estado, medido no cartão 020). O trabalho aqui é o 81.1 (gabarito) e o 81.7 (agrupar por especialista), não compressão de KV.
2. **Camadas de atenção esparsa (10 de 40):** aqui mora o KV de verdade. Regra do KIVI: **K por canal, V por token** — quantizar K por token dá erro de attention score ~5× maior (47,00 vs. 9,60). Começar com K em INT8 e V em 4 bits (K8V4, do Sisyphbaous-DT-Project: slot de 1.056 → 816 B, KV pinado de 512K de 5,16 → 3,98 GiB). Posição 0 sempre exata (token-sink).
3. **Prefixo frio (system prompt, ferramentas):** não é KV de decode — é cache de prefixo. O ganho é grande quando o prefixo é longo e estável: no llama.cpp, mudar 1 frase no system prompt invalida o KV do byte 0 → 48 s de prefill; o mesmo texto no fim da última mensagem → 0,6 s. O zylos já tem o padrão de API: instruções e ferramentas idênticas byte a byte entre inícios, com portão de CI (F57.11). Meta: hit-rate ≥ 90% entre conversas novas.

**Transferência entre professores (81.4/81.5):** usar o mapa ridge por camada (CacheBridge, arXiv:2611.12062) para transferir KV do professor (Opus/Fable/Sonnet/GPT-6) para o aluno Qwen4, com calibração de 500 sequências FineWeb-Edu de 1.024 tokens. Regra de aceitação: só dizer que o rascunho piorou quando a queda for maior que a variação normal (5 pontos ou o desvio, o que for maior — 81.5).

**SSD/RAM (81.4/81.8):** tabela Engram de ~20,5 B no SSD via `DiskEmbedding` (MNN) ou `--ple` do llama.cpp, com cache LRU de linhas quentes. Arquivo do modelo gravado primeiro num arquivo provisório e só trocado no fim, numa única operação, com conferência rápida (primeiros e últimos 4 KB de cada parte — 81.8).
## 2. De quem copiar

| Fonte | O que copiar | Licença |
|---|---|---|
| **CacheBridge** (arXiv:2611.12062) | Mapa linear por camada em forma fechada + refino por auto-destilação com perda KL; qualidade nativa dentro do IC 95% | arXiv (verificar) |
| **KIVI** (arXiv:2402.02750) | K por-canal, V por-token; 2 bits derruba GSM8K de 13,50 para 5,76 | arXiv |
| **Sisyphbaous-DT-Project** | K8V4: K INT8 + V Q4_0, slot 1.056 → 816 B | — |
| **LiteRT** (google-ai-edge/litert, bb5f52c3) | Gabarito de referência em Rust (81.1), alarmes de qualidade (81.2/81.3), planejador de placement (81.4), busca automática de bits (81.6) | Apache 2.0 |
| **MNN** (m010/m024) | `DiskEmbedding` para a tabela Engram; `kvcache_mmap` para SSD | Apache 2.0 |

## 3. Número esperado e contra qual variante publicada
**Meta de qualidade:** KLD médio ≤ 0,000362 (barra do fork g002b) e retenção ≥ 97,6% (melhor par NVIDIA, Qwen3 14B→32B). **Meta de velocidade:** decode ≥ 15,5 t/s em 32K de contexto (Ember, RTX 8 GB), com KV q4_0. **Meta de memória:** KV de 20,5 KiB/token → ≤ 10 KiB/token (K8V4), liberando ~10 GB de RAM para o prefixo frio.

**Contra o candidato prioritário** (`banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF`, Apache-2.0; LoRA BF16 rank 32, 1 época, em atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem a tabela Engram, que vai a parte via `--ple`; KV q8_0; **sem benchmarks no cartão**): ele é o ponto de partida, não o teto. Nós fazemos melhor com: (a) nossos próprios traços via GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) como professores/juízes; (b) vários professores, não um só; (c) português no corpus dourado (68.1); (d) mais tensores treinados (não só atenção + GDN + especialista compartilhado); (e) avaliação publicada (60 tarefas + 240 de regressão, SelfForge).
## 4. Principal risco

**Nenhum método publicado foi testado num MoE de 35B com atenção híbrida e tabela Engram de 20 B.** O CacheBridge foi testado em modelos densos; o `cache_compat.py` exige `num_key_value_heads`/`head_dim` idênticos. O mapa ridge pode não funcionar para camadas lineares (GDN) — o KV de 30 camadas recorrentes não é um vetor de atenção. O plano é medição primeiro, promessa depois: os números do Google são ponto de partida, não garantia.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)
1. **81.1 — Gabarito:** motor e gabarito rodam a mesma entrada; o teste aponta a primeira camada que ficou diferente. Pronto quando cada peça bate dentro de erro máximo pré-definido (0,001 nas contas de precisão normal, como o Google).
2. **81.2 — Alarme de qualidade:** reprova quando a lista das 32 próximas palavras muda além do limite, quando o texto se separa antes da oitava palavra, quando o modelo entra em repetição, quando a velocidade cai mais de 7% ou quando o uso de memória cresce mais de 256 MB.
3. **81.3 — Conversa limpa:** mesma pergunta em duas conversas seguidas, sem fechar o programa, exige a mesma resposta. Se a segunda sair diferente, sobrou algo da primeira.
4. **81.5 — Regra justa:** só dizer que o rascunho piorou quando a queda for maior que a variação normal (5 pontos ou o desvio, o que for maior). 20 perguntas repetidas na mesma versão não disparam alarme; uma piora de 10 pontos posta de propósito dispara.5. **81.8 — Arquivo que não se estraga:** interromper a gravação em vários pontos, inclusive na hora da troca, sempre deixa um arquivo inteiro e utilizável.
## 6. O que roda em cada faixa de máquina

| Faixa | Configuração | KV |
|---|---|---|
| **(A) 8 GB RAM, sem placa** | Qwen4 em 4 bits, tabela Engram no SSD, estado GDN em RAM | K8V4, prefixo frio no SSD; hit-rate ≥ 90% |
| **(B) 16 GB, sem placa ou placa pequena** | Qwen4 em 4 bits + LoRA dos professores | K8V4 + cache de prefixo quente em RAM |
| **(C) 24 GB + placa de 6 GB (PC do usuário)** | Qwen4 em 4 bits, 81.4/81.8 ativos, SSD NVMe | K8V4 + SSD para prefixo frio; estado GDN pinado |
| **(D) 32–64 GB, placa de 12–24 GB** | Qwen4 em 4 bits + destilação completa | KV completo em VRAM, sem SSD |

**Foco:** o alvo é o nosso próprio Qwen4-35B-A3B em 4 bits, motor e modelo. As faixas são o mapa de onde o modelo pode rodar; o trabalho é transformar o nosso Qwen4 com os professores da GhostCLI (Opus, Fable, Sonnet, GPT-6 Astra) gerando dados, destilando e julgando — e provar com benchmarks que chegamos ao estado da arte.

— claude-sonnet-5-5 via GhostCLI · entrada 9273 / saída 1996 tokens
