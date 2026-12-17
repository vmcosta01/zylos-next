<!-- modelo: claude-sonnet-5-5 -->
**Aviso de escopo:** o material enviado só contém resumos de arXiv (tema "experts-poda"). Não vieram GitHub, r/LocalLLaMA nem Hacker News, então a seção (2) usa apenas evidência controlada dos papers — não há relato de usuário citável.

## 1) Técnicas e números (fonte entre parênteses)
- **REAP** (arXiv 2510.13999v3): poda ponderada por router (gate × norma de ativação); supera merging em tarefas gerativas de 20B–1T, especialmente a 50%; **quase lossless em código** (Qwen3-Coder-480B, Kimi-K2) cortando 50% dos experts.
- **FlexMoE** (2606.27866v2): espaço de pesos fatiável compartilhado entre orçamentos; Qwen2-57B-A14B com **~99,8% da performance base cortando 50% dos parâmetros roteados**; troca de orçamento em runtime com co-design de kernel.
- **Expert Eviction / offloading** (2611.15842v1), medido com cópias CPU→GPU reais em OLMoE-1B-7B + L40S: toda política que **fixa** o conjunto de experts e decodifica mais rápido que LRU paga **≥0,067 nats** de next-token loss; "evict farthest-in-future" copia **2,1× menos** experts que LRU, sem perda, a **3,5%** do ótimo; usar os **próximos 16 tokens** de demanda recupera **96%** do ganho (estatística de passado: 27%).- **RIVET** (2612.01990v1): self-speculative, training-free e lossless; até **1,55×**.
- **AcceptMoE** (2608.02989v2): **90,63% vs 90,90%** do EAGLE-3 (≤0,27 pp); **1,290×** de throughput em batch 1 (SGLang); elegência por *cache residency* em vez de prefetch.
- **RScale** (2611.36514v1): correção por token via log-ratio dos segundos momentos das gates, custo O(d); até **+3,73 pontos em Qwen3.6-35B-A3B** (irmão direto do alvo).
- **ACE** (2609.05228v1): training-free/calibration-free, tabelas offline + lookups online, **sempre mantém top-1**.
- **CASE** (2612.18209v1): ~**2%** dos FLOPs de Full-K, pula 50% das avaliações exatas mantendo 99% (resumo truncado).
- **Baseline duro** (2610.28369v1): k reduzido **estático** é difícil de superar consistentemente.

## 2) O que se sustenta; o que falhou

- **Sustenta:** poda REAP em geração; eviction farthest-in-future; self-spec com aceitação exata; correção de energia de saída (RScale).
- **Falhou:** a leva de "alocadores dinâmicos de experts". Em 2610.28369v1 vários métodos perdem do baseline estático e o **k efetivo em calibração diverge do k em teste**, super/subestimando compute. E 2611.15842v1 mostra que otimizar velocidade fixando experts cobra 0,067 nats.
- **Lacuna crítica:** nenhum item mede **4 bits × 50% de poda sobre o alvo**. Não existe KLD/PPL/RAM do Qwen4-35B-A3B no material — precisa ser medido no zylos antes de alegar superioridade.
## 3) O que o zylos deve copiar/combinar

1. **REAP 50% + quantizar só os experts sobreviventes.** É a única combinação com evidência em *código*, que é justamente a tarefa "decompilar binários".
2. **Política de cache farthest-in-future com lookahead de 16 tokens.** É literalmente o padrão SSD→RAM→VRAM que você quer, com número medido (2,1× menos cópias). **Não fixe um conjunto de experts** — esse caminho tem perda medida.
3. **RScale em cada camada/token** sempre que k for reduzido: ganho barato e medido na família 35B-A3B.4. **Roteador/decisor = estatísticas do próprio router** (ACE: tabelas offline + lookups; RIVET: orçamento por camada). Treinar um modelo decisor extra competiria pela RAM escassa.
5. **Rascunho especulativo self-spec** (RIVET) + **elegência por residency** (AcceptMoE): o draft não deve multiplicar a união de experts carregados — em offload, tráfego é o gargalo, não tokens.
6. **Formato de arquivo ("decompilador"):** adote a ideia FlexMoE de um artefato **fatiável com máscaras por orçamento** (um arquivo → perfis de 6/12/24 GB, troca em runtime), e **RouteMark** (2508.01784, RSF/RPF) como digitais de routing para provar linhagem e detectar mutação do modelo.
7. **Regra de ouro:** meça contra o baseline estático (k reduzido) antes de qualquer heurística.

## 4) Hype / não serve no PC

- **TAOT-MoE** (1,43×, 74%): treinamento multi-node com opt-transport; irrelevante para inference numa laptop.- **SMoES, MoDES, ProSE, KAB-MoE**: são MoE-MLLM (visão); 97,09% @83% e 1,7× de prefill não transferem para texto.
- **ExEm** (2001.08503): "experts" de rede social — falso positivo do termo de busca.
- **MergeMoE / Sub-MoE**: merging tem erro irredutível em geração segundo 2510.13999v3.
- **Kernel Triton do CASE**: custo de portabilidade em Windows/RTX 3050; só depois de medir.
- **Não prometa "melhor que todas as existentes"**: o material não contém nenhum benchmark do alvo.

— claude-sonnet-5-5 via GhostCLI · entrada 8761 / saída 6972 tokens
