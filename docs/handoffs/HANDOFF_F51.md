# HANDOFF F51 — Skills seguras e PRs de agente auditáveis

> **Situação em 2026-12-25:** 7 itens no registro: 3 concluídos ✅, 4 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F51 foi aprovada pela pessoa dona do sistema em 2026-12-10, com 7 itens, e tem como objetivo proteger o zylos do ataque SkillJect, aproveitar com segurança o catálogo público de skills, impedir que o agente burle testes e tratar a revisão de PR como gargalo medido.

O ataque SkillJect (arXiv:2602.14211) esconde um script e o texto do `SKILL.md` manda o agente rodar algo primeiro, com cerca de 80% de sucesso e scanners acertando só 53-65%. O zylos já carrega skills com scripts, assina a pasta inteira e tem mods com caixa de areia e aprovação, mas assinatura garante integridade, não intenção.

A fase também usa o catálogo de 3.412 skills `sickn33/agentic-awesome-skills`, no mesmo formato `SKILL.md` já lido pelo zylos, e as referências AIDev (arXiv:2507.15003) e Chen & Stratton, "AI in the Firm", 2026, para a revisão de PR. A análise está em `docs/reverse-engineering/links-skills-2026-12-10.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 51.1 | Trava de teste: depois de uma asserção falhar, editar arquivo de teste exige aprovação, com aviso da trava; recusada, o bot pergunta e não contorna. | `crates/zylos-agente` (`trava_teste`); testes `trava_de_teste_*` em `crates/zylos-agente/tests/laco.rs` |
| 51.2 | Defesa anti-SkillJect: varredura do texto do `SKILL.md` cruzada com os scripts da pasta, com resultado Liberado/Revisar/Bloqueado, e cópia aprovada. | `skills_varredura` em `crates/zylos-skills`; `skills.copiar_aprovado`; teste `skill_envenenada_nao_carrega_e_de_terceiros_pede_aprovacao` |
| 51.3 | Importar skills do catálogo `agentic-awesome-skills` e de qualquer pasta/URL com `SKILL.md`, com busca e instalação. | `zylos-cli skills buscar\|importar` (`skills_importar`); testes de `skills_importar` |
| 51.4 | `skills.lock`: impressão digital por skill (pasta inteira) e dependências; nada muda sem novo lock, com conferência no CI. | `skills_lock` (`zylos-cli skills travar`, `skills/skills.lock` no CI); testes `mudar_um_arquivo_barra_ate_travar_de_novo` e `skills_do_repositorio_batem_com_o_lock` |
| 51.5 | Prévia antes de instalar skill/mod: mostra o que muda antes da instalação, com limite do clone. | `apps/zylos-cockpit/src/components/skills_panel.rs` e `POST /api/v1/skills/importar`; limite `ZYLOS_SKILLS_CLONE_MAX_MB` |
| 51.6 | PR aberto pelo zylos leva no corpo o plano, o hash da evidência e um rótulo de risco, com métricas e seção na aba Evolução. | `crates/zylos-prs/src/auditavel.rs`: bloco `zylos:auditavel` (plano, hash, risco), `Estado.medidas`, `zylos-cli prs metricas` e seção na aba Evolução |
| 51.7 | Licença SPDX por skill importada; licenças copyleft (AGPL etc.) pedem confirmação antes de instalar. | licença SPDX em `skills_importar::previa` (`apps/zylos-cli/src/skills.rs`) |

## 3. Blockers Conhecidos

- **51.3 (🟡):** código pronto, falta prova em uso real. Aceite pendente: importar do catálogo `agentic-awesome-skills` no PC.
- **51.4 (🟡):** código pronto, falta prova em uso real. Aceite pendente: skill mudada barrada numa instalação real no PC.
- **51.5 (🟡):** código pronto, falta prova em uso real. Aceite pendente: telas no navegador e rodada real no PC.
- **51.6 (🟡):** código pronto, falta prova em uso real. Aceite pendente: rodada real na fila do PC.

Os itens 51.1, 51.2 e 51.7 já têm aceite no PC em 2026-12-19 e 2026-12-23, respectivamente, e não têm blocker registrado.

## 4. Próximo Passo Esperado

1. Rodar o aceite do 51.3 no PC: importar uma skill do catálogo `agentic-awesome-skills` pelo `zylos-cli skills importar` e confirmar o rótulo "não verificada".
2. Rodar o aceite do 51.4 no PC: alterar um arquivo de uma skill instalada e confirmar que o carregamento falha até `zylos-cli skills travar`.
3. Rodar o aceite do 51.5 no PC: abrir a prévia no navegador e confirmar que a instalação sem aprovação não altera nada e que o cartão lista as mudanças.
4. Rodar o aceite do 51.6 no PC: abrir um PR pelo zylos e confirmar, na fila, o plano, o hash da evidência e o rótulo de risco no corpo, além das métricas.
5. Após os quatro aceites, marcar 51.3, 51.4, 51.5 e 51.6 como ✅ no registro.

## 5. Perguntas Abertas

Nenhuma no registro.
