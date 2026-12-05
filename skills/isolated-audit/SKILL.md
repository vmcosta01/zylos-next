---
name: isolated-audit
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Auditoria isolada contexto-zero que tenta REFUTAR.
metadata:
  zylos:
    tags: [audit, isolated, refutation, judge, cortex]
    related_skills: [anti-slop-filter, adversarial-panel, verification-loop, acceptance-criteria-author, mordida-protocol]
---
# Isolated Audit Skill

## When to Use
- Ao final de cada fase/fase de implementação (antes de declarar concluído)
- Para validar artefatos críticos (código, specs, documentos)
- Quando o gerador declara "pronto" e precisa de verificação independente
- Para auditar gates, hooks, verificadores e freios

## Diferença Fundamental
| Tipo | Contexto | Objetivo | Quem Executa |
|------|----------|----------|--------------|
| **Auto-revisão** | Mesmo contexto do gerador | Confirmar | Gerador (TEATRO) |
| **Code Review** | Contexto compartilhado | Melhorar | Par/colega |
| **Auditoria Isolada** | CONTEXTO-ZERO | REFUTAR | Juiz independente |

**Regra:** Auto-correção intrínseca (sem fonte externa) PIORA (Huang et al., ICLR 2024). Auditoria isolada é o antídoto.

## Protocolo Obrigatório (7 Passos)

### Passo 1: Isolar Contexto
- Nova sessão/conversa/subagente sem histórico do gerador
- O auditor NÃO recebe o prompt que o gerador recebeu
- O auditor NÃO vê a conversa que produziu o artefato
- Apenas o artefato final + critérios de aceitação

### Passo 2: Derivar Alegações do Próprio Artefato
- O auditor extrai alegações DO ARTEFATO (não do gerador)
- Lista o que o artefato AFIRMA ser/fazer/garantir
- Cada alegação vira hipótese a ser testada

### Passo 3: Tentar REFUTAR (Não Confirmar)
- Para cada alegação: buscar contra-exemplo real
- Usar iscas conhecidas (dados fabricados plausíveis)
- Testar bordas, round-trip, caminhos de erro
- Protocolo: REFUTE, não confirme

### Passo 4: Verificar Fontes Primárias
- Toda afirmação sobre código vem do CÓDIGO REAL (lido agora)
- Doc/comentário/resumo são descrições: podem estar desatualizados
- Símbolo não verificado não se usa nem se afirma
- "Não existe" exige que o alvo seja um CAMINHO verificável

### Passo 5: Classificar Veredicto
| Veredicto | Significado | Ação |
|-----------|-------------|------|
| **REFUTADO** | Contra-exemplo real encontrado | Bloquear; gerador deve corrigir |
| **NÃO-REFUTADO** | Sobreviveu às tentativas | Promover a "não-refutado" (NÃO a "confirmado") |
| **NÃO-CONFERÍVEL** | Alvo não é caminho verificável | Reportar como limitação |
| **[VERIFICAR]** | Incerteza honesta | Humano decide |

**Regra:** Não-refutação ≠ confirmação. Sobreviver ao painel NÃO promove a `[observado]`, só a "não-refutado".

### Passo 6: Documentar Achados
- Cada achado com: alegação, teste, resultado, severidade
- Refutações com contra-exemplo real (não teórico)
- Becos: o que foi checado e NÃO era a causa (com sinal que descartou)
- Salvar em `evals/audits/faseN-audit-isolada.md`

### Passo 7: Gate de Aprovação
- REFUTADO → retorna ao gerador com achados específicos
- NÃO-REFUTADO → prossegue para próxima fase
- O GERADOR nunca escreve o prompt da auditoria
- Verde do gerador é necessário, NUNCA suficiente

## Regras
- Auditoria isolada é OBRIGATÓRIA ao final de cada fase
- Contexto-zero é INEGOCIÁVEL (mesma sessão = viés)
- O gerador NUNCA escreve o prompt da auditoria (juiz≠gerador)
- Tentar REFUTAR, não confirmar (protocolo de refutação)
- Não-refutação ≠ confirmação (nunca promover a "observado")
- Fonte primária: código real lido agora, não doc/comentário
- Cross-link: Isolated Audit → Anti-Slop Filter → Adversarial Panel → Mordida Protocol

## Pitfalls
- Auditoria na mesma sessão do gerador = câmara de eco
- Gerador escrevendo prompt da auditoria = moldura cega
- Confirmar em vez de refutar = viés de confirmação
- "Ninguém achou erro" = "está certo" (falso)
- Doc como fonte primária = herdar desatualização
- Sem becos documentados = próximo auditor repete eliminações

## Verificação Pós-Execução
1. Contexto isolado confirmado (nova sessão/subagente)
2. Alegações derivadas do artefato (não do gerador)
3. Tentativas de refutação documentadas
4. Veredicto classificado (REFUTADO/NÃO-REFUTADO/NÃO-CONFERÍVEL/[VERIFICAR])
5. Becos documentados (o que foi eliminado)
6. Relatório salvo em evals/audits/
7. Gerador NÃO escreveu o prompt da auditoria

## No zylos
- **Onde o resultado mora:** `evals/audits/fN-audit.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler isolated-audit` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
