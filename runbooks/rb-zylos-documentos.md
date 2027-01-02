# Runbook: documentos do manifesto, deriva e correção (F33 trilha C)

Para quem opera o zylos-next e quer saber se os documentos ainda batem com o código, e o que
fazer quando não batem. Crate: [`zylos-documentos`](../crates/zylos-documentos/README.md).

## Ver o índice por família

```
cargo xtask indice
```

O topo de [`docs/INDICE.md`](../docs/INDICE.md) mostra as 5 famílias e os obrigatórios da camada
5 que faltam. No gateway: `GET /api/v1/manifesto/documentos` (precisa de `ZYLOS_MANIFESTO_DIR`
com a raiz do repositório quando o gateway não roda dentro dele).

## A catraca de deriva falhou no CI

O teste `repositorio_sem_deriva_nova` do `xtask` (ou `cargo xtask deriva`) lista cada erro novo
como `documento:linha: tipo referência`.

1. Se o documento está errado (cita arquivo, pacote, binário ou comando que não existe), corrija
   o documento. É o caso comum.
2. Se o código é que está errado (o documento descreve o que devia existir), corrija o código.
3. Só se a citação for de propósito (um arquivo que o próprio passo cria, por exemplo), rode
   `cargo xtask deriva --base` e explique no PR.

Depois de corrigir documentos antigos, rode `cargo xtask deriva --base`: a linha de base em
`docs/deriva/base.txt` só pode diminuir.

## Relatório completo

```
cargo xtask deriva --relatorio deriva.md --json deriva.json
```

O noturno (`.github/workflows/noturno.yml`, job "Deriva entre documento e código") grava o
mesmo relatório no resumo do job e como artefato. No gateway: `GET /api/v1/manifesto/deriva`.

## Incidente sem documento certo

Cada incidente do SOAR traz em `documentos` as 3 sugestões da busca. Lista vazia é lacuna: falta
runbook para aquele tipo de incidente. Escreva com a skill `runbook-builder` e, se for
executável, o `.runbook.yaml` com o mesmo nome em `docs/soar/runbooks/`.

## Correção de um documento

O ciclo (`zylos_documentos::correcao`) corrige sozinho só documentos operacionais e de memória,
e só se a correção passar no portão (esquema de `docs/soar/runbook-schema.yaml`, `.md` e `.yaml`
juntos, nenhuma deriva nova) e no ensaio. PRD, arquitetura, segurança, plano e manifesto ficam
esperando aprovação. Cada decisão fica no livro de evidências como `metodo_decisao` e no
pós-incidente em `docs/pos-incidentes/`.

## Complemento de 2026-12-25: ciclo de documentos e deriva

Este complemento mostra como o zylos se corrige pelos próprios documentos.
Ele usa o índice das 5 famílias, o auditor de deriva e o ciclo de correção.

### Como usar (passo a passo simples)

1. Veja o índice das famílias com `cargo xtask indice`.
2. Veja a deriva com `cargo xtask deriva`.
3. Se houver erro novo, corrija o documento ou o código.
4. Se a citação for de propósito, rode `cargo xtask deriva --base`.
5. Para um incidente, o SOAR já traz as 3 sugestões em `documentos`.
6. Se a lista estiver vazia, falta um runbook para aquele tipo de incidente.
7. Escreva o documento e, se for executável, o `.runbook.yaml` com o mesmo nome.
8. Para conferir links, rode `zylos-cli documentos links`.
9. Para conferir termos proibidos, rode `zylos-cli documentos proibidos`.
17. Para criar o primeiro `ZYLOS.md`, rode `zylos-cli instrucoes iniciar <BOT>`.
11. Para ver o que muda se um documento mudar, rode `zylos-cli documentos impacto`.
12. Para reorganizar pastas, primeiro proponha com `zylos-cli documentos reorganizar propor`.
13. Depois aplique com `zylos-cli documentos reorganizar aplicar --aprovado`.
14. Para testar se um agente novo se orienta só pelos arquivos, rode `zylos-cli documentos frio`.
15. Para achar fatos repetidos, rode `zylos-cli documentos fatos`.
16. Para ver as instruções que o agente lê, rode `zylos-cli instrucoes ver`.
17. Para criar o primeiro `ZYLOS.md`, rode `zylos-cli instrucoes iniciar`.

