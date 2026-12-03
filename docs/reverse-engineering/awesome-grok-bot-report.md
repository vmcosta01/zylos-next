# awesome-grok-bot: relatório factual

> Alvo: `github.com/Anil-matcha/awesome-grok-bot`, commit `a426143`.
> Base: clone local somente-leitura (`.../scratchpad/repos/Anil-matcha__awesome-grok-bot`). Abaixo, `R` = `README.md` desse clone, e `R:N` = linha N.
> Data da análise: 2026-11-29. Nada do repositório foi executado. Nenhum link listado foi visitado.

## 1. Identificação

| campo | valor | fonte |
|---|---|---|
| Repo | Anil-matcha/awesome-grok-bot | origem do clone |
| Commit | `a426143`, "Update renamed Muse repository link", 2026-09-20 +0530, autor Anil-matcha | `git log` |
| Histórico | clone **shallow** (`git rev-parse --is-shallow-repository` = true). Nº total de commits, autores e data do primeiro commit: [NÃO-VERIFICADO] | `.git/shallow` |
| Arquivos versionados | **1**: `README.md` | `git ls-files` |
| Tamanho | 135.070 bytes, cerca de 1.148 linhas, CRLF, sem BOM | `wc -c`, leitura |
| Linguagem | Markdown (inglês). Não há código-fonte em linguagem de programação | `git ls-files` |
| Licença | o README declara "MIT" na seção `## License` (R:1146-1148). Não há arquivo `LICENSE` | `git ls-files` |
| Stars, forks, atividade no GitHub | [NÃO-VERIFICADO] (não consultado) | — |

## 2. Propósito e público

- O próprio repo se descreve como "A curated list of ready-to-use Grok bot templates — full prompts, integrations, and original creators" (R:3). O uso previsto é "Copy a prompt, drop it into Grok, and adapt it" (R:3).
- **É uma lista "awesome" de prompts, não um software.** Não há nada para compilar, instalar ou executar.
- O público inferido pelo texto são usuários do recurso de bots do Grok que querem automatizar fluxos em produtividade, vendas, marketing, operações, customer success e vida pessoal (R:11-18). A hipótese de que "Grok bot" seja um produto específico da xAI com chats, skills e conectores vem só do texto dos prompts: [NÃO-VERIFICADO].

## 3. Arquitetura e estrutura do conteúdo

Não há arquitetura de software. O documento se organiza assim:

| seção | linhas | conteúdo |
|---|---|---|
| Título + tagline | R:1-3 | descrição |
| Related Projects | R:5-9 | 3 repos do mesmo autor: `awesome-meta-muse-agent`, `open-grok-bot`, `awesome-jev-by-typesafe` |
| Contents | R:11-18 | índice com contagens |
| Productivity | R:20-262 | 40 itens |
| Sales | R:263-421 | 26 itens |
| Marketing | R:422-656 | 38 itens |
| Ops | R:657-827 | 28 itens |
| Success | R:828-902 | 12 itens |
| Personal | R:903-1141 | 38 itens |
| Contributing | R:1142-1144 | regra de formato |
| License | R:1146-1148 | "MIT" |

**Formato de cada item** (descrito em R:1144 e conferido em R:22-26):
1. cabeçalho `### Nome`;
2. linha `**Integrations:** A, B · **Creator:** [@handle](https://x.com/handle)`;
3. o prompt completo em blockquote `> ...`.

Contagens conferidas: 182 cabeçalhos `### ` e 182 linhas `**Integrations:**`, o que bate com a soma do índice (40+26+38+28+12+38 = 182). A ordem dentro de cada categoria é alfabética (R:1144, confirmado por amostragem).

## 4. Itens catalogados

**Totais:** 182 templates de bot, 125 nomes de integração distintos e 43 perfis x.com distintos como "Creator". Segundo a lente de repo, um único creator responde por 57 das 182 entradas; esse número foi contado por ela e eu não recontei.

**Integrações mais citadas** (número de entradas):

| integração | entradas |
|---|---|
| Slack | 40 |
| Gmail | 39 |
| Notion | 20 |
| Google Calendar | 20 |
| GitHub | 18 |
| Salesforce | 13 |
| X | 11 |
| Grok | 11 |
| Google Drive | 11 |
| YouTube | 9 |
| Granola | 9 |
| LinkedIn | 7 |
| Google Docs | 7 |
| Gong | 7 |
| Linear | 4 |
| Google Slides | 4 |

