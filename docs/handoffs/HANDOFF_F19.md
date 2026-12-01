# HANDOFF F19 — App desktop completo

> **Handoff parcial.** A fase não está fechada no [TRACKRECORD](../TRACKRECORD.md): 36 de 42 tarefas ✅,
> 1 ➖ (19.D4), 5 🟡: **19.A3**, **19.A4**, **19.B7**, **19.B8**, **19.D5**. Os 7 aceites da fase estão
> todos desmarcados.

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F19](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

✅ no TRACKRECORD, cada linha com auditoria em app real (Linux/Xvfb e, a partir do #70, Windows instalado):

- **Bloco A** (casca e gateway embutido): 19.A1, A2, A5, A6, A7 — [#59](https://github.com/vmcosta01/zylos-next/pull/59).
- **Bloco B** (integração nativa): 19.B1 a B6, B9, B10, B11 — [#67](https://github.com/vmcosta01/zylos-next/pull/67)
  (B4 também #70; B11 também #72).
- **Bloco C** (primeira execução): 19.C1, C2, C3 — #67 (C2 também #72).
- **Bloco D** (segurança): 19.D1 CSP, D2 capabilities, D3 token do processo — [#68](https://github.com/vmcosta01/zylos-next/pull/68).
- **Bloco E** (atualização e pacotes): 19.E1 a E4, E7 — #68; E5 — #59; E6 — #68 e #70; E8 Windows ARM64 —
  [#72](https://github.com/vmcosta01/zylos-next/pull/72).
- **Bloco F** (CI e E2E): 19.F1 — #59 e #70; F2 a F5 (E2E do app instalado, atualização 1.0.0 → 1.0.1, queda
  do gateway, medidas: instalador 25,2 MB, chat em 0,9 a 2,4 s, 162 a 164 MB de memória privada) —
  [#70](https://github.com/vmcosta01/zylos-next/pull/70).
- **Bloco G** (controle do computador): 19.G1 a G3 — [#75](https://github.com/vmcosta01/zylos-next/pull/75);
  E2E Windows x64 e arm64, Esc parou em 0,9 s.
- Decisões: Tauri v2 + cockpit Leptos ([ADR-046](../../DECISIONS.md)); controle do computador desligado por
  padrão ([ADR-048](../../DECISIONS.md)); 19.D4 ➖ ([ADR-045](../../DECISIONS.md)).
- Não há relatório de fase em `evals/audits/` para o F19.

## 2. Artefatos Gerados

- `apps/zylos-desktop/src-tauri/` (`gateway.rs`, `estado.rs`, `bandeja.rs`, `eventos.rs`, `notificacoes.rs`,
  `deep_link.rs`, `atalhos.rs`, `pastas.rs`, `segredos.rs`, `inicio.rs`, `importar.rs`, `atualizacao.rs`,
  `backup_gateway.rs`, `diagnostico.rs`, `logs.rs`, `mover.rs`, `menu_app.rs`, `tauri.conf.json`,
  `windows/hooks.nsh`)
- `apps/zylos-desktop/e2e/` (E2E do app instalado por WebDriver, em Rust)
- `apps/zylos-cockpit/src/nativo.rs`; `apps/zylos-cockpit/src/components/assistente_inicial.rs`,
  `pergunta_rapida.rs`, `anexos.rs`
- `apps/zylos-gateway/src/token_processo.rs`, rota `GET /api/v1/eventos/painel`
- `crates/zylos-ferramentas/src/computador.rs`
- `.github/workflows/desktop-e2e.yml`, `release.yml`, job `desktop` no `ci.yml`

## 3. Blockers Conhecidos

- **19.A3:** falta a rota `POST /sistema/encerrar` → depende do **F18.7**.
- **19.A4:** falta o arquivo escrito pelo serviço → depende do **F20**.
- **19.B7:** falta "pasta grande como coleção de documentos" (dependia do F22, já entregue no #62, mas com auditoria em CHANGES_REQUIRED) e conferir o soltar
  nativo no WebView2/WebKitGTK.
- **19.B8:** falta conferir o diálogo nativo de pasta no Windows.
- **19.D5:** macOS assinado e notarizado → depende da **conta Apple Developer** (não comprada).
- **19.E1 (✅, pendência do Victor):** salvar a chave privada do atualizador como segredo
  `TAURI_SIGNING_PRIVATE_KEY` e apagar o arquivo entregue.
- **Aceite "instalador assinado":** fora por decisão (ADR-045); o aceite fica aberto ou vira ➖ no TRACKRECORD.
- Flake conhecido: `nsis_tauri_utils` com "hash mismatch" no x64 (rodar de novo).

## 4. Próximo Passo Esperado

1. Fechar 19.B7 e 19.B8 com conferência no Windows (pode entrar no E2E).
2. Auditar os 7 aceites da fase contra o que o E2E do #70/#75 já cobre e marcar no TRACKRECORD os que
   tiverem evidência; o aceite 1 (Windows limpo com busca + Python WASM em streaming) depende também do
   aceite do F17.
3. 19.A3 e 19.A4 voltam quando F18 e F20 chegarem.
4. **Dupla auditoria:** rodar a auditoria adversarial `f19-audit.md` e, depois das correções, a isolada
   `f19-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- Os cenários do E2E do #70 (primeira vez, aprovação, bandeja, queda, atualização, desinstalar) já bastam para
  marcar os aceites 2 a 5 e 7? O TRACKRECORD não os marcou. [VERIFICAR]
- O aceite "instalador assinado" vira ➖ por causa do ADR-045? (decisão do Victor)
