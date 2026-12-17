<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas/ideias concretas do material (com números)

**Nenhuma.** O trecho `decisao__github.json` [135000..180000] não contém nada sobre roteamento, MoE, quantização, rascunho especulativo ou inferência local. O conteúdo é, na íntegra, **documentação do GitHub Marketplace** (`content/developers/github-marketplace/*`): pricing plans, requisitos de listing, webhooks da API de compras, security best practices e "About discussions". Não há nenhum número de velocidade, KLD, PPL, benchmark, RAM ou VRAM. Não vou fabricar.
Também não há, neste bloco, posts de r/LocalLLaMA, threads do Hacker News nem resumos de arXiv — apesar de o enunciado prometer essas fontes.

## 2) O que funciona na prática segundo usuários

Sem material de usuários. O que está no arquivo são **regras da plataforma**, não relatos de uso:

- Apps que usam GitHub logos, exigem mínimo de 100 instalações (GitHub App) ou 200 usuários (OAuth App), e devem "integrate with the platform in some way beyond authentication" (*Requirements for listing an app*).
- Trial é fixo em 14 dias, com aviso no dia 11 (*Types of pricing plans*).
- Um app publicado **não pode ter o plano alterado** — é preciso remover e criar novo; clientes permanecem no plano antigo até cancelar (*Changing a listing's pricing plan*).
- Há arquivos que aparecem como **deletados no diff** (`requirements-for-listing-an-app.md`, `security-review-process-for-submitted-apps.md`, `submitting-your-listing-for-review.md`, `testing-your-apps.md`), o que indica que o scraper capturou diffs de commits, não páginas coerentes. Ou seja: é ruído de coleta.

## 3) O que o zylos poderia copiar — **por analogia, sem evidência do material**

Isto é inferência de engenharia minha, **não** dado da fonte, e não contém números. Serve apenas como lista de padrões a testar:

- **Modo "draft listing" → dry-run do roteador.** A doc descreve testar cada fluxo de cobrança numa listing em draft, "sem transações reais" (*Testing your app*). Análogo: rodar o roteador de decisão em modo sombra, registrando escolhas sem afetar a geração, antes de ativar.
- **Webhook de mudança de plano → reconfiguração em runtime.** O evento `purchase event` notifica compra/cancelamento/troca (*Webhook events*). Análogo: o roteador emitting eventos quando muda de expert/backend, em vez de exigir restart.
- **Princípio de menor privilégio + tokens separados por implementação** (*Security best practices*). Aplicável direto ao "decompilador": processo isolado, sem compartilhar memória/artefatos com o runtime do modelo.
- **Logs com timestamping consistente e retenção (30 dias / 1 ano de arquivo)** — mesma fonte. Útil para telemetria do roteador e do rascunho especulativo.

## 4) O que é hype / o que não serve para o PC
- **Não serve, todo ele:** pricing plans, verificações de listing, domínio verificado + 2FA de organização, SANS Data Breach Response Policy, "Discussions". Nada disso tem relação com i5-13420H, 23,7 GB DDR5 ou RTX 3050 Laptop 6 GB.- **Hype a tratar com ceticismo:** qualquer coisa que prometa "melhor que todas as existentes" sem números. Como este lote não traz um único dado, ele não pode sustentar essa claim.

## Recomendação prática

Este lote (parte 4 de 12) é **coleta defeituosa**. Sugiro: (a) re-rodar o scraper filtrando por termos como `moe`, `router`, `speculative`, `gguf`, `kld`, `tokens/s`, `expert`; (b) descartar `content/developers/github-marketplace/*` da base; (c) priorizar repositórios com benchmark table reproduzível. Se você me passar o lote correto, eu faço as seções 1–4 com números citados por fonte.

— claude-fable-5.2 via GhostCLI · entrada 10025 / saída 1577 tokens
