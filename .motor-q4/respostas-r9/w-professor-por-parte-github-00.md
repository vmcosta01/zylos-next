<!-- modelo: claude-fable-5.2 -->
## (1) Técnicas concretas + números do material

- **mini-verl** (DaoyuanLi2816, 315★, v0.16.0): PPO/GRPO/OPD em **uma GPU de consumo**. Números medidos (RTX 4080): Qwen3‑0.6B/1.7B OPD, 8 updates sobre 32 prompts, **3,1914 GiB** de VRAM reservada pico; SmolLM2‑360M/1.7B **1,4961 GiB**. Interrupção após o update 4 retomou com trajetória, adapter e otimizador **byte‑idênticos**. Arquitetura: ator, crítico, referência, recompensa e professor **compartilham a GPU em fases sequenciais**.
- **KDFlow** (songmzhang, 256★, EMNLP 2026): SGLang (professor) + FSDP2 (aluno) desacoplados; **destilação cross‑tokenizer nativa (Llama→Qwen)**; multi‑professor com `--teacher_routing_key` (roteamento por amostra); batch dinâmico acelera **60–100%**; EMA de professor (decay 0,999); streaming de hidden states.
- **ECOS** (AMAP‑ML, AAAI 2027): Qwen3‑1.7B física — melhor run **57,5%** com ou sem ECOS, mas a **pior de 5 seeds subiu de 25% → 45%**. Tem demo **em CPU**, sem pesos.
- **RLCSD** (THU‑BPM, 120★): destilação contrastiva; trata *privilege‑induced style drift*; seleciona **~20–30% dos tokens**; K=4, τ=1,3, λ=0,5, δ=0,02, η=0,5; Qwen3 1,7/4/8B + OLMo‑3‑7B.
- **KnowledgePurification** (M1nasGera1s, ICLR 2026): roteador DeBERTa pré‑treinado mantém **só o professor mais confiável por amostra**; KD com lr 2e‑5, 2000 steps.
- **ScalingDown-LLM** (tongprdn): KL + MSE de camada escondida; DistilBERT **83% / F1 0,83** e "tempo de inferência quase pela metade" (sem latência declarada).
- **Curadorias**: awesome‑on‑policy‑distillation (938★, 800 entradas) — OPD como primitiva padrão em Qwen3, DeepSeek V4, Claude Fable 5.2‑5, MiMo, Nemotron‑Cascade 2; traz seção de **Speculative Decoding (treino de draft model)** e Black‑Box OPD (2511.10643). nick7nlp (604★, 464 entradas, **155 com código**), com "Skills vs. Knowledge" (2610.09639).
## (2) O que funciona e o que falha

Aviso: **esta parte só contém READMEs de GitHub** — não há relatos de r/LocalLLaMA/HN, nem PPL, KLD, tok/s ou RAM. então o "funciona/falha" só dá para extrair dos modos de falha documentados:

- Funciona: OPD denso por token reduz o gap train‑inference (chrisliu298); roteamento por amostra (KDFlow, KnowledgePurification); calibração de entropia reduz colapso (ECOS).
- Falha documentada: instabilidade, **colapso de diversidade e mismatch de tokenizer** (Revisiting OPD 2603.25562, Entropy‑Aware OPD 2603.07079, Rethinking OPD 2604.13016, citados em chrisliu298). Auto‑destilação **degrada** o raciocínio quando o aluno imita a confiança do professor (beanie00 / COLM 2026, 2603.24472) — daí o RLRT inverter o sinal. ECOS: poucos updates bastam para o modelo repetir respostas curtas quase idênticas.

## (3) O que o zylos copia / combina

- **Esqueleto de fases do mini‑verl + desacoplamento SGLang/FSDP2 do KDFlow**: é a única arquitetura do material que evita co‑residência professor+aluno — troca memória por tempo, exatamente o "não travar" com SSD+RAM+VRAM.
- **Cross‑tokenizer do KDFlow**: é o que permite destilar Qwen4‑35B‑A3B num aluno com layout/vocabulário reescrito pelo decompilador, desviando o único modo de falha que o OPD sofre estruturalmente (tokenizer mismatch).
- **Roteador por amostra** (KnowledgePurification / `--teacher_routing_key`) como base do modelo de decisão; e usar **OPD para treinar o rascunho especulativo** (seção de Speculative Decoding de chrisliu298), com Black‑Box OPD (2511.10643) se o professor só expor texto.
- **Calibração de entropia (ECOS) + filtro de 20–30% de tokens (RLCSD)**: num aluno 4‑bit de ~3B ativos, o risco real é variância entre seeds — e o único número do material que melhora isso é 25%→45% de pior caso, com teste em CPU.
- Partir das **155 entradas com código** de nick7nlp como backlog, não do zero.

## (4) Hype / não serve no PC

- Multi‑node TP/PP (KDFlow v0.1.2), DeepSpeed ZeRO‑2 (ECOS), batch 256 × 8 rollouts (beanie00), Docker SGLang 0.5.12 + CUDA 12.9: pressupõem múltiplas GPUs e Linux.
- Os 3,19 GiB do mini‑verl são em RTX 4080 e com modelos de 0,6–1,7B: em 3050 6 GB é só um piso, e **não** mede o professor de 56,8B.
- Claims do ScalingDown‑LLM (projeto de disciplina, 2★) e médias de RLCSD sem números declarados.
- **Nada aqui responde o núcleo do pedido**: não há 4‑bit, MoE, offload SSD/RAM/GPU nem nenhuma medida de RAM. Peça a parte 2 com esse filtro explícito.

— claude-fable-5.2 via GhostCLI · entrada 13391 / saída 5276 tokens
