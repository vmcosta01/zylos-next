# TRACKRECORD — Plano zylos 100% (F13 a F28)

**Plano:** [docs/PLANO-100.md](./PLANO-100.md) (cópia fiel de `analises/plano-zylos-100-2026-11-29.md`)
**Início:** 2026-11-29 · **Base:** `master` em `caf7c22` (v1.0.0 + PR #55)
**Status geral:** 🟡 EM ANDAMENTO — 39 de 198 tarefas auditadas

Este arquivo é a fonte única de verdade do andamento. **Regras (seguir à risca):**

1. Toda PR do plano atualiza este arquivo **na mesma PR**: status, número da PR, evidência e resultado da auditoria de cada tarefa que tocou.
2. Uma tarefa só vira ✅ depois de **auditada**: build, testes e execução real (app rodando, rota chamada, interface aberta) conferindo o critério do plano com o número exato que ele pede. Ler o código não basta. A coluna "Auditoria" diz o que foi rodado e o resultado.
3. Status: ⬜ não iniciada · 🔵 em andamento · 🟡 entregue, aguardando auditoria · ✅ auditada e aprovada · ❌ auditoria reprovou (volta para 🔵) · ⏸️ bloqueada (motivo na linha) · ➖ fora do escopo por decisão registrada.
4. Uma fase só fecha quando **todas** as tarefas estão ✅ (ou ➖ com motivo) **e** todos os itens de "Aceite da fase" estão marcados com a evidência da auditoria no log.
5. Definição de pronto (seção 1 do plano): sem simulação escondida; critério medido igual ao plano; teste que falha se a funcionalidade some; funciona nos 3 modos (local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant); funciona no Windows; docs na mesma PR; CI verde sem `#[ignore]` novo sem motivo; `cargo fmt --all` e clippy `-D warnings`.
6. Merge só com CI verde. PRs pequenas, em português, uma por bloco da seção 4 do plano.
7. **Tudo em Rust** (regra do Victor, 2026-11-29). Todo código do sistema (gateway, CLI, daemon, desktop, cockpit, crates, testes e ferramentas de desenvolvimento) é Rust. Não entra código novo de sistema em TypeScript, JavaScript ou Python. Exceções permitidas, e só estas: (a) código que os **bots executam** como convidado (`codigo.executar`, scripts de skills, Python/JS em WASM do F17); (b) a "cola" mínima que o navegador exige para carregar o WASM do cockpit (service worker `sw.js` e `extras-loader.js`); (c) scripts que rodam os **concorrentes** nos benchmarks (LangGraph, crawl4AI são Python). SDKs para outras linguagens (F25: `@zylos/agui`, SDK TypeScript de sandbox) só como clientes finos gerados a partir da API, fora do sistema. O protótipo SolidJS do desktop saiu no F19 (19.A1, #59). **Toda PR é auditada contra esta regra** (coluna Auditoria cita "Rust: ok").
8. Cada frente paralela (thread) só edita as linhas das suas fases e adiciona entradas no log; conflito neste arquivo se resolve mantendo as duas versões das linhas.

---

## Decisões aplicadas (seção 9 do plano)

O Victor pediu para seguir sem responder às 13 decisões; valem as recomendações do plano:

| # | Decisão | Aplicado |
|---|---|---|
| 1 | Interface do desktop | Tauri v2 com o cockpit Leptos como interface única; app SolidJS removido |
| 2 | Assinatura de código | **Nenhuma compra.** Assinatura fica configurável por segredos no `release.yml` (Azure Trusted Signing ou certificado); sem segredo, o build sai sem assinar e com aviso. Aceite 19.5.6 depende do Victor (custo) |
| 3 | Daemon | Vira serviço do sistema que supervisiona o gateway (F20) |
| 4 | Controle do computador (F19.G) | Entra na 2.0, por último no F19, desligado por padrão e com aprovação |
| 5 | SOAR | Fundir com os fluxos (playbook = fluxo com gatilho de incidente), depois do protótipo do 21.4 |
| 6 | Multi-réplica (26.5) | Feito no F26, depois do resto |
| 7 | Embedding local | `multilingual-e5-small` como padrão; `bge-m3` opcional |
| 8 | Identificador / python.wasm | `dev.zylos.desktop`; `python.wasm` baixado na primeira vez com hash fixo |
| 9 | Blocos do F25 | Todos entram; maestro iOS e rerun por último |
| 10 | Assinatura Claude/ChatGPT como cérebro | Opção **desligada por padrão**, com aviso sobre termos de uso |
| 11 | Aprovação no MCP | Espera a aprovação no zylos |
| 12 | ACP x A2A | ACP primeiro |
| 13 | `http://` na rede interna | Opt-in por ficha (`rede_interna = true`) com aviso |

## O que só o Victor pode fornecer (pendências externas)

| Item | Para quê | Estado |
|---|---|---|
| Segredos `ZYLOS_TESTE_OPENAI_KEY` / `ZYLOS_TESTE_ANTHROPIC_KEY` | Testes noturnos com provedor real (13.7) | opcional; sem eles o job avisa e fica verde |
| Certificado ou Azure Trusted Signing | Instalador sem aviso do SmartScreen (19.D4) | não comprado (decisão 2) |
| Par de chaves do atualizador Tauri (`TAURI_SIGNING_PRIVATE_KEY`) | Atualização automática assinada (19.E1) | a gerar; a chave privada precisa ser salva como segredo pelo Victor |
| Conta Apple Developer | macOS assinado/notarizado (19.D5) | não comprado |
| Tag `v2.0.0` | Release 2.0 (26.9) — a sessão não consegue enviar tags | no fim |
| Testes manuais no PC (Claude Code, Codex, Zed reais) | Aceites do F27 | no fim do F27 |

## Frentes de trabalho

| Frente | Fases | Thread | Estado |
|---|---|---|---|
| Caminho crítico | F13 → F14 → F15 → F16 → F18 → F26 | Executar plano zylos 100% com trackrecord | ativo (F13: falta 13.7 e 13.11; F14: 9 de 10 no #64, falta a conferência visual do 14.8) |
| Provedores e integrações | F28A agora; F28B depois do F14 | Ligar provedores de IA local sem restrições | F28A mergeado (#57); F28B aguarda F14 (#64) |
| Execução sem Docker | F17 | Executar código sem Docker no Windows | F17 no PR #60; 17.6 auditada no Windows com WSL (#63); aceite no desktop depende do F19 |
| Memória semântica | F22 | pedida ao coordenador | aguardando |
| Desktop | F19 (Blocos A, B, C, E primeiro; o que depende de F15/F17/F18 liga quando chegar) | pedida ao coordenador | aguardando |
| Próximas (abrir quando as dependências fecharem) | F27A (após F16), F20 (após F18), F21 (após F15), F23 (após F18), F24, F25, F27B/C | — | — |

## Resumo por fase

| Fase | Tarefas | ✅ | Status | PRs |
|---|---|---|---|---|
| F13 Fundação contínua | 11 | 9 | 🔵 | #58 |
| F14 Governança no laço do agente | 10 | 9 | 🔵 | #64 |
| F15 Aprovação única | 9 | 0 | ⬜ | — |
| F16 Identidade e isolamento por tenant | 9 | 0 | ⬜ | — |
| F17 Executar código sem Docker | 9 | 9 | 🔵 | #60, #63 |
| F18 Estado persistente e gateway servindo o cockpit | 8 | 0 | ⬜ | — |
| F19 App desktop completo | 42 | 6 | 🔵 | #59 |
| F20 Daemon real (serviço do sistema) | 7 | 0 | ⬜ | — |
| F21 SOAR real | 7 | 0 | ⬜ | — |
| F22 Memória semântica local (ONNX) | 8 | 0 | ⬜ | — |
| F23 Cockpit sem casca | 9 | 0 | ⬜ | — |
| F24 Destino dos crates órfãos | 6 | 0 | ⬜ | — |
| F25 Superioridade sobre os concorrentes | 16 | 0 | ⬜ | — |
| F26 Qualidade, segurança e release 2.0 | 9 | 0 | ⬜ | — |
| F27 Interoperabilidade (MCP, agentes de código, ACP, A2A) | 28 | 0 | ⬜ | — |
| F28 Provedores locais e integrações abertas | 10 | 6 | 🔵 | #57 |
| **Total** | **198** | **39** | | |

---

## Tarefas por fase

### F13 — Fundação contínua

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 13.1 | Job de CI no Windows | ✅ | #58 | job `test-windows` em `windows-latest` com 7 crates, `--no-fail-fast` (`.github/workflows/ci.yml`) | o primeiro run achou 2 bugs reais do Windows, corrigidos: `github.abrir_pr` não lia origin local com `\`, e `documentos.importar` comparava a pasta sem canonizar (nome curto `RUNNER~1`) e recusava tudo. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.2 | Testes dependentes de ambiente pulam com mensagem | ✅ | #58 | `zylos_sandbox::exige_docker!` e `testes::pode_usar_docker` (`crates/zylos-sandbox/src/testes.rs`); 7 testes de `docker_sandbox` e os de `codigo.executar` usam; 4 `#[ignore]` removidos; 21 E2E fictícios (rotas inexistentes, sempre `#[ignore]`) apagados de `tests/zylos-e2e` | local: sem Docker 11/11 pulam com mensagem; com `ZYLOS_EXIGIR_DOCKER=1` e sem Docker, 7 falham (exit 101); com Docker 11/11 passam. CI run 239: Linux verde. No Windows o Docker do runner está em modo Windows e as imagens Linux não baixam: `docker_responde` passou a exigir contêineres Linux (75c40d4) CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.3 | Job Linux com Docker de verdade | ✅ | #58 | job `test-docker` com `ZYLOS_EXIGIR_DOCKER=1` e passo que prova a falha sem Docker (`DOCKER_HOST` inválido) | local com dockerd: sandbox 11/11, `codigo.executar` 2/2 (Python com arquivo, sem rede + tempo-limite). Os testes de ciclo de vida nunca tinham rodado e estavam errados (contêiner sem comando saía na hora); corrigidos. CI run 239 (387ebc7): `Test Docker` verde, inclusive a prova de falha sem Docker CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.4 | Pasta `examples/` que compila | ✅ | #58 | crate `zylos-exemplos` (`examples/`): 8 exemplos do plano; cérebro roteirizado sem chave, modelo real com `ZYLOS_BOT`; job `examples` roda os 8 | local: 8/8 rodam; com `ZYLOS_BOT` apontando para um provedor OpenAI local, o 02 chamou a ferramenta e respondeu 391 pelo caminho real. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.5 | Detector de simulação | ✅ | #58 | `examples/tests/regras.rs::sem_simulacao_escondida` + `scripts/simulados_permitidos.txt` (23 entradas com motivo e fase). Em Rust, não em shell (regra 7); roda no job de testes | local: passa; falha com ocorrência nova, contagem maior ou linha velha na lista. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.6 | README "o que funciona / o que é experimental" | ✅ | #58 | `docs/estado.toml` (23 áreas) gera a tabela do README e `docs/estado.md`; `examples/tests/estado.rs` falha se divergirem (`ZYLOS_ATUALIZAR_DOCS=1` regenera) | local: passa. Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.7 | Testes ao vivo noturnos | 🟡 | #58 | `.github/workflows/noturno.yml`: 03:00 BRT, OpenAI e Anthropic, roda os 8 exemplos com o modelo real; teto `ZYLOS_TETO_CUSTO_USD` por execução com preço pessimista (15/75 USD/Mtok) e 8 voltas; artefato e comentário no issue "Saúde noturna". Sem segredo ou sem variável de modelo, avisa e fica verde | local: caminho real auditado com provedor OpenAI local. Desvio do plano: os "40 testes ao vivo" não existiam; os exemplos fazem esse papel. Precisa do Victor: segredos e variáveis `ZYLOS_TESTE_*_MODELO`. Rust: ok (workflow só em shell) |
| 13.8 | Testes de caos com `kill -9` | ✅ | #58 | `apps/zylos-gateway/tests/caos.rs`: binário real, `kill -9` em 5 pontos, provedor e servidor MCP falsos que contam efeitos; job `caos` com 10 repetições | local: 5/5 cenários × 10 repetições, 2 rodadas seguidas verdes (24,6 s). Achou e corrigiu 3 bugs: (1) gateway caía numa pasta vazia (`sqlite:data` virava nome de pasta, aprovações não abriam); (2) execução restaurada antes do MCP conectar não via as ferramentas dele; (3) chamada a ferramenta fora do registro era repetida como leitura sem confirmação. CI run 239 (387ebc7): `Testes de caos` verde CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.9 | `cargo deny` e auditoria de dependências | ✅ | #58 | job `security-audit` agora bloqueia: `cargo deny check licenses advisories bans sources`. `cargo update` de url 2.5.9, cookie 0.18.3, wasmtime-wasi 36.0.22 (3 vulnerabilidades). 3 exceções com motivo em `deny.toml` | local: tudo ok. Exceções: SQLite embutido (vira 13.11), chrono sem manutenção (sem alternativa), curve25519 AVX-512 (só nightly). Rust: ok CI run 251 do #58 (f573deb) verde; merge em 1ac21d8. |
| 13.10 | Regra "tudo em Rust": portar para Rust ou apagar os scripts de desenvolvimento em Python/JS (`write_readmes.py`, `add_inline_docs.py`, `scripts/migrate_skills.py`, `apps/zylos-cockpit/scripts/build-icons.py`, `docs/assets/screenshots/capture-cockpit-screenshots.js`) e o provedor falso `docs/benchmarks/scripts/modelo_falso.py` (vira binário Rust); teste de CI que falha com arquivo `.py/.ts/.tsx/.js` fora das exceções da regra 7 | ✅ | #61 | crate `xtask` (`cargo xtask migrar-skills`, `icones`, `wasm-peso`, `capturas`) e `cargo run -p zylos-e2e --example modelo_falso`; os 7 scripts Python/JS apagados, linhas `PENDENTE 13.10` fora de `NAO_RUST_PERMITIDO`; o teste do CI é o `tudo_em_rust` do 13.5 | local: `migrar-skills` em 187 `SKILL.md` reais (0 avisos, registry carregou as 187); `icones` gera CSS igual ao antigo e o teste novo achou 5 ícones em branco no cockpit (corrigido, 76 glifos); `wasm-peso` no wasm do cockpit; `capturas --saude-falsa` tirou 41 telas; `bench_agente` com o modelo falso em Rust: 30/30, 350,4 tokens por tarefa (README: 350). `tudo_em_rust` passa. Rust: ok Auditoria cruzada (thread F13/F14, 2026-11-30): CI run 259 do #61 verde; depois do merge no #64, `regras` 2/2 e `cargo xtask icones` gera 76 ícones e o mesmo woff2. |
| 13.11 | Migrar `sqlx` 0.8 → 0.9 e `rusqlite` → 0.41+ (SQLite 3.54, RUSTSEC-2026-0459) e tirar a exceção do `deny.toml` | ⬜ | — | — | — |

**Aceite da fase F13** (auditoria com build, testes e execução real):

- [x] CI com jobs test, test-windows, test-docker, examples, simulados, deny verdes no master (run 251 do #58)
- [x] Desligar Docker no test-docker faz o job falhar (run 251 do #58)
- [x] 5 cenários de caos passam 10 vezes seguidas (run 251 do #58)
- [ ] noturno.yml rodou com provedor real ou terminou com aviso claro

### F14 — Governança no laço do agente

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 14.1 | Trait de governança no agente | ✅ | #64 | `crates/zylos-agente/src/governanca.rs`: `trait Governanca { antes, depois }`, `Veredito {Liberar, ExigirAprovacao, Bloquear}`, `SemGovernanca`; o laço chama `antes` antes de cada ferramenta e `depois` logo após o passo | laço: 4 testes de egress + 1 de evidência. `ExigirAprovacao` vale mesmo com `[aprovacao] nunca`; bloqueio vale mesmo depois de aprovar. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.2 | Perfil da ferramenta diz o que sai | ✅ | #64 | `Perfil.envia_para_fora` (padrão: todo efeito fora de Leitura/EscritaLocal) e `campos_sensiveis`; MCP e `mobile.*` marcados; `docs/ferramentas.md` mostra "sai (egress)" | `referencia_ferramentas::catalogo_de_envio_para_fora`: nenhuma ferramenta de efeito externo sem a marca (≥40 classificadas). Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.3 | Egress de verdade | ✅ | #64 | `crates/zylos-egress/src/varredura.rs`: percorre o JSON e devolve o caminho de cada achado (nunca o texto); chaves de API (Anthropic, OpenAI, GitHub, AWS, Slack, Stripe, Google, chave privada), segredos do operador por hash (ambiente, `.env` do Hermes e cofre), CPF/CNPJ com dígito, cartão com Luhn, e-mail, telefone BR, IBAN. `[egress]` no `bot.toml` (`bloquear`, `aprovar`, `permitir_dominios`) | 9 testes do detector; caos no binário real: token do operador bloqueado e redigido no rastro; CPF pede aprovação e o motivo sobrevive a `kill -9`. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.4 | Livro de evidências persistente | ✅ | #64 | `apps/zylos-gateway/src/livro.rs`: `~/.zylos/evidencias.db` (ou `ZYLOS_EVIDENCIAS_DB`); chave Ed25519 no `zylos-vault` (`~/.zylos/cofre.db`), senha em `ZYLOS_COFRE_SENHA` ou `~/.zylos/cofre.senha` (0600); appends em série; rotação de chave assinada pela anterior | testes: reinício com a mesma chave, 20 appends concorrentes, rotação verificável, adulteração. Caos: kill -9 no meio, a chave volta do cofre. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.5 | Uma entrada por chamada | ✅ | #64 | `RegistroChamada`: execução, passo, ferramenta, `hash_argumentos`/`hash_resultado` (SHA-256 do JSON canônico), veredito, tipos achados, injeção, passo de aprovação e quem aprovou; sem texto puro | laço: nº de evidências = nº de passos de ferramenta; bloqueada não registra aprovador (bug achado pelo teste e corrigido). Caos: igualdade no binário real, sem o CPF no livro. E2E: as 11 jornadas conferem nº de passos de ferramenta = nº de evidências e a cadeia inteira (`auditar_livro`); 9 delas geram evidência. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.6 | Rastro liga evidência | ✅ | #64 | `rastro.rs`: `zylos.hash_evidencia`, `zylos.evidencia_id`, `zylos.egress.veredito`, `zylos.egress.achados`, `zylos.injecao.suspeita`/`pontos` | teste de span. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.7 | Detector de injeção no resultado | ✅ | #64 | `crates/zylos-egress/src/injecao.rs`: 6 sinais com pontos (ignorar instruções pt/en/es, papel embutido, pedido de segredo, URL de exfiltração, texto invisível, ordens ao agente), limiar 3. Suspeito vai em `<dados_nao_confiaveis origem=...>` com aviso; selo no passo | 5 testes do detector (ataques e textos comuns); laço: página com injeção chega embrulhada ao modelo falso, passo marcado, livro e rastro com a marca. Desvio: o plano dizia reaproveitar o `zylos-agent-shield`, que não tem detector de injeção e puxa sqlx; ficou no `zylos-egress`. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.8 | API e cockpit do livro | 🟡 | #64 | API: `stats` (com chave), `entries?execucao=`, `entries/:id/prova`, `verificar`, `exportar`, `chave`; saiu o `unsafe impl Send/Sync`. Cockpit: painel com filtro por execução, "Verificar cadeia", exportar, selos; linha do tempo com selo de egress, injeção e hash da evidência | API: teste de rotas. A lista de entradas vinha vazia (offset e limit trocados no `list_entries`); corrigido. Cockpit: 3 testes puros e build WASM. Pendente: conferência visual no navegador (sem `trunk` no ambiente). Rust: ok API e build do cockpit verdes no CI run 270 (4309d66); a conferência visual fica aberta. |
| 14.9 | CLI | ✅ | #64 | `zylos-cli evidencias listar [--execucao]`, `verificar [--chave]` (confere a cadeia na própria máquina), `exportar --saida` | teste contra gateway falso; smoke com os binários reais (gateway, CLI, verificador). Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |
| 14.10 | Verificador independente | ✅ | #64 | binário `zylos-verificar` em `crates/zylos-independent-verifier`: JSONL + chave pública, sem gateway; saída 0/1/2 e `--json` | 5 testes com o binário: íntegro, adulterado (aponta a entrada), entrada apagada (elo e sequência), outra chave, uso errado. Rust: ok CI run 270 do #64 (4309d66) verde, 18 de 18 jobs. |

**Aceite da fase F14** (auditoria com build, testes e execução real):

- [x] Laço usa egress de verdade; catálogo com todas as ferramentas classificadas (CI run 270)
- [x] Nenhuma chamada de ferramenta sem entrada no livro (11 jornadas E2E): local e CI run 270 verdes
- [x] Livro sobrevive a reinício e kill -9: caos local e no CI run 270 verdes
- [ ] Aba Livro de Evidências mostra entradas após uma execução

### F15 — Aprovação única

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 15.1 | Escolher o tipo canônico | ⬜ | — | — | — |
| 15.2 | Migrar `zylos-hitl` | ⬜ | — | — | — |
| 15.3 | Migrar `zylos-live-comm::approval` | ⬜ | — | — | — |
| 15.4 | Uma rota | ⬜ | — | — | — |
| 15.5 | Regras lembradas | ⬜ | — | — | — |
| 15.6 | Expiração e escalonamento | ⬜ | — | — | — |
| 15.7 | Aprovação em lote e por equivalência | ⬜ | — | — | — |
| 15.8 | Aprovação fora do cockpit | ⬜ | — | — | — |
| 15.9 | Remover `zylos-task-durability/approval_hash.rs` duplicado | ⬜ | — | — | — |

**Aceite da fase F15** (auditoria com build, testes e execução real):

- [ ] Um só `struct ApprovalRequest` (teste de arquitetura)
- [ ] Uma fila e aliases antigos com cabeçalho Deprecation
- [ ] Contador de pendentes igual no cockpit, CLI e desktop

### F16 — Identidade e isolamento por tenant

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 16.1 | Migração do banco de execuções | ⬜ | — | — | — |
| 16.2 | Extrator único de identidade | ⬜ | — | — | — |
| 16.3 | Filtro em todas as stores | ⬜ | — | — | — |
| 16.4 | Arquivos por tenant | ⬜ | — | — | — |
| 16.5 | Cofre por tenant | ⬜ | — | — | — |
| 16.6 | Tokens pessoais | ⬜ | — | — | — |
| 16.7 | Cotas por tenant | ⬜ | — | — | — |
| 16.8 | Auditoria de acesso | ⬜ | — | — | — |
| 16.9 | Eventos SSE filtrados | ⬜ | — | — | — |

**Aceite da fase F16** (auditoria com build, testes e execução real):

- [ ] Viewer de outro tenant lista execuções vazias
- [ ] Nenhuma rota de dados sem Identidade (teste do roteador)
- [ ] Modo local sem login funciona sem configuração

### F17 — Executar código sem Docker

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 17.1 | Trait `Executor` | ✅ | #60 | `crates/zylos-sandbox/src/executor.rs`: `Executor`, `Capacidades`, `Isolamento`, `Escada` | teste `escolhe_o_primeiro_disponivel_que_entende_a_linguagem`; escada real usada por `codigo.executar`. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.2 | Docker e Podman | ✅ | #60 | `executor_conteiner.rs`: Docker (bollard, rootfs só leitura, `/tmp` tmpfs, `cap_drop ALL`, `no-new-privileges`, recusa modo de contêineres Windows) e Podman (CLI, mesmos limites) | `tests/executores.rs`: **12 casos ok no Docker e 12 no Podman** (dockerd e podman reais no contêiner da sessão). local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.3 | Executor WASM com Python | ✅ | #60 | `executor_wasm.rs`: CPython 3.12 WASI (VMware Wasm Labs, SHA-256 `e5dc5a39…`), download sob demanda para `~/.zylos/runtimes`, cache `.cwasm`, `/work` pré-aberto, memória por `StoreLimits`, tempo por epoch | **12 casos ok no WASM**; hash errado recusado (`hash_errado_e_recusado`); 1ª execução 74 s (debug, compila), seguintes 8 s com cache. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.4 | Executor WASM com JavaScript | ✅ | #60 | QuickJS-ng 0.10.1 WASI (MIT, SHA-256 `7612b78d…`), `qjs --std` | casos 10 e 11 (console.log, loop cortado) ok no WASM. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.5 | Ferramenta `codigo.executar_wasm` | ✅ | #60 | `codigo.executar_wasm`: programa WASI (`_start`, argv) ou função exportada com tipos lidos do módulo; caminho resolvido dentro do espaço | teste `executar_wasm_funcao_e_programa` (soma 2+40=42, fd_write, fuga `../` recusada). local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.6 | Executor WSL2 | ✅ | #60, #63 | `executor_wsl.rs` + `zylos-cli sandbox preparar-wsl` (Alpine 3.20.3, `wsl.conf` sem automount e sem interop, `unshare --mount --net`, `setpriv`, `prlimit`); ferramenta própria `codigo.executar_wsl` com efeito escrita externa (pede aprovação); #63: morte por SIGKILL (o `wsl.exe` devolve 9, não 137) e WSL no `tests/executores.rs` | **auditado no Windows real do Victor** (WSL 2.0 / 3.0.5, kernel 6.18): `preparar-wsl` em 5,6 s (tar conferido com o .sha256 oficial), `doutor` antes "não existe" e depois "pronta"; isolamento 6/6 (Python e Node 42; sem drvfs em `/mnt/c`; interop bloqueado mesmo como root; só `lo` no namespace, `SEM_REDE`; uid 1000 sem capabilities, NoNewPrivs). A auditoria achou o bug do loop infinito voltar `morto: false`; corrigido no #63 e conferido no mesmo PC: **wsl 12 casos ok e wasm 12 casos ok** em `tests/executores.rs`, loops de Python e JS voltam `codigo_saida 9, morto: true` em 2,1 s. Risco baixo anotado: `/mnt/wsl` visível (sockets do Docker Desktop recusam uid 1000 com EACCES). Rust: ok |
| 17.7 | Escolha e aviso | ✅ | #60 | resultado diz `executor: …`; `import numpy` só com WASM → erro claro com o que fazer; `ModuleNotFoundError` ganha dica; Bash sem executor → motivo de cada um | `wasm_explica_o_que_nao_roda`, `media_com_python_sem_docker`. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.8 | Diagnóstico | ✅ | #60 | `zylos-cli doutor` (texto e `--format json`), `GET /api/v1/sistema/executores` | rodados de verdade: doutor listou docker/podman/wsl/wasm com motivo e como ligar; rota respondeu no gateway em 127.0.0.1:18080. local (Linux): build + `cargo test` + execução real. Rust: ok |
| 17.9 | Arquivos de entrada e saída | ✅ | #60 | artefatos iguais para todos os executores (`retrato` antes/depois), `ZYLOS_CODIGO_MAX_ARTEFATO_MB`, nada sobra em `.zylos/` | caso 3 dos 12 em cada executor e verificação de sobras; `media.txt` volta como artefato. local (Linux): build + `cargo test` + execução real. Rust: ok |

**Aceite da fase F17** (auditoria com build, testes e execução real):

- [ ] Windows sem Docker: "média com Python" funciona de ponta a ponta — gateway real só com WASM (`ZYLOS_CODIGO_EXECUTORES=wasm`) + bot com provedor falso: "calcule a média…" → `executor: wasm`, `media = 18`, runtime baixado na hora; no Windows, o job `executores-windows` roda os casos sem Docker. **Falta no desktop** (depende do F19)
- [x] `zylos-cli doutor` explica cada executor — rodado: motivo e "como ligar" para cada um (#60)

### F18 — Estado persistente e gateway servindo o cockpit

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 18.1 | Diretório de dados único | ⬜ | — | — | — |
| 18.2 | Trocar todos os `":memory:"` | ⬜ | — | — | — |
| 18.3 | Migrações versionadas | ⬜ | — | — | — |
| 18.4 | Backup e restauração | ⬜ | — | — | — |
| 18.5 | Gateway serve o cockpit | ⬜ | — | — | — |
| 18.6 | Cabeçalhos de segurança para o cockpit servido | ⬜ | — | — | — |
| 18.7 | Encerramento limpo | ⬜ | — | — | — |
| 18.8 | Saúde detalhada | ⬜ | — | — | — |

**Aceite da fase F18** (auditoria com build, testes e execução real):

- [ ] Sem `:memory:` no gateway fora de testes
- [ ] `http://localhost:3000/` no gateway puro mostra o cockpit

### F19 — App desktop completo

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 19.A1 | Remover a interface SolidJS e apontar para o cockpit | ✅ | #59 | App SolidJS, package.json/Vite/TS e `crates/zylos-desktop` apagados; `frontendDist = ../../zylos-cockpit/dist`, `beforeBuildCommand` = `trunk build --release` | `cargo tauri build --bundles deb` gerou `Zylos_1.0.0_amd64.deb`; instalado com dpkg, `/usr/bin/zylos-desktop` abriu o cockpit Leptos (print). Rust: ok |
| 19.A2 | Estado sem Mutex global | ✅ | #59 | `estado.rs` sem Mutex global; `gateway.rs` com `std::sync::RwLock` em trechos curtos | teste `vinte_status_em_paralelo_nao_fazem_fila`: 20 `status` com gateway de 2 s terminam em < 5 s (rodou em ~2 s). Rust: ok |
| 19.A3 | Ciclo de vida do sidecar | 🟡 | #59 | `gateway.rs`: porta livre a partir de 3917 gravada em `desktop.json`, cwd/`ZYLOS_DADOS` = pasta de dados, stdout/stderr → `logs/gateway.log` (gira 10 MB) e memória, espera health 20 s, reinício 1/2/4/8/30 s, aviso após 3 quedas (bandeja + notificação), encerramento: rota F18.7 → SIGINT → mata em 10 s; Windows: `CREATE_NO_WINDOW` + Job Object `KILL_ON_JOB_CLOSE`; Linux: `PR_SET_PDEATHSIG`. Gateway: teto de encerramento (SSE prendia o Ctrl+C para sempre) | Linux, app real: kill -9 no gateway → novo pid pronto em 1,5 s e o cockpit reconectou (`active_streams: 1`); Ctrl+Q → app saiu em 4,2 s, nenhum `zylos-gateway` rodando; kill -9 no desktop → gateway sumiu em 3,8 s. 8 testes de ciclo de vida contra processo real (`--features teste`). **Falta:** Job Object conferido num Windows de verdade (vai no 19.F2) e a rota `POST /sistema/encerrar` (F18.7). Token de processo fica para o 19.D3. Rust: ok |
| 19.A4 | Usar gateway já em execução | 🟡 | #59 | Origem `Externo` (só vigia, nunca encerra); `desktop.json` `gateway_remoto {url, token}`; detecção de `~/.zylos/gateway.json` com host local; `ZYLOS_DESKTOP_GATEWAY_URL` para dev | teste `gateway_externo_so_e_vigiado_nunca_encerrado`. **Falta:** tela para configurar (19.C2) e o arquivo escrito pelo serviço (F20). Rust: ok |
| 19.A5 | Instância única | ✅ | #59 | `tauri-plugin-single-instance` como primeiro plugin; segunda abertura mostra e foca a janela | Linux: segunda instância no mesmo bus saiu com código 0 em < 1 s, sem subir outro gateway, e a janela escondida voltou a aparecer. Repasse do deep link fica no 19.B5. Rust: ok |
| 19.A6 | Estado da janela | ✅ | #59 | `tauri-plugin-window-state`; fechar esconde (configurável `fechar_esconde`); sair pela bandeja ou `Ctrl+Q` (cockpit `nativo.rs`) | Linux: WM_DELETE na janela → janela some, app e gateway seguem; `.window-state.json` gravado com 1280x860 e posição; Ctrl+Q fecha tudo. Rust: ok |
| 19.A7 | Tela de erro de partida | ✅ | #59 | `apps/zylos-cockpit/src/nativo.rs`: `PartidaDesktop` (iniciando / cockpit / erro com causa, fim do log, "Tentar de novo", "Abrir pasta de logs") | Linux, app real com gateway que sai com erro: tela de erro mostrou a causa e as 3 tentativas no log (print); trocado o binário e clicado "Tentar de novo" → cockpit abriu. Botão "Gerar diagnóstico" entra com o 19.E3. Rust: ok |
| 19.B1 | Bandeja de verdade | ⬜ | — | — | — |
| 19.B2 | Ouvir o gateway | ⬜ | — | — | — |
| 19.B3 | Notificação de aprovação com ação | ⬜ | — | — | — |
| 19.B4 | Outras notificações | ⬜ | — | — | — |
| 19.B5 | Deep links | ⬜ | — | — | — |
| 19.B6 | Pergunta rápida | ⬜ | — | — | — |
| 19.B7 | Arrastar e soltar arquivos | ⬜ | — | — | — |
| 19.B8 | Pasta de trabalho local | ⬜ | — | — | — |
| 19.B9 | Chaves no cofre do sistema | ⬜ | — | — | — |
| 19.B10 | Iniciar com o sistema | ⬜ | — | — | — |
| 19.B11 | Menu da aplicação e atalhos | ⬜ | — | — | — |
| 19.C1 | Assistente inicial no cockpit | ⬜ | — | — | — |
| 19.C2 | Preferências | ⬜ | — | — | — |
| 19.C3 | Importar configuração existente | ⬜ | — | — | — |
| 19.D1 | CSP real | ⬜ | — | — | — |
| 19.D2 | Capabilities mínimas | ⬜ | — | — | — |
| 19.D3 | Token local | ⬜ | — | — | — |
| 19.D4 | Assinatura de código no Windows | ⬜ | — | — | — |
| 19.D5 | macOS e Linux | ⬜ | — | — | — |
| 19.E1 | Atualizador assinado | ⬜ | — | — | — |
| 19.E2 | Atualização segura do gateway | ⬜ | — | — | — |
| 19.E3 | Diagnóstico | ⬜ | — | — | — |
| 19.E4 | Logs | ⬜ | — | — | — |
| 19.E5 | Metadados do pacote | ✅ | #59 | `productName` Zylos, `identifier` dev.zylos.desktop, `homepage` do repositório real, `upgradeCode` novo (`c388fbd8-...`, nunca trocar), ícones completos com `icon.icns` gerados por `cargo tauri icon`, versão do workspace | `cargo tauri build --bundles deb` → `Zylos_1.0.0_amd64.deb` com `zylos-desktop` e o sidecar `zylos-gateway` em `/usr/bin`. Rust: ok |
| 19.E6 | Instalador NSIS | ⬜ | — | — | — |
| 19.E7 | Sidecar e cockpit no pacote | ⬜ | — | — | — |
| 19.E8 | Windows ARM64 | ⬜ | — | — | — |
| 19.F1 | Desktop no CI | 🟡 | #59 | Job `desktop` no `ci.yml` em `ubuntu-latest` e `windows-latest`: clippy `-D warnings` e testes com `--features teste`; `--exclude zylos-desktop` (crate apagado) tirado dos outros jobs | Local: clippy limpo e 16 testes passando. **Falta:** CI verde nos dois sistemas e testes de bandeja/deep link com o mock runtime quando esses módulos crescerem. Rust: ok |
| 19.F2 | E2E do app instalado | ⬜ | — | — | — |
| 19.F3 | Teste de atualização | ⬜ | — | — | — |
| 19.F4 | Teste de queda | ⬜ | — | — | — |
| 19.F5 | Medidas | ⬜ | — | — | — |
| 19.G1 | Ferramentas `computador.*` | ⬜ | — | — | — |
| 19.G2 | Modo assistido | ⬜ | — | — | — |
| 19.G3 | Regras | ⬜ | — | — | — |

**Aceite da fase F19** (auditoria com build, testes e execução real):

- [ ] Windows limpo: instalar sem admin, assistente, pergunta com busca + Python (WASM) em streaming
- [ ] Aprovação vira notificação; aprovar retoma
- [ ] Fechar janela mantém agente; bandeja mostra trabalhando/ok
- [ ] Sair não deixa processo órfão (E2E)
- [ ] Versão nova detectada e instalada sem perder dados
- [ ] Instalador assinado (depende de custo — ver decisão 2)
- [ ] Testes do Bloco F no CI

### F20 — Daemon real (serviço do sistema)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 20.1 | Supervisor | ⬜ | — | — | — |
| 20.2 | Serviço do Windows | ⬜ | — | — | — |
| 20.3 | systemd e launchd | ⬜ | — | — | — |
| 20.4 | Rotação de log | ⬜ | — | — | — |
| 20.5 | Remover o que é casca | ⬜ | — | — | — |
| 20.6 | Atualização coordenada | ⬜ | — | — | — |
| 20.7 | CLI | ⬜ | — | — | — |

**Aceite da fase F20** (auditoria com build, testes e execução real):

- [ ] Windows: `zylos-daemon instalar` + reboot → gateway de pé sem login; desktop conecta nele

### F21 — SOAR real

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 21.1 | Avaliador de condições | ⬜ | — | — | — |
| 21.2 | Webhook ligado ao executor | ⬜ | — | — | — |
| 21.3 | Passos que chamam o agente | ⬜ | — | — | — |
| 21.4 | Avaliar fundir com Fluxos | ⬜ | — | — | — |
| 21.5 | Chave de auditoria no cofre | ⬜ | — | — | — |
| 21.6 | Painel com dados reais | ⬜ | — | — | — |
| 21.7 | Playbooks de exemplo | ⬜ | — | — | — |

**Aceite da fase F21** (auditoria com build, testes e execução real):

- [ ] Webhook de teste → incidente, execução do playbook, passo do agente e evidência assinada no cockpit

### F22 — Memória semântica local (ONNX)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 22.1 | Embeddings ONNX locais | ⬜ | — | — | — |
| 22.2 | Índice vetorial | ⬜ | — | — | — |
| 22.3 | Busca híbrida | ⬜ | — | — | — |
| 22.4 | Fatiamento melhor | ⬜ | — | — | — |
| 22.5 | Memória do agente usa o mesmo motor | ⬜ | — | — | — |
| 22.6 | Conjunto de avaliação de 200 perguntas | ⬜ | — | — | — |
| 22.7 | Citações no chat | ⬜ | — | — | — |
| 22.8 | Reindexação incremental | ⬜ | — | — | — |

**Aceite da fase F22** (auditoria com build, testes e execução real):

- [ ] ≥ 85% top-5 em 200 perguntas no CI com modelo local
- [ ] Aba Documentos sem 404, coleções reais

### F23 — Cockpit sem casca

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 23.1 | Inventário das abas | ⬜ | — | — | — |
| 23.2 | Consertar as três conhecidas | ⬜ | — | — | — |
| 23.3 | Reduzir as abas | ⬜ | — | — | — |
| 23.4 | Teste de navegador por aba | ⬜ | — | — | — |
| 23.5 | Remover simulação | ⬜ | — | — | — |
| 23.6 | Acessibilidade | ⬜ | — | — | — |
| 23.7 | Desempenho | ⬜ | — | — | — |
| 23.8 | i18n completa | ⬜ | — | — | — |
| 23.9 | Rastro visual estilo LangSmith | ⬜ | — | — | — |

**Aceite da fase F23** (auditoria com build, testes e execução real):

- [ ] Todas as abas passam no teste de navegador sem erro de console nem requisição falha

### F24 — Destino dos crates órfãos

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 24.1 | Confirmar órfãos com `cargo tree -i` / `cargo udeps` | ⬜ | — | — | — |
| 24.2a | Ligar: egress, vault, independent-verifier, audit-log, router, panel, browser-persistent, hermes-adapter | ⬜ | — | — | — |
| 24.2b | Fundir: hitl, ag-ui, model-config, task-durability, templates, spaces, learn/cerebelo, docker→sandbox | ⬜ | — | — | — |
| 24.2c | Arquivar: bot-system, core, proof, resolver, a2m, brief/triage se sem uso (mover para `arquivo/crates/`) | ⬜ | — | — | — |
| 24.3 | Teste de arquitetura: nenhum crate do workspace sem dono | ⬜ | — | — | — |
| 24.4 | Atualizar PROJECT_STRUCTURE.md e ARCHITECTURE.md | ⬜ | — | — | — |

**Aceite da fase F24** (auditoria com build, testes e execução real):

- [ ] Nenhum crate órfão; tempo de build limpo medido antes e depois

### F25 — Superioridade sobre os concorrentes

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 25.1a | crawl4AI: login/sessões, XPath, rolagem/cliques, esquema JSON, filtro BM25+embedding, deep crawl; benchmark 50 páginas reais | ⬜ | — | — | — |
| 25.1b | langflow: blocos automáticos do registro, passo a passo, playground, fluxo como API; importar 10 fluxos e rodar 8 | ⬜ | — | — | — |
| 25.1c | langgraph: API de grafo explícita, time-travel na UI, store de longo prazo, streaming de estado; 5 exemplos oficiais | ⬜ | — | — | — |
| 25.1d | deepagents: subagentes com contexto isolado, FS virtual com instantâneos, pesquisa profunda citada (20 fontes) | ⬜ | — | — | — |
| 25.1e | langsmith/smithtune: otimizador de prompt (+10 pts em 50 casos), minerador de skills, comparação de experimentos, CLI com paridade, export OTLP/Langfuse/Phoenix | ⬜ | — | — | — |
| 25.1f | vercel/sandbox: API pública `/sandboxes` + SDK Rust/TS, cotas, URL de pré-visualização (< 5 s com Docker) | ⬜ | — | — | — |
| 25.1g | maestro: gravação de fluxo, asserções visuais, paralelo, relatório com vídeo; iOS via simctl (por último) | ⬜ | — | — | — |
| 25.1h | paperclip/agency-agents/ruflo: catálogo curado, contratar persona em 1 clique, hooks de ciclo de vida, relatório semanal; empresa de 5 agentes cumpre meta | ⬜ | — | — | — |
| 25.1i | ecc: AGENTS.md/CLAUDE.md lidos pelo agente de código, hooks pré-commit, skills de código; 10 tarefas | ⬜ | — | — | — |
| 25.1j | CopilotKit/OpenMausBot: teste com cliente CopilotKit oficial, pacote `@zylos/agui`, STATE_DELTA do cliente | ⬜ | — | — | — |
| 25.1k | AnyModelBot/grok-bot: `zylos-router` ligado, Discord e WhatsApp nativos, cache de prompt com telemetria | ⬜ | — | — | — |
| 25.1l | grok-build: diff revisável, testes no sandbox, laço testa-corrige, delegação; 7 de 10 bugs semeados | ⬜ | — | — | — |
| 25.1m | rerun: visualizador de capturas/séries por passo, linha do tempo navegável (20 capturas) | ⬜ | — | — | — |
| 25.1n | hallmark, raven e demais: reler README e encaixar | ⬜ | — | — | — |
| 25.2 | Eficiência de tokens: tokens por tarefa ≤ LangGraph | ⬜ | — | — | — |
| 25.3 | Celular: PWA + pareamento por QR, aprovar pelo celular | ⬜ | — | — | — |

**Aceite da fase F25** (auditoria com build, testes e execução real):

- [ ] Cada linha da tabela 25.1 com seu aceite mensurável cumprido
- [ ] Tokens por tarefa ≤ LangGraph
- [ ] Aprovar pelo celular

### F26 — Qualidade, segurança e release 2.0

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 26.1 | Modelo de ameaças atualizado | ⬜ | — | — | — |
| 26.2 | Fuzzing | ⬜ | — | — | — |
| 26.3 | Testes de propriedade | ⬜ | — | — | — |
| 26.4 | Revisão de segurança dirigida | ⬜ | — | — | — |
| 26.5 | Várias réplicas (modo servidor) | ⬜ | — | — | — |
| 26.6 | SBOM e proveniência | ⬜ | — | — | — |
| 26.7 | Benchmarks de novo | ⬜ | — | — | — |
| 26.8 | Documentação | ⬜ | — | — | — |
| 26.9 | Release 2.0 | ⬜ | — | — | — |

**Aceite da fase F26** (auditoria com build, testes e execução real):

- [ ] Métricas da seção 7 do plano batidas
- [ ] Release 2.0 só com CI verde

### F27 — Interoperabilidade (MCP, agentes de código, ACP, A2A)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 27.1 | Núcleo MCP compartilhado | ⬜ | — | — | — |
| 27.2 | Transporte stdio | ⬜ | — | — | — |
| 27.3 | Ferramentas que pedem aprovação também | ⬜ | — | — | — |
| 27.4 | Bots como ferramentas | ⬜ | — | — | — |
| 27.5 | Recursos e prompts | ⬜ | — | — | — |
| 27.6 | Identidade no MCP | ⬜ | — | — | — |
| 27.7 | Ligar o `zylos-hermes-adapter` | ⬜ | — | — | — |
| 27.8 | Trait `AgenteExterno` | ⬜ | — | — | — |
| 27.9 | Claude Code | ⬜ | — | — | — |
| 27.10 | Codex CLI | ⬜ | — | — | — |
| 27.11 | Antigravity e outros | ⬜ | — | — | — |
| 27.12 | Ferramentas `codigo.delegar_*` | ⬜ | — | — | — |
| 27.13 | "Assinatura como cérebro" | ⬜ | — | — | — |
| 27.14 | Detecção e diagnóstico | ⬜ | — | — | — |
| 27.15 | ACP como agente (núcleo: `zylos-acp`, `zylos acp`, initialize/authenticate) | ⬜ | — | — | — |
| 27.16 | ACP como cliente (núcleo; fichas Claude Code, Codex, Gemini CLI) | ⬜ | — | — | — |
| 27.17 | A2A como servidor | ⬜ | — | — | — |
| 27.18 | A2A como cliente | ⬜ | — | — | — |
| 27.19 | Ponte para AG-UI | ⬜ | — | — | — |
| 27.20 | Sessões ACP (new, load, cancel, set_mode) | ⬜ | — | — | — |
| 27.21 | Turno de prompt ACP (blocos de conteúdo, session/update, plan, diffs) | ⬜ | — | — | — |
| 27.22 | Permissões ACP = aprovação do F15 (regras, evidência) | ⬜ | — | — | — |
| 27.23 | Arquivos e terminal do editor como backend das ferramentas | ⬜ | — | — | — |
| 27.24 | Servidores MCP vindos do editor | ⬜ | — | — | — |
| 27.25 | Cliente ACP servindo fs/terminal/permissão do agente externo | ⬜ | — | — | — |
| 27.26 | Agentes ACP como subagentes e como cérebro (`lingua = "agente_acp"`) | ⬜ | — | — | — |
| 27.27 | Configuração dos editores (Zed, JetBrains, Neovim, Emacs) e `docs/acp.md` | ⬜ | — | — | — |
| 27.28 | Conformidade ACP (cliente e agente falsos em Rust, ida e volta) | ⬜ | — | — | — |

**Aceite da fase F27** (auditoria com build, testes e execução real):

- [ ] `claude mcp add zylos -- zylos mcp`: Claude Code chama bot e ferramenta com aprovação
- [ ] Bot delega correção ao Claude Code com diff aprovado
- [ ] Bot com `lingua = "agente_cli"` responde sem chave
- [ ] Zed abre o zylos por ACP; permissão registrada no livro
- [ ] No Zed, o zylos edita arquivo não salvo com diff inline e roda comando no terminal do Zed
- [ ] Bot delega ao Claude Code, Codex e Gemini CLI pelo ACP, com as permissões virando aprovações do zylos

### F28 — Provedores locais e integrações abertas

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 28.1 | Chave opcional | ✅ | #57 | `provedores.rs` (`nome_chave: Option`), `chaves.rs` (`Segredo::nenhum`), `linguas.rs` (`por_chave`); teste `ficha_sem_chave_vai_sem_authorization`; e2e: nenhum pedido ao servidor local levou `Authorization` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.2 | `http://` na rede interna | ✅ | #57 | `conferir_endereco`, `ip_interno`, `cliente_para` (DNS conferido e preso, sem proxy); testes `rede_interna_so_com_opt_in`, `nome_interno_que_resolve_para_fora_e_recusado`; e2e: `fora.lan`→8.8.8.8 recusado, 192.168.0.10 sem opt-in = 422, aviso na API e no CLI | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.3 | Capacidades do modelo | ✅ | #57 | campos na ficha e `suporta_ferramentas` no `bot.toml`; sondagem `eco` guardada por endereço/modelo (`cerebro.rs`); `janela_contexto` limita a compactação; e2e: `sondagens` = `texto` em `GET /provedores` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.4 | Modo sem ferramentas nativas | ✅ | #57 | `zylos-agente/src/ferramentas_texto.rs` (validação pelo esquema, 1 conserto); teste `modelo_sem_tool_calling_usa_matematica_por_texto`; e2e: bot `calc` respondeu 403 por texto. Benchmark real (exemplo 09, PC do Victor, 4309d66, sem `tools` no pedido): GLM-5.3-Flash 10/10 e DeepSeek-V4.1-Flash 8/10 por texto; DeepSeek 10/10 nativo. Antes do lembrete no pedido (#64) davam 5/10 e 7/10 | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.5 | Descoberta automática | ✅ | #57 | `descoberta.rs`, `GET /provedores/descobrir`, `POST /provedores`, `zylos-cli provedores descobrir --rede --adicionar`; teste `descoberta_acha_servidor_local_e_da_rede`; e2e: achou o servidor local. Sem mDNS (decisão registrada no módulo) | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.6 | Mais línguas compatíveis | ✅ | #57 | fichas de fábrica vllm, llamacpp, jan, localai, groq, together, mistral, gemini, openrouter; `docs/provedores-locais.md`; teste `de_fabrica_com_enderecos_completos` | build + clippy -D warnings + 544 testes ok + execução real gateway/CLI (2026-11-29); Rust: ok |
| 28.7 | `http.requisitar` | ⬜ | — | — | — |
| 28.8 | Importar OpenAPI | ⬜ | — | — | — |
| 28.9 | Ligar o Composio | ⬜ | — | — | — |
| 28.10 | Testar integração | ⬜ | — | — | — |

**Aceite da fase F28** (auditoria com build, testes e execução real):

- [ ] Ollama em outro PC da rede sem chave, pelo assistente (fluxo auditado na nuvem com servidor que imita o Ollama; falta confirmar com um Ollama real no PC do Victor)
- [x] Modelo sem tool calling usa matematica.* em 8/10: exemplo 09 com `suporta_ferramentas = false` (o pedido vai sem `tools`), GLM-5.3-Flash 10/10 e DeepSeek-V4.1-Flash 8/10 pela GhostCLI no PC do Victor (2026-11-30, 4309d66). Falta repetir com um modelo local pequeno no Ollama.
- [ ] API sem MCP vira ferramenta via OpenAPI sem código

---

## Log cronológico

### 2026-11-29 — Início

- Trackrecord criado a partir de `docs/PLANO-100.md`. CI do `master` (`caf7c22`, PR #55) em andamento no momento da criação.

- PR #56 (trackrecord) com CI verde e mergeado (`e801bf2`).

### 2026-11-29 — F13 lote 1 (PR #58): Windows, Docker e caos

- 13.2: testes de Docker pulam com mensagem e viram falha com `ZYLOS_EXIGIR_DOCKER=1`. 21 cenários E2E de `tests/zylos-e2e` (E.2.1 a E.2.20 e o "benchmark final") apagados: estavam todos `#[ignore]` e chamavam rotas que o gateway não tem (`/api/v1/hitl/*`, `/api/v1/tasks`, `/api/v1/sandbox/*/execute`...). O que prometiam fica com F15, F17, F21, F22 e os testes de caos.
- 13.8: testes de caos com o binário real. Os testes acharam três bugs, corrigidos no mesmo PR (ver linha 13.8).
- Auditoria local: `cargo test -p zylos-gateway -p zylos-e2e -p zylos-sandbox -p zylos-agente` verde; clippy `-D warnings` limpo nos crates tocados.

### 2026-11-29 — Regra "tudo em Rust"

- O Victor lembrou que o sistema é todo em Rust. Virou a regra 7 do trackrecord, com as exceções escritas, e a tarefa 13.10. Levantamento no `master`: todo o runtime (apps e crates) já é Rust; fora dele há o protótipo SolidJS do desktop (5 `.tsx`, 2 `.ts`, sai no F19), 2 arquivos JS de carga do cockpit (exceção b), 8 scripts Python de skills (exceção a), 6 scripts de benchmark (exceção c, menos o `modelo_falso.py`, que vira Rust) e 5 scripts de desenvolvimento (13.10). Os testes novos do F13 (caos, exemplos) são Rust.

### 2026-11-29 — F13 lote 2 e parte do 3 (PR #58)

- Exemplos (13.4), tabela de estado (13.6), detector de simulação e regra 7 em teste Rust (13.5), `cargo deny` bloqueando (13.9) e workflow noturno com modelo real (13.7).
- O job novo do Windows achou 2 bugs reais, corrigidos: origin local com `\` no `github.abrir_pr` e pasta não canonizada no `documentos.importar`.
- `cargo deny` achou 6 avisos: 3 resolvidos com `cargo update`, 3 viraram exceções com motivo; o do SQLite virou a tarefa 13.11.
- Falta no F13: 13.10 (scripts Python/JS para Rust) e 13.11 (migração do sqlx).

### 2026-11-29 — CI do PR #58 (run 239, 387ebc7)

- 16 de 17 jobs verdes: Check, MSRV, Clippy, Rustfmt, Test Suite, Test Docker, caos, Exemplos, cargo deny, Imagem Docker, WASM, E2E, Build Release, Docs, Cobertura.
- Windows falhou em 6 testes, todos por "Image pull failed": o Docker do runner Windows roda contêineres Windows. Correção em 75c40d4: os testes só usam Docker quando ele roda contêineres Linux; senão pulam com mensagem.
- Depois do merge do F28A (PR #57) no PR: os 5 testes de caos falharam em Linux, Windows e cobertura. Causa: a sondagem de ferramentas do F28A só aceitava suporte nativo se o modelo chamasse exatamente a `eco`; um provedor com tool calling que escolhe outra ferramenta caía no modo texto e nunca via o resultado. Corrigido em `cerebro.rs` (qualquer chamada nativa prova o suporte) com teste `sondagem_aceita_chamada_nativa_de_outra_ferramenta`.

### 2026-11-29 — F28A (PR #57)

- 28.1 a 28.6 entregues e auditadas: clippy `-D warnings` limpo nos 5 pacotes tocados; `cargo test` de zylos-pensar, zylos-agente, zylos-gateway, zylos-cli e zylos-e2e: 544 testes, 0 falhas.
- Execução real: gateway + CLI contra servidor que imita o Ollama sem ferramentas (400 "does not support tools"); descoberta, gravação da ficha `ollama-sala.lan` com `rede_interna`, bot respondendo 403 por ferramentas por texto, recusa de `fora.lan`→8.8.8.8 e 422 sem opt-in.
- Pendências: benchmark 8/10 com modelo pequeno real e Ollama real em outro PC (registro do Ollama e Hugging Face bloqueados no ambiente de nuvem). Status geral da fase segue 🔵 até F28B.

### 2026-11-29 — F17 (execução de código sem Docker)

- Escada de executores (`docker`, `podman`, `wasm`; `wsl` como ferramenta com aprovação). Os mesmos 12 casos passaram no WASM, no Docker e no Podman reais; gateway real só com WASM respondeu "média = 18" a um bot. 17.6 (WSL) entregue, auditoria pendente num Windows com WSL. Decisão: WSL fora da escada padrão por ter isolamento fraco; vira `codigo.executar_wsl` (pede aprovação), ou entra na escada se o usuário puser `wsl` em `ZYLOS_CODIGO_EXECUTORES`. Rust: ok (Python e JS em WASM são código convidado). PR #60.

### 2026-11-29 — PR #58 mergeado (run 251, f573deb)

- 20 de 20 jobs verdes; merge em `1ac21d8`. 13.1 a 13.6, 13.8 e 13.9 viram ✅. O 13.7 fica 🟡 até o noturno rodar com os segredos (ou terminar com o aviso).
- Antes do verde, o CI achou mais 4 problemas, corrigidos no PR: o Docker Hub anônimo respondia 429 aos 4 testes que puxavam `alpine:3.19` ao mesmo tempo (agora o job baixa antes, com espelho); dois cenários de caos em paralelo recebiam a mesma porta e um conversava com o gateway do outro (portas registradas e subida que confere o processo); o `docs/ferramentas.md` gerado no Windows tinha `codigo.executar_wsl` e o do Linux não (a referência documenta sempre); e o Chrome do runner Windows passou dos 20 s para abrir (limite de 60 s e erro imediato se o processo sair).
- O merge do F17 (#60) no PR trocou o `sistema_dos_conteineres` pelo `os_type` do master e os testes Docker de `codigo.executar` pelos de WASM.

### 2026-11-30 — F14 no PR #64

- 14.1 a 14.10 rebaseados sobre o master `1ac21d8`; um PR só com commits separados por bloco (egress, depois livro). Auditoria local verde (ver linhas). Fora do escopo e anotado: o `zylos-desktop` tem um import não usado no Linux (fica fora do CI; vai com o F19).

### 2026-11-29 — F19 lote 1: casca Tauri com o cockpit e gateway embutido (#59)

- App desktop reconstruído: Tauri v2 em Rust com o cockpit Leptos como interface única; SolidJS, `package.json`, Vite, TypeScript e o crate `zylos-desktop` (4.653 linhas de tipos sem uso) apagados. Build sem Node (`trunk` + `cargo tauri`); `release.yml` trocado de `npx tauri` para `cargo tauri`.
- Gateway: origens do Tauri (`tauri://localhost`, `http(s)://tauri.localhost`) aceitas pela trava "só desta máquina" e pelo CORS; teto no encerramento (as conexões SSE prendiam o Ctrl+C para sempre).
- Auditoria: app aberto num Xvfb com o gateway real e um provedor falso; o chat respondeu "Dá 42." chamando `matematica.calcular`; queda do gateway, segunda instância, fechar janela, Ctrl+Q, kill -9 do desktop e tela de erro conferidos (detalhes nas linhas 19.A*). Prints em `f19-desktop/` na pasta do projeto.
- Assinatura de código continua sem compra (decisão 2): nada neste lote depende dela.

### 2026-11-29 — F17: auditoria do WSL no Windows real (17.6)

- Rodado no PC do Victor (Windows, WSL 2, numa worktree separada do master): `cargo build -p zylos-cli --release` ok, `zylos-cli sandbox preparar-wsl` instalou a distro `zylos-sandbox`, `zylos-cli doutor` passou de "não existe" para "pronta". Isolamento 6/6.
- Bug encontrado e corrigido (#63): com `exec timeout -s KILL`, o `wsl.exe` devolve 9 e o executor não marcava a execução como morta. Agora 9 e 137 contam como morto; o WSL entrou em `tests/executores.rs` e passou os 12 casos no mesmo PC.
- Fora da F17, anotado: 10 testes de `screen_share` falham no Windows por usarem `Command::new("echo")`.
- Falta só o aceite "média com Python no desktop", que depende do F19. Rust: ok.

### 2026-11-30 — 13.10 (tudo em Rust, PR #61)

- Scripts de desenvolvimento viraram o crate `xtask`; o provedor falso do benchmark virou o exemplo `modelo_falso` do `zylos-e2e`. `write_readmes.py` e `add_inline_docs.py` apagados. Nenhuma linha `PENDENTE 13.10` sobra em `NAO_RUST_PERMITIDO`; fica só a do desktop (19.A1).
- Achado: 5 ícones usados no cockpit não estavam no subconjunto da fonte e apareciam em branco. O teste `icones_do_codigo_estao_na_lista` pega isso daqui em diante.

### 2026-11-30 — ACP completo entra no F27

- O Victor pediu o ACP além do MCP. O plano (`docs/PLANO-100.md`, F27C) passou a ter o ACP nos dois sentidos, em Rust (`crates/zylos-acp`): o zylos como agente dentro do Zed e de outros editores (27.15, 27.20 a 27.24) e como cliente de Claude Code, Codex e Gemini CLI (27.16, 27.25, 27.26), mais configuração dos editores (27.27) e conformidade (27.28). Nove tarefas novas (189 → 198); F27 estimado em 16 a 21 dias. Nada implementado ainda.


### 2026-11-30 — Noturno com modelos reais (13.7) e F14 auditado

- O noturno rodou com OpenAI, Anthropic e os 5 modelos da GhostCLI. A primeira causa de falha era nossa e foi corrigida: os segredos postos pelo PowerShell chegavam com BOM e a OpenAI recusava com 401 (a leitura da chave e o noturno agora tiram BOM e CR/LF). Depois disso o código chega aos provedores, e eles recusam por conta: OpenAI sem créditos (429 `credit_balance_exhausted`), Anthropic sem créditos (400) e GhostCLI com a chave presa a IPs autorizados (403 para o IP do runner). Precisa do Victor.
- Modo por texto (28.4) com modelos reais forçados a ele: as respostas vazias eram o limite de 120 s (GhostCLI lenta), e os erros restantes eram contas de cabeça, porque o DeepSeek raciocinava "No tools listed; just answer" (o provedor põe um sistema próprio por cima do nosso). Correção no #64: lembrete curto do formato no pedido do usuário e 240 s por conta no exemplo 09. GLM-5.3-Flash foi de 5/10 a 10/10 e DeepSeek de 7/10 a 8/10.
- 13.10 auditado depois do merge do #61 no #64. F14: 9 de 10 ✅ pelo CI run 270 (4309d66, 18 de 18 jobs); o 14.8 espera a conferência visual da aba no navegador.
