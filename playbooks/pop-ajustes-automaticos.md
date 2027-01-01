# POP — Ajustes automáticos do zylos (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-25
**Público:** a pessoa dona do zylos e o próprio agente zylos
**Tempo Estimado:** 5 minutos

---

## 1. Objetivo

Ligar e ajustar, pela tela, a cópia de segurança automática, o resumo da manhã, o resumo antes de tarefa grande e as respostas diretas.

## 2. Antes de começar

- [ ] O zylos está no ar.
- [ ] Você sabe se o sistema tem `ZYLOS_BACKUP_A_CADA_HORAS`, `ZYLOS_RESUMO_MANHA` ou `ZYLOS_RESUMO_ANTES`. Se tiver, a variável manda e a tela avisa.

## 3. Passos pela tela

Abra Preferências > Ajustes automáticos.

### Cópia de segurança automática

- [ ] Deixe ligada. De fábrica ela vem ligada, a cada 24 horas, guardando as 7 mais novas.
- [ ] Para mudar: escolha "Ligar", horas de 1 a 720 e quantas guardar, de 1 a 100.
- [ ] A tela mostra a última cópia.

### Resumo da manhã

- [ ] Ligue o resumo da manhã e escolha a hora.

### Resumo antes de tarefa grande

- [ ] Escolha quando o bot precisa mostrar um resumo simples e esperar o seu sim antes de uma tarefa grande: só nos bots que programam (de fábrica), em todos os bots, ou nunca.

### Respostas diretas

- [ ] Marque "Respostas diretas" para o zylos começar pela resposta, sem saudação nem despedida, no chat e nos canais.
- [ ] Desligada de fábrica.

## 4. Como conferir

- [ ] A tela mostra a última cópia de segurança.
- [ ] A tela mostra a hora do resumo da manhã.
- [ ] Com "Respostas diretas" ligada, a resposta começa direto, sem saudação nem despedida.

## 5. Se der errado

- [ ] Se a tela avisar que uma variável manda, mude a variável no sistema.
- [ ] Cópia que falha no meio é apagada e não conta como cópia. Faça uma nova cópia manual, fora da pasta de dados.

## 6. Como voltar atrás

- [ ] Desligue a cópia de segurança automática, o resumo da manhã ou as respostas diretas na mesma tela.
- [ ] Para voltar ao padrão: cópia ligada, a cada 24 horas, guardando as 7 mais novas; resumo antes de tarefa grande só nos bots que programam; respostas diretas desligadas.

---

Fim do POP.

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](../runbooks/rb-zylos-evolucao.md)
