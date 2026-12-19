<!-- modelo: claude-sonnet-5-5 -->
# Análise do material (fusao-modelos / HN, parte 1 de 1)

**Aviso honesto antes de tudo:** este lote **não contém nenhum número técnico** — zero KLD, zero PPL, zero tokens/s, zero GB de RAM. As únicas cifras presentes são pontos do HN e um número dentro de um título de Show HN. Isso condiciona todo o resto.## (1) Técnicas/ideias que aparecem

- **Busca evolutiva de receitas de fusão** — *Evolutionary Optimization of Model Merging Recipes* (arXiv 2403.13187; blog sakana.ai/evolutionary-model-merge; repo oficial github.com/SakanaAI/evolutionary-model-merge). O paper aparece em 3 entradas do lote, o que indica que é a referência central do tema. Ideia: automatizar a *escolha* de como fundir modelos (pesos, pesos relativos, camada a camada) procurando no espaço de receitas, com um algoritmo evolutivo guiado por métrica de fitness. **Nenhum número medido no material.**
- **Fusão guiada por diagnóstico** — *Darwin: Diagnostic-Guided Evolutionary Model Merging* (huggingface.co/blog/FINAL-Bench/darwin-v6, 2026-04-08, 1 ponto). Evolução + uma bateria diagnóstica que decide o que preservar. Sem métricas no lote.
- **Tutorial prático de fusão evolutiva** — blog.arcee.ai, *Evolutionary Model Merging* (2024-04-23, 2 pontos). Material introdutório, "how to get started".
- **Model soups** — vevesta.substack.com (2025-02-04, 1 ponto): média de pesos de modelos derivados do mesmo base para aumentar acurácia. É o "primo barato" da fusão, sem busca.
- **Benchmarks simples e transparentes** — *Against Tricky Questions for LLMs* (HN 2024-11-20, 2 pontos, URL null): defende avaliação simples/transparente em vez de perguntas pegadinha.
- **Redução de desperdício de tokens** — *Show HN: Fixing AI's Core Flaws* (2026-02-17, 1 ponto, URL null): o título afirma "40–70%". **É só o título, sem dado, sem URL, sem validação.**- **AMP** — github.com/akshayaggarwal99/amp (2025-12-14, 5 pontos): servidor de memória para agentes (MCP, SQLite, D3.js). É scaffolding, não fusão.
- **Trellis** (Launch HN, YC W24, 2024-08-13, 234 pontos): o único sinal comunitário forte do lote, mas é workflow sobre dados não estruturados — fora do tema.

## (2) O que funciona de verdade (e o que falhou)

Não há como responder: o lote **não traz nenhum comentário de usuário**, nem thread do r/LocalLLaMA, nem comentários do HN. O que dá para dizer é sobre *sinal*:

- O cluster Sakana (arXiv + repo + blog) é coerente e triplicado → é a aposta mais "real" do lote. O tutorial da arcee.ai e o Darwin mostram que a receita foi absorvida por terceiros (sinal de adoção, não de qualidade).- Tudo com 1–2 pontos e `url: null` é ruído: sem URL não há nada para verificar.
- **Falhou/não existe:** qualquer afirmação de ganho numérico. E o "40–70% de tokens" é exatamente o padrão de Show HN sem lastro (1 ponto, sem link).

## (3) O que o zylos deve copiar/combinar

1. **Copiar Sakana + Darwin como esqueleto do roteador.** O loop evolutivo com função de fitness é *idêntico* ao problema do roteador: em vez de fundir modelos, fundir **políticas de execução** (nível de quantização, quantos experts ativos, rascunho especulativo ligado/desligado, camada no SSD vs RAM vs VRAM). Fitness = qualidade no mini-suite × latência × pico de RAM. É o único item do lote que se encaixa de verdade no seu objetivo.2. **Copiar a tese de *Against Tricky Questions* para a sua meta "melhor que todas".** Defina um suite pequeno, transparente e público (200–500 itens, seu domínio: MoE + decompilação) e meça KLD/PPL/tok-s ali. Sem isso, "melhor que todas" é indemonstrável.
3. **Model soups como linha de base obrigatória.** Média de pesos é quase grátis e serve de controle: se a busca evolutiva não bater a soup, a busca não valeu. **Cuidado:** o material não fala de MoE; média de experts de arquiteturas MoE diferentes não é tratada em nenhuma fonte deste lote — teste em modelo denso pequeno antes de tentar no A3B.
4. **AMP/SQLite para o decompilador.** Guardar grafo de funções, offsets e saídas intermediárias em SQLite (fora da RAM) em vez de contexto. Barato e alinhado com o que o AMP faz.

## (4) Hype / não serve para o i5-13420H + RTX 3050 6 GB
- Contatos 1B+, ensaios clínicos, job descriptions, "blueprint para máquinas pensarem" — fora do tema, descarte.
- Trellis — SaaS/workflow, não aplicável a inferência local.
- "Protocolo −40–70% de tokens" — hype não verificado; não planeje nada sobre ele.- **Risco de plano (não é número do material, é raciocínio nosso):** busca evolutiva exige dezenas de candidatas × dezenas de avaliações. Com 6 GB de VRAM e 23,7 GB de RAM, isso é offline e lento. O lote não mede custo nenhum — então trate como risco a estimar por benchmark próprio antes de comprometer arquitetura.

— claude-sonnet-5-5 via GhostCLI · entrada 1360 / saída 3379 tokens
