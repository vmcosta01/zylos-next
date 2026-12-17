<!-- modelo: claude-fable-5.2 -->
## Aviso prévio (importante)

O material enviado (`decisao-roteador__github.json`, parte 4/10) **não é sobre decision routers, MoE, quantização ou speculative decoding**. É uma fatia da documentação oficial do **GitHub Marketplace for Developers** — caminhos de arquivo como `content/developers/github-marketplace/about-verified-creators.md`, `billing-customers.md`, `requirements-for-listing-an-app.md`, `security-best-practices-for-apps.md`, `pricing-plans-for-github-marketplace-apps.md`, `setting-pricing-plans-for-your-listing.md`.

Não há **nenhum** repositório de roteamento, nenhum post do r/LocalLLaMA, nenhum comentário de Hacker News, nenhum resumo de arXiv neste trecho. E não há **nenhum número medido** (tok/s, KLD, PPL, RAM, benchmark) em lugar algum. Abaixo respondo honestamente dentro dessa restrição; não vou fabricar números para preencher lacunas.## (1) Técnicas/ideias concretas no material — nenhuma aplicável

O que existe é só processo de publicação de app pago na GitHub Marketplace:- **Fluxo dirigido por eventos de webhook**: o app deve tratar o evento `marketplace_purchase`, lendo `effective_date` e o objeto `marketplace_purchase` para saber ciclo de cobrança e início do próximo ciclo (`billing-customers.md`; `handling-new-purchases-and-free-trials.md`).
- **Eventos de mudança de plano**: upgrades/downgrades/cancelamentos disparam `marketplace_purchase` e o app deve usar `effective_date` para decidir quando a mudança vale (`handling-plan-changes.md`).
- **Triais**: duração fixa de **14 dias**, notificação no **dia 11**, auto-enrollment se não cancelar, máximo **um trial por produto** (`pricing-plans-for-github-marketplace-apps.md`).
- **Limites de plano**: máx. **10 pricing plans** por listing; planos free, flat rate e per-unit (`setting-pricing-plans-for-your-listing.md`).
- **Mínimos para apps pagos**: **100 instalações** (GitHub App) ou **200 usuários** (OAuth App), domínio verificado e 2FA obrigatórios (`requirements-for-listing-an-app.md`).

Nada disso mede velocidade, qualidade de saída ou consumo de RAM.

## (2) O que "funciona na prática" segundo usuários

**Sem dados.** Não há depoimentos, benchmarks nem relatos de falha de nenhum usuário no material. Qualquer afirmação do tipo "X repo funciona a Y tok/s em Z GB" que eu escrevesse aqui seria invenção. Este lote (parte 4/10) é um erro de crawling.

## (3) O que o zylos deveria copiar/combinar

Do material, **nada sobre roteamento**. Só há duas transferências fracas e processuais:
1. **Máquina de estados dirigida por eventos, com data de vigência explícita.** O padrão do doc (`effective_date` separando "mudança solicitada" de "mudança em vigor", `handling-plan-changes.md`) é análogo útil a um roteador: nunca trocar de caminho *no meio* de uma geração; marcar a decisão e aplicá-la no próximo limite de turno/bloco. É o que evita a interupção/travamento que você quer evitar com SSD+RAM+GPU.
2. **Menor privilégio e tokens separados por subsistema** (`security-best-practices-for-apps.md`): se o "decompilador" reescreve arquivos do modelo e analisa binários, ele precisa de escopo próprio, separado do processo que serve inferência. É higiene de engenharia, não técnica de roteamento.**O que falta pedir ao crawl** (as partes 1–3 e 5–10, ou re-query): repos de roteamento de MoE e de expert selection; drafts/speculative decoding com modelo pequeno; quantização de MoE com offload híbrido; ferramentas de inspeção de safetensors/GGUF; decompiladores (Ghidra, radare2/rizin, Binary Ninja). Só com essas fontes dá para extrair números e comparação real entre métodos.

## (4) Hype / não serve para o nosso PC

- **Toda a documentação do GitHub Marketplace**: irrelevante para inferência local. Serve apenas se um dia você quiser *vender* o zylos como app no Marketplace — e mesmo então exige verificação de organização, 2FA, billing via GitHub (`requirements-for-listing-an-app.md`).
- **Metas de 14 dias / 10 planos / badge de verificado**: puro negócio, sem relação com 4-bit em 6 GB de VRAM.
- **Cuidado de método**: com um corpus assim, o risco real é o pipeline de coleta gerar um relatório convincente com números falsos. Sugiro marcar no crawler a origem (URL + título) e descartar trechos cujo path não bata com o tema.

Se você me mandar as outras partes do lote, eu refaço os quatro tópicos com números e fontes reais.

— claude-fable-5.2 via GhostCLI · entrada 10106 / saída 1839 tokens
