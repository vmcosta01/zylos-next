# POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Playbook Relacionado:** [`evidence-chain-of-custody.md`](./evidence-chain-of-custody.md), [`adversarial-audit.md`](./adversarial-audit.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-governanca-agente.md`](../runbooks/rb-zylos-governanca-agente.md)
**SOAR:** nenhum workflow automatiza este POP (F21 não começou)
**Plano/Status:** [PLANO-100 §F14](../docs/PLANO-100.md#f14-governança-no-laço-do-agente-5-a-7-dias) · [TRACKRECORD 14.9 e 14.10](../docs/TRACKRECORD.md#f14--governança-no-laço-do-agente)
**Público:** Auditor, Tech Lead, operador do gateway
**Tempo Estimado:** 5–10 minutos

> Substitui, para o livro do gateway F14, os comandos `zylos-cli ledger ...` de
> [`pop-evidence-ledger-query.md`](pop-evidencias-verificacao-independente.md), que não existem na CLI atual.

---

## 1. Objetivo

Conferir, numa máquina de auditoria e sem confiar no gateway, que o livro de evidências está íntegro: cada entrada com hash, assinatura Ed25519, elo e sequência corretos, assinada pela chave pública guardada.

## 2. Pré-Condições

- [ ] Gateway no ar: `curl -s http://127.0.0.1:3000/api/v1/health` responde (com `ZYLOS_LISTEN` diferente, ajuste a URL)
- [ ] `zylos-cli` e `zylos-verificar` compilados: `cargo build -p zylos-cli -p zylos-independent-verifier`
- [ ] Se o gateway tem `ZYLOS_AUTH_SECRET`: token em `ZYLOS_TOKEN` (ou `--token`)
- [ ] **Chave pública de referência** guardada fora do gateway (ex.: anotada no último relatório de auditoria). Se não houver, o Passo 1 cria a referência — mas a verificação desta rodada vale só como linha de base
- [ ] Pasta de trabalho vazia para o JSONL exportado

**Regra:** sem chave de referência confiável, registre no relatório que a verificação é "contra a chave informada pelo próprio gateway" (não independente).

## 3. Procedimento

### Passo 1: Obter a chave pública atual (1 min)
```bash
curl -s http://127.0.0.1:3000/api/v1/evidence/chave
```
**Output esperado:** `{"chave_publica":"<64 caracteres hex>","algoritmo":"ed25519"}`
**Se falhar:** gateway fora → [`pop-gateway-restart.md`](./pop-gateway-restart.md). Se a chave for **diferente** da de referência: pode ter havido rotação (entrada `rotacao_chave`, aceita pela verificação) — siga em frente usando a chave **de referência** no Passo 3; o verificador aceita a cadeia se a nova foi autorizada pela anterior.

### Passo 2: Exportar o livro (1–3 min)
```bash
zylos-cli evidencias exportar --saida evidencias.jsonl
```
**Output esperado:** arquivo `evidencias.jsonl` criado, uma entrada JSON por linha.
**Se falhar:** erro de conexão → conferir `--gateway-url`; `401` → token ausente/errado.

### Passo 3: Verificar com o binário independente (1–2 min)
```bash
zylos-verificar evidencias.jsonl --chave <chave pública de referência>
echo "saida=$?"
```
**Output esperado:** `ok: N entradas, cadeia íntegra e assinada pela chave <16 hex>…` e `saida=0`.
**Se `saida=1`:** a saída lista `#<sequência> <id>: <falhas>`. É incidente → § Rollback (contenção) e escalar.
**Se `saida=2`:** uso errado ou arquivo ilegível (`a chave pública tem 64 caracteres hexadecimais`, `JSONL inválido`) → corrigir o comando e repetir.

### Passo 4: Conferência cruzada pela CLI (1 min)
```bash
zylos-cli evidencias verificar --chave <chave pública de referência>
```
**Output esperado:** `ok: N entradas, cadeia íntegra` (a CLI baixa o livro inteiro e confere **nesta máquina**, a mesma conta do `zylos-verificar`; sem `--chave` ela imprime o aviso "chave pública informada pelo próprio gateway"). Com problema, imprime `PROBLEMA: ...` e sai com 1.
**Se divergir do Passo 3:** escalar — os dois usam `zylos_evidence_ledger::verificar_cadeia`; divergência indica que o livro mudou entre os passos.

### Passo 5: Registrar (2 min)
Guardar `evidencias.jsonl`, a saída do Passo 3 em `--json` e o `sha256` do JSONL:
```bash
zylos-verificar evidencias.jsonl --chave <chave> --json > verificacao.json
sha256sum evidencias.jsonl
```
**Output esperado:** `{"valida":true,"total":N,"invalidas":[]}` e o hash do arquivo.

## 4. Validação Pós-Execução

- [ ] `saida=0` no Passo 3 e `"valida":true` em `verificacao.json`
- [ ] Passo 4 concorda com o Passo 3
- [ ] Número de entradas ≥ o da última auditoria (livro é só de acréscimo)
- [ ] Chave de referência e `sha256` do JSONL anotados no relatório
- [ ] Nenhum dado pessoal no JSONL (o livro guarda só hashes; conferir por amostragem com `grep` por CPF/e-mail de teste)

## 5. Rollback

Este POP só lê — não altera o livro. O "rollback" aqui é **contenção** quando a verificação falha:

**Gatilhos:** `saida=1`; Passo 3 e Passo 4 divergem; contagem de entradas diminuiu.

1. **Preservar a prova:** copie `evidencias.jsonl`, `verificacao.json` e o banco (`ZYLOS_EVIDENCIAS_DB` ou `~/.zylos/evidencias.db`) para uma pasta só de leitura, com o `sha256` de cada um.
2. **Parar novas escritas:** encerre o gateway ([`pop-gateway-restart.md`](./pop-gateway-restart.md), só a parte de parada) para que nenhuma entrada nova se misture à investigação.
3. **Não apagar nem "consertar" entradas** — qualquer edição destrói a cadeia de custódia ([`evidence-chain-of-custody.md`](./evidence-chain-of-custody.md)).
4. **Notificar** Tech Lead e abrir incidente ([`incident-response.md`](../arquivo/operacao/playbooks/incident-response.md)).
5. **Validação pós-contenção:** cópias com `sha256` registrados; gateway parado ou religado só após decisão do Tech Lead.

## 6. Quando NÃO Usar Este POP

- Para consultar entradas de uma execução no dia a dia → `zylos-cli evidencias listar --execucao <id>` ([runbook §4.2](../runbooks/rb-zylos-governanca-agente.md))
- Para falso positivo do egress → [`pop-egress-false-positive.md`](./pop-egress-false-positive.md)
- Para o "Evidence Ledger" com tiers hot/warm/cold e `zylos-cli ledger` → descrito em [`pop-evidence-ledger-query.md`](pop-evidencias-verificacao-independente.md); esses comandos não existem na CLI atual [VERIFICAR com o dono do documento antigo]
- Para provas de execução do `zylos-proof` → [`runbooks/fase7a-proof-verification.md`](../runbooks/fase7a-proof-verification.md)

## Ver também

- [Playbook: Resposta a Anomalias AIOps — Sentinel](aiops-anomaly-response.md)
- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](pb-incidente-seguranca.md)
- [POP — Exportar o Audit Log (Procedimento Operacional Padrão)](pop-audit-log-export.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](pop-desktop-controle-computador-emergencia.md)
- [Runbook: Evidence Ledger — livro de evidências à prova de violação](../runbooks/evidence-ledger.md)
