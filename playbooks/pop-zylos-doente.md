# POP: o zylos avisou que está com problema

**Versão:** 1.0 · **Data:** 2027-01-01 · **Tempo:** 5 minutos · **Público:** quem recebeu o aviso no Telegram ou no painel · **Itens:** 100.3, 100.4

## Objetivo

Ler o aviso do agente que cuida do zylos, saber quando ele reinicia sozinho, decidir quando ele pergunta e saber o que fazer quando reiniciar não resolve.

## Antes de começar

- O aviso traz a causa provável, a prova e o que fazer. Ele não repete o mesmo problema antes de 24 horas.
- A única coisa que ele faz no sistema é reiniciar o zylos. Se algo travou, reinicia sozinho, no máximo 2 vezes em 24 horas, com 1 hora entre elas. Nos outros casos, pergunta antes.
- Travou quer dizer: o zylos parou por alguns instantes 3 vezes ou mais desde a conferência anterior, um arquivo de dados ficou preso 3 vezes em 30 minutos, ou uma rotina parou de rodar.

## Procedimento

1. **Leia a causa no aviso.** "Causa ainda não identificada" quer dizer que os registros não bastaram; o bot investigador manda em seguida um palpite.
2. **Chegou "O zylos travou, e eu o reiniciei sozinho"?** Ele já voltou e retomou as tarefas em andamento. Confira com o passo 5.
3. **Apareceu o pedido "Reiniciar o zylos agora?"** Responda pelo Telegram ou nas Aprovações do painel.
   - **Sim:** ele sai do ar por alguns segundos e as tarefas em andamento são retomadas.
   - **Não, ou sem resposta em 1 hora:** nada acontece.
4. **Não apareceu nenhum dos dois:** reiniciar não ajudaria. Siga a tabela.

| Causa no aviso | O que fazer |
|---|---|
| Disco cheio | Libere espaço; depois confira a [cópia de segurança](../runbooks/backup-restore.md) |
| Chave recusada por um serviço | Troque a chave em Preferências, Provedores e chaves |
| Limite de uso acabou | Espere renovar ou escolha outro modelo |
| Internet ou serviço sem resposta | Confira a internet; se só um serviço falha, espere |
| Falta memória, ou computador sem fôlego | Feche programas pesados |
| Um arquivo de dados não abre | [Volte a cópia de segurança](../runbooks/backup-restore.md) |
| Uma parte do zylos está com problema | `zylos-cli doutor` diz qual e por quê |
| Cópia de segurança parou | Rode `zylos-gateway dados backup` e leia o erro |

5. **Espere 10 minutos**, o intervalo da conferência, e rode `zylos-cli doutor`.

## Como saber que terminou

- [ ] `zylos-cli doutor` não aponta erro.
- [ ] Um bot responde a uma pergunta simples.

## Se der errado

- **O zylos não voltou depois de reiniciar:** abra o app de novo; quem usa o serviço roda `zylos-daemon iniciar`. Se ainda não voltar, rode `zylos-cli doutor` e guarde o que ele disser. Quem o levanta é o daemon ou o app; aberto direto no terminal, ele nem
  oferece reiniciar.
- **O mesmo problema voltou:** depois de 2 reinícios no dia o agente passa a perguntar, porque reiniciar não está resolvendo. Não reinicie em laço. Anote no [relatório pós-incidente](modelo-pos-incidente.md) e mande a um bot o laudo do incidente.
- **Avisos demais:** se também instalou o playbook `soar-alerta-de-saude`, desligue-o: ele avisa dos mesmos incidentes.
- **Desligar o agente:** `ZYLOS_AIOPS=0` e reinicie.

## Ver também

- [Modelo: relatório pós-incidente](modelo-pos-incidente.md)
- [POP — Investigação de Alertas do Sentinel](pop-sentinel-alert-investigation.md)
- [Runbook: cópia de segurança e volta dos dados do zylos](../runbooks/backup-restore.md)
- [Runbook: Sentinel do zylos — AIOps e detecção de anomalias](../runbooks/sentinel-aiops.md)
- [Playbook: Resposta a Anomalias AIOps — Sentinel](aiops-anomaly-response.md)
