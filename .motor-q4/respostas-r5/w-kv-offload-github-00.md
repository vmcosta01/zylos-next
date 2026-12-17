<!-- modelo: claude-sonnet-5-5 -->
# KV-offload — análise do material recebido

**Aviso metodológico importante:** o bloco "parte 1 de 1" contém **apenas 2 entradas**, ambas repos com **0 stars**. Não há, neste material, nenhum post do r/LocalLLaMA, nenhum comentário de usuário, nenhuma thread do Hacker News e nenhum resumo de arXiv. Consequentemente **não existe nenhum número medido** (tok/s, KLD, PPL, GB de RAM) para citar. Vou marcar explicitamente onde a fonte é o README de um repo e onde é inferência minha.

---

## 1) Técnicas/ideias que aparecem

- **GITHUBTANMAY2003/kv-offload** (0 stars, pushed 2026-12-14): offloader hierárquico de KV-cache em três níveis — mantém só os **blocos quentes de KV na GPU**, faz *spill* do resto para **RAM CPU → SSD**, com **prefetch assíncrono** antes de o decode loop precisar deles. A alegação do README é que "a saída permanece **token-for-token idêntica**" enquanto a GPU sustenta um contexto muito maior. **Nenhum número.** O próprio README diz: "*Status: work in progress… Only the project skeleton exists so far*", com um plano de seis fases em `docs/PLAN.md`. Stack: Python 3.11, `pytest`.
- **dbedi3311/long-context-serving-lab** (0 stars, pushed 2025-12-18): laboratório de serving mínimo combinando **(a)** KV paging estilo PagedAttention, **(b)** offload KV em níveis (GPU→CPU→SSD), **(c)** sliding-window attention, **(d)** speculative decoding, **(e)** chunked RAG, mais **servidor FastAPI multi-sessão e benchmarks reprodutíveis**. O README **não publica os resultados** desses benchmarks.

## 2) O que funciona de verdade na prática
Não há prática documentada. São dois repos de 0 stars; um deles declara que só existe o esqueleto. Não há relato de falha porque não há relato de uso. **Conclusão honesta: este material não prova nada; serve apenas como mapa de ideias.** O "que falhou" aqui é o risco de o zylos esperar infraestrutura pronta que não existe.
## 3) O que o zylos deve COPIAR/combinar

- **Copiar o invariante de aceite do kv-offload**: "saída token-for-token idêntica" (README). Isso é ouro para o nosso caso: num modelo em ~4 bits a saída já muda por causa da quantização; se o zylos tiver esse teste como *oracle*, ele consegue **separar erro de quantização de erro de offload/paginação** — e é assim que ele provar, com número, que é melhor que os concorrentes, em vez de alegar.
- **Copiar a disciplina de plano em fases** (`docs/PLAN.md`, seis fases, kv-offload) e portá-la para Rust, com um harness por fase.
- **Copiar do long-context-serving-lab a combinação paged KV + sliding window + speculative decoding num servidor único** — é a arquitetura mais completa do material. O elemento mais valioso para nós é a exigência de **benchmarks reprodutíveis**: sem isso a meta "melhor que todas as existentes" é infundável.
- **Combinação que o material não faz e o zylos deve fazer**: usar **página de KV (bloqueio discreto) como unidade do offload hierárquico**, já que *spill* por tensor contínuo não casa com MoE; manter **KV quente + janelas deslizantes na GPU** e despejar o frio em RAM/SSD com prefetch; rodar o **rascunho especulativo do roteador** na RAM para não brigar por VRAM; e manter o **decompilador fora do loop de inferência** (etapa offline), para nunca pagar I/O de SSD no caminho do decode.
- **Lacuna a resolver por conta própria**: nada no material trata de Rust, Windows 11, MoE, quantização em 4 bits ou VRAM de 6 GB. Todo esse trabalho é do zylos.

## 4) Hype / o que não serve para o nosso PC

- **"token-for-token identically"** é alegação de README de projeto WIP, não resultado — não deve entrar no design como fato.
- **0 stars + esqueleto** = nenhum sinal de robustez; nenhum dos dois é testado em hardware real, quanto mais num i5-13420H com 23,7 GB DDR5 e RTX 3050 de 6 GB.
- **Chunked RAG e multi-sessão** (long-context-serving-lab): são infraestrutura de serving multiusuário; para um usuário único em 23,7 GB de RAM, é custo sem retorno imediato.
- **Código Python/FastAPI não é portável** para o zylos em Rust; copie ideias e invariantes, não o implementation.- **Nada no material dá largura de banda do NVMe nem latência de prefetch**, então é impossível dimensionar aqui quanto SSD pode absorver sem travar — essa medição o zylos terá de fazer antes de decidir a política de *spill*.

— claude-sonnet-5-5 via GhostCLI · entrada 801 / saída 2392 tokens
