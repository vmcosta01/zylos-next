<!-- modelo: claude-sonnet-5-5 -->
# Avaliação do material `decisao__github.json [180000..225000]`

**Conclusão honesta e primeiro: este trecho não contém nada útil para o seu projeto.** Ele é documentação do GitHub (páginas de *Discussions*, *Education* e *Classroom*). Não há um único número de tok/s, KLD, PPL, RAM ou benchmark nele. Explico abaixo, tópico por tópico, para você não gastar tempo procurando o que não está lá.

## (1) Técnicas/ideias concretas que aparecem — nenhuma relevante

O que realmente existe no chunk é:

- **`github/docs`, `content/discussions/*.md`** — habilitar Discussions, criar categorias ("#️⃣ General", "💡 Ideas", "🙏 Q&A", "🙌 Show and tell"), fixar/discarçar discussões, converter issues em discussões, dar permissões de moderador a contribuidores (`granting-higher-permissions-to-top-contributors.md`).
- **`content/education/*` e `content/education/about-using-makecode-arcade-with-github-classroom.md`** — GitHub Classroom, MakeCode Arcade como IDE online, desconto para educadores.
**Por que isso veio aqui:** o seu coletor buscou o termo "decisao/decision" e casou com a frase da introdução de Discussions: "follow along on **decisions** affecting the community's way of working" (`content/discussions/index.md`). É um **falso positivo puro de keyword matching**. Zero relação com roteador de MoE, rascunho especulativo ou decompilação.

**Números medidos no material: nenhum.** Não há velocidade, KLD, PPL, benchmark nem consumo de RAM em nenhuma linha deste trecho.

## (2) O que funciona na prática segundo usuários — não aplicável

Não há r/LocalLLaMA, Hacker News ou resumo de arXiv neste chunk (apesar de o cabeçalho prometer esses temas). A única "prática" documentada é a do próprio GitHub, que é sobre moderação de fórum, não sobre inferência. Não posso dizer o que "funciona" para o Qwen4-35B-A3B a partir daqui, porque nada foi testado ou relatado aqui.

## (3) O que o zylos deveria copiar/combinar — a lição é sobre o *pipeline*, não sobre o modelo

Só uma coisa é sustentável pelo material, e é a mais importante:- **Seu retriever está poluindo o contexto.** Uma busca por tema devolveu 45 kB de documentação de fórum que não tinha relação nenhuma com o tema, e isso ocupou 1 de 12 partes do seu material. Se essa mesma lógica alimentasse o seu **roteador**, ele escolheria caminhos de processamento com base em colisão lexical. Copie a ideia oposta: **filtros semânticos + deduplicação por repositório/arquivo + descarte de chunks abaixo de limiar de similaridade**, antes de mandar para o contexto do roteador. (Base: a única observação possível aqui é que o chunk casou por uma palavra isolada, `content/discussions/index.md`.)
- **Nada mais.** Qualquer recomendação sobre量化 a ~4 bits, offload SSD+RAM+VRAM, rascunho especulativo ou "decompilador" de GGUF/saída em binário **não tem apoio neste material**. Se eu escrevesse isso, estaria inventando — exatamente o que você pediu para eu não fazer.

## (4) Hype / o que não serve para o nosso PC — indeterminável

Não é possível julgar adequação para o i5-13420H + 23,7 GB + RTX 3050 6 GB a partir de documentação de Discussions. Seria chute.

## O que você precisa refazer para eu poder responder

Recolete as partes com estes termos, e descarte `github/docs`, `content/education`, `content/discussions`, `MakeCode`:
- **Roteamento MoE:** "expert routing", "expert choice", "top-k gating", "MoE offload CPU/GPU hybrid".
- **Quantização:** "4-bit", "Q4_K_M", "imatrix", "per-group scale", "weight-only quantization", métricas **KLD** e **PPL** vs. FP16.
- **Especulativo:** "speculative decoding", "draft model", "acceptance rate", "self-speculative", "EAGLE", "medusa".
- **Offload/DDR5:** "llama.cpp --n-gpu-layers", "tensor offload", "mmap NVMe streaming", "KV cache quantization q8_0".
- **Arquivo de modelo:** "gguf editor python", "gguf-py", "safetensors rewrite", "reshape tensor".
- **Decompilação:** "binary decompiler LLM", "reverse engineering LLM", "Ghidra + LLM".

Mande as outras 11 partes (ou só as que casarem com esses termos) e eu faço a análise com números citados, conforme as 4 seções que você pediu. Prefiro responder "não há dado" a fabricar um tok/s plausível.

— claude-sonnet-5-5 via GhostCLI · entrada 10151 / saída 1798 tokens
