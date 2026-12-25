# HANDOFF F67 — Controle do computador seguro e rápido

> **Situação em 2026-12-25:** 12 itens no registro: 6 concluídos ✅, 6 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F67 foi aprovada pela pessoa dona do sistema em 2026-12-16, com 12 itens. O objetivo é trazer ao controle do computador do zylos o que oDeskDive faz melhor pela pessoa que está no PC, mantendo o controle seguro e rápido. A análise de referência está em `docs/reverse-engineering/deskdive-2026-12-16.md`.

O plano parte do estado conferido no master 7e6a27f: `parar_tudo` não soltava teclas presas; `maquina.rs::monitor` usava só a tela principal; nenhuma exclusão da barra na captura; sem trava de repetição; e o rastro guardava os argumentos inteiros, inclusive o texto digitado. Já existiam e ficaram de fora: MCP por stdio (`zylos-cli mcp`), `doutor` em JSON, conferência da janela no ponto, Esc do agente separado do Esc da pessoa. Foram descartados: motor de ponteiro local em Python/GPU (regra só Rust e GPU fraca), voz Gemini Live e Linux/macOS.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 67.1 | Ganchos `WH_MOUSE_LL`/`WH_KEYBOARD_LL` no Windows numa thread própria pausam o agente 3 s; cursor que andou mais de 4 px desde o último clique recusa a ação e pausa o agente 3 s | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.2 | `soltar_tudo` solta teclas e botões; `parar_tudo` em outra thread | `apps/zylos-desktop/src-tauri/src/computador/maquina.rs` |
| 67.3 | Barra do modo assistido com `content_protected(true)` | `apps/zylos-desktop/src-tauri/src/` |
| 67.4 | Antes de clicar ou digitar compara um print novo com o último visto (hash 9x8, mais de 10 bits recusa); confirmação embutida no pedido é recusada no desktop | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.5 | A 4ª ação igual seguida é recusada | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.6 | `compor()` junta todos os monitores na área virtual e o clique no Windows usa `SetCursorPos` | `apps/zylos-desktop/src-tauri/src/computador/maquina.rs` |
| 67.7 | O rastro não guarda o texto digitado | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.8 | Cada print tem número; clicar, digitar e tecla com print velho são recusados | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.9 | `regras::efeito` classifica a mudança da tela em mudou, não mudou ou incerto, também para digitar e tecla; o rastro ganha `"efeito"` | `apps/zylos-desktop/src-tauri/src/computador/regras.rs` |
| 67.10 | `computador.achar` pede ao modelo do bot o ponto pela descrição, confere dentro da imagem e diz "não encontrei" em vez de chutar | `crates/zylos-agente/src/achar_na_tela.rs` e `crates/zylos-ferramentas/src/computador.rs` |
| 67.11 | p50/p95 de captura, clique e parada, captura de teste ao abrir; `zylos-cli doutor` lê `~/.zylos/computador.json` | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.12 | Janela "alvo" transparente e clicável-através mostra círculo e rótulo no ponto do clique 250 ms antes | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |

## 3. Blockers Conhecidos

- 67.1: faltam os ganchos de baixo nível do Windows e Esc duas vezes; falta prova em uso real de que a pessoa mexe o mouse no meio de uma tarefa e o agente para.
- 67.3: falta prova em uso real de que o print não mostra a barra.
- 67.4: falta expirar a aprovação em 10 s; a aprovação de 10 s não se aplica (a aprovação vale para a execução); falta prova em uso real de que a tela muda entre a aprovação e o clique e a ação é recusada.
- 67.6: faltam coordenadas de 0 a 1 e DPI por monitor; coordenadas de 0 a 1 não feitas (a imagem única cobre todos); falta prova em uso real com 2 monitores, print e clique no segundo monitor.
- 67.10: falta prova em uso real com modelo real no PC.
- 67.12: falta prova em uso real de que o desenho não rouba foco e não sai no print.

## 4. Próximo Passo Esperado

1. Completar os ganchos de baixo nível do Windows e o Esc duas vezes em 67.1, e conferir no PC que a pessoa mexe o mouse no meio de uma tarefa e o agente para.
2. Conferir no PC que o print não mostra a barra em 67.3.
3. Implementar a expiração da aprovação em 10 s em 67.4 e conferir no PC que a tela muda entre a aprovação e o clique e a ação é recusada.
4. Implementar coordenadas de 0 a 1 e DPI por monitor em 67.6, e conferir no PC com 2 monitores o print e o clique no segundo monitor.
5. Conferir com modelo real no PC em 67.10.
6. Conferir no PC real em 67.12 que o desenho não rouba foco e não sai no print.

## 5. Perguntas Abertas

Nenhuma no registro.
