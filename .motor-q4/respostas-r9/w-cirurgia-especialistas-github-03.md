<!-- modelo: claude-sonnet-5-5 -->
# Cirurgia de especialistas — parte 4/4 (GitHub)

**Aviso de honestidade primeiro:** este bloco chegou praticamente vazio. É um fragmento truncado de ~45 KB do JSON que começa no meio de uma linha (`"python scripts/drop_upcycle_ge"`, nome de script cortado) e contém **um único repositório**. Não há nenhum post do r/LocalLLaMA, nenhum comentário, nenhum Hacker News e nenhum resumo de arXiv com números. Consequência direta: **não existe aqui nenhum KLD, nenhum PPL, nenhum tokens/s, nenhum MB de RAM**. Onde eu raciocinar por minha conta, vou marcar como *inferência*, não como dado do material.
## 1) Técnicas e ideias concretas

Tudo do **`rmcwhorter/gr00t-moe-jax`** (0 stars, push 2026‑04‑24, Apache‑2.0):

- **Sparse upcycling para MoE a FLOPs ativos fixos.** O README descreve converter um head denso em MoE esparsa "a fixed active‑FLOPs — letting you scale total capacity without paying for it at inference time", citando *Sparse Upcycling* (Komatsuzaki et al., arXiv 2212.05055) e *MoEfication* (Zhang et al., arXiv 2110.01786).
- **Pipeline em 2 fases com paridade primeiro:** portar o modelo denso e verificar **bit‑exato dentro de tolerância 1e‑5 em fp32** contra a referência PyTorch; **só então** "MoE‑ificar" e fazer fine‑tuning end‑to‑end (DROID, LIBERO, OXE).
- **Especialistas estruturais hand‑coded:** o `CategorySpecificLinear` é descrito como "effectively a hand‑coded hard‑routing MoE — a natural starting point for a learned gated version".
- **Alvo concreto do DiT:** 16 blocos, cross‑attention ao contexto VL, AdaLN por timestep, inferência flow‑matching com **4 passos de Euler sobre chunks de 40 passos**; backbone Cosmos‑Reason2‑2B (Qwen3‑VL).
- **Números medidos no material:** apenas os de paridade (1e‑5 fp32). O status do repo é "Phase 1 complete" — a fase MoE **não aparece como concluída**, logo não há resultado de qualidade medido.
## 2) O que funciona na prática (e o que falhou)

- **Funciona:** a disciplina de verificação. O repo testa shapes sempre e paridade só com referência local, e quando falta a referência os testes **"skip with an explanatory prompt (not silently pass)"**. Isso é engenharia de verdade.
- **Não funciona / não foi provado:** nenhum usuário do material endossa o repo. **0 stars** = zero tração externa; trate como pesquisa pessoal, não receita validada.- **Falhou por ausência:** nada aqui diz respeito a 4 bits, a MoE de linguagem, a Windows, a VRAM de 6 GB, ou a offload SSD+RAM+GPU.
## 3) O que o zylos deve copiar ou combinar
1. **Copiar o harness de paridade, não o modelo.** Um "decompilador" que reescreve o arquivo de peso precisa, a cada reescrita, rodar logits vs. referência com tolerância fixa e **falhar alto ou declarar skip** — nunca passar silencioso. É a únicalição prática sólida do material e protege o objetivo "melhor que todas as existentes".
2. **Combinar "FLOPs ativos fixos" com o roteador.** *Inferência* (não dado do material): num MoE 35B‑A3B com ~3 B ativos, o princípio do repo justifica quantizar experts agressivamente (≈4 bits) preservando em precisão maior roteador + caminhos críticos; o modelo de decisão que você quer acoplar fica com essa tarefa natural de escolher quantos experts ativam.3. **Combinar upcycling com o rascunho especulativo.** *Inferência:* uma variante "menos experts" do mesmo checkpoint serve de draft, e o modelo completo faz a verificação — o roteador decide o corte, sem treinar um segundo modelo.
4. **Copiar a estrutura de fases + `PLAN.md`** e a ideia de especialista *hard‑routed*: no Rust, marcar como metadado de primeira classe quais blocos FFN são experts, atenção e roteador, antes de qualquer reescrita.
5. **O script truncado** (`scripts/drop_upcycle_ge…`) sugere tooling de "derrubar experts e upcyclar" — vale pedir o repo completo para ver esse script; *não* sei o que ele faz a partir do fragmento.## 4) Hype / não serve para o PC- **Robótica (GR00T, π₀, SmolVLA, DROID/LIBERO/OXE):** fora do problema. Nada de texto, nada de 4 bits.
- **Exigir `torch`+`diffusers` + clone do Isaac‑GR00T** para nem ligar os testes de paridade é inviável em 6 GB de VRAM e Rust puro.
- **JAX/Flax no Windows com 23,7 GB RAM:** caminho errado para o zylos.
- **Ler "bit‑exato em 1e‑5 fp32" como garantia para 4 bits** é salto indevido: é fp32, em Dense, em robótica.
- **Qualquer número sobre SSD+RAM+GPU juntos:** o material não tem nem um dado. Não me baseie nele para dimensionar offload.

**Conclusão:** para esta parte, o que se pode usar é o *método* (paridade estrita, fases, especialistas estruturais), não resultados. Se quiser números reais de KLD/PPL/tok‑s, o bloco que os traria seria o das postagens do r/LocalLLaMA ou dos resumos de arXiv — reenvie-os que eu extraio.

— claude-sonnet-5-5 via GhostCLI · entrada 1427 / saída 3002 tokens
