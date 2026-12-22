---
name: pot-author
version: "1.0.0"
author: zylos (derivada de pop-author, 2026-12-01)
license: MIT
description: Cria POTs (Procedimento Operacional Técnico) de tuning, benchmark e otimização com alvos medidos.
metadata:
  zylos:
    tags: [pot, operations, tuning, benchmark]
    related_skills: [pop-author, runbook-builder, playbook-author, soar-orchestration, aiops-observability]
---
# POT Author Skill

O Hermes não tinha skill de POT; esta nasce no zylos a partir da [pop-author](../pop-author/SKILL.md).

## Quando usar
- Ajustar parâmetros de um componente que já funciona, mas não bate os alvos (latência, FPS, tamanho, memória)
- Registrar um benchmark reproduzível (linha de base e como medir de novo)
- Otimização com trade-offs que precisam de números (tamanho do WASM, auditoria de dependências)

## POP x POT x Runbook
| | POP | POT | Runbook |
|--|-----|-----|---------|
| Pergunta | Como operar X sem erro? | Como deixar X melhor, e quanto? | Como diagnosticar/consertar X? |
| Saída | Operação feita e validada | Parâmetros escolhidos com medição antes/depois | Causa e correção |
| Rollback | Obrigatório | Obrigatório (volta aos parâmetros anteriores) | Quando houver mudança |

## Estrutura obrigatória
1. **Cabeçalho:** `# POT-NNN: {Nome}`, versão, dono, data, links para playbook, runbook e SOAR relacionados.
2. **Propósito:** uma frase e quando usar (o componente funciona, mas fora do alvo).
3. **Alvos:** tabela Parâmetro | Alvo | Aceitável | Crítico, com unidade.
4. **Como medir:** comando exato da linha de base e onde ler o número.
5. **Parâmetros e impacto:** cada ajuste com valor padrão, faixa e efeito medido.
6. **Procedimento de tuning:** passos numerados, um parâmetro por vez, medir depois de cada um.
7. **Validação:** os alvos atingidos, com a saída do comando de medida.
8. **Rollback:** valores anteriores e como restaurar.
9. **Quando NÃO usar:** falha funcional vai para runbook; operação de rotina vai para POP.

## Regras
- Nome `pot-{componente-assunto}.md`, em `playbooks/` (ou `runbooks/` quando for só técnica de diagnóstico de desempenho)
- Número sem medição não entra: todo alvo cita o comando que o mede
- Cross-link com playbook, runbook e SOAR do componente

## No zylos
- **Onde o resultado mora:** `playbooks/pot-*.md` e `runbooks/pot-*.md`; aparecem na seção "Operação: POPs e POTs" do índice.
- **Como o bot carrega:** `skills.ler pot-author`.
- **Índice e links:** rode `cargo xtask indice` e `cargo xtask links`; veja [docs/INDICE.md](../../docs/INDICE.md).

## Autoconferência
1. O cabeçalho segue `# POT-NNN: {Nome}` com versão, dono, data e links para playbook, runbook e SOAR relacionados.
2. A tabela de alvos tem Parâmetro, Alvo, Aceitável e Crítico, todos com unidade.
3. Cada alvo cita o comando exato usado para medir.
4. O tuning muda um parâmetro por vez e registra a medição depois de cada mudança.
5. O rollback guarda os valores anteriores e o passo para restaurá-los.
6. O documento diz quando não usar o POT (falha funcional vai para runbook, rotina para POP).
