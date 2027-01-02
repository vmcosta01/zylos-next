# POP — Ajustes automáticos do zylos (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-25
**Público:** a pessoa dona do zylos e o próprio agente zylos
**Tempo Estimado:** 5 minutos

---

## 1. Objetivo

Ligar e ajustar, pela tela, a cópia de segurança automática, o resumo da manhã, as perguntas e o plano antes de começar e as respostas diretas.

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

### Perguntas e plano antes de começar

- [ ] Escolha quando o bot pergunta, mostra um plano curto e espera o seu sim: em todo trabalho complexo (de fábrica), só nos bots que programam, ou nunca.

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
- [ ] Para voltar ao padrão: cópia ligada, a cada 24 horas, guardando as 7 mais novas; perguntas e plano em todo trabalho complexo; respostas diretas desligadas.

---

Fim do POP.

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](../runbooks/rb-zylos-evolucao.md)
