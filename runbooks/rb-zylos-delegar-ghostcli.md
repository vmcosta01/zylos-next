# Runbook: delegar trabalho a modelos da GhostCLI

Data: 2026-12-15. Sistema: zylos-next, uso pessoal de UMA pessoa, no PC Windows dela.

## Visão Geral

Este runbook explica como delegar trabalho de escrita/código a modelos da GhostCLI usando o workflow `delegar` do GitHub Actions e o ajudante `scripts/delegar.sh`. O repositório é público: o pedido não vai para o log, e a resposta volta cifrada com a sua chave pública. Só a sua chave privada abre a resposta.

O processo tem três fases:

1. **Chave** — criar o par de chaves RSA (privada fica só com você; pública vai no disparo).
2. **Disparar** — empacotar os pedidos (`*.md`) e disparar o workflow `delegar.yml` via `gh`.
3. **Abrir** — baixar o log, conferir o sha256, conferir o HMAC e decifrar a resposta.

Componentes:

- `scripts/delegar.sh` — ajudante com os subcomandos `chave`, `disparar` e `abrir`.
- `.github/workflows/delegar.yml` — workflow `workflow_dispatch` que roda a GhostCLI no runner.
- `scripts/ghostcli-mcp/ghostcli-mcp.mjs` — servidor MCP local para falar com a GhostCLI.

Playbook pai: `arquivo/operacao/playbooks/workflow-orchestration.md`. Não existe workflow SOAR específico para este procedimento.

## Nível Senior

Decisões de arquitetura e por quê:

- **Cifragem RSA-OAEP (sha256) + AES-256-CBC (PBKDF2, 100000 iterações)**: a chave simétrica é gerada no runner, cifrada com a sua chave pública e vem no log; o conteúdo vem cifrado com AES. Mesmo com o log público, só quem tem `privada.pem` abre.
- **HMAC-SHA256 do bloco de dados**: garante que o bloco não foi alterado entre o runner e a abertura. Se o HMAC não bater, o script aborta.
- **sha256 da concatenação `chave.enc + saida.enc`**: o script confere antes de decifrar. Se não bater, o bloco do log veio incompleto (GitHub corta linhas de log longas); nesse caso baixe o artefato `delegar-RUN_ID` ou dispare de novo.
- **Rótulo aleatório (`openssl rand -hex 8`) no `display_title`**: o dispatch do GitHub não devolve o id da execução. Cada disparo leva um rótulo único que vira o run-name, então achar a execução "mais nova" não confunde com outro disparo simultâneo.
- **Pedido não vai para o log**: os `*.md` vão no `inputs[pedidos]` como tar+base64, só dentro do dispatch. Isso é requisito porque o repositório é público.
- **Variável `ZYLOS_REPO`** (padrão do script) e `ZYLOS_REF` (padrão `master`) controlam repositório e branch sem editar o script.

| Alternativa rejeitada | Por quê |
|---|---|
| Mandar o pedido aberto no log | Repositório público; qualquer um leria. |
| Confiar na execução "mais nova" para achar o id | Com vários disparos juntos, pegaria o de outra pessoa/frente. |
| Cifrar só com AES e chave fixa no script | Chave fixa em código público não é chave. |

## Nível Pleno

Pré-requisitos: `bash`, `gh` (logado e com acesso ao repositório), `openssl` 3, `tar`, `base64`, `unzip`, `sha256sum`.

Variáveis de ambiente:

| Variável | Papel |
|---|---|
| `ZYLOS_REPO` | repositório alvo (padrão do script) |
| `ZYLOS_REF` | branch do disparo (padrão `master`) |

Subcomandos do `scripts/delegar.sh`:

| Subcomando | Entrada | Saída |
|---|---|---|
| `chave DIR` | pasta nova | `DIR/privada.pem` + `DIR/publica.b64` (imprime o caminho da pública) |
| `disparar PASTA DIR [MODELO] [PARALELO]` | pasta com `*.md`, pasta da chave | imprime o `RUN_ID` |
| `abrir RUN_ID DIR DESTINO` | id, pasta da chave, destino | respostas decifradas em `DESTINO` |

Modelo padrão: `claude-sonnet-5-5`. Paralelo padrão: `4`.

Erros comuns:

| Sintoma | Causa | O que fazer |
|---|---|---|
| `502` ou `524` no runner | resposta lenta do modelo | refaça o pedido em pedaços menores ou use o modo de stream da GhostCLI |
| `403` no runner | IP do runner fora da lista de permitidos do provedor | confira a lista de IPs permitidos do provedor da GhostCLI |
| modelo não encontrado / erro de nome | nome de modelo errado no 3º argumento | confira o nome exato (`claude-sonnet-5-5` etc.) e dispare de novo |
| `sha256 não bate` ao abrir | bloco do log veio incompleto | baixe o artefato `delegar-RUN_ID` ou dispare de novo |
| `HMAC não confere` | bloco alterado | não use a resposta; dispare de novo |

