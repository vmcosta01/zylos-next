# SOAR: Channel Data Loss Response

**Data:** 2026-12-15
**Trigger:** Perda detectada de dados de canais do cockpit (banco corrompido, tabelas vazias inesperadamente, erros sqlx persistentes)
**Severity:** Critical (a conversa da pessoa com os bots pelos canais fica indisponível)
**Auto-Remediation:** Partial (o gateway recria o banco e roda seed sozinho ao subir; mensagens já perdidas só voltam com backup)

Este procedimento é para UMA pessoa, que não programa, com o zylos-next rodando no PC Windows dela (gateway local em `127.0.0.1:3000`). O próprio agente zylos também pode executar os passos. Não existe equipe, plantão ou página de incidente: quem acompanha é você, pelo cockpit.

## Detection

### Sinais de Perda de Dados
1. **Tabelas vazias:** a lista de canais do cockpit aparece vazia logo depois do gateway subir.
2. **Erros sqlx persistentes:** erros repetidos do `zylos-channels` no log do gateway (mais de 10 por minuto).
3. **Integrity check falha:** `PRAGMA integrity_check` no banco de canais devolve algo diferente de `ok`.
4. **Cockpit sem canais:** a tela de canais mostra lista vazia mesmo com o gateway saudável.
5. **Arquivo DB ausente:** o arquivo do banco (`ZYLOS_CHANNELS_DB` ou, por padrão, `channels.db` dentro da pasta de dados do gateway, em `~/.zylos/`) não existe em disco.

### Como checar
Não existe ainda um comando do `zylos` para conferir o banco de canais. A checagem prática é por dentro do sistema:

- Abra o cockpit e veja a tela de canais: com o gateway saudável, a lista deve mostrar os canais padrão criados pelo `seed_defaults()` do `zylos-channels`.
- Pela rota do gateway: `curl http://127.0.0.1:3000/api/v1/channels` deve devolver JSON com os canais (não uma lista vazia nem erro).
- Se você tiver o utilitário `sqlite3` instalado no PC, pode rodar as consultas de leitura abaixo no arquivo do banco; elas são opcionais:

```sql
-- Verificar se o seed rodou
SELECT COUNT(*) FROM channels;

-- Verificar integridade
PRAGMA integrity_check;

-- Verificar consistência referencial
SELECT COUNT(*) FROM channel_messages
WHERE channel_id NOT IN (SELECT id FROM channels);
```

O que se espera ver: a primeira consulta devolve um número maior que zero (os canais padrão); `integrity_check` devolve uma linha com `ok`; a terceira devolve `0`. Sem o `sqlite3`, use o cockpit e a rota `/api/v1/channels` como sinal.

## Containment

1. **Parar o gateway** para não haver mais writes num banco ruim:
- Comando: `scripts/zylos-stop.sh`
- Esperado: o processo do `zylos-gateway` para. Atenção: o `zylos-daemon` monitora `GET /api/v1/health` e reinicia o gateway quando ele cai. Se o gateway voltar sozinho, pare o daemon também (veja se o `zylos-stop.sh` da sua instalação já encerra os dois; se não encerrar, encerre o processo do daemon manualmente pelo Gerenciador de Tarefas antes de trabalhar no banco).
2. **Modo read-only do pool de canais:** não existe ainda. O containment hoje é parar o gateway.
3. **Aviso de indisponibilidade:** não existe alerta externo automático (não há Slack nem PagerDuty nesta instalação). O aviso é o próprio cockpit: as telas de canais ficam vazias e as rotas do gateway respondem erro. Se você usa os vínculos de Discord/WhatsApp, avise por lá com uma mensagem sua.

## Remediation

### Cenário A: DB Corrompido
Restaure o backup mais recente, com o gateway (e o daemon) parados:
- Comando: `zylos-gateway dados restaurar <arquivo.zip> --sim` (o arquivo vem de `~/.zylos/backups/`)
- Esperado: o manifesto do backup é conferido, a pasta atual vai para `<pasta>.antes-<data>` e o backup é extraído. Depois suba o gateway com `scripts/zylos-start.sh`.

### Cenário B: Tabelas Vazias
O `ChannelsStore` roda migrations e o `seed_defaults()` (idempotente) quando o gateway sobe. Na maioria das vezes basta reiniciar:
- Comando: `scripts/zylos-start.sh`
- Esperado: `GET http://127.0.0.1:3000/api/v1/health` devolve `ok` e `GET http://127.0.0.1:3000/api/v1/channels` devolve os canais padrão do seed.

