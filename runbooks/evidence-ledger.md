# Runbook: Evidence Ledger — livro de evidências à prova de violação

**Versão:** 2.2
**Data:** 2026-12-15
**Gatilho:** consultar, verificar ou exportar evidências gravadas pelo zylos
**Público-alvo:** a dona do zylos (uma pessoa que não programa) e o próprio agente zylos que executa o procedimento
**Pré-requisito:** o gateway (`zylos-gateway`) rodando em `127.0.0.1:3000`

---

## 1. Visão Geral

O crate `crates/zylos-evidence-ledger` guarda um livro **append-only** de evidências: cada entrada registra o que o sistema fez (saída de ferramenta, decisão de agente, evento de auditoria) e recebe um hash SHA-256 que se liga à entrada anterior. Isso torna a violação detectável: mudar uma entrada antiga quebra a cadeia inteira.

O que o código faz hoje:
- Cada entrada (`LedgerEntry`) tem número de sequência, tipo, autor, descrição, payload JSON, hash do conteúdo, hash da entrada anterior e assinatura Ed25519.
- O hash do conteúdo de entradas novas é `jcs1:` + SHA-256 do JSON canônico da RFC 8785 (JCS), que qualquer linguagem reproduz (ver `docs/formatos/evidencias-verificacao.md`); entradas antigas sem prefixo também são aceitas na conferência.
- Integridade em lote por raiz de Merkle, com prova de inclusão por entrada (`MerkleProof`).
- Assinatura Ed25519 gerida por `LedgerKeys`; a troca de chave é registrada como entrada do tipo `rotacao_chave`, assinada pela chave anterior.
- A "cabeça" do livro (`cabeca.rs`) é um recibo assinado ("até aqui havia N entradas e a última era H") que pode ser guardado **fora do banco**; `conferir_cabecas` detecta livro truncado ou divergente.
- `fatos.rs`: conferência de citações `[fato:<64 hex>]` em textos; cada citação precisa existir entre os fatos conhecidos.
- Persistência em SQLite WAL, com migrações versionadas pelo crate `zylos-migracoes` (esquema `livro_evidencias`); exporta e importa JSONL.

No gateway, as rotas expostas são: `/evidence/entries`, `/evidence/entries/:id/prova`, `/evidence/chave`, `/evidence/stats`, `/evidence/exportar` e `/evidence/verificar`. Na CLI, existe o subcomando `Evidencias`. O banco é apontado pela variável `ZYLOS_EVIDENCIAS_DB`.

**Não existe ainda:** não há arquivo de máquina `.runbook.yaml` deste runbook (o par `runbooks/evidence-ledger.runbook.yaml` não existe no repositório), não há rotação automática de chaves agendada, retenção por camadas, export em CSV ou PDF, nem comando de CLI ou rota para conferir o JSONL exportado fora do gateway (a função `verificar_cadeia` existe no crate, mas só é usada dentro do código). Se precisar disso, o trabalho é no código, não por comando.

---

## 2. Nível Sênior

Decisões de arquitetura e por quê:

| Decisão | Por quê |
|---|---|
| Append-only em SQLite WAL | Integridade sem servidor externo; um único arquivo, fácil de copiar |
| Hash JCS (RFC 8785) | Mesma evidência dá o mesmo hash em qualquer ordem de chaves e qualquer linguagem; o exemplo em Python de `docs/formatos/evidencias-verificacao.md` reproduz o hash |
| Assinatura Ed25519 por entrada + cabeça assinada fora do banco | Copiar o banco sozinho não basta; a cabeça guardada em outro lugar denuncia truncamento ou divergência |
| `chaves_confiaveis` com rotação assinada | A chave atual e as anteriores são aceitas, e cada rotação é provada pela assinatura da chave anterior — não basta forjar uma nova chave |
| `verificar_cadeia` sem banco | A conferência roda sobre a lista de entradas (por exemplo, o JSONL exportado), sem depender do SQLite — hoje, porém, sem comando de CLI exposto |
| Regressão `:memory:` | Banco em memória com pool de várias conexões perdia as tabelas da migração; memória usa uma única conexão que nunca é reciclada |

Alternativa descartada: banco central externo (PostgreSQL etc.) — desnecessário para um sistema pessoal no PC da dona, e criaria dependência de rede e backup fora do repositório.

---