Também aparecem Zendesk, Figma, QuickBooks, Xero, PostHog, Google Ads, Amazon, Cursor Cloud Agents, Claude, arXiv e Yahoo Finance, entre outras.

**Amostra de itens** (primeiros de cada categoria, em ordem alfabética):

| categoria | itens |
|---|---|
| Productivity | Agent Team Advisor, Agent Work Logger, Automation Scout, Blip Chief of Staff, Bot Advisor, Bot Team Chief of Staff |
| Sales | Account Media Rundown, Account Tiering, Brand Deck Keeper, Call Coach |
| Marketing | Account Growth Coach, Ad Pacing Digest, Ad Test Backlog, AEO Content Autopilot |
| Ops | AccountingBot, Applicant Screener, Bookkeeping Auditor, Bot Conflict Resolver |
| Success | Account Expert, Churn Early Warning, Docs Self-Serve Assistant, Enablement Pack Builder |
| Personal | Appointment Slot Watcher, Biblical Accuracy Study Bot, Campsite Watcher, Charge Disputer |

**Padrão textual dos prompts.** A contagem é por linhas que contêm o termo, sem distinguir maiúsculas:

| termo | linhas |
|---|---|
| "Set up a new bot" | 180 |
| "save it" / "save the bot" | 175 |
| "approv" | 68 |
| "draft" | 58 |
| "schedule" | 40 |
| "dedicated chat" | 43 |
| "daily" / "every morning" / "each morning" | 22 |

A estrutura recorrente é esta: criar o bot, guiar a conexão das integrações, fazer perguntas de configuração, rodar uma primeira vez com o usuário acompanhando, salvar. Ações externas costumam ficar condicionadas a aprovação ou ser entregues como rascunho (exemplo: R:24).

## 5. Modelo de extensão, integrações e APIs expostas

- **APIs expostas: não se aplica.** O repo não tem código, servidor nem biblioteca.
- **Extensão:** por Pull Request, adicionando um item no formato padrão, na categoria correta e em ordem alfabética (R:1142-1144).
- **Integrações:** são só nomes citados no texto dos prompts. O repo não implementa nenhum conector. Alguns prompts apontam para recursos externos que o agente deve consumir:
  - **R:602**: manda o agente rodar `npx skills add thegesturs/delulu --skill manage-social-publishing --global --yes`, ler `https://solulu.delulu.social/auth.md` e preferir o MCP remoto `https://solulu.delulu.social/mcp`.
  - **R:1001**: manda seguir `github.com/galleonlabs/hypergrok-trading-desk/blob/main/SETUP.md` "from top to bottom": clonar o repo, criar 7 bots especialistas, instalar 16 skills e usar um grupo "Trading Floor". Envolve trading.
  - **R:888**: bot de suporte que conecta Ferndesk, GitHub, Axiom, Infisical e "my VPS".

## 6. Estado, persistência e memória

Não se aplica ao repo, que não tem runtime. No texto dos prompts:
- "save it" / "save the bot" aparece em 175 linhas, o que indica que a persistência do bot fica a cargo da plataforma Grok: [NÃO-VERIFICADO].
- "remember" / "memory" aparece em só 5 linhas.

## 7. Segurança, isolamento e supply-chain

O resultado abaixo vem da lente REPO_ANALYSIS_PROTOCOL (agente-avaliador-repo). Os pontos principais foram reconferidos por mim por grep.

**O que não foi encontrado:**
- código executável, scripts, CI (`.github/` ausente), lockfiles, binários ou `.env*` (`git ls-files` mostra só `README.md`);
- autor ou alvo no `threat-db.yaml` (busca por `anil|matcha|grok|awesome|delulu|galleon`, segundo a lente);
- `curl`, `wget`, `pip install`, `npm i`, `iex` ou `powershell`;
- encurtadores de URL;
- parâmetros de tracking ou afiliado (`utm_`, `ref=`, `?via=`);
- frases clássicas de injeção ("ignore instructions" etc.);
- comentários HTML;
- padrões de segredo (`sk-`, `ghp_`, `AKIA`).

