# HANDOFF F48 — Ideias do CodeRabbit para a revisão de PRs do zylos

> **Situação em 2026-12-25:** 6 itens no registro: 5 concluídos ✅, 1 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F48 foi aprovada pela pessoa dona do sistema em 2026-12-10, com 6 itens, e está registrada no plano como a seção F48 (#236). O objetivo foi trazer para dentro do zylos, em Rust, as ideias de um revisor de PRs por IA em nuvem e de código fechado, sem instalar o app no repositório, pois a análise foi feita pela documentação pública e não há código para ler.

O zylos já revisava PRs com autor e auditor de modelos diferentes, tinha lições da fila, regras de merge e fila em lotes. Os itens da fase completam esse trabalho: instruções de revisão por pasta, aprendizados de revisão, portão de gravidade na CLI, regras de sintaxe, triagem de PRs abertos e verificação da jornada do PR em sandbox.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 48.1 | Instruções de revisão por pasta (glob → texto) num arquivo do repositório, mais leitura automática de AGENTS.md/CLAUDE.md, entregues ao revisor de `zylos-prs` só para os arquivos que o PR mexe | PR #300 |
| 48.2 | Aprendizados de revisão: quando a pessoa rejeita ou corrige um achado, guardar como lição; comando que junta as lições da semana e abre um PR transformando-as em instruções escritas | PR #300 |
| 48.3 | Portão de gravidade na CLI: revisão local com saída NDJSON para agentes e `--portao grave` que sai com código 2 quando há achado grave ou acima | PR #300 |
| 48.4 | Regras de sintaxe (estilo ast-grep, em Rust) guardadas no repositório e rodadas pelo revisor, com o achado apontando a linha | PR #300 |
| 48.5 | Triagem: lista dos PRs abertos ordenada pelo que cada um precisa (CI vermelho, conflito, revisão pendente, pronto para fila), com resumo diário no Telegram | PR #300 |
| 48.6 | Verificar a jornada do PR: subir o app do PR numa sandbox (32.5) e repetir os passos descritos no PR, guardando prova (tela, log) | `crates/zylos-prs/src/jornada.rs` · PR #417 |

## 3. Blockers Conhecidos

- 48.6: falta prova em uso real. O código está pronto em `crates/zylos-prs/src/jornada.rs`, com o comando `zylos-cli prs jornada <n>` repetindo os passos do PR na sandbox e gravando a prova. O aceite esperado é a jornada de um PR real.

## 4. Próximo Passo Esperado

1. Rodar a jornada de um PR real com o comando `zylos-cli prs jornada <n>` e guardar a prova gerada.
2. Confirmar que a jornada passa num PR bom e falha num PR quebrado, com prova anexada.
3. Atualizar o registro da 48.6 para ✅ quando a prova em uso real estiver feita.

## 5. Perguntas Abertas

Nenhuma no registro.
