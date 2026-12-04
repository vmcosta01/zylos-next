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
