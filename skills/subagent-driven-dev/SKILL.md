---
name: subagent-driven-dev
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Decompõe tarefas em subagentes com single-writer.
metadata:
  zylos:
    tags: [subagent, decomposition, orchestration, cortex]
    related_skills: [professional-loop, handoff-author, implementation-plan-author, isolated-audit, spec-author]
---
# Subagent-Driven Development Skill

## When to Use
- Tarefa complexa que excede 15-25 turnos / 80-100k tokens / >5 arquivos
- Trabalho particionável em unidades independentes (read-heavy, varredura)
- Quando o coordenador precisa delegar sem perder controle
- Para evitar degradação de contexto em sessões longas

## Princípios Fundamentais
1. **Multi-agente é armadilha** — exceto para varredura read-heavy particionável
2. **Single-writer** no produto final — subagentes devolvem resumos, não edits
3. **Contexto não é herdado** entre subagentes — coordenador passa contexto explícito
4. **Estado via arquivo**, não conversa — handoff estruturado em disco
5. **1 tarefa = 1 fase = 1 subagente** — escopo delimitado

## Quando Decompor vs Não Decompor

| Decompor | Não Decompor |
|----------|--------------|
| >15 turnos estimados | <10 turnos |
| >5 arquivos modificados | 1-3 arquivos |
| Varredura read-heavy (ler, comparar, analisar) | Escrita criativa única |
| Unidades independentes | Dependências circulares |
| Contexto >80k tokens | Contexto cabe na janela |

## Protocolo de Decomposição (6 Passos)

### Passo 1: Identificar Partições
- Listar unidades de trabalho independentes
- Cada unidade deve ter: input claro, output definido, critério de sucesso
- Máximo de paralelismo: unidades sem dependência entre si

### Passo 2: Definir Contrato de Handoff
Para cada subagente, documentar:
- **Input:** contexto explícito (paths, specs, constraints)
- **Output:** resumo estruturado (1-2k tokens max)
- **Critério:** o que constitui sucesso verificável
- **Artefato:** path do arquivo produzido (se aplicável)

### Passo 3: Spawnar Subagentes
- Cada subagente em contexto isolado (nova sessão/subagente)
- Passar APENAS o contexto necessário (não dump completo)
- Single-writer: apenas UM subagente edita cada arquivo

### Passo 4: Coletar Resultados
- Subagentes devolvem resumos, não conversas
- Coordenador lê artefatos produzidos (não confia em auto-relato)
- Verificar output contra critério de sucesso

### Passo 5: Integrar (Single-Writer)
- Coordenador integra resultados no produto final
- NUNCA merge automático de edits concorrentes
- Resolver conflitos manualmente com contexto completo

### Passo 6: Handoff Estruturado
- Salvar estado em HANDOFF_[fase].md
- Documentar: o que foi feito, o que falta, blockers
- Próxima fase/subagente lê handoff ANTES de começar

## Regras
- Subagente é ferramenta de ESCOPO, não de velocidade
- Single-writer é INEGOCIÁVEL (merge automático = caos)
- Contexto passado explicitamente (não herdado)
- Estado via arquivo, nunca via conversa
- Handoff estruturado entre fases/subagentes
- Cross-link: Subagent-Driven → Professional Loop → Handoff Author → Isolated Audit
- Degradação começa em 15-25 turnos; planejar pelo orçamento de atenção

## Pitfalls
- Multi-agente como default = sistema frágil
- Subagente editando mesmo arquivo que outro = conflito
- Contexto implícito (esperar que subagente "saiba") = falha
- Auto-relato como prova = confiar em alegação sem artefato
- Merge automático de edits = perda silenciosa
- Subagente sem critério de sucesso = trabalho infinito

## Fan-out paralelo em código (worktrees)
Para várias frentes de implementação simultâneas: uma git worktree + branch + CARGO_TARGET_DIR por subagente, coordenador único faz merge e edita o arquivo de status. Subagentes longos caem com erro de API: instrua commit+push por sub-task e, ao cair, salve o WIP em commit e re-despache um subagente "CONTINUE" com o estado. Receita completa: `references/parallel-worktree-fanout.md`.

## Verificação Pós-Execução
1. Partições identificadas com input/output/critério
2. Contratos de handoff documentados
3. Subagentes spawnados com contexto isolado
4. Single-writer respeitado (um editor por arquivo)
5. Resultados verificados contra critério (não auto-relato)
6. Integração manual pelo coordenador
7. Handoff salvo em disco para próxima fase

## Delegação a modelo externo
No zylos, delegar uma fase a outro modelo é escolher o provedor do bot (`bot.toml`) ou chamar um agente externo (ACP/A2A). A receita específica do Hermes (`hermes chat` com GPT-6 Astra) ficou no Hermes e não foi portada.

## No zylos
- **Onde o resultado mora:** tarefas com mais de 15 turnos ou 5 arquivos.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler subagent-driven-dev` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Autoconferência
1. Cada partição tem entrada clara, saída definida e critério de sucesso verificável.
2. Os contratos de handoff dizem o artefato, o caminho em disco e o limite do resumo.
3. Um só subagente escreve em cada arquivo.
4. O contexto passado a cada subagente é explícito, sem depender da sessão anterior.
5. Os resultados foram conferidos contra os critérios pelos artefatos produzidos, não pelo auto-relato.
6. O handoff estruturado (`HANDOFF_[fase].md`) ficou salvo em disco ao final.
