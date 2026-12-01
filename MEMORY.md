# Memory — Zylos-Next v6.0

## Estado Atual (2026-12-01)
- **Plano em vigor:** [docs/PLANO-100.md](docs/PLANO-100.md) (fases F13 a F28; o TRACKRECORD tem 199 linhas de tarefa, com a 22.9 nova). Andamento, evidência e auditoria de cada tarefa: [docs/TRACKRECORD.md](docs/TRACKRECORD.md) (fonte única). Quadro: [TASKS.md](TASKS.md). Base: v1.0.0 (tag `v1.0.0`; plano anterior [docs/PLANO.md](docs/PLANO.md), F0 a F12).
- **Nenhuma fase do plano 100% está concluída pelo AGENTS.md** (exige `fN-audit.md` e `fN-audit-v2.md` APPROVED em `evals/audits/`).
- **F22:** 8 de 9 tarefas ✅ (22.9 ⬜, modelo local rápido em CPU sem AVX-512, achado no #80) e os 2 aceites marcados no TRACKRECORD ([#62](https://github.com/vmcosta01/zylos-next/pull/62); 88,0% no top 5), mas a auditoria #1 ([evals/audits/f22-audit.md](evals/audits/f22-audit.md)) deu CHANGES_REQUIRED e falta a v2. Avisos abertos: 22.8 sem vigia de pasta, fatiamento em caracteres e não em tokens, licença não comercial do jina-v2 (mantido por decisão do Victor em 2026-12-01; trocar antes de uso comercial).
- **F17:** as 9 tarefas estão ✅, mas falta o aceite no desktop, e a auditoria #1 ([evals/audits/f17-audit.md](evals/audits/f17-audit.md)) deu CHANGES_REQUIRED: C1 aceite sem prova, A1 `expect()` em `executor_wasm.rs`, A2 "12 casos" no WASM que são 11.
- **Fases com entrega mas ainda abertas:** F13 (10 de 11 ✅ desde o merge do #80: 13.7 fechou com o run 46595741008 e os 10 modelos da GhostCLI verdes, em 11 jobs porque o glm-5.3-flash roda em 2 modos; falta 13.11, e o aceite do noturno segue desmarcado), F14 (9 de 10; 14.8 espera a conferência visual), F15 (8 de 9; falta 15.8 e 2 aceites), F19 (36 de 42; 5 🟡, 19.D4 ➖), F28 (28A 6 de 6; 28B 0 de 4). Handoffs parciais em [docs/handoffs/](docs/handoffs/) (`HANDOFF_F13.md` a `HANDOFF_F28.md`).
- **F16:** 16.1 a 16.9 e os 3 aceites ✅ no TRACKRECORD, mergeado no `master` pelo [#80](https://github.com/vmcosta01/zylos-next/pull/80) (`82a7f56`). Não está concluída pelo AGENTS.md até `f16-audit.md` e `f16-audit-v2.md` saírem APPROVED. Ver [HANDOFF_F16](docs/handoffs/HANDOFF_F16.md).
- **Não iniciadas:** F18, F20, F21, F23, F24, F25, F26, F27.
- **Regras em vigor:** tudo em Rust ([ADR-044](DECISIONS.md)); ✅ só com auditoria por execução real (regra 2 do TRACKRECORD); as 13 decisões da seção 9 do plano aplicadas pela recomendação (ADR-045 a ADR-057).
- **Atenção:** o "Resumo por fase" do TRACKRECORD está atrás das linhas de tarefa (depois do merge do #80: tabela com total 62, cabeçalho com 56 de 198; as linhas somam 95 ✅ de 199; e o resumo marca a F16 ✅, quando deveria ficar 🔵 até a dupla auditoria). [`docs/estado.md`](docs/estado.md) e a tabela do `README.md` ainda descrevem F14, F17 e F22 como não feitos e dizem que "execuções não são isoladas por tenant" (`README.md:22`, `docs/estado.md:15`). Confira nas linhas de tarefa, não nos resumos.
- **Histórico:** relatórios, handoffs e auditorias das fases antigas estão em `docs/historico/`. Os relatórios de engenharia reversa de concorrentes comparavam com o CÓRTEX, não com o zylos-next: use só a descrição de cada concorrente.

## Decisões Tomadas
| Data | Decisão | Racional | ADR |
|------|---------|----------|-----|
| 2026-10-30 | Rust como linguagem única | <30MB RAM por agente, memory safety, performance 5x vs Python | ADR-001 |
| 2026-10-30 | SQLite WAL como storage | ACID + zero-config + portabilidade; suficiente para 50 agentes | ADR-002 |
| 2026-10-30 | WASM (wasmtime) para sandbox | Isolamento forte obrigatório para tools de terceiros | ADR-003 |
| 2026-10-30 | Leptos para cockpit web | Sinais reativos, mesma linguagem do backend. O cockpit é compilado só com `csr` (`apps/zylos-cockpit/Cargo.toml`); `ssr`/`hydrate` são opcionais e não usados, e o SSR ficou fora do plano 100% (seção 8) | ADR-004 |
| 2026-10-30 | petgraph + SQLite para Context Graph | Grafo persistente com queries <1ms p95 | ADR-005 |
| 2026-10-30 | Tokio JoinSet + CancellationToken | Lifecycle graceful sem leaks | ADR-006 |
| 2026-10-30 | Axum + Tower para API Gateway | Type-safe routing + middleware composável | ADR-007 |
| 2026-11-17 | SQLite + rollup horário para analytics | Load < 2 s com 1M+ eventos, sem serviço externo | ADR-013 |
| 2026-11-29 | `zylos-approval` como aprovação canônica | Uma fonte de verdade para pausar e retomar execuções | ADR-014 |
| 2026-11-29 | Tudo em Rust (exceções: código convidado, cola do WASM, scripts de concorrentes) | Regra do Victor | ADR-044 |
| 2026-11-29 | Sem compra de assinatura; aviso do SmartScreen aceito | Uso só pessoal por enquanto | ADR-045 |
| 2026-11-29 | As 12 outras decisões da seção 9 do plano (desktop Tauri + Leptos, daemon, controle do computador, SOAR, multi-réplica, embedding, identificador, F25, assinatura como cérebro, aprovação no MCP, ACP primeiro, `http://` na rede interna) | Recomendação do plano, aplicada a pedido do Victor | ADR-046 a ADR-057 |
| 2026-11-30 | e5-large + reordenador jina-v2 como padrão do F22 | 88% no top 5 (e5-small 72%) | ADR-058 |
| 2026-11-30 | Noturno pela GhostCLI num runner no PC do Victor | Contas diretas sem crédito; chave presa a IPs | ADR-059 |
| 2026-11-29 | WSL fora da escada padrão de executores | Isolamento mais fraco | ADR-060 |
| 2026-11-30 | ACP completo nos dois sentidos no F27 | Pedido do Victor | ADR-061 |
| 2026-11-30 | Detector de injeção no `zylos-egress` | `zylos-agent-shield` sem detector e com `sqlx` | ADR-062 |

Detalhes, alternativas e consequências em [DECISIONS.md](DECISIONS.md).

## Convenções de Processo
### Dupla Auditoria Obrigatória ao Final de Cada Fase
- **Regra:** Nenhuma fase é concluída sem DUAS auditorias sequenciais por `code-reviewer` (juiz ≠ gerador)
- **Auditoria #1 (Adversarial Completa):** Valida conformidade com manifesto, compilação, testes, handoffs → gera `evals/audits/faseN-audit.md`
- **Auditoria #2 (Isolada Pós-Correção):** Verifica que TODAS as correções da #1 foram aplicadas → gera `evals/audits/faseN-audit-v2.md`
- **Gate:** Próxima fase só inicia após ambos os relatórios APPROVED
- **Registrado em:** AGENTS.md (seção "Auditoria Dupla Obrigatória"), Master Plan v3.0 (critérios de saída de todas as 8 fases), MEMORY.md (esta seção)

## Lições Aprendidas
### F13 a F28 (registradas no log do [TRACKRECORD](docs/TRACKRECORD.md))
- **Segredo com BOM:** segredos postos pelo PowerShell chegavam com BOM e a OpenAI recusava com 401. A leitura da chave e o noturno passaram a tirar BOM e CR/LF.
- **`bash` no runner Windows do PC:** resolve para o lançador do WSL (`System32\bash.exe`). Chamar o Git Bash pelo nome curto `C:\PROGRA~1\Git\bin\bash.exe`, porque o `shell:` do runner corta caminho com espaço mesmo entre aspas.
- **`runner.temp` não vale no `env` do job:** o GitHub recusa o workflow. Usar `RUNNER_TEMP` dentro do passo.
- **Docker no runner Windows roda contêineres Windows:** imagens Linux não baixam. Os testes conferem se o Docker roda contêineres Linux e, se não, pulam com mensagem.
- **Docker Hub anônimo responde 429** com vários pulls ao mesmo tempo: baixar antes, com espelho.
- **Caminho do Windows sem canonizar** (nome curto `RUNNER~1`) fazia o `documentos.importar` recusar tudo; origin local com `\` quebrava o `github.abrir_pr`.
- **`wsl.exe` devolve 9, não 137,** quando o processo morre por SIGKILL; contar os dois como morto.
- **Atualizador do Tauri no Windows** sai com `std::process::exit` sem passar pelo `RunEvent::Exit`: o gateway embutido ficava rodando e o instalador não trocava o binário. O seletor de idioma do NSIS também travava a atualização automática.
- **Memória no Windows:** a soma do working set conta mais de uma vez as páginas divididas da WebView2; medir a memória privada.
- **Executável de teste no MSVC sem o manifesto do Common Controls** morre com `STATUS_ENTRYPOINT_NOT_FOUND`; o `build.rs` embute o manifesto.
- **Cofre lido dentro do runtime async** travava o botão de diagnóstico.
- **`encode_batch` do tokenizers usa rayon por dentro:** chamado de vários fios ao mesmo tempo, piorava o tempo; o reordenador tokeniza par a par.
- **Sondagem de ferramentas** que só aceitava a chamada da `eco` mandava provedores com tool calling para o modo texto; qualquer chamada nativa prova o suporte.
- **Os testes acham bugs reais:** o caos achou 3 (pasta `sqlite:data`, MCP depois da restauração, ferramenta fora do registro repetida); o E2E do desktop achou 2 no atualizador; o teste de ícones achou 5 em branco.

### Fase 1 (BOT_SYSTEM)
- **Lifetime em closures async:** Referências `&str` não podem ser movidas para `async move` blocks dentro de `JoinSet::spawn`. Solução: converter para `String` antes do move (`name.to_string()`).
- **tokio-util é crate separado:** `CancellationToken` vive em `tokio_util::sync`, não em `tokio`. Requer dependência explícita `tokio-util = { version = "0.7", features = ["rt"] }`.
- **DashMap entry API:** `entry().or_insert_with()` retorna `RefMut` que precisa ser declarado como `mut` para modificar campos internos.
- **Broadcast channel sem subscribers:** `broadcast::send()` retorna `Ok(0)` quando não há receivers ativos, não erro. Dead letter queue captura esse caso.
- **petgraph toposort:** Retorna `Err(Cycle)` se grafo tiver ciclos; sempre verificar antes de executar DAG.
- **serde_json como dependência explícita:** Mesmo com `serde` no workspace, `serde_json` precisa ser adicionado separadamente ao Cargo.toml do crate.

### Fase 0 (Fundação)
- **rusqlite não tem feature `wal`:** WAL é modo ativado via pragma SQL, não feature do crate. Removido do Cargo.toml.
- **Conflito de toolchain Rust no Windows:** `rustup component add clippy` falha se binários residuais existirem. Solução: `rustup toolchain uninstall stable && rustup toolchain install stable`.
- **Strings triple-quoted longas no kernel Python:** Causam SyntaxError. Dividir documentos grandes em múltiplas chamadas de `write_file`.
- **PowerShell curl é alias para Invoke-WebRequest:** Não suporta `-L`. Usar Python urllib ou curl.exe explícito.

## Abordagens que Falharam
| Abordagem | Por que falhou | Alternativa adotada |
|-----------|---------------|-------------------|
| Reativar ~12 perfis Rust antigos | Profiles deletados do disco; recriar causaria crash do bot-forge | 16 skills Rust substituem perfis |
| Usar better-sqlite3 | Node.js apenas, incompatível com arquitetura Rust | sqlx / rusqlite |
| OMH plugin para orquestração | `omh_agent_board_core_unavailable`; pacote Python não instalado | Crew plugin como alternativa |
| Feature `wal` no rusqlite | Feature não existe no crate | Pragma WAL via SQL |
| e5-small sozinho no F22 | 72% no top 5, abaixo dos 85% | e5-large + reordenador jina-v2 (ADR-058) |
| Reordenadores mmarco-mMiniLMv2 e bge-reranker-v2-m3, e o e5-base, no tract | Travaram, mais de 2 h sem resultado | jina-v2 |
| Avaliação de 200 perguntas no runner `windows-latest` | Passou de 2 h | Windows roda só os testes do modelo; a avaliação fica no Linux |
| OpenAI e Anthropic diretos no noturno | Contas sem crédito (429 e 400) | GhostCLI (ADR-059) |
| GhostCLI em runner hospedado do GitHub | Chave presa a IPs autorizados (403) | Runner no PC do Victor (ADR-059) |
| Reaproveitar o `zylos-agent-shield` para detectar injeção | Não tem detector e puxa `sqlx` | Detector no `zylos-egress` (ADR-062) |
| `msedgedriver` achar a WebView2 sozinho ou com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` | Não achava | Porta de depuração com `ZYLOS_DESKTOP_PORTA_DEPURACAO` |
| `is_focused` para reabrir a pergunta rápida | O GTK guarda o foco velho | `is_visible` |

## Comandos Úteis
```bash
# Build workspace
cd /c/Users/Paulo/zylos-next && cargo build --workspace

# Check sem compilar
cargo check --workspace --all-targets

# Lint
cargo clippy --workspace --all-targets -- -D warnings

# Format check
cargo fmt --all -- --check

# Testes
cargo test --workspace --all-features

# Coverage
cargo llvm-cov --workspace --lcov --output-path lcov.info

# Security audit
cargo audit

# Benchmark
cargo bench --workspace

# Toolchain info
rustc --version && cargo --version && wasm-pack --version && wasmtime --version
```

## Issues Conhecidos
- [ ] **Resumo atrasado no TRACKRECORD:** depois do merge do #80, a tabela do resumo diz total 62 e o cabeçalho diz 56 de 198, mas as linhas de tarefa somam 95 ✅ de 199. O resumo marca a F16 ✅, e ela deve voltar a 🔵 até `f16-audit.md` e `f16-audit-v2.md` saírem APPROVED. Não há log de #77, #79 e #80.
- [ ] **[`docs/estado.md`](docs/estado.md) e a tabela do README desatualizados:** ainda dizem que governança (F14), execução sem Docker (F17) e RAG semântico (F22) não estão feitos, e que "execuções não são isoladas por tenant" (`README.md:22`, `docs/estado.md:15`), o que deixou de valer com o #80.
- [ ] **Achados da auditoria F17** ([f17-audit.md](evals/audits/f17-audit.md), CHANGES_REQUIRED): C1 aceite no desktop sem prova; A1 `expect()` em produção em `crates/zylos-sandbox/src/executor_wasm.rs`; A2 "12 casos ok" no WASM que são 11; A3 Docker e Podman sem reprodução independente.
- [ ] **Achados da auditoria F22** ([f22-audit.md](evals/audits/f22-audit.md), CHANGES_REQUIRED): A1 22.8 sem vigia de pasta; A2 fatiamento em caracteres e não em tokens, sem desvio registrado; A3 ajuste feito no próprio conjunto do aceite; A4 licença não comercial do jina-v2 (decidida em 2026-12-01: mantém para uso pessoal).
- [ ] **`zylos-cli aprovacoes` não existe**, mas o aceite do F15 o cita.
- [ ] 10 testes de `screen_share` falham no Windows por usarem `Command::new("echo")` (log do TRACKRECORD, 2026-11-29).

Antigos (Fase 0):
- [x] Benchmarks de performance executados para ContextGraph (add_node 189µs, get_node 1.55µs, query_scope 73µs, neighbors 39µs) — VectorStore search (56ms/10k) e Rerank (10.3ms/1k) completos ✅
- [ ] Task 0.1.5 (Contrato de comunicação A2A/MCP) adiada para Fase 5 (LIVE_COMMUNICATION)

## Próximo Passo Imediato
Seguir a ordem do PLANO-100 (seção 0) a partir do [TASKS.md](TASKS.md): dupla auditoria da F16 (mergeada no #80; ver [HANDOFF_F16](docs/handoffs/HANDOFF_F16.md)); fechar o F15 (15.8 e os 2 aceites); depois F27A e F18. Em paralelo: F28B (começar antes de a F14 fechar é decisão do Victor), 13.11 e os itens 🟡 do F19. Ponto de partida: [docs/handoffs/HANDOFF_F15.md](docs/handoffs/HANDOFF_F15.md).

## Referências
- [Manifesto Conceitos-Desenvolvimento-IA](file:///C:/Users/Paulo/.claude/CONCEITOS-DESENVOLVIMENTO-IA.md)
- [Plano em vigor: PLANO-100](docs/PLANO-100.md) e [TRACKRECORD](docs/TRACKRECORD.md)
- [Plano de implementação antigo](docs/IMPLEMENTATION_PLAN.md)
- [DECISIONS.md](./DECISIONS.md) para ADRs completos