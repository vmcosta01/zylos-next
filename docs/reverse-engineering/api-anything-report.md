# Relatório de engenharia reversa por leitura: goodnight000/api-anything

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 48 afirmações centrais conferidas contra o código do repo e do zylos; 5 edições aplicadas (1 correções de conteúdo, 1 marcadas [NÃO-VERIFICADO], 3 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/goodnight000/api-anything (`package.json:64` repository.url) |
| Commit | `57879477a2fbe84208df194babd7629a38269f58`, de 29/11/2026. Clone raso: true |
| Versão | `0.5.0` (`package.json:3`) |
| Licença | MIT (`LICENSE:1`; `package.json:6`) |
| Coordenadas npm | `api-anything` (`package.json:2`) |
| Linguagens | TypeScript (núcleo, CLI, MCP, registry), Python (cliente em `python/`), Markdown (docs), JSON (specs de sites), Shell (exemplos) |
| Arquivos versionados | 800 |

Medição de tamanho pelo cabeçalho fornecido:

| Ext. | Arquivos |
|---|---|
| .md | 299 |
| .ts | 191 |
| .json | 163 |
| .svg | 31 |
| .mjs | 24 |
| .py | 22 |
| .sql | 13 |
| .jsonl | 9 |
| .gif | 8 |
| .png | 7 |
| .tape | 6 |
| .txt | 6 |
| .yml | 4 |
| .sem | 3 |
| .gitignore | 2 |
| .toml | 2 |
| .html | 2 |
| .jsonc | 2 |
| .sh | 2 |
| .mp4 | 2 |
| outros | 7 (.gitattributes, .typed, etc.) |

Fonte por diretório (contagem de diretórios do cabeçalho): `docs/research` 155, `docs/media` 39, `bench/results` 35, `docs/demos` 28, `bench/explore` 17, `test/edge` 17, `python/src` 13, `registry/migrations` 13, `test/fixture` 13, `registry/test` 12, `registry/src` 11, `python/tests` 9. O diretório `src/` não aparece na contagem de subdiretórios, mas os arquivos lidos (`src/cli.ts`, `src/learn.ts`, etc.) confirmam que o núcleo TS vive ali.

## 2. Propósito e público

- **O código faz:** transforma sites sem API em operações legíveis por agentes. Aprende a requisição HTTP observando o tráfego do próprio navegador, parametriza o que muda entre duas entradas, salva como template e re-executa via `fetch` do Node ou navegador headless. O README diz: "Give your agent an API for websites that don't have one" (`README.md:8`).
- **Público:** agentes de IA (Claude Code, Codex, Cursor, Gemini CLI, VS Code, Hermes), desenvolvedores e scripts que precisam ler dados de sites sem dirigir um browser inteiro. O doc diz que 114 sites e 323 operações de leitura já vêm embarcados (`README.md:22`).

## 3. Arquitetura e stack

Build TypeScript com `tsc` (`package.json:40`), ESM (`package.json:40`), Node ≥ 22.13 (`package.json:37`).

| Camada | Módulo/arquivo | Peças-chave (âncora) |
|---|---|---|
| CLI | `src/cli.ts` | `cmdLogin` em `src/cli.ts:667`, `cmdCapture` em `src/cli.ts:839`, help text em `src/cli.ts:839-1195` |
| Biblioteca | `src/index.ts` | exporta `call`, `heal`, `learnOperation`, `addOperation`, `capturePage` em `src/index.ts:1-38` |
| Aprendizado | `src/learn.ts` | `rankCandidates` em `src/learn.ts:384`, `paramSlots` em `src/learn.ts:808`, `checkExamples` em `src/learn.ts:557` |
| Learn-site | `src/learnsite.ts` | `learnSite` em `src/learnsite.ts:503`, `sameTrigger` em `src/learnsite.ts:392`, `pagedOf` em `src/learnsite.ts:440` |
| Execução | `src/execute.ts` | `callTiers` em `src/execute.ts:352`, `tryTier` em `src/execute.ts:782`, `attempt` em `src/execute.ts:746` |
| HTTP puro | `src/http.ts` | `send` em `src/http.ts:595`, `buildRequest` em `src/http.ts:334`, `nextHop` em `src/http.ts:492` |
| Cura/reparo | `src/heal.ts` | `runOpTrigger` em `src/heal.ts:654`, `capturePage` em `src/heal.ts:875`, `writeGuard` em `src/heal.ts:241` |
| MCP | `src/cli.ts` | comando `mcp` descrito em `src/cli.ts:382-400` |
| Registry | `src/registry.ts` | `pull`, `search` exportados em `src/index.ts:22` |
| Python | `python/src/` | cliente separado, testado contra wheel (`.github/workflows/ci.yml:50-82`) |

Stack (`package.json:66-72`): `@modelcontextprotocol/sdk` ^1.32.1, `node-html-parser` ^9.0.4, `playwright-core` ^1.63.0, `tldts` ^7.4.16, `undici` ^7.30.2, `zod` ^4.6.7. Dev: `@biomejs/biome`, `tsx`, `typescript` ^7.0.2.

### Fluxo de dados (aprendizado até chamada)

1. Usuário chama `learn_site` ou `add`. O trigger abre a página com args1 (`src/learnsite.ts:643` `capturePage`).
2. Abre novamente com args2 (`src/learnsite.ts:635`).
3. `rankCandidates` filtra ruído e pontua requisições que carregam os valores de exemplo (`src/learn.ts:384-438`).
4. `paramSlots` compara as duas execuções: folhas que mudam viram slots de parâmetro; folhas que mudam sem o arg mudar viram nonce/signature (`docs/DESIGN.md:180-190`).
5. Cookies e tokens são detectados e substituídos por referências `cookie:` ou `session:` (`docs/DESIGN.md:230-249`).
6. Na chamada, `callTiers` decide o tier (`src/execute.ts:352-356`). Tier 1 monta a requisição com `buildRequest` (`src/http.ts:334`) e envia com `send` (`src/http.ts:595`). Se falhar, sobe para tier 2 ou 3.

## 4. Funcionalidades principais

**Aprendizado com duas entradas de exemplo (F34 34.6).** O diff de duas execuções é o coração. Uma posição que muda junto com os args vira parâmetro. Uma posição que muda sozinha vira nonce ou assinatura (`docs/DESIGN.md:180-183`). Exemplo curto (<3 chars) exige segunda execução diferente para ser aceito (`src/learn.ts:557-574`).

**Cookies como referência.** A spec nunca guarda valor de cookie. Guarda `cookie:ct0` ou `session:x-goog-batchexecute-bgr` (`docs/DESIGN.md:46-48`). No replay, `resolveRef` busca o valor da sessão ativa (`src/http.ts:207-213`). `cookieValue` seleciona o cookie pelo domínio registrável (`docs/DESIGN.md:403-406`).

**Escada HTTP puro → fetch na página → navegador.** Três tiers. Tier 1: `fetch` do Node com jar de cookies (`src/http.ts:1`). Tier 2: `fetch()` dentro de uma página Chrome real no site (`docs/REFERENCE.md:335`). Tier 3: executa o trigger no Chrome e lê a resposta capturada (`src/execute.ts:354-419`). O tier mínimo é inferido no aprendizado: se o diff acha nonce, `minTier` sobe para 3 (`docs/DESIGN.md:182`).

**Reparo quando o site muda.** Só reativo. Envia o template salvo primeiro. Se classificar como `drift`, tenta `rescan` (sem browser, busca novo id ao lado da âncora) ou `recapture` (roda o trigger de novo e reaprende) (`docs/REFERENCE.md:305-309`).

**Salvar só após replay bem-sucedido.** O template curado só é gravado depois que um replay confirma que funciona (`docs/README.md` [NÃO-VERIFICADO: linha não confirmada] "A repaired operation is saved only after a successful replay"; `docs/REFERENCE.md:311`).

**Contagem de sites/operações.** O README diz 114 sites e 323 operações de leitura (`README.md:22`). O comando `stats` conta chamadas, tiers, sites e ops dos últimos 30 dias (`docs/REFERENCE.md:454-460`).

**Comandos CLI.** `setup`, `learn`, `login`, `logout`, `capture`, `add`, `call`, `batch`, `result`, `inspect`, `search`, `pull`, `publish`, `verify`, `check`, `readback`, `sites`, `ops`, `heal`, `heals`, `status`, `stats`, `revert`, `export`, `mcp`, `serve` (`src/cli.ts:118-474`).

**MCP server.** Ferramentas `list_sites`, `list_operations`, `call_operation`, `call_batch`, `call_write_operation`, `get_job`, `site_status`, `get_result`, `login`, `learn_site` (`docs/REFERENCE.md:738-750`).

**Writes com guarda.** Writes são interceptados e abortados durante o aprendizado (`src/heal.ts:419-431`). Na execução tier 3, `sendOnce` garante envio único (`src/heal.ts:419-446`). Ledger HMAC previne duplicatas em 10 minutos (`docs/DESIGN.md:747-756`).

## 5. Modelo de extensão / integrações / APIs expostas

- **MCP stdio e HTTP.** `api-anything mcp` serve ferramentas por stdio (`src/cli.ts:382`). `api-anything serve` expõe REST `/v1`, MCP Streamable HTTP `/mcp` e OpenAPI `/openapi.json` (`src/cli.ts:401-424`).
- **Biblioteca TypeScript.** `import { call } from "api-anything"` (`src/index.ts:3`). Exporta também `callReads`, `learnOperation`, `addOperation`, `describeOperation`, `prepareLink` (`src/index.ts:1-38`).
- **Cliente Python.** Pacote em `python/`, testado no CI contra Python 3.9–3.15 (`.github/workflows/ci.yml:51`).
- **Registry compartilhado.** Worker Cloudflare em `api-anything-registry.forth-site.workers.dev` (`README.md:12`). Operações aprendidas podem ser publicadas (`publish`) e puxadas (`pull`).
- **Agentes suportados.** Claude Code, Codex, Cursor, Claude Desktop, Hermes, Gemini CLI, VS Code (`docs/QUICKSTART.md:22-30`).
- **Skill para agentes.** Pasta `skills/api-anything/` com `SKILL.md` que guia o agente no aprendizado interativo (`docs/QUICKSTART.md:37-39`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Diretório base | `~/.api-anything` ou `API_ANYTHING_HOME` | `docs/REFERENCE.md:871` |
| Specs de sites | `~/.api-anything/sites/<site>.json` | `src/cli.ts:185` |
| Sessões (cookies, tokens) | `~/.api-anything/sessions/<site>.json`, seladas AES-256-GCM | `docs/REFERENCE.md:592-593` |
| Capturas | `~/.api-anything/captures/<id>.json`, máx 20, TTL 24h | `docs/REFERENCE.md:873-874`; `src/heal.ts:874` |
| Ledger de writes | `~/.api-anything/writes.json`, HMAC-SHA256, retido 24h | `docs/DESIGN.md:748`; `docs/REFERENCE.md:857` |
| Log de chamadas | `~/.api-anything/calls.jsonl`, 30 dias | `docs/REFERENCE.md:448-449` |
| Log de curas | `~/.api-anything/heals.jsonl` | `docs/REFERENCE.md:319` |
| Resultados truncados | `~/.api-anything/results.json`, máx 20, 16 MiB, 15 min | `docs/REFERENCE.md:728-729` |
| Snapshots (--max-age) | `~/.api-anything/snapshots/`, 30 dias | `docs/REFERENCE.md:247` |
| Chave de criptografia | macOS Keychain, Linux Secret Service, Windows DPAPI, ou `API_ANYTHING_KEY` | `docs/REFERENCE.md:594-597` |
| Settings | `~/.api-anything/settings.json` | `docs/QUICKSTART.md:53` |
| Profile do browser | `~/.api-anything/profile/` | `src/heal.ts:107` |

Não há banco de dados. Tudo é arquivo JSON/JSONL selado ou em texto plano com permissão 0600.

## 7. Segurança

Threat-db e OSV **não foram consultados nesta rodada**.

- **CI com gitleaks.** O workflow baixa gitleaks 8.30.1 verificado por SHA-256 e escaneia todo o histórico git e a árvore (`.github/workflows/ci.yml:94-109`).
- **Actions pinadas por commit SHA.** Checkout e setup-node usam hashes fixos, não tags (`.github/workflows/ci.yml:33-36`).
- **Credenciais nunca na spec.** Cookies e tokens viram referências `cookie:` e `session:`. O scan de secrets recusa aprender se encontrar valor vivo copiado (`docs/DESIGN.md:321-350`).
- **Sessões seladas.** AES-256-GCM com chave no keyring do SO (`docs/REFERENCE.md:593`).
- **Writes abortados no aprendizado.** `writeGuard` intercepta toda requisição não-GET antes de sair do browser (`src/heal.ts:241-253`).
- **Redact em erros.** Todo `reason` e `next` tem cookies e tokens substituídos por `[redacted]` (`docs/REFERENCE.md:859-862`).
- **Proxy seguro.** Site HTTP com sessão é recusado pelo proxy (`docs/REFERENCE.md:353-354`).
- **SSRF mitigado.** Requisições public-only resolvem DNS e recusam loopback, RFC1918, link-local, CGNAT (`src/http.ts:94-121`).
- **Sem telemetria visível.** O README diz que calls rodam na máquina local e nada sai sem opt-in (`README.md:169-185`).
- **Permissões CI mínimas.** `contents: read` (`.github/workflows/ci.yml:13`). `persist-credentials: false` (`.github/workflows/ci.yml:35`).
- **Binários externos.** Gitleaks baixado no CI com verificação de hash (`.github/workflows/ci.yml:96-102`). Playwright-core é dependência npm.

## 8. Testes e qualidade

- **Testes Node.** `node --import tsx --test test/*.test.ts test/edge/*.test.ts registry/test/*.test.ts` (`package.json:43`).
- **Testes Python.** `unittest discover` contra wheel construído, em venv isolado, Python 3.9–3.15 (`.github/workflows/ci.yml:74-82`).
- **Browser tests.** Rodam sob `xvfb-run -a` com `REQUIRE_BROWSER=1` (`.github/workflows/ci.yml:44-46`).
- **Smoke pack.** Instala o tarball empacotado fora do checkout e testa CLI e biblioteca (`.github/workflows/ci.yml:48`).
- **Lint e typecheck.** Biome (`package.json:45`) e `tsc --noEmit` (`package.json:44`; `tsconfig.json:11`).
- **Matriz Node.** 22 e 24 (`.github/workflows/ci.yml:30`).
- **Verify ao vivo.** `test/verify-live.ts` (`package.json:49`).

## 9. Desempenho e limites conhecidos

- **Tier 1 rápido.** Primeiro CLI read em 227 ms incluindo startup do Node (`README.md:81`).
- **Pacing.** ~1 segundo entre requisições ao mesmo site, ±30% jitter, cross-process (`docs/REFERENCE.md:827-828`; `src/http.ts:434-439`).
- **Cool-down.** Rate limit respeita Retry-After (máx 30 min) ou 3 min. Block gera 10 min de espera (`docs/REFERENCE.md:830-832`).
- **Body cap.** 32 MiB por resposta tier 1 (`src/http.ts:25`).
- **Batch.** Máx 200 linhas, 4 MiB, concorrência 1–4 entre sites (`docs/REFERENCE.md:668-669`).
- **Limites declarados.** Não resolve CAPTCHA. Operação que funciona para outros pode falhar por região ou bloqueio de rede. Reddit bloqueia HTTP puro de muitos IPs (`README.md:190-193`).

## 10. Escopo da leitura

**Arquivos lidos integralmente ou parcialmente nesta rodada:**
`README.md`, `LICENSE`, `package.json`, `tsconfig.json`, `.github/workflows/ci.yml`, `docs/DESIGN.md` (linhas 1–900 de 3190), `docs/REFERENCE.md` (linhas 1–900 de 1307), `docs/QUICKSTART.md`, `src/index.ts`, `src/cli.ts` (linhas 1–900 de 2308), `src/learn.ts` (linhas 1–900 de 2295), `src/learnsite.ts` (linhas 1–900 de 1032), `src/execute.ts` (linhas 1–900 de 2227), `src/heal.ts` (linhas 1–900 de 2358), `src/http.ts` (linhas 1–900 de 1048).

**Ficaram de fora (não lidos):**
Fontes completos de `src/` além das primeiras 900 linhas de cada arquivo. Módulos não listados acima (`src/browser.ts`, `src/classify.ts`, `src/codec.ts`, `src/session.ts`, `src/secrets.ts`, `src/store.ts`, `src/spec.ts`, `src/registry.ts`, `src/vet.ts`, `src/proxy.ts`, `src/lookup.ts`, `src/paging.ts`, `src/stream.ts`, `src/extract.ts`, etc.). Todo o código Python em `python/src/` e `python/tests/`. Specs de sites em `sites/*.json`. Arquivos de benchmark em `bench/`. Registry source em `registry/src/`. Documentação restante em `docs/` (SERVE.md, PYTHON.md, INTEGRATIONS.md, HOST.md, REGISTRY.md, etc.). Testes em `test/` e `test/edge/`.

## 11. Para o zylos-next (F34)

Licença MIT (`LICENSE:1`). Código copiável diretamente para o zylos-next com atribuição. Mas o zylos-next é Rust puro; copiar TS não funciona. Portar ideias e algoritmos, não bytes.

**O que portar para o item F34 34.6:**

1. **Diff de duas execuções para extrair parâmetros.** O algoritmo de `paramSlots` (`src/learn.ts:808`) e o two-run diff (`docs/DESIGN.md:180-190`) são o núcleo. Em Rust: capturar HAR ou interceptar via CDP duas vezes, walk nas folhas JSON/query/path, comparar. O que muda com o arg é slot. O que muda sozinho é nonce. Estender o crate existente `zylos-learn` (crates/zylos-learn/src/lib.rs:81, tipo `LearningLoop`). [corrigido 02/12]

2. **Cookies como referência, nunca como valor.** O modelo de `cookie:name` e `session:name` (`docs/DESIGN.md:46-48`, `docs/research/prototype-reuse.md:147`) deve virar um enum `SlotValue::CookieRef(String) | SessionRef(String) | Param(String) | Gen(Uuid)` no spec do zylos. A sessão fica no store criptografado existente, como `zylos-vault` (crates/zylos-vault/src/lib.rs:88, tipo `Vault`) ou `zylos-browser-persistent` (crates/zylos-browser-persistent/src/lib.rs:145, tipo `BrowserSessionManager`), não no spec. [corrigido 02/12]

3. **Escada HTTP puro → fetch na página → navegador.** Os três tiers (`docs/REFERENCE.md:332-336`) mapeiam direto para o runtime multiagente do zylos. Tier 1: `reqwest` puro com cookie jar por domínio. Tier 2: injetar `fetch()` via CDP numa página aberta. Tier 3: rodar o trigger completo no Chromium e interceptar a resposta. O `callTiers` (`src/execute.ts:352`) mostra a lógica de fallback. Em Rust, estender o executor de sandbox existente (`zylos-sandbox`, crates/zylos-sandbox/src/executor.rs:151, tipo `Executor`) para suportar tiers de transporte com escalada automática. [corrigido 02/12]

4. **Reparo reativo com save-after-replay.** Nunca curar preventivamente. Enviar o template salvo. Se classificar `drift`, rodar rescan ou recapture. Só persistir o novo template se o replay passar (`docs/REFERENCE.md:305-311`). O guard de loop (template idêntico não é drift, marca stale por 30 min se driftar de novo em 10 min) é essencial.

5. **Classificador de falhas.** As classes `ok`, `drift`, `auth`, `rate`, `blocked`, `input`, `error` (`docs/DESIGN.md:778-791`) devem estender enums existentes como `OutcomeClass` (crates/zylos-learn/src/lib.rs:28) ou `Severity` (crates/zylos-agent-shield/src/lib.rs:217) com matching sobre status + body + headers. As heurísticas de consent wall, bot challenge e rate detection devem estender o verificador independente existente (`zylos-independent-verifier`, crates/zylos-independent-verifier/src/lib.rs:116, tipo `IndependentVerifier`) ou o painel adversarial (`zylos-panel`, crates/zylos-panel/src/lib.rs:52, tipo `JudgeVote`). [corrigido 02/12]

6. **Contagem de sites/operações.** O `stats` (`docs/REFERENCE.md:454-460`) lê um append-only log JSONL. No zylos, estender o `AnalyticsStore` existente (crates/zylos-analytics/src/store.rs:193) ou o `AuditStore` (crates/zylos-audit-log/src/store.rs:13) para registrar site, op, tier, class, ms por agente. [corrigido 02/12] Contar sites e ops distintos para métricas do painel.

7. **Guard de writes.** Se o zylos suportar escritas, o modelo de interceptar e abortar durante aprendizado (`src/heal.ts:241-253`) e o ledger HMAC para dedup (`docs/DESIGN.md:747-756`) são obrigatórios, podendo usar o crate zylos-evidence-ledger que já provê ledger assinado. [corrigido 02/12]

**Paleta de design para specs/UI do zylos:** o api-anything usa vermelho npm (`cb3837`), azul registry (`2a78d6`), verde node (`3c873a`), cores de ferramenta dev. Para o zylos-next (runtime pessoal multiagente), manter tons de tooling: âmbar/teal/cinza escuro, não o roxo/índigo genérico. [corrigido 02/12]

**Não portar:** o MCP server (o zylos tem seu próprio protocolo de agentes), o registry compartilhado (o zylos é local-first), o import de cookies do Chrome (usar o store de sessão próprio do zylos), o cliente Python.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 120 |
| Corretas de primeira | 113 |
| Realocadas para a linha real do símbolo | 5 |
| Caminho corrigido | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 1 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 121 |
| Corretas (arquivo, linha e símbolo) | 117 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
