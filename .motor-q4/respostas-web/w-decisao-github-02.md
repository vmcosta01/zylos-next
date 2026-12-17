<!-- modelo: claude-opus-5-5 -->
## 0) Aviso importante sobre este lote

O trecho fornecido (`decisao__github.json`, fatia 90000..135000) **não contém nada sobre roteamento/decisão**. É um diff de documentação do próprio GitHub: `content/actions/*` e `content/developers/github-marketplace/*`. Não há uma única menção a MoE, quantização, offload, especulação, KLD, PPL, tokens/s ou RAM. Logo, **não existe número medido nesta fatia para citar** — e não vou fabricar.

---

## 1) Técnicas/ideias que realmente aparecem (com fonte)Só ideias *estruturais* de engenharia, nenhuma relating a LLM:

- **Grafo de execução visual em tempo real** (`content/actions/managing-workflow-runs/using-the-visualization-graph.md`, arquivo novo de 23 linhas): "Each job... An icon to the left of the job name indicates the status... Lines between jobs indicate dependencies", clicável para ver o log.
- **Cancelamento cooperativo** (`.../canceling-a-workflow.md`): botão "Cancel workflow" no topo direito, com lista de passos.- **Logs pesquisáveis + download em arquivo** (`.../using-workflow-run-logs.md`): busca por query, expandir step, "Download log archive".
- **Artefatos com retenção configurável** (`.../storing-workflow-data-as-artifacts.md`, `.../removing-workflow-artifacts.md`): upload por `path:`, período de retenção customizado.- **Re-execução de jobs** (`.../re-running-a-workflow.md`) e **tempo de execução/tempo facturável** (`.../viewing-job-execution-time.md`).
- **Versionamento de feature-gate** (`enterprise-server: '>=3.1'`, `free-pro-team: '*'`, `visualization-beta`, `github-hosted-runners`): recurso ligado a condição de habilitação.

**Números medidos: zero.** Nenhum t/s, KLD, PPL, benchmark ou RAM no material.

## 2) O que funciona/fracassou na prática, segundo usuários

- **Nada.** Não há r/LocalLLaMA, nem comentários, nem HN nesta fatia. O que falhou aqui foi a **coleta**: o filtro pegou a árvore `content/actions` + `content/developers/github-marketplace` do repositório `github/docs` em vez de um repo de inferência. O resultado é ruído para o nosso caso.

## 3) O que o zylos deveria copiar (analogias, sem números)
Como único insumo é este lote, vale extrair *padrões de sistema* — explicitamente como analogia, não como dado:

1. **Grafo de dependências observável** (fonte: `using-the-visualization-graph.md`) → no zylos, um grafo ao vivo dos **experts do MoE ativos** por camada/token e de quem está em VRAM vs RAM vs NVMe, clicável para ver o log daquele expert. Isso é exatamente o que faltava para "não travar" de forma debugável: você vê qual nó causou o page-in.
2. **Cancelamento + re-execução** (`canceling-a-workflow.md`, `re-running-a-workflow.md`) → abortar uma geração no meio do prefill/decode sem matar o processo, e **re-executar só o passo** (não o job inteiro). Essencial quando o roteador muda de plano no meio do stream.
3. **Logs pesquisáveis e exportáveis** (`using-workflow-run-logs.md`) → telemetria do roteador: por que o token foi para o expert X, com query e "download do arquivo". É o que te dá evidência para dizer que superas os outros quants.
4. **Artefatos com retenção** (`storing-workflow-data-as-artifacts.md`) → persistir KV/prefixos e rascunhos especulativos como "artefatos" com política de retenção, reaproveitáveis entre rodadas.
5. **Feature-gate por capability** (`enterprise-server: '>=3.1'`) → habilitar especulação, decompilador e offload agressivo só quando houver VRAM/SSD suficiente; caso contrário, degradação graciosa.
6. **Verificação de listing/assinatura** (`github-marketplace/about-verified-creators.md`, `security-best-practices-for-apps.md`) → hash/assinatura do arquivo de modelo "aberto e reescrito", para o caminho de re-empacotamento não corromper silenciosamente.

## 4) Hype / o que não serve para o i5-13420H + RTX 3050 6 GB

- **Todo o bloco de Marketplace é inútil para o projeto**: pricing plans, `marketplace_purchase` webhook, `effective_date`, verificação de criador, onboarding financeiro, badges verde/cinza (`github-marketplace/billing-customers.md`, `pricing-plans-for-github-marketplace-apps.md`, `about-verified-creators.md`). Zero relação com decisão, roteamento ou offload.
- **Risco de "hype" interno**: nada neste material sustenta a afirmação de "melhor que todas as versões existentes". Qualquer claim desse tipo só pode vir de KLD/PPL/tokens-s medidos por você mesmo, e este lote não os fornece.
- **Cuidado de processo**: se as partes 12 estiverem neste padrão, seu filtro está capturando diffs de docs, não conteúdo técnico. Recomendo refiltrar por termos como `expert`, `offload`, `GGUF`, `speculative`, `KLD`, `bitsandbytes`/`llama.cpp`, antes de decidir arquitetura.

**Conclusão:** com o material fornecido, a resposta honesta é que a parte 3 não contribui evidência sobre decisão. Copie apenas os padrões operacionais (grafo observável, cancelamento, logs, artefatos, feature-gates) e traga os números de outro lote.

— claude-opus-5-5 via GhostCLI · entrada 10874 / saída 2078 tokens
