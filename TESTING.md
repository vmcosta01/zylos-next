Atualizado em 2027-01-01 · base aed44e66

# TESTING — Zylos-Next

Conceito #6 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md): o teste nasce antes do código ou junto com ele.
Caminho feliz verde **não basta**. Toda correção passa pela mordida: reverta o conserto, a suíte tem de ficar
vermelha na asserção certa, e o conserto volta.

Este arquivo diz o que **existe e roda hoje** (código e `.github/workflows/`). O de 2026-11-05 descrevia uma árvore
`tests/{unit,integration,e2e,fixtures,benchmarks}` com `bot_system.rs`, `docker-compose.test.yml`, `loom` e
matriz RBAC com cobertura ≥ 95%, e nada disso existe. Testes de propriedade (`proptest!`) existem em poucos crates
(`zylos-migracoes`, `zylos-egress`, `zylos-evolucao` e o app desktop); `loom` não é usado. O checklist do cockpit v2 está em
[docs/cockpit-v2-redesign/TESTING.md](./docs/cockpit-v2-redesign/TESTING.md) (T1 a T8, de 2026-11-18). Ele é o plano
daquela fase: onde ele e este arquivo divergem, vale este, que foi conferido no código.

---

## 1. Os 8 tipos (status real)

Status: ✅ coberto por teste ou job citado · 🟡 parcial · ❌ **lacuna**.

| Tipo | Status | O que cobre hoje (teste ou job) | Lacuna |
|---|---|---|---|
| **Happy path** | ✅ | Job `examples` (os exemplos numerados de `examples/` rodam e conferem o próprio resultado, F13.4). Jornadas E2E do gateway em `tests/zylos-e2e/src/jornadas.rs`: 11 jornadas, nº de passos de ferramenta = nº de evidências (TRACKRECORD 14.5). E2E do **app instalado** no Windows x64 e ARM64 (`apps/zylos-desktop/e2e`, `desktop-e2e.yml`), com os cenários de `e2e/src/main.rs`: instalar, primeira vez, queda do gateway, notificações de falha e conclusão, mover dados (ida e volta), controle do computador, atualização e desinstalar. RAG com modelo real: `rag-modelo` (Linux) e `rag-windows` | As jornadas do cockpit no navegador usam um gateway com dados vazios; com dados de verdade, só no PC |
| **Validação** | 🟡 | Gateway: `criar_rejeita_categoria_invalida_e_resumo_vazio`, `resolve_approval_refuse_and_invalid_decision` (`apps/zylos-gateway/src/approvals_api.rs`). Desktop: `deep_link.rs::recusa_o_que_nao_e_rota_simples` (17 links ruins); atalho inválido recusado ao salvar (19.B6). Cockpit: `tabs.rs::shortcut_tests`, `assistente_inicial::pode_avancar` | Formulários do cockpit sem validação inline nem teste (ver [APP_FLOW.md](./APP_FLOW.md), coluna Validation) |
| **Erro** | ✅ | Job `caos` (`apps/zylos-gateway/tests/caos.rs`: binário real, `kill -9` em 5 pontos, 10 repetições, F13.8). Teste de queda no E2E desktop: mata o gateway no meio da execução e outro sobe (19.F4). `test-docker` com a prova de que falha sem Docker (`DOCKER_HOST` inválido, F13.3). Cockpit: `ui_error.rs` (2 testes), transições de `nativo.rs` (tela de erro de partida) | Estados de erro de cada aba do cockpit não são exercitados no navegador |
| **Permissões** | 🟡 | `apps/zylos-gateway/src/api_auth.rs`: `sem_token_recusa_e_health_passa`, `token_revogado_recusa`, `aprovacao_exige_admin_e_sobrescreve_autoria`, `classifica_rotas_admin`, `assumir_e_liberar_controle_sao_de_admin_e_o_dono_vem_do_token`. `token_processo.rs::sem_o_token_so_a_saude_responde` (19.D3). Desktop: `tests/capabilities.rs::cada_janela_so_alcanca_o_que_a_capability_lista` (19.D2). Regras do controle do computador: 7 testes em `src-tauri/src/computador/regras.rs` (19.G3). Entre tenants: `rotas_com_identidade.rs::toda_rota_pede_a_identidade_ou_esta_na_lista`, `execucoes_api.rs::outro_tenant_nao_ve_nem_mexe_nas_execucoes` e `approvals_api.rs::outro_tenant_nao_ve_nem_decide_aprovacoes`. Egress: detector e injeção em `crates/zylos-egress` (14.3, 14.7) | Os testes entre tenants são por área (`outro_tenant_*` no gateway), não uma matriz única de papel por rota |
| **Responsividade** | 🟡 | Job "Cockpit no navegador": jornadas com a tela em 390 px, entre elas o menu lateral pelo teclado (F85.12). O job `telas` compara as telas com a foto aprovada | Nem toda aba é aberta em largura de celular |
| **Acessibilidade** | ✅ | Job "Cockpit no navegador": axe-core em cada aba e jornada, WCAG 2.0/2.1 A e AA e 2.2 AA (botão e link sem nome, contraste, alvo de toque menor que 24 px; F23.6 e F61.12); cada captura ganha a versão com protanopia, deuteranopia e tritanopia em `daltonismo/` no artefato. `daltonismo.rs::cores_de_estado_se_distinguem_com_daltonismo` exige que `--ok` e `--err` continuem distintos nas três simulações, nos dois temas | A simulação de daltonismo é para olhar; só as cores de estado têm conferência automática |
| **Regressão** | ✅ | `Test Suite` (`cargo test --workspace --all-features`, Linux) e `Test Suite (Windows)` (9 pacotes, `--no-fail-fast`, F13.1). `examples/tests/regras.rs::sem_simulacao_escondida` (F13.5) e `examples/tests/estado.rs::readme_e_estado_md_batem_com_o_toml` (F13.6). `crates/zylos-approval/tests/arquitetura.rs::so_existe_um_approval_request` (F15). Teste de atualização 1.0.0 → 1.0.1 mantendo os dados (19.F3). `clippy -D warnings`, `rustfmt`, `cargo deny`, MSRV 1.95 | O job `E2E Tests (Chrome Headless)` do cockpit só confere o ambiente WASM e a serialização (`uuid`, `js_sys::Date`, `RwSignal`, `gloo_net`); não abre telas |
| **Performance** | 🟡 | `WASM Size Check`: cada `_bg.wasm` < 5 MB gzip e o principal < 1 MB gzip (`ci.yml`). E2E desktop mede instalador < 40 MB, chat utilizável < 3 s e memória privada parada < 250 MB (19.F5). `crates/zylos-rag/tests/avaliacao.rs` falha abaixo de 85% no top 5 (F22.6) | Os benches Criterion (`crates/{zylos-live-comm,zylos-memory-system,zylos-sandbox,zylos-verification}/benches`) **não rodam no CI** e os de sandbox e verification são placeholders ([docs/BENCHMARKS.md](./docs/BENCHMARKS.md)). O tempo até interativo do cockpit (F23.7) não está no CI |

