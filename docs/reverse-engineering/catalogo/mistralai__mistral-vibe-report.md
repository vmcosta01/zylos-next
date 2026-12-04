> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# mistralai/mistral-vibe — relatório espectro

## Veredito (uma frase)
O código mostrado é quase todo a suíte `client-e2e` — testes E2E determinísticos de TUI com PTY próprio, cercas com ack numérico, relógio de UI congelado e goldens normalizados com lock file — e essas técnicas é o que vale levar para o zylos; os arquivos do harness Rust e do app_server citados na triagem não aparecem no código e ficam como não verificados.

## O que o repositório faz de verdade (lido no código)

1. **Goldens de TUI com normalização de células voláteis**: mascara dígitos de versão no diálogo de atualização, spinner pulsante (canonicaliza o quadro vazado no preenchido), contador de tempo decorrido (`12s`/`1m5s` → `#s`) e células braille, para comparação estável de SVG. Âncora `client-e2e/e2e/app_server/golden.py` + `client-e2e/e2e/app_server/normalize.py`, símbolos `normalize_snapshot` e `_normalized_cells`.
2. **Lock file de goldens como portão de conflito**: um hash SHA-256 truncado (12 caracteres) por cenário em `goldens.lock`, com cabeçalho que instrui a deixar PRs que mudam os mesmos goldens conflitarem de propósito. Âncora `client-e2e/e2e/app_server/golden.py`, símbolos `_golden_digest` e `render_golden_lock`.
3. **Motor de captura por PTY com cercas (fences)**: cada lote de teclas é seguido de uma chave de cerca que o cliente reconhece e responde com ack numérico; o teste só avança quando o ack iguala o número de cercas enviadas — determinismo por sincronização, não por `sleep`. Âncora `client-e2e/e2e/pty/capture.py`, símbolos `_Client.settle`, `_Client._fenced` e `CaptureSpec.fence_key`.
4. **Relógio de UI congelado controlado pelo teste**: uma tecla dedicada (kitty F23) avança o tempo da interface 100 ms por pressionamento (`advance(ms)` só aceita múltiplos de 100); fora disso o tempo não anda. Âncora `client-e2e/e2e/app_server/scenario.py`, símbolo `advance`.
5. **Cenários declarativos com timeline**: passos de entrada, eventos do servidor liberados por passo (com `release` e `release_after`), snapshots rotulados e expectativas de tela, área de transferência, títulos, cursor e hipelinks OSC 8. Âncora `client-e2e/e2e/app_server/scenario.py`, símbolos `Scenario` e `Step`.
6. **Servidor de replay com respostas derivadas do runtime**: `replay_fixture` funde o handshake base com o do cenário e `_derive_runtime_responses` responde automaticamente métodos mutantes (`config/reload`, `session/compact`, catálogo de conectores projetado do runtime) a partir do snapshot de `runtime/read`. Âncora `client-e2e/e2e/app_server/replay.py`, símbolos `replay_fixture` e `_derive_runtime_responses`.
7. **Normalização de requisições semânticas**: mascara IDs gerados pelo transporte (`clientUserMessageId`, `entryId`, `idempotencyKey`, `operationId`), caminhos locais (`<cwd>`), versão do cliente no `initialize`; coalesce rajadas de troca de modo para manter só o destino. Âncora `client-e2e/e2e/app_server/normalize.py`, símbolos `normalize_requests` e `_coalesce_switches`.
8. **Emulador de terminal com metadados extras**: um `pyte.Screen` subclassado que retém dim, hipelinks OSC 8 e estado de rastreamento de mouse (DECSET 1000), com tratamento cuidadoso de emojis/VS16. Âncora `client-e2e/e2e/pty/screen.py`, símbolo `_TrackedScreen`.
9. **Decodificação de relatórios OSC 7577 com MAC**: o cliente emite relatórios de "retomar programa" (argv, cwd, clear) autenticados por SHA-256 com token, verificados no teste. Âncora `client-e2e/e2e/pty/capture.py`, símbolo `_parse_resume_report`.
10. **Cenários headless (sem tela) com liberação de eventos controlada**: JSONL do stdout capturado antes do `turn/completed` ser liberado pela FIFO; códigos de saída e stderr esperados exatos. Âncora `client-e2e/e2e/app_server/capture.py`, símbolo `capture_headless_scenario`.
11. **Filtro de métodos comparados por convenção**: um conjunto fixo (`_COMPARED_METHODS`) e eventos de telemetria voláteis (`_VOLATILE_TELEMETRY_EVENTS`) excluídos dos goldens para não gerar churn em ~150 goldens. Âncora `client-e2e/e2e/app_server/capture.py`, símbolo `_COMPARED_METHODS`.
12. **Build backend híbrido Rust+Python**: empacota num único wheel o `vibe` puro-Python, o harness compilado e o binário `vibe-rs`, com CRT estático no Windows (evita o erro 0xC0000135) e zig para manylinux; build com pré-compilados não recompila quando só Python mudou. Âncora `build_backend/maturin_backend.py`, símbolo `build_wheel`.
13. **Isolamento de suíte**: o `conftest.py` impede que o pytest externo colete a pasta de E2E, exigindo rodar com o próprio `pytest.ini`. Âncora `client-e2e/conftest.py`, símbolo `pytest_ignore_collect`.
14. **Respostas a consultas do terminal**: o harness responde consultas OSC 11 (cor de fundo) e DA1 por padrão, para não depender do timeout de 500 ms do `tty_query`. Âncora `client-e2e/e2e/app_server/capture.py`, símbolo `_DEFAULT_TERMINAL_RESPONSES`.

