# POP — Criar um projeto e achar arquivos, agendadas e conversas arquivadas (Procedimento Operacional Padrão)

**Versão:** 1.1
**Data:** 2026-12-26
**Itens do plano:** 31.10 (biblioteca), 31.11 (agendadas), 31.12 (arquivadas), 31.13 (projeto novo)
**Referência:** [`docs/empresa.md`](../docs/empresa.md)
**Público:** quem usa o zylos sem programar, e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 5 minutos

## Objetivo
Usar as quatro partes da tela Projetos: criar um projeto, ver os arquivos que ele produziu, ver o
que vai rodar sozinho e tirar da vista as conversas que já acabaram.

## Pré-Condições
- [ ] O zylos está aberto e mostra **Online** no alto da tela.
- [ ] Existe um modelo padrão escolhido em **Preferências**; os bots do projeto novo usam esse modelo.

## Procedimento

### Passo 1: Criar o projeto (31.13)
1. Abra **Projetos** e clique em **Novo projeto**.
2. Escreva o nome e o que o projeto deve alcançar.
3. Marque quem trabalha nele. O coordenador entra sozinho.
4. Se quiser, abra **Mais opções**: quem coordena, limite de gasto por mês, instruções
   permanentes, pastas do computador e fuso horário.
5. Clique em **Criar projeto**.

**Resultado esperado:** o formulário fecha e o projeto aparece aberto, pronto para conversar.
**Se falhar:** a mensagem em vermelho diz o que corrigir. Nada é criado enquanto houver erro.
Se o aviso for que falta escolher o modelo, clique em **Escolher o modelo**: sem ele o projeto é
criado, mas ninguém trabalha.

### Passo 2: Achar um arquivo (31.10)
1. Com o projeto aberto, clique em **Biblioteca**.
2. Escreva parte do nome no filtro, se a lista for grande.
3. Clique no nome para baixar, ou em **De onde veio** para abrir a conversa que o entregou.

**Resultado esperado:** o arquivo mais novo aparece primeiro.
**Se falhar:** um arquivo sem origem foi posto na pasta sem passar por uma conversa. Espaço e
acento no nome são aceitos. Se um arquivo ficar de fora por causa do nome, a tela diz quantos:
renomeie sem sinais como `: * ?` e sem ponto ou espaço no fim.

### Passo 3: Ver o que está agendado (31.11)
1. Clique em **Agendadas**. A lista vai do que acontece primeiro ao último.
2. Para desistir de um retorno do coordenador, clique em **Cancelar** e depois em
   **Cancelar mesmo?**.

**Resultado esperado:** o retorno some da lista.
**Se falhar:** rotinas de cargo, fluxos e gatilhos não têm botão aqui. Eles se desligam onde
foram criados. Os gatilhos só aparecem para quem administra a instalação.

### Passo 4: Arquivar uma conversa (31.12)
1. Abra a conversa e clique em **Arquivar**. O botão só aparece quando ela já parou.
2. Para rever as arquivadas, marque **Arquivadas** acima da lista de conversas.

**Resultado esperado:** a conversa sai da lista, sem perder mensagens nem arquivos. O coordenador
também deixa de vê-la, a não ser que você peça as arquivadas.

## Validação Pós-Execução
- [ ] O projeto novo aparece na lista de Projetos.
- [ ] A caixa **Arquivadas** mostra a quantidade certa.

## Rollback
- **Arquivou por engano:** marque **Arquivadas**, abra a conversa e clique em **Desarquivar**. Ela
  volta com o estado que tinha.
- **Cancelou um retorno por engano:** peça ao coordenador, no chat do projeto, para marcar de novo.
- **Criou um projeto por engano:** a tela ainda não tem botão de apagar. Quem administra usa
  `DELETE /api/v1/empresas/<nome>`. Os bots instalados continuam disponíveis em **Agentes**.

## Quando NÃO Usar Este POP
- Para dar o trabalho por encerrado, use **Concluir**. Arquivar só organiza a lista.

## Ver também

- [Runbook: projetos com coordenador (zylos)](../runbooks/rb-zylos-projetos.md)
