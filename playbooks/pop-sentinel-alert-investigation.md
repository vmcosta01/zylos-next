# POP — Investigação de Alertas do Sentinel (Procedimento Operacional Padrão)

**Versão:** 2.3
**Data:** 2027-01-01
**Playbook Relacionado:** [`aiops-anomaly-response.md`](./aiops-anomaly-response.md)
**Runbook Relacionado:** [`runbooks/sentinel-aiops.md`](../runbooks/sentinel-aiops.md)
**Público:** a pessoa dona da instalação (que não programa) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 5-15 minutos

## 1. Objetivo

Padronizar o que fazer quando o Sentinel (`crates/zylos-sentinel`) detecta algo anormal: ver as métricas, ler o registro de incidentes, decidir a remediação proposta e deixar tudo anotado no livro de evidências. Este POP vale para o sistema de UMA pessoa rodando no PC Windows dela: gateway local em `127.0.0.1:3000`, sem equipe, sem plantão, sem Grafana, sem PagerDuty e sem Slack.

## 2. Pré-Condições

- [ ] O gateway está de pé: `curl -sf http://127.0.0.1:3000/api/v1/health` devolve `ok`. Se não estiver, suba-o pelo `zylos-daemon` (ele sobe o `zylos-gateway`, monitora o health e reinicia sozinho; ver o runbook do daemon)
- [ ] A CLI está instalada e no `PATH` (`zylos-cli --help` mostra os subcomandos)
- [ ] Se o gateway exigir login (`ZYLOS_AUTH_SECRET` configurado), você tem um token: o token vem de `--token`, de `ZYLOS_TOKEN` ou de `POST /api/v1/auth/login`. Neste POP, todo comando com `<token>` no cabeçalho usa esse valor
- [ ] Você sabe onde a pasta de dados do zylos está: padrão `~/.zylos` (no Windows, `%USERPROFILE%\.zylos`), trocável por `ZYLOS_DADOS`

**Regra:** se o health não responde, este POP não serve — primeiro trate o gateway (pelo `zylos-daemon`) e volte aqui depois.

## 3. Procedimento

### Passo 1: Ver as métricas que o Sentinel coletou (1 min)
```bash
curl -sf -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/metrics
```
**Output esperado:** JSON com as métricas canônicas (`cpu_percent`, `memory_percent`, `latency_p95_ms`, `error_rate_percent`, `queue_depth`). Alguma pode vir ausente: a de CPU só aparece no segundo ciclo (o código não inventa valor).
**Se falhar:** 401/403 → confira se `<token>` é o token válido de `--token` ou `ZYLOS_TOKEN`. Conexão recusada → o gateway caiu; suba-o pelo `zylos-daemon` e recomece.

### Passo 2: Ver as estatísticas do Sentinel (1 min)
```bash
curl -sf -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/stats
```
**Output esperado:** contadores do scanner (ciclos de varredura, assinaturas de incidentes acompanhadas pelo limitador de taxa — o código permite no máximo 5 incidentes por hora por assinatura).
**Se falhar:** mesmo tratamento do passo 1.

### Passo 3: Listar remediações pendentes de decisão (2 min)
```bash
curl -sf -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/remediations
```
**Output esperado:** lista das propostas de remediação (ids no formato `rem-<n>`), cada uma com o estado (`pending`, `dry_run`, `executed`, `failed`, `rejected` ou `expired`), a regra que disparou e a ação proposta.
**O que observar:** no modo padrão (`auto`) o aviso sai sozinho; em `dry_run` a proposta só registra o que *seria* feito. Propostas destrutivas (reiniciar serviço, escalar réplicas) **sempre** exigem aprovação humana, mesmo que a regra YAML peça o contrário. Este é o comportamento esperado, não um defeito.

### Passo 4: Investigar no registro JSONL (2-5 min)
O Sentinel grava cada ciclo e cada incidente em `sentinel.jsonl`, append-only, uma linha JSON por evento (típicos: `scan_complete` e `incident`). Cada entrada tem timestamp RFC 3339, detector (`detector_id`), alvo mascarado (o código aplica `sanitize_for_output` e `privacy_hash` — 16 caracteres hex, nunca o dado cru), severidade, `reason` legível e a assinatura do incidente para agrupar repetições.

O caminho da pasta de saída é o `output_dir` da configuração do scanner (`SentinelConfig` no `crates/zylos-sentinel/src/lib.rs`); não existe variável de ambiente dedicada nem um local padrão documentado nos fatos (uma pasta própria do Sentinel configurável por ambiente não existe ainda). Se você não souber onde está, procure o arquivo `sentinel.jsonl` na pasta de dados do zylos com a busca do seu sistema.

**Output esperado:** linhas JSON do incidente com `signature` repetida (mesma causa raiz é agrupada) e `reason` legível.
**Se vazio:** o scanner pode estar no intervalo padrão de 120 segundos entre ciclos; espere e releia. Se nada aparecer depois de dois ciclos, siga para o passo 5 com o que você tem.

### Passo 5: Decidir a remediação (2 min)
Só se houver proposta `pending` no passo 3. Leia a ação proposta no cartão:

- **Falso alarme / nada a fazer:** rejeite a proposta:
```bash
curl -sf -X POST -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/remediations/rem-1/reject
```
- **A ação proposta faz sentido (ex.: reiniciar o serviço afetado):** aprove. As remediações destrutivas passam pelo gate HITL, então a decisão também aparece na caixa única de aprovações do zylos:
```bash
curl -sf -X POST -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/remediations/rem-1/approve
```
**Output esperado:** a proposta muda para `executed` (aprovada) ou `rejected`; o gate grava uma entrada de auditoria (`RemediationAuditEntry`) com o evento e o ator.
**Se falhar:** `4xx` com proposta expirada (`expired`) ou já decidida → liste de novo (`GET /api/v1/sentinel/remediations`, com o cabeçalho do passo 3) e trabalhe sobre a lista nova. A decisão também pode ser feita pelo cockpit: as remediações do Sentinel aparecem em `GET /api/v1/aprovacoes` e são decididas por `POST /api/v1/aprovacoes/:id/decidir`.

