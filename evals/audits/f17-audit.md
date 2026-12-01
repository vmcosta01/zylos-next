# Auditoria adversarial — F17 Executar código sem Docker

**Auditor:** agente-auditar (juiz ≠ gerador, contexto-zero) · **Data:** 2026-12-01 · **Base:** `master` em `69c6add` · **Máquina:** Windows 11, 12 núcleos, Docker Desktop desligado, distro WSL `zylos-sandbox` presente, rustc 1.99.1
**Veredito: CHANGES_REQUIRED**

> Auditoria #1 da auditoria dupla do AGENTS.md. O relatório v2 (`f17-audit-v2.md`) sai depois das correções.

## O que precisa ser verdade (tirado dos documentos)
- **PLANO-100 §F17:** tarefas 17.1 a 17.9. Os mesmos 12 casos rodam contra cada executor. No job `test-windows` sem Docker, o WASM roda Python e JS. Hash errado do runtime é recusado. Aceite: (1) num Windows sem Docker, "calcule a média destes números com Python" funciona de ponta a ponta **no desktop**; (2) `zylos-cli doutor` explica o que falta para cada executor.
- **TRACKRECORD regras 2, 4 e 5:** cada tarefa precisa de build, testes e execução real. A fase só fecha com todas as tarefas ✅ e todos os itens de aceite marcados. Pronto também significa: funciona nos 3 modos, funciona no Windows, CI verde, sem `#[ignore]` novo.
- **AGENTS.md:** sem `unwrap`/`expect` em código de produção. A fase só fecha com `f17-audit.md` e `f17-audit-v2.md` APPROVED e um HANDOFF que cite os dois.

## O que conferi, com comando e saída

| # | Conferência | Comando | Saída observada |
|---|---|---|---|
| 1 | CI do HEAD | `gh run view 46622477999` | headSha `69c6add…`, 23/23 jobs `success`. Inclui "Executores de código (Windows, sem Docker)" [observado] |
| 2 | Log do job Windows sem Docker | `gh run view --job … --log` | `docker/podman/wsl: indisponível, pulado`; `wasm: 12 casos ok`; `media_com_python_sem_docker ... ok`; `doutor`: escada `docker → podman → wasm` [observado] |
| 3 | Executores **neste Windows sem Docker** | `cargo test -p zylos-sandbox --test executores --lib -- --nocapture` | lib 82 passed; `wasm: 12 casos ok`; **`wsl: 12 casos ok`**; 2 passed em 57,5 s; EXIT=0 [observado] |
| 4 | Hash dos runtimes baixados na hora | `sha256sum rt/*.wasm` | `e5dc5a39…a763` (python-3.12.0.wasm, 26.267.204 B) e `7612b78d…6a7c` (qjs 0.10.1). Batem com as constantes em `executor_wasm.rs:54,63` [observado] |
| 5 | Ferramentas `codigo.*` | `cargo test -p zylos-ferramentas --features codigo --lib "codigo::"` | 5 passed (`media_com_python_sem_docker`, `executar_wasm_funcao_e_programa`, `diagnostico_lista_todos_e_explica`, `escada_do_ambiente`, `ferramentas_registradas_e_efeitos`) [observado] |
| 6 | Aceite 2 (`doutor`) | `cargo run -q -p zylos-cli -- doutor` | docker `[--]` com motivo e "como ligar"; podman `[--]` "não está no PATH" com "como ligar"; wsl `[ok] (fora da escada)`, pede aprovação; wasm `[ok]`; bash: nenhum, com instrução para resolver [observado] |
| 7 | 17.8, rota do diagnóstico | gateway real com `ZYLOS_CODIGO_EXECUTORES=wasm`, `GET /api/v1/sistema/executores` | `{"escada":["wasm"],"escolhido_por_linguagem":{"bash":null,"javascript":"wasm","python":"wasm"}, …}` com `detalhe` e `como_resolver` em cada executor [observado] |
| 8 | Mordida M1: recusa por hash | cópia, `executor_wasm.rs:252` `if obtido == sha` → `if true`; sha `db35a0fc…` → `8aedbfe0…` | `hash_errado_e_recusado ... FAILED`. A suíte morde [observado] |
| 9 | Mordida M2: limite de memória | cópia, `.memory_size(memoria_bytes)` → `usize::MAX`; sha → `443a6ee7…` | caso 6 falhou: `codigo_saida: 0, saida: "alocou"`. A suíte morde [observado] |
| 10 | Restauração depois das mutações | `sha256sum` | cópia e repositório voltaram a `db35a0fc…` [observado] |

