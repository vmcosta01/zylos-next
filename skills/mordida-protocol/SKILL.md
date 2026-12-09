---
name: mordida-protocol
version: "1.0.0"
author: hermes-factory
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
description: Enforce prova por mutação com 4 diagnósticos e sha256.
metadata:
  zylos:
    tags: [mordida, mutation, testing, proof, cortex]
    related_skills: [testing-checklist-author, anti-slop-filter, verification-loop, spec-author]
---
# Mordida Protocol Skill

## When to Use
- Após escrever teste verde, ANTES de declarar feature pronta
- Validar que o teste realmente protege o código (não é cobertura vizinha)
- Diagnosticar por que uma mutação sobreviveu ao teste
- Auditar conformidade com princípio "suíte verde sem mordida = informação zero"

## O Que É Mordida
Mordida é a prova de que o teste **muda de cor quando o código muda**. Não pergunta se o teste é bom; pergunta se ele **detecta a ausência do comportamento correto**. Suíte verde sem mordida = informação zero.

## Procedimento Obrigatório (5 Passos)

### Passo 1: Identificar o Alvo
- Linha/bloco exato que implementa o comportamento
- Copiar sha256 do alvo ANTES da mutação: `sha256sum <arquivo>` ou equivalente

### Passo 2: Aplicar Mutação
- Reverter/remover/comentar o conserto ou lógica protegida
- A mutação DEVE ser cirúrgica (apenas o alvo, nada mais)
- Copiar sha256 do alvo DEPOIS da mutação

### Passo 3: Rodar Suíte
- Executar testes contra o código mutado
- Registrar resultado: VERMELHO (passou na mordida) ou VERDE (falhou na mordida)

### Passo 4: Diagnosticar (se VERDE = falha na mordida)
A mordida que sobrevive tem **4 diagnósticos**, cada um com conserto diferente:

| # | Diagnóstico | Como Identificar | Conserto |
|---|-------------|------------------|----------|
| 1 | Mutação **não foi aplicada** | sha256 antes == sha256 depois | Corrigir âncora/padrão de mutação; CRLF/BOM/parse error |
| 2 | Linha **não decide nada** | Mutação aplicada mas teste não alcança a linha | Remover linha morta OU adicionar asserção que a alcance |
| 3 | Suíte **não alcança** a linha | Linha decide, mas nenhum teste exercita aquele caminho | Escrever teste que exercite o caminho específico |
| 4 | **Outra camada recusou** atrás dela | Defesa em profundidade; outra validação pegou antes | NÃO mexer; registrar a camada protetora como boa notícia |

**Regra:** Antes de qualquer conclusão, provar pelo **sha256 do alvo antes e depois**. Sem isso, o caso 1 se disfarça de todos os outros.

### Passo 5: Restaurar e Confirmar
- Re-aplicar o código original (reverter mutação)
- Rodar suíte novamente: deve voltar a VERDE
- Se não voltar VERDE: mutação corrompeu estado; investigar

## Regras
- Mordida é OBRIGATÓRIA após todo teste verde (Conceito #6 TDD)
- Sha256 antes/depois é OBRIGATÓRIO (sem prova = diagnóstico impossível)
- Os 4 diagnósticos devem ser considerados NA ORDEM (1→2→3→4)
- Mordida que não muta (âncora quebrada) não prova nada
- Cross-link: Mordida → Testing Checklist → Anti-Slop Filter → Verification Loop
- Nunca declarar "pronto" sem mordida documentada

## Pitfalls
- Suíte verde sem mordida = falso positivo garantido
- Mutação que não aplica (padrão não casou) = mordida mentindo a favor
- Fixture que não exercita a mutação = mesmo problema acima
- Diagnosticar caso 3 quando era caso 1 = conserto invertido
- Sha256 omitido = impossível distinguir os 4 casos
- Mordida só no caminho feliz = bordas desprotegidas

## Verificação Pós-Execução
1. Sha256 antes e depois registrados
2. Mutação aplicada e confirmada (sha diferente)
3. Resultado da suíte registrado (VERMELHO ou VERDE)
4. Se VERDE: diagnóstico aplicado (1, 2, 3 ou 4)
5. Código restaurado e suíte verde confirmada
6. Documentação da mordida salva (no PR, commit ou TESTING.md)

## No zylos
- **Onde o resultado mora:** depois de teste verde, antes de declarar pronto.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler mordida-protocol` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