## 3. Nível Pleno

### Variáveis de ambiente

| Variável | Papel |
|---|---|
| `ZYLOS_EVIDENCIAS_DB` | Caminho do banco SQLite do livro |
| `ZYLOS_PROVA_VERIFICAR` | Relacionada à verificação de provas no fluxo do gateway |

### Rotas do gateway (todas no gateway local, `127.0.0.1:3000`)

| Rota | O que faz |
|---|---|
| `GET /evidence/entries` | Lista entradas |
| `GET /evidence/entries/:id/prova` | Devolve a prova de Merkle de uma entrada |
| `GET /evidence/chave` | Devolve a chave pública atual |
| `GET /evidence/stats` | Totais, última sequência, última raiz de Merkle, contagem por tipo |
| `GET /evidence/exportar` | Exporta o livro em JSONL |
| `GET /evidence/verificar` | Roda a verificação |

### CLI

O subcomando `Evidencias` existe nas variantes clap do `zylos-cli`. Veja as opções exatas com:

```
zylos evidencias -h
```

Esperado: a ajuda lista as subopções disponíveis. Confirme na saída do `-h` do seu build, pois este runbook não fixa as bandeiras uma a uma. `zylos-cli evidencias trocar-chave --sim` troca a chave do livro de evidências (a cadeia antiga continua conferível). **Não existe comando de CLI para verificar o JSONL exportado.**

### Ferramentas de apoio no repositório

- `cargo test -p zylos-evidence-ledger`: roda os testes do crate (testam o código, não o arquivo exportado da dona).
- `cargo xtask provas` e `cargo xtask deriva`: checagens do próprio repositório que tocam o livro.

### Problemas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| Verificação acusa `ProblemaCabeca` com `Truncado` | O livro perdeu entradas (foi truncado ou o arquivo foi trocado) | Compare com a cabeça guardada fora do banco; restaure de cópia do banco |
| Verificação acusa `Divergente` | A entrada na sequência apontada não é a que a cabeça registrou | Mesmo caminho: restaure de cópia; não edite o banco à mão |
| `entry_hash` sem 64 caracteres hex | Arquivo corrompido ou forjado | Restaure de cópia |
| Assinatura inválida após trocar a chave | A rotação não foi registrada como entrada `rotacao_chave` | Reemitir a rotação pela API do crate (não existe comando de CLI para isso) |
| "no such table" em banco `:memory:` | Pool com várias conexões | Não aplique à produção; é comportamento conhecido e coberto por teste |

---

## 4. Nível Júnior — passo a passo

Cada passo diz o que fazer, o comando exato e o que se espera ver. Rodar no PowerShell do PC, com o gateway ligado.

### Passo 1 — Ver se o livro está vivo

Comando:

```
curl http://127.0.0.1:3000/evidence/stats
```

Entrada: nenhuma. Saída esperada: um JSON com `total`, a última `sequencia`, o `entry_hash` da última entrada e a `merkle_root` atual. Se der erro de conexão, o gateway não está de pé — suba pelo daemon (`zylos-daemon`) antes de continuar.

**Portão de decisão:** se os números não fazem sentido (por exemplo, `total` menor que ontem), NÃO siga para os passos seguintes como se nada tivesse acontecido; vá direto ao Passo 4.

### Passo 2 — Listar as últimas entradas

Comando:

```
curl "http://127.0.0.1:3000/evidence/entries"
```

Entrada: nenhuma (paginação opcional pelos parâmetros que a rota aceita). Saída esperada: lista de entradas em ordem de sequência, cada uma com `id`, `sequencia`, `evidence_type`, `actor`, `descricao` e `timestamp`.

Para ver a prova de uma entrada específica: anote o `id` dela e chame `GET /evidence/entries/:id/prova` para receber a prova de Merkle daquela entrada.

### Passo 3 — Verificar a integridade

Comando:

```
curl http://127.0.0.1:3000/evidence/verificar
```

Entrada: nenhuma. Saída esperada: resultados de verificação, cada um dizendo se passou e, quando falha, o detalhe (hash do conteúdo, assinatura, elo com a entrada anterior, sequência, assinante confiável).

Regras: se qualquer verificação deu vermelho, pare aqui e faça o Passo 4. Nunca edite o banco do livro à mão — o livro é append-only e editar destrói justamente a garantia que ele dá.