### Passo 6: Conferir a evidência e encerrar (1-2 min)
```bash
zylos-cli evidencias entradas
zylos-cli evidencias verificar
```
**Output esperado:** `entradas` mostra as entradas recentes do livro de evidências (com `--execucao <id>` você filtra por uma execução); `verificar` baixa o livro inteiro e confere a cadeia nesta máquina, devolvendo que a cadeia está íntegra.
**Se falhar:** `verificar` apontando quebra de cadeia é sinal sério — não continue operando normalmente; investigue o gateway (outro documento). Sem quebra, o POP termina aqui.

## 4. Validação Pós-Execução

- [ ] `GET /api/v1/sentinel/stats` responde e os contadores fazem sentido
- [ ] Nenhuma proposta de remediação ficou em `pending` sem decisão
- [ ] O `sentinel.jsonl` mostra o ciclo seguinte (`scan_complete`) sem o incidente repetido, ou com ele (o código só repete quando a causa continua — o limitador de taxa prende tempestade de alertas)
- [ ] `zylos-cli evidencias verificar` confirma a integridade do livro
- [ ] Se você ajustou algo (variável de ambiente do gateway, regra YAML), anote no que está seguindo antes de fechar

## 5. Rollback

**Quando acionar:** você aprovou uma remediação destrutiva (por exemplo, reiniciar o serviço) e o efeito foi ruim — o serviço ficou pior ou o gateway parou.

**Passos:**

1. Se o gateway caiu por causa da remediação executada, suba-o de novo pelo `zylos-daemon` (ele detecta o health fora do ar e reinicia o `zylos-gateway`):
```bash
curl -sf http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** `ok` (espere o intervalo de monitoração do daemon antes de desistir).

2. Não existe comando para "desaprovar" uma remediação já executada (`não existe ainda`). O que o código dá: as entradas de auditoria do gate ficam registradas (`approved`, `executed`, `failed`), então o histórico é recuperável — mas a ação em si precisa ser revertida manualmente por você (ex.: reconfigurar o que a ação mudou).

3. Se a regra YAML que gerou o alerta está errada, não deixe que ela reaprove: rejeite as próximas propostas dela pelo mesmo `reject` do passo 5 até editar ou remover a regra. A edição das regras YAML do Sentinel não tem rota no gateway (`não existe ainda`): a regra fica em arquivo YAML lido pelo `AlertRulesEngine` (`zylos_sentinel::alert_rules`), e editar o arquivo exige reiniciar o gateway.

4. Confirme o estado final:
```bash
curl -sf -H "Authorization: Bearer <token>" http://127.0.0.1:3000/api/v1/sentinel/remediations
```
**Output esperado:** nenhuma proposta pendente e o gateway respondendo no health.

## 6. Quando NÃO Usar Este POP

- **Aprovações do agente (não do Sentinel):** a caixa única de aprovações (`GET /api/v1/aprovacoes`, `POST /api/v1/aprovacoes/:id/decidir`) tem procedimento próprio; use este POP só para propostas de remediação do Sentinel.
- **Gateway fora do ar:** este POP pressupõe o health respondendo. Gateway morto é outro caso (o `zylos-daemon` e o runbook do gateway), não investigação de alerta.
- **Falso-sucesso de execução do agente:** a detecção de falso-sucesso vive em `crates/zylos-verification` (guardrails), não no Sentinel; não trate pelo caminho daqui.
- **Recalibração completa de baseline:** o detector é o `BaselineDetector` (Z-score) dentro de `crates/zylos-sentinel/src/metrics.rs`; não há comando de recalibração pela CLI ou rota (`não existe ainda`) — mexer nele é mudança de código, não operação.
- **Silenciar alertas por janela de tempo:** o cooldown é interno ao `AlertRulesEngine` por regra; não existe comando de silêncio ad hoc (`não existe ainda`).

## 7. Referências Cruzadas

- Código do Sentinel: `crates/zylos-sentinel` (`lib.rs`, `metrics.rs`, `alert_rules.rs`, `remediation.rs`)
- Rotas do gateway usadas aqui: `/api/v1/sentinel/metrics`, `/api/v1/sentinel/stats`, `/api/v1/sentinel/remediations`, `/api/v1/sentinel/remediations/:id/approve`, `/api/v1/sentinel/remediations/:id/reject`
- Caixa única de aprovações: `crates/zylos-approval` e `apps/zylos-gateway/src/approvals_api.rs` (`/api/v1/aprovacoes`)
- Livro de evidências: `crates/zylos-evidence-ledger` e a CLI (`apps/zylos-cli/src/evidencias.rs` — ações `entradas`, `verificar` e exportar)
- Runbooks relacionados: [`runbooks/sentinel-aiops.md`](../runbooks/sentinel-aiops.md), [`runbooks/zylos-daemon.md`](../runbooks/zylos-daemon.md), [`runbooks/evidence-ledger.md`](../runbooks/evidence-ledger.md)
- Playbook pai: [`playbooks/aiops-anomaly-response.md`](./aiops-anomaly-response.md)
- Diagnóstico geral da máquina (executores, bancos, ganchos): `zylos-cli doutor`

## Ver também
- [POP: o zylos avisou que está com problema](pop-zylos-doente.md)