**Nota de triagem**: os fatos citados sobre `harness/core/src/engine.rs`, `vibe/app_server/server.py`, `vibe/acp/agent.py` e `vibe/core/hooks/models.py` NÃO aparecem no código fornecido — a árvore não inclui esses arquivos. O código mostrado é quase todo a suíte `client-e2e` mais o build backend. Esses mecanismos de sessão ficam como não verificados até retriagem.

## Mecanismos que valem para o zylos

**1. Cercas (fences) para sincronizar teste e cliente em vez de dormir**
- O que é: o cliente confirma cada estímulo com um ack numérico; o teste só continua após o ack do número esperado. Redimensionar a janela também é um fence implícito (`_Client.resize`).
- Onde: `client-e2e/e2e/pty/capture.py`, `_Client.settle` e `CaptureSpec.fence_key`.
- Por que importa: o zylos vai testar CLI e desktop. O padrão "ack por estímulo" elimina flakiness de interface, o maior custo de testes E2E de TUI.

**2. Normalização dupla (células + requisições) para goldens estáveis**
- O que é: mascarar tudo que varia por máquina/tempo/versão — no render e no protocolo — mantendo a semântica comparada.
- Onde: `client-e2e/e2e/app_server/normalize.py`, `normalize_requests` e `_normalized_cells`.
- Por que importa: dá o molde direto para o 34.2 (falha vira teste de regressão hermético) e para o 38.1 (doc que não mente): o mesmo princípio — comparar semântica, mascarar transporte.

**3. Lock file de goldens como portão de conflito**
- O que é: hash por cenário commitado; dois PRs que mexem no mesmo golden conflitam no git de propósito, forçando regeneração consciente.
- Onde: `client-e2e/e2e/app_server/golden.py`, `render_golden_lock`.
- Por que importa: o zylos terá regressões visuais do cockpit (F23.4) e da CLI; isso evita que PRs paralelos pisem nos mesmos goldens silenciosamente.

**4. Relógio de UI controlado pelo teste**
- O que é: modo em que o tempo do cliente só avança quando o teste manda (`advance(ms)`), 100 ms por tecla dedicada.
- Onde: `client-e2e/e2e/app_server/scenario.py`, `advance`.
- Por que importa: qualquer animação/spinner/debounce do cockpit Leptos e do desktop Tauri fica testável de forma determinística.

**5. Servidor de replay que deriva respostas do estado**
- O que é: em vez de escrever resposta para cada método, o fixture responde métodos mutantes derivando do snapshot do runtime (`deepcopy`, catálogo de conectores projetado).
- Onde: `client-e2e/e2e/app_server/replay.py`, `_derive_runtime_responses`.
- Por que importa: para o gateway do zylos, um servidor de replay derivado do estado real reduz em ordens de grandeza o custo de manter fixtures de E2E (34.2, F23.4).

**6. Cenário declarativo único cobrindo interativo e headless**
- O que é: a mesma timeline serve teste de tela (PTY + SVG) e headless (JSONL antes do `turn/completed` liberado por FIFO), com expectativas de clipboard, títulos, cursor e hipelinks.
- Onde: `client-e2e/e2e/app_server/scenario.py`, `Scenario`; `client-e2e/e2e/app_server/capture.py`, `capture_headless_scenario`.
- Por que importa: cobre de uma vez o 37.20 (modo sem tela) e a CLI, com a mesma infra.

**7. Builds multiplataforma determinísticos (wheel híbrido)**
- O que é: wheel único Rust+Python, CRT estático no Windows, packaging sem recompilar quando só Python mudou (cache por fontes no CI).
- Onde: `build_backend/maturin_backend.py`, `build_wheel`.
- Por que importa: diretamente aplicável ao F19 (instaladores desktop) e ao F26.9 (release 2.0).

