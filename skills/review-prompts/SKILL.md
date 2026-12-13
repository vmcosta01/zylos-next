---
name: review-prompts
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Aplica os 6 templates de revisão do manifesto.
metadata:
  zylos:
    tags: [review, prompts, templates, layer-6]
    related_skills: [prd-author, app-flow-author, implementation-plan-author, spec-author, handoff-author, evaluation-harness]
---
# Review Prompts Skill

## When to Use
- Aplicar os 6 templates de revisão obrigatórios antes de aprovar artefatos
- Validar PRD, APP_FLOW, Fase, Spec, Handoff ou Benchmark com prompt estruturado
- Garantir conformidade com Camada 6 do Manifesto v3.1
- Padronizar reviews entre agentes e sessões

## Os 6 Templates Obrigatórios

### 1. Review de PRD
"Leia o PRD.md e responda: (1) O problema é real e específico? (2) Os usuários-alvo estão definidos com nome e dor? (3) O escopo negativo está explícito? (4) Há critérios de sucesso mensuráveis? (5) O que falta para começar a codar?"

### 2. Transformar APP_FLOW em Checklist de Telas
"Leia o APP_FLOW.md e gere uma tabela: Tela | Estados Obrigatórios | Critérios de Aceitação | Dependências. Marque estados não definidos como GAP."

### 3. Planejar Fase de Implementação
"Com base no IMPLEMENTATION_PLAN.md, detalhe a Fase N: (1) Liste tarefas atômicas. (2) Identifique dependências. (3) Defina entregável verificável. (4) Liste riscos. (5) Estime complexidade. Não adicione tarefas fora do escopo da fase."

### 4. Review de Spec Antes de Implementar
"Leia a spec e verifique: (1) Todos os arquivos relevantes estão listados? (2) Constraints estão explícitas? (3) Critérios de aceitação são testáveis? (4) Out of scope está definido? (5) Há ambiguidade que exija clarificação antes de codar?"

### 5. Handoff entre Agentes
"Gere mensagem de handoff contendo: (1) Contexto aprovado. (2) Artefatos gerados com paths. (3) Blockers conhecidos. (4) Próximo passo esperado. (5) Perguntas abertas. Formato: markdown estruturado, salvo em HANDOFF_[fase].md."

### 6. Benchmark de Agente
"Execute o dataset de avaliação em EVALUATION.md contra o agente X. Reporte: taxa de sucesso, latência p95, custo médio, falhas categorizadas. Compare com baseline anterior. Se regressão > 5% [regra], bloqueie promoção."

## Regras
- Templates são OBRIGATÓRIOS antes de aprovar artefatos (Camada 6)
- Use o template exato — não improvise perguntas
- Respostas devem ser documentadas (não verbais)
- Cross-link: Review Prompts → Anti-Slop Filter → Professional Loop
- Cada template mapeia para um conceito canônico específico

## Pitfalls
- Usar perguntas genéricas em vez dos templates = review inconsistente
- Respostas verbais sem documentação = auditoria impossível
- Pular review de spec = código sem contrato
- Benchmark sem comparação com baseline = métrica vazia
- Handoff sem blockers = contexto incompleto

## No zylos
- **Onde o resultado mora:** revisão de PRD, spec, fase, handoff e benchmark.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler review-prompts` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Verificação Pós-Criação
1. 6 templates documentados e acessíveis
2. Mapeamento template → conceito canônico definido
3. Procedimento de aplicação documentado
4. Links para anti-slop/professional-loop funcionam
5. Teste de cada template executado com sucesso
