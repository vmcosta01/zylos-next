# POP — Abrir projeto e acompanhar (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-projetos.md / **Público:** a pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Abrir um projeto no zylos e acompanhar o trabalho dele.
O projeto é uma empresa com chat, vista pelo jeito de trabalhar dos projetos.
A pessoa conversa com o coordenador no chat do projeto.
Pergunta rápida o coordenador responde sozinho.
Trabalho de verdade vira uma conversa, com estado e checklist.

## 2. Pré-condições
- [ ] O gateway está rodando em 127.0.0.1:3000.
- [ ] O projeto já existe.
- [ ] A pessoa está logada no cockpit web, no app desktop ou no app de celular.
- [ ] O projeto tem um coordenador.

## 3. Procedimento
1. Abra o cockpit web, o app desktop ou o app de celular.
Deve aparecer a aba Projetos.
Se a aba não aparecer, pare e peça ajuda.
2. Abra o projeto na aba Projetos.
Ao abrir, o painel avisa o gateway que a pessoa voltou.
Deve aparecer o resumo do que aconteceu enquanto ela estava fora.
Se o resumo não aparecer, o projeto pode não ter avisos guardados.
3. Escreva no chat principal do projeto.
O coordenador acorda por evento quando a pessoa escreve no chat principal.
Pergunta rápida o coordenador responde sozinho, sem abrir conversa.
Se a resposta não vier, espere um pouco e escreva de novo.
4. Para trabalho de verdade, peça ao coordenador para abrir uma conversa.
O coordenador abre a conversa sem esperar e volta na hora.
A conversa aparece na barra de conversas, ordenada por estado.
Se a conversa não aparecer, espere um pouco e olhe a barra de conversas de novo.
5. Acompanhe a conversa na barra de conversas.
A barra mostra o checklist com o progresso, por exemplo x/y.
Os estados são: trabalhando, precisa de você, pronta para revisão, concluída, falhou e parada.
Se o estado for precisa de você, vá ao passo 6.
Se o estado for falhou, vá ao passo 7.
6. Quando um cartão de decisão aparecer, escolha uma opção.
O cartão tem uma opção recomendada.
A escolha responde a execução.
Se o cartão não aparecer, olhe a lista de projetos com o selo precisa de você.
7. Se a conversa falhar ou travar, use Parar ou Retomar.
Parar lembra em 1 h.
Retomar continua a conversa.
Se a conversa não voltar, peça ao coordenador para abrir outra conversa.
8. Ao voltar ao projeto depois de um tempo fora, leia o resumo de quem está fora.
O resumo junta os avisos que esperaram na fila.
Se o resumo não aparecer, o projeto pode não ter avisos guardados.

## 4. Validação
- A conversa aparece na barra de conversas.
- O checklist mostra o progresso da conversa.
- O estado da conversa muda quando o trabalho avança.
- Um cartão de decisão, quando aparece, tem uma opção recomendada.
- Ao voltar, o resumo de quem estava fora aparece.

## 5. Como voltar atrás
- O código não oferece um comando para isso.
- Para uma conversa parada, use Retomar.
- Para uma conversa que falhou, peça ao coordenador para abrir outra conversa.

## 6. Quando parar e pedir ajuda
- A aba Projetos não aparece.
- A conversa não aparece na barra depois de abrir.
- O cartão de decisão não aparece quando a pessoa espera por ele.
- O resumo de quem estava fora não aparece ao voltar.
- A conversa fica sem novidade por muito tempo.

## 7. Itens cobertos
- 31.1: Núcleo `zylos-empresa::projeto` (estados, checklist, chat, cartões, avisos e resumo, memória, lembretes)
- 31.2: API `/api/v1/projetos/:nome` com tenant (SSE vai com 31.3)
- 31.3: Ferramentas do coordenador e laço acordado por evento
- 31.4: Abrir conversa sem esperar; estado e checklist ligados à execução
- 31.5: Cartões com recomendação no `humano.perguntar`, caixa única e Telegram
- 31.6: Presença e resumo quando a pessoa está fora
- 31.7: Cockpit: aba Projetos com testes de navegador

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [Runbook: projetos com coordenador (zylos)](../runbooks/rb-zylos-projetos.md)
