<!-- modelo: claude-opus-5-5 -->
## Aviso honesto sobre o material

O "material coletado" é só um JSON de 4,5 KB com **três itens**, cada um com título, URL, pontos e data. Não veio corpo de post, nem comentários de r/LocalLLaMA, nem resumos de arXiv, nem tabela de benchmarks. Ou seja: **não há números de KLD, PPL, RAM ou VRAM no material**. Vou extrair tudo que dá pra extrair sem inventar nada e marcar explicitamente o que é lacuna.

## 1) Técnicas que aparecem (com o que realmente está medido)

- **"On-Policy Distillation (2025)"** — Thinking Machines (thinkingmachines.ai/blog/on-policy-distillation/), 3 pontos, 2026-05-06. O item traz **nenhum número**. Só o nome da técnica: destilar treinando o aluno com amostras geradas por ele próprio, com o professor pontuando.- **"Nemotron-Cascade 2: Post-Training LLMs with Cascade RL, On-Policy Distillation"** — arXiv 2603.19220, 2 pontos, 2026-03-26. Combina **RL em cascata + destilação on-policy** como recipe de pós-treino. **Nenhum número** no material.
- **"Show HN: Swift-Qwen3.8-27B, -58.3% thinking, x1.95 speed, accuracy of xhigh"** — huggingface.co/ukisai/Swift-Qwen3.8-27b, 33 pontos, 2026-09-16. **Este é o único item com números**, e eles vêm do próprio título do post: **-58,3% em tokens de "thinking", x1,95 de velocidade, mantendo acurácia nível "xhigh"**. São **autodeclarados pelo autor**, não verificados; nada sobre RAM, PPL ou KLD.
## 2) O que funciona na prática segundo usuários / o que falhou

**Indeterminável.** O JSON não contém um único comentário de usuário. Os três itens têm **3, 2 e 33 pontos** — engajamento baixíssimo no HN, o que significa que nem o "33 pontos" sustenta qualquer conclusão de validação comunitária. Qualquer afirmação do tipo "usuários relatam que X funciona" seria inventada. Recomendo **re-coletar**: baixar o corpo do post do HF, o abstract do arXiv 2603.19220 e a página do Thinking Machines, e pegar a thread do r/LocalLLaMA que ficou de fora.

## 3) O que o zylos deveria copiar/combinar

Lê-se daqui só uma direção de projeto, e ela é coerente com o hardware:

- **Apostar em cortar raciocínio, não em cortar peso.** É o único resultado quantitativo no material (-58,3% de thinking, x1,95 de velocidade). Para um alvo de ~4 bits num PC com 6 GB de VRAM, o gargalo de latência em tarefas longas é **quantos tokens você gera**, não só quantos cabem na memória. Um professor-por-parte que escreve 10x menos tokens vence um quantizado que mantém o tamanho.
- **Destilação on-policy + RL em cascata** (as duas referências) é a recipe de pós-treino citada. Ela é exatamente o que faria sentido para "superar os demais" 4-bit: os 4-bit que existem hoje são majoritariamente só quantização de peso, sem nenhum pós-treino de recuperação. Combinar os dois itens do arXiv/blog num pipeline de recuperação pós-quantização é o ângulo pouco explorado — mas **o material não prova ganho nenhum**, então trate como hipótese a validar.
- **Roteador, rascunho especulativo e "decompilador": o material não fala de nada disso.** Nenhuma das três fontes menciona roteamento MoE, speculative decoding ou decompilação. Não há base para recomendar desenho a partir delas.

## 4) Hype / o que não serve no nosso PC

- **Nemotron-Cascade 2 (2 pts) e On-Policy Distillation (3 pts)**: são papers/posts de laboratório com GPU em集群. Servem como **receita**, não como código executável no i5-13420H + RTX 3050 6 GB. Sem números no material, não dá pra dimensionar custo de treino.
- **Swift-Qwen3.8-27B**: modelo de **27B**. A 4 bits isso é ~13,5 GB de pesos — não cabe nos 6 GB de VRAM, e a ideia de "3 B ativos"MoE não existe num 27B. Serve como **ideia** (cortar thinking), não como binário pra copiar.- **Generalização do "-58,3%"**: é um único modelo, um único autor, sem reprodutibilidade no material. Tratar como pista, não como meta.
- **Cuidado com o "decompilador" de arquivo de modelo**: reescrever pesos em runtime é a parte com mais chance de virar hype — nada no material endereça isso.

**Próximo passo concreto:** re-coletar com corpo de texto (HF card completo, abstract 2603.19220, thread do r/LocalLLaMA). Sem isso, qualquer "melhor que todas as existentes" é chute.

— claude-opus-5-5 via GhostCLI · entrada 643 / saída 2085 tokens