## 2. Jobs de CI (`.github/workflows/ci.yml`, em todo push e PR)

| Job | Para quê |
|---|---|
| `mudancas` | O que mudou |
| `check` | Compila |
| `quarentena` | Quarentena de dependências novas |
| `aneis` | Anéis de confiança entre crates |
| `olhar` | Bloco "o que olhar" no PR |
| `fluxos` | Workflows (actionlint e zizmor) |
| `rag-modelo` | RAG com modelo local |
| `ocr-celular` | OCR do celular |
| `rag-windows` | RAG com modelo local (Windows) |
| `fmt` | Rustfmt |
| `clippy` | Clippy |
| `test` | Suíte inteira no Linux (inclui os testes puros do cockpit) |
| `test-windows` | Windows (F13.1) |
| `test-docker` | Docker de verdade (F13.3) |
| `caos` | `kill -9` (F13.8) |
| `portao` | Portão de regressão |
| `examples` | Caminho feliz (F13.4) |
| `executores-windows` | Código sem Docker no Windows (F17) |
| `sandbox-nativo` | Sandbox nativo |
| `servico` | Serviço do sistema |
| `docs` | Documentation |
| `coverage` | Informativo: **não há limite mínimo de cobertura** |
| `security-audit` | Licenças e vulnerabilidades (cargo deny) |
| `msrv` | MSRV Check (Rust 1.95) |
| `desktop` | App desktop (19.F1) |
| `build-release` | Build Release |
| `docker` | Imagem Docker |
| `wasm-build` | Cockpit |
| `navegador` | Cockpit no navegador (todas as abas) |
| `telas` | Telas iguais à foto aprovada |
| `wasm-size-check` | WASM Size Check (<5MB gzipped) |
| `e2e-tests` | Ambiente WASM (ver Regressão) |
| `ci-ok` | CI concluído |