### Comandos, variáveis e falhas

| Comando | O que faz |
| --- | --- |
| `cargo xtask indice` | Mostra as 5 famílias. |
| `cargo xtask deriva` | Lista erros novos de deriva. |
| `cargo xtask deriva --base` | Atualiza a linha de base. |
| `cargo xtask deriva --relatorio deriva.md --json deriva.json` | Grava o relatório completo. |
| `zylos-cli documentos links` | Confere links relativos e entradas de `CONTEXT.md`. |
| `zylos-cli documentos proibidos` | Confere arquivos contra a lista de termos proibidos. |
| `zylos-cli documentos indice --conferir` | Aponta índices de pasta desatualizados. |
| `zylos-cli documentos impacto` | Mostra quem é afetado se o documento mudar. |
| `zylos-cli documentos reorganizar propor` | Mostra o que o plano faria e o hash a aprovar. |
| `zylos-cli documentos reorganizar aplicar --aprovado` | Aplica o plano aprovado. |
| `zylos-cli documentos frio` | Testa o agente que só lê os arquivos. |
| `zylos-cli documentos fatos` | Aponta frases repetidas em arquivos diferentes. |
| `zylos-cli instrucoes ver` | Mostra as instruções que o agente lê. |
| `zylos-cli instrucoes iniciar` | Pede ao bot para escrever o primeiro `ZYLOS.md`. |

| Variável | Para que serve |
| --- | --- |
| `ZYLOS_MANIFESTO_DIR` | Aponta para a raiz do repositório. |
| `ZYLOS_CORRECAO` | Com `auto`, roda o ciclo sozinho para cada incidente novo. |
| `ZYLOS_CORRECAO_BOT` | Bot usado no ciclo de correção. |
| `ZYLOS_CORRECAO_JUIZ_BOT` | Bot usado como juiz, se for outro. |
| `ZYLOS_EVOLUCAO_BOT` | Bot usado quando `ZYLOS_CORRECAO_BOT` não está definido. |

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| A rota do manifesto responde 404. | Sem pasta do repositório. | Defina `ZYLOS_MANIFESTO_DIR` ou rode o gateway dentro do repositório. |
| O teste `repositorio_sem_deriva_nova` falha. | Um documento cita algo que o código não tem mais. | Corrija o documento ou o código. |
| A lista `documentos` do incidente está vazia. | Falta runbook para aquele tipo de incidente. | Escreva o documento e o `.runbook.yaml` com o mesmo nome. |
| O ciclo não chama modelo. | A evolução não está ligada. | Ligue a evolução antes de rodar o ciclo. |
| Uma correção de contrato, plano ou manifesto não foi aplicada. | Falta aprovação de dono ou admin. | Decida o pedido na caixa única. |
| O portão barra a correção. | `.md` e `.runbook.yaml` não mudaram juntos, ou há deriva nova. | Corrija os dois juntos e rode o portão de novo. |
| O índice de uma pasta está desatualizado. | O frontmatter mudou e o `_index.md` não foi gerado. | Rode `zylos-cli documentos indice --conferir`. |
| Um link de markdown está quebrado. | O arquivo mudou de lugar ou foi apagado. | Corrija o link ou rode `zylos-cli documentos links`. |
| Um fato aparece em dois documentos. | O mesmo fato foi copiado em vez de linkado. | Deixe o fato em um lugar e ponha um link nos outros. |

### Limites e riscos

