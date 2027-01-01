# Modelo: relatório pós-incidente

**Versão:** 1.0 · **Data:** 2027-01-01 · Copie, preencha até uma semana depois do problema e guarde no caderno.

Serve para o problema não se repetir, não para achar culpado. O repositório é público: relatório com nome de cliente, chave ou caminho
do computador **não** vai para lá.

## Resumo

- **O que aconteceu, em duas linhas:**
- **Quando começou, quando foi notado e quando acabou:**
- **Quem ou o que ficou sem funcionar:**
- **Como foi notado:** aviso do zylos / a pessoa percebeu / outro

## Linha do tempo

| Hora | O que aconteceu | De onde veio a informação |
|---|---|---|
| | | |

Fontes: o laudo do agente (Incidentes, no painel), `zylos-cli execucao listar`, `<dados>/avisos-do-sistema.jsonl`, `zylos-cli evidencias entradas`.

## Causa

- **O que provou a causa:** (um registro, um teste que repete o erro). Sem prova, escreva "causa provável".
- **Por que não foi barrado antes:**

## Dados pessoais

- **Algum dado pessoal saiu ou se perdeu?** sim / não / não dá para saber
- **Quais dados, de quem, para onde:**
- **Decisão sobre avisar os titulares e a autoridade, com a data:**

## O que muda

| Mudança | Como saberemos que funcionou | Responsável | Até quando |
|---|---|---|---|
| | | | |

Pelo menos uma linha deve ser algo que a máquina confere sozinha: um teste, uma trava ou um aviso.

- [ ] O teste que repete o problema existe e passa
- [ ] O runbook usado foi corrigido onde falhou
- [ ] As chaves envolvidas foram trocadas

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](pb-incidente-seguranca.md)
- [POP: o zylos avisou que está com problema](pop-zylos-doente.md)
- [Runbook: dados pessoais e privacidade](../runbooks/rb-zylos-dados-pessoais.md)
