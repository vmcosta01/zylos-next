---
name: project-structure-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Cria PROJECT_STRUCTURE.md com scaffold padrão.
metadata:
  zylos:
    tags: [project-structure, scaffold, modular, concept-21]
    related_skills: [architecture-author, prd-author, oss-agent-template, agents-rules-author]
---
# Project Structure Author Skill

## When to Use
- Definir estrutura modular de projeto de agente IA (Conceito #21)
- Criar scaffold automatizado para novo projeto
- Auditar conformidade com separação de responsabilidades
- Documentar propósito de cada diretório

## Estrutura Padrão Obrigatória
```
src/agents/      # Definição de agentes
src/memory/      # Gestão de memória (curto/longo prazo)
src/workflows/   # Orquestração e DAGs
src/tools/       # Ferramentas disponíveis
src/evaluation/  # Datasets e métricas
src/app/         # Interface/aplicação
config/          # Configurações
scripts/         # Automações
docs/            # Documentação
```

## Regras
- Projetos de agente IA seguem estrutura modular (Conceito #21)
- Scaffolding automatizado via script quando possível
- Estrutura alinha com órgãos: agents=execução, memory=cérebro, workflows=orquestrar, evaluation=auditar
- Memória NUNCA misturada com lógica de agente
- Cross-link: PROJECT_STRUCTURE.md → ARCHITECTURE.md, → AGENTS.md

## Pitfalls
- Projeto de agente com tudo em um único arquivo = violação
- Memória misturada com lógica de agente = violação
- Estrutura sem documentação de propósito = agente adivinha
- Scaffold manual repetitivo = usar script automatizado

## Verificação Pós-Criação
1. Todos os diretórios padrão presentes
2. Propósito de cada diretório documentado
3. Separação memória/lógica verificada
4. Links cruzados funcionam

## No zylos
- **Onde o resultado mora:** `PROJECT_STRUCTURE.md` (raiz).
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler project-structure-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
