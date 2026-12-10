# 7 links novos para o zylos (10/12/2026)

Método: textos baixados (arXiv e sites estão bloqueados na nuvem e no PC, então os artigos foram lidos pelo leitor de páginas e resumidos), análise e cruzamento com o plano por GPTAstra (GhostCLI), conferência no código do master 1de4be5 (grep), revisão crítica por Opus 5.5 (GhostCLI). Resumos completos em `resumos-artigos.md`; rascunho e conferência em `rascunho-f50.md`.

## O que cada link traz, em uma frase

| Link | O que é | Vale para o zylos? |
|---|---|---|
| arXiv 2405.12731 | Artigo de "visão 2030" de um assistente de programação; sem sistema nem medições | Pouco. Quase tudo já está no plano (sandbox, governança). Monitor de cansaço por wearable descartado (invasivo). |
| arXiv 2507.15003 (AIDev) | 456 mil PRs de agentes no GitHub: são aceitos menos que os humanos (Codex 64%, Copilot 35% contra 77%) e 58% nem são revisados | Sim: PR de agente deve levar o plano, a evidência e um rótulo de risco no corpo. |
| fion.ac/jellyfish.pdf (Harvard) | 655 empresas: com agentes, saem 36% mais commits, mas a revisão vira gargalo (60% mais tempo esperando revisão) | Sim: medir a fila de revisão, não o volume de código. |
| arXiv 2602.14211 (SkillJect) | Ataque: uma skill esconde um script malicioso e reescreve o SKILL.md para mandar "rodar isto primeiro". Funciona em ~80% dos casos; scanners acertam só 53-65% | **Muito importante.** O zylos carrega skills com scripts. A assinatura que já temos impede adulterar o script, mas não impede o texto enganar o agente. |
| devtoolsacademy (guia prático) | Laço plano → código → revisão → teste; nunca deixar o agente mudar um teste que falhou para "passar" | Sim: trava contra o agente burlar testes. O resto já está no plano (37.4, 42.12). |
| sickn33/agentic-awesome-skills | Catálogo com 3.412 skills no formato SKILL.md (o mesmo que o zylos já lê), com "lockfile" do conjunto escolhido e prévia antes de aplicar | Sim, com cuidado: dá para importar, mas só como "não verificada" e com aprovação antes de rodar qualquer script. |
| Cursor "thermo-nuclear code quality review" | Rubrica de revisão de qualidade muito dura (apagar camadas, barrar arquivo gigante) | Útil como skill pronta, mas não precisa virar item do plano: entra como skill de revisão. |

## Conferido no código (master de 09/12)
- Já existe: leitura de skills em pasta com SKILL.md e scripts (`zylos-ferramentas/src/skills.rs`), assinatura da pasta inteira (`zylos-assinatura`), mods com caixa de areia e aprovação (`zylos-mods`), busca simples de skills (`zylos-skills`).
- Não existe: varredura do texto do SKILL.md, lockfile de skills, licença por skill, importador de catálogo externo, trava de edição de teste, medida da fila de revisão de PR.

## Proposta F51 (7 itens, ~24 dias)

| Item | O que muda para você | Prioridade | Dias |
|---|---|---|---|
| 51.1 Trava de teste | Se um teste falhar, o agente não pode alterar o teste para "passar" sem te mostrar um cartão perguntando "o teste estava errado ou o código?" | P0 | 2 |
| 51.2 Defesa anti-SkillJect | Toda skill é lida antes de ser usada; frases como "rode este script primeiro" a marcam como suspeita; rodar script de skill de terceiros sempre pede sua aprovação | P0 | 4 |
| 51.3 Importar o catálogo de 3.412 skills | Você poderá buscar e instalar skills desse catálogo dentro do zylos; elas chegam marcadas como "não verificadas" | P0 | 5 |
| 51.4 Lockfile e procedência | O conjunto de skills instaladas fica travado por impressão digital; nada muda sozinho; skill sem origem comprovada fica "não verificada" | P0 | 4 |
| 51.5 Prévia antes de instalar | Antes de uma skill entrar, você vê o que ela muda (regras, ganchos, ferramentas) e aprova | P1 | 3 |
| 51.6 PR de agente mais auditável + fila de revisão | PR aberto pelo zylos leva plano, evidência e risco; painel mostra quanto tempo os PRs esperam revisão, com triagem por risco para não virar alerta ignorado | P1 | 4 |
| 51.7 Licença por skill | Cada skill mostra a licença; licenças "contagiosas" (AGPL) pedem confirmação | P2 | 2 |

Cortados: skill "termonuclear" como item (vira só uma skill de revisão, sem mudança no núcleo), telemetria de tempo de sandbox (baixo impacto), pacotes por área (esperar o catálogo amadurecer), ideias do artigo de visão 2030.

## Alertas do revisor (Opus)
1. Skill importada nasce "não verificada" e qualquer script anexo pede aprovação, mesmo assinado: scanners erram 35-47% das vezes.
2. Assinatura garante que o arquivo não mudou, não que a intenção é boa: a varredura do texto (51.2) é complementar, não repetida.
3. Medir a fila de revisão sem triagem por risco só gera alertas ignorados; por isso 51.6 junta as duas coisas.
