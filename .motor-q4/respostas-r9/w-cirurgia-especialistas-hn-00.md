<!-- modelo: claude-opus-5-5 -->
## 0. Aviso honesto sobre a coletaO JSON recebido tem **5 itens**, e cada um traz apenas `titulo`, `url`, `pontos` e `data`. **Não há comentários do r/LocalLLaMA, nem resumo de paper do arXiv, nem métricas** (tok/s, KLD, PPL, RAM). Os únicos números disponíveis são pontos de HN e os tamanhos que aparecem no próprio título ("57GB", "56.8GB"). Não vou fabricar medições.

## 1. Técnicas que aparecem (com o que o material efetivamente dá)

- **MoEspressoV2** — HN: *"Show HN: I shrank DeepSeek V4 Flash to 57GB and it wrote a compiler on my Mac"* (HF: `steadfastgaze/DeepSeek-V4-Flash-0731-Coder-56.8GB-MoEspressoV2`, **21 pontos, 16/08/2026**). Ideia: **reescrever o arquivo de um MoE grande num artefato único de 56,8 GB** e usar numa máquina pessoal. Números do material: só o tamanho do artefato.- **Reap** — *"One-Shot Pruning for Trillion-Parameter Mixture-of-Experts Models"* (blog Cerebras, **3 pontos, 18/10/2025**). Ideia: **poda em um único passe** (one-shot) em vez de retrabalho longo. É a alavanca certa para o "4 bits" do zylos: podar primeiro, quantizar depois. O material não traz números de degradação.
- **Fora de alvo:** *Frostbyte* (58 pts, 07/12/2026 — alternativa leve ao Linear), *Formal Verification for TypeScript* (7 pts, 18/12/2026) e *personal Google* (5 pts, 2021). Nenhum trata de MoE, quantização ou inferência local.

## 2. O que funciona na prática / o que falhou
**Não é possível afirmar.** O material não contém nenhum relato de usuário — nenhum comentário, nenhum benchmark independente, nenhuma thread. O que dá para dizer:

- O único item tecnicamente relevante é um **autorrelato de Show HN** (o autor descrevendo o próprio modelo). Tração modesta: **21 pontos**, menos que Frostbyte (58) — o que sugere que o tema MoE-comprimido tem apelo de nicho, não de massa.
- **Sinal de coleta quebrada:** 3 dos 5 itens são ruído. Recomendo refazer com queries explícitas ("MoE quantization", "expert pruning", "ktransformers", "llama.cpp mmap RAM offload") antes de decidir arquitetura.

## 3. O que o zylos deveria copiar/combinar

1. **Copiar o padrão de prova do MoEspressoV2**: a demonstração que colou não foi um número, foi *"escreveu um compilador"*. Para o zylos, a demo should ser exatamente a que você já quer: **abrir um binário pequeno e reescrever/decompilar com o modelo em RAM+SSD+GPU**, com tempo e saída mostrados. Isso vende e é auditável.2. **Copiar o Reap como etapa 0 do pipeline**: *one-shot pruning* antes de qualquer quantização agressiva. Combinação sugerida: podar experts redundantes → destilar/reconstruir → quantizar para ~4 bits → empacotar num arquivo reaberto pelo seu "decompilador" (que, no seu desenho, é o *contêiner/repacker* do modelo, não só a tarefa de RE).
3. **Roteador + rascunho especulativo são a única forma de o seu hardware competir**, porque deslocam o gargalo de *capacidade de VRAM* para *capacidade de banda*. Distribuição lógica: roteador e cache do rascunho ficam residentes na RTX 3050 6 GB; os experts frios ficam em RAM mapeada (`mmap`) com pré-busca do NVMe; o SSD é o backing store, nunca o caminho quente. **Atenção: isso é engenharia sua, não achado do material** — o material não mede nada disso.
4. **Definir os números que faltam**: tok/s de decode com pesos só em RAM, pico de RAM, e delta de qualidade vs. a versão cheia. Sem isso, "melhor que todas as existentes" é infalsificável.

## 4. Hype / o que não serve para o seu PC

- **Frostbyte** (58 pts, link `?via=hn`): referral de SaaS. Zero aproveitamento.- **Personal Google** (2021): nada a ver com inferência local.
- **"4 bits melhor que todas as existentes"**: pretensão que o material não sustenta. O artefato comparável é de **56,8 GB** — várias vezes a sua RAM de 23,7 GB. Não existe medição no material sobre Qwen4-35B-A3B; não trate o nome como evidência.- **Decompilar binários como tarefa**: no material, o resultado notável foi o modelo *escrever um compilador*, não *decompilar*. São habilidades diferentes; não misture as duas metas na primeira release.

— claude-opus-5-5 via GhostCLI · entrada 751 / saída 2873 tokens
