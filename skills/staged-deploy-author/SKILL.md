---
name: staged-deploy-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Define pipeline LOCAL→PREVIEW→QA→PROD com gates.
metadata:
  zylos:
    tags: [deploy, staging, pipeline, concept-16]
    related_skills: [runbook-builder, sop-author, pop-author, verification-loop]
---
# Staged Deploy Author Skill

## When to Use
- Definir pipeline de deploy em estágios para novo projeto ou serviço
- Documentar gates de verificação entre LOCAL, PREVIEW, QA e PRODUCTION
- Criar runbook/SOP de deploy com rollback automático
- Garantir que nunca se faça deploy direto em produção (Conceito #16)

## Estrutura Obrigatória (4 Estágios + Gates)
Todo pipeline DEVE conter:

### Estágio 1: LOCAL
- Build e testes unitários/integration
- Lint, format, security scan
- Gate: todos os testes verdes + clippy clean

### Estágio 2: PREVIEW
- Deploy automático para toda branch/PR
- URL única por branch (preview-{branch}.example.com)
- Testes E2E contra ambiente preview
- Gate: E2E verde + approval manual do reviewer

### Estágio 3: QA
- Deploy em ambiente isolado com dados de teste
- Testes de carga/stress
- Validação de métricas de performance
- Gate: performance dentro do SLA + sign-off do QA lead

### Estágio 4: PRODUCTION
- Deploy canary/blue-green com rollback automático
- Monitoramento ativo nos primeiros 30 min
- Métricas comparadas com baseline pré-deploy
- Gate: nenhuma anomalia detectada + health check verde

## Regras
- Pipeline LOCAL→PREVIEW→QA→PROD é OBRIGATÓRIO (Conceito #16)
- Preview deployment para toda branch (sem exceção)
- QA testing no preview antes de promover
- Produção só após verificação completa em QA
- Variáveis de ambiente separadas por estágio
- Rollback automático se métricas degradarem > threshold
- Cross-link: Staged Deploy → SOP Canary Deploy → POP Gateway Restart → SOAR Incident Response

## Pitfalls
- Deploy direto em prod = risco desnecessário
- Preview sem QA = teste em produção disfarçado
- Sem rollback automático = MTTR alto em incidente
- Variáveis compartilhadas entre estágios = vazamento de secrets
- Gate subjetivo ("parece ok") = deploy com bug

## Verificação Pós-Criação
1. 4 estágios documentados com gates objetivos
2. Preview URL por branch configurada
3. Rollback automático testado
4. Variáveis de ambiente separadas por estágio
5. Links para SOPs/POPs/SOAR funcionam
6. Teste de deploy end-to-end passa

## No zylos
- **Onde o resultado mora:** `docs/DEPLOYMENT.md` e `deploy/`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler staged-deploy-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
