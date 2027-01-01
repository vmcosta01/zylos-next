# HANDOFF F51 — Skills seguras e PRs de agente auditáveis

> **Situação em 2027-01-01:** 7 itens no registro: 7 concluídos ✅.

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

- 51.2: um script em pasta funda de uma skill de fora escapa da varredura e é copiado sem pedir aprovação. Achado na auditoria; o conserto está escrito e testado, e ainda não entrou.

## 4. Próximo Passo Esperado

Juntar o conserto do 51.2.

## 5. Perguntas Abertas

Nenhuma. A auditoria isolada está em [`evals/audits/f51-audit.md`](../../evals/audits/f51-audit.md): aprovada com ressalvas.
