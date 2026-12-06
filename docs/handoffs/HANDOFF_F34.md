# HANDOFF F34 — 34.1 e 34.2 (P0)

> **Status:** 34.1 ✅ e 34.2 🟡 no [#109](https://github.com/vmcosta01/zylos-next/pull/109) (mesclado). 34.2
> fecha com as falhas reais do Victor promovidas a caso (rodada no PR #129). Os outros 23 itens da F34 seguem
> em outros PRs.

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F34](../PLANO-100.md) · **Especificação:**
`docs/reverse-engineering/rodada-urgentes-2026-12-02.md` (seções 3 e 5) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)

## 1. Contexto Aprovado

- **34.1:** classificador determinístico de risco de comando por raio de explosão (`RaioDeExplosao`: Seguro,
  Baixo, Confirmar, Catastrófico), porte do `jcode-command-risk` (MIT, `LICENSE-jcode`). Roda na governança do
  agente antes do egress, no `codigo.executar` (também WSL) e nos runbooks do SOAR. Catastrófico é negado por
  caminho; Confirmar vira pedido de aprovação. Cobre Windows, WSL, PowerShell (`-EncodedCommand`), Python e Node.
- **34.2:** rastro com falha vira caso de regressão hermético (`crates/zylos-regressao`): replay do laço de
  verdade sem rede nem chave, contrato estrutural, `promover` exige fail-to-pass, `portao agrupar` junta falhas
  parecidas. `zylos-cli portao` roda no CI sem chave (`timeout 60`), com resumo no Actions e aviso opcional em
  `ZYLOS_PORTAO_WEBHOOK`.

## 2. Artefatos Gerados

`crates/zylos-risco-comando/` (banco de 233 comandos, 0 catastróficos liberados), `crates/zylos-regressao/`,
`apps/zylos-cli/src/portao.rs`, `regressao/casos/` (10 casos; os 5 do 34.1 provados fail-to-pass), job do
portão no CI.

## 3. Pendências

- **Auditoria de 2026-12-03** (Fable 5.2 pela GhostCLI; o código tinha sido escrito e conferido pelo mesmo
  modelo). Uma sonda com 48 comandos achou brechas que saíam Seguro ou Baixo: `cd / && rm -rf *`;
  `busybox rm -rf /` e `toybox`; `mv / x`; `rsync --delete ... /`; programa calculado (`x=rm; $x -rf /`);
  código inline (`python3 -c`, `python3 -Bc`, `node -e`; `perl -e`, `ruby -e` e `php -r` viram Confirmar); e no
  Python `__import__("shutil")`, `getattr(os, "system")`, `import shutil as s` e `from shutil import rmtree`.
  Todas corrigidas (campo novo `ContextoRisco::pasta_atual` para o `cd`) e cobertas por
  `crates/zylos-risco-comando/tests/brechas_auditoria.rs`, que também confere que comandos comuns continuam
  livres. Revisão da correção: Opus 5.5 (aprovada).
- Continua por desenho: `git clean -fdx` e `git reset --hard` dentro da pasta de trabalho são Seguro.
- 34.2: promover as falhas reais do Victor (rodada 2 da GhostCLI) a casos (PR #129).

## 4. Como continuar

1. Ao achar comando perigoso que passa, acrescentar a linha em `tests/brechas_auditoria.rs` antes de corrigir.
2. Fechar 34.2 com o PR #129 e marcar a linha no [TRACKRECORD](../TRACKRECORD.md).
3. Próximos P0 da F34: 34.3, 34.18 e 34.19.
