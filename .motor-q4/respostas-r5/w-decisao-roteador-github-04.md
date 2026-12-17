<!-- modelo: claude-sonnet-5-5 -->
## Aviso de triagem (leia primeiro)
O material desta parte (parte 5 de 10) **não contém nada sobre roteamento de decisao, rascunho especulativo, MoE, quantização ou inferência local**. Todo o trecho entre os offsets `[180000..225000]` do `decisao-roteador__github.json` é documentação de produto da própria GitHub:

- `content/developers/github-marketplace/submitting-your-listing-for-publication.md`
- `content/developers/github-marketplace/testing-your-app.md`
- `content/developers/github-marketplace/webhook-events-for-the-github-marketplace-api.md`
- uma família inteira de `content/discussions/...` (about-discussions, managing-categories, managing-discussions-in-your-repository, grant-higher-permissions-to-top-contributors, etc.)
Ou seja: **Marketplace (planos de preço) e Discussions (fóruns de repositório)**. Não há nenhum repositório de LLM, nenhum post do r/LocalLLaMA, nenhum comentário do Hacker News e nenhum resumo de arXiv neste slice. Como a instrução é "não inventar números" e "usar só o material", **não posso produzir métricas de velocidade, KLD, PPL, benchmark ou RAM**, porque nenhuma existe aqui. Segue, ainda assim, o mapeamento honesto dos quatro tópicos.

## (1) Técnicas/ideias concretas que aparecem, com números

Nenhuma técnica de decisão-roteador aparece. Os únicos números do material são burocráticos e sem relação com inferência:

- "You can publish up to 10 pricing plans" (`submitting-your-listing-for-publication.md`)
- "You can write up to four bullets" (`submitting-your-listing-for-publication.md`)
- "The most helpful contributors for the past 30 days are highlighted" (`granting-higher-permissions-to-top-contributors.md`)
- "three types of pricing plan: free, flat-rate, and per-unit" (idem)

**Zero** números sobre tok/s, KLD, PPL, RAM ou qualidade. Não há base para afirmação quantitativa.

## (2) O que funciona na prática / o que falhouSó há "funciona/falha" no sentido de listagem de app:

- **Funciona**: listar com plano free e "Publish without verification" (`submitting-your-listing-for-publication.md`).
- **Falha/bloqueio**: o botão "Publish without verification" fica desabilitado se você já publicou qualquer plano pago (idem).
- **Falha/bloqueio**: app de conta de usuário não pode ser vendido; precisa ser transferido para organização verificada (idem).
- **Limitação irreversível**: "once you publish a pricing plan … you can't make changes to the plan" — tem que remover e criar outro (idem).
Nada disso diz respeito a MoE, offload SSD+RAM+GPU ou especulação.

## (3) O que o zylos deveria COPIAR/combinar

Não há nada técnica-mente copiável aqui. O único padrão **análogo** (e só analogia, não evidência) que o material oferece é o ciclo *draft → published → imutável-requer-remover* descrito em `testing-your-app.md` e `submitting-your-listing-for-publication.md`: testes em estado draft que "não criam transações reais", e produção que não pode ser alterada no lugar. Trasladado por metáfora para o zylos, isso sugere disciplina de configuração — um modo de teste isolado antes de "publicar" um roteador/draft —, mas **não** é um resultado medido e não deve entrar como justificativa de desempenho.

O que é acionável de verdade: **refazer a busca**. Este slice pegou o corpus errado (docs do GitHub em vez de issues/READMEs de projetos de inferência). Vale reexecutar a coleta com termos como `router`, `mixture-of-experts routing`, `speculative decoding`, `draft model`, `llama.cpp offload`, `KLD`, `acceptance length`, e pedir as partes 1–4 e 6–10 do mesmo JSON, que podem conter o material certo.## (4) O que é hype ou não serve para o nosso PC

- **Não serve integralmente**: todo o conteúdo deste slice. Marketplace e Discussions não têm relação com i5-13420H, 23,7 GB DDR5, NVMe ou RTX 3050 6 GB.
- **Não há hype a desmontar aqui**, porque não há promessa de desempenho — há só documentação de billing e de fórum.
- Qualquer número que eu citasse como "ganho de velocidade do roteador" viria de inventação, e você pediu explicitamente para isso não acontecer.

**Conclusão**: esta parte é um falso positivo da coleta (a palavra "router/discussions" casa com a documentação do GitHub, não com inferência). Descarte-a e me mande as outras partes — a partir delas eu entrego as quatro seções com números e fontes reais.

— claude-sonnet-5-5 via GhostCLI · entrada 10057 / saída 1795 tokens
