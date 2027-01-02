# POP — Exportar o Audit Log (Procedimento Operacional Padrão)

**Versão:** 2.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-approval-gate-setup.md`](./pb-approval-gate-setup.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-audit-log.md`](../runbooks/rb-zylos-audit-log.md)
**Público:** A pessoa dona do zylos e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10-20 minutos

## Objetivo

Este POP padroniza como exportar as entradas do registro de auditoria de ações (crate `crates/zylos-audit-log`) para guardar ou conferir depois, usando o que o gateway expõe hoje.

## Pré-Condições

- [ ] O gateway está de pé: rode `curl -s http://127.0.0.1:3000/api/v1/health` e veja resposta de saúde (não vazia, sem erro).
- [ ] Você sabe onde fica o banco da auditoria: a variável `ZYLOS_AUDITORIA_DB` aponta o arquivo SQLite; se não estiver definida, o gateway usa o caminho padrão dele dentro de `~/.zylos/`.
- [ ] Pasta de destino do export existe e é só sua (por exemplo `~/.zylos/exports/`). Crie com `mkdir -p ~/.zylos/exports` se precisar.
- [ ] Se o gateway pede login, um token válido de `POST /auth/login` está em mãos.

Se qualquer pré-condição falhar, não comece: suba o gateway com o daemon ou o `zylos-start.sh` primeiro.

## Procedimento (Passos Numerados)

### Passo 1: Descobrir o que existe para exportar (2 minutos)

```bash
curl -s http://127.0.0.1:3000/auditoria
```

**Output esperado:** uma lista JSON das entradas de auditoria registradas (ação externa, hash dos argumentos, resultado, data). Se vier lista vazia, ainda não houve ação auditada — siga para o Passo 2 mesmo assim só se você esperava entradas; caso contrário, pare aqui.

**Se falhar:** confira se o gateway está na porta 3000 e se a rota é `/auditoria` (GET). Não existe rota de export dedicada hoje; a listagem é o caminho oficial.

### Passo 2: Salvar a listagem como arquivo JSON (2 minutos)

```bash
curl -s http://127.0.0.1:3000/auditoria -o ~/.zylos/exports/auditoria.json
```

**Output esperado:** o arquivo `auditoria.json` criado em `~/.zylos/exports/` com o mesmo conteúdo do Passo 1.

**Se falhar:** verifique permissão de escrita na pasta; rode `mkdir -p ~/.zylos/exports` e repita.

### Passo 3: Conferir a integridade do que foi salvo (3 minutos)

```bash
ls -la ~/.zylos/exports/auditoria.json
```

**Output esperado:** o arquivo tem tamanho maior que zero e a data de hoje.

**Se falhar:** refaça o Passo 2; se continuar vazio, veja § Rollback e registre o problema.

### Passo 4: Exportar as evidências ligadas, quando fizer sentido (5 minutos)

O livro de evidências (`crates/zylos-evidence-ledger`) tem um export próprio, com assinatura e raiz de Merkle. Se o objetivo é prova criptográfica e não só a listagem:

```bash
curl -s http://127.0.0.1:3000/evidence/exportar -o ~/.zylos/exports/evidencias.json
```

**Output esperado:** `evidencias.json` criado, com as entradas de evidência (append-only, assinadas).

**Se falhar:** confira a rota `/evidence/exportar` (GET) no gateway; esse é o único endpoint de export que existe hoje.

### Passo 5: Guardar com nome e data (2 minutos)

```bash
mv ~/.zylos/exports/auditoria.json ~/.zylos/exports/auditoria-20261215.json
```

**Output esperado:** o arquivo renomeado com a data no nome, pronto para ser guardado junto dos demais exports.

**Se falhar:** nada crítico; só garanta que o arquivo não foi sobrescrito por um export futuro sem antes renomear.

## Validação Pós-Execução

- [ ] `~/.zylos/exports/` contém o arquivo `auditoria-20261215.json` com conteúdo não vazio.
- [ ] O conteúdo do arquivo é JSON válido (a listagem de `GET /auditoria`).
- [ ] Nenhum campo de argumento em texto puro no export: por desenho do `zylos-audit-log`, os argumentos ficam só como hash, para não expor dado sensível.
- [ ] Se o Passo 4 rodou, `evidencias.json` também existe e não está vazio.
- [ ] O gateway continua respondendo: `curl -s http://127.0.0.1:3000/api/v1/health` retorna saúde normal.

## Rollback

Export é operação de leitura: nada no sistema é alterado. Rollback só se aplica ao arquivo gerado.

**Quando acionar:** o export saiu vazio, corrompido ou você salvou no lugar errado.

1. Apague o arquivo do export: `rm ~/.zylos/exports/auditoria-20261215.json`.
2. Refaça os passos 1 a 5 com a rota e o destino corretos.
3. Confirme no Passo 3 que o novo arquivo tem conteúdo.

**Validação pós-rollback:** a listagem do Passo 1 continua igual (a auditoria é append-only, nada se perde) e o novo arquivo passa na validação.

**Registro obrigatório:** se o rollback foi por export vazio com ações que deveriam estar lá, descreva o caso e registre no livro de evidências (`/evidence/entries`) para virar item de investigação.

## Quando NÃO Usar Este POP

- Investigar uma execução específica que deu errado → use o fluxo de regressão do crate `crates/zylos-regressao` e as rotas `/execucoes` e `/execucoes/:id/eventos`.
- Gerar prova criptográfica de um lote de evidências (Merkle + assinatura) → veja [`pop-evidence-ledger-query.md`](pop-evidencias-verificacao-independente.md) e [`runbooks/evidence-ledger.md`](../runbooks/evidence-ledger.md); este POP só cita o export como passo opcional.
- Configurar aprovações HITL de ações externas → use [`pb-approval-gate-setup.md`](./pb-approval-gate-setup.md).
- Ver a saúde do sistema como um todo → use o crate `crates/zylos-sentinel` e as rotas `/sentinel/stats` e `/health/detalhada`.

## Limitações de hoje (o que ainda não existe)

- Não existe ainda uma rota de export em CSV (`/audit/export` ou equivalente) no gateway. O único caminho é a listagem JSON de `GET /auditoria`.
- Não existe ainda filtro por data, bot ou tipo de ação nessa rota; a filtragem é feita depois, no arquivo salvo, por quem lê.
- Não existe ainda comando `zylos` dedicado a exportar auditoria (não há subcomando de auditoria na CLI).

## Ver também

- [SOAR: Detecção e Resposta a Anomalias no Audit Log](../docs/soar/soar-audit-anomaly.md)
