Atualizado em 2026-12-01 · base 69c6add; F16 e 13.7 atualizados em 82a7f56

# TESTING — Zylos-Next

Conceito #6 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md): o teste nasce antes do código ou junto com ele.
Caminho feliz verde **não basta**. Toda correção passa pela mordida: reverta o conserto, a suíte tem de ficar
vermelha na asserção certa, e o conserto volta.

Este arquivo diz o que **existe e roda hoje** (código e `.github/workflows/`). O de 2026-11-05 descrevia uma árvore
`tests/{unit,integration,e2e,fixtures,benchmarks}` com `bot_system.rs`, `docker-compose.test.yml`, `proptest`, `loom` e
matriz RBAC com cobertura ≥ 95%, e nada disso existe. Hoje não há nenhum uso de `proptest!` nem de `loom::` no
workspace. O checklist do cockpit v2 está em
[docs/cockpit-v2-redesign/TESTING.md](./docs/cockpit-v2-redesign/TESTING.md) (T1 a T8, de 2026-11-18). Ele é o plano
daquela fase: onde ele e este arquivo divergem, vale este, que foi conferido no código.

---

## 1. Os 8 tipos (status real)

Status: ✅ coberto por teste ou job citado · 🟡 parcial · ❌ **lacuna**.

| Tipo | Status | O que cobre hoje (teste ou job) | Lacuna |
|---|---|---|---|
| **Happy path** | ✅ | Job `examples` (os 8 exemplos de `examples/` rodam e conferem o próprio resultado, F13.4). Jornadas E2E do gateway em `tests/zylos-e2e/src/jornadas.rs`: 11 jornadas, nº de passos de ferramenta = nº de evidências (TRACKRECORD 14.5). E2E do **app instalado** no Windows x64 e ARM64 (`apps/zylos-desktop/e2e`, `desktop-e2e.yml`), com os cenários de `e2e/src/main.rs`: instalar, primeira vez, queda do gateway, notificações de falha e conclusão, mover dados (ida e volta), controle do computador, atualização e desinstalar. RAG com modelo real: `rag-modelo` (Linux) e `rag-windows` | Nenhuma jornada do **cockpit no navegador** (F23.4 planejado) |
| **Validação** | 🟡 | Gateway: `criar_rejeita_categoria_invalida_e_resumo_vazio`, `resolve_approval_refuse_and_invalid_decision` (`apps/zylos-gateway/src/approvals_api.rs`). Desktop: `deep_link.rs::recusa_o_que_nao_e_rota_simples` (17 links ruins); atalho inválido recusado ao salvar (19.B6). Cockpit: `tabs.rs::shortcut_tests`, `assistente_inicial::pode_avancar` | Formulários do cockpit sem validação inline nem teste (ver [APP_FLOW.md](./APP_FLOW.md), coluna Validation) |
| **Erro** | ✅ | Job `caos` (`apps/zylos-gateway/tests/caos.rs`: binário real, `kill -9` em 5 pontos, 10 repetições, F13.8). Teste de queda no E2E desktop: mata o gateway no meio da execução e outro sobe (19.F4). `test-docker` com a prova de que falha sem Docker (`DOCKER_HOST` inválido, F13.3). Cockpit: `ui_error.rs` (2 testes), transições de `nativo.rs` (tela de erro de partida) | Estados de erro de cada aba do cockpit não são exercitados no navegador |
| **Permissões** | 🟡 | `apps/zylos-gateway/src/api_auth.rs`: `sem_token_recusa_e_health_passa`, `token_revogado_recusa`, `aprovacao_exige_admin_e_sobrescreve_autoria`, `classifica_rotas_admin`, `assumir_e_liberar_controle_sao_de_admin_e_o_dono_vem_do_token`. `token_processo.rs::sem_o_token_so_a_saude_responde` (19.D3). Desktop: `tests/capabilities.rs::cada_janela_so_alcanca_o_que_a_capability_lista` (19.D2). Regras do controle do computador: 7 testes em `src-tauri/src/computador/regras.rs` (19.G3). Egress: detector e injeção em `crates/zylos-egress` (14.3, 14.7) | **Isolamento por tenant** é o F16 ⬜ (16.1 a 16.9). Não há teste de papel `viewer`, de acesso entre tenants nem de rate limit por papel |
| **Responsividade** | ❌ | Nenhum teste automático. Conferência manual em 375px registrada na [DESIGN_SYSTEM_v2.1 §11](./docs/cockpit-v2-redesign/DESIGN_SYSTEM_v2.1.md) (2026-11-19) | **lacuna**: entra no teste de navegador por aba (F23.4, planejado) |
| **Acessibilidade** | ✅ | Job "Cockpit no navegador": axe-core em cada aba e jornada, WCAG 2.0/2.1 A e AA e 2.2 AA (botão e link sem nome, contraste, alvo de toque menor que 24 px; F23.6 e F61.12); cada captura ganha a versão com protanopia, deuteranopia e tritanopia em `daltonismo/` no artefato. `daltonismo.rs::cores_de_estado_se_distinguem_com_daltonismo` exige que `--ok` e `--err` continuem distintos nas três simulações, nos dois temas | A simulação de daltonismo é para olhar; só as cores de estado têm conferência automática |
| **Regressão** | ✅ | `Test Suite` (`cargo test --workspace --all-features`, Linux) e `Test Suite (Windows)` (7 crates, `--no-fail-fast`, F13.1). `examples/tests/regras.rs::sem_simulacao_escondida` (F13.5) e `examples/tests/estado.rs::readme_e_estado_md_batem_com_o_toml` (F13.6). `crates/zylos-approval/tests/arquitetura.rs::so_existe_um_approval_request` (F15). Teste de atualização 1.0.0 → 1.0.1 mantendo os dados (19.F3). `clippy -D warnings`, `rustfmt`, `cargo deny`, MSRV 1.82 | O job `E2E Tests (Chrome Headless)` do cockpit só confere o ambiente WASM e a serialização (`uuid`, `js_sys::Date`, `RwSignal`, `gloo_net`); não abre telas |
| **Performance** | 🟡 | `WASM Size Check`: cada `_bg.wasm` < 5 MB gzip e o principal < 1 MB gzip (`ci.yml`). E2E desktop mede instalador < 40 MB, chat utilizável < 3 s e memória privada parada < 250 MB (19.F5). `crates/zylos-rag/tests/avaliacao.rs` falha abaixo de 85% no top 5 (F22.6) | Os benches Criterion (`crates/{zylos-live-comm,zylos-memory-system,zylos-sandbox,zylos-verification}/benches`) **não rodam no CI** e os de sandbox e verification são placeholders ([docs/BENCHMARKS.md](./docs/BENCHMARKS.md)). O tempo até interativo do cockpit (F23.7) não está no CI |

