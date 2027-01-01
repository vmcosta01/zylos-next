# POP — Ligar uma origem de incidentes ao SOAR (F21)

**Versão:** 1.0
**Data:** 2026-12-01
**Runbook Relacionado:** [`rb-zylos-soar.md`](../runbooks/rb-zylos-soar.md)
**Modelos:** [`playbooks/soar/`](./soar/README.md)
**Público:** dono ou admin do tenant
**Tempo Estimado:** 5 minutos

---

## 1. Objetivo

Fazer um sistema de fora (GitHub, monitor de site, outro alerta) abrir incidentes no zylos com assinatura
HMAC, e ter pelo menos um playbook que reage a eles.

## 2. Pré-condições

- [ ] Gateway de pé e login de dono ou admin do tenant (no modo local, nada a fazer)
- [ ] Para avisos: `ZYLOS_TELEGRAM_TOKEN`, `ZYLOS_TELEGRAM_BOT` e `ZYLOS_TELEGRAM_CHATS` no ambiente do gateway
- [ ] Para issues: `GITHUB_TOKEN` no cofre do tenant (`POST /api/v1/cofre`) ou no ambiente (só tenant `local`)

## 3. Procedimento

### Passo 1: criar a origem

```bash
curl -s -X POST localhost:3000/api/v1/soar/origens \
  -H 'content-type: application/json' -d '{"origem":"github"}' | jq .
```

Nome da origem: `a-z`, `0-9` e `_` (`egress` e `sentinela` são do gateway). Guarde `segredo` agora: ele fica só no cofre do tenant (`SOAR_ORIGEM_GITHUB`) e não aparece de novo.
A resposta traz a `url` (com `?tenant=` fora do modo local).

### Passo 2: apontar o remetente

- **GitHub:** Settings → Webhooks → Payload URL = `https://<seu-gateway>/api/v1/soar/webhook/github`,
  Content type `application/json`, Secret = o segredo, evento **Workflow runs**. O GitHub manda
  `X-Hub-Signature-256`; o `ping` inicial responde 200.
- **Outro sistema:** mande JSON com `X-Zylos-Assinatura: sha256=<HMAC-SHA256 do corpo, em hex>`.
  Campos aceitos (pt ou en): `titulo`/`title`, `severidade`/`severity`, `categoria`/`category`,
  `descricao`/`description`, `ativos`/`assets`; o resto vai em `dados`.

### Passo 3: instalar um playbook

```bash
curl -s localhost:3000/api/v1/soar/modelos | jq '.modelos[].id'
curl -s -X POST localhost:3000/api/v1/soar/modelos/soar-ci-falhou/instalar | jq .
```

Ou crie um fluxo com `"incidente": {"filtro": "..."}` no editor de fluxos.

### Passo 4: testar

No cockpit, painel **SOAR → Testar**, ou:

```bash
corpo='{"titulo":"teste","severidade":"alta","categoria":"falha_ci"}'
sig=$(printf '%s' "$corpo" | openssl dgst -sha256 -hmac "$SEGREDO" -hex | sed 's/.* //')
curl -s -X POST localhost:3000/api/v1/soar/webhook/github \
  -H "X-Zylos-Assinatura: sha256=$sig" -H 'content-type: application/json' -d "$corpo"
```

Resposta `202` com `incidente_id`. Confira em `GET /api/v1/soar/events/<id>` as execuções e a evidência.

## 4. Verificação

- [ ] `GET /api/v1/soar/origens` lista a origem
- [ ] Webhook com assinatura errada dá `401`
- [ ] O incidente de teste aparece no painel SOAR com a execução e o hash da evidência

## 5. Desfazer

`DELETE /api/v1/soar/origens/github` apaga o segredo do cofre; o webhook passa a dar `404`.

## Ver também


