# POP — Política de Retenção de Analytics (Procedimento Operacional Padrão)

**Versão:** 1.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/pb-analytics-preset-reports.md`](./pb-analytics-preset-reports.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-observabilidade.md`](../runbooks/rb-zylos-observabilidade.md)
**Público:** a própria pessoa dona do zylos e o agente zylos que executa o procedimento
**Tempo Estimado:** 15-30 minutos
**Fase:** 11.10 (Analytics Dashboard)
**Crate:** `crates/zylos-analytics`

## Objetivo

Padronizar a conferência e o ajuste da política de retenção do banco de analytics (`ZYLOS_ANALYTICS_DB`, por padrão em `~/.zylos/`), que arquiva eventos com mais de 30 dias (`events_archive`), apaga com mais de 90 dias e roda automaticamente a cada 6 horas dentro do gateway.

## Pré-Condições

- [ ] O gateway está no ar (`curl -s http://127.0.0.1:3000/ok` responde) ou você vai pará-lo no passo 2.
- [ ] Você sabe onde fica o banco: caminho definido em `ZYLOS_ANALYTICS_DB` (se a variável não estiver definida, use o caminho que o gateway usa por padrão e confirme pela data de modificação do arquivo).
- [ ] Espaço livre em disco suficiente para uma cópia do banco (o backup no passo 3 duplica o arquivo temporariamente).
- [ ] Nenhuma execução de fluxo ou bot rodando no momento (a retenção segura o lock do banco).
- [ ] Rust instalado, para rodar `cargo test -p zylos-analytics` na validação.

**Regra:** se qualquer pré-condição não for atendida, não inicie. Resolva antes ou cancele o procedimento.

## Procedimento

### Passo 1: Conferir a política atual (2 minutos)

A política vive em código (`crates/zylos-analytics/src/retention.rs`): `archive_after_days` = 30, `delete_after_days` = 90 (a variável `ZYLOS_ANALYTICS_RETENTION_DAYS` sobrescreve o apagamento). A rota para ler/aplicar a política em tempo de execução (`/analytics/retention`) **não existe ainda** no gateway; as rotas de analytics disponíveis hoje são `/analytics/summary`, `/analytics/events`, `/analytics/timeseries`, `/analytics/breakdown`, `/analytics/heatmap`, `/analytics/dimensions`, `/analytics/reports` e `/analytics/export`.

```bash
echo "DB: $ZYLOS_ANALYTICS_DB"
echo "RETENCAO: $ZYLOS_ANALYTICS_RETENTION_DAYS"
curl -s "http://127.0.0.1:3000/analytics/summary" | head -c 300
```

**Output esperado:** os valores das duas variáveis (ou vazias = padrão de código: arquivar >30d, apagar >90d) e um JSON de resumo do analytics, provando que o banco está legível.
**Se falhar:** veja § Rollback não se aplica aqui; se o `/analytics/summary` não responder, o gateway não está no ar — rode `scripts/zylos-start.sh` e repita o passo.

### Passo 2: Parar o gateway antes de mexer no banco (2 minutos)

```bash
scripts/zylos-stop.sh
```

**Output esperado:** o processo do gateway termina; `curl -s http://127.0.0.1:3000/ok` não responde mais.
**Se falhar:** aguarde alguns segundos e repita; o daemon (`apps/zylos-daemon`) pode reiniciar o gateway automaticamente — nesse caso, rode o script novamente até o `/ok` parar de responder.

### Passo 3: Backup do banco antes de reduzir a retenção (2 minutos)

Apagar eventos é irreversível. Antes de baixar `delete_after_days` (via `ZYLOS_ANALYTICS_RETENTION_DAYS`), copie o banco:

```bash
cp "$ZYLOS_ANALYTICS_DB" "$ZYLOS_ANALYTICS_DB.bak-retention"
ls -lh "$ZYLOS_ANALYTICS_DB"*
```

Se a variável não estiver definida, substitua pelo caminho real do banco conferido no passo 1.