Outros workflows:

| Workflow | Gatilho | Para quê |
|---|---|---|
| `bench-bugs.yml` | `workflow_dispatch` | Conserto de 10 bugs semeados, com modelo real (`bench_bugs`), no PC |
| `bench-otimizador.yml` | `workflow_dispatch` | O otimizador de prompt, com modelo real (`bench_otimizador`), no PC |
| `bench-pesquisa.yml` | `workflow_dispatch` | A pesquisa profunda contra o deepagents, com modelo real (`bench_pesquisa`), no PC |
| `bench-rastreador.yml` | `workflow_dispatch` | O rastreador contra o crawl4AI em 50 páginas reais (`bench_rastreador`), no PC |
| `bench-regras.yml` | `workflow_dispatch` | As 10 tarefas de seguir as regras do repositório, com modelo real (`bench_regras`), no PC |
| `celular.yml` | `pull_request`, `schedule` (cron `37 7 * * *`), `workflow_dispatch` | APK de depuração e pareamento, controle e Parar no emulador |
| `criacao.yml` | `workflow_dispatch`, `pull_request` | Cena e jogo de verdade (Linux) e edição de vídeo de verdade (Windows) |
| `delegar.yml` | `workflow_dispatch` | Manda pedidos de rascunho e de revisão aos modelos da GhostCLI |
| `deploy-preview.yml` | `pull_request` | Build Cockpit WASM e deploy to Cloudflare Pages Preview |
| `deploy-prod.yml` | `push` | Pre-Deploy Validation, deploy to Cloudflare Pages (Production) e Create GitHub Release |
| `desktop-e2e.yml` | `pull_request`, `push`, `workflow_dispatch` | App instalado (Windows) |
| `ghostcli-mcp.yml` | `pull_request`, `push`, `schedule` (cron `30 6 * * *`), `workflow_dispatch` | Sem chave e ao vivo (PC do Victor) |
| `instalador.yml` | `workflow_dispatch`, `pull_request` | Instalador Windows x64 |
| `integrations-sandbox.yml` | `workflow_dispatch`, `schedule` (cron `0 9 * * 1`), `push` | Integrations (mock + sandbox) |
| `mobile-android.yml` | `workflow_dispatch`, `schedule` (cron `17 6 * * 0`) | Android |
| `noturno.yml` | `schedule` (cron `23 22 * * *`), `workflow_dispatch` | Madrugada: esperar, deriva, guardas, fuzz, miri, anneal, sandbox-nativo, orcamento, ao-vivo e evolucao-skills |
| `ponte-piloto.yml` | `workflow_dispatch`, `pull_request` | SQL Server de verdade e registro e dois programas (Windows) |
| `regua-conversas.yml` | `pull_request`, `workflow_dispatch` | Busca de conversas (36 perguntas) |
| `release.yml` | `push`, `workflow_dispatch` | Binários, extensão do navegador, instalador Windows, pacotes Linux, SBOM, imagem Docker, chart Helm, APK do celular e publicar no release |
| `revisao.yml` | `pull_request`, `issue_comment` | Revisão com prova |
| `segredos.yml` | `push`, `pull_request`, `schedule` (cron `17 6 * * 1`), `workflow_dispatch` | Varredura de segredos (gitleaks) |

## 3. Onde os testes moram