## Achados

### Críticos
- **C1. O aceite 1 ("no desktop") não tem prova.** O E2E do desktop (`apps/zylos-desktop/e2e/src/*`) não exercita `codigo.executar`: `grep -i "executar|python|wasm"` não achou nada. A "média com Python" de ponta a ponta pelo gateway com bot e provedor falso aparece no TRACKRECORD só como execução avulsa. Não existe teste persistente gateway → agente → `codigo.executar` → `executor: wasm`: o `media_com_python_sem_docker` chama a ferramenta direto. O TRACKRECORD admite "Falta no desktop" e mantém a fase em 🔵. **A fase não fecha** até o critério ser medido no desktop, num Windows sem Docker.
- **C2. Faltam os artefatos da auditoria dupla.** Não havia `f17-audit*.md` em `evals/audits/` nem HANDOFF da F17 em `docs/handoffs/`. Este relatório é o #1; falta o v2 depois das correções.

### Avisos
- **A1. `expect()` em código de produção**, contra a regra do AGENTS.md: `crates/zylos-sandbox/src/executor_wasm.rs:102` (`Engine::new(&c).expect(...)`) e `:110` (`spawn(...).expect("thread do relógio do wasm")`), dentro de `motor()`, fora de `#[cfg(test)]`. Se a thread não for criada, o processo entra em pânico em vez de devolver `ErroExecucao`.
- **A2. "12 casos ok" no WASM são 11.** O caso 12 (Bash) só roda `if suporta(&e, Linguagem::Bash)`, e o WASM não suporta Bash. Mesmo assim `executores.rs` imprime "12 casos ok". O TRACKRECORD (17.3: "**12 casos ok no WASM**") repete a contagem inflada.
- **A3. Podman e Docker sem reprodução independente.** A evidência de 17.2 ("12 casos no Docker e 12 no Podman") é do ambiente do gerador. Aqui não havia daemon. No CI do HEAD, o job Windows pula os dois e não verifiquei se o job Linux "Test Docker" roda `tests/executores.rs` com Docker.

### Notas
- **N1.** O cache `.cwasm` é carregado com `unsafe { Module::deserialize_file }` (`executor_wasm.rs:137`) sem conferir integridade. O SAFETY confia que o arquivo foi gravado pelo próprio motor. A fronteira de confiança é o usuário dono de `~/.zylos/runtimes`. Hoje é aceitável, mas vale registrar como risco.
- **N2.** Diferenças em relação ao plano, ambas registradas no log de 2026-11-29: a configuração é a variável `ZYLOS_CODIGO_EXECUTORES` e não `[codigo] executores` em TOML; o WSL saiu da escada padrão e virou `codigo.executar_wsl` com aprovação.
- **N3.** O hook de guarda bloqueou um `curl --data-binary @arquivo` para o localhost. Refeito com `fetch` do Node. Não afeta o produto.

## O que não pude conferir aqui, e por quê
- **Aceite 1 no desktop:** exige o app Tauri instalado, um provedor de modelo e uma interação no chat. Nenhum E2E do repositório faz isso, e o auditor não podia escrever um sem alterar o repositório.
- **Docker e Podman:** Docker Desktop desligado e `podman` fora do PATH nesta máquina.
- **Os "3 modos" da regra 5** (local sem login, com `ZYLOS_AUTH_SECRET`, multi-tenant) para `codigo.executar`: não rodados.
- **Isolamento 6/6 do WSL** (sem `/mnt/c`, interop bloqueado, sem rede): a auditoria manual não foi refeita. Só os 12 casos do WSL passaram aqui. Os casos 4 (rede) e 7 (gravar fora de `/work`) cobrem parte disso.

## Para chegar a APPROVED
1. Medir o aceite 1 no desktop num Windows sem Docker, de preferência como caso do E2E do desktop com provedor falso que chame `codigo.executar`.
2. Trocar os dois `expect` de `motor()` por erro propagado.
3. Corrigir a contagem "12 casos" no WASM, no teste e no TRACKRECORD.
4. Gerar o `f17-audit-v2.md` e atualizar o HANDOFF.
