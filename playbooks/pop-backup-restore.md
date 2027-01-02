# POP — Backup e Restore dos Bancos SQLite do zylos (Procedimento Operacional Padrão)

**Versão:** 2.1
**Data:** 2026-12-15
**Playbook Relacionado:** `arquivo/operacao/playbooks/disaster-recovery.md`
**Runbook Relacionado:** `runbooks/backup-restore.md`
**Público:** a pessoa dona do zylos (sentada nesta máquina) e o próprio agente zylos, executando o procedimento
**Tempo Estimado:** 15-40 minutos (backup: 5-10 min, restore: 15-30 min)

---

## 1. Objetivo

Padronizar o backup e a restauração dos bancos SQLite do zylos (memória, execuções, canais, evidências e os demais stores), guardando cópias íntegras FORA da pasta de dados e conseguindo voltar a elas quando algo der errado.

## 2. Pré-Condições

- [ ] O gateway está no ar: `curl http://127.0.0.1:3000/api/v1/health` responde `ok`.
- [ ] Você sabe onde está a pasta de dados: por padrão `~/.zylos` (ou o caminho definido em `ZYLOS_DADOS`).
- [ ] Você sabe quais bancos existem: os caminhos vêm das variáveis `ZYLOS_MEMORY_DB`, `ZYLOS_EXECUCOES_DB`, `ZYLOS_ANALYTICS_DB`, `ZYLOS_CHANNELS_DB`, `ZYLOS_AUDITORIA_DB`, `ZYLOS_EVIDENCIAS_DB`, `ZYLOS_COFRE_DB`, `ZYLOS_GOALS_DB`, `ZYLOS_SWARM_DB`, `ZYLOS_SHIELD_DB`, `ZYLOS_CRDT_DB`, `ZYLOS_TOKENS_DB`, `ZYLOS_FAILURES_DB` e semelhantes (todas listadas em `fatos-codigo.md`).
- [ ] Há espaço em disco para uma segunda cópia da pasta de dados (`df -h ~` ou equivalente no Windows).
- [ ] A CLI está instalada e o `zylos doutor` roda nesta máquina.
- [ ] Há uma pasta de backup FORA da pasta de dados (ex.: `~/.zylos-backups`); o backup nunca vai para dentro de `~/.zylos`.

**Regra:** se qualquer pré-condição não for atendida, NÃO iniciar. Resolva a pré-condição primeiro. Não há plantão nem escalação: quem decide é você, sentada nesta máquina.

## 3. Procedimento de Backup

### Passo 1: Conferir a saúde dos bancos antes de copiar (3 min)
```bash
zylos doutor
```
**Output esperado:** o diagnóstico mostra cada banco conferido, sem erros apontados.
**Se falhar:** rode `zylos doutor curar` para consertar o que pode ser consertado; se o problema persistir, anote o que o `doutor` apontou e siga para o backup mesmo assim (a cópia preserva o estado atual, ruim ou bom).

### Passo 2: Parar o gateway para cópia consistente (2 min)
```bash
scripts/zylos-stop.sh
```
**Output esperado:** o processo do `zylos-gateway` encerra. Confirme com `curl http://127.0.0.1:3000/api/v1/health` — deve falhar a conexão.
**Se falhar:** use o encerramento limpo pela rota `POST /api/v1/sistema/encerrar` antes de copiar. Copiar os arquivos com o gateway rodando (especialmente em modo WAL) pode gerar cópia inconsistente.

### Passo 3: Copiar os arquivos dos bancos para FORA da pasta de dados (5-10 min)
```bash
mkdir -p ~/.zylos-backups
cp -r ~/.zylos ~/.zylos-backups/backup-2026-12-15
```
**Output esperado:** a pasta `~/.zylos-backups/backup-2026-12-15` criada, com os arquivos `.db` de cada store dentro.
**Se falhar:** confira o espaço em disco e as permissões da pasta, e repita. No Windows, use `xcopy %USERPROFILE%\.zylos %USERPROFILE%\.zylos-backups\backup-2026-12-15\ /E /H` (criando `%USERPROFILE%\.zylos-backups` antes).

