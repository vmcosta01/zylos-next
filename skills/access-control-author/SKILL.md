---
name: access-control-author
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Define roles, permissões e boundaries server-side.
metadata:
  zylos:
    tags: [rbac, security, permissions, concept-13]
    related_skills: [agents-rules-author, security-pr-audit, agent-security-hardening, spec-author]
---
# Access Control Author Skill

## When to Use
- Definir matriz de roles/permissões para sistema multiusuário
- Documentar boundaries de acesso por recurso/operação
- Garantir que autorização seja enforced server-side (Conceito #13)
- Auditar conformidade de RBAC antes de deploy

## Estrutura Obrigatória (Matriz RBAC)
Todo sistema multiusuário DEVE ter:

### 1. Roles Definidas
| Role | Descrição | Escopo |
|------|-----------|--------|
| admin | Acesso total | Todos os recursos |
| editor | Cria/edita conteúdo | Recursos próprios + compartilhados |
| viewer | Leitura apenas | Recursos compartilhados |
| guest | Acesso limitado | Recursos públicos |

### 2. Matriz de Permissões
| Recurso/Operação | admin | editor | viewer | guest |
|------------------|-------|--------|--------|-------|
| Criar recurso | ✅ | ✅ | ❌ | ❌ |
| Editar próprio | ✅ | ✅ | ❌ | ❌ |
| Editar outro | ✅ | ❌ | ❌ | ❌ |
| Ler próprio | ✅ | ✅ | ✅ | ❌ |
| Ler compartilhado | ✅ | ✅ | ✅ | ✅ |
| Deletar | ✅ | ❌ | ❌ | ❌ |
| Admin users | ✅ | ❌ | ❌ | ❌ |

### 3. Boundaries Explícitos
- O que cada role NÃO pode fazer (lista negativa)
- Recursos sensíveis com acesso restrito
- Operações destrutivas com approval adicional

### 4. Enforcement Server-Side
- Middleware/filtro que valida permissão ANTES da operação
- Token/session com claims de role verificáveis
- Logs de acesso negado para auditoria

## Regras
- Autorização SEMPRE server-side (nunca só frontend) (Conceito #13)
- Matriz RBAC documentada ANTES de implementar
- Role sem documentação = agente inventa acesso
- Permissão só no frontend = bypass trivial
- Cross-link: Access Control → SECURITY.md → AGENTS.md → API docs
- Revisão obrigatória após mudança de roles ou recursos

## Pitfalls
- Permissão só no frontend = vulnerabilidade crítica
- Role sem boundary negativo = escopo indefinido
- Matriz desatualizada = agente usa permissões erradas
- Sem logs de acesso negado = intrusão não detectada
- Approval implícito ("admin pode tudo") = risco de abuso

## Verificação Pós-Criação
1. Matriz RBAC completa (roles × operações)
2. Boundaries negativos explícitos
3. Enforcement server-side documentado
4. Logs de auditoria configurados
5. Links para SECURITY.md e AGENTS.md funcionam
6. Teste de acesso negado passa

## No zylos
- **Onde o resultado mora:** `SECURITY.md` e `docs/seguranca.md`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler access-control-author` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
