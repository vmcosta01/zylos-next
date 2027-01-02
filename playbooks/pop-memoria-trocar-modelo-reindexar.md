# POP — Trocar o Modelo de Embeddings e Reindexar Coleções (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Playbook Relacionado:** [`deploy-release.md`](../arquivo/operacao/playbooks/deploy-release.md) (mudança de configuração com rollback)
**Runbook Relacionado:** [`runbooks/rb-zylos-memoria-semantica.md`](../runbooks/rb-zylos-memoria-semantica.md)
**SOAR:** nenhum
**Plano/Status:** [PLANO-100 §F22](../docs/PLANO-100.md#f22-memória-semântica-local-de-verdade-5-a-6-dias) · [TRACKRECORD 22.1, 22.8](../docs/TRACKRECORD.md#f22--memória-semântica-local-onnx)
**Público:** Operador do gateway, Pleno
**Tempo Estimado:** 10–30 minutos (download dos modelos + reindexação; cresce com o tamanho das coleções)

---

## 1. Objetivo

Trocar o motor de embeddings da busca (e5-large ↔ e5-small, ligar/desligar o reordenador, ou sair do hashing para o modelo local) e deixar as coleções reindexadas e conferidas.

## 2. Pré-Condições

- [ ] Gateway e `zylos-cli` compilados; acesso para reiniciar o gateway ([`pop-gateway-restart.md`](./pop-gateway-restart.md))
- [ ] Internet (ou espelho em `ZYLOS_MODELOS_URL`) e espaço em `ZYLOS_MODELOS_DIR` (`~/.zylos/modelos`): e5-large 562 MB, e5-small 118 MB, reordenador 280 MB
- [ ] **Backup do índice:** cópia de `ZYLOS_DOCUMENTOS_DIR` (padrão `~/.zylos/documentos`, arquivo `indice.db`) e de `ZYLOS_MEMORIA_DIR` (padrão `~/.zylos/memoria`) com o gateway parado
- [ ] Anotar as variáveis atuais (`ZYLOS_EMBEDDINGS`, `ZYLOS_MODELO_EMBEDDINGS`, `ZYLOS_REORDENADOR`) e a saída de `zylos-cli modelos estado`
- [ ] Uma consulta de referência por coleção (pergunta + documento que deveria vir em 1º)

**Regra:** sem backup do `indice.db`, NÃO trocar o modelo — a troca reindexa coleções inteiras.

## 3. Procedimento

### Passo 1: Estado antes (1 min)
```bash
zylos-cli modelos estado
curl -s http://127.0.0.1:3000/api/v1/documentos/colecoes
```
**Output esperado:** modelo/embeddings em uso e as coleções com o modelo usado em cada uma.
**Se o gateway não responder:** resolver antes ([`pop-gateway-restart.md`](./pop-gateway-restart.md)).

### Passo 2: Baixar o modelo novo (5–20 min)
```bash
ZYLOS_MODELO_EMBEDDINGS=e5-small zylos-cli modelos baixar     # exemplo: trocar para o leve
# ou, para o padrão e5-large + reordenador:
zylos-cli modelos baixar
```
(PowerShell: `$env:ZYLOS_MODELO_EMBEDDINGS = 'e5-small'; zylos-cli modelos baixar`)
**Output esperado:** `Modelo pronto em <pasta>` por modelo e "O gateway passa a usá-lo na próxima vez que subir (coleções antigas são refeitas sozinhas)."
**Se falhar por hash:** apagar a pasta do modelo em `ZYLOS_MODELOS_DIR` e repetir; persistindo → escalar.

### Passo 3: Aplicar a configuração e reiniciar o gateway (2 min)
Definir no ambiente do gateway as variáveis escolhidas, por exemplo `ZYLOS_MODELO_EMBEDDINGS=e5-small` e/ou `ZYLOS_REORDENADOR=nenhum`, e reiniciar ([`pop-gateway-restart.md`](./pop-gateway-restart.md)).
**Output esperado:** `zylos-cli modelos estado` (com as mesmas variáveis) mostra o modelo novo em "Embeddings em uso" e o reordenador como esperado.

### Passo 4: Reindexar cada coleção (1–N min por coleção)
```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/documentos/colecoes/<colecao>/reindexar
```
**Output esperado:** `{"colecao":"<colecao>","documentos":N,"modelo":"<modelo novo>"}`.
(Sem este passo a coleção também é refeita sozinha no primeiro uso; fazê-lo aqui tira a espera do usuário.)
**Se der 404:** nome da coleção errado (conferir no Passo 1).

### Passo 5: Conferir a qualidade (2–5 min)
```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/documentos/colecoes/<colecao>/buscar \
  -H "Content-Type: application/json" -d '{"consulta":"<consulta de referência>","limite":5}'
```
**Output esperado:** o documento de referência entre os 5 primeiros.
**Se piorar de forma relevante:** § Rollback.

## 4. Validação Pós-Execução

- [ ] `modelos estado` mostra o modelo e o reordenador pretendidos
- [ ] `GET /documentos/colecoes` mostra o modelo novo em todas as coleções reindexadas
- [ ] Consultas de referência ainda acham o documento no top 5
- [ ] Logs do gateway sem "usando hashing" (a menos que `ZYLOS_EMBEDDINGS=hash` seja o objetivo)
- [ ] `memoria.buscar` de um bot devolve lembranças por significado (teste rápido no chat)
- [ ] Mudança registrada (variáveis antigas → novas)

## 5. Rollback

**Gatilhos:** qualidade pior nas consultas de referência; busca lenta demais; modelo não carrega.

1. Restaurar as variáveis anotadas nas pré-condições no ambiente do gateway.
2. Parar o gateway e repor as cópias de `ZYLOS_DOCUMENTOS_DIR/indice.db` e de `ZYLOS_MEMORIA_DIR` (evita reindexar de novo).
3. Subir o gateway ([`pop-gateway-restart.md`](./pop-gateway-restart.md)).
4. **Validação pós-rollback:** `modelos estado` igual ao do Passo 1; `GET /documentos/colecoes` com o modelo antigo; consulta de referência de volta ao resultado anterior.
5. Os arquivos do modelo novo podem ficar em `ZYLOS_MODELOS_DIR` (não atrapalham) ou ser apagados para liberar espaço.
6. **Notificar:** registrar o motivo (qualidade, tempo, licença) para a próxima tentativa.

## 6. Quando NÃO Usar Este POP

- Só indexar ou apagar um documento → rotas `POST/DELETE /documentos/colecoes/:col/documentos` ([runbook §3.3](../runbooks/rb-zylos-memoria-semantica.md))
- Rodar a avaliação de 200 perguntas → `cargo test --release -p zylos-rag --test avaliacao` ([runbook §3.1](../runbooks/rb-zylos-memoria-semantica.md))
- Backup/restauração geral dos bancos do gateway → [`pop-backup-restore.md`](./pop-backup-restore.md)
- Memória do `zylos-memory-system` antigo (fases 1–2) → [`runbooks/fase2-memory-system.md`](../runbooks/fase2-memory-system.md)

## Ver também


