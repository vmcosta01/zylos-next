# POP — Abrir sala e convidar (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-sala-reuniao.md / **Público:** dono do sistema e agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Abrir uma sala de reunião no zylos e convidar pessoas para entrar.
A sala fica no navegador, pela página da sala.
A mídia vai direto entre os navegadores, até 8 pessoas.
O gateway só repassa a sinalização, e só entre quem foi aprovado.

## 2. Pré-condições
- [ ] O gateway está rodando.
- [ ] Você está logado no cockpit.
- [ ] Você tem o link da sala, com o convite no fragmento `#convite=`.
- [ ] O navegador permite câmera e microfone na página da sala.

## 3. Procedimento
1. Abra olink da sala no navegador: `/sala/<id>#convite=<token>`.
O que deve aparecer: a página da sala, pedindo seu nome.
Se não aparecer: confira se o link está completo, com o convite.
2. Digite seu nome e libere câmera e microfone.
O que deve aparecer: a sala de espera, se o convite não for do dono.
Se não aparecer: libere câmera e microfone de novo na página da sala.
3. Aguarde a aprovação do dono.
O que deve aparecer: a chamada, com a mídia dos outros.
 Se não aparecer: espere o dono aprovar. Quem espera não recebe mídia.
4. Para convidar outra pessoa, crie um convite novo com `POST /api/v1/salas/:id/convites`, com login.
O que deve aparecer: o link do convite, pronto para copiar.
Se não aparecer: confira se você está logado.
5. Envie o link do convite para a pessoa.
O que deve aparecer: a pessoa abre a página da sala e digita o nome.
Se não aparecer: confira se o link está completo, com o convite.
6. Aprove a pessoa na sala de espera.
O que deve aparecer: a pessoa entra na chamada.
Se não aparecer: confira se a pessoa já está na sala de espera.

## 4. Validação
- A pessoa aprovada entra na chamada.
- A mídia aparece nos dois lados.
- Quem ainda espera não recebe mídia.
- A câmera e o microfone funcionam na página da sala.

## 5. Como voltar atrás
- Saia da sala pelo navegador.
- Para tirar uma pessoa, o dono a remove da chamada.
- O código não oferece um comando para fechar a sala.

## 6. Quando parar e pedir ajuda
- A página da sala não abre.
- A pessoa não aparece na sala de espera.
- A câmera ou o microfone não liberam.
- A mídia não chega depois da aprovação.

## 7. Itens cobertos
- 49.1: Liberar câmera e microfone só na rota da sala
- 49.3: Convites fortes, de uso limitado, com validade
- 49.4: Sinalização no gateway, página da sala, sala de espera e aprovação do dono

## Ver também

- [Runbook: sala de reunião própria, cifragem, visitantes (zylos)](../runbooks/rb-zylos-sala-reuniao.md)