## 2. Jobs de CI (`.github/workflows/ci.yml`, em todo push e PR)

| Job | Comando | Para quê |
|---|---|---|
| `check` | `cargo check --workspace --all-targets --exclude zylos-desktop-app` | Compila |
| `fmt` · `clippy` | `cargo fmt --all -- --check` · `cargo clippy … -- -D warnings` | Estilo e lint |
| `test` | `cargo test --workspace --all-features --exclude zylos-desktop-app` | Suíte inteira no Linux (inclui os testes puros do cockpit) |
| `test-windows` | `cargo test --no-fail-fast -p zylos-pensar -p zylos-agente -p zylos-ferramentas -p zylos-sandbox -p zylos-gateway -p zylos-cli -p zylos-daemon -p zylos-ponte -p zylos-bancos-locais` | Windows (F13.1) |
| `test-docker` | `ZYLOS_EXIGIR_DOCKER=1 cargo test -p zylos-sandbox --lib docker_sandbox` e `-p zylos-ferramentas --all-features --lib codigo`, e a prova de falha sem Docker | Docker de verdade (F13.3) |
| `caos` | `cargo test -p zylos-gateway --test caos` | `kill -9` (F13.8) |
| `examples` | Roda `examples/0*.rs` | Caminho feliz (F13.4) |
| `rag-modelo` · `rag-windows` | Baixa o modelo; `cargo test --release -p zylos-rag …` | Memória semântica com modelo real (F22) |
| `executores-windows` | `cargo test -p zylos-sandbox --test executores`, `codigo::` e `zylos-cli doutor` | Código sem Docker no Windows (F17) |
| `desktop` (ubuntu e windows) | `cargo clippy` e `cargo test -p zylos-desktop-app --features teste` | App desktop (19.F1) |
| `wasm-build` · `wasm-size-check` | `trunk build --release`; confere `extras.js` e `extras_bg.wasm` e os limites de tamanho | Cockpit |
| `e2e-tests` | `wasm-pack test --headless --chrome` em `apps/zylos-cockpit/tests/*.rs` | Ambiente WASM (ver Regressão) |
| `security-audit` | `cargo deny check licenses advisories bans sources` | Dependências (F13.9) |
| `coverage` | `cargo llvm-cov` → Codecov (`fail_ci_if_error: false`) | Informativo: **não há limite mínimo de cobertura** |
| `docs` · `msrv` · `build-release` · `docker` | `cargo doc`, check com Rust 1.82, build release, imagem Docker | |

Outros workflows: `desktop-e2e.yml` (app instalado, Windows x64 e ARM64, F19.F2 e 19.E8), `noturno.yml` (madrugada, BRT,
`cron "0 6 * * *"`, runner próprio `zylos-noturno` no Windows, exemplos com modelos reais, F13.7 ✅), `release.yml`,
`deploy-preview.yml`, `deploy-prod.yml`, `integrations-sandbox.yml`.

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

1. Teste de navegador por aba do cockpit: abre, sem erro no console, sem 4xx/5xx e com captura (F23.4, planejado).
2. Acessibilidade (axe-core) e responsividade no mesmo teste (F23.6).
3. Isolamento por tenant e matriz de papéis (F16).
4. Job de benchmark Criterion com baseline e bloqueio por regressão ([EVALUATION.md](./EVALUATION.md) §4).
5. Mensagens de 409 e 410 nas aprovações (hoje só "HTTP 409/410", [APP_FLOW.md](./APP_FLOW.md) §3.3) e o teste delas.

## Referências

- [APP_FLOW.md](./APP_FLOW.md) · [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [EVALUATION.md](./EVALUATION.md) · [AGENTS.md](./AGENTS.md)
- [docs/cockpit-v2-redesign/TESTING.md](./docs/cockpit-v2-redesign/TESTING.md) (plano da fase v2) · [docs/TRACKRECORD.md](./docs/TRACKRECORD.md) · [docs/PLANO-100.md](./docs/PLANO-100.md)