As 6 linhas que mencionam token, secret ou password são instruções do tipo "nunca peça ou manipule senhas", sem nenhum valor real (segundo a lente).

**Scanners:**

| scanner | resultado |
|---|---|
| `oss-forensics.mjs` | LIMPO, score 0 |
| `skillspector.mjs` | ATENÇÃO, score 10, só por cobertura (`.git/` pulado). Vetores taint, tool, memory e supply todos `false`. OSV não consultado |

**Domínios nas URLs** (segundo a lente): x.com (182), github.com (4), docs.delulu.social (4), solulu.delulu.social (2).

**Vetor real de supply-chain.** O artefato existe para ser colado num agente com acesso a contas, então o risco está nas instruções:
- R:602 faz o agente instalar uma skill de terceiro de forma global e não interativa (`--global --yes`) e consumir instruções vivas de um domínio externo, inclusive um MCP remoto.
- R:1001 delega a execução a um `SETUP.md` externo e envolve carteira e trading. Segundo a lente, o prompt prevê testnet antes de mainnet e aprovação por ticket.
- Os repos e domínios `thegesturs/delulu`, `galleonlabs/hypergrok-trading-desk` e `*.delulu.social` não foram triados: [NÃO-VERIFICADO].

**Outros pontos:**
- Vários prompts dão autonomia sobre e-mail, cobranças e compras (por exemplo "Charge Disputer" e "Subscription Pruner"). Em geral vêm com "show me before" ou aprovação (segundo a lente).
- Unicode oculto (zero-width ou bidi): [NÃO-VERIFICADO], porque o `grep -P` falhou por causa do locale.
- Isolamento: não se aplica, não há runtime.

**Veredito da lente:** SKIP para instalação, porque não há nada a instalar. Garimpo marginal: o padrão "primeira execução supervisionada + rascunho/aprovação antes de ação externa". Não foi classificado como ameaça.

## 8. Observabilidade, testes, CI e maturidade

- Observabilidade e testes: não se aplicam, porque não há código.
- CI: não existe `.github/` nem outro arquivo de pipeline (`git ls-files`).
- Maturidade: a estrutura é consistente (182/182 itens no formato e índice batendo com as contagens). Volume de manutenção e atividade: [NÃO-VERIFICADO], por causa do clone shallow.

## 9. Limitações e lacunas observadas

1. Não há software. Tudo o que vale "implementar" a partir daqui são padrões de prompt e fluxo, não código reaproveitável.
2. A licença existe só como a palavra "MIT" no README, sem arquivo `LICENSE` nem detentor de copyright. Os prompts são atribuídos a terceiros (creators x.com), e a situação de licença de cada prompt é [NÃO-VERIFICADO].
3. A dependência de plataforma é implícita: os prompts pressupõem recursos do Grok (bots, "dedicated chat", skills, conectores) que o repo não documenta. [NÃO-VERIFICADO].
4. A autoria é concentrada: segundo a lente, um creator tem cerca de 31% das entradas. A seção Related Projects promove repos do próprio autor (R:5-9).
5. Há prompts com instruções de instalação ou execução dirigidas a recursos externos não auditados (R:602, R:1001). Esse é o principal ponto de risco para quem copiar.
6. O texto não tem versionamento por item, data, nem indicação de que algum prompt foi testado.

## 10. Lentes executadas e skips

| lente | status | justificativa |
|---|---|---|
| REPO_ANALYSIS_PROTOCOL (agente-avaliador-repo) | **EXECUTADA** | leitura do clone, threat-db, `oss-forensics`, `skillspector`, grep de padrões de risco, `git log`. Pontos-chave reconferidos pelo coordenador (contagens, R:602, R:888, R:1001, shallow, licença) |
| REA (reverse-engineer-anything) | **SKIP** | não há binário, pacote nem runtime. O repo é um único arquivo Markdown |
| mimic | **SKIP** | não há API viva nem tráfego a capturar, e a instrução proibia visitar os links |

O relatório foi feito pelo coordenador da tríade, que também é o gerador deste texto. Pela regra juiz≠gerador, ele não passou por auditoria isolada.
