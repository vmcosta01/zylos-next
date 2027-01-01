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

### 5. Na tela do projeto (congelar e filtrar)

- **Congelar painéis**: a caixa ao lado de "Desfazer" prende as primeiras linhas (até 2) e a primeira coluna enquanto a grade rola. Fica gravado no próprio `.xlsx`, então o Excel abre do mesmo jeito. Pela API dá até 10 linhas e 10 colunas.
- **Filtrar**: escolha a coluna, escreva o texto e aperte Filtrar. Aparecem as linhas cuja coluna contém o texto (sem diferença de maiúsculas), com o número real de cada uma, até 200. A linha de cabeçalho (ou as linhas congeladas) fica de fora. "Limpar" volta à grade inteira. O filtro só mostra: não apaga nem esconde nada no arquivo.

### 6. Dados de um banco Postgres

A ferramenta `dados.perguntar` também lê um banco Postgres, só para consulta. Quem instala o zylos põe o endereço do banco numa variável de ambiente `ZYLOS_DADOS_PG_` seguida do nome em maiúsculas (por exemplo `ZYLOS_DADOS_PG_VENDAS`), e o agente pede pelo nome em minúsculas (`banco = "vendas"`). A consulta roda numa transação só de leitura, com tempo limite, e a senha nunca aparece nas mensagens de erro. Use um usuário do banco que só tenha permissão de leitura.

## Verificação

```bash
cargo test -p zylos-planilha
cargo test -p zylos-ferramentas --lib planilha
cargo test -p zylos-ferramentas --lib dados
cargo test -p zylos-gateway --test projetos_api planilha
```

## Rollback

Desfazer pela ferramenta (passo 3). Para apagar uma planilha, apague `planilhas/<nome>.xlsx` e a pasta `planilhas/.versoes/<nome>/`.

## Ver também

- [Runbook: HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores (zylos)](../runbooks/rb-zylos-integracoes.md)
