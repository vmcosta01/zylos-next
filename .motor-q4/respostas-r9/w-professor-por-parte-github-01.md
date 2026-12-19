<!-- modelo: claude-fable-5.2 -->
## Escopo honesto primeiro

Esta parte do material só contem READMEs de repositórios de **destilação on-policy (OPD/OPSD)** para *treino*. Não há aqui nenhum número de tokens/s, KLD, PPL ou RAM em laptop, nem nada sobre quantização, offload SSD+RAM+GPU, nem sobre decompilação de binários. Também **não há comentários de usuários** (r/LocalLLaMA/HN) nesta parte — só autopresentação de autores. Onde não há medida, eu digo que não há.

## 1) Técnicas e números que aparecem

- **ReOPD** (BaohaoLiao/ReOPD, arXiv:2607.04763): destila agente professor **sem ambiente online**, rejogando prefixos do professor. Afirma igualar/superar a OPD online com **zero tool calls** e **rollouts 4–9× mais rápidos**. Amostra posições com `p_t ∝ κ^t`, **κ=0.6**, favorecendo prefixos iniciais (menor shift). Teacher Qwen3-8B → student Qwen3-4B; usa 8 GPUs (4 professor / 4 aluno), Megatron+Ray+SGLang.- **iSDFT** (KickItLikeShika/iSDFT, arXiv:2609.24646): destilação self com **orçamento de informação** (`rho` 0.25→1.0, ramp de 150 passos, 40 iterações de bisseção) e **âncora KL ao modelo congelado** (`anchor_mu=2e-3`). Números: supera SDFT em **7 de 8** configurações; **73%** das avaliações ficam a ≤0,5 p.p. da base vs **52%** do melhor baseline (48 avaliações por método); nos 10 benchmarks de math/código tem maior mudança média que a base — **mas GSM8K ainda cai em média**.
- **CaOPD** (SalesforceAIResearch/CaOPD, arXiv:2604.16830): descreve um "Scaling Law of Miscalibration" — OPD melhora acurácia e **prendeu o modelo em sobreconfiança severa**. Correção: **alvo substituído** pela taxa empírica de sucesso `P_acc` de **K=8** rollouts verificados. Resultado afiançado: preserva melhora acurácia, **gap de sobreconfiança ~zero**, e um 8B atinge 1-Brier rivalizando LLMs de fronteira.
- **Repo de RLRT** (entrada truncada, configs `sdpo/srpo/rlsd/rlrt.yaml`, baseadas em arXiv:2601.20802, 2604.02288, 2604.03128, 2605.10781): RLRT inverte a razão teacher/student em rollouts corretos; diz superar GRPO cedo em Qwen3-4B-Base e o gap **se manter**. **Nenhum número** dado. Dados: DAPO-Math-17k.- **Listas**: Awesome-Multimodal-OPD (158 papers, 61 com código) e Awesome-OPD (114 papers, revisão 2026-10-10). Útil só a taxonomia: **White-Box** (logits do teacher, KL/JSD) vs **Black-Box** (só feedback textual/verificação) vs **PI-OPSD** vs **OPD×RL**. Survey arXiv:2604.00626 liga destilação on-policy a RL com restrição KL e discute condições de sucesso/falha. ViSpec (arXiv:2509.15235) é o único item sobre **speculative decoding**, mas é vision-language e **sem números aqui**.

## 2) O que "funciona de verdade"
Sinais verificáveis, não depoimentos: ReOPD liberou **código de reprodução (07/2026)** e checkpoints; iSDFT liberou **checkpoints + JSONs de avaliação** no HF; o Awesome-OPD documenta protocolo de auditoria e **desclaims explicitamente** que reproduziram algo (A=resumo do abstract, M=seções de método lidas). Falhas **admitidas pelos próprios autores**: iSDFT em GSM8K; CaOPD nomeia a miscalibração da família inteira; o Awesome-OPD avisa que rótulos de direção **não garantem** que cada método cumpra os critérios estritos.

## 3) O que o zylos deveria copiar/combinar

- **Não para o modelo principal**: nada aqui treina ou comprime 56,8 B parâmetros. Isso continua sendo problema de outra parte do seu material.
- **Para o roteador e o rascunho especulativo**: esses **são** alunos pequenos. Copie **iSDFT** (âncora KL `anchor_mu` + ramp de `rho`) porque o risco real de treinar um rascunho/router é apagar habilidade geral — iSDFT mediu exatamente isso (73% vs 52%).
- **Copie a mecânica do CaOPD no roteador**: em vez de o roteador "sentir" confiança, troque o alvo por `P_acc` de K rollouts verificados contra um verificador barato. É custo de treino, não de inferência.
- **Copie o padrão de dados do ReOPD**: pool **offline** de prefixos do professor + amostragem `κ^t` (κ=0.6) + **mesclar pools heterogêneos** num único aluno. É a rota de menor custo para treinar num só modelinho que faça rotear + rascunhar + decompilar, sem ambiente online.
- **Black-box OPD** (taxonomia do Awesome-OPD) se você não tiver logits de um teacher grande: use correções textuais/verificação.## 4) Hype / não serve para esse PC

- 8×H200 (CaOPD), B200/CUDA 12.8 (RLRT), 8 GPUs com Megatron+Ray+SGLang (ReOPD), vLLM colocalizado com aluno+teacher EMA+base congelado "em memória" (iSDFT): **inviáveis** em 6 GB de VRAM.
- "4–9× mais rápido" do ReOPD é **tempo de rollout em treino de RL**, não latência de inferência — não conte com isso para o desempenho no laptop.- Listas de "Awesome" e surveys: bibliografia, não resultado.
- ViSpec: só relevante se você for multimodal, e aqui não há medição que justifique.
- RLRT: promessa sem número; não baseie decisão nele.

— claude-fable-5.2 via GhostCLI · entrada 8763 / saída 4287 tokens
