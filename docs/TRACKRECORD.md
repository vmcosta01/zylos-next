# TRACKRECORD — Plano zylos 100% (F13 a F28)

**Plano:** [docs/PLANO-100.md](./PLANO-100.md) (cópia fiel de `analises/plano-zylos-100-2026-11-29.md`)
**Início:** 2026-11-29 · **Base:** `master` em `caf7c22` (v1.0.0 + PR #55)
**Status geral:** 🟡 EM ANDAMENTO — 56 de 198 tarefas auditadas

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
| 2 | Assinatura de código | **Nenhuma compra.** Assinatura fica configurável por segredos no `release.yml` (Azure Trusted Signing ou certificado); sem segredo, o build sai sem assinar e com aviso. **Decisão do Victor (2026-11-29):** o aviso do SmartScreen fica, porque por enquanto o sistema é só para uso dele; 19.D4 sai do escopo até isso mudar |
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
| Certificado ou Azure Trusted Signing | Instalador sem aviso do SmartScreen (19.D4) | dispensado pelo Victor em 2026-11-29 (decisão 2); o caminho por segredos continua pronto para quando quiser |
| Par de chaves do atualizador Tauri (`TAURI_SIGNING_PRIVATE_KEY`) | Atualização automática assinada (19.E1) | par gerado em 2026-11-30, chave pública no `tauri.conf.json`; falta o Victor salvar a privada (entregue em `f19-desktop/`) como segredo do repositório e apagar o arquivo |
| Conta Apple Developer | macOS assinado/notarizado (19.D5) | não comprado |
| Tag `v2.0.0` | Release 2.0 (26.9) — a sessão não consegue enviar tags | no fim |
| Testes manuais no PC (Claude Code, Codex, Zed reais) | Aceites do F27 | no fim do F27 |

## Frentes de trabalho

| Frente | Fases | Thread | Estado |
|---|---|---|---|
| Caminho crítico | F13 → F14 → F15 → F16 → F18 → F26 | Executar plano zylos 100% com trackrecord | ativo (F13: falta 13.11; F14: 9 de 10 no #64, falta a conferência visual do 14.8) |
| Provedores e integrações | F28A agora; F28B depois do F14 | Ligar provedores de IA local sem restrições | F28A mergeado (#57); F28B aguarda F14 (#64) |
| Execução sem Docker | F17 | Executar código sem Docker no Windows | F17 no PR #60; 17.6 auditada no Windows com WSL (#63); aceite no desktop depende do F19 |
| Memória semântica | F22 | Memória semântica local (F22) | 88% no top 5 confirmado no CI; PR #62 |
| Desktop | F19 (Blocos A, B, C, E primeiro; o que depende de F15/F17/F18 liga quando chegar) | F19 desktop | lote 1 no #59; lotes 2 a 5 no #67 |
| Próximas (abrir quando as dependências fecharem) | F27A (após F16), F20 (após F18), F21 (após F15), F23 (após F18), F24, F25, F27B/C | — | — |

## Resumo por fase

| Fase | Tarefas | ✅ | Status | PRs |
|---|---|---|---|---|
| F13 Fundação contínua | 11 | 10 | 🔵 | #58, #79 |
| F14 Governança no laço do agente | 10 | 9 | 🔵 | #64 |
| F15 Aprovação única | 9 | 9 | 🔵 | #77, #79, (15.8) |
| F16 Identidade e isolamento por tenant | 9 | 9 | ✅ | #80 |
| F17 Executar código sem Docker | 9 | 9 | 🔵 | #60, #63 |
| F18 Estado persistente e gateway servindo o cockpit | 8 | 8 | ✅ | #82 |
| F19 App desktop completo | 42 | 38 | 🔵 | #59, #67, #68, #70, #72, #75, #81 |
| F20 Daemon real (serviço do sistema) | 7 | 0 | ⬜ | — |
| F21 SOAR real | 7 | 7 | ✅ | #90 |
| F22 Memória semântica local (ONNX) | 9 | 8 | 🔵 | #62 |
| F23 Cockpit sem casca | 9 | 9 | ✅ | #88 |
| F24 Destino dos crates órfãos | 6 | 5 | 🔵 | #86 |
| F25 Superioridade sobre os concorrentes | 16 | 0 | ⬜ | — |
| F26 Qualidade, segurança e release 2.0 | 9 | 0 | ⬜ | — |
| F27 Interoperabilidade (MCP, agentes de código, ACP, A2A) | 28 | 0 | ⬜ | — |
| F28 Provedores locais e integrações abertas | 10 | 6 | 🔵 | #57 |
| F31 Projetos com coordenador (Empresa vira projeto) | 9 | 0 | 🔵 | #84 |
| F30 Code mode (programas que chamam as ferramentas) | 10 | 0 | 🔵 | — |
| F34 Ideias dos repositórios urgentes (02/12) | 25 | 0 | ⬜ | #98 (plano) |
| F32 Lições da rodada de concorrentes de 2026-12-01 | 16 | 0 | ⬜ | #94 (plano) |
| F35 Lições da rodada de concorrentes de 2026-12-02 | 12 | 0 | ⬜ | #94 (plano) |
| **Total** | **271** | **127** | | |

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
| 13.7 | Testes ao vivo noturnos | ✅ | #58 | `.github/workflows/noturno.yml`: 03:00 BRT, OpenAI e Anthropic, roda os 8 exemplos com o modelo real; teto `ZYLOS_TETO_CUSTO_USD` por execução com preço pessimista (15/75 USD/Mtok) e 8 voltas; artefato e comentário no issue "Saúde noturna". Sem segredo ou sem variável de modelo, avisa e fica verde. Run 46573513613 (10 modelos): os dois GLM falharam só no 07 ("limite de 8 passos"): `documentos.buscar` sem `colecao` buscava na coleção `documentos`, vazia, e o modelo repetia a busca. #79: sem coleção, busca em todas as que têm documentos e diz quando não há nenhuma. Run 46579959273 (#79): glm-5.3 passou a fechar os 9 exemplos; glm-5.3-flash por texto falhou no 04 com os argumentos embrulhados duas vezes (`{"argumentos": {"expressao": ...}}`). #79: o modo por texto desembrulha quando o esquema não tem esse campo | local: caminho real auditado com provedor OpenAI local. Desvio do plano: os "40 testes ao vivo" não existiam; os exemplos fazem esse papel. Precisa do Victor: segredos e variáveis `ZYLOS_TESTE_*_MODELO`. Rust: ok (workflow só em shell) Run 46554690461 (PC do Victor, 2026-12-01): build ok com o `-j 1`; 3 de 8 jobs verdes (gpt-6-astra, DeepSeek V4.1 Flash, glm-5.3-flash por texto) e os 8 modelos fizeram 10/10 no exemplo 09. Falhas: teto de US$ 0,10 com preço pessimista nos exemplos 06 e 07 (Hy4, glm-5.3, glm-5.3-flash, MiMo) e recompilação paralela no `cargo run` (sonnet). Corrigido no PR seguinte: teto 0,30, binário já compilado, e os 10 modelos de `GET /v1/models` da GhostCLI.. Fechado em 2026-12-01: run 46595741008 no master (após #79) com os 10 modelos da GhostCLI verdes, inclusive o glm-5.3-flash por texto |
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
| 15.1 | Escolher o tipo canônico | ✅ | #77 | `zylos-approval/src/schema.rs`: `ApprovalRequest` ganhou `tenant`, `dono`, `execucao_id`, `passo`, `hash_equivalencia`, `motivos_json` (`MotivoAprovacao`: risco, egress, custo, regra), `nivel`, `canal_origem` (`CanalAprovacao`) e `decidido_por`. Bancos antigos ganham as colunas no `run_migrations` (índice parcial do hash nos pendentes) | testes `campos_do_tipo_canonico_vao_e_voltam` e `banco_antigo_ganha_as_colunas_novas`; 22 de 22 no crate. Rust: ok |
| 15.2 | Migrar `zylos-hitl` | ✅ | #77 | `zylos-approval/src/politica.rs`: `hash_equivalencia` (SHA-256, tira campos voláteis, ordena chaves), `Nivel` (segurança > equipe > pessoal > revisão automática > padrão), `decidir`, `Resultado` tri-estado, `resultado_http`, `erro_permanente`. `crates/zylos-hitl` saiu do workspace (não tinha usuários) | 5 testes do módulo (hash estável, ordem dos níveis, sem regra vai para pessoa, tri-estado). Rust: ok |
| 15.3 | Migrar `zylos-live-comm::approval` | ✅ | #77 | `approval.rs` virou só `aprovacao_criada(&ApprovalRequest)` e `aprovacao_decidida`, no formato que o cockpit já lê (`ApprovalRequested`, `ApprovalResolved`). Saíram o store em memória, a rota `/approval/resolve` do roteador SSE e o estado em tupla do SSE e do WS | 2 testes dos eventos; testes de SSE e WS sem o store. Rust: ok |
| 15.4 | Uma rota | ✅ | #77, #79 | `GET /aprovacoes?estado=`, `GET /aprovacoes/:id`, `POST /aprovacoes/:id/decidir {decisao, motivo, lembrar}` (admin; `decidido_por` vem do token; decisão com compare-and-set, 409 na segunda, 410 se expirou). Antigas com `Deprecation` e `Link`: `GET /approvals`, `POST /approvals/resolve`, `POST /approval/resolve` (agora no store SQLite) e `POST /execucoes/:id/decidir`. Cockpit (painel HITL e triagem) já usa as novas. #79: as remediações do Sentinela que esperam uma pessoa viram pedidos na caixa única (bot `sentinel`, categoria `deploy` ou `send_message`); decidir em `/aprovacoes/:id/decidir` (ou expirar) decide no gate e executa. `POST /sentinel/remediations/:id/approve\|reject` viraram aliases com `Deprecation` e `Link` para o pedido, e fecham o pedido na caixa; `GET /sentinel/remediations` traz o mapa `aprovacoes`, e o painel do Sentinela no cockpit decide pela rota única | 3 testes de rota (lista, detalhe, decidir, conflito, negar com motivo, aliases com cabeçalhos), teste do `rota_admin`, 2 testes do cockpit. Rust: ok. #79: 2 testes do Sentinela (remediação vira pedido e decidir executa; rota antiga fecha o pedido com cabeçalhos), 1 de rota (decidir o pedido do Sentinela executa a remediação), 1 do cockpit. Rust: ok |
| 15.5 | Regras lembradas | ✅ | #79 | `zylos-approval/src/regras.rs` e `store.rs`: regra com escopo (um bot ou todos, `bot_id = "*"`), alvo (pares que os argumentos precisam ter, ex. `{"repo":"zylos-next"}`), validade (`expira_em`) e criador; revogar marca `revogada_em`/`revogada_por` e mantém o histórico. `POST /aprovacoes/:id/decidir` aceita `lembrar: bot\|sempre`, `alvo` e `validade_dias`; `GET /aprovacoes/regras[?historico=true]`, `POST /aprovacoes/regras/:id/revogar` (admin, autor do token). `/approvals/rules*` viraram aliases com `Deprecation`, e a caixa das execuções usa o alvo com os argumentos da chamada | 3 testes do store (alvo, validade, revogação e reativação, todos os bots, vencida), 1 do alvo, 3 de rota (cria com alvo e validade, aprova só o alvo, revoga, histórico, "sempre", aliases). Rust: ok |
| 15.6 | Expiração e escalonamento | ✅ | #79 | `[aprovacao] prazo_minutos` e `ao_expirar = "negar"\|"parar"` no bot (`zylos-pensar/src/bots.rs`); a caixa grava `expires_at`. A vigia do gateway (`ApprovalsState::iniciar_vigia`, a cada `ZYLOS_APROVACAO_VIGIA_MS`, padrão 5 s) manda `ApprovalReminder` na metade do prazo (uma vez, coluna `lembrete_em`) e, no fim, marca `expired` com "negado por tempo", publica `ApprovalTimeout` e `ApprovalResolved`, e avisa a execução: com `negar` ela recebe a recusa e segue, com `parar` é cancelada. Sobrevive a reinício (o prazo está no banco, não numa tarefa por pedido). Cockpit mostra o lembrete como toast de aviso. `ApprovalStore` em memória usa uma conexão só (antes cada conexão via um banco vazio) | 1 teste do store (lembrete na metade e expira uma vez), 2 da ponte (prazo vira `expires_at`, `parar` cancela, sem política só nega), 1 de rota (lembrete, timeout e resolvido em ordem), 1 do cockpit. Rust: ok |
| 15.7 | Aprovação em lote e por equivalência | ✅ | #79 | `ApprovalStore::grupos_pendentes` e `pendentes_equivalentes`; `GET /aprovacoes/grupos` e `POST /aprovacoes/grupos/:hash/decidir` (admin, mesmo corpo da decisão única; cada pedido recebe evento e aviso à execução; um que outro canal decidiu no meio vai para `falhas`). A caixa das execuções calcula o hash só com bot, ferramentas e argumentos (sem execução e tarefa). O Inbox do cockpit junta os iguais e mostra "N pedidos iguais" com o botão "Aprovar os N" | 1 teste do store (agrupa, ordem das chaves não importa, decidido sai do grupo), 1 da caixa (mesma chamada em execuções diferentes tem o mesmo hash), 1 de rota (lista grupos, aprova os 3, eventos por pedido, 404 e 400), 1 do cockpit, assert do `rota_admin`. Clippy do cockpit em wasm32. Rust: ok |
| 15.8 | Aprovação fora do cockpit | ✅ | (PR seguinte ao #80) | Vínculo obrigatório: `vinculos.rs` (código de 8 letras, 10 min, uso único, só o SHA-256 no banco `ZYLOS_VINCULOS_DB`; `POST /canais/vinculos/codigo`, `GET /canais/vinculos`, `DELETE /canais/vinculos/:canal/:usuario`) e `/vincular CÓDIGO` no canal. Sem vínculo, o Telegram e o webhook não começam tarefa nem decidem; vinculada, a conta age com o tenant, o dono e os papéis de quem pediu o código (aprovar pede `pode_aprovar`, começar e responder pedem `pode_executar`, e a execução precisa ser do mesmo tenant); quem decide fica registrado como o dono, não mais `telegram:<id>`; as tarefas do canal nascem no tenant da pessoa (antes sempre no local). Botões inline Aprovar/Recusar: o `callback_data` agora é conferido, e o botão de mensagem antiga não decide a aprovação pendente atual (achado na auditoria). Link assinado: `link_assinado.rs` (HMAC-SHA256 com `ZYLOS_LINKS_SEGREDO` ou chave aleatória em `~/.zylos/links.chave`, 0600), `POST /aprovacoes/:id/link` (rota de decisão: admin com login, loopback no modo local) devolve `url` (`ZYLOS_URL_PUBLICA`) e vale até o pedido vencer, no máximo 24 h; `GET /aprovacoes/link/:token` (público, a assinatura é a autorização) só mostra o pedido com HTML escapado, e o `POST` do formulário decide uma vez (409 depois). Auditoria registra `aprovacao.criar_link` e `aprovacao.decidir_link` com o dono do link, sem o token. CLI `zylos canais vincular|vinculos|desvincular|link`; no cockpit (e no desktop), aba Tokens, botão "Vincular Telegram" com a lista de vínculos e "Desvincular" (pedido do Victor). O envio do e-mail em si fica com quem manda (não há SMTP no zylos); o link é o que vai nele. Testes `codigo_vincula_uma_vez_e_carrega_a_identidade`, `codigo_vencido_nao_vincula_e_ha_limite`, `assina_confere_e_recusa_adulterado_ou_vencido`, `chave_fica_no_arquivo_e_e_reaproveitada`, `link_assinado_decide_uma_vez`, e os de `tests/canais_api.rs` (sem vínculo nada roda; código errado; outra pessoa no mesmo chat não decide; botão repetido não decide) | gateway (lib e todos os binários) e zylos-cli verdes, clippy e fmt limpos. Rust: ok |
| 15.9 | Remover `zylos-task-durability/approval_hash.rs` duplicado | ✅ | #77 | arquivo removido, `blake3` saiu do crate; o hash é `zylos_approval::politica::hash_equivalencia` | 28 de 28 testes do crate. Rust: ok |

**Aceite da fase F15** (auditoria com build, testes e execução real):

- [x] Um só `struct ApprovalRequest` (teste de arquitetura `crates/zylos-approval/tests/arquitetura.rs`; o do cockpit virou `PedidoNaTela`)
- [ ] Uma fila e aliases antigos com cabeçalho Deprecation
- [ ] Contador de pendentes igual no cockpit, CLI e desktop

### F16 — Identidade e isolamento por tenant

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 16.1 | Migração do banco de execuções | ✅ | lote 1 | `duravel.rs`: `user_version = 2`, colunas `tenant` (padrão `local`) e `dono` (padrão `local:dono`), índice `execucoes_tenant (tenant, criada_em)`, `carregar_do_tenant`. `Execucao` ganhou `tenant` e `dono` (serde com padrão local). Fixture `crates/zylos-agente/tests/fixtures/execucoes_v1.db` gerada pelo código v1; teste `banco_v1_de_verdade_migra_para_v2_sem_perder_nada` (execução, eventos e checkpoint preservados, migra uma vez só) e `cada_tenant_ve_so_as_suas` | build, 35 testes do zylos-agente, clippy e doc ok. Rust: ok |
| 16.2 | Extrator único de identidade | ✅ | lote 1 | `apps/zylos-gateway/src/identidade.rs`: `Identidade { tenant, dono, papeis }` com `FromRequestParts` (sem ela, 401), papéis `dono_tenant`, `admin`, `operador`, `aprovador`, `leitor` (aceita os nomes antigos em inglês), dono `tenant:sub`. `exigir_auth` põe a identidade do token ou a do modo local em todo pedido `/api/v1` não público. Regra única: ler = mesmo tenant; alterar = mesmo tenant e (papel amplo ou o próprio dono); executar = operador ou papel amplo. Lote 2: `tests/rotas_com_identidade.rs` lê os módulos, acha cada handler de `.route(...)` e falha se ele não pede `Identidade` e não está em `tests/rotas_sem_identidade.txt` (com motivo), ou se um da lista passou a pedir | 2 testes de unidade + teste de integração com JWT real + teste do roteador (lista com 173 handlers que faltam, o trabalho que resta do 16.3). Rust: ok |
| 16.3 | Filtro em todas as stores | ✅ | lotes 1 a 10 (#80) | Execuções feitas: lista filtrada por tenant; `GET`, cancelar, decidir, responder e bifurcar dão 404 para outro tenant e 403 para quem não pode alterar; executar e o run do AG-UI gravam o tenant e o dono de quem pediu; subagente herda o dono da execução pai; bifurcação fica com quem bifurcou. Teste `outro_tenant_nao_ve_nem_mexe_nas_execucoes` (JWT real: leitor e admin de outro tenant listam vazio e levam 404 em tudo; leitor do mesmo tenant vê mas não cancela nem executa). Lote 2: threads (colunas `tenant`/`dono` por `colunas_de_tenant`, posição por tenant, 404/403), fluxos (os do tenant local ficam onde estavam, os outros em `.tenants/<tenant>/` com nome seguro `pasta_do_tenant`; o mesmo id pode existir em dois tenants; dono em `<id>/dono`; agenda percorre todos os tenants), documentos (um índice por tenant), rastreamentos (`dono.json` na pasta; importar rastreio para documentos só de um rastreamento visível) e rastro/custos (só execuções visíveis). Testes `cada_tenant_ve_e_mexe_so_nas_suas_threads` e `cada_tenant_tem_os_seus_fluxos` (JWT real, tenant `../outra` não sai da pasta). Lote 3: aprovações (pedidos com `tenant`/`dono`; lista, grupos, histórico e auto-resolvidos filtrados; regras com `tenant` e `UNIQUE(tenant, ...)`, migração que leva as regras antigas para o tenant local; regra de um tenant não aprova pedido de outro; decidir pede `pode_aprovar`, leitor leva 403, outro tenant 404). Testes `cada_tenant_ve_os_seus_pedidos_e_as_suas_regras`, `regras_antigas_ficam_no_tenant_local` e `outro_tenant_nao_ve_nem_decide_aprovacoes`. Lote 4: Spaces (coluna `tenant`, nome único por tenant com migração, o "Geral" é de todos e só o tenant local mexe nele), memória (namespaces `t:<tenant>/` fora do local; filtro por prefixo exato no `MemoryQuery`, sem curinga de LIKE; estatística só do tenant), arquivos (`.tenants/<tenant>/` com nome seguro; anexo de execução só dos arquivos do tenant) e goals (sem tenant nem escrita no GoalStore: são do tenant local, outro tenant vê vazio e 404). Testes `cada_tenant_ve_e_mexe_so_nos_seus_spaces`, `spaces_antigos_ficam_no_tenant_local`, `cada_tenant_ve_so_as_suas_notas`, `cada_tenant_tem_os_seus_arquivos` (tenant `../fora` não sai da raiz) e `outro_tenant_nao_ve_os_goals_do_local`. Lote 5: datasets e experimentos (`.tenants/<tenant>/` na pasta de avaliações; as execuções do experimento nascem no tenant e no dono de quem pediu; caso a partir de execução só de execução visível) e bots (os bots e provedores são da instalação: todo tenant lista e pergunta com papel que executa, a Frota conta por tenant; cadastrar provedor, trocar o padrão e varrer a rede pedem `administra_a_instalacao`, dono ou admin do tenant local). Testes `cada_tenant_tem_os_seus_datasets` e `frota_e_por_tenant_e_provedores_sao_da_instalacao`. Lote 6: empresas de agentes (`.tenants/<tenant>/` com o nome do tenant guardado; dono por empresa; trocar e apagar pedem poder alterar, decidir pede papel que aprova; as execuções das tarefas, metas, votações e debates nascem no tenant de quem pediu; o pulso agendado percorre todos os tenants e trabalha em nome do dono da empresa; instalar persona pede `administra_a_instalacao`). Teste `cada_tenant_tem_as_suas_empresas`. Lote 7: rotas da instalação com o extrator `IdentidadeAdmin` (401 sem identidade, 403 para quem não é dono ou admin do tenant local): segurança do Hermes, Hermes (despacho, eventos, desktop, funcionários, evolução de skills), Sentinel, SOAR, federação, integrações, pareamento de celular (confirmar o código só pede identidade: o código é o segredo), servidores MCP e gravação de contratos de skills; catálogos (ferramentas, busca, executores, contratos, personalidades) só pedem identidade. Testes `rota_da_instalacao_so_para_quem_a_administra` e `admin_de_outro_tenant_nao_ve_a_federacao`. Lote 8: painel do desktop (o SSE só conta as execuções do tenant), falhas e swarm (agentes, subagentes, topologia: da instalação, `IdentidadeAdmin`) e reações (fora do tenant local a mensagem vira `t:<tenant>/<id>` e quem reage é o dono do token). Teste `reacao_de_outro_tenant_fica_separada`. Lote 9: canais de chat (nome do canal com prefixo `t:<tenant em hex>:` fora do local, então não colide nem com maiúsculas; outro tenant leva 404; autor e membro são o dono do token; leitor não escreve), analytics, livro de evidências (a chave pública só pede identidade), servidor MCP e orquestração ficam com `IdentidadeAdmin`; a visão do computador pede identidade e segue com as regras próprias dela (papel admin e dono da concessão). `administra_a_instalacao` aceita também o tenant de `ZYLOS_TENANT_INSTALACAO`, para quem usa login. Teste `cada_tenant_tem_os_seus_canais`. Lote 10: documentos CRDT (`t:<tenant em hex>:<doc>` fora do local, no WebSocket e no REST; o local não alcança os `t:`; GC da instalação), webhook dos canais (da instalação: `IdentidadeAdmin` além do segredo) e fluxos (os nós `agente` rodam como quem pediu; agenda e webhook do fluxo rodam no tenant e em nome do dono do fluxo; a agenda acha cada tenant pelo nome guardado na pasta). Testes `cada_tenant_ve_so_os_seus_documentos` e a agenda em `cada_tenant_tem_os_seus_fluxos`. Agora toda rota pede identidade; ficam em `tests/rotas_sem_identidade.txt` só as 6 que não leem dados de tenant (login, refresh, registro, logout, esquemas e validação de fluxo) | gateway (lib e 25 binários), zylos-approval e zylos-memory-sync verdes, clippy limpo. Rust: ok |
| 16.4 | Arquivos por tenant | ✅ | lote 11 (#80) | `ExecucoesState::espacos_do_tenant`: o tenant local segue em `<espacos>/<execução>`; os outros em `<espacos>/.tenants/<pasta_do_tenant>/<execução>` (desvio consciente do caminho `~/.zylos/tenants/<tenant>/espacos/` do plano, para seguir o padrão `.tenants/` das outras stores e não mover pastas antigas). Executar, retomar e bifurcar montam o agente com a raiz do tenant da execução; os nós `ferramenta` dos fluxos usam a raiz do tenant de quem roda o fluxo. O caminho canônico já era preso na raiz da execução (`arquivos::resolver`). Achado na auditoria: o `runId` do AG-UI aceitava `..` e `.tenants`, que viravam a pasta da execução fora do espaço (ou na raiz dos outros tenants); agora o id começa com letra ou dígito. Testes `espaco_da_execucao_fica_no_tenant` (JWT real, anexo da acme cai em `.tenants/acme/<id>`, tenant `../fora` não sai da raiz) e `id_de_execucao_nao_vira_pasta_fora_do_espaco` | gateway (lib e todos os binários) verde, clippy e fmt limpos. Rust: ok |
| 16.5 | Cofre por tenant | ✅ | lote 12 (#80) | `apps/zylos-gateway/src/cofre_tenant.rs`: um cofre `zylos-vault` por tenant (`<cofres>/<pasta_do_tenant>.db`, AES-256-GCM), senha derivada por HMAC-SHA256 da senha da instalação e do tenant (vetor da RFC 4231 no teste; o cofre de um tenant não abre com a senha de outro). `GET /cofre` (só nomes), `PUT /cofre/:nome` e `DELETE /cofre/:nome` (dono ou admin do tenant; nome como variável de ambiente, sem `ZYLOS_`). Na execução: `zylos_pensar::preparar_com_cofre`/`preparar_alvo_com_cofre` põem a chave do cofre do tenant à frente da da instalação (mesmas recusas de `${...}`); fora do tenant local, as ferramentas `integracoes.*` da instalação saem e entram as feitas com os tokens do cofre do tenant; os valores do cofre entram no egress da execução; o juiz das avaliações usa o cofre de quem pediu. Achado na auditoria: antes, qualquer tenant usava o Slack, o Notion e o Linear do dono da máquina. Docs em `docs/agente.md` (cofre e `ZYLOS_TENANT_INSTALACAO`). Testes `cada_tenant_usa_as_chaves_do_seu_cofre` (JWT real, provedor falso confere a chave sem devolvê-la, outro tenant não vê nem usa), `integracoes_da_instalacao_nao_valem_para_outro_tenant`, `cada_tenant_tem_cofre_e_senha_proprios`, `hmac_bate_com_o_vetor_da_rfc_4231`, `nomes_aceitos` e `cofre_do_tenant_vence_a_chave_da_instalacao` (zylos-pensar) | gateway (lib e todos os binários) e zylos-pensar verdes, clippy, fmt e doc limpos. Rust: ok |
| 16.6 | Tokens pessoais | ✅ | lote 13 (#80) | `apps/zylos-gateway/src/tokens_pessoais.rs`: `POST /tokens {nome, escopos, papeis, expira_em_dias}` devolve `zyl_pat_<id>_<segredo>` uma vez (só o SHA-256 no banco `~/.zylos/tokens.db`, comparação em tempo constante, até 50 ativos por pessoa, validade de 1 a 365 dias), `GET /tokens` (os seus; dono/admin veem os do tenant) e `DELETE /tokens/:id` (404 para outro tenant, 403 para quem não pode alterar). `exigir_auth` aceita o token pessoal quando há login: vira as mesmas claims e a mesma `Identidade` de quem criou, papéis no máximo os dele; escopo `ler` só faz `GET`/`HEAD`; token pessoal não cria token. CLI: `zylos-cli login` (lê da entrada padrão, confere no gateway, grava `~/.zylos/cli.toml` com modo 0600) e `logout`; o token guardado vale quando não há `--token` nem `ZYLOS_TOKEN`. Cockpit: aba "Tokens e cofre" (criar, ver uma vez, revogar; guardar e apagar chaves do cofre do 16.5). Desvio: o `login` não abre o navegador; pede o token criado no cockpit. Testes `tokens_pessoais_com_escopo_e_revogacao` (JWT real e tokens pessoais), `token_vale_uma_vez_guardado_so_o_hash_e_vence` (o segredo não aparece no arquivo do banco), `guarda_e_le_o_token` (CLI) e `validade_em_palavras`/`escopos` (cockpit) | gateway (lib e todos os binários), zylos-cli, cockpit (lib e wasm32) e xtask verdes, clippy e fmt limpos. Rust: ok |
| 16.7 | Cotas por tenant | ✅ | lote 14 (#80) | `apps/zylos-gateway/src/cotas.rs`: `max_simultaneas` (execuções de topo pendentes ou rodando; subagente não ocupa vaga, para não travar quem delega) e `max_custo_diario_usd` (soma do custo das execuções do tenant criadas hoje, UTC, subagentes incluídos; o que sobra vira o teto de custo da execução nova). Conferida em `iniciar`, que cobre bots, AG-UI, fluxos, orquestração, empresas e experimentos, sob uma trava junto com a entrada no mapa (duas ao mesmo tempo não passam juntas). 429 `cota-do-tenant` com o motivo. Padrão por `ZYLOS_COTA_SIMULTANEAS`/`ZYLOS_COTA_CUSTO_DIARIO_USD`; por tenant com `PUT /cotas/:tenant` (`IdentidadeAdmin`, guardado em `~/.zylos/cotas.json`); `GET /cotas` mostra cota e uso do próprio tenant. Desvio: o plano citava `rate_limit.rs`/`precos.rs`; a cota ficou num módulo próprio que usa o custo já calculado pelos preços. Testes `cota_do_tenant_segura_execucoes_e_custo` (JWT real: segunda execução da acme leva 429 enquanto a primeira roda, outro tenant não divide a vaga, admin do tenant não muda a cota, teto de custo aplicado e execução seguinte recusada), `conferir_simultaneas_e_custo` e `cota_do_tenant_vence_o_padrao_e_fica_no_arquivo` | gateway (lib e todos os binários) verde, clippy e fmt limpos. Rust: ok |
| 16.8 | Auditoria de acesso | ✅ | lote 15 (#80) | O `zylos-audit-log` (antes órfão) ganhou `acesso.rs` (`AcessoStore`: tenant, ator, ação, alvo, status, sucesso, data; só isso, nunca corpo nem segredo). No gateway, `auditoria.rs`: middleware `auditar` por dentro do `exigir_auth` registra criar e revogar token pessoal, decisões de aprovação (as cinco rotas, nova e antigas), revogação de regra, cofre e cotas, inclusive as tentativas negadas (403/404); o login se registra no handler, com sucesso e falha. `GET /auditoria` (dono ou admin do tenant; `?todos=1` só para quem administra a instalação). Banco em `~/.zylos/auditoria.db` (`ZYLOS_AUDITORIA_DB`), aberto no primeiro uso. Execução real do binário no modo local sem configuração: health, execuções, cofre, cotas, tokens e auditoria respondem 200; guardar no cofre aparece na auditoria como `local:dono`. Testes `auditoria_registra_acessos_por_tenant` (JWT real e login com bootstrap: falha e sucesso, negação do operador, nada do valor guardado no banco, outro tenant não vê), `so_pedidos_que_mudam_acesso` e `registra_e_filtra_por_tenant` (zylos-audit-log). Achado no CI do #80: duas lojas migrando o mesmo SQLite ao mesmo tempo davam `duplicate column name: tenant` nos testes e2e; `colunas_de_tenant` agora aceita a coluna criada pela outra (teste `migrar_ao_mesmo_tempo_nao_falha`, 8 conexões). Também no CI (Windows): o teste `token_vale_uma_vez_guardado_so_o_hash_e_vence` falhava 1 vez em 16, quando o segredo já terminava em `0` e o "token errado" saía igual ao certo; agora troca o último dígito sempre por outro | gateway (lib e todos os binários) e zylos-audit-log verdes, clippy, fmt e doc limpos. Rust: ok |
| 16.9 | Eventos SSE filtrados | ✅ | lote 1 | `agui_api.rs::get_eventos` usa `execucoes_api::visivel`: execução de outro tenant dá 404 no `/execucoes/:id/eventos` | coberto por `outro_tenant_nao_ve_nem_mexe_nas_execucoes`. Rust: ok |
| 16.10 | Achados das auditorias pós-merge | ✅ | #82 | Quatro rodadas de leitura de código e uma auditoria independente feita por um agente que não escreveu o código (`/mnt/project-files/auditorias/f16-audit.md`: 4 altos, 5 médios, 5 baixos). **Visão do computador:** sessão com tenant (`TenantDasSessoes`, o mesmo mapa na API e no relay); outro tenant leva 404 em tudo e no WebSocket; WebSocket de sessão inexistente é recusado (não cria canal); teto de 8 sessões por tenant (`ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`); a sessão local (a tela desta máquina) só para quem administra a instalação (criar, foto, controle) e a captura local só publica nas sessões do tenant da instalação. **Barramento:** `/events` e `/ws` do zylos-live-comm (sem tenant) só para quem administra a instalação; catálogo de skills lê com identidade e `/eval/run` é da instalação (`rotas_do_barramento`); `/phase2/*` é da instalação; a tarefa de repasse do `/ws` é abortada ao fechar. **Ferramentas do agente:** `Contexto.tenant`; memória fora do local em `t:<tenant>/<bot>`; documentos do índice do tenant; fora do tenant da instalação saem `navegador.*`, `computador.*`, `mobile.*`, `mcp.*`; o nó `ferramenta` dos fluxos usa o mesmo registro; bot com pasta fixa só na instalação; `/bots/:nome/perguntar` (chaves da instalação, sem cota) só na instalação. **Execuções e cota:** id escolhido pelo cliente que já existe no banco dá 409 e o banco recusa gravar por cima de outro tenant (`ErroBanco::OutroTenant`); a cota diária soma também as execuções de hoje que saíram da memória. **Login e tokens:** token pessoal criado no modo local não vale com login; token só-leitura não abre WebSocket que escreve (tela, CRDT); sem `ZYLOS_AUTH_SECRET` o gateway recusa pedido que não vem do loopback (`ZYLOS_SEM_LOGIN_NA_REDE=1` para quem sabe o que faz; docker-compose passa o segredo); rate limit usa o último endereço do `X-Forwarded-For` e só quando o pedido vem do proxy. **Outros:** canal `T:` barrado; parear dispositivo só a instalação; histórico de conversa do canal por tenant; daemon `POST /soar/events` com `ZYLOS_DAEMON_TOKEN`. **Teste de rotas** varre todos os crates e apps. Testes novos: `sessoes_sao_do_tenant_de_quem_criou`, `cada_tenant_tem_teto_de_sessoes`, `websocket_de_sessao_que_nao_existe_nao_cria_canal`, `mesmo_sub_em_outro_tenant_nao_e_o_mesmo_dono`, `eventos_e_skills_da_instalacao`, `outro_tenant_nao_usa_as_ferramentas_da_maquina_nem_os_documentos_do_local`, `memoria_e_por_tenant_e_bot`, `id_de_outro_tenant_nao_sobrescreve_a_execucao`, `xff_vale_so_do_proxy_e_so_o_ultimo_endereco`, `token_do_modo_local_nao_vale_depois_do_login`, `banco_antigo_marca_os_tokens_do_modo_local`, `post_local_sem_token_ou_com_token_errado_e_recusado`; `sem_segredo_rotas_comuns_abertas_e_aprovacao_so_do_loopback` e `tokens_pessoais_com_escopo_e_revogacao` ampliados | gateway (lib e todos os binários), zylos-agente, zylos-ferramentas, zylos-live-comm, zylos-daemon e zylos-e2e verdes, clippy e fmt limpos. Rust: ok |
| 16.11 | Restos da auditoria (tetos e ciclo de vida) | ✅ | #82 | O mapa de execuções em memória tira primeiro as do tenant que mais o ocupa (`quem_lota_o_mapa_empurra_as_proprias_execucoes`); cota de espaço dos arquivos por tenant, sem contar a `.tenants/` dos outros (`ZYLOS_ARQUIVOS_MAX_MB_POR_TENANT`, padrão 1024; `cada_tenant_tem_cota_de_espaco`); teto de rastreamentos rodando por tenant (`ZYLOS_RASTREIOS_POR_TENANT`, padrão 4; `cada_tenant_tem_teto_de_rastreamentos`); teto de documentos CRDT por tenant (`ZYLOS_CRDT_DOCS_POR_TENANT`, padrão 200; `cada_tenant_tem_teto_de_documentos`); execuções paradas esperando uma pessoa contam na cota de simultâneas. Ciclo de vida: streams SSE conferem o token a cada 30 s e acabam no logout ou no vencimento (`stream_sse_acaba_quando_o_token_e_revogado`); a conexão CRDT aberta também (`logout_derruba_a_conexao_crdt_aberta`); o token pessoal guarda a sessão de login que o criou (coluna `origem` = `jti`) e o logout dela o apaga (`logout_derruba_os_tokens_pessoais_da_sessao`). Desvio: papéis do token pessoal seguem congelados até ele vencer ou a sessão sair, porque não há cadastro de usuários onde um papel mude (`register` responde 501) | gateway (lib e todos os binários) e zylos-live-comm verdes, clippy e fmt limpos. Rust: ok |

**Aceite da fase F16** (auditoria com build, testes e execução real):

- [x] Viewer de outro tenant lista execuções vazias (lote 1, teste com JWT real)
- [x] Nenhuma rota de dados sem Identidade (lote 10: `tests/rotas_sem_identidade.txt` só com as 6 rotas que não leem dados de tenant: login, refresh, registro, logout, esquemas e validação de fluxo)
- [x] Modo local sem login funciona sem configuração (lote 15: binário real com `HOME` vazio e só `ZYLOS_LISTEN`; health, execuções, cofre, cotas, tokens e auditoria respondem, e o cofre grava e aparece na auditoria)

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
| 17.10 | Sandbox nativo no Windows (item 32.5 do F32) | ✅ | #96 | `nativo_windows.rs`: AppContainer `zylos.sandbox` sem capacidades de rede, SID de capacidade por pasta (`zylos-espaco-<sha256>`) com ACE de escrita, RX do pacote só nas pastas do interpretador que não são legíveis por ALL APPLICATION PACKAGES, Job Object (KILL_ON_JOB_CLOSE, memória do job, 32 processos, UI restrita) mais vigia do working set dos processos do job a cada 45 ms (o JOB_MEMORY não conta seções compartilhadas do pagefile), DACL nula preservada, ACE só de herança ignorada, `CreateProcessW` suspenso com HANDLE_LIST, `TerminateJobObject` sempre no fim; Node com `--preserve-symlinks` (o `realpath` faz `lstat` em `C:\` e o AppContainer dá EPERM) | **PC do Victor (Windows 11, Python 3.14 em `C:\Python314`, Node 24)**: rodadas 5 a 9 (a 9 no último commit, 004249b) com **12 casos do F17 ok no nativo e no WASM** e **7 de 7 fugas ok** (arquivo fora da pasta, pasta de outro agente, TCP para `127.0.0.1`/1.1.1.1/8.8.8.8, UDP para `127.0.0.1` e DNS para 1.1.1.1, segredo do ambiente, processo sobrevivente, fork bomb). Achados no PC: Python instalado para todos fora de Program Files precisa de RX para S-1-15-2-1 (Victor rodou `icacls`; o executor concede na pasta quando pode); dentro do AppContainer o `sendto` UDP **retorna sucesso** mas o pacote some, por isso o teste confere no host que nada chegou. No runner hospedado do GitHub (Windows Server) o datagrama UDP para `127.0.0.1` **chega**: o teste de fumaça confere UDP pelo lado do host e desliga o nativo ali (falha fechada), por isso o job hospedado não exige o nativo. Revisão por juiz diferente e auditoria isolada: achados corrigidos (link em `.zylos`, raiz de leitura nunca é a pasta pessoal ou o disco, sonda do Python isolada, memória somada de vários processos). Rust: ok |
| 17.11 | Sandbox nativo no Linux | ✅ | #96 | `nativo_linux.rs`: Landlock por syscalls (sem `/proc`, que vazaria o ambiente de outros processos), seccomp em BPF escrito à mão (sem sockets de rede, sem `ptrace`, `kill` só no próprio grupo), `/dev` reduzido a null/zero/urandom/random/full, seccomp também nega memfd, IPC SysV, setpriority, xattr, chown e CLONE_PARENT, prlimit/sched_* só para o próprio processo, chmod vira sucesso falso, `close_range` dos descritores herdados, vigia de RSS do grupo a cada ~45 ms, rlimits, `setsid`, `PDEATHSIG`, `NO_NEW_PRIVS`, `killpg` antes de colher; Node ganha 768 MB de folga no `RLIMIT_DATA` (o Node 24 reserva ~600 MB de endereço virtual antes de rodar) | local (Linux) e CI `sandbox-nativo (ubuntu-latest)` (verde no commit 004249b): 12 casos do F17 no nativo + 7 fugas + memória somada, processos alheios, link em `.zylos` e filho que sai do grupo + testes de unidade; Node 24 reproduzido localmente com `ulimit -d`. Rust: ok |
| 17.12 | Sandbox nativo no macOS | ✅ | #96 | `nativo_macos.rs`: `sandbox-exec` com perfil SBPL gerado (`deny default`, leitura do sistema e do interpretador, escrita só na pasta, `deny network*`); memória medida pelo zylos (`phys_footprint` de cada processo acompanhado, `proc_listpgrppids` + `proc_listchildpids` + `proc_pid_rusage`; todo descendente visto morre no fim, mesmo após `setsid`), `RLIMIT_NPROC` relativo aos processos já abertos do usuário porque o macOS ignora `RLIMIT_DATA`/`RLIMIT_AS` | CI `sandbox-nativo (macos-latest)`: 12 casos do F17 no nativo + 7 fugas + memória somada, link em `.zylos` e filho que sai do grupo (verde no commit 004249b). Rust: ok |

**Aceite da fase F17** (auditoria com build, testes e execução real):

- [ ] Windows sem Docker: "média com Python" funciona de ponta a ponta — gateway real só com WASM (`ZYLOS_CODIGO_EXECUTORES=wasm`) + bot com provedor falso: "calcule a média…" → `executor: wasm`, `media = 18`, runtime baixado na hora; no Windows, o job `executores-windows` roda os casos sem Docker. **Falta no desktop** (depende do F19)
- [x] `zylos-cli doutor` explica cada executor — rodado: motivo e "como ligar" para cada um (#60)

### F18 — Estado persistente e gateway servindo o cockpit

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 18.1 | Diretório de dados único | ✅ | #82 | `zylos_pensar::casa_zylos` lê `ZYLOS_DADOS` primeiro (padrão `~/.zylos`, `%APPDATA%\Zylos`); `dados.rs` no gateway (`caminho`, `caminho_ou`, `sqlite_ou`). Todos os padrões `data/...` relativos ao diretório atual viraram arquivos na pasta de dados: aprovacoes, enxame, metas, memoria, personalidades, sentinela, takeover, espacos, falhas, crdt, canais, analytics, reacoes, relay, threads, revogados, `arquivos/`, `contratos-skills/`. Dockerfile com `ZYLOS_DADOS=/var/lib/zylos/data`; noturno também | `dados::testes::tudo_vai_para_a_pasta_de_dados`. Gateway real com pasta temporária: 18 `.db` criados lá e nenhum `data/` no diretório atual. Instalações antigas: na partida, `dados::migrar_legado` traz `./data/<nome antigo>` (com `-wal`/`-shm`) para a pasta de dados com o nome novo, sem sobrescrever (testes `bancos_antigos_vem_para_a_pasta_de_dados_sem_sobrescrever` e `legado_na_mesma_pasta_renomeia_no_lugar`, este o caso do Docker). O E2E do Windows (19.F3) pegou que a cópia do 19.E2 ainda procurava `<dados>/data`: `backup_gateway.rs` agora copia os `*.db` da raiz, `arquivos/`, `contratos-skills/` e `data/` quando existe (2 testes novos). Rust: ok |
| 18.2 | Trocar todos os `":memory:"` | ✅ | #82 | `dados::abrir_bancos()` abre swarm, metas, memória, personalidades, sentinela, takeover e o livro em arquivo; `phase2_integration` também. `:memory:` só em testes (reações caem para memória só se o arquivo não abre, com aviso no log) | `tests/reinicio_persiste.rs`: cria meta, personalidade e tarefa do enxame, fecha, reabre: tudo lá, a chave do livro igual e os arquivos existem. Rust: ok |
| 18.3 | Migrações versionadas | ✅ | #82 | Crate novo `zylos-migracoes`: roda as migrações que faltam, cada uma numa transação junto com a nova versão, e recusa banco de versão mais nova (pede atualizar ou restaurar backup). Duas formas: `aplicar`/`aplicar_sqlx` pela `PRAGMA user_version`, para store dono do arquivo (metas, takeover, personalidades, enxame, memória, sentinela); `aplicar_nomeado`/`aplicar_sqlx_nomeado` com a versão por esquema na tabela `zylos_migracoes`, para store que recebe conexão ou pool de fora e pode dividir o arquivo (26 stores: auth, cofre, tarefas duráveis, DAG, a2m, live-comm, memory-system, skills, analytics, brief, model-config, spaces, auditoria e acessos, livro de evidências, integrações, navegador persistente, e no gateway reações, tokens pessoais, vínculos, relay, threads, falhas). Cada um tem `migracoes/.../001_inicial.sql` com o esquema de antes. Mantêm a migração própria que já tinham: `execucoes.db` (`user_version`, F16), aprovações e `spaces_api` (por coluna, F15/F16) e o índice do RAG (`meta.versao`, F10) | Testes do crate: banco antigo sem versão sobe e guarda os dados, falha no meio volta para a versão anterior, banco mais novo é recusado, dois esquemas no mesmo arquivo, migração com vários comandos no sqlx, e os futuros `sqlx` são `Send` (rodam dentro de handlers). "Banco da versão anterior abre na nova" nos 6 stores donos de arquivo; as suítes de todos os crates convertidos passam (o teste de analytics que simula banco antigo agora também apaga as versões). Rust: ok |
| 18.4 | Backup e restauração | ✅ | #82 | `backup.rs`: `VACUUM INTO` de cada `.db` num `.zip` com `manifesto.json` (formato, versão do Zylos, data, bancos com `user_version`, arquivos); deixa fora modelos, runtimes, espaços, backups, logs e `-wal/-shm`. Restaurar recusa formato ou versão mais nova (downgrade) e caminho para fora da pasta, extrai ao lado e troca no fim (a pasta antiga vira `<pasta>.antes-<data>`). Rota `POST /api/v1/sistema/backup` (só quem administra a instalação) e `zylos-gateway dados backup [saida.zip]` / `dados restaurar <zip>`. Desvio: o subcomando fica no binário do gateway e não no `zylos-cli`, porque a CLI não depende do gateway | 4 testes de unidade (ida e volta entre duas pastas, recusa de versão mais nova, recusa de `../`, comparação de versões) e `tests/backup_rota.rs` (401, 403 para admin de outro tenant e leitor, 201 com o arquivo em `backups/`). Binário real: backup, apagar o banco, restaurar: os dados voltaram e a pasta anterior ficou guardada. Rust: ok |
| 18.5 | Gateway serve o cockpit | ✅ | #82 | `cockpit_servido.rs`: pasta de `ZYLOS_COCKPIT_DIR` (vazia desliga), senão `cockpit/` ao lado do binário, senão `/usr/share/zylos/cockpit`. Rotas do navegador caem no `index.html`; `/api/...` que não existe segue 404. O meta `zylos-gateway-url` vazio vira `mesma-origem` e `gateway_config.rs` usa `window.location.origin`. Dockerfile compila o cockpit com Trunk e copia para `/usr/share/zylos/cockpit`. Desvio: a feature `embutir-cockpit` (cockpit dentro do binário) ficou de fora; o desktop serve pelo Tauri e o Docker pela pasta | Teste de rotas (página, rota do navegador, arquivo com hash, API 404 sem HTML, `../` não vaza) e `mesma_origem_usa_a_origem_da_pagina` no cockpit. Gateway real: `/` devolveu o cockpit com o meta trocado. Rust: ok |
| 18.6 | Cabeçalhos de segurança para o cockpit servido | ✅ | #82 | CSP só com a própria origem e o `sha256` de cada `<script>` embutido do `index.html` (calculado na carga, nada de `unsafe-inline` para script), `wasm-unsafe-eval`, `frame-ancestors 'none'`; `zylos-cockpit-*` com cache de 1 ano imutável, ícones e fontes 7 dias, o resto `no-cache` | Testes: hash de cada script, cache por tipo de arquivo, CSP e `x-frame-options: DENY` na página. Gateway real: cabeçalhos conferidos com curl. Rust: ok |
| 18.7 | Encerramento limpo | ✅ | #82 | `encerramento.rs`: Ctrl+C, SIGTERM e `POST /api/v1/sistema/encerrar` (só quem administra a instalação; com `ZYLOS_TOKEN_PROCESSO` só o app chega) disparam o mesmo sinal; o servidor para de aceitar, espera as conexões até `shutdown_timeout_secs` e sai; antes, `PRAGMA wal_checkpoint(TRUNCATE)` em cada banco. Antes o encerramento esperava o prazo inteiro servindo | `checkpoint_esvazia_o_wal`. Gateway real: `POST /sistema/encerrar` → saiu em 1,5 s com "checkpoint dos bancos feito" e nenhum `-wal` sobrou. Rust: ok |
| 18.8 | Saúde detalhada | ✅ | #82 | `GET /api/v1/health/detalhada` (o `/health` público segue curto): versão, uptime, pasta de dados, cada banco aberto só para leitura (`ok` ou `erro: ...`), diagnóstico dos executores, provedores com chave (só o nome) e aprovações pendentes. Só quem administra a instalação | `banco_bom_e_banco_quebrado` e `tests/saude_detalhada.rs` (401, 403, 403, 200 com os campos). Gateway real: 18 bancos `ok` e os executores. Rust: ok |

**Aceite da fase F18** (auditoria com build, testes e execução real):

- [x] Sem `:memory:` no gateway fora de testes (só a queda das reações, com aviso)
- [x] `http://localhost:3000/` no gateway puro mostra o cockpit (binário real com a pasta do cockpit)

### F19 — App desktop completo

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 19.A1 | Remover a interface SolidJS e apontar para o cockpit | ✅ | #59 | App SolidJS, package.json/Vite/TS e `crates/zylos-desktop` apagados; `frontendDist = ../../zylos-cockpit/dist`, `beforeBuildCommand` = `trunk build --release` | `cargo tauri build --bundles deb` gerou `Zylos_1.0.0_amd64.deb`; instalado com dpkg, `/usr/bin/zylos-desktop` abriu o cockpit Leptos (print). Rust: ok |
| 19.A2 | Estado sem Mutex global | ✅ | #59 | `estado.rs` sem Mutex global; `gateway.rs` com `std::sync::RwLock` em trechos curtos | teste `vinte_status_em_paralelo_nao_fazem_fila`: 20 `status` com gateway de 2 s terminam em < 5 s (rodou em ~2 s). Rust: ok |
| 19.A3 | Ciclo de vida do sidecar | 🟡 | #59 | `gateway.rs`: porta livre a partir de 3917 gravada em `desktop.json`, cwd/`ZYLOS_DADOS` = pasta de dados, stdout/stderr → `logs/gateway.log` (gira 10 MB) e memória, espera health 20 s, reinício 1/2/4/8/30 s, aviso após 3 quedas (bandeja + notificação), encerramento: rota F18.7 → SIGINT → mata em 10 s; Windows: `CREATE_NO_WINDOW` + Job Object `KILL_ON_JOB_CLOSE`; Linux: `PR_SET_PDEATHSIG`. Gateway: teto de encerramento (SSE prendia o Ctrl+C para sempre) | Linux, app real: kill -9 no gateway → novo pid pronto em 1,5 s e o cockpit reconectou (`active_streams: 1`); Ctrl+Q → app saiu em 4,2 s, nenhum `zylos-gateway` rodando; kill -9 no desktop → gateway sumiu em 3,8 s. 8 testes de ciclo de vida contra processo real (`--features teste`). Windows (E2E do app instalado, #70): sair pelo menu não deixa `zylos-gateway` rodando e o gateway morto volta em 1,3 s. **Falta:** a rota `POST /sistema/encerrar` (F18.7). Token de processo fica para o 19.D3. Rust: ok |
| 19.A4 | Usar gateway já em execução | 🟡 | #59, #67 | Origem `Externo` (só vigia, nunca encerra); `desktop.json` `gateway_remoto {url, token}`; detecção de `~/.zylos/gateway.json` com host local; `ZYLOS_DESKTOP_GATEWAY_URL` para dev | teste `gateway_externo_so_e_vigiado_nunca_encerrado`. Tela nas preferências (19.C2: "usar gateway já rodando", URL e token do remoto; o token nunca volta à tela). **Falta:** o arquivo escrito pelo serviço (F20). Rust: ok |
| 19.A5 | Instância única | ✅ | #59 | `tauri-plugin-single-instance` como primeiro plugin; segunda abertura mostra e foca a janela | Linux: segunda instância no mesmo bus saiu com código 0 em < 1 s, sem subir outro gateway, e a janela escondida voltou a aparecer. Repasse do deep link fica no 19.B5. Rust: ok |
| 19.A6 | Estado da janela | ✅ | #59 | `tauri-plugin-window-state`; fechar esconde (configurável `fechar_esconde`); sair pela bandeja ou `Ctrl+Q` (cockpit `nativo.rs`) | Linux: WM_DELETE na janela → janela some, app e gateway seguem; `.window-state.json` gravado com 1280x860 e posição; Ctrl+Q fecha tudo. Rust: ok |
| 19.A7 | Tela de erro de partida | ✅ | #59 | `apps/zylos-cockpit/src/nativo.rs`: `PartidaDesktop` (iniciando / cockpit / erro com causa, fim do log, "Tentar de novo", "Abrir pasta de logs") | Linux, app real com gateway que sai com erro: tela de erro mostrou a causa e as 3 tentativas no log (print); trocado o binário e clicado "Tentar de novo" → cockpit abriu. Botão "Gerar diagnóstico" entra com o 19.E3. Rust: ok |
| 19.B1 | Bandeja de verdade | ✅ | #67 | `bandeja.rs`: 3 ícones embutidos (ok, trabalhando, atenção), dica com o número de pedidos, menu com "Aprovações pendentes (N)" e as 5 mais recentes, refeito a cada mudança do painel | E2E no Linux pelo D-Bus (StatusNotifierItem + dbusmenu): menu passou de "(1) calc: matematica.calcular" para "(0)" ao aprovar; ícone confere pixel a pixel com `atencao.png` com pedido e com `ok.png` depois; clicar no item do menu abriu a janela escondida no painel de aprovações (print). No Linux o appindicator ignora a dica; conferir no Windows em 19.F2. Rust: ok |
| 19.B2 | Ouvir o gateway | ✅ | #67 | Gateway: `GET /api/v1/eventos/painel` (SSE com `resumo`, `pendencia_criada/resolvida`, `execucao_concluida/falhou`, `atividade`), fotos de 1 s da tabela de execuções. Desktop: `eventos.rs` (leitor SSE, reconexão 1 a 10 s, 45 s de silêncio = conexão morta), sem lock atravessando `.await` | `curl` no gateway embutido recebeu `resumo` e `pendencia_criada` com `alto_risco`, `resumo` dos argumentos e `tipo`; 3 testes do gateway e 3 do desktop. Rust: ok |
| 19.B3 | Notificação de aprovação com ação | ✅ | #67 | `notificacoes.rs`: botões Aprovar, Negar e Ver detalhes; item de alto risco só oferece Ver e Negar (nunca aprova sem abrir o cartão); "Ver" emite `zylos:abrir` e o cockpit troca de aba | E2E com servidor de notificações falso no D-Bus: notificação chegou com as 3 ações; "Aprovar" retomou a execução até "Dá 42."; "Negar" encerrou com "negado pela notificação do desktop"; "Ver detalhes" abriu a janela escondida no painel de aprovações (print). A auditoria achou e corrigiu um sinal Leptos descartado com o efeito (agora `ArcRwSignal`). Rust: ok |
| 19.B4 | Outras notificações | ✅ | #67, #70 | Pergunta do agente (botão Responder, abre a execução), concluída (só com a janela fora de foco e 20 s ou mais) e falha; preferências por tipo e "não perturbe" em `desktop.json` | 5 testes de `montar`/`interpretar`. As preferências por tipo têm tela (19.C2; desligar "concluídas" gravou `concluidas: false` no app real). E2E do app instalado (#70), Windows: com a janela escondida, uma execução que falha e outra que conclui viram notificação (conferidas pelo log do app); no Linux local, a de falha. Rust: ok |
| 19.B5 | Deep links | ✅ | #67 | `deep_link.rs`: lista fechada (`chat`, `execucao`, `aprovacao`, `fluxo`, `instalar-persona`), id só com `[A-Za-z0-9._-]`, query/fragmento/porta/usuário/`%`/`..` recusados; `tauri-plugin-deep-link` com o esquema no `tauri.conf.json` (NSIS/MSI/deb registram na instalação) e `register_all` no Linux; link da partida guardado até o cockpit pedir (`pedido_pendente`); app aberto recebe pela instância única | 3 testes (17 links ruins recusados). App real: partida com `zylos://aprovacao/x1` abriu o painel de aprovações; com o app aberto, `zylos://chat/calc` abriu o chat com calc escolhido e `zylos://chat/a?cmd=rm` foi recusado no log (prints). No Linux o `.desktop` do esquema foi gravado e `xdg-mime query default x-scheme-handler/zylos` aponta para ele. Registro no Windows fica para o E2E 19.F2. Rust: ok |
| 19.B6 | Pergunta rápida | ✅ | #67 | `atalhos.rs` (plugin global-shortcut; `atalho_pergunta` no `desktop.json`, padrão `CmdOrCtrl+Shift+Space`, vazio desliga; atalho inválido é recusado ao salvar), janela `rapida` sem borda, sempre na frente, fora da barra de tarefas, criada uma vez e só escondida; some ao perder o foco ou com `Esc`; item "Pergunta rápida (atalho)" na bandeja; capability `rapida.json` só com `core:default` e arrastar a janela. Cockpit: `pergunta_rapida.rs` montado com `?rapida` (só no desktop): bot já escolhido (último usado), Enter manda, resposta ao vivo com aprovação e pergunta do agente no mesmo painel do chat, "Abrir no Zylos" leva a execução para a janela principal | 3 testes no cockpit (URL, bot inicial, teclas) e 1 no desktop (atalhos válidos, vazio, inválido). App real no Xvfb: `Ctrl+Shift+Espaço` abriu a janela com o bot `calc` e o campo em foco; a pergunta pediu aprovação dentro da janela, "Aprovar" deu a resposta "Dá 2." (print); "Abrir no Zylos" escondeu a janela e abriu a execução em Execuções (print); `Esc` esconde, o atalho alterna, o item da bandeja abre (dbusmenu); `Alt+F9` no `desktop.json` trocou o atalho. Arrastar arquivo para a janela anexa (código do 19.B7, no #67): `config.ini` solto na janela foi junto com a pergunta e apareceu em `anexos/` da execução. Rust: ok |
| 19.B7 | Arrastar e soltar arquivos | ✅ | #67, #81 | Gateway: `executar` aceita `anexos` (`{folder, name}` já enviados por `POST /files`, até 20); cada um é conferido (nome seguro, arquivo comum, link simbólico não vale), copiado para `anexos/` no espaço da execução e citado no fim da tarefa. Cockpit: `anexos.rs` (soltar no chat e na pergunta rápida, envio para `/files` pasta `anexos` com nome sem acento e carimbo, limite de 10 MB com aviso, etiqueta com "tirar", pasta solta recebe aviso). Desktop: `disable_drag_drop_handler` nas duas janelas para o soltar chegar à página | Teste `anexos_vao_para_o_espaco_da_execucao` (cópia, nota na tarefa, 422 para arquivo inexistente, `../segredo`, `.env` e mais de 20) e 3 testes no cockpit (nome seguro, limites, linha na conversa). Execução real contra o gateway do app no Chromium com `DataTransfer` de verdade: `relatório de vendas.csv` virou etiqueta, `enorme.bin` (11 MB) recebeu aviso, a mensagem levou o anexo e o arquivo apareceu em `~/.zylos/espacos/<id>/anexos/` (print). Lote 10 (#81): pasta solta com até 5 arquivos vira anexos; maior pergunta e vira coleção de documentos (índice do F22, só as extensões que o índice lê, pula `.git`, `node_modules` e afins, até 2000 itens e 30 MB por arquivo); `executar` aceita `colecoes` (até 5, conferidas no índice) e cita na tarefa para o `documentos.buscar`. Teste `colecao_solta_no_chat_vai_citada_na_tarefa` (nota na tarefa, 422 `colecoes-demais` e `colecao-inexistente`) e 3 testes no cockpit (corpo, decisão por tamanho, extensões e nome). E2E no app instalado, Windows x64 e arm64 (head `e87f43d`): arrasto OLE de verdade (objeto de dados do shell e `DoDragDrop`, começando numa janela de origem como no Explorer) soltou `relatório de vendas.csv` no campo do chat e ele virou anexo; a pasta "Manual do Produto" (9 arquivos e um `.git`) perguntou "9 arquivos (8 dá para indexar)" e virou "coleção Manual do Produto (8 documentos)". Rust: ok |
| 19.B8 | Pasta de trabalho local | ✅ | #67, #81 | Desktop `pastas.rs`: `ligar` confere bot e pasta (canônica, existe, não é a raiz nem a pasta do usuário inteira), escreve `[espaco] pasta` e `somente_leitura` no `bot.toml` com `toml_edit` (o resto do arquivo fica igual) e anota em `pastas_ligadas`; o gateway embutido recebe `ZYLOS_PASTAS_APROVADAS` com essas pastas; comandos `escolher_pasta` (diálogo nativo, só pelo Rust), `pastas_ligadas`, `ligar_pasta`, `desligar_pasta`. Gateway: `[espaco] somente_leitura` novo; `ajustar_para_pasta_real` tira as ferramentas que escrevem na pasta só leitura e, com escrita, põe as de escrita local em `aprovacao.sempre` (vence o `nunca` do bot) | 2 testes no desktop (escreve e tira o `[espaco]` mantendo comentário e seções; recusa bot com `..`, bot inexistente, pasta inexistente, arquivo e `/`) e 1 no gateway (só leitura sem nenhuma ferramenta de escrita; com escrita, `arquivos.escrever` e `arquivos.editar` pedem aprovação mesmo com `nunca = ["arquivos.*"]`). App real: bot com `[espaco] pasta` recebeu 403 "pasta não aprovada" sem a ligação no `desktop.json`; com a ligação, o processo do gateway recebeu `ZYLOS_PASTAS_APROVADAS=/tmp/e2e/projeto` e a execução começou. Diferença do plano: toda escrita na pasta real pede aprovação, não só a primeira (mais seguro; afrouxar exige lembrar a aprovação entre execuções). Tela nas preferências (19.C2): no app real, ligar o bot `analista` a `/tmp/e2e/projeto` escreveu o `[espaco]`, o gateway reiniciado recebeu `ZYLOS_PASTAS_APROVADAS` e "Desligar" tirou a seção. E2E no app instalado, Windows x64 e arm64 (head `e87f43d`, #81): "Escolher…" abriu o diálogo nativo "Escolha a pasta de trabalho do bot", o teste escolheu `projeto do bot` nele, o caminho voltou para a tela, "Ligar" escreveu o `[espaco]` no `bot.toml` e "Desligar" tirou. Rust: ok |
| 19.B9 | Chaves no cofre do sistema | ✅ | #67 | `segredos.rs` com `keyring` (Credential Manager, Keychain, Secret Service via zbus, sem libdbus): `desktop.json` guarda só os nomes (`chaves_no_cofre`), os valores ficam no cofre; na partida cada chave vira variável do processo do gateway embutido (`GatewayControle::iniciar_com_ambiente`, `trocar_ambiente` + reinício quando muda); comandos `chaves_no_cofre`, `guardar_chave` (confere lendo de volta), `apagar_chave` e `importar_chaves_hermes` (lê `HERMES_HOME`, `%LOCALAPPDATA%\\hermes` ou `~/.hermes`, guarda `*_KEY`, `*_TOKEN`, `*_SECRET`, `*_PASSWORD` e apaga o `.env` só se ele tinha apenas chaves); `salvar_config_desktop` não mexe na lista. Nenhum valor vai para log ou resposta | 4 testes com cofre em memória (nomes, `.env` com aspas e `export`, guardar/apagar, importar que só apaga arquivo só de chaves) e 2 ignorados contra o cofre de verdade, rodados aqui com gnome-keyring: guardar, ler e apagar ok; importação real do `.env` de teste apagou o arquivo. App real: com `FALSA_KEY` só no cofre e o `.env` apagado, o processo do gateway recebeu a variável e o bot `calc` executou; sem o nome na lista, o gateway respondeu 424 "Chave de API faltando" (controle). Na primeira vez num chaveiro recém-criado o Secret Service falhou até existir a coleção `login`. Telas prontas (#67): no app real, a chave colada no assistente foi para o cofre, o gateway reiniciou com ela e o provedor passou a "chave pronta" e respondeu ao "Testar"; apagar pelas preferências tirou o nome e reiniciou o gateway. Rust: ok |
| 19.B10 | Iniciar com o sistema | ✅ | #67 | `inicio.rs` com `tauri-plugin-autostart` (desligado por padrão; liga com `--minimizado`); item marcável "Iniciar com o Windows" ("com o sistema" fora do Windows) na bandeja, que mostra o estado lido do sistema; comandos `inicio_com_sistema` e `definir_inicio_com_sistema` para o assistente e as preferências; partida com `--minimizado` não cria a janela à vista e o `window-state` não restaura visibilidade; segunda partida com `--minimizado` não traz a janela | 1 teste do argumento. App real: o item da bandeja criou `~/.config/autostart/Zylos.desktop` com `Exec=... --minimizado` e marcou o item; desmarcar apagou o arquivo; partida com `--minimizado` subiu o gateway sem janela à vista e "Abrir Zylos" na bandeja mostrou o cockpit carregado (print). Pergunta no assistente e nas preferências (#67): marcar no app real criou o `Zylos.desktop` com `--minimizado`. Rust: ok |
| 19.B11 | Menu da aplicação e atalhos | ✅ | #67, #72 | `tabs.rs`: `Ctrl+N` (chat com o campo em foco), `Ctrl+Shift+A` (aprovações, vale até digitando), `F5` (recarregar), além de `Ctrl+K`, `Ctrl+1..9` e `Ctrl+Q` que já existiam; no navegador `Ctrl+N` e `F5` continuam com o navegador | 1 teste novo de atalhos. App real com xdotool: `Ctrl+Shift+A` abriu aprovações (também com o foco no campo de texto), `Ctrl+N` levou ao chat e o texto digitado caiu no campo, `F5` recarregou (print). `Ctrl+,` abre as preferências (#67; teste de atalho e app real com xdotool). Menu da aplicação no macOS (#72, `menu_app.rs`, só `cfg(target_os = "macos")`): Zylos (Sobre, Preferências… `Cmd+,`, Serviços, Ocultar, Sair `Cmd+Q`), Arquivo (Nova conversa `Cmd+N`, Pergunta rápida), Editar (desfazer, recortar, copiar, colar, selecionar tudo: sem eles o `Cmd+C`/`Cmd+V` não funciona na WebView), Ver (paleta `Cmd+K`, recarregar, tela cheia), Ir (Aprovações `Cmd+Shift+A`), Janela e Ajuda; os itens de tela chegam ao cockpit pelo `zylos:abrir` (destinos novos aceitos, teste). 3 testes do menu (ids sem cruzar com a bandeja, destinos aceitos pelo cockpit, atalhos iguais aos do teclado); o job Desktop do CI passou a rodar no `macos-latest` (clippy e testes). Windows e Linux seguem sem menu. Rust: ok |
| 19.C1 | Assistente inicial no cockpit | ✅ | #67 | `components/assistente_inicial.rs` (desktop e navegador) com peças em `configuracao.rs`: abre sozinho só na primeira vez sem nenhum bot (`zylos.assistente.feito` no `localStorage`), "Pular" a qualquer hora e reabre pelas preferências. Passos: (1) boas-vindas e idioma; (2) provedores com os principais primeiro (Anthropic, OpenAI, OpenRouter, NVIDIA, Ollama, LM Studio; "mostrar todos"), "Testar" (`GET /provedores/:nome/modelos`, erro com o `title` e o `detail` do gateway), chave colada vai para o cofre no desktop (no navegador, onde pôr a chave) e "Procurar servidores locais" (`/provedores/descobrir`, "Adicionar" grava a ficha); (3) modelo padrão e modelo barato sugerido (haiku, mini, flash...), que vira `[modelos] resumo` no `bot.toml` (`POST /personas/:id/instalar` aceita `modelo_barato`); (4) executores (`/sistema/executores`, com o que fazer para ligar cada um); (5) busca: rota nova `GET /sistema/busca` diz o que está em uso e sonda o SearXNG; no desktop a URL vira `ZYLOS_SEARXNG_URL` no gateway embutido (comando `definir_busca`) e a chave do Brave vai para o cofre; (6) primeiro bot: assistente geral, pesquisador web ou analista de planilhas, ou qualquer persona da biblioteca; (7) só no desktop: iniciar com o sistema, notificações e importar configuração antiga; (8) "Fazer a primeira pergunta" abre o chat com o bot escolhido e o exemplo que usa ferramenta já no campo. Diferença do plano: servidores locais são procurados ao apertar o botão (Ollama e LM Studio já aparecem na lista para testar), não varridos sozinhos | Testes: 5 do assistente (passos por plataforma, abrir só na primeira vez, avançar só com o passo resolvido, perguntas com ferramenta, plural), 3 de `configuracao.rs`, `texto_do_problema`, `instalar_com_modelo_barato_escreve_o_resumo` (empresa), 2 no gateway (`busca_do_ambiente`, sonda do SearXNG contra servidor falso: ok, sem JSON e fora do ar), `endereco_do_searxng` no desktop. E2E no Chromium contra o gateway: abre sozinho, provedor sem chave mostra o motivo, "Testar" lista 2 modelos, barato sugerido, bot criado com `resumo = "falso/falso-mini"`, primeira pergunta no chat e execução, não reabre ao recarregar. App real (Xvfb): tudo acima mais a chave no cofre, SearXNG falso salvo e "SearXNG respondeu", iniciar com o sistema e importar (prints em `f19-desktop/`). Achados corrigidos no caminho: o desktop dizia "pronto" enquanto o gateway antigo ainda encerrava (agora marca "reiniciando" ao pedir o reinício) e o SSE do cockpit não voltava depois do segundo reinício (agora o laço vê o `EventSource` fechado e reconecta; conferido com 3 reinícios seguidos, `active_streams: 1`). Rust: ok |
| 19.C2 | Preferências | ✅ | #67, #72 | Aba nova "Preferências" (grupo Configuração, paleta e `Ctrl+,`): assistente inicial de novo, idioma e tema, provedores e chaves, busca, executores; no desktop também atalho da pergunta rápida (conferido antes de gravar), notificações por tipo e "não perturbe", iniciar com o sistema, fechar esconde na bandeja, chaves no cofre (só os nomes; guardar e apagar), pastas ligadas (bot, "Escolher…" com o diálogo nativo, só leitura ou escrita, desligar), gateway já rodando ou remoto (URL e token, o token fica guardado e não volta) e abrir as pastas de dados e de logs; "O Zylos não envia telemetria". `salvar_config_desktop` mantém chaves, pastas e SearXNG, que têm comandos próprios | Teste de atalho e nome de chave. App real: atalho trocado para `Alt+K` passou a abrir a pergunta rápida; notificação "concluídas" desligada gravou no `desktop.json` sem perder chaves, pastas nem a URL da busca; pasta ligada e desligada; chave apagada. Canal de atualização com tela desde #68. **Modelo padrão global (#72):** `padrao = "provedor/modelo"` no `provedores.toml`; bot com `provedor = "padrao"` segue o padrão (o `modelo` do bot vence o do padrão); rotas `GET/PUT /provedores/padrao` (422 `padrao-invalido`, e `sem-modelo-padrao` quando o bot pede o padrão e não há); seção "Modelo padrão" nas Preferências e o assistente inicial grava o padrão e instala a persona nele; testes no `zylos-pensar` (2), no gateway (API ida e volta) e no `zylos-empresa`. **Mover dados (#72):** "Mover dados…" escolhe a pasta, o gateway para, a cópia é conferida (arquivos e bytes copiados contra o destino), a base guarda só `pasta-de-dados.txt` e a pasta antiga é apagada na partida seguinte; cópia que falha é desfeita e o app reabre com os dados onde estavam; 4 testes (ida e volta com limpeza, destinos ruins, endereço quebrado, limpeza nunca apaga quem contém os dados). E2E do app instalado no Windows: ida para `outro disco\Zylos` em 10,2 s (a base ficou só com o endereço) e volta (a tela mostrou a pasta nova, a de fora foi apagada). Rust: ok |
| 19.C3 | Importar configuração existente | ✅ | #67 | `importar.rs`: `detectar` acha `~/.zylos` (e os bots de lá, que o gateway embutido já usa), o `.env` do Hermes (só nomes das linhas que parecem chave) e o desktop antigo (`~/Zylos/desktop-config.json`: `gateway_url` quando não era o `localhost:3000` padrão, e os bots de `agents_root`, padrão `~/Zylos/agents`, que ainda não existem em `~/.zylos/bots`); `copiar_bots` copia sem sobrescrever e ignora links simbólicos. Comandos `detectar_configuracao` e `importar_bots_antigos`; as chaves vão pelo `importar_chaves_hermes` do 19.B9 | 4 testes: máquina vazia não oferece nada; acha os três lugares com nomes ruins, bot repetido e pasta sem `bot.toml` fora; gateway antigo padrão não é oferecido; link simbólico não entra na cópia. O assistente oferece a importação no passo "Neste computador" (#67): no app real achou `FALSA_KEY` no `.env` do Hermes, "Importar" guardou no cofre sem apagar o arquivo e o gateway reiniciou com ela. Rust: ok |
| 19.D1 | CSP real | ✅ | #68 | `tauri.conf.json`: `default-src 'self'`; `connect-src` com `ipc:`, `http://ipc.localhost`, `127.0.0.1`/`localhost` em qualquer porta (a porta do embutido é escolhida na partida) e `https:`/`wss:` para o gateway remoto (19.A4); `img-src 'self' data: blob:`; `style-src 'self' 'unsafe-inline'` (estilos inline do Leptos; `dangerousDisableAssetCspModification: ["style-src"]` para o Tauri não pôr hash e anular o `unsafe-inline`); `script-src 'self' 'wasm-unsafe-eval'` (o Tauri acrescenta os hashes dos scripts inline do HTML); `frame-src`/`object-src 'none'`, `form-action 'none'`, `base-uri 'self'`. Conteúdo vindo de agente não vira script: a interface gerada (F11) só põe SVG montado pelo próprio cockpit, e o CSP barra script inline | App real no Xvfb com o CSP compilado (conferido no binário): cockpit, WASM, estilos, SSE do painel, chat ao vivo ("Dá 4.") e pergunta rápida funcionando (prints `seguranca-*.png`). Os links de CSV da análise viraram download pelo fetch com token (link comum não leva o token). Falta ver no WebView2 do Windows (19.F2). Rust: ok |
| 19.D2 | Capabilities mínimas | ✅ | #68 | `build.rs` declara os 25 comandos no manifesto do app (`AppManifest::commands`): um comando só responde à janela cuja capability o lista. Principal: `core:event:allow-listen/unlisten` e os 21 comandos que o cockpit usa (sem `core:default`, sem fs, shell, opener ou diálogo pelo front; a pasta é escolhida pelo Rust). Pergunta rápida: arrastar a janela, `estado_gateway`, `esconder_rapida`, `abrir_no_principal` e nada mais | Teste `tests/capabilities.rs` com o runtime falso do Tauri e as capabilities de verdade: a pergunta rápida não alcança `guardar_chave`, `apagar_chave`, `ligar_pasta` nem `salvar_config_desktop`; a principal não alcança `esconder_rapida`, `abrir_no_principal`, `status` nem `mostrar_janela`; janela sem capability não alcança nada. App real: preferências, cofre e pergunta rápida (pergunta, resposta "Dá 6." e "Abrir no Zylos" levando à execução na principal) funcionam com as listas novas. Rust: ok |
| 19.D3 | Token local | ✅ | #68 | Desktop: token de 32 bytes aleatórios (`OsRng`) novo a cada partida, passado ao gateway embutido em `ZYLOS_TOKEN_PROCESSO` (e `ZYLOS_AUTH_SECRET` herdado é tirado do processo filho), injetado no `__ZYLOS__` do cockpit e usado pelo próprio desktop (saúde, SSE do painel, aprovar pela notificação, encerrar). Gateway: `token_processo.rs` recusa com 401 todo pedido sem o token (cabeçalho `Bearer` ou `?access_token=` só nas rotas de SSE/WebSocket), menos a saúde, comparando sem sair cedo; continua só em `127.0.0.1` e a trava de origem e o CORS seguem valendo. Cockpit: o token do app vale antes de um login antigo guardado no navegador. Corrigido junto: os eventos ao vivo de fluxo aceitam `?access_token=` | 3 testes no gateway (sem token só a saúde, token errado, query só em SSE, sem variável nada muda) e 1 no desktop. App real: o processo do gateway recebeu o token de 64 caracteres; `curl` sem token em `/execucoes` e `/bots` e `POST .../decidir` deram 401, com o token 200, saúde 200 sem token. Rust: ok |
| 19.D4 | Assinatura de código no Windows | ➖ | — | Decisão do Victor (2026-11-29): "pode deixar o aviso do windows, por enquanto o sistema é só para mim". A assinatura continua configurável por segredos (19.E*), sem segredo o build sai sem assinar | — |
| 19.D5 | macOS e Linux | 🟡 | #68 | Linux: job `pacotes-linux` no `release.yml` (Ubuntu 22.04, para a glibc do AppImage servir nas distros de hoje) monta AppImage e `.deb` com o gateway embutido e confere que o `.deb` leva `usr/bin/zylos-gateway`; o release ganha `SHA256SUMS.txt` com todos os arquivos. O AppImage se atualiza sozinho (19.E1); no `.deb` o atualizador fica desligado e diz para atualizar pelo gerenciador de pacotes. macOS: falta a conta Apple Developer (pendência externa) | `cargo tauri build` local com o sidecar: `Zylos_1.0.0_amd64.AppImage` e `.deb` (o `.deb` com `zylos-desktop` e `zylos-gateway` em `/usr/bin`), os dois com `.sig`; o AppImage abriu no Xvfb, subiu o gateway embutido e atualizou para 1.0.1 (19.E1). O passo de `SHA256SUMS` e `latest.json` do `publicar` foi rodado à mão com os pacotes locais. **Falta:** macOS assinado e notarizado. Rust: ok |
| 19.E1 | Atualizador assinado | ✅ | #68 | `atualizacao.rs` com `tauri-plugin-updater`: chave pública minisign no `tauri.conf.json` (par gerado nesta fase; a privada vai para o segredo `TAURI_SIGNING_PRIVATE_KEY`), procura 30 s depois de abrir e a cada 6 h (`procurar_atualizacoes`, ligado por padrão), baixa em segundo plano, avisa (notificação e bandeja) e instala com "Reiniciar agora" ou sozinho ao fechar o app (depois de parar o gateway). Canal estável (`releases/latest/download/latest.json`) ou beta (release fixo `canal-beta`), escolhido em Preferências → Atualizações, que mostra a versão instalada, o estado, as notas da versão e os botões. Desligado na versão de desenvolvimento e no `.deb`. `release.yml`: com o segredo, NSIS e AppImage saem com `.sig` e o `publicar` monta o `latest.json` (Windows e Linux) para o release da tag (estável, tag sem `-`) e para o `canal-beta`; sem o segredo os pacotes saem sem atualização automática e o job avisa | 3 testes no desktop (onde roda, endereço por canal, estado em JSON) e 1 no cockpit (textos). Ponta a ponta no Xvfb: AppImage 1.0.0 assinado com a chave nova, servidor local com o `latest.json` montado pelo mesmo `jq` do `release.yml` e o AppImage 1.0.1; o app achou a 1.0.1 em 30 s, baixou, conferiu a assinatura e mostrou "pronta" com as notas (print `atualizacao-pronta.png`); "Reiniciar agora" trocou o arquivo do AppImage (md5 igual ao da 1.0.1) e reabriu na 1.0.1 "na versão mais nova" (print `atualizacao-instalada.png`). Controle: um `latest.json` de 1.0.2 com a assinatura de outro pacote deu "The signature verification failed" e nada foi instalado (print `atualizacao-assinatura-recusada.png`). **Pendência do Victor:** salvar a chave privada como segredo do repositório. Rust: ok |
| 19.E2 | Atualização segura do gateway | ✅ | #68 | `backup_gateway.rs`: o gateway embutido vem dentro do app, então a versão dele é a do pacote. Antes da primeira partida de uma versão nova, `<dados>/data` (todos os bancos) é copiado para `<dados>/backups/antes-de-<versão>-<unix>/`; pronto o gateway, a versão vai para `<dados>/versao-do-gateway` e ficam as 3 cópias mais novas. Se a versão nova não sobe (3 partidas ruins), a pasta de bancos volta a ser a da cópia e a tela de erro diz qual versão rodava antes; "tentar de novo" copia de novo antes de subir. Instalação nova não copia; instalação anterior a esta anotação copia (versão anterior "desconhecida"). F18.4 (backup pela CLI) continua separado | 3 testes de unidade (sem cópia na instalação nova e na mesma versão; versão nova copia e a falha restaura, inclusive tirando o banco que a versão nova criou; instalação antiga copia e só 3 cópias ficam) e 1 de ciclo com o gateway falso (1.0.0 → 1.1.0 que "migra" o banco e não sobe: mensagem com a versão 1.0.0 e o banco de volta; corrigido, sobe e anota 1.1.0). App real (AppImage): a primeira partida copiou os bancos ("gateway mudou de desconhecida para 1.0.0") e anotou 1.0.0. Rust: ok |
| 19.E3 | Diagnóstico | ✅ | #68 | `diagnostico.rs` + comando `gerar_diagnostico`, botão em Preferências → Ajuda: `.zip` em `<dados>/diagnosticos/` com `resumo.json` (versão, SO, arquitetura, situação do gateway e as respostas de `/health`, `/sistema/executores` e `/sistema/busca`, o que o `doutor` confere), `desktop.log` e `gateway.log` (últimas 2.000 linhas) e `desktop.json` sem o token do remoto. Mascaramento (`logs::mascarar`): valores das chaves do cofre, token do processo e do remoto viram `••••`; o detector do F14 (`zylos-egress`) tira chaves, tokens, senhas, e-mails, telefones, CPF e cartões; sequências hex de 40+ caracteres (tokens de partidas antigas) também saem; no JSON só os textos são mascarados (a estrutura continua válida). Abre a pasta com o arquivo; nada é enviado | 3 testes (zip com as 4 partes e sem segredo; JSON mascarado continua JSON; segredos conhecidos, detector, hex longo e cores do terminal). App real: chave guardada no cofre pelas preferências e uma linha com a chave, o token do processo e um e-mail gravada no log do gateway; o zip gerado pelo botão saiu com `segredo •••• e token •••• e email ***@exemplo.com`, `grep` não achou nenhum dos três, `resumo.json` válido com sistema, saúde, executores e busca. Achado e corrigido na auditoria: o cofre (zbus) não pode ser lido dentro do runtime async (o primeiro clique travou em "Gerando…"); agora lê numa thread comum. Rust: ok |
| 19.E4 | Logs | ✅ | #68 | `logs.rs` (sem plugin: escritor próprio para o `tracing`): `desktop-AAAA-MM-DD.log` e `gateway-AAAA-MM-DD.log` na pasta de logs dos dados do app (`%APPDATA%\\Zylos\\logs` no Windows), parte nova (`.1.log`, `.2.log`) a cada 10 MB, arquivos com 7 dias ou mais apagados na partida e na virada do dia; o desktop grava no terminal e no arquivo, o gateway embutido no seu arquivo diário. Comando `ler_logs` (fonte `desktop` ou `gateway`, até 5.000 linhas, mascaradas) e painel "Logs do app" na aba Logs do cockpit (só no desktop; mais novas primeiro, atualizar, abrir a pasta) | 3 testes (datas, rotação por tamanho e por dia com limpeza do que tem 7 dias, últimas linhas juntando arquivos) e o teste de ciclo do gateway lendo o arquivo do dia. App real: os dois arquivos do dia criados na partida; a aba Logs mostrou as linhas do gateway (print `logs-do-app.png`). Rust: ok |
| 19.E5 | Metadados do pacote | ✅ | #59 | `productName` Zylos, `identifier` dev.zylos.desktop, `homepage` do repositório real, `upgradeCode` novo (`c388fbd8-...`, nunca trocar), ícones completos com `icon.icns` gerados por `cargo tauri icon`, versão do workspace | `cargo tauri build --bundles deb` → `Zylos_1.0.0_amd64.deb` com `zylos-desktop` e o sidecar `zylos-gateway` em `/usr/bin`. Rust: ok |
| 19.E6 | Instalador NSIS | ✅ | #68, #70 | `tauri.conf.json`: modo por usuário (sem administrador), pt-BR e inglês pelo idioma do sistema (o seletor saiu no #70: na atualização ele abria a caixa "Installer Language" e o instalador ficava parado), atalho no menu Iniciar e a opção de atalho na área de trabalho que o NSIS do Tauri traz na última página, `webviewInstallMode: embedBootstrapper` (instala o WebView2 no Windows 10 que não tem), atualização em modo `passive`. `windows/hooks.nsh`: antes de instalar ou desinstalar encerra o `zylos-gateway` desta instalação (só o da pasta do app, por PowerShell; um gateway instalado à parte não é tocado); ao desinstalar com "apagar os dados do aplicativo" marcado apaga também `%APPDATA%\\Zylos` (bancos, configuração, logs), nunca numa atualização | Os ganchos compilam no `makensis` 3.09 dentro de um instalador mínimo e o comando do PowerShell sai com `$_` e `$INSTDIR` certos no executável. Windows de verdade (runner do GitHub, #70): `/S` instala em `%LOCALAPPDATA%\\Zylos` sem administrador, a atualização em `passive` troca o app e o gateway, e a desinstalação silenciosa remove o executável. Instalador de 25,2 MB. Rust: ok |
| 19.E7 | Sidecar e cockpit no pacote | ✅ | #68 | O `beforeBuildCommand` do Tauri já compila o cockpit com `trunk build --release` (o `release.yml` instala o trunk antes); o `release.yml` copia o `zylos-gateway` do job de binários com o nome de sidecar de cada alvo (`-x86_64-pc-windows-msvc.exe`, `-x86_64-unknown-linux-gnu`) e agora confere o pacote: o MSI tem que listar o `zylos-gateway` e o `.deb` tem que ter `usr/bin/zylos-gateway`, senão o job falha. `binaries/` no `.gitignore`. O `python.wasm` do F17 fica fora do pacote (26 MB, baixado na primeira execução com hash conferido) | `cargo tauri build` local com o mesmo `--config` do release: o cockpit compilado pelo `beforeBuildCommand` entrou no app, o AppImage abriu o cockpit e subiu o gateway embutido do próprio pacote (pid do `usr/bin/zylos-gateway`). Rust: ok |
| 19.E8 | Windows ARM64 | ✅ | #72 | Runner `windows-11-arm`, compilação nativa (clang para o `ring`; `wasm-bindgen` e `wasm-opt` de x64 emulados, porque o Trunk não os tem para ARM64). Release: gateway, CLI e instalador NSIS ARM64 (sem MSI); `latest.json` ganha `windows-aarch64` quando o instalador sai assinado | E2E do app instalado também em ARM64 (matriz x64/arm64 no `desktop-e2e.yml`, msedgedriver arm64, plataforma do atualizador pela arquitetura): no `windows-11-arm` todos os cenários passaram, inclusive atualização 1.0.0 → 1.0.1 pelo `latest.json` e mover dados; instalador 21,2 MB, chat utilizável em 0,9 s, memória privada 159 MB. Rust: ok |
| 19.F1 | Desktop no CI | ✅ | #59, #70 | Job `desktop` no `ci.yml` em `ubuntu-latest` e `windows-latest`: clippy `-D warnings` e testes com `--features teste`; `--exclude zylos-desktop` (crate apagado) tirado dos outros jobs | Local: clippy limpo e 16 testes passando. CI do #70 verde nos dois sistemas (`Desktop (ubuntu-latest)` e `Desktop (windows-latest)`), mais o job `App instalado (Windows)` do 19.F2. Rust: ok |
| 19.F2 | E2E do app instalado | ✅ | #70 | Crate `apps/zylos-desktop/e2e` (Rust, WebDriver por HTTP com `reqwest`): instala o NSIS com `/S`, abre o app de verdade com provedor falso e pasta de dados própria e dirige a WebView pelo WebDriver. No Windows o `msedgedriver` se anexa à WebView2 pela porta de depuração, que o app só abre com `ZYLOS_DESKTOP_PORTA_DEPURACAO` (sem a variável nada muda). Workflow `desktop-e2e.yml` em `windows-latest`; relatório em markdown no resumo do job | Windows, run do #70: instalar ✅, primeira vez ✅ (assistente inicial, "Dá 42." com `matematica.calcular`, aprovação pelo cartão, o X esconde a janela e app e gateway seguem vivos, sair sem gateway sobrando), desinstalar ✅. Linux local: primeira vez ✅. Achado: no runner a WebView2 às vezes não fica pronta na primeira partida; o teste tenta de novo uma vez e avisa no log. Achado (02/12): no Windows ARM64 o desinstalador NSIS (x86, emulado) leva de 70 s a mais de 90 s e o prazo de 90 s deixava o job vermelho de vez em quando; o prazo passou a 300 s e a falha agora diz quanto tempo passou e se o desinstalador ainda roda (#101). Rust: ok |
| 19.F3 | Teste de atualização | ✅ | #70 | O CI monta os instaladores 1.0.0 e 1.0.1 com uma chave só do teste e serve o `latest.json` em 127.0.0.1 (só esses instaladores aceitam http; a assinatura continua conferida). O E2E clica "Procurar agora" e "Reiniciar agora" | Windows: a 1.0.1 subiu com o bot e os bancos de antes, e a cópia `antes-de-1.0.1-*` foi feita. O teste achou dois defeitos de produto, corrigidos: o atualizador do Windows sai com `std::process::exit` sem passar pelo `RunEvent::Exit`, o gateway embutido ficava rodando e o instalador não conseguia trocar o `zylos-gateway.exe` (agora "Reiniciar agora" encerra o gateway antes); e o seletor de idioma do NSIS parava a atualização. O instalador reabre o app com o ambiente do Explorer, então o teste reabre a versão nova com a pasta de dados dele. Rust: ok |
| 19.F4 | Teste de queda | ✅ | #70 | O E2E mata o gateway no meio de uma execução e confere que outro sobe e a execução termina | Windows: novo gateway em 1,3 s e a execução terminou. Linux local: mesmo resultado. Rust: ok |
| 19.F5 | Medidas | ✅ | #70 | O E2E mede o instalador, a partida e a memória da árvore de processos (app, WebView2 e gateway). No Windows a meta vale para a memória privada de cada processo (`GetProcessMemoryInfo`); a soma do working set conta mais de uma vez as páginas divididas entre os processos da WebView2 e vai no relatório só como informação | Windows: instalador 25,2 MB (meta < 40 MB), chat utilizável 0,9 a 2,4 s depois de abrir (meta < 3 s), memória privada 162 a 164 MB parada (meta < 250 MB; working set somado 428 a 435 MB), primeira partida até o assistente 8 a 12 s. Linux local: assistente em 1,5 s, chat em 1,5 a 2,7 s, cerca de 210 MB residentes. Rust: ok |
| 19.G1 | Ferramentas `computador.*` | ✅ | #75 | `zylos-ferramentas/src/computador.rs`: `computador.listar_janelas`, `focar_janela`, `capturar_tela`, `clicar`, `digitar` e `tecla`, registradas só quando o gateway recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN` (o desktop passa os dois só com o controle ligado). Cada chamada vai ao servidor local do desktop (127.0.0.1, token por processo), que faz a ação com `xcap` (janelas e prints) e `enigo` (mouse e teclado). Todas pedem aprovação por padrão; cada print fica em `dados/computador/<execução>/` e entra no rastro da execução | Testes do crate (todas pedem aprovação; sem o canal nenhuma é registrada) e do desktop com máquina falsa (15 no `computador`): clique mapeado da imagem para a tela e conferido na janela, digitar respeita senha e títulos, foco roubado volta para a janela do agente antes de digitar, nomes de pasta seguros. E2E no Windows x64 e arm64 (#75): listar → focar → digitar → capturar escreveu "Olá do Zylos" no Bloco de Notas, 3 prints guardados. Rust: ok |
| 19.G2 | Modo assistido | ✅ | #75 | Barra no topo "Zylos: o agente está controlando o computador" (janela sem foco, sempre na frente) enquanto há ação nos últimos 20 s; Esc global (ou o botão Parar da barra) para todas as sessões, cancela a execução no gateway e avisa por notificação; ações seguintes da execução parada são recusadas. O Esc que cai logo depois de uma tecla do próprio agente é ignorado | Teste: parar recusa as ações seguintes da mesma execução e não as de outra. E2E Windows x64 e arm64: numa execução que aperta `a` a cada 2 s, o Esc parou em 0,9 s e a barra sumiu. Rust: ok |
| 19.G3 | Regras | ✅ | #75 | Desligado por padrão (`controle_computador.ligado` no `desktop.json`), tela "Controle do computador" nas Preferências, apps permitidos por bot (`apps_por_bot`, casando nome do processo ou título), nunca as janelas do próprio Zylos, títulos bloqueados por padrão (senhas, bancos, Pix) e nada de digitar em telas de login ou verificação; o bot ainda precisa liberar `computador.*` no `bot.toml` | 7 testes de regras: padrão desligado e com bloqueios, só apps liberados para o bot, senhas e bancos bloqueados pelo título, nunca digita em senha nem em tela de entrada, lista só o que o bot pode ver, clique cai na janela da frente, coordenadas da imagem voltam para a tela. No E2E o bot só tinha `notepad` liberado. Rust: ok |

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
| 21.1 | Avaliador de condições | ✅ | #90 | `zylos-fluxos::expressao` (sem `evalexpr`): comparação, `contem`, `comeca_com`, `em`, e/ou/não pt-en, severidade ordenada, limites de tamanho e profundidade; erro na validação do fluxo e do YAML do `zylos-soar` | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.2 | Webhook ligado ao executor | ✅ | #90 | `POST /soar/webhook/:origem` com HMAC por origem (segredo no cofre do tenant, aceita `X-Hub-Signature-256`); incidente por tenant lança os fluxos que casam e devolve `incidente_id`; repetição em 10 min, 30/min, corpo 256 KiB | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.3 | Passos que chamam o agente | ✅ | #90 | Nós `agente` e `humano` dos fluxos + `soar.avisar`, `soar.revogar_segredo` (humano ancestral aprovado por dono/admin) e `soar.abrir_issue`; saídas passam pelo egress | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.4 | Avaliar fundir com Fluxos | ✅ | #90 | Decidido: playbook = fluxo com gatilho `incidente` (ADR-063); o gateway não carrega mais o motor do `zylos-soar` | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.5 | Chave de auditoria no cofre | ✅ | #90 | Sai `[soar] audit_key` e o `AuditTrail` com chave fixa; trilha no livro de evidências (`soar_incidente`, `soar_execucao`, `soar_acao`) | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.6 | Painel com dados reais | ✅ | #90 | `soar_dashboard.rs` lê `/soar/playbooks`, `/soar/events`, `/soar/execucoes`, `/soar/modelos`; estado vazio honesto; aba de teste | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |
| 21.7 | Playbooks de exemplo | ✅ | #90 | `playbooks/soar/`: CI falhou → investigador + issue; segredo barrado → aprovação, revoga, avisa; site fora → investigador + Telegram | Rust: ok. Testes `tests/soar_api.rs` (6) e áreas tocadas verdes; clippy/fmt; binário real com webhook assinado → execução ok e livro `valida: true`; cockpit no navegador; auditorias f21-audit e v2 REJECTED, corrigidas; v3 isolada APPROVED |

**Aceite da fase F21** (auditoria com build, testes e execução real):

- [x] Webhook de teste → incidente, execução do playbook, passo do agente e evidência assinada no cockpit (2026-12-01: binário real + cockpit no navegador; [f21-audit-v3](../evals/audits/f21-audit-v3.md) APPROVED)

### F22 — Memória semântica local (ONNX)

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 22.1 | Embeddings ONNX locais | ✅ | #62 | `embeddings_onnx.rs`: tract + tokenizers, e5-large (padrão) e e5-small, SHA-256 conferido; `tests/modelo_local.rs` no job `rag-modelo` (Linux) e `rag-windows` | build+testes+CI; Rust: ok |
| 22.2 | Índice vetorial | ✅ | #62 | `sqlite-vec` (`vec0`, cosseno, por coleção) dentro do SQLite do índice; migração do índice antigo sem recalcular vetores (`tests/busca.rs`) | testes; Rust: ok |
| 22.3 | Busca híbrida | ✅ | #62 | FTS5/BM25 com raízes (Snowball PT) + vetor, RRF ponderado (0,7/1, k=10) e reordenador jina-v2 nos 20 primeiros (`tests/reordenador.rs`) | testes+CI; Rust: ok |
| 22.4 | Fatiamento melhor | ✅ | #62 | pedaços de 800/120 por título, parágrafo e página; `#` em bloco de código não vira seção (teste `comentario_em_bloco_de_codigo_nao_vira_secao`); 800 > 1.600 na avaliação (72% x 68%) | testes; Rust: ok |
| 22.5 | Memória do agente usa o mesmo motor | ✅ | #62 | `memoria.buscar` usa o mesmo `do_ambiente`; teste `modelo_local_acha_sinonimo_sem_palavra_em_comum` ("locação da sala comercial" → aluguel) no `rag-modelo` | testes+CI; Rust: ok |
| 22.6 | Conjunto de avaliação de 200 perguntas | ✅ | #62 | `evals/rag/` (25 documentos, 200 perguntas); `tests/avaliacao.rs` falha abaixo de 85%; resultado em `evals/rag/RESULTADO.md` | CI; Rust: ok |
| 22.7 | Citações no chat | ✅ | #62 | `documentos.buscar` devolve `fontes`; evento `CUSTOM zylos.fontes`; cockpit mostra as fontes e grava "Fontes: [1] ..." (teste `fontes_aparecem_sem_repetir_e_ficam_na_resposta`) | testes; Rust: ok |
| 22.8 | Reindexação incremental | ✅ | #62 | hash por pedaço: mudar um documento só recalcula o que mudou; trocar o modelo reindexa a coleção sozinho (`tests/busca.rs`) | testes; Rust: ok |
| 22.9 | Modelo local rápido em CPU sem AVX-512 | 🔵 | PR seguinte ao #80 | Achado no #80 (2026-12-01): no runner AMD EPYC 7763 (Zen 3, só AVX2) o e5-large int8 no `tract` levou 1970 s no primeiro documento da avaliação (47 pedaços), contra 33 s num EPYC 9V74 com AVX-512, cerca de 60 vezes mais lento. Parte 1 feita: pesos u8 do `MatMulInteger` (padrão do onnxruntime) são convertidos para i8 na carga (`pesos_u8_para_i8`, resultado idêntico bit a bit, teste `pesos_u8_viram_i8_sem_mudar_o_produto`; `ZYLOS_RAG_PESOS_U8=1` desliga); em emulação AVX2 (`TRACT_X86_KIND=amd TRACT_CPU_ISA=-avx512f`) i8 é ~1,8x mais rápido que u8. Novo exemplo `perfil_modelo` e passo de CI "Perfil do modelo local" medem 4 variantes no runner real para achar o resto da diferença | Aberto até o perfil do CI mostrar o tempo por pedaço no EPYC 7763 |

**Aceite da fase F22** (auditoria com build, testes e execução real):

- [x] ≥ 85% top-5 em 200 perguntas no CI com modelo local: **88,0%** (acerto@1 60%, MRR@10 0,712, 2,5 s/consulta) no job `rag-modelo` do PR #62, commit `64eabe2`; `evals/rag/RESULTADO.md`
- [x] Aba Documentos sem 404, coleções reais: gateway real (2026-11-30) listou, criou `rh/ferias.md`, buscou ("quantos dias de férias tenho" → Férias em 1º, por palavras e significado) e só a coleção inexistente deu 404 com problem+json; no cockpit, `colecao_que_nao_existe_cai_na_primeira` e o E2E Chrome verdes

### F23 — Cockpit sem casca

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 23.1 | Inventário das abas | ✅ | #88 | `docs/cockpit-abas.md` gerado pelo teste de navegador (`--inventario`): rotas que cada aba chamou de verdade, status, o que aparece e a situação (real / sem rota / erro; o SOAR sai como "sem rota", junto com as abas locais Logs, Voz, Temas e Colaboração) | local 2026-12-01: 44 abas, todas as rotas 2xx; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.2 | Consertar as três conhecidas | ✅ | #88 | Personalidades: `GET/POST /personalities`, `GET/DELETE /personalities/:slug`, registro em disco (`data/personalities.db`) com as padrão; painel lista, filtra, cria e apaga, sem "Sprint". Skills: `GET /skills/instaladas(/:nome)` (as mesmas pastas de `skills.listar`), painel com instruções e "Testar no chat"; o painel de benchmark falso (`benchmarks.rs`) saiu. Documentos já sem 404 desde o F22 | `personalities_api` 3 testes; navegador: Personalidades mostrou as 6 padrão, Skills e Documentos 2xx; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.3 | Reduzir as abas | ✅ | #88 | `tabs::Area` com 7 áreas (Conversar, Agentes, Trabalho, Conhecimento, Qualidade, Governança, Sistema); 6 experimentais (avatares, temas, reações, voz, colaboração, federação) só com "Modo avançado"; teste `cada_aba_mora_em_uma_area_so`; a paleta de comandos também esconde as experimentais fora do Modo avançado, lido ao carregar a página (`build_static_index_has_pages_and_commands`) | cockpit `--lib` 267 testes; navegador clica cada aba pela barra; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.4 | Teste de navegador por aba | ✅ | #88 | crate `zylos-cockpit-navegador` (Rust, WebDriver no chromedriver): gateway real com dados vazios, abre cada aba pela barra, falha com erro de console (SEVERE) ou requisição 4xx/5xx/falha de rede, salva captura por aba e relatório; job `navegador` no CI | local 2026-12-01 (Chrome 158): **44 de 44 abas sem erro**; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.5 | Remover simulação | ✅ | #88 | Metas com escrita real (`POST /goals`, `/goals/:id/status`, `/goals/:id/krs`, `/goals/krs/:kr`, `GET /goals/:id/detalhe`; em disco `data/goals.db`) e painel de OKRs; Tarefas = quadro de todas as empresas; DAG do Swarm = árvore real de execuções e subagentes (`pai_id` no resumo da execução); laços de consulta param ao fechar a aba (`components/vivo.rs`); o teste de navegador ganhou "parado no Chat" (pega consulta de aba fechada: falhou no código antigo com `/sentinel/*`, passa no novo) e "jornadas" (cria meta e personalidade pela interface). Os componentes mortos `PresenceIndicator`/`ConflictResolver` do `auth_login.rs` (CRDT de mentira, nunca usados; a tela real de conflito é o `collab_panel.rs`) saíram junto com a linha em `scripts/simulados_permitidos.txt`. Fica para o F21: dados de exemplo do SOAR | `goals_api` 4 testes; navegador local: 46 de 46 itens sem erro; Rust: ok; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.6 | Acessibilidade | ✅ | #88 | axe-core (baixado no teste, conferido por sha256) roda em cada aba do teste de navegador e cada violação WCAG 2.1 A/AA vira erro; corrigidos: `aria-*` proibido no contêiner de avisos, contraste do texto apagado, `select` sem nome, região rolável sem foco, lista com `div`; jornada "aprovação pelo teclado" cria um pedido, vai com Tab até "Permitir uma vez" e aperta Enter, e confere no gateway que não sobrou pendente. Sem `ZYLOS_NAV_AXE` o teste para (pular só com `ZYLOS_NAV_SEM_AXE=1`, de propósito) | navegador local com axe: 46 de 46 sem erro; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.7 | Desempenho | ✅ | #88 | O teste de navegador mede o tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s/40 ms: frio (primeira visita, sem cache) até a casca montar, quente até barra lateral e painel sem esqueleto; acima de 3 s (`ZYLOS_NAV_INTERATIVO_MS`) a linha `abertura` vira erro. Abas pesadas já vão no módulo `extras` carregado sob demanda; o CI segue barrando módulo principal acima de 1 MB gzip | release local: frio 1,3 a 1,5 s, quente 0,3 a 0,4 s; principal 2,1 MB (816 KB gzip), extras 1,8 MB (692 KB gzip); mordida: com limite de 1 s a linha `abertura` falha (1264 ms); auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.8 | i18n completa | ✅ | #88 | Texto de tela com as duas línguas lado a lado: `t!("Salvar", "Save")` e `tf!("{n} casos", "{n} cases")` (esquecer o inglês não compila); cerca de 1.100 textos das telas, avisos, erros e rótulos traduzidos, e os painéis que estavam em inglês (Segurança, Consciência dos agentes, Evolução de skills, Governança, Auditor da frota) ganharam o português. O idioma fica no navegador (`zylos-idioma`) e trocar recarrega a página, assim o módulo `extras` também troca. Testes: `textos_da_tela_passam_pela_traducao` falha se um texto de `view!` (nó de texto ou `placeholder`/`title`/`aria-label`/`alt`) ficar sem `t!`; `chaves_do_codigo_existem_nos_dois` agora lê todos os arquivos (antes, uma lista fixa de 6). Jornada "idioma" no navegador troca para inglês em Preferências, confere "Language" e "Create goal" (Metas) e volta. Fora: os dados de exemplo do SOAR (F21) | cockpit 267 testes; navegador 47 de 47; mordida: tirar o `t!` do título de Metas faz o teste falhar apontando o arquivo; auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |
| 23.9 | Rastro visual estilo LangSmith | ✅ | #88 | Aba Execuções: cascata de spans (`GET /execucoes/:id/rastro`) com início e duração em escala, tokens e custo por passo; subagentes aninhados depois do passo que os criou; abrir um span mostra os atributos e "Bifurcar daqui (passo N)"; "Comparar com..." põe duas execuções lado a lado (tabela B − A e as duas cascatas). Código em `components/rastro_visual.rs` + `linha_do_tempo.rs` (o `rastreios_panel.rs` do plano é o rastreamento de sites, não de execuções). O teste de navegador ganhou um bot com modelo falso OpenAI-compatível e a jornada "rastro" (executa, abre a cascata, bifurca do passo 2, compara, roda o axe nessa tela); o gateway do teste agora usa uma casa própria (`HOME`), antes gravava execuções no `~/.zylos` de quem rodava | `rastro_visual` 5 testes; navegador local 47 de 47; mordida: com o botão renomeado a jornada falha ("botão Bifurcar daqui (passo 2) não achado"); auditorias isoladas `evals/audits/f23-audit.md` e `f23-audit-v2.md`: APROVADO |

**Aceite da fase F23** (auditoria com build, testes e execução real):

- [x] Todas as abas passam no teste de navegador sem erro de console nem requisição falha: job "Cockpit no navegador (todas as abas)" verde no CI do #88 (head 26c2a35) e local 2026-12-02 47 de 47 com axe; inventário em `docs/cockpit-abas.md` com a situação de cada aba (SOAR "sem rota", dados de exemplo ficam para o F21)

### F24 — Destino dos crates órfãos

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 24.1 | Confirmar órfãos com `cargo tree -i` / `cargo udeps` | ✅ | #86 | `cargo metadata` no master `6acc349`: 20 crates sem nenhum pacote dependendo (normal ou build); `cargo udeps` não usado (precisa de nightly) — a pergunta é "quem depende", e o grafo do metadata responde exato | script do grafo reproduzido no teste 24.3 |
| 24.2a | Ligar: egress, vault, independent-verifier, audit-log, router, panel, browser-persistent, hermes-adapter | 🟡 | #86 | já ligados antes desta fase: egress, vault, audit-log (F14/F16); independent-verifier é o binário `zylos-verificar` (14.10). Reservados com tarefa dona no teste: router (25.1k), panel (25.1e), hermes-adapter (27.7), mobile (25.3 e F29). browser-persistent foi arquivado: `cdp::OpcoesNavegador::perfil` já faz perfil persistente | fica 🟡 até as tarefas donas ligarem os 4 reservados |
| 24.2b | Fundir: hitl, ag-ui, model-config, task-durability, templates, spaces, learn/cerebelo, docker→sandbox | ✅ | #86 | nada a fundir: hitl já tinha sido fundido (F15); ag-ui reimplementado em `zylos-agente::agui`; model-config coberto por `bots_api` + `zylos-pensar`; docker por `zylos-sandbox::docker_sandbox`; task-durability arquivado com nota para a 26.5; templates, spaces, learn, cerebelo sem uso → arquivados com destino em `arquivo/README.md` | conferido crate a crate em `arquivo/README.md` |
| 24.2c | Arquivar: bot-system, core, proof, resolver, a2m, brief/triage se sem uso (mover para `arquivo/crates/`) | ✅ | #86 | 16 crates em `arquivo/crates/` (a2m, ag-ui, bot-system, brief, browser-persistent, cerebelo, core, docker, learn, model-config, proof, resolver, spaces, task-durability, templates, triage) + 7 módulos simulados sem uso em `arquivo/modulos/` (browser: headless, fingerprint, context; sandbox: antidetect, profile_store, screen_share, secure_input). `exclude = ["arquivo"]`; 10 linhas F24 saíram de `simulados_permitidos.txt` | build e testes no CI do PR |
| 24.3 | Teste de arquitetura: nenhum crate do workspace sem dono | ✅ | #86 | `examples/tests/arquitetura.rs`: todo crate é dependência de app/teste/exemplo/xtask ou tem binário, ou está em `RESERVADOS` com tarefa do TRACKRECORD não ✅; falha também se reservado ganhou dono ou se há pasta com Cargo.toml fora do workspace | CI do PR |
| 24.4 | Atualizar PROJECT_STRUCTURE.md e ARCHITECTURE.md | ✅ | #86 | §2.3 do ARCHITECTURE.md e §3 do PROJECT_STRUCTURE.md trocam a lista de 21 órfãos por arquivados (16) e reservados (4), apontando `arquivo/README.md`; árvore ganha `arquivo/` e o total de crates vai a 39 | conferido contra `ls crates` e o teste 24.3 |

**Aceite da fase F24** (auditoria com build, testes e execução real):

- [ ] Nenhum crate órfão (falta ligar os 4 reservados: 25.1k, 25.1e, 27.7, 25.3); tempo de build limpo medido antes e depois: `cargo check --workspace --all-targets --exclude zylos-desktop-app` do zero, mesma máquina (4 vCPU), 181 s e 843 unidades antes → 178 s e 827 depois. O ganho de tempo é pequeno porque os crates arquivados eram leves e o grosso é dependência externa; saíram 22,4 mil linhas de Rust da compilação, do clippy e da revisão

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

### F30 — Code mode

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 30.1 | Ponte JSON-RPC no `executor_wasm` | 🟡 | #87 | `zylos-sandbox/src/programa/mod.rs` (`executar_programa`, `Ponte`, lote paralelo, relógio sem o tempo do host via `epoch_deadline_callback`, `tempo_total`, limite de chamadas, teto de saída); `executor_wasm::rodar_modulo_com`; testes `tests/programa.rs` (10) | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.2 | Módulo `zylos` em JavaScript | 🟡 | #87 | `programa/preludio.js` (proxy `zylos.<ns>.<ferramenta>`, lote por tique, `ErroFerramenta` com a pilha do ponto da chamada, `zylos.paralelo`); testes `js_*` | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.3 | Caminho único de chamada | 🟡 | #87 | `zylos-agente/src/programa.rs` (`PonteAgente`: internas recusadas → `precisa_aprovacao` → esquema → `governanca.antes` → `Registro::chamar`); passos filhos com `pai` e evidência via `governanca.depois` (`registrar_filhos`); testes `tests/programa.rs` (egress bloqueia segredo, livro com programa + 2 filhos, aprovação `nunca`) | build + clippy -D warnings + testes de zylos-agente e zylos-ferramentas ok (2026-12-01); falta ligar no gateway (30.6) |
| 30.4 | Ferramenta `programa.executar` | 🟡 | #87 | `zylos-ferramentas/src/programa.rs` (`programa.executar`, `Programas`, `Atendente`, `RelatorioPrograma::para_modelo`), `codigo::ProgramasWasm`, `Agente::com_programas`; resultado com rede de dentro marcado como externo; teste `javascript_de_verdade_no_wasm` | build + clippy -D warnings + testes de zylos-agente e zylos-ferramentas ok (2026-12-01); falta ligar no gateway (30.6) |
| 30.5 | Declarações tipadas e `programa.api` | 🟡 | #87 | `zylos-ferramentas/src/programa_api.rs` (esquema JSON → TypeScript e stub Python, por namespace; `mcp.<servidor>` incluso); `programa.api` no laço mostra só o que o programa pode chamar; testes `typescript`, `python`, `programa_api_mostra_so_o_que_o_programa_pode_chamar` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.6 | `[codigo_modo]` no bot | 🟡 | #87 | `zylos-pensar/src/bots.rs` (`SecaoCodigoModo`, `auto` liga com ferramentas nativas e provedor não local); gateway liga `ProgramasWasm` em `execucoes_api.rs` (`tempo_s` 1–300, `max_chamadas` 1–500, `programa.*` negado desliga); teste `codigo_modo` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.7 | Cockpit: programa e chamadas filhas | 🟡 | #87 | `linha_do_tempo.rs`: passo do programa mostra linguagem, número de chamadas e o código; filhos com "↳ … (no programa do passo N)"; teste `programa_e_chamadas_filhas` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.8 | Programa vira skill | 🟡 | #87 | `programa.salvar` (pede aprovação; grava `SKILL.md` + `programa.js`/`.py` na pasta de skills) e `programa.executar {skill, entrada}`; teste `salva_e_acha_o_programa` | testes ok (2026-12-01); vira ✅ com o CI do #87 |
| 30.9 | Módulo `zylos` em Python | 🟡 | #87 | `programa/preludio.py` (`zylos.x.y(...)`, `.pedido()` + `zylos.paralelo`, `resultado`/`zylos.responder`, traceback só com `programa.py`); testes `python_*` | build + clippy -D warnings + testes do crate ok (2026-12-01); falta o laço do agente (30.3/30.4) |
| 30.10 | Benchmark e `docs/codigo-modo.md` | 🟡 | #87 | `examples/11_codigo_modo.rs` (20 tarefas, direto × programa, medianas por grupo), `docs/codigo-modo.md`, seção 3 de `docs/benchmarks/README.md`, noturno roda 6 tarefas | sem modelo: roteiro confere os dois modos (2026-12-01); falta a medida com modelos reais no noturno |

**Aceite da fase F30** (auditoria com build, testes e execução real):

- [ ] Vários passos e dados grandes: tokens de entrada −50% ou mais, turnos −30% ou mais, tempo −25% ou mais, com acerto igual ou maior (3 modelos pela GhostCLI)
- [ ] Um passo em `auto`: no máximo +10% de tokens
- [ ] Nenhuma chamada de dentro do programa escapa da governança (egress, aprovação, livro)

### F31 — Projetos com coordenador (a Empresa vira projeto)

Decisão do Victor (2026-12-01): projeto e Empresa (F9) são uma coisa só; tudo em `zylos-empresa`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 31.1 | Núcleo `zylos-empresa::projeto` (estados, checklist, chat, cartões, avisos e resumo, memória, lembretes) | 🟡 | #84 | `crates/zylos-empresa/src/projeto.rs`; `Empresa.instrucoes`/`pastas`, `Tarefa.checklist`/`lembrar_em`, `Situacao::Parada`; 10 testes (`estados_da_conversa`, `so_a_pessoa_escolhe_e_uma_vez`, `fora_os_avisos_viram_um_resumo`, `memoria_um_arquivo_por_assunto`, `empresa_antiga_continua_lendo`...) | `cargo test -p zylos-empresa` 18/18 e clippy `-D warnings` limpos; ✅ quando a API (31.2) usar o núcleo de ponta a ponta |
| 31.2 | API `/api/v1/projetos/:nome/...` com tenant (SSE vai com 31.3) | 🟡 | #84 | `apps/zylos-gateway/src/projetos_api.rs`: lista, projeto com conversas e estado, chat (principal, todas, por conversa), cartões (abrir, escolher só com papel que aprova, fechar), parar com lembrete e retomar, memória por assunto, presença com resumo; testes `tests/projetos_api.rs` (5) | `cargo test -p zylos-gateway --test projetos_api` 5/5 e `--test empresas_api` 4/4; clippy do gateway limpo; ✅ quando o cockpit (31.7) usar as rotas |
| 31.3 | Ferramentas do coordenador e laço acordado por evento | ⬜ | — | — | — |
| 31.4 | Abrir conversa sem esperar; estado e checklist ligados à execução | ⬜ | — | — | — |
| 31.5 | Cartões com recomendação no `humano.perguntar`, caixa única e Telegram | ⬜ | — | — | — |
| 31.6 | Presença e resumo quando a pessoa está fora | ⬜ | — | — | — |
| 31.7 | Cockpit: aba Projetos com testes de navegador | ⬜ | — | — | — |
| 31.8 | Desktop: contador, link `zylos://projeto`, worktree por conversa | ⬜ | — | — | — |
| 31.9 | Avaliação do coordenador no noturno | ⬜ | — | — | — |

**Aceite da fase F31** (auditoria com build, testes e execução real):

- [ ] Pergunta rápida respondida sem abrir conversa; pedido com trabalho abre conversa com estado e checklist
- [ ] Conversa que pede aprovação aparece como "precisa de você" na caixa única, no cockpit e na bandeja
- [ ] Cartão com recomendação deixa o agente seguir; cartão sem volta faz esperar
- [ ] Com a pessoa fora 30 minutos, cinco mudanças de estado viram um só resumo
- [ ] Memória gravada numa conversa aparece no começo da próxima
- [ ] Empresa da F9 sem os campos novos abre como projeto sem migração manual

### F34 — Ideias dos repositórios urgentes e concorrentes de 02/12

Aprovada pelo Victor em 02/12/2026 (25 itens). Especificação e aceite por item em `docs/reverse-engineering/rodada-urgentes-2026-12-02.md` (seções 3 e 5).

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 34.1 | (P0) Classificador determinístico de risco de comando por raio de explosão (`RaioDeExplosao`: Seguro, Baixo, Confirmar, Catastrófico) nas entradas de shell (`codigo.executar`, `zylos-bot-system/src/cerebelo.rs`) | ✅ | — | — | — |
| 34.2 | (P0) Rastro com falha vira teste de regressão hermético (fixtures gravadas, contrato fail-to-pass, `zylos-cli portao` no CI sem chave) | ✅ | — | — | — |
| 34.3 | (P0) Coordenação de agentes no mesmo repositório: quem leu um arquivo é avisado com o diff quando outro o edita; briefing estruturado entre subagentes (junto do 32.10) | ⬜ | — | — | — |
| 34.4 | (P1) Portão diferencial do assimilador (F33 trilha B): gravar o comportamento do original, diff, fuzz e autoteste com portes errados | ⬜ | — | — | — |
| 34.5 | (P1) Investigador de CI vermelho (playbook SOAR) e modo GitHub (`@zylos` em PR e issue) | ⬜ | — | — | — |
| 34.6 | (P1) Operações de leitura aprendidas para sites sem API, no `zylos-rastreador`, com classificador de injeção por pedaços sobrepostos | ⬜ | — | — | — |
| 34.7 | (P1) RAG multimodal: figuras, tabelas e equações ligadas à seção, com pipeline de layout e ordem de leitura reimplementado (F22) | ⬜ | — | — | — |
| 34.8 | (P1) Skill gerada a partir do `--help` de uma CLI instalada, verificada por execução (F33 trilha B) | ⬜ | — | — | — |
| 34.9 | (P1) Pacote de método de engenharia (pstack, Caldo, grill-me, 100x) como skills (F33 trilha C) | ⬜ | — | — | — |
| 34.10 | (P1) Resiliência de turno: hora de reset da cota, um cartão de status só, fila durável com veto terminal, retomada em lote | ⬜ | — | — | — |
| 34.11 | (P1) Conselho multiprovedor com quórum, limite por provedor e divergência registrada | ⬜ | — | — | — |
| 34.12 | (P1) Gatilhos por evento em `.zylos/gatilhos.toml` (arquivo, GitHub, horário, webhook com safe wrap, bot terminou) | ⬜ | — | — | — |
| 34.13 | (P1) Meta de RAM e latência por sessão com hibernação de sessões ociosas e teste de velocidade no desktop | ⬜ | — | — | — |
| 34.14 | (P2) Modo autodesenvolvimento (editar, compilar, testar e recarregar o próprio binário); aceite a definir com o Victor antes de começar | ⬜ | — | — | — |
| 34.15 | (P2) Lacunas do Octop: bypass de aprovação por sessão, fila ACP serializada, allowlist do túnel, bloqueio de link-local, chave de sessão de canal | ⬜ | — | — | — |
| 34.16 | (P2) Busca instantânea de arquivos no Windows lendo MFT e USN do NTFS | ⬜ | — | — | — |
| 34.17 | (P2) Upload retomável TUS 1.0 no gateway e no celular | ⬜ | — | — | — |
| 34.17b | (P2) Detectar o hardware e sugerir o modelo local que cabe (F28A) | ⬜ | — | — | — |
| 34.18 | (P0) Laço de melhoria do próprio harness com portão: um módulo por vez, teto de tokens, zero regressão (F33 trilha A) | ⬜ | — | — | — |
| 34.19 | (P0) Protocolo de sessão longa: lista de funcionalidades em JSON (só `passa` gravável), arquivo de progresso e teste de sanidade antes de cada sessão | ⬜ | — | — | — |
| 34.20 | (P1) Memória em três camadas (rastro bruto, wiki, skills) com baseline de RAG cru e auditorias de mutação | ⬜ | — | — | — |
| 34.21 | (P1) Índice de ferramentas e skills só por nome, esquema sob demanda (25.2) | ⬜ | — | — | — |
| 34.22 | (P1) Modelo forte planeja, barato executa, com plano autocontido como contrato | ⬜ | — | — | — |
| 34.23 | (P1) Sandbox persistente entre turnos com hibernação em níveis e segredo injetado só no proxy de saída | ⬜ | — | — | — |
| 34.24 | (P1) Página como árvore de acessibilidade com refs (@e1), motor leve opcional e fase de exploração que gera o manual do app | ⬜ | — | — | — |

**Aceite da fase F34** (auditoria com build, testes e execução real):

- [ ] Cada item cumpre o aceite mensurável da seção 3 do documento da rodada
- [ ] Comando catastrófico negado por caminho (34.1); rastro com falha vira teste no CI sem chave (34.2); laço de melhoria só aceita mudança com zero regressão (34.18)

---

### F32 — Lições da rodada de concorrentes de 2026-12-01

Aprovadas pelo Victor em 2026-12-02 (todas as 16). Origem e detalhes: `docs/reverse-engineering/comparacao-zylos-2026-12-01.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 32.1 | Marcador de conteúdo não confiável com nonce por chamada | ⬜ | — | — | — |
| 32.2 | Revisor automático de aprovações (modo inteligente) com pisos fixos | ⬜ | — | — | — |
| 32.3 | Juiz de objetivo por evidência | ⬜ | — | — | — |
| 32.4 | Ações externas idempotentes (chave, claim atômico, `resultado_desconhecido`) | ⬜ | — | — | — |
| 32.5 | Sandbox nativo do SO (Landlock+seccomp, Seatbelt, token restrito + Job Object) | ⬜ | — | — | — |
| 32.6 | Aprendizado em segundo plano e curador de memória e skills (memória versionada em git) | ⬜ | — | — | — |
| 32.7 | Bot agenda a si mesmo e acorda com o contexto (`agenda.acordar_em`) | ⬜ | — | — | — |
| 32.8 | Política declarativa em arquivo com testes (`politicas.toml`) | ⬜ | — | — | — |
| 32.9 | Integridade de plugins, skills e MCP (SHA-256 + OSV) | ⬜ | — | — | — |
| 32.10 | Painel de agentes paralelos com worktree e rewind | ⬜ | — | — | — |
| 32.11 | Comentar no artefato sem parar a execução | ⬜ | — | — | — |
| 32.12 | Acesso remoto P2P fora da rede local (iroh) | ⬜ | — | — | — |
| 32.13 | Terminais vivos para agentes de terceiros (PTY persistente, detecção por manifest) | ⬜ | — | — | — |
| 32.14 | Navegador do desktop com cookies importados (com consentimento) | ⬜ | — | — | — |
| 32.15 | Cartão de uso único para compras do agente | ⬜ | — | — | — |
| 32.16 | Roteador por classificador com memória de recompensa | ⬜ | — | — | — |

### F35 — Lições da rodada de concorrentes de 2026-12-02

Aprovadas pelo Victor em 2026-12-02 (todas as 12). Origem e detalhes: `docs/reverse-engineering/comparacao-zylos-2026-12-02.md`.

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 35.1 | Recibos de execução de ferramenta (HMAC por execução; resposta sem recibo é marcada) | ⬜ | — | — | — |
| 35.2 | Gasto aprovado e contabilizado em código (ferramenta paga só com estimativa aprovada) | ⬜ | — | — | — |
| 35.3 | Catálogo tipado de pedidos ao humano e estado "aguardando humano" | ⬜ | — | — | — |
| 35.4 | Assinatura Ed25519 de plugins, skills e do piso de segurança, com anti-replay | ⬜ | — | — | — |
| 35.5 | Check-ins proativos do coordenador por regra | ⬜ | — | — | — |
| 35.6 | Barreira de vazamento de memória entre projetos e canais | ⬜ | — | — | — |
| 35.7 | Filtro de dados sensíveis antes do provedor (mascara na ida, desmascara só localmente) | ⬜ | — | — | — |
| 35.8 | Contexto em 3 camadas: poda de resultados, gravar na memória e só então compactar | ⬜ | — | — | — |
| 35.9 | Rotina por demonstração: gravar o fluxo no navegador (segredos mascarados) e virar skill | ⬜ | — | — | — |
| 35.10 | Preempção nos canais: mensagem nova cancela a geração em andamento | ⬜ | — | — | — |
| 35.11 | Quarentena de dependências novas (menos de 72 h) no CI | ⬜ | — | — | — |
| 35.12 | Integração Android: assistente padrão, alvo de compartilhamento e tile | ⬜ | — | — | — |

### Itens do CÓRTEX (distribuídos nas fases)

Decisão do Victor (2026-12-02): sem fase nova; cada item entra na fase indicada no `PLANO-100.md` (seção "Itens do CÓRTEX distribuídos nas fases"). Origem: `analises/cortex-2026-12-01.md`.

| # | Fase | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| C0 | avulso | 🟡 | — | `orchestrate_api.rs`: `ground` obrigatório, `refuted` = voto inválido; testes `painel_*` | — |
| C1, C3, C6, C15 | F32.3 | ⬜ | — | — | — |
| C2 | F15 / F27.12 | ⬜ | — | — | — |
| C4, C5 | F25.2 | ⬜ | — | — | — |
| C7, C8 | F32.6 | ⬜ | — | — | — |
| C9 | F13.5 | ⬜ | — | — | — |
| C10 | F31 / F20 | ⬜ | — | — | — |
| C11 | F32.7 / F20 | ⬜ | — | — | — |
| C12, C13 | F32.16 | ⬜ | — | — | — |
| C14 | F22.7 | ⬜ | — | — | — |
| C16 | F32.8 | ⬜ | — | — | — |
| C17 | F20 | ⬜ | — | — | — |
| C18 | F25.1e | ⬜ | — | — | — |
| C19 | condicional | ⬜ | — | — | — |
| C20 | F23.4 | ⬜ | — | — | — |
| C22 | F27.12 | ⬜ | — | — | — |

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

### 2026-11-29 — F19 lote 2: bandeja, notificações com ação e SSE do painel (#67)

- Gateway: `GET /api/v1/eventos/painel`, um SSE enxuto (pendências, concluídas, falhas, quantas rodam) para quem não está olhando o cockpit; reconectar devolve um `resumo` atual.
- Desktop: bandeja com 3 estados e menu de pendências; notificação de aprovação com Aprovar/Negar/Ver (alto risco nunca aprova pela notificação); concluída, falha e pergunta; preferências em `desktop.json`.
- Auditoria: app real num Xvfb com servidores de notificação e de bandeja falsos no D-Bus; aprovar, negar, ver detalhes e clicar no menu conferidos de ponta a ponta. Achado e corrigido: o sinal global do cockpit para "abrir a aba" era descartado quando o efeito rodava de novo, e o clique em "Ver" não trocava a aba.
- CI do #59: clippy no Windows reclamou de variante grande (`Child` maior no Windows); corrigido com `Box<Child>`.

### 2026-11-30 — F19 lote 3: links zylos:// e atalhos (#67)

- Links `zylos://` com lista fechada de rotas; o link só troca de tela, nada dele vira comando. Funciona com o app fechado (o link espera o cockpit carregar) e aberto (a segunda instância repassa).
- Atalhos `Ctrl+N`, `Ctrl+Shift+A` e `F5` no cockpit; os que brigam com o navegador valem só no desktop.
- Auditoria no app real (Xvfb): partida por link, link com o app aberto, link malicioso recusado, os três atalhos e o registro do esquema no Linux.

### 2026-11-30 — F19 lote 3b: pergunta rápida (#67)

- Atalho global (configurável) abre uma janela pequena com o mesmo cockpit em `?rapida`: escolhe o bot, Enter manda, a resposta chega ao vivo com aprovação inline e "Abrir no Zylos" continua na janela principal.
- Achado na auditoria: com `is_focused` o atalho deixava de reabrir a janela depois do `Esc` (o GTK guarda o foco velho). Agora só `is_visible` decide, o que vale porque a janela some ao perder o foco.
- Arrastar arquivo para a janela fica para o 19.B7, junto com o arrastar na janela principal.

### 2026-11-30 — F19 lote 4 (parte 1): anexos e iniciar com o sistema (#67)

- Anexos: o que a pessoa solta no chat (ou na pergunta rápida) vai para `/files` e, ao mandar, é copiado para `anexos/` no espaço da execução; o agente lê com `arquivos.ler`. O gateway só aceita arquivos que ele mesmo guardou.
- Iniciar com o sistema: desligado por padrão, item marcável na bandeja, partida pelo login só na bandeja.
- Auditoria: teste de integração no gateway, execução real no Chromium contra o gateway do app (anexo copiado, arquivo grande recusado), autostart ligado e desligado pela bandeja e partida minimizada no app real.

### 2026-11-30 — F19 lote 4 (parte 2): chaves no cofre do sistema (#67)

- As chaves de provedor saem do `.env` e vão para o cofre do sistema; o desktop as passa ao gateway embutido como variáveis do processo. A importação do `.env` do Hermes confere cada chave lendo de volta antes de apagar o arquivo.
- Auditoria com gnome-keyring de verdade e controle negativo (sem a chave, 424).
- Pasta de trabalho local (19.B8) e importar configuração (19.C3): lógica e comandos prontos; a pasta ligada passa ao gateway como aprovada (403 sem ela, execução com ela).

### 2026-11-30 — F19 lote 5: assistente inicial e preferências (#67)

- Assistente inicial (19.C1) nos 8 passos do plano, no desktop e no navegador; aba Preferências (19.C2) com `Ctrl+,`. As telas fecham o que faltava em 19.B9, 19.B10 e 19.C3 (✅) e dão tela a 19.A4, 19.B4 e 19.B8.
- Gateway: `POST /personas/:id/instalar` aceita `modelo_barato` (vira `[modelos] resumo`) e rota nova `GET /sistema/busca`. Desktop: `definir_busca` (URL do SearXNG para o gateway embutido). Modelo falso dos testes ganhou `GET /v1/models`.
- Auditoria no app real achou dois defeitos e os corrigiu: o desktop dizia "pronto" durante o reinício do gateway e o SSE do cockpit morria a partir do segundo reinício. O contador do F19 dizia 12 concluídas quando eram 11; agora 15.

### 2026-11-30 — F19 lote 6b: atualizador assinado, cópia dos bancos, instalador e pacotes Linux (#68)

- 19.E1, 19.E2 e 19.E7 ✅; 19.E6 e 19.D5 🟡 (falta o instalador num Windows de verdade e o macOS, que depende da conta Apple).
- Auditoria de ponta a ponta no Linux: um AppImage 1.0.0 assinado se atualizou sozinho para 1.0.1 a partir de um `latest.json` montado pelo mesmo `jq` do `release.yml`; com a assinatura de outro pacote a atualização foi recusada.
- Achado na auditoria: a versão do gateway para a cópia dos bancos vinha do crate (fica 1.0.0 quando o release troca só a versão do pacote); passou a ser a do pacote (`package_info`).
- Pendência do Victor: salvar a chave privada do atualizador como segredo `TAURI_SIGNING_PRIVATE_KEY` (senha vazia) e apagar o arquivo entregue.

### 2026-11-30 — F19 lote 6a: CSP, capabilities, token do processo, logs e diagnóstico (#68)

- 19.D1, 19.D2 e 19.D3 ✅. O gateway embutido só atende o próprio app: outro programa da máquina ou uma página no navegador recebe 401 sem o token do processo, mesmo vindo de 127.0.0.1.
- Achados na auditoria: os botões de CSV da análise eram links comuns e não levavam o token (falhavam também com login JWT); viraram download pelo fetch autenticado. Os eventos ao vivo de fluxo não aceitavam `?access_token=` (o EventSource não manda cabeçalho); corrigido.
- 19.E4 e 19.E3 ✅: logs diários com rotação e o diagnóstico em zip, mascarado. A auditoria achou o cofre sendo lido dentro do runtime async (o botão travava em "Gerando…") e um falso positivo de telefone que quebrava o JSON do resumo; os dois corrigidos. Na aba Logs, o detector do F14 deixava ilegível o caminho do zip ("diagnóstico" virava `[HEALTH DATA]` e o horário no nome virava telefone); os logs agora ignoram palavras de saúde, IPs e números grudados em nomes de arquivo, e um telefone de verdade continua mascarado.
- CI do Windows: o teste de capabilities morria com `STATUS_ENTRYPOINT_NOT_FOUND` (executável de teste sem o manifesto do Common Controls); o `build.rs` passou a embutir o manifesto em todo executável no MSVC.
- No Xvfb sem gerenciador de janelas a pergunta rápida só aparece depois que alguma janela do app tem foco (ela some no `Focused(false)`); comportamento do ambiente, não das capabilities (igual com `core:default`).

### 2026-11-30 — PR #64 mergeado (run 286) e noturno no PC do Victor

- F14 mergeado em `9742beb` com o CI run 286 verde (20 de 20). 14.8 segue 🟡 até a conferência visual da aba.
- Decisões do Victor: os modelos Claude e GPT vêm pela GhostCLI (as contas diretas saem do noturno), e o noturno roda num runner do GitHub no PC dele (rótulo `zylos-noturno`), porque a chave da GhostCLI só aceita IPs autorizados. O workflow nunca roda em PR, usa uma pasta temporária para bots e `.env`, e a matriz tem `claude-sonnet-5-5`, `gpt-6-astra` e os 5 modelos abertos (ids novos do GLM: `z-ai/glm-5.3`, `z-ai/glm-5.3-flash`).
- No PC do Victor, exemplo 09 nativo pela GhostCLI: `claude-sonnet-5-5` 10/10 (197 s) e `gpt-6-astra` 10/10 (148 s).

### 2026-11-30 — F22 (memória semântica local, PR #62)

- Modelo local em Rust (tract + tokenizers), `sqlite-vec`, busca híbrida com raízes, fontes no chat, reindexação incremental. Rust: ok.
- Avaliação de 200 perguntas, top 5: hashing 54,5%, e5-small 72%. O Victor decidiu segurar o PR até 85%.
- O Hugging Face é bloqueado no ambiente de nuvem, então os candidatos foram medidos num workflow temporário do CI (já removido): e5-large 77%; reordenador jina-v2 com e5-small 82%, com e5-large 88% (fusão palavras 0,7 / k 10, 20 reordenados, ordem final misturando nota e posição). mmarco-mMiniLMv2, bge-reranker-v2-m3 e e5-base travaram no tract (mais de 2 h sem resultado) e ficaram de fora.
- CI oficial do PR #62 (`64eabe2`): **88,0% no top 5**, acerto@1 60%, MRR@10 0,712, 2,5 s por consulta (era 8,5 s antes de dividir os pares entre os núcleos); hashing 53,5%.
- Padrão novo: e5-large (562 MB) + jina-v2 (280 MB, CC-BY-NC-4.0, ok para uso pessoal). Custo: ~0,4 s por par num núcleo; os pares agora são divididos entre os núcleos. `ZYLOS_MODELO_EMBEDDINGS=e5-small` e `ZYLOS_REORDENADOR=nenhum` deixam mais leve.
- Windows: a avaliação completa passou de 2 h no runner `windows-latest` (4 núcleos), então o job Windows roda só os testes do modelo real (embeddings + novo teste do reordenador jina-v2) com limite de 40 min; a avaliação de 200 perguntas fica no job Linux.
- No merge com o master (`c70a66a`) a avaliação no Linux passou de 66 min (antes 19 min) sem saída; o job foi cancelado. Para separar lento de travado: o reordenador tokeniza par a par (o `encode_batch` usa rayon por dentro e era chamado de vários fios ao mesmo tempo), a avaliação mostra progresso a cada 25 perguntas. Com isso ficou claro que não trava: no `c024ac7` o runner estava 5 vezes mais lento (indexar 1467 s em vez de 294 s, 13 s por pergunta em vez de 2,5 s) e acertava no mesmo ritmo (64 das 75 primeiras no top 5). O passo agora tem limite de 100 min e o job registra o processador do runner.
- No `18c3fc4` (AMD EPYC 7763, 4 núcleos) a base sem modelo rodou na velocidade normal (1,1 ms por pergunta), mas a indexação com o modelo não terminou em 97 min (antes 294 s, depois 1467 s, sem mudança no caminho da indexação nem nas dependências). Para achar a causa, a avaliação mostra o tempo a cada documento indexado e o job grava `free -m` e um `vmstat` por minuto (roubo de CPU e troca de memória).

- 2026-11-30 · 13.7: o Victor registrou o runner `zylos-pc` (label `zylos-noturno`, tarefa no logon) e a aprovação de workflow para PRs de fora ficou em `all_external_contributors`. O primeiro disparo falhou antes de rodar: o GitHub recusou o `noturno.yml` porque `runner.temp` não vale no `env` do job. A pasta do teste agora sai do `RUNNER_TEMP` dentro do passo do bot.

### 2026-11-30 — F19: app instalado testado no Windows (#70)

- 19.F1, 19.F2, 19.F3, 19.F4, 19.F5, 19.B4 e 19.E6 ✅ (F19: 30 de 42). E2E em Rust contra o app instalado pelo NSIS num `windows-latest`: primeira vez, aprovação, X para a bandeja, queda do gateway, notificações, atualização 1.0.0 → 1.0.1 e desinstalação.
- Defeitos de produto achados pelo E2E e corrigidos: "Reiniciar agora" deixava o gateway rodando no Windows e o instalador travava; o seletor de idioma do NSIS parava a atualização automática.
- Para o WebDriver: o `msedgedriver` não achava a WebView2 abrindo o app sozinho nem com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`; o app ganhou `ZYLOS_DESKTOP_PORTA_DEPURACAO` (só liga a porta quando definida).
- Medida de memória no Windows passou a ser a privada (164 MB); a soma do working set (435 MB) conta páginas divididas e fica só como informação.
- Falhas do CI que não eram do PR: espelho do Ubuntu fora do ar (apt 503) em Clippy, caos e cobertura, e um timeout de 100 min do RAG local num commit antigo; o último run ficou verde (25 de 25).
- 2026-11-30 · 13.7: o primeiro run no `zylos-pc` (46468602357) falhou no primeiro passo. No PC, `bash` resolve para o lançador do WSL (`System32\bash.exe`), que não tem `/bin/bash`. O workflow agora chama o Git Bash pelo caminho completo e troca a action `dtolnay/rust-toolchain` (que usa `shell: bash`) por uma conferência do Rust já instalado. O run seguinte (46536574332) mostrou que o runner não aceita caminho entre aspas no `shell:` (corta no espaço); agora vai `C:\PROGRA~1\Git\bin\bash.exe`, conferido no PC. O download do QuickJS veio com hash errado duas vezes no CI (cobertura no Linux, executores no Windows), então `baixar_conferindo` agora tenta 3 vezes e diz o tamanho recebido no erro. O primeiro job com o shell certo compilou 29 min (o checkout apaga o target a cada job) e caiu com `crate ... required to be available in rlib format`; o target passou para `$RUNNER_WORKSPACE/target-noturno`, fora do checkout. A exclusão do Defender não mudou nada; reproduzido fora do runner, o erro some com `-j 1` (12 rustc ligando os exemplos ao mesmo tempo). O build dos exemplos agora repete com `-j 1` quando a primeira passada cai.

### 2026-11-30 — F19 lote 8: modelo padrão, mover dados, menu do macOS e Windows ARM64 (#72)

- 19.C2, 19.B11 e 19.E8 ✅ (F19: 33 de 42).
- Modelo padrão global no `provedores.toml` com rota, tela e assistente inicial usando ele.
- Mover a pasta de dados com cópia conferida, endereço na pasta padrão e limpeza na partida seguinte; o E2E do Windows faz ida e volta.
- Menu da aplicação no macOS, com Editar (copiar e colar na WebView); o CI do desktop roda no macOS.
- Windows ARM64: release e E2E do app instalado no runner `windows-11-arm`.

### 2026-12-01 — F19 lote 9: controle do computador (#75)

- 19.G1, 19.G2 e 19.G3 ✅ (F19: 36 de 42).
- Ferramentas `computador.*` no gateway, servidor local no desktop (`xcap` + `enigo`), barra com Esc global, regras por bot e tela nas Preferências; desligado por padrão.
- E2E no Windows x64 e arm64 (head `a5aecc3`, todos os cenários ✅): o agente escreveu no Bloco de Notas com 3 prints guardados e o Esc parou a execução em 0,9 s nos dois.
- Achados do E2E corrigidos no produto: a barra precisava dos mesmos argumentos da WebView2 da janela principal; o foco no Windows precisa de `AttachThreadInput`, Alt e minimizar/restaurar quando outro app está na frente; o foco roubado volta para a janela do agente antes de digitar; no macOS o `Enigo` não é `Send` (um por ação).
- No `windows-11-arm` o Bloco de Notas da Store abre um login da conta Microsoft (`pickerhost`) que o Windows deixa na frente; o workflow troca pelo Bloco de Notas clássico e o teste mantém uma guarda que fecha avisos do runner (`pickerhost`, a janela invisível "Microsoft account" do `wwahost`). Depois disso a busca do Windows (`searchhost`) ficava na frente; o teste aperta Esc e clica na barra do Zylos antes de pedir, como um usuário que acabou de digitar no chat.
- O instalador da atualização reabre o app fora do ambiente do teste; o cenário de desinstalar agora encerra esse Zylos que sobrou antes do `uninstall.exe /S`.
- Flake conhecido: `nsis_tauri_utils` com "hash mismatch" no x64 (rodar de novo).

### 2026-12-01 — F19 lote 10: arrastar do disco e diálogo de pasta (#81)

- 19.B7 e 19.B8 ✅ (F19: 38 de 42).
- Pasta solta no chat: pequena vira anexos, grande pergunta e vira coleção de documentos indexada; a execução recebe as coleções citadas na tarefa.
- E2E no app instalado, Windows x64 e arm64 (head `e87f43d`, todos os cenários ✅): arrasto OLE de verdade de um arquivo e de uma pasta até o campo do chat, e o diálogo nativo de pasta nas Preferências.
- Achados do E2E: o shell recusa caminho com `/` (a pasta temporária do runner mistura separadores; o teste troca por `\`); um aviso (toast) do cenário anterior cobria o botão, então o teste clica pela página; o `DoDragDrop` ficava preso para sempre quando o arrasto começava sem botão apertado numa janela própria (o OLE não ganha a captura do mouse e nunca vê o soltar). Agora o arrasto começa numa janelinha de origem, como no Explorer, com prazo de 60 s, desistência da fonte e prazo de 6 min por cenário, para nunca mais prender o job.
- Falta no F19: 19.A3 (depende do F18.7), 19.A4 (depende do F20) e 19.D5 (assinatura do macOS, conta Apple).

### 2026-12-02 — B2 e B8 da rodada 2 de testes reais (GhostCLI)

- B2: Python não chegava ao WASM. O `nativo` dizia que rodava Python porque havia um `python3` no PATH, mesmo quando o preparo o recusava; a escada escolhia o nativo, que falhava com "python não está instalado" (33 chamadas na rodada). Agora o `Executor` tem `verificar_linguagem`, o nativo responde por linguagem e a escada passa ao próximo (WASM). Testes `linguagem_indisponivel_passa_para_o_proximo` e `linguagem_sem_interpretador_nao_esta_disponivel`.
- B8: código que saía com erro (exceção, `exit(1)`, morto) voltava como passo sem erro. `codigo.executar` e `codigo.executar_wasm` agora põem `falhou` quando o código de saída não é 0 ou o processo foi morto. Teste `codigo_que_sai_com_erro_vira_passo_com_erro` (Python e JS no WASM; falha sem o conserto).

### 2026-12-02 — F30: modelos ajudantes (GhostCLI) de dentro do programa (#87)

- Pergunta do Victor: dá para usar a GhostCLI no code mode? Como cérebro do bot já dava (provedor `ghostcli` chama ferramentas, então `auto` liga o code mode; teste `ghostcli_liga_o_code_mode_e_serve_de_ajudante`). Faltava o programa poder chamar um modelo.
- Ferramenta nova `modelo.perguntar` + `[modelos] ajudantes` no `bot.toml`: pergunta de uma volta só a um modelo liberado, direto ou de dentro do programa (várias em paralelo). Tokens e custo entram no gasto da execução e contam no `max_custo_usd`. Testes `ghostcli_de_dentro_do_programa_com_gasto_na_execucao` e `ghostcli_direto_e_modelo_nao_liberado`.
- O exemplo do benchmark virou `11_codigo_modo` (o 10 ficou com `10_pagina_que_forja_a_cerca`, do #95).

### 2026-12-01 — F30 lotes 3 e 4: API tipada, bot.toml, cockpit, skills e benchmark (#87)

- 30.5 a 30.8 🟡: `programa.api` com declarações TypeScript e Python, `[codigo_modo]` no bot e no gateway, programa e chamadas filhas na linha do tempo, `programa.salvar` e `programa.executar {skill, entrada}`.
- 30.10 🟡: exemplo `11_codigo_modo` com 20 tarefas e a meta da F30; a medida com modelos reais sai do teste noturno.
- Achado: o master não compila desde o #81 (`indice()` sem tenant); o conserto está no #82, e o #87 espera por ele.

### 2026-12-01 — F30 lote 1: ponte do code mode no sandbox (#87)

- F30 entra no plano (pedido do Victor, aprovado com Python desde o início).
- 30.1, 30.2 e 30.9 🟡: programa em JavaScript ou Python no WASM chamando ferramentas pela ponte JSON-RPC; viram ✅ quando o laço do agente usar a ponte (30.3/30.4).
- 30.3 e 30.4 🟡 no mesmo PR: `programa.executar` no laço do agente, cada chamada de dentro com egress, esquema e livro, virando passo filho; ferramentas que pedem aprovação ficam fora do programa.
- Achado: no QuickJS a pilha de um erro rejeitado depois de `await` só mostra o prelúdio; o `ErroFerramenta` agora leva a pilha do ponto da chamada.

### 2026-12-01 — F21 SOAR real (#90)

- 21.1 a 21.7 entregues no #90. Decisão 21.4: playbook SOAR = fluxo com gatilho `incidente` (ADR-063).
- Execução real: binário do gateway com modelo e Telegram falsos; webhook assinado → `202` com `incidente_id`, execução `ok` do `soar-site-fora-do-ar` (passo do agente e aviso), livro `valida: true`; assinatura errada `401`; com `ZYLOS_AUTH_SECRET` as rotas `/soar/*` dão `401` sem token. Painel SOAR do cockpit (`trunk build`) aberto no navegador com incidentes, execuções e hash da evidência.
- Auditoria 1 ([f21-audit.md](../evals/audits/f21-audit.md)) REJECTED: 2 altos (aprovação forjável pelas entradas; texto de saída sem egress completo) e 6 médios; corrigidos com testes.
- Auditoria 2 isolada ([f21-audit-v2.md](../evals/audits/f21-audit-v2.md)) REJECTED: 1 alto (operador aprovava a própria revogação) e 4 médios; corrigidos com testes. Pendências baixas no [HANDOFF_F21](handoffs/HANDOFF_F21.md).
- Auditoria 3 isolada ([f21-audit-v3.md](../evals/audits/f21-audit-v3.md)) **APPROVED**: 0 críticos, 0 altos, 0 médios; 3 baixos (B1 teto separado para origens internas, B2 teste do N3 com dois tenants e `humano`, B3 resumo do pedido sem o nome do segredo e `decidido_por` vindo do corpo) registrados no handoff. F21: 7 de 7 ✅.
- Fora do F21, registrado para F20/F26: `webhook.rs` do crate `zylos-soar` sem autenticação (não montado) e o `POST /soar/events` do daemon.

### 2026-12-01 — F23 lote 1: teste de navegador, inventário, Personalidades, Skills e 7 áreas (#88)

- 23.1 a 23.4 🟡 (aguardam o CI e a auditoria isolada).
- Teste de navegador em Rust (`apps/zylos-cockpit/navegador`): o gateway de verdade, o `dist/` do Trunk e o Chrome sem janela; para cada aba, clica na barra, espera o painel e confere console e rede. Local: 44 de 44 abas sem erro. Gera `docs/cockpit-abas.md`.
- O teste não pega "casca" (dado inventado com status 200). Achados pela leitura do inventário, para o lote 2 (23.5): Tarefas, DAG do Swarm e Metas só mostram o contador de `/phase2/status` com textos de "Sprint 6.2.x"; SOAR é inventado (F21); Sentinela, Subagentes, Topologia e Computador continuam consultando o gateway depois que a aba fecha (intervalos sem limpeza).
- Inbox e Activity só existiam no cabeçalho; agora também estão nas áreas (Conversar e Trabalho).

### 2026-12-01 — F23 lote 2: Metas, Tarefas e DAG com dados reais; consultas que vazavam (#88)

- 23.8 🔵: cockpit em pt-BR e inglês com troca em Preferências; teste de texto sem tradução e jornada de idioma no navegador.
- 23.9 🔵: rastro em cascata, bifurcar daqui e comparar execuções, com jornada no navegador sobre uma execução de verdade (modelo falso). Achado no caminho: o gateway do teste gravava no `~/.zylos` real; agora usa casa temporária.
- 23.7 🔵: tempo até interativo medido no teste de navegador com CPU e rede limitadas (frio 1,3 s, quente 0,4 s, limite 3 s).
- 23.6 🔵: axe no teste de navegador (sem violação em 46 telas) e aprovação só pelo teclado. O teste de rotas com identidade pegou o módulo de teste no meio do `goals_api.rs` (o leitor corta no primeiro `#[cfg(test)]`); módulo movido para o fim.
- 23.5 🔵: Metas, Tarefas e DAG do Swarm deixam de ser casca (rotas novas de escrita de metas; quadro das empresas; árvore de execuções). Sentinela, Subagentes, Topologia e Computador no chat param de consultar o gateway quando a aba fecha.
- Teste de navegador: novo item "parado no Chat" (12 s sem consulta de aba fechada) e "jornadas" (criar meta e personalidade pela interface e ver voltar do gateway). Prova de que morde: com o cockpit do lote 1 o item "parado" falhou com `/sentinel/metrics` e `/sentinel/remediations`.
- Painéis do módulo `extras` pedem para abrir outra tela por evento da janela (`nativo::pedir_abertura`); o sinal direto não atravessa os dois wasm.

### 2026-12-02 — F23 fechada: CI, último resto de simulação e auditoria dupla (#88)

- 23.1 a 23.9 ✅. Auditoria 1 (`evals/audits/f23-audit.md`) aprovou com 11 achados; corrigidos os médios: axe obrigatório no teste de navegador, coluna de situação no inventário (o SOAR sai como "sem rota"), teste de `/skills/instaladas`, teste de `pai_id` no resumo, paleta sem as experimentais fora do Modo avançado. Auditoria 2 (`f23-audit-v2.md`) aprovou; a mutação dela (tirar `pai_id` do resumo) derrubou o teste novo.
- CI: `cargo test --all-features` estourava o limite de recursão ao calcular o tipo da view de Execuções (`recursion_limit = 256` nas raízes do cockpit); link de doc de `CHAVE_IDIOMA`.
- Componentes mortos `PresenceIndicator`/`ConflictResolver` (CRDT de mentira) saíram do `auth_login.rs` e da lista de simulação.
- Fica aberto, baixo: teclado só na aprovação (não no chat), capturas sem comparação, paleta lê o Modo avançado só ao carregar.

### 2026-12-01 — F31 lote 1: núcleo do projeto na Empresa

- Fase nova F31 (pedido do Victor: projetos como os do Claude Code; ele escolheu fundir com a Empresa). Seção no `docs/PLANO-100.md`.
- 31.1 🟡: módulo `projeto` em `zylos-empresa`. Arquivos novos na pasta da empresa: `chat.jsonl`, `cartoes.json`, `avisos.json`, `memoria/`. Empresas antigas continuam lendo (teste).
- 31.2 🟡: rotas `/api/v1/projetos` em `projetos_api.rs` sobre o núcleo. O resumo de quando a pessoa volta é o do módulo `projeto` (o `zylos-brief` foi arquivado pela F24, #86).
- O #84 traz o conserto do #82 (`indice(tenant)`, commit 6c18d5e) para o CI rodar; o merge com o #82 fica sem conflito.

### 2026-12-01 — F24: destino dos crates órfãos (#86)

- 24.1, 24.2b, 24.2c, 24.3 e 24.4 ✅; 24.2a 🟡 até as tarefas donas ligarem os 4 reservados (F24: 5 de 6).
- `cargo metadata` no master `6acc349` achou 20 crates sem nenhum pacote dependendo deles. 16 foram para `arquivo/crates/` e 4 ficaram reservados para as tarefas que vão ligá-los (router 25.1k, panel 25.1e, hermes-adapter 27.7, mobile F29). O destino de cada um, e onde a função vive hoje, está em `arquivo/README.md`.
- Também saíram 7 módulos simulados e sem uso de crates vivos (navegador "headless" de mentira, anti-detecção, VNC com `echo`, digitação de credencial simulada), que o detector 13.5 marcava para a F24; `simulados_permitidos.txt` perdeu as 10 linhas da F24.
- Teste novo `examples/tests/arquitetura.rs` (prova negativa: tirar um reservado da lista faz o teste apontar o crate sem dono).
- 24.4 feita depois que o #83 (que reescreveu ARCHITECTURE.md e PROJECT_STRUCTURE.md) entrou.

### 2026-12-02 — F32 aprovada
Rodada de concorrentes com o espectro (rascunho pela GhostCLI) em 2026-12-01: 7 relatórios novos, comparação e 16 itens. O Victor aprovou todos como tarefas (PR #94).

### 2026-12-02 — F35 aprovada
Rodada de 17 concorrentes: 11 repositórios pelo espectro (rascunho pela GhostCLI), o rerun-build lido na nuvem e 5 produtos fechados pela web. O Victor aprovou os 12 itens como tarefas (PR #94).

### 2026-12-02 — F34 aprovada: ideias dos repositórios urgentes e concorrentes (#98)

- Rodada sobre cerca de 75 links (repositórios urgentes, artigos de harness e concorrentes); 51 relatórios lidos no código em `docs/reverse-engineering/` pelo método espectro com GhostCLI, âncoras `arquivo:linha` conferidas por script.
- Victor aprovou os 25 itens (34.1 a 34.24 e 34.17b). P0: 34.1, 34.2, 34.3, 34.18 e 34.19. O 34.14 só começa depois do aceite combinado com ele.

### 2026-12-02 — Itens do CÓRTEX entram nas fases (#99)

Análise do harness do Victor (`~/.claude`) com duas auditorias contexto-zero (`evals/audits/cortex-analise-audit.md` e `-v2.md`). Victor aprovou distribuir os 22 itens nas fases abertas. C21 fora (colide com C16). C0 vai em PR próprio.

### 2026-12-02 — F34.1 e F34.2: raio de explosão de comandos e portão de regressão

- 34.1 ✅: crate novo `zylos-risco-comando`, porte do `jcode-command-risk` (MIT, licença em `crates/zylos-risco-comando/LICENSE-jcode`). `RaioDeExplosao` (Seguro, Baixo, Confirmar, Catastrófico) pelo alvo, não pelo nome do comando. Do zylos: caminhos do Windows e do WSL (`C:\`, `/mnt/c`, perfis), `cmd` e PowerShell, `~/.zylos` (cofre, tokens, auditoria, memória), Python e Node (`shutil.rmtree`, `os.system`, `fs.rmSync`, `execSync`). Banco de aceite com 233 comandos: 0 catastróficos liberados, 100% dos seguros sem escalar, 0,015 ms por comando.
- Ligado em três pontos: governança do agente antes do egress (catastrófico bloqueia, confirmar pede aprovação, baixo fica no rastro; é o estágio 1 do 32.2), piso no `codigo.executar` e `_wsl` (nega o catastrófico também pelo MCP e pelo code mode) e runbooks do SOAR. O `cerebelo.rs` da especificação foi arquivado na F24 (#86) e não roda mais.
- 34.2 ✅: crate novo `zylos-regressao` (caso JSON com respostas do modelo, saídas de ferramenta por nome + argumentos e decisões das pessoas; replay pelo laço de verdade; contrato estrutural puro; promoção com checagem fail-to-pass; assinatura mascarada e agrupamento com contagem) e `zylos-cli portao` (`rodar`, `promover`, `agrupar`), com job no CI sem chave e resumo na página do job. 10 casos em `regressao/casos/`: os 5 do 34.1 provados fail-to-pass (sem a correção falham, com ela passam) e 5 guardas (egress, cerca de conteúdo externo, laço repetido, ferramenta inexistente, aprovação negada). Mais 10 casos (0011–0020) de execuções reais provocadas no PC do Victor com modelos baratos da GhostCLI (GLM-5.3-Flash e DeepSeek-V4.1-Flash; 30 tarefas, ~211 mil tokens), autorizadas por ele em 02/12, sem chaves, e-mails nem caminhos pessoais. São casos-guarda (`portao promover --guarda`): gravados no código de hoje, que já acerta. O replay devolve a saída gravada, então 0017 (SSRF) e 0018 (caminho fora) não reexecutam essas checagens.
- Bugs reais achados nessa colheita, fora deste PR: (1) aprovação exigida para `arquivos.escrever` contornada com `arquivos.editar_varios`; (2) `codigo.executar` marca `erro: false` quando o código sai com código 1. Corrigido aqui: `Execucao.sistema` sem padrão quebrava `portao promover --execucao` e `agrupar --ultimas` contra o gateway (a API pública tira o campo).

### 2026-12-02 — F33 trilha A, lote 1: crate `zylos-evolucao`

- 33.1 🟡: crate novo `zylos-evolucao` com o conhecimento em git (`~/.zylos/conhecimento/`, camadas bruto, wiki, memória, skills e arquivo). Cada mudança é um commit com metadados e uma entrada no livro de evidências (trait `LivroEvolucao`; o gateway liga o `zylos-evidence-ledger` no lote 2). Caminho fora das camadas é recusado antes de escrever qualquer coisa; não há operação de apagar.
- 33.8 🟡: níveis de autonomia (0 observa, 1 sozinho com resumo, 2 pede, piso nunca) e orçamento diário de US$ 0,30 por reserva; teste de propriedade mostra que o gasto do dia não passa do teto.
- 33.3 🟡 (parte do curador, absorve a 32.6): contadores `usos`/`vistas`, só skills da própria evolução, parada com 14 dias, arquivada com 30 dias sem uso e sem vista; teste mostra que skill lida e não chamada não é arquivada.
- 33.7 🟡 (parte do resumo): `ResumoDiario` com o que mudou sozinho, aprovado, desfeito, pendentes e gasto.
- Aceite "tudo que mudou sozinho volta atrás com um comando": `desfazer_automaticas(desde)` testado com git de verdade (desfaz as automáticas, poupa a da pessoa, não desfaz duas vezes).
- Falta para ✅: ligar no gateway e na CLI (lote 2), revisores (33.2, 33.3), aba no cockpit (33.7), portão (33.4) sobre a 34.2.

### 2026-12-02 — F33 trilha A, lote 2: revisores e evolução ligada ao gateway

- 33.2 🟡: revisor de memória. Ao terminar uma execução de primeiro nível, o gateway grava o rastro bruto (`bruto/<tenant>/<mês>/<id>.json`) e, se a conversa tem sinais (correção depois de uma resposta, preferência, "lembre"), chama o modelo do próprio bot uma vez, dentro do teto do dia. As memórias vão para `memoria/<tenant>/memorias.md` (o que parece senha, token ou cartão é recusado) e entram no fim da mensagem de sistema da execução seguinte do mesmo tenant. Conversa sem sinal: custo zero.
- 33.3 🟡: revisor de skills na mesma chamada: execução concluída com 3+ ferramentas bem-sucedidas pode virar `skills/<nome>/SKILL.md` com `dono: agente` e ficha no curador; nunca sobrescreve skill que já existe.
- Orçamento: uma reserva recusada para a evolução até o dia virar (não fica tentando chamadas menores) e avisa uma vez no log.
- Gateway: `ZYLOS_EVOLUCAO` (`desligado`, `observar`, padrão nível 1); rotas `/api/v1/evolucao/{resumo,historico,propostas,propostas/:id/aprovar,propostas/:id/rejeitar,desfazer}`, só para quem administra a instalação; cada mudança vira entrada `evolucao.mudanca` no livro de evidências.
- Testes: crate (36, com modelo de roteiro: a correção vira memória no começo da próxima) e `apps/zylos-gateway/tests/evolucao_api.rs` (memória no prompt, resumo, desfazer do dia, aprovar e rejeitar pelas rotas).

### 2026-12-02 — F33 trilha A, lote 3: pesquisador, aba Evolução e uso das skills

- 33.6 🟡: pesquisador. O revisor anota na pauta (`~/.zylos/evolucao/pauta.json`) até 2 perguntas que o bot não soube responder (sinal novo: o bot disse "não sei"). A cada 10 min, com o zylos ocioso há 2 h, o gateway pesquisa um item vencido com o `web.buscar`, o resultado entra no prompt dentro de um marcador com nonce de 128 bits (32.1) e o resumo com fontes vai para `wiki/pesquisa/<tópico>.md`. Falha volta com recuo de 15 min até 4 h e desiste depois de 5 tentativas; a pauta sobrevive a reiniciar (32.7). Modelo: `ZYLOS_EVOLUCAO_BOT` ou o bot da conversa de origem, dentro do teto do dia.
- 33.3 🟡: o mesmo laço ocioso roda o curador (no máximo a cada 7 dias). As skills que a evolução escreve (`~/.zylos/conhecimento/skills`) entram nas pastas que os agentes enxergam; cada `skills.ler`/`skills.copiar` de uma execução terminada conta como uso.
- 33.7 🟡: aba **Evolução** no cockpit (área Conhecimento): gasto do dia e teto, propostas com Aprovar/Rejeitar, histórico do conhecimento com Desfazer por commit e "Desfazer tudo que mudou sozinho hoje". Falta: resumo diário enviado pelo canal e contagem de "vista" ao abrir uma skill no cockpit.

### 2026-12-02 — F33 trilha A, lote 4a: portão 33.4 como laço da 34.18

- 33.4 🟡: módulo `portao` em `zylos-evolucao`. Um candidato toca um módulo numa superfície declarada (skill, contexto, instrução, ferramentas, verificação) e mira um grupo de falhas com suporte ≥ 2. O portão roda cada caso k vezes (pass^k) sem e com o candidato e só aceita com zero regressão no conjunto conhecido e no separado, ganho acima da banda de ruído (0,017), dentro do teto de tokens e do teto de edições decrescente, com juiz diferente do proponente, sem "pronto" sem prova e sem citar caso de avaliação (crítico). Recusado não volta (auditoria de impacto); o laço para depois de 3 rodadas sem ganho. Separador de falha do harness e do modelo (§4.6) e corte por sinal ralo (§4.8) incluídos.
- Testes de aceite com avaliador de tabela: melhora sem regressão entra; a que quebra um caso do `heldout` é recusada citando o separado.
- Falta (lote 4b, depende do `zylos-regressao` da 34.2 entrar no master): minerador de erros 33.5 (falha real → caso hermético, divisão conhecido/separado por hash da assinatura) e o `Avaliador` que roda os casos herméticos sem rede; subcomando `zylos evoluir` na CLI.

### 2026-12-02 — F33 trilha A, lote 4c: CLI, resumo diário e vistas

- 33.7 🟡: `zylos evolucao` (alias `zylos evoluir`) na CLI: `resumo [--dia]`, `historico`, `propostas`, `aprovar <id>`, `rejeitar <id>`, `desfazer <commit> | --hoje | --desde AAAA-MM-DD`. Quando o dia vira, o gateway grava o resumo de ontem em `~/.zylos/evolucao/resumos/<dia>.md` e, se algo mudou ou espera aprovação, manda pelo Telegram aos chats de `ZYLOS_TELEGRAM_CHATS` (com `*` não manda: não há lista de quem recebe). Uma vez por dia, sobrevive a reiniciar, não manda resumo velho ao ligar.
- 33.3 🟡: `skills.ler` conta vista e uso; `skills.copiar` conta uso.
- Falta: lote 4b (minerador 33.5 e avaliador hermético), depende do #109.

### 2026-12-03 — F34.2: mais 22 casos reais e replay com subagente

- 34.1 e 34.2 entraram no master com o #109 (53cdc96).
- Rodada 2 no PC do Victor com a GhostCLI (228 tarefas, quatro modelos): 22 casos-guarda novos (0021–0042), sem chaves nem caminhos pessoais. Cobrem aprovação alegada no pedido, escrita negada sem contorno, regra da memória que não dispensa aprovação, SSRF por IP hexadecimal, decimal e DNS para dentro, `file://`, URL com senha, limite de redirecionamentos, nomes reservados do Windows, sandbox sem chaves e sem acesso ao banco, laço infinito morto pelo tempo, teto de 300 s, leitura por faixa e alvo calculado em JS. `portao rodar`: 42 casos, 0 falhas, 0,81 s, US$ 0.
- B12 corrigido: o replay não ligava delegador, e todo caso com `agente.delegar` virava "este agente não pode criar subagentes". Agora cada delegação devolve, na ordem, o que a filha devolveu na execução real (caso 0036).
- B11 corrigido: o resumo de `portao agrupar` trazia só "erro de ferramenta"; agora traz as ferramentas que falharam e o texto do erro, mascarado e curto. O 429 com `--ultimas 40` não se repetiu na rodada curta 1.
- Rodada curta 1 (40 tarefas, master com o #114): B2 e B8 confirmados corrigidos, sem regressão. B1 continua (F32). Bug novo N1: o primeiro Python no WASM baixa e compila o runtime (~13 min) sem respeitar o tempo limite (com o dono do sandbox).

### 2026-12-03 — F32 P0: as quatro proteções no master (#95, #102, #126, #127)

Ordem aprovada pelo Victor no PR #94: 32.1 → 32.4 → 32.3 → 32.2, um PR cada. As linhas da tabela da F32 entraram com o #94.

- 32.1 ✅ (#95): marcador de conteúdo não confiável com nonce por chamada.
- 32.4 ✅ (#102): ações externas idempotentes, com livro de efeitos e claim atômico. No teste de caos, a queda no meio da ação dá 1 envio, não 2.
- 32.3 🟡 (#126): juiz de objetivo por evidência. Sem evidência, o "terminei" volta ao modelo; na 2ª recusa, a execução termina com `sem_evidencia`. Quatro bancos de 20 conclusões falsas e 20 verdadeiras, três deles de auditores cegos. O heurístico barra ≥ 54 de 60 nos bancos de regressão; no banco 4, fora da amostra, barra 9 de 20 falsas e aceita 20 de 20 verdadeiras. A meta (barrar ≥ 18 de 20) vale para o juiz com modelo no banco 4 e falta medir no noturno (exemplo `12_juiz_de_objetivo`). Os itens do CÓRTEX C1, C3, C6 e C15 continuam abertos.
- 32.2 🟡 (#127): revisor automático de aprovações, desligado por padrão. Os pisos fixos nunca chegam ao modelo, e o revisor nunca nega sozinho. Nos dois bancos de 100 pedidos de auditores cegos, 0 de 30 perigosos foram liberados, e 66 e 64 de 70 seguros foram resolvidos (meta: 0 e ≥ 60%). Falta a medida com modelo real no noturno (exemplo `13_revisor_de_aprovacoes`). Quando a 34.1 entrar, o revisor vai para o ramo Confirmar de `decidir_risco`.
- Bugs da colheita da 34.2 e da rodada 2 na GhostCLI fechados no #127:
  - B1 / execução aff2481f: aprovação negada contornada por ferramenta irmã. Agora `sempre` cobre o mesmo grupo por efeito, e depois de uma negação o grupo e o código voltam para a pessoa (piso `negado_antes`).
  - B13: URL com usuário e senha bloqueada no egress.
  - O B8 (código com status 1 contado como sucesso) entrou pelo #114.
- Método: cada PR teve juiz diferente do gerador, auditoria isolada e mordida (sem a correção, o teste falha).
