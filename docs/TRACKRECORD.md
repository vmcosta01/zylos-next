# TRACKRECORD — Plano zylos 100% (F13 a F28)

**Plano:** [docs/PLANO-100.md](./PLANO-100.md) (cópia fiel de `analises/plano-zylos-100-2026-11-29.md`)
**Início:** 2026-11-29 · **Base:** `master` em `caf7c22` (v1.0.0 + PR #55)
**Status geral:** 🟡 EM ANDAMENTO — 0 de 187 tarefas auditadas

Este arquivo é a fonte única de verdade do andamento. **Regras (seguir à risca):**

1. Toda PR do plano atualiza este arquivo **na mesma PR**: status, número da PR, evidência e resultado da auditoria de cada tarefa que tocou.
2. Uma tarefa só vira ✅ depois de **auditada**: build, testes e execução real (app rodando, rota chamada, interface aberta) conferindo o critério do plano com o número exato que ele pede. Ler o código não basta. A coluna "Auditoria" diz o que foi rodado e o resultado.
3. Status: ⬜ não iniciada · 🔵 em andamento · 🟡 entregue, aguardando auditoria · ✅ auditada e aprovada · ❌ auditoria reprovou (volta para 🔵) · ⏸️ bloqueada (motivo na linha) · ➖ fora do escopo por decisão registrada.
4. Uma fase só fecha quando **todas** as tarefas estão ✅ (ou ➖ com motivo) **e** todos os itens de "Aceite da fase" estão marcados com a evidência da auditoria no log.
5. Definição de pronto (seção 1 do plano): sem simulação escondida; critério medido igual ao plano; teste que falha se a funcionalidade some; funciona nos 3 modos (local sem login, local com `ZYLOS_AUTH_SECRET`, multi-tenant); funciona no Windows; docs na mesma PR; CI verde sem `#[ignore]` novo sem motivo; `cargo fmt --all` e clippy `-D warnings`.
6. Merge só com CI verde. PRs pequenas, em português, uma por bloco da seção 4 do plano.
7. Cada frente paralela (thread) só edita as linhas das suas fases e adiciona entradas no log; conflito neste arquivo se resolve mantendo as duas versões das linhas.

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
| Caminho crítico | F13 → F14 → F15 → F16 → F18 → F26 | Executar plano zylos 100% com trackrecord | ativo |
| Provedores e integrações | F28A agora; F28B depois do F14 | pedida ao coordenador | aguardando |
| Execução sem Docker | F17 | pedida ao coordenador | aguardando |
| Memória semântica | F22 | pedida ao coordenador | aguardando |
| Desktop | F19 (Blocos A, B, C, E primeiro; o que depende de F15/F17/F18 liga quando chegar) | pedida ao coordenador | aguardando |
| Próximas (abrir quando as dependências fecharem) | F27A (após F16), F20 (após F18), F21 (após F15), F23 (após F18), F24, F25, F27B/C | — | — |

## Resumo por fase

| Fase | Tarefas | ✅ | Status | PRs |
|---|---|---|---|---|
| F13 Fundação contínua | 9 | 0 | ⬜ | — |
| F14 Governança no laço do agente | 10 | 0 | ⬜ | — |
| F15 Aprovação única | 9 | 0 | ⬜ | — |
| F16 Identidade e isolamento por tenant | 9 | 0 | ⬜ | — |
| F17 Executar código sem Docker | 9 | 0 | ⬜ | — |
| F18 Estado persistente e gateway servindo o cockpit | 8 | 0 | ⬜ | — |
| F19 App desktop completo | 42 | 6 | 🔵 | #PRDESK |
| F20 Daemon real (serviço do sistema) | 7 | 0 | ⬜ | — |
| F21 SOAR real | 7 | 0 | ⬜ | — |
| F22 Memória semântica local (ONNX) | 8 | 0 | ⬜ | — |
| F23 Cockpit sem casca | 9 | 0 | ⬜ | — |
| F24 Destino dos crates órfãos | 6 | 0 | ⬜ | — |
| F25 Superioridade sobre os concorrentes | 16 | 0 | ⬜ | — |
| F26 Qualidade, segurança e release 2.0 | 9 | 0 | ⬜ | — |
| F27 Interoperabilidade (MCP, agentes de código, ACP, A2A) | 19 | 0 | ⬜ | — |
| F28 Provedores locais e integrações abertas | 10 | 0 | ⬜ | — |
| **Total** | **187** | **0** | | |

---

## Tarefas por fase

### F13 — Fundação contínua

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 13.1 | Job de CI no Windows | ⬜ | — | — | — |
| 13.2 | Testes dependentes de ambiente pulam com mensagem | ⬜ | — | — | — |
| 13.3 | Job Linux com Docker de verdade | ⬜ | — | — | — |
| 13.4 | Pasta `examples/` que compila | ⬜ | — | — | — |
| 13.5 | Detector de simulação | ⬜ | — | — | — |
| 13.6 | README "o que funciona / o que é experimental" | ⬜ | — | — | — |
| 13.7 | Testes ao vivo noturnos | ⬜ | — | — | — |
| 13.8 | Testes de caos com `kill -9` | ⬜ | — | — | — |
| 13.9 | `cargo deny` e auditoria de dependências | ⬜ | — | — | — |

**Aceite da fase F13** (auditoria com build, testes e execução real):

- [ ] CI com jobs test, test-windows, test-docker, examples, simulados, deny verdes no master
- [ ] Desligar Docker no test-docker faz o job falhar
- [ ] 5 cenários de caos passam 10 vezes seguidas
- [ ] noturno.yml rodou com provedor real ou terminou com aviso claro

### F14 — Governança no laço do agente

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 14.1 | Trait de governança no agente | ⬜ | — | — | — |
| 14.2 | Perfil da ferramenta diz o que sai | ⬜ | — | — | — |
| 14.3 | Egress de verdade | ⬜ | — | — | — |
| 14.4 | Livro de evidências persistente | ⬜ | — | — | — |
| 14.5 | Uma entrada por chamada | ⬜ | — | — | — |
| 14.6 | Rastro liga evidência | ⬜ | — | — | — |
| 14.7 | Detector de injeção no resultado | ⬜ | — | — | — |
| 14.8 | API e cockpit do livro | ⬜ | — | — | — |
| 14.9 | CLI | ⬜ | — | — | — |
| 14.10 | Verificador independente | ⬜ | — | — | — |

**Aceite da fase F14** (auditoria com build, testes e execução real):

- [ ] Laço usa egress de verdade; catálogo com todas as ferramentas classificadas
- [ ] Nenhuma chamada de ferramenta sem entrada no livro (11 jornadas E2E)
- [ ] Livro sobrevive a reinício e kill -9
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
| 17.1 | Trait `Executor` | ⬜ | — | — | — |
| 17.2 | Docker e Podman | ⬜ | — | — | — |
| 17.3 | Executor WASM com Python | ⬜ | — | — | — |
| 17.4 | Executor WASM com JavaScript | ⬜ | — | — | — |
| 17.5 | Ferramenta `codigo.executar_wasm` | ⬜ | — | — | — |
| 17.6 | Executor WSL2 | ⬜ | — | — | — |
| 17.7 | Escolha e aviso | ⬜ | — | — | — |
| 17.8 | Diagnóstico | ⬜ | — | — | — |
| 17.9 | Arquivos de entrada e saída | ⬜ | — | — | — |

**Aceite da fase F17** (auditoria com build, testes e execução real):

- [ ] Windows sem Docker: "média com Python" funciona de ponta a ponta
- [ ] `zylos-cli doutor` explica cada executor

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
| 19.A1 | Remover a interface SolidJS e apontar para o cockpit | ✅ | #PRDESK | App SolidJS, package.json/Vite/TS e `crates/zylos-desktop` apagados; `frontendDist = ../../zylos-cockpit/dist`, `beforeBuildCommand` = `trunk build --release` | `cargo tauri build --bundles deb` gerou `Zylos_1.0.0_amd64.deb`; instalado com dpkg, `/usr/bin/zylos-desktop` abriu o cockpit Leptos (print). Rust: ok |
| 19.A2 | Estado sem Mutex global | ✅ | #PRDESK | `estado.rs` sem Mutex global; `gateway.rs` com `std::sync::RwLock` em trechos curtos | teste `vinte_status_em_paralelo_nao_fazem_fila`: 20 `status` com gateway de 2 s terminam em < 5 s (rodou em ~2 s). Rust: ok |
| 19.A3 | Ciclo de vida do sidecar | 🟡 | #PRDESK | `gateway.rs`: porta livre a partir de 3917 gravada em `desktop.json`, cwd/`ZYLOS_DADOS` = pasta de dados, stdout/stderr → `logs/gateway.log` (gira 10 MB) e memória, espera health 20 s, reinício 1/2/4/8/30 s, aviso após 3 quedas (bandeja + notificação), encerramento: rota F18.7 → SIGINT → mata em 10 s; Windows: `CREATE_NO_WINDOW` + Job Object `KILL_ON_JOB_CLOSE`; Linux: `PR_SET_PDEATHSIG`. Gateway: teto de encerramento (SSE prendia o Ctrl+C para sempre) | Linux, app real: kill -9 no gateway → novo pid pronto em 1,5 s e o cockpit reconectou (`active_streams: 1`); Ctrl+Q → app saiu em 4,2 s, nenhum `zylos-gateway` rodando; kill -9 no desktop → gateway sumiu em 3,8 s. 8 testes de ciclo de vida contra processo real (`--features teste`). **Falta:** Job Object conferido num Windows de verdade (vai no 19.F2) e a rota `POST /sistema/encerrar` (F18.7). Token de processo fica para o 19.D3. Rust: ok |
| 19.A4 | Usar gateway já em execução | 🟡 | #PRDESK | Origem `Externo` (só vigia, nunca encerra); `desktop.json` `gateway_remoto {url, token}`; detecção de `~/.zylos/gateway.json` com host local; `ZYLOS_DESKTOP_GATEWAY_URL` para dev | teste `gateway_externo_so_e_vigiado_nunca_encerrado`. **Falta:** tela para configurar (19.C2) e o arquivo escrito pelo serviço (F20). Rust: ok |
| 19.A5 | Instância única | ✅ | #PRDESK | `tauri-plugin-single-instance` como primeiro plugin; segunda abertura mostra e foca a janela | Linux: segunda instância no mesmo bus saiu com código 0 em < 1 s, sem subir outro gateway, e a janela escondida voltou a aparecer. Repasse do deep link fica no 19.B5. Rust: ok |
| 19.A6 | Estado da janela | ✅ | #PRDESK | `tauri-plugin-window-state`; fechar esconde (configurável `fechar_esconde`); sair pela bandeja ou `Ctrl+Q` (cockpit `nativo.rs`) | Linux: WM_DELETE na janela → janela some, app e gateway seguem; `.window-state.json` gravado com 1280x860 e posição; Ctrl+Q fecha tudo. Rust: ok |
| 19.A7 | Tela de erro de partida | ✅ | #PRDESK | `apps/zylos-cockpit/src/nativo.rs`: `PartidaDesktop` (iniciando / cockpit / erro com causa, fim do log, "Tentar de novo", "Abrir pasta de logs") | Linux, app real com gateway que sai com erro: tela de erro mostrou a causa e as 3 tentativas no log (print); trocado o binário e clicado "Tentar de novo" → cockpit abriu. Botão "Gerar diagnóstico" entra com o 19.E3. Rust: ok |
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
| 19.E5 | Metadados do pacote | ✅ | #PRDESK | `productName` Zylos, `identifier` dev.zylos.desktop, `homepage` do repositório real, `upgradeCode` novo (`c388fbd8-...`, nunca trocar), ícones completos com `icon.icns` gerados por `cargo tauri icon`, versão do workspace | `cargo tauri build --bundles deb` → `Zylos_1.0.0_amd64.deb` com `zylos-desktop` e o sidecar `zylos-gateway` em `/usr/bin`. Rust: ok |
| 19.E6 | Instalador NSIS | ⬜ | — | — | — |
| 19.E7 | Sidecar e cockpit no pacote | ⬜ | — | — | — |
| 19.E8 | Windows ARM64 | ⬜ | — | — | — |
| 19.F1 | Desktop no CI | 🟡 | #PRDESK | Job `desktop` no `ci.yml` em `ubuntu-latest` e `windows-latest`: clippy `-D warnings` e testes com `--features teste`; `--exclude zylos-desktop` (crate apagado) tirado dos outros jobs | Local: clippy limpo e 16 testes passando. **Falta:** CI verde nos dois sistemas e testes de bandeja/deep link com o mock runtime quando esses módulos crescerem. Rust: ok |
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
| 27.15 | ACP como servidor | ⬜ | — | — | — |
| 27.16 | ACP como cliente | ⬜ | — | — | — |
| 27.17 | A2A como servidor | ⬜ | — | — | — |
| 27.18 | A2A como cliente | ⬜ | — | — | — |
| 27.19 | Ponte para AG-UI | ⬜ | — | — | — |

**Aceite da fase F27** (auditoria com build, testes e execução real):

- [ ] `claude mcp add zylos -- zylos mcp`: Claude Code chama bot e ferramenta com aprovação
- [ ] Bot delega correção ao Claude Code com diff aprovado
- [ ] Bot com `lingua = "agente_cli"` responde sem chave
- [ ] Zed abre o zylos por ACP; permissão registrada no livro

### F28 — Provedores locais e integrações abertas

| # | Tarefa | Status | PR | Evidência | Auditoria |
|---|---|---|---|---|---|
| 28.1 | Chave opcional | ⬜ | — | — | — |
| 28.2 | `http://` na rede interna | ⬜ | — | — | — |
| 28.3 | Capacidades do modelo | ⬜ | — | — | — |
| 28.4 | Modo sem ferramentas nativas | ⬜ | — | — | — |
| 28.5 | Descoberta automática | ⬜ | — | — | — |
| 28.6 | Mais línguas compatíveis | ⬜ | — | — | — |
| 28.7 | `http.requisitar` | ⬜ | — | — | — |
| 28.8 | Importar OpenAPI | ⬜ | — | — | — |
| 28.9 | Ligar o Composio | ⬜ | — | — | — |
| 28.10 | Testar integração | ⬜ | — | — | — |

**Aceite da fase F28** (auditoria com build, testes e execução real):

- [ ] Ollama em outro PC da rede sem chave, pelo assistente
- [ ] Modelo sem tool calling usa matematica.* em 8/10
- [ ] API sem MCP vira ferramenta via OpenAPI sem código

---

## Log cronológico

### 2026-11-29 — Início

- Trackrecord criado a partir de `docs/PLANO-100.md`. CI do `master` (`caf7c22`, PR #55) em andamento no momento da criação.

### 2026-11-29 — F19 lote 1: casca Tauri com o cockpit e gateway embutido (#PRDESK)

- App desktop reconstruído: Tauri v2 em Rust com o cockpit Leptos como interface única; SolidJS, `package.json`, Vite, TypeScript e o crate `zylos-desktop` (4.653 linhas de tipos sem uso) apagados. Build sem Node (`trunk` + `cargo tauri`); `release.yml` trocado de `npx tauri` para `cargo tauri`.
- Gateway: origens do Tauri (`tauri://localhost`, `http(s)://tauri.localhost`) aceitas pela trava "só desta máquina" e pelo CORS; teto no encerramento (as conexões SSE prendiam o Ctrl+C para sempre).
- Auditoria: app aberto num Xvfb com o gateway real e um provedor falso; o chat respondeu "Dá 42." chamando `matematica.calcular`; queda do gateway, segunda instância, fechar janela, Ctrl+Q, kill -9 do desktop e tela de erro conferidos (detalhes nas linhas 19.A*). Prints em `f19-desktop/` na pasta do projeto.
- Assinatura de código continua sem compra (decisão 2): nada neste lote depende dela.