| Lugar | O que tem |
|---|---|
| `#[cfg(test)]` dentro de cada crate | Testes de unidade (padrão do repositório) |
| `apps/zylos-gateway/tests/` | Rotas por área (`bots_api.rs`, `documentos_api.rs`, `execucoes_api.rs`, `fluxos_api.rs`, `skills_api.rs` …), `caos.rs`, `local_guard.rs`, `referencia_ferramentas.rs`, CRDT e relay |
| `tests/zylos-e2e/` | Jornadas E2E (`src/jornadas.rs`), provedor falso (`examples/modelo_falso.rs`) e bench do agente (`examples/bench_agente.rs`) |
| `examples/` + `examples/tests/` | Exemplos executáveis e regras do repositório (simulação escondida, estado do README) |
| `apps/zylos-cockpit/src/**` (`#[cfg(test)]`) | Testes puros: atalhos, abas, `ui_error`, risco da aprovação, fontes F22, transições da partida |
| `apps/zylos-cockpit/tests/` | `wasm-bindgen-test` no Chrome headless |
| `apps/zylos-desktop/src-tauri/tests/` | `capabilities.rs`, `ciclo_gateway.rs` |
| `apps/zylos-desktop/e2e/` | E2E do app instalado (WebDriver por HTTP, Rust) |
| `crates/zylos-rag/tests/` | `avaliacao.rs` (200 perguntas), `busca.rs`, `modelo_local.rs`, `reordenador.rs` |
| `evals/rag/` | Corpus (25 documentos) e `perguntas.jsonl` (200), ver [EVALUATION.md](./EVALUATION.md) |

## 4. Regras do repositório

1. **Tudo em Rust** (TRACKRECORD, regra 7): testes e ferramentas também. Exceções: código que os bots executam,
   `sw.js` e `extras-loader.js`, e os scripts que rodam os concorrentes nos benchmarks.
2. **Teste que depende de ambiente pula com mensagem**, e o modo obrigatório falha (`ZYLOS_EXIGIR_DOCKER=1`, F13.2).
   Nenhum `#[ignore]` novo sem motivo.
3. **Sem simulação escondida:** `sem_simulacao_escondida` falha com ocorrência nova fora de
   `scripts/simulados_permitidos.txt`.
4. **Tarefa só vira ✅ com execução real** (app rodando, rota chamada, interface aberta) registrada no
   [TRACKRECORD](./docs/TRACKRECORD.md) (regra 2).
5. **Mordida:** a suíte tem de ficar vermelha na asserção certa. Antes de concluir, confira o sha256 do alvo antes e
   depois.
6. **Teste instável se reproduz pela semente, nunca com mais repetições** (F62.1). Teste com sorteio usa
   `zylos_relogio::semente::para_cada`: na falha ele imprime `ZYLOS_SEED=<n>`, e
   `ZYLOS_SEED=<n> ITERATIONS=1 cargo test ...` repete exatamente o caso. Tempo em teste vem do
   `zylos_relogio::RelogioFalso` (ou do relógio pausado do tokio), não de `sleep` real.
7. **Bytes por rota (F61.13):** `bytes_por_rota_dentro_do_orcamento` (`apps/zylos-gateway/tests/execucoes_api.rs`) mede o
   tamanho da execução, da lista, do fluxo de eventos e dos recibos de uma execução de calculadora. Passar de
   alvo × (1 + margem) de `apps/zylos-gateway/tests/orcamento_bytes.toml` reprova; aumento de propósito sobe o alvo no
   mesmo PR, com o motivo na descrição.
8. **Guia que roda** (F62.11): bloco de configuração num guia de `docs/` leva a marca na cerca
   (```` ```toml bot ```` para `bot.toml`, ```` ```toml provedores ```` para `provedores.toml`) e o teste
   `examples/tests/guias.rs` o passa pelo carregador de verdade.

## 5. Lacunas abertas (ordem sugerida)

1. Erro, tela vazia e carregando de cada aba do cockpit, no navegador (hoje só o caminho que dá certo).
2. Todas as abas em largura de celular.
3. Job de benchmark Criterion com baseline e bloqueio por regressão ([EVALUATION.md](./EVALUATION.md) §4).
4. Mensagens de 409 e 410 nas aprovações (hoje só "HTTP 409/410", [APP_FLOW.md](./APP_FLOW.md) §3.3) e o teste delas.

## Referências

- [APP_FLOW.md](./APP_FLOW.md) · [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [EVALUATION.md](./EVALUATION.md) · [AGENTS.md](./AGENTS.md)
- [docs/cockpit-v2-redesign/TESTING.md](./docs/cockpit-v2-redesign/TESTING.md) (plano da fase v2) · [docs/TRACKRECORD.md](./docs/TRACKRECORD.md) · [docs/PLANO-100.md](./docs/PLANO-100.md)