## Nível Júnior (passo a passo)

Cada passo diz: o que fazer, o comando exato e o que se espera ver.

### Passo 1 — criar o par de chaves

**O que fazer:** gerar a chave privada e a pública. A privada fica só com você; nunca commitar.

```
scripts/delegar.sh chave chave-delegar
```

**Espera ver:** `chave-delegar/publica.b64` impresso no terminal. A pasta passa a ter `privada.pem` e `publica.b64`.

### Passo 2 — preparar a pasta de pedidos

**O que fazer:** colocar os pedidos como arquivos `*.md` numa pasta (um pedido por arquivo), direto na raiz da pasta (sem subpastas).

**Espera ver:** algo como `pedidos/tarefa-a.md`, `pedidos/tarefa-b.md`.

**Gate:** se a pasta não tiver nenhum `*.md`, o script vai abortar com `nenhum.md em PASTA`. Pare e prepare os pedidos antes de seguir.

### Passo 3 — disparar o workflow

**O que fazer:** empacotar e disparar.

```
scripts/delegar.sh disparar pedidos chave-delegar
```

Opcional: modelo e paralelismo, nessa ordem:

```
scripts/delegar.sh disparar pedidos chave-delegar claude-sonnet-5-5 4
```

**Espera ver:** um número de execução (o `RUN_ID`) impresso no terminal. Se sair `disparado, mas não achei a execução`, olhe a aba Actions do repositório e pegue o id da execução com o run-name `Delegar (GhostCLI) <rótulo>`.

### Passo 4 — esperar a execução terminar

**O que fazer:** acompanhar na aba Actions do repositório (ou `gh run watch RUN_ID`). A execução fica verde quando termina.

**Espera ver:** a execução `Delegar (GhostCLI) <rótulo>` concluída com sucesso.

### Passo 5 — abrir a resposta cifrada

**O que fazer:** baixar o log, conferir sha256 e HMAC, decifrar.

```
scripts/delegar.sh abrir RUN_ID chave-delegar respostas
```

**Espera ver:** a lista dos arquivos de resposta decifrados dentro de `respostas/`.

**Gate de decisão:**

- `sha256 não bate` → o bloco do log veio incompleto; baixe o artefato `delegar-RUN_ID` ou dispare de novo (volte ao Passo 3).
- `HMAC não confere` → o bloco foi alterado; não use a resposta, dispare de novo.
- `não tem bloco cifrado` → a execução ainda está rodando, falhou antes, ou é de antes da correção; confira o Passo 4.

### Erros durante a execução no runner

- **`502` ou `524`**: resposta lenta do provedor. Refaça o pedido em pedaços menores ou use o modo de stream da GhostCLI.
- **`403`**: IP do runner fora da lista de permitidos do provedor. Confira a lista de IPs permitidos do provedor da GhostCLI e ajuste.
- **Modelo com nome errado**: confira o 3º argumento do `disparar`; o nome tem que ser exatamente o que o provedor espera (padrão `claude-sonnet-5-5`).

### Escalação

Não existe equipe de plantão. Se nada acima resolver:

1. Guarde o `RUN_ID` e o rótulo do run-name.
2. Baixe o log cru da execução (`gh api repos/$ZYLOS_REPO/actions/runs/RUN_ID/logs > log.zip`) e confira o bloco `=====DELEGAR-*` manualmente.
3. Dispare de novo com os mesmos pedidos (a chave pode ser a mesma; o rótulo novo é automático).

## Referências Cruzadas

- `scripts/delegar.sh` — ajudante (este runbook documenta os 3 subcomandos dele).
- `.github/workflows/delegar.yml` — workflow `delegar` (GhostCLI no runner zylos-noturno).
- `scripts/ghostcli-mcp/ghostcli-mcp.mjs` — servidor MCP local da GhostCLI.
- Playbook pai: `arquivo/operacao/playbooks/workflow-orchestration.md`.
- Runbook relacionado: `runbooks/rb-zylos-porta-github.md` (disparos e gatilhos do GitHub no zylos).
- SOAR: `docs/soar/SOAR_ARCHITECTURE.md`. Não existe runbook YAML SOAR específico para este procedimento ainda.
- Guia de autoria: `arquivo/operacao/docs/soar/RUNBOOK_AUTHORING_GUIDE.md`.

## Ver também

- [Runbook: provedores, escolha de modelo, raciocínio, modo rápido, roteador, limites de gasto, cache de prompt, orçamento (zylos)](rb-zylos-modelos-e-gasto.md)
