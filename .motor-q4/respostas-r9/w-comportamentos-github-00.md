<!-- modelo: claude-fable-5.2 -->
**Aviso de escopo:** o material recebido são 8 READMEs de GitHub — não há r/LocalLLaMA, HN nem papers avulsos. Nenhuma linha fala de quantização 4‑bit, offload de MoE, mmap, KLD, PPL ou tok/s. Não vou inventar esses números.

## (1) Técnicas concretas com número- **Latent Bridge** (`19PINE-AI/latent-bridge-games`, arXiv:2606.24470): dois modelos congelados (MiniCPM‑o 4.5 ~9B rápido + Qwen3‑VL‑8B‑Thinking lento) e um único bridge treinado de **33M**. `L−F` rastreia `T−F` com **Pearson r = 0,93** (7 Atari + MetaDrive). Greedy: MsPacman 256→408(T)→628(L, **+54%**); RoadRunner 0→475→**608 (+28%)**; River Raid 1033→337→612 (**+82%**). Sob sweep de decoder: nunca significativamente pior que texto, melhor em **2 de 7**; texto+latente juntos **interfere: −96% em RoadRunner**.
- **CODI** (arXiv:2502.21074, via `GusSand/CoT_Exploration`): CoT comprimido em espaço contínuo por autodestilação; **3,1× de compressão**, **+28,2%** sobre SOTA anterior em GSM8K — mas em **GPT‑2 scale**.
- **Self‑Verifying‑AI** (`Harsh0012-ux/SVA`, 2026‑11‑22): 3 candidatos (`VERIFICATION_CANDIDATES`) → execução em sandbox Docker → evidência por teste (pass/fail, stdout/stderr, timing, tokens) → seleção por contagem de testes visíveis → repair limitado. **HumanEval 92% → 100%** (auto‑reportado).
- **ClarifyRL** (`anurag203`, GRPO em Qwen3‑1.7B): nota média 0,063→0,075 (**+19%**), event planning 0,138→0,201 (+46%), 50 cenários; só β=0.3 supera a base.
- **CRSM** (`Pomilon-Intelligence-Lab/CRSM`, 6★): MCTS assíncrono sobre Mamba, injeção esparsa por camada, "latency buffer" (gerador "já 3 tokens à frente"), MV‑Critic com penality de incerteza. **Zero números medidos.**
- **HyCoT** (`AromalBiju1`, Coconut→Qwen3.5‑4B, 24 camadas DeltaNet : 8 full‑attn): **nenhum benefício mensurável** vs. controle sem thought, a 500 exemplos LoRA r16 (2× T4).
- **MythosForge** (`smouj`, 1★): profundidade recorrente, patch LTI, MoE roteado+compartilhado, ACT. Só "30/30" e "39/39" — **testes de API**, não modelo.

## (2) O que funciona / o que falhou
Não há relatos de usuários no corpus; o que existe é admissão dos autores.
**Funciona:** verificação por execução (SVA); acoplar **exatamente um** canal (latent bridge); GRPO pequeno com âncora β (ClarifyRL).
**Falhou:** Coconut em arquitetura híbrida linear‑attention (HyCoT, negativo); texto+latente simultâneos (−96%); robust SA aplicada onde já se vencia — piorou (MsPacman, Seaquest); CRSM é *proof‑of‑concept* com rewrite anunciado por bugs de sincronização/state‑drift; SVA com PRs #1/#2 não mesclados e screenshots ausentes; MythosForge **não publica pesos**.

## (3) O que o zylos deve copiar/combinar

- **SVA como esqueleto do "decompilador"**: candidatos → sandbox → evidência → seleção → repair. Vantagem decisiva no seu PC: a verificação roda em CPU (executar o binário), preservando os 6 GB da 3050 para o modelo. Adote o caveat do próprio repo: teste passando é evidência, não prova.
- **Regra do latent bridge, traduzida**: roteador e rascunho só ligados onde foram medidamente melhores (eles acharam ganho em 2/7, empates em 5/7 — meça por domínio e desligue no resto). E **um canal só**: rotear *ou* injetar estado, nunca os dois (−96%).
- **CRSM como ideia, não como código**: drafter correndo à frente com buffer de defasagem de ~3 tokens + regra "sem consenso entre cabeças, não injete" para aceitar/rejeitar tokens ou escolher expert.
- **HyCoT como checklist em Rust**: estados recorrentes não fatiáveis, in‑place quebra autograd, checkpointing ⇒ sem cache, kernel fundido sem backward. Traduzindo: reuso in‑place de buffers e kernels sem caminho reverso travam qualquer fine‑tune.

## (4) Hype / não serve no PC

- **Nexus**: depende de API Groq (Llama 3.3 70B remoto); nada local, zero números.
- **CRSM em 6 GB**: MCTS concorre pela mesma memória/banda; alvo de 100k–500k parâmetros é ordens de magnitude abaixo de 3B ativos.
- **ClarifyRL**: ganho absoluto de 0,012 de nota e rubrica de hackathon — não é benchmark.
- **CODI/Coconut**: escala GPT‑2 / 500 exemplos; não paga em 35B.
- **MythosForge**: 8 screenshots, tabela de "o que NÃO afirmamos", nenhum tok/s — estética de pesquisa, medição zero.
- **Lacuna crítica**: este material não cobre o núcleo do seu problema (4‑bit, SSD+RAM+VRAM sem travar, tok/s, decompilação). Peça uma parte 2 focada em mmap/offload de experts e speculative decoding antes de projetar.

— claude-fable-5.2 via GhostCLI · entrada 12091 / saída 6415 tokens