## O que já existe no plano do zylos

- Testes de regressão herméticos com fixtures gravadas: **34.2** (reforçado por 38.1). Os mecanismos 2 e 5 complementam, não duplicam.
- Testes de navegador por aba do cockpit: **F23.4** — mas é Playwright para Leptos; os mecanismos 1 (fences) e 4 (relógio) não estão lá.
- Sandbox e avaliador só pelo sandbox: **36.3** — sem relação com os mecanismos acima; sem duplicação.
- Modo sem tela `zylos -p` e SDK: **37.20** — o mecanismo 6 dá a técnica de teste correspondente.
- CI, SBOM, release: **F13.9, F26.6, F26.9** — o mecanismo 7 detalha o lado de packaging, não duplicado.
- Documento de arquitetura conferido por teste: **38.1** — princípio irmão da normalização.
- Servidor MCP, sessões e ACP: **27.1–27.28** — mas os arquivos do app_server/ACP citados na triagem não apareceram no código; sem base para mapear mais.
- Sessão longa, subagentes e fluxos re-executáveis: **37.5, 37.13, 37.15** e **34.19** já cobrem o que a triagem alegava ver no harness.

## O que construir no zylos (como e por quê)

O plano já cobre os mecanismos de sessão/harness que a triagem alegava. O que falta é a camada de **teste determinístico de interface**, que não existe em nenhum item do índice.

**Crate/módulo provável**: `crates/zylos-teste-tui` (ou `tests/zylos-tui/`) com três peças:
1. **Motor PTY com cercas**: PTY próprio, chave de fence embutida no cliente zylos (CLI e, via ponte de eventos, no desktop), ack numérico incremental, failsafe por timeout. O cliente precisa expor o fence — mudança pequena em `apps/zylos-cli` e no loop de eventos do desktop.
2. **Normalizador**: mascarar versão, caminhos locais, IDs gerados (em células e em requisições JSON-RPC capturadas de `agui_api.rs`), colapsar rajadas.
3. **Gerador de goldens + `goldens.lock`**: SVG por snapshot (render próprio do grid do terminal ou screenshot do cockpit) e hash por cenário; job de CI que roda cenários e compara; conflito de lock deliberado.

**Passos**: (a) fence no cliente; (b) captura e normalização da CLI; (c) 10 cenários iniciais (chat, aprovação, interrupção, erro); (d) lock file + CI; (e) cenários headless do `zylos -p`.

**Riscos**: o cockpit Leptos roda no navegador, não em PTY — para ele o fence vira comando de devtools/CDP em vez de sequência ANSI; e o custo de regenerar goldens a cada mudança visual é alto se não houver filtro de métodos comparados (copiar a ideia de `_COMPARED_METHODS`).

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.83 | P1 | 4 d | Bugs de CLI deixam de voltar silenciosamente: qualquer falha reproduzida vira cenário de tela gravado | 10 cenários com goldens em `tests/zylos-tui/goldens/`, CI compara e falha com diff de SVG |
| F39.84 | P1 | 2 d | Testes de interface deixam de ser instáveis: sincronização por ack, sem `sleep` | Zero sleeps em `tests/zylos-tui/`; 200 execuções seguidas do mesmo cenário sem flake |
| F39.85 | P2 | 2 d | Dois PRs que mudam a mesma tela conflitam no git antes de chegar ao CI | `goldens.lock` gerado por script; PR que muda golden sem atualizar o lock falha no CI |
| F39.86 | P2 | 3 d | O `zylos -p` (37.20) nasce com testes: stdout JSONL conferido antes e depois do fim do turno | Cenário headless com evento liberado por FIFO e stderr/código de saída exatos no aceite |

## Licença e riscos de reaproveitamento
Licença Apache-2.0: uso direto permitido, inclusive com modificações fechadas, com retenção de aviso. A suíte E2E é Python com `pyte`, `rich` e `wcwidth`; para o zylos em Rust, será uma reimplementação das ideias (fences, normalização, lock), não cópia de código — risco baixo. A dependência `ziglang` no build manylinux é detalhe operacional, não aplicável ao zylos. Risco de triagem: os mecanismos de sessão Rust e ACP citados não estão no código mostrado; tratá-los como não verificados.

## Recomendação (uma linha)
Reaproveitar as técnicas da suíte `client-e2e` — cercas, normalização dupla e lock de goldens — como novo bloco de testes determinísticos de interface no zylos (F39.83–F39.86), e retriar os arquivos do harness/app_server que a triagem citou mas o código fornecido não confirma.

## Conferência automática das âncoras

14 caminhos citados; todos encontrados na árvore do repositório. 37 símbolos citados; não achados nos arquivos lidos: `sleep`.