Nota: a cópia de segurança automática vem ligada de fábrica, a cada 24 horas, guardando as 7 mais novas. Ela aparece na tela Preferências > Ajustes automáticos, que mostra a última cópia. Se o sistema tiver a variável `ZYLOS_BACKUP_A_CADA_HORAS`, ela manda e a tela avisa. Cópia que falha no meio é apagada e não conta como cópia. O procedimento manual acima continua valendo para guardar FORA da pasta de dados.

### Passo 4: Validar a cópia (3 min)
```bash
ZYLOS_EXECUCOES_DB=~/.zylos-backups/backup-2026-12-15/execucoes.db zylos execucao listar --limite 5
```
(ajuste o nome do arquivo de banco de execuções ao que existe na pasta copiada; sem `ZYLOS_EXECUCOES_DB`, o comando lê o banco original em `~/.zylos`.)
**Output esperado:** a lista das execuções mais recentes lida direto do banco copiado — prova que a cópia existe e é legível.
**Se falhar:** refaça o Passo 3.

### Passo 5: Reiniciar o gateway e registrar evidência (2 min)
```bash
scripts/zylos-start.sh
curl -s http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** `ok`.
**Se falhar:** rode `zylos doutor` e veja o que o gateway reporta em `GET /api/v1/health/detalhada`; se não subir, vá para § Rollback.

## 4. Procedimento de Restore

### Passo 1: Parar o gateway e o daemon (2 min)
```bash
scripts/zylos-stop.sh
```
**Output esperado:** gateway e daemon parados.
**Se falhar:** encerre pelo `POST /api/v1/sistema/encerrar` e, se o processo continuar, encerre o processo do `zylos-gateway` pelo gerenciador de tarefas.

### Passo 2: Restaurar os arquivos a partir do backup externo (5-15 min)
```bash
mv ~/.zylos ~/.zylos.broken
cp -r ~/.zylos-backups/backup-2026-12-15 ~/.zylos
```
**Output esperado:** a pasta `~/.zylos` volta a conter os bancos do backup (que está em `~/.zylos-backups`, fora da pasta movida); o estado ruim fica guardado em `~/.zylos.broken`.
**Se falhar:** confira que a pasta do backup existe em `~/.zylos-backups/backup-2026-12-15` antes de mover; nunca apague nem mova a pasta atual sem ter a cópia íntegra confirmada no Passo 4 do backup.

### Passo 3: Conferir os bancos restaurados (3 min)
```bash
zylos doutor
```
**Output esperado:** todos os bancos conferidos sem erros; migrações pendentes são aplicadas na abertura por `zylos-migracoes` (cada uma numa transação com a nova `user_version`, então um restore de versão antiga sobe sozinho).
**Se falhar:** rode `zylos doutor curar`; se persistir, vá para § Rollback.

### Passo 4: Subir e validar end-to-end (3 min)
```bash
scripts/zylos-start.sh
curl -s http://127.0.0.1:3000/api/v1/health
curl -s http://127.0.0.1:3000/api/v1/health/detalhada
```
**Output esperado:** `ok` na saúde simples e detalhe sem erro na saúde detalhada. Depois, rode um bot de prova: `zylos bot perguntar <nome> "teste"` — deve responder.
**Se falhar:** vá para § Rollback.

### Passo 5: Conferir o livro de evidências (2 min)
```bash
zylos evidencias verificar
```
**Output esperado:** a cadeia de evidências conferida nesta máquina sem quebras.
**Se falhar:** anote o resultado; a cadeia confere o livro restaurado contra a chave pública — divergência indica que o backup e o livro atual não são do mesmo trecho de história.

## 5. Validação Pós-Execução

- [ ] Backup: `~/.zylos-backups/backup-2026-12-15` existe e `zylos execucao listar` (com `ZYLOS_EXECUCOES_DB` apontando para a cópia) lê os dados dela.
- [ ] Restore: `zylos doutor` sem erros.
- [ ] `GET /api/v1/health` responde `ok` e `GET /api/v1/health/detalhada` não aponta falha.
- [ ] Um bot responde de verdade (`zylos bot perguntar`).
- [ ] `zylos evidencias verificar` confere a cadeia sem quebras.

## 6. Rollback

**Quando acionar:** o gateway não sobe após o restore, o `zylos doutor` aponta erro que o `curar` não resolve, ou o bot de prova não responde.

**Passos:**
1. Pare tudo: `scripts/zylos-stop.sh`.
2. Devolva o estado anterior ao restore (o backup externo continua intacto em `~/.zylos-backups`):
```bash
rm -rf ~/.zylos.antes-rollback
mv ~/.zylos ~/.zylos.antes-rollback
cp -r ~/.zylos-backups/backup-2026-12-15 ~/.zylos
```
3. Suba de novo: `scripts/zylos-start.sh`.
4. Valide: `curl -s http://127.0.0.1:3000/api/v1/health` (esperado: `ok`) e `zylos doutor` (esperado: sem erros).

