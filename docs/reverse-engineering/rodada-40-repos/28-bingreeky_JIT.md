## bingreeky/JIT (ababa06, Python, licença própria)
**O que é:** Meta-agente de pesquisa que escreve um harness de agente sob medida para cada tarefa (em vez de um harness fixo); o código gerado envolve qualquer LLM.
**Como funciona:**
- `scripts/kernel/protocols.py`: 4 interfaces fixas (memória, planejamento, ação, política de ferramentas); `harness_factory/harnesses/*/` tem 11 desenhos.
- `scripts/kernel/loader.py` + `jit/meta_agent.py`: instala e recarrega o harness gerado (5 arquivos) por tarefa, com laço de reparo.
- `scripts/kernel/runtime.py` (`BudgetedModel`): orçamento rígido de chamadas que o harness gerado não consegue engolir (`ModelCallBudgetExceeded`).
**Ideias novas para o zylos:**
- Gerar e testar variações de harness por tipo de tarefa, escolhendo a melhor com juiz cego — estende 36.1/F33.
- Orçamento de chamadas que nenhum código gerado consegue contornar — estende 36.5/33.8.
**Veredito:** garimpar (pesquisa; útil para o laço de evolução).
