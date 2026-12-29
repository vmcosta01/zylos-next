# HANDOFF F83 — Contratos de ponta a ponta

> **Situação em 2026-12-25:** 7 itens no registro: 4 concluídos ✅, 3 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F83 foi aprovada pela pessoa dona do sistema em 2026-12-23, com 7 itens.
O objetivo é corrigir o leitor de Word, que hoje lê um contrato com alterações
marcadas sem avisar o que a outra parte mudou, e levar o zylos a revisar,
comparar e devolver contratos em Word com marcas de revisão.
As ideias vêm do Skill-Juridico-BR (@ebbf458), que não tem licença aberta: nenhum
texto ou código de lá pode ser copiado. A IA decide e segue, sem revisão humana
obrigatória. São 1 item P0 (4 dias), 4 itens P1 (23 dias) e 2 itens P2 (5 dias).
A comparação e as ressalvas estão em `docs/reverse-engineering/skill-juridico-br-2026-12-23.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 83.1 | Leitura do Word com alterações marcadas, comentários, notas e números de cláusula, usada pelo RAG e por `documentos.ler`; testes verdes | `crates/zylos-word` |
| 83.2 | Cópia marcada e cópia limpa, com as mudanças no nome do advogado; aceitar e recusar tudo conferidono LibreOffice; aceite no PC em 2026-12-24 (#531): em 3 contratos fictícios no Word, aceitar tudo dá o texto limpo e recusar tudo devolve o original | `crates/zylos-word` (`contrato.marcar`) |
| 83.3 | Comparação de duas versões sem marcas, com destaque para número, prazo, negação e obrigação | `contrato.comparar` |
| 83.4 | Revisão por um lado declarado; 12 contratos fictícios, 3 rodadas, juiz de outro modelo: 129 de 144 defeitos achados e resolvidos, 19 de 36 cláusulas válidas tratadas como problema. Cada cláusula numerada precisa de um parecer, e o código diz quais ficaram sem (`src/clausulas.rs`) | `crates/zylos-minutas` |
| 83.5 | `zylos-cli citacoes` com a lista de regras vencidas: 16 de 26 frases vencidas achadas e 1 alarme falso em 26 certas na primeira medição com frases novas; 52/52 e 50/50 depois do ajuste | `crates/zylos-juridico/src/vencidas.rs` |
| 83.6 | Oito fichas em `crates/zylos-juridico/src/fichas/` (prestação de serviços, confidencialidade, contrato social, acordo de sócios, divórcio, partilha, guarda e pensão), sem citação inexistente no acervo; usadas por `zylos-cli peca ficha` e `zylos-cli peca conferir` | `crates/zylos-juridico/src/fichas/` |
| 83.7 | Proposta vira contrato; 15 respostas de modelo real, 12 lidas, nada inventado e lacunas visíveis | `crates/zylos-minutas` (`contrato.montar`) |

## 3. Blockers Conhecidos

- 83.1 (🟡): falta aceite — abrir contratos reais no Word do PC.
- 83.4 (🟡): falta medir no PC, com modelo de verdade, a instrução que pede um parecer por cláusula.
- 83.7 (🟡): falta aceite — conferir a minuta no Word do PC.

## 4. Próximo Passo Esperado

1. Abrir contratos reais no Word do PC para o aceite da 83.1.
2. Medir a 83.4 com contratos novos e modelo de verdade, já com o parecer por cláusula.
3. Conferir a minuta no Word do PC para o aceite da 83.7.

## 5. Perguntas Abertas

Nenhuma no registro.
