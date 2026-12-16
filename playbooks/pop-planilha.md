# POP-PLANILHA-001: Planilhas do zylos (criar, conferir, desfazer)

**Version:** 1.0.0
**Last Updated:** 2026-12-16
**Fase:** F47.11 (planilha própria)
**Crate:** `crates/zylos-planilha`

## Purpose

Operar as planilhas que os agentes e a pessoa usam: abas, fórmulas, formatos, `.xlsx` e CSV, com uma versão guardada antes de cada gravação. Motor: IronCalc (MIT/Apache-2.0), em `crates/zylos-planilha/src/lib.rs`; arquivos e versões em `crates/zylos-planilha/src/loja.rs`; ferramentas dos agentes em `crates/zylos-ferramentas/src/planilha.rs`.

## Trigger

- A pessoa ou um agente quer montar, ler ou mudar uma planilha.
- Uma gravação saiu errada e precisa voltar.
- Uma planilha `.xlsx` vinda do Excel não abre.

## Steps

### 1. Onde ficam

- Na pasta de trabalho do agente: `planilhas/<nome>.xlsx` (nome em minúsculas, só letras, números, `-` e `_`).
- As versões anteriores ficam em `planilhas/.versoes/<nome>/<n>.xlsx`, até 50 por planilha.

### 2. Ferramentas dos agentes

| Ferramenta | Para quê |
|---|---|
| `planilha.criar` | planilha nova, vazia ou a partir de um `.xlsx`/`.csv` |
| `planilha.ler` | até 2000 células de um intervalo, com valor e fórmula |
| `planilha.escrever` | até 1000 células por chamada (texto, número ou fórmula com `=`) |
| `planilha.formatar` | moeda, %, data, negrito, cores, alinhamento |
| `planilha.exportar` | grava `.xlsx` ou `.csv` em outro caminho da pasta de trabalho |
| `planilha.desfazer` | lista as versões, desfaz a última ou volta a uma versão |

Fórmulas usam os nomes em inglês (`SUM`, `IF`, `VLOOKUP`), porque o motor não tem português.

### 3. Desfazer uma gravação errada

1. `planilha.desfazer` sem argumentos lista as versões.
2. `planilha.desfazer` com `confirmar = true` tira a última gravação inteira.
3. Com `versao = N` volta direto para aquela versão.

### 4. `.xlsx` do Excel que não abre

- Confira o tamanho: a leitura para em 50 MB.
- Recursos que o IronCalc ainda não lê (macros, tabelas dinâmicas) somem na importação; os valores ficam.

## Verificação

```bash
cargo test -p zylos-planilha
cargo test -p zylos-ferramentas --lib planilha
```

## Rollback

Desfazer pela ferramenta (passo 3). Para apagar uma planilha, apague `planilhas/<nome>.xlsx` e a pasta `planilhas/.versoes/<nome>/`.