**Output esperado:** o arquivo original e o `.bak-retention` listados, com tamanhos parecidos.
**Se falher:** disco cheio ou caminho errado — libere espaço ou corrija o caminho e repita. Não continue sem backup.

### Passo 4: Ajustar a política pela variável de ambiente (3 minutos)

Não existe rota HTTP nem comando de CLI para mudar a política em tempo de execução (não existe ainda). O ajuste é pela variável `ZYLOS_ANALYTICS_RETENTION_DAYS` (dias para apagar; o arquivamento continua no padrão de 30 dias do código). Defina-a no ambiente em que o gateway é iniciado, por exemplo:

```bash
export ZYLOS_ANALYTICS_RETENTION_DAYS=60
```

**Output esperado:** nenhum (comando silencioso); confirme com `echo $ZYLOS_ANALYTICS_RETENTION_DAYS`.
**Se falhar:** valor não numérico faz o gateway ignorar a variável e usar o padrão de 90 dias do código.

### Passo 5: Reiniciar o gateway com a nova política (2 minutos)

```bash
scripts/zylos-start.sh
curl -s "http://127.0.0.1:3000/ok"
```

**Output esperado:** o `/ok` responde e o daemon volta a monitorar `GET /api/v1/health`. A partir daqui o gateway aplica a retenção sozinho a cada 6 horas.
**Se falhar:** consulte o log do gateway/daemon e, se necessário, volte a variável e reinicie (§ Rollback).

## Validação Pós-Execução

- [ ] `curl -s http://127.0.0.1:3000/ok` responde.
- [ ] `curl -s "http://127.0.0.1:3000/analytics/summary"` retorna JSON com dados do período esperado.
- [ ] `cargo test -p zylos-analytics retention` passa (inclui o caso de eventos com mais de 90 dias apagados).
- [ ] O arquivo do banco não cresceu além do esperado após a primeira janela de 6 horas do gateway.

## Rollback

**Quando acionar:** o gateway não volta a responder após o passo 5, o analytics retorna erro, ou você mudou de ideia sobre o prazo de apagamento.

1. Pare o gateway: `scripts/zylos-stop.sh`.
2. Restaure o banco do passo 3 (se ele foi alterado ou corrompido):
```bash
cp "$ZYLOS_ANALYTICS_DB.bak-retention" "$ZYLOS_ANALYTICS_DB"
```
3. Remova a variável de ambiente para voltar ao padrão de código (apagar >90 dias): `unset ZYLOS_ANALYTICS_RETENTION_DAYS`.
4. Reinicie: `scripts/zylos-start.sh`.
5. Valide: `curl -s http://127.0.0.1:3000/ok` e `curl -s "http://127.0.0.1:3000/analytics/summary"` respondem normalmente.
6. Apague o backup só depois de confirmar que tudo funciona.

**Notificação:** como o sistema é de uso pessoal, registre o ocorrido no seu caderno de decisões (não existe um canal de plantão).

## Quando NÃO Usar Este POP

- Dúvida sobre interpretação dos números do dashboard (taxa de sucesso, latência, custo) → use o crate `crates/zylos-analytics` (`/analytics/summary`, `/analytics/timeseries`, `/analytics/reports`) e os relatórios preset, não mexa na retenção.
- Backup e restauração gerais do sistema → veja [`playbooks/pop-backup-restore.md`](./pop-backup-restore.md) e [`runbooks/backup-restore.md`](../runbooks/backup-restore.md); faça cópia manual dos bancos antes de qualquer operação destrutiva.
- Criar relatórios ou exportar CSV/PDF → use as rotas `/analytics/export` e `/analytics/reports`, veja [`playbooks/pop-analytics-export.md`](./pop-analytics-export.md); este POP não trata de exportação.
- Limpar outros bancos (memória, execuções, evidências) → este POP cobre apenas `ZYLOS_ANALYTICS_DB`.

## Ver também

- [POP — Construir Filtros de Analytics (Procedimento Operacional Padrão)](pop-analytics-filter-builder.md)