### Passo 4 — Exportar o livro

Comando:

```
curl http://127.0.0.1:3000/evidence/exportar --output evidencias.jsonl
```

Entrada: nenhuma. Saída esperada: um arquivo `evidencias.jsonl` com uma entrada por linha.

**Importante:** a verificação real das assinaturas e da cadeia acontece **dentro do gateway**, pela rota `GET /evidence/verificar` (Passo 3). O arquivo `evidencias.jsonl` é só a cópia exportada: **não existe ainda** comando de CLI ou rota que confira esse arquivo por fora. O que você pode rodar localmente são os testes do crate, que testam o código, não o seu arquivo:

```
cargo test -p zylos-evidence-ledger
```

Saída esperada: todos os testes em verde (`ok`). Se algum teste falha, o problema é no código ou no ambiente de build, não no seu arquivo exportado.

### Passo 5 — Ver a chave atual

Comando:

```
curl http://127.0.0.1:3000/evidence/chave
```

Entrada: nenhuma. Saída esperada: a chave pública Ed25519 em hex. Anote junto do JSONL exportado: é essa chave (e as anteriores autorizadas por rotação) que valida as assinaturas.

### Passo 6 — Usar a CLI (opcional)

Comando:

```
zylos evidencias -h
```

Entrada: nenhuma. Saída esperada: a ajuda com as subopções. Use as que a ajuda mostra; não invente bandeiras que não aparecem.

### Regras para a dona

- O livro só cresce; nunca apague nem mexa no arquivo do banco.
- Guarde, em pasta diferente do banco: o JSONL exportado, a cabeça assinada e a chave pública. É esse trio que dá o máximo de prova possível hoje se o banco se perder ou for adulterado; a conferência em si, porém, roda dentro do gateway.
- Exportar após qualquer evento importante (execução que deu errado, mudança de chave, decisão de aprovação).

### Arquivo de máquina

**Não existe ainda** o arquivo `.runbook.yaml` deste runbook no repositório (não há `runbooks/evidence-ledger.runbook.yaml`). O roteiro equivalente, para quando ele for criado seguindo `crates/zylos-documentos/src/runbook.rs`, é:

1. `curl http://127.0.0.1:3000/evidence/stats` — entrada: nenhuma; saída: totais do livro.
2. `curl http://127.0.0.1:3000/evidence/verificar` — entrada: nenhuma; saída: resultados de verificação. Portão: só seguir se tudo estiver verde; senão, restaurar de cópia.
3. `curl http://127.0.0.1:3000/evidence/exportar --output evidencias.jsonl` — entrada: nenhuma; saída: arquivo JSONL.

---

## 5. Referências Cruzadas

- Código: `crates/zylos-evidence-ledger/src/lib.rs` (livro, Merkle, chaves, verificação), `src/cabeca.rs` (cabeça assinada), `src/canonico.rs` (hash JCS), `src/fatos.rs` (citações de fatos), `Cargo.toml`.
- Migrações do esquema: `crates/zylos-migracoes` (padrão de `PRAGMA user_version`).
- Formato de verificação: `docs/formatos/evidencias-verificacao.md`.
- Índice do projeto: `docs/INDICE.md` (atualize com `cargo xtask indice` e confira com `cargo xtask links`).
- POP de consulta de evidências: [playbooks/pop-evidencias-verificacao-independente.md](../playbooks/pop-evidencias-verificacao-independente.md).
- POP de verificação independente: [playbooks/pop-evidencias-verificacao-independente.md](../playbooks/pop-evidencias-verificacao-independente.md).
- Playbook pai do assunto: [playbooks/evidence-chain-of-custody.md](../playbooks/evidence-chain-of-custody.md).
- Workflow SOAR relacionado: [arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml](../arquivo/operacao/docs/soar/runbooks/forensic-evidence-collection.runbook.yaml).
- Script de migração/restauração de bancos: `migrate-production.sh` (script do repositório).

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](../playbooks/pb-incidente-seguranca.md)
- [POP — Exportar o Audit Log (Procedimento Operacional Padrão)](../playbooks/pop-audit-log-export.md)
- [POP — Investigação de Alertas do Sentinel (Procedimento Operacional Padrão)](../playbooks/pop-sentinel-alert-investigation.md)
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](rb-zylos-governanca-agente.md)