### Cenário C: Perda de Mensagens
Mensagens não voltam sem backup. Restaure o backup mais recente:
- Comando: `zylos-gateway dados restaurar <arquivo.zip> --sim` (com o gateway parado)
- Verifique a integridade depois (seção Detection) e suba o gateway.

### Cenário D: Arquivo Ausente
O gateway recria sozinho: o store abre o banco com `create_if_missing`, roda as migrações próprias do crate `zylos-channels` (`run_migrations`, dentro do `ChannelsStore`) e o seed de canais padrão. Nada a fazer além de subir o gateway e conferir a lista de canais.

## Recovery Verification

1. Saúde do gateway:
- Comando: `curl http://127.0.0.1:3000/api/v1/health`
- Esperado: `ok`.
2. Lista de canais:
- Comando: `curl http://127.0.0.1:3000/api/v1/channels`
- Esperado: JSON com os canais padrão do `seed_defaults()` (a lista não pode vir vazia), cada um com `member_count`.
3. Entrar em um canal (opcional; é uma verificação de escrita, pode pular):
- Comando: `curl -X POST http://127.0.0.1:3000/api/v1/channels/<id>/join -H "Content-Type: application/json" -d "{\"user_id\":\"eu\"}"`
- Esperado: o membro criado (JSON com `channel_id`, `user_id`, `joined_at`). O POST precisa desse corpo com `user_id` (é o nome de quem entra no canal; pode ser qualquer texto seu).
- Sair do canal: não existe ainda uma rota HTTP para isso (o método `leave_channel` existe no `ChannelsStore`, mas não está exposto no gateway). Se quiser tirar o usuário de teste, restaure de um backup ou ignore o membro criado neste passo.
4. Enviar mensagem por rota REST: **não existe ainda** uma rota do gateway para enviar mensagem de canal por HTTP. Verifique o envio pelo cockpit: abra um canal e mande uma mensagem; ela deve aparecer e continuar após recarregar a página (persistência no SQLite).

## Post-Incident

1. Fazer um backup novo logo depois de resolver:
- Comando: `zylos-gateway dados backup`
- Esperado: um `.zip` em `~/.zylos/backups/zylos-<AAAAMMDD-HHMMSS>.zip` com o `manifesto.json`.
2. Anotar a causa raiz (o que corrompeu ou apagou o banco) num documento seu em `docs/soar/`. A auditoria do gateway (`GET /api/v1/auditoria`) registra ações de acesso e decisão, não falhas de banco.
3. Conferir que os backups estavam sendo feitos (o zip mais recente é de hoje ou de ontem).
4. Se o procedimento foi insuficiente, corrigir este documento e o runbook pareado.

## Prevenção

- **Backups regulares:** rodar `zylos-gateway dados backup` todo dia (o backup copia cada banco com `VACUUM INTO`, incluindo o banco de canais). Agendar pelo fluxo/agenda do próprio zylos.
- **Integrity check periódico:** se você tiver o `sqlite3` instalado, rodar `PRAGMA integrity_check` no banco de canais de vez em quando; não existe ainda um comando do zylos para isso.
- **Guardar o backup com cuidado:** o `.zip` leva o `cofre.senha`; sem ele o cofre não abre depois de restaurar.
- **Alertas proativos de erro:** não existe ainda um alerta automático de erros sqlx; a detecção hoje é pela tela vazia do cockpit e pela rota `/api/v1/channels`.

## Componentes

- `crates/zylos-channels/src/store.rs` — `ChannelsStore`: migrações próprias (`run_migrations`), `seed_defaults`, `list_channels`, `join_channel`, `leave_channel`.
- `crates/zylos-channels/src/models.rs` — `Channel`, `ChannelMessage`, `ChannelMember`, `ChannelResponse`.
- `apps/zylos-gateway/src/channels_api.rs` — rotas `/channels` do gateway.
- `apps/zylos-gateway/src/backup.rs` — `zylos-gateway dados backup` e `dados restaurar`.
- `apps/zylos-daemon` — daemon que mantém o gateway vivo (monitora `/api/v1/health`).
- `scripts/zylos-start.sh`, `scripts/zylos-stop.sh` — subir e parar o gateway.

Arquivo final corrigido: removi a referência à rota inexistente `/channels/:id/leave` (marcada como "não existe ainda", com o método `leave_channel` citado apenas no store), corrigi o Cenário D para atribuir as migrações ao próprio crate `zylos-channels` em vez de `zylos-migracoes`, e detalhei o passo 3 da verificação de recuperação com o corpo JSON exigido pelo POST do join, marcado como verificação opcional de escrita. A referência solta ao `zylos-migracoes` também saiu da seção Componentes.

## Ver também

- [POT-001: Evolução de Schema do zylos-channels](../../playbooks/pot-channels-schema-evolution.md)
