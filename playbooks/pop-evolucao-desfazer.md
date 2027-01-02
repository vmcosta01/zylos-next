# POP — Desfazer algo que o zylos aprendeu ou mudou (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-evolucao.md, runbooks/rb-zylos-cacador-noturno.md / **Público:** pessoa dona do sistema e o próprio agente

## 1. Objetivo
Desfazer uma mudança que o zylos fez sozinho no conhecimento.
O conhecimento fica em `~/.zylos/conhecimento/`, em camadas: `bruto/`, `wiki/`, `memoria/`, `skills/` e `arquivo/`.
Cada mudança é um commit com metadados e entrada no livro de evidências.
Desfazer é `git revert`, de um commit ou de tudo que mudou sozinho desde uma data. Nada é apagado: arquivar é mover para `arquivo/`.

## 2. Pré-condições
- [ ] O gateway está rodando.
- [ ] Você sabe qual mudança quer desfazer.
- [ ] Você já viu o histórico e o resumo do dia.

## 3. Procedimento
1. Veja o que mudou sozinho hoje.
- Faça: `zylos-cli evolucao resumo`
- Deve aparecer: o que mudou sozinho, o que espera aprovação e o gasto do dia.
- Se não aparecer: confira se o gateway está rodando.

2. Veja os últimos commits do conhecimento.
- Faça: `zylos-cli evolucao historico`
- Deve aparecer: os últimos commits de `~/.zylos/conhecimento`.
- Se não aparecer: confira se o gateway está rodando.

3. Escolha o modo de desfazer.
- Para um commit só, use o passo 4.
- Para tudo que mudou sozinho hoje, use o passo 5.
- Para tudo que mudou sozinho desde um dia, use o passo 6.

4. Desfaça um commit só.
- Faça: `zylos-cli evolucao desfazer <commit>`
- Deve aparecer: a confirmação de que o commit foi desfeito.
- Se não aparecer: confira o número do commit no histórico e tente de novo.

5. Desfaça tudo que mudou sozinho hoje.
- Faça: `zylos-cli evolucao desfazer --hoje`
- Deve aparecer: a confirmação de que as mudanças de hoje foram desfeitas.
- Se não aparecer: confira o resumo do dia e tente de novo.

6. Desfaça tudo que mudou sozinho desde um dia.
- Faça: `zylos-cli evolucao desfazer --desde <dia>`
- Deve aparecer: a confirmação de que as mudanças desde o dia foram desfeitas.
- Se não aparecer: confira o dia digitado e tente de novo.

7. Confira o resultado.
- Faça: `zylos-cli evolucao historico`
- Deve aparecer: os commits novos de desfazer no topo do histórico.
- Se não aparecer: pare e peça ajuda, conforme a seção 6.

## 4. Validação
- O histórico mostra os commits de desfazer.
- O resumo do dia mostra o que mudou sozinho.
- Nada foi apagado: o que saiu de uma camada foi para `arquivo/`.

## 5. Como voltar atrás
O desfazer cria um commit novo. Para voltar, desfaça esse commit.
- Faça: `zylos-cli evolucao desfazer <commit>`
Use o número do commit de desfazer que apareceu no histórico.

## 6. Quando parar e pedir ajuda
- O comando não mostra nada.
- O gateway não está rodando.
- Você não sabe qual commit desfazer.
- A mudança que você quer desfazer não aparece no histórico.
- Você quer apagar algo. O código não oferece um comando para isso.

## 7. Itens cobertos
- 33.1 — Crate `zylos-evolucao` e repositório de conhecimento versionado, cada mudança um commit com evidência no livro de evidências. ✅
- 33.7 — Aba Evolução no cockpit e resumo diário, com histórico e Desfazer. 🟡 Código pronto, ainda sem prova em uso real.
- 33.8 — Orçamento diário de US$ 0,30 e níveis de autonomia. 🟡 Código pronto, ainda sem prova em uso real.

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](../runbooks/rb-zylos-evolucao.md)
