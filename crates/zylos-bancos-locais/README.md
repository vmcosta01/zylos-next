# zylos-bancos-locais

Leitura, nunca escrita, dos bancos que os programas de mesa usam (F73.7 a 73.9). É a base do
[zylos-ponte](../zylos-ponte/README.md).

| Banco | Como lê |
| --- | --- |
| SQLite | numa cópia privada, com o `-wal`; se o arquivo muda durante a cópia, tenta de novo |
| dBase, FoxPro | leitor próprio: tabela, memos `.dbt` e `.fpt`, índices `.cdx` e `.ndx` |
| Access 97 a 2003 (`.mdb`) | leitor próprio: tabelas, memos e índices; recusa senha, cifra e `.accdb` |
| Firebird, SQL Server, Postgres, MySQL | por rede, só com usuário que não consegue gravar |

Todo erro diz a classe, se adianta tentar de novo e o que fazer. Número e data saem como texto, para
não perder casa decimal.

Os testes com servidor ficam ignorados por padrão e leem o endereço de `ZYLOS_TESTE_PONTE_PG`,
`_MYSQL`, `_FB` e `_MSSQL`:

```sh
cargo test -p zylos-bancos-locais -- --include-ignored
```
