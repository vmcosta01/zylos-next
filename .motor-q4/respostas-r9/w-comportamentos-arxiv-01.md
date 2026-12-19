<!-- modelo: claude-sonnet-5-5 -->
## 0. Escopo da fonte
Este bloco (parte 2/3) só contém resumos de arXiv — **não há nenhum número** de tokens/s, RAM, VRAM, KLD ou PPL para Qwen4‑35B‑A3B ou qualquer量化 de 4 bits, nem posts do r/LocalLLaMA/GitHub de usuários. Logo, nada aqui sustenta afirmações sobre "caber em 23,7 GB / 6 GB". Abaixo uso apenas o que existe.
## 1) Técnicas concretas e números medidos
- **Self-correction decomposta** (arXiv 2601.00828, *Accuracy-Correction Paradox*): GSM8K‑Complex (n=500/modelo, 346 erros); GPT‑3.5 (66% acerto) corrige 26,8% vs DeepSeek (94%) com 16,7% — 1,6× mais. Detecção varia de 10% a 82%; Claude detecta 10% mas corrige 29% intrinsecamente. **Dicas de localização pioram todos os modelos.**- **S²R** (2502.12853): com só 3,1k amostras de auto-verificação, Qwen2.5‑math‑7B vai de 51,0% → 81,6%. Código: github.com/NineAbyss/S2R.
- **SPOC** (2506.06923): verificação intercalada em **passagem única**, terminando dinamicamente → +8,8%/+11,6% em MATH500 e +10,0%/+20,0% em AMC23 (Llama‑3.1‑8B/70B).
- **SETS** (2501.19306): paralela (amostragem) + sequencial (refino) sem treinamento; sem números no resumo.
- **Depth-recurrent / looped**: KL entre loops cai de 3,9e‑1 (2º loop) para 8,5e‑6 (16º); mediana converge no loop 6, ~10% dos tokens seguem até a profundidade média de 8; regra **treinamento-livre** atinge qualidade de profundidade‑8 com **4,94 loops médios (‑38%)** (2607.14427). **LoopFold** (2610.35556): 1,4B, 53,41% → 56,38% média em 8 tarefas, usando 5 estágios sequenciais e **‑46% de latência** vs 9 loops vanilla. **Sampler de difusão forcing** (2510.14961): até **5× speedup** num modelo recurrent-depth de 3,5B **sem retreinar**.
- **Agentic/tool-use**: Davinci‑Tool (2610.16867) leva **Qwen3-Coder-30B-A3B-Instruct** de 52,4 → 88,2 (τ²‑bench), 30,4 → 62,8 (BFCL v4 multi-turn), 16,9 → 56,2 (MCP‑Atlas), com 30.395 trajetórias verificadas. EigenData (2601.22607): 73,0% Airline / 98,3% Telecom (pass^1). SLAI T‑Rex‑V2 (2611.38571): 38,26% → 50,86%, **‑82,5% de rollout** com reuso calibrado de trajetórias.
- **Signed RL Environments** (2611.39532): recompensa só de registro assinado + verificador offline; 40 cheats; violação cai de 11/24 para **0/24** com um controle textual.

## 2) O que funciona de verdade (e o que falhou)
- **Funciona**: verificação **externa/verificável** — simulador no loop (VeriAssist, 2406.00115), verificadores executáveis (Davinci‑Tool), fallback verificado por rejeição (SEVerA/FGGM, 2603.25111).
- **Falha**: self-correction **intrínseca** é amplamente ineficaz (2601.00828); **portões aprendidos** (linear/MLP) não superam readouts de confiança pós-hoc (2607.20519v2) nem a KL não treinada entre loops (2611.02333v1: +0,00125 [‑0,0041, +0,0065], sem vantagem); o router treinado em 2607.14427 **não reduziu nada**; chunking no RLT derruba swap‑S5 de 100% → 20% (2610.07591v2).
- **Aviso metodológico**: em 2611.02333 a "regra de seleção" inverte a conclusão (‑0,022 [‑0,026, ‑0,018]) e o probe estourou o orçamento em 1 de 2 benchmarks OOD.

## 3) O que o zylos deve copiar/combinar
1. **Halting por KL entre loops, treinamento-livre** (2607.14427 + 2607.20519): é grátis em RAM/VRAM e dá ~38% de computação economizada — o roteador vira readout de confiança, não rede treinada.
2. **SPOC** (passagem única, verificação intercalada) + **parallel sampler** (2510.14961): encaixa bem em rascunho especulativo, porque evita um segundo passe completo sobre um MoE de 3B ativos.
3. **LoopFold** como opção de latência (‑46%) quando a qualidade média em tarefas importa mais que o pior caso.
4. **Receita de tool-use**: SFT + DPO com verificadores executáveis (Davinci‑Tool) prova que **dados verificados** movem um MoE 30B‑A3B em agentes — o argumento mais forte de que o ganho virá de verificador + dados, não de mais bits.
5. **Ambiente assinado** (2611.39532) para o "decompilador": toda chamada a arquivo/binário logada e verificável offline, com gate honesto=1 / cheat=0.

## 4) Hype / não serve para este PC
- Todo o bloco de **RL pesado** (Co‑RL 2608.17253, SAIL‑RL 2612.11205, OpenClaw‑RL 2603.10165, EmbodyAgent 2611.26196) exige infraestrutura de treino/GPU de datacenter.
- **Robótica/VLM, perguntas aclaratórias** (2410.13788: +5% F1) e vídeo‑planning (RELIC) não tocam nosso problema.
- Qualquer promessa derivada deste material sobre **4 bits, offload SSD+RAM+VRAM ou KLD de quantização**: inexistente aqui — precisa da parte 1 ou 3.

— claude-sonnet-5-5 via GhostCLI · entrada 10319 / saída 4195 tokens