**Validação pós-rollback:** os mesmos itens da § 5. Se o rollback também falhar, os dois estados do dia ficam guardados em `~/.zylos.broken` (estado ruim) e `~/.zylos.antes-rollback` (estado pós-restore), e a cópia original permanece em `~/.zylos-backups/backup-2026-12-15` — nenhuma cópia foi perdida; procure o commit do conhecimento (`zylos evolucao historico`) para entender o que mudou antes de tentar de novo.

## 7. Quando NÃO Usar Este POP

- **Um único banco com problema leve** → use `zylos doutor` e `zylos doutor curar`; não restore tudo por causa de um banco.
- **Conflito de arquivo ou lógica no repositório** → `arquivo/operacao/playbooks/disaster-recovery.md` não cobre isso; trate como regressão (`crates/zylos-regressao`) e caso hermético (`zylos evolucao minerar`).
- **Backup de configuração do código do repositório** → é git, não banco: commit e `cargo xtask deriva` cuidam disso.
- **Exportar evidências para auditoria** → use a rota `GET /api/v1/evidence/exportar` ou `zylos evidencias exportar`; não copie o banco à mão para isso.
- **Migração entre máquinas** → o script `scripts/migrate-production.sh` não é para o PC pessoal; o caminho é copiar a pasta de dados inteira (o que este POP já faz no backup) e restaurar na outra máquina.

## 8. Referências Cruzadas

- Componentes: `apps/zylos-gateway/src/backup.rs`, `apps/zylos-gateway/src/dados.rs`, `apps/zylos-cli/src/doutor.rs`, `apps/zylos-cli/src/execucao.rs`, `apps/zylos-cli/src/evidencias.rs`, `crates/zylos-migracoes`, `crates/zylos-memory-system`, `crates/zylos-evidence-ledger`, `scripts/zylos-start.sh`, `scripts/zylos-stop.sh`.
- Runbook do componente: `runbooks/backup-restore.md`.
- Playbook pai: `arquivo/operacao/playbooks/disaster-recovery.md`.
- Rotas usadas: `GET /api/v1/health`, `GET /api/v1/health/detalhada`, `POST /api/v1/sistema/encerrar`, `GET /api/v1/evidence/exportar`.
- Variáveis de ambiente citadas: `ZYLOS_DADOS`, `ZYLOS_EXECUCOES_DB`, `ZYLOS_MEMORY_DB`, `ZYLOS_ANALYTICS_DB`, `ZYLOS_CHANNELS_DB`, `ZYLOS_AUDITORIA_DB`, `ZYLOS_EVIDENCIAS_DB`, `ZYLOS_COFRE_DB`, `ZYLOS_GOALS_DB`, `ZYLOS_SWARM_DB`, `ZYLOS_SHIELD_DB`, `ZYLOS_CRDT_DB`, `ZYLOS_TOKENS_DB`, `ZYLOS_FAILURES_DB`.

## Ver também

- [POP — Política de Retenção de Analytics (Procedimento Operacional Padrão)](pop-analytics-retention-policy.md)
- [POP — Atualizar o App Desktop e Voltar à Versão Anterior (Procedimento Operacional Padrão)](pop-desktop-atualizacao.md)
- [POP — Trocar o Modelo de Embeddings e Reindexar Coleções (Procedimento Operacional Padrão)](pop-memoria-trocar-modelo-reindexar.md)
- [POP — Recuperação de Página Deletada em Spaces (Procedimento Operacional Padrão)](pop-space-page-recovery.md)
- [RB-zylos-audit-log: Runbook Operacional](../runbooks/rb-zylos-audit-log.md)
