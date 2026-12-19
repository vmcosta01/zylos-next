<!-- modelo: claude-sonnet-5-5 -->
## 0) Aviso sobre o material recebido
O trecho coletado (`casos-reais__cartoes.json [90000..135000]`) trouxe **um único cartão** — o guia `RUN-QWEN4-LOCALLY.md` de um build comunitário do Qwen4-35B-A3B — e **nenhum número de desempenho** (sem tok/s, KLD, PPL, RAM, benchmark). Não há posts do r/LocalLLaMA, HN ou resumos de arXiv no material. Onde não há medida, eu digo "não medido" em vez de estimar.

## 1) Técnicas concretas que aparecem (com o que foi verificado)
Fonte única: cartão `RUN-QWEN4-LOCALLY.md` em `casos-reais__cartoes.json [90000..135000]`.

- **Merge de adapter antes da quantização**: o fix multilíngue é um **LoRA de rank-37** (LPFchan/Qwen4-35B-A3B-Multilingual-Fix-LoRA) fundido no *output head* **antes** da conversão Q4_K_M — "no separate LoRA is required".
- **Layout misto de precisão**: o **output head adaptado permanece BF16**; o resto segue o layout misto do conversor Q4_K_M. Existe também um **Q3_K_M** compacto do mesmo master mesclado.
- **Gate de verificação estrutural**: "all **912 tensors** accounted for and the BF16 output head **byte-identical** to the merged master".
- **Ancoragem de reprodutibilidade**: commit do llama.cpp `72a780e6a6b5e64aee96379f67765760003d7948` e checkpoint/commit do modelo em HF (`e45bb95...`, "Qwen's 1207 checkpoint").
- **Rascunho especulativo já dentro do arquivo**: ambos os GGUFs incluem **draft tensors** do MTP; `nextn` em **Q3_K** (no Q3_K_M) e **Q4_K** (no Q4_K_M), com tensores de normalização em **F32**.
- **Execução**: `llama-cli -m... --lazy-mode on --jinja -st --reasoning off --spec-type none -c 1024`. O cartão explica: `--lazy-mode on` "requests on-demand n-gram lookup" e **alerta que tamanho em disco não é RAM medida**.
- **Sem visão**: "No vision projector is included".
## 2) O que funciona de verdade (e o que falhou)
**Funciona (declarado como testado):** apenas a **integridade estrutural** — 912 tensors contados e head BF16 byte-idêntico (mesmo cartão).
**Não testado / não verificado (literal, do cartão):**
- "Runtime inference and multilingual quality have **not been tested**" (vale para Q4_K_M **e** Q3_K_M).
- "draft acceptance, output parity and **speedup are unverified**" — ou seja, o MTP **não tem ganho medido**.
- O teste proposto (grego preservando "Athens" e `https://example.com`) é descrito como "a **manual** check, **not a NetProjects benchmark**".
- Não há nenhum relato de usuário, nenhum número de RAM/tok/s, nenhum comparativo de quant. Não posso afirmar o que "usuarios confirmam" — o material não traz isso.
## 3) O que o zylos deve copiar/combinar (e por quê)
- **Copiar o padrão "head sensível em BF16 + resto quantizado"**: é a única decisão de qualidade comprovada (byte-parity) do material. Para o zylos: lista explícita de camadas intocáveis (output head, normalizações F32 do `nextn`) e o restante em Q4/Q3.
- **Copiar o gate de release**: contagem de tensors + hash byte-a-byte contra o master. Isso é literalmente a espinha do "decompilador" que você quer: o zylos abre o GGUF, enumera os 912 tensors, compara com o master e **recusa publicar** se divergir. Verificação de artefato > confiança cega.
- **Copiar a ancoragem dupla** (commit do runtime + commit do checkpoint). Sem isso, cada build é inauditável.
- **Combinar MTP embutido + rascunho especulativo**: o cartão já empacota `nextn` Q4_K/Q3_K no mesmo arquivo — o zylos pode fazer o mesmo e, onde o cartão falhou, **medir** aceitação/paridade/speedup em tok/s. Esse é o ponto de diferenciação mais barato: todo mundo distribui MTP; quase ninguém valida.
- **Copiar a filosofia `--lazy-mode on` / n-gram on-demand** como *model* de paginação SSD+RAM (buscar pesos por demanda), mas **só depois de medir** o pico de RSS — exatamente porque o cartão avisa que disco ≠ RAM.
- **Copiar as flags de controle** (`--spec-type`, `--reasoning`): são ganchos naturais para o **roteador de decisão** escolher por requisição se liga MTP/reasoning.
- **Não há material** sobre decompilação de binários alheios; trate como pesquisa própria, não como caso real.## 4) Hype / o que não serve para o PC de vocês
- **Não dimensionar pelo cartão**: a própria fonte nega que o tamanho do arquivo seja requisito de RAM. Com 23,7 GB de RAM, qualquer plano precisa de medição própria, não de inferência a partir de `.gguf`.
- **Não herdar claims de velocidade**: "speedup ... unverified" — assumir ganho do MTP é hype.
- **Não esperar multimodal**: "No vision projector is included".
- **Não ler `-c 1024` como limite**: é o contexto do exemplo de linha de comando.
- **Falta de dado é o risco nº 1**: material sem tok/s, KLD, PPL nem RAM não sustenta "melhor que todas as existentes". Recomendo refazer a coleta buscando explicitamente benchmarks (llama-bench, ppl, aceleração MTP) — o cartão isolado não fornece isso.

— claude-sonnet-5-5 via GhostCLI · entrada 1626 / saída 3061 tokens