- O auditor de deriva só entra em documentos que descrevem o sistema de hoje.
- Plano, trackrecord, auditorias, handoffs e histórico citam arquivos da época deles.
- Isso não é deriva, porque o arquivo pode ter existido na época.
- O ciclo corrige sozinho só documentos operacionais e de memória.
- Contratos, plano e manifesto pedem aprovação da pessoa.
- O executor segue o `.runbook.yaml` com teto de 40 passos.
- Cada comando passa antes pelo classificador de risco.
- Passo que pede pessoa ou comando arriscado não vira falha.
- O juiz é diferente de quem executou.
- Só achados provados por execução são aceitos.
- O ensaio roda no sandbox, sem rede.
- A correção só grava se os arquivos não mudaram desde a proposta.
- O portão exige esquema, título e nenhuma deriva nova.
- A linha de base em `docs/deriva/base.txt` só pode diminuir.
- O repositório é público, então a lista de proibidos guarda só impressões SHA-256.
- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| 33.14 | Índice dos documentos do manifesto em 5 famílias | `crates/zylos-documentos/src/indice.rs` |
| 33.15 | Ciclo de correção pelos documentos com o pacote de método | `crates/zylos-documentos/src/correcao.rs` |
| 33.16 | Auditor noturno de deriva entre documento e código | `crates/zylos-documentos/src/deriva.rs` |
| 37.2 | Instruções de projeto em arquivo (`ZYLOS.md`, lê `AGENTS.md`/`CLAUDE.md`) | `crates/zylos-agente/src/instrucoes.rs` |
| 45.5 | Verificador de links e entradas em markdown | `crates/zylos-documentos/src/links.rs` |
| 45.6 | Verificador de citações literais contra a fonte guardada | `crates/zylos-agente/src/citacao_literal.rs` |
| 45.7 | Lista de termos proibidos conferida em toda saída e no CI | `crates/zylos-documentos/src/proibidos.rs` |
| 45.9 | `_index.md` por pasta gerado do frontmatter | `crates/zylos-documentos/src/indice_pasta.rs` |
| 45.10 | Impacto de mudança em documentos e processos | `crates/zylos-grafo-codigo/src/impacto_docs.rs` |
| 45.11 | Reorganizar pastas com segurança | `crates/zylos-documentos/src/reorganizar.rs` |
| 45.12 | Teste do "agente frio" | `crates/zylos-documentos/src/agente_frio.rs` |
| 45.13 | Uma casa por fato | `crates/zylos-documentos/src/fatos.rs` |
| 66.5 | Acervo de leis a partir do ctresb/leis | `crates/zylos-juridico/src/acervo_ctresb.rs` |
| 82.6 | Nenhuma norma do caso esquecida | `crates/zylos-juridico/src/normas_levantadas.rs` |
| 82.9 | Documento novo sem refazer tudo | `crates/zylos-juridico/src/impacto.rs` |

## Complemento de 2026-12-26: publicar só o que passou na conferência

`zylos-cli documentos publicar PASTA` põe no ar os `.md` e as skills de uma pasta. Cada publicação é uma pasta nova e assinada em `publicado/versoes/N`, e `atual.json` diz qual vale; as cinco últimas ficam guardadas.

1. Documento vazio, link para algo que não vai ao ar e skill recusada pelo lint ficam em "aguardando", com o motivo.
2. Se o reprovado já estava no ar, o texto antigo continua lá até o novo passar.
3. Publicar de novo sem mudança não cria versão.
4. O cockpit, em Documentos, mostra a versão no ar e quem aguarda (`GET /api/v1/manifesto/publicacao`).

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| "aponta para o que não está publicado" | O destino do link foi reprovado, sumiu ou fica fora da pasta | Corrija o destino primeiro; quem aponta para ele é liberado junto |
| "nada a publicar", mas você mudou um arquivo | O arquivo mudado foi reprovado | Veja a lista de aguardando no mesmo comando |
| Skill em espera por "link simbólico" | Atalho dentro da skill, que poderia levar arquivo de fora | Troque o atalho por uma cópia |

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| F39.107 | Publicar por diferença, sem versão repetida | `crates/zylos-documentos/src/publicacao.rs`, `apps/zylos-cli/src/documentos.rs` |
| F39.108 | Reprovado não derruba o que está no ar, e a tela mostra quem espera | `crates/zylos-documentos/src/publicacao.rs`, `apps/zylos-gateway/src/manifesto_api.rs`, `apps/zylos-cockpit/src/components/documentos_panel.rs` |

## Ver também

- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
