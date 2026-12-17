<!-- modelo: claude-opus-5-5 -->
## Aviso inicial (importante)

O trecho que você colou (`decisao-roteador__github.json`, parte 3 de 10) **não contém nada sobre roteamento de decisão, MoE, rascunho especulativo, quantização ou inferência local**. O conteúdo é diff do repositório `github/docs`: workflows de GitHub Actions (`.github/workflows/repo-sync.yml`, `sync-algolia-search-indices.yml`, `yml-lint.yml`), troca de `rtCamp/action-slack-notify` por `someimportantcompany/github-actions-slack-message`, e dezenas de imagens PNG de documentação de Actions/Marketplace (`assets/images/help/classroom/...`, `.../pull_requests/...`). Não há um único número de tok/s, KLD, PPL, RAM ou benchmark de LLM no material. Qualquer coisa que eu dissesse sobre "o que os roteadores medem" viria de mim, não da fonte — então não vou fazer isso.

## 1) Técnicas/ideias concretas com números medidos

- **Nenhuma.** Não há papers do arXiv, nem posts do r/LocalLLaMA, nem repositórios de inferência no trecho. Os únicos números presentes são: cron `*/15 * * * *` (repo-sync a cada 15 min), limiar de 30 minutos para marcar PR como "stalled" (`minutesOpen > 30`), e o tamanho em KB dos PNGs de doc. Nada disso é mensuração de modelo (fonte: `decisao-roteador__github.json`).- O mais próximo de "arquitetura de decisão" é o `fkirc/skip-duplicate-actions` com `cancel_others: 'false'` e filtro de paths `["**/*.yml", "**/*.yaml", "package*.json"]` — isso é *skip* de CI, não roteamento de experts.

## 2) O que funciona de verdade na prática (e o que falhou)

- Não há relato de usuário sobre LLMs. O único sinal operacional é de manutenção do próprio repo do GitHub: o primeiro job do `repo-sync.yml` está congelado de propósito (`echo 'The repo is currently frozen! Exiting this workflow.' ; exit 1`) e o job `repo-sync-stalls` falha se um PR de sync ficar aberto por mais de 30 min (fonte: `decisao-roteador__github.json`). Isso diz respeito a CI do GitHub, não ao seu PC.

## 3) O que o zylos deveria copiar/combinar

Sendo honesto: **a partir deste material, nada**. Não há base para recomendar um roteador, política de especulative decoding ou estratégia offload SSD+RAM+VRAM com números "comprovados". O que dá para extrair é uma **analogia fraca, claramente marcada como analogia** (não como evidência): o padrão do job `repo-sync-stalls` — scheduler a cada 15 min, limiar fixo, falha explícita + alerta no Slack — é o esqueleto de um *watchdog* de latência/VRAM/RAM para o zylos (medir, comparar com limiar, abortar e logar em vez de travar). Isso é engenharia de observabilidade emprestada, não técnica de MoE.

O que resolve seu problema é o material certo: parts com repos de inferência (llama.cpp/KTransforms/ggml-type MoE offload), threads do r/LocalLLaMA sobre offload de MoE, e arXiv sobre expert routing / speculative decoding. **Me manda essas partes que eu refaço a análise com citação e número real.**

## 4) Hype / não serve para o nosso PC

- **Não serve, integralmente:** todo o conteúdo de `decisao-roteador__github.json`. Documentação de GitHub Actions, Marketplace ("verified apps" vs "unverified", badges verde/cinza), retention de artifacts e super-linter não tem relação com rodar 56,8 B em 6 GB de VRAM.
- **Cuidado com o processo de coleta:** a "parte 3 de 10" veio truncada/irrelevante, o que sugere erro de indexação do scraper. Se outras partes tiverem o mesmo defeito, o risco é você decidir arquitetura de roteador com base em lixo — o que no seu caso seria pior que hype: seria custo de implementação sem ganho medido.
- **Regra prática para o zylos:** só copie ideia de repo que traga medição reproduzível no seu hardware-alvo (tokens/s com 6 GB de VRAM, pico de RAM, PPL/KLD de saída). Material sem número, como este, entra na categoria "descartar".

**Resumo em uma linha:** este lote não sustenta nenhuma decisão sua; peça as partes corretas antes de projetar o roteador, o rascunho especulativo ou o "decompilador".

— claude-opus-5-5 via GhostCLI · entrada 11812 / saída 1768 tokens
