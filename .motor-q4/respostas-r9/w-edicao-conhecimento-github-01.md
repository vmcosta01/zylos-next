<!-- modelo: claude-fable-5.2 -->
## 0. Aviso de escopo
Este bloco (parte 2/2) só traz **GitHub**. Não há posts do r/LocalLLaMA, HN nem resumos arXiv no material; logo a seção (2) só pode ler autorrelatos dos próprios repos + o benchmark independente `adyrbek/llm-knowledge-editing-eval`. Não vou preencher essa lacuna com suposições.

## 1) Técnicas com números
- **Null-space (AlphaEdit)** — `adyrbek/llm-knowledge-editing-eval`, gpt2-xl 1.5B, CounterFact, 100 edições sequenciais (batch=1, seed=42, via EasyEdit): AlphaEdit eficácia **98–100%**, generalização **70–84%**, localidade **92–100%**, PPL **113,3–114,6**; MEMIT 68–80% / 36–50% / 92–100%, PPL ~112,6–114,4; **FT-L colapsa**: 90→96% de eficácia mas generalização 0–19%, localidade 80%→16%, **PPL 383,68→54.735,66**.
- **Overlay zero-gradient** — `FelixLin789/PULSE-FOMP` (FOMP-v3.6-ZeroMQ): **20,88M params (0,26% de 8B)**, **0,086 s** de compilação, **0 tokens extras**, **drift exato 0.000000 ao desligar** (`g_ext=0`); CF Para EM **83,5%**, ZsRE Gen **95–99%**, ZsRE Loc **97–100%**. No mesmo H800, AlphaEdit leva **159,9 s** (M=100) e faz 63,0% / 83,0% / 51,0%. Protocolo: n=200, greedy Gen-EM, IC Wilson, 60 McNemar pareados.
- **RAG de edição** — mesmo repo, *IKE-RAG Gated Clean* (bge-small, τ calibrado sem boilerplate): indexação **0,015 s**, CF 55,5%, MQuAKE 2-hop 33,3%, ZsRE Gen 88,0%, Loc **99,0%**, macro **69,0%**.
- **Teto multi-hop** — o próprio FOMP registra Stage 3.3 (cego, multi-semente) + falsificação D1–D5/v6 em BF16 real: teto de **~36–48% em MQuAKE 2-hop** com uma passada/zero-CoT; Hop-2 de FOMP-v4 Legible = **0,0%**; Oracle ICL chega a 59,4% mas com localidade **14,5%**.
- **Propagação automática de edit** — `Mustafa00124/knowledge-editing-dashboard`: editores de "portabilidade" **IFMET, LTI, LoCo**, mais SADR (ROME com restrição de drift seletivo de atenção), FiDAL, FiNE; SNKE e MCircKE **não existem** publicamente.- **Empacotamento 4-bit** — `adybag14-cyber/Abliteration` (29★): **DQA** (`dqa_project_fractional_q4`, `dqa_project_int4`), `biprojected_svd_directions`, `cohen_d_snr`; afirma corrigir o bug de **apagamento de 99,5%** do RTNE 4-bit em checkpoints `fractional_q4`/`W4A8` **sem drift de scale/offset**, medido em RTX 4090 num 30B-INT4. Também *Post-Norm Folding* exato de sandwich-RMSNorm.
- **Rust real**: o mesmo repo traz toolkit Cargo + GUI **Iced** + backend **mistral.rs** pinado e binário Windows `abliterate-cxx-windows-x64-msvc.zip` — o único material que já é do nosso idioma de栈.

## 2) O que se sustenta (e o que falhou)
- Sustenta: a **ordem AlphaEdit > MEMIT > FT** aparece em duas implementações distintas (repo do AlphaEdit/NSE, e o benchmark independente `adyrbek`), mas só em gpt2-xl 1.5B — **nada foi medido em MoE 56,8B/3B**.
- Falha declarada pelo próprio autor: fine-tuning sequencial destrói fluência (PPL 54.735, `adyrbek`); edições por peso em multi-hop não passam de ~36–48% e Hop-2 vai a 0 (`FOMP`).
- **Ressalva de honestidade**: todos os números do FOMP são **autorrelato**, single-seed dev split, sem reprodução de terceiros. O "1.594x mais rápido que AlphaEdit" e o "98,0% Both-Hop EM" convivem com 2-hop de 2,6–28,7% na mesma tabela — trate como marketing até replicar.
- O dashboard admite que o EasyEdit precisa de um **patch de correção do AlphaEdit** (`patches/`) — ou seja, a biblioteca oficial tem bug conhecido.

## 3) O que o zylos deve copiar
1. **Arquitetura de overlay reversível** (ideia FOMP, `g_ext=0` → drift 0.000000): em vez de reescrever pesos, o "decompilador" escreve um **delta versionado fora do arquivo**, com desligamento bit-exato. É a única forma de editar um modelo 4-bit sem corrompê-lo.
2. **Nunca editar peso packed 4-bit com RTNE**; se for preciso mexer em tensor, use a lição **DQA/SVD** do `Abliteration` (direção projetada, scale/offset intactos).
3. **Roteador de três saídas**, motivado pelos dados: fato novo e pontual → overlay/RAG; inferência de multi-hop → **prompt+CoT** (Oracle ICL 59,4% e IKE 33,3% 2-hop superam qualquer edição por peso: 15–17,7%); nunca FT.
4. **RAG de edição como caminho padrão** no hardware: 0,015 s de indexação e localidade 99,0% cabem em SSD+RAM; bge-small é barato para a 3050.
5. **Base Rust**: reaproveitar o padrão do `Abliteration` (Cargo + Iced + mistral.rs + binário Windows) em vez de escrever infra do zero.

## 4) Hype / não serve no PC
- **AlphaEdit oficial exige "at least one A40 48G GPU"**, com `torch 2.6.0`+`higher` (autograd de segunda ordem) e matriz de covariância — impossível em 6 GB de VRAM.
- O dashboard avisa: **4B ≈ 24 GB de GPU**, covariança local de **até ~20 GB**, models do main set **~137 GB**, venv ~6,5 GB. Nada disso é inferência aqui.
- FOMP v4/v5 foi medido em **H800 com BF16 real** — fora de alcance.
- **Abliteration em si** (cirurgia de recusa) não é edição de conhecimento; e o próprio repo alerta em "How to tell fewer refusals from better answers" que menos recusas ≠ respostas melhores.
- Vectors de steering (`BurnyCoder/...`, GPT-2 com `steering_vector.pt` vs. EasySteer+vllm em `.gguf`): a via GPT-2 é barata e serviria de knob de roteamento, mas **o material não traz nenhum número** — hipótese, não fato.

— claude-fable-5.2 via GhostCLI · entrada 9743 / saída 5926 tokens
