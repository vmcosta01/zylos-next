# HANDOFF F73 — Ponte para programas sem API

> **Situação em 2027-01-01:** 14 itens no registro: 14 concluídos ✅, contando o 73.10, provado no registro do PR #711.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F73 foi aprovada pela pessoa dona do sistema em 2026-12-19, com 14 itens. O objetivo é criar uma ponte (API, MCP e comando de terminal) para programas que não têm API, sem chutar: cada tabela só entra no mapa com prova. A análise de referência está em `docs/reverse-engineering/bridge-anything-2026-12-19.md`.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 73.1 | Autorização com dono, finalidade e oferta do fabricante; recusa furar licença, DRM ou senha cifrada antes de abrir arquivo | `crates/zylos-ponte/src/autorizacao.rs` |
| 73.2 | Varredura da pasta, das configurações e do registro do Windows, sem executar o programa | `crates/zylos-ponte/src/varredor.rs` |
| 73.3 | Diferença do banco e dos arquivos antes e depois de uma ação; o que não dá para afirmar fica não confirmado ou indeciso | `crates/zylos-ponte/src/foto.rs` |
| 73.4 | Fatos com grau de certeza e lista versionada do que não se sabe | `crates/zylos-evidence-ledger/src/certeza.rs` |
| 73.5 | Tabela só entra no mapa com todas as provas; o resto vai para o `UNKNOWNS.md` | `crates/zylos-ponte/src/mapa.rs` |
| 73.6 | Dado pessoal trocado por marca antes do modelo; cópia de teste com pessoas inventadas | `crates/zylos-ponte/src/copia_teste.rs` |
| 73.7 | SQLite lido numa cópia privada com o `-wal`, com teto, prazo e sem views | `crates/zylos-bancos-locais/src/sqlite.rs` |
| 73.8 | dBase e FoxPro com memos e índices, só leitura | `crates/zylos-bancos-locais/src/dbf.rs` |
| 73.9 | Firebird, Postgres, MySQL e SQL Server só com usuário sem escrita | `crates/zylos-bancos-locais/src/servidores.rs` |
| 73.10 | `.mdb` do Access 97 e do 2000 a 2003, só leitura; senha, cifra e `.accdb` recusados com explicação | `crates/zylos-bancos-locais/src/access/` |
| 73.11 | API, MCP e `zylos ponte` pelo mesmo catálogo; gravação só pelo caminho observado, simulado e aprovado | `crates/zylos-ponte/src/contrato.rs` |
| 73.12 | Escada de caminhos por área, com o motivo no `BRIDGE.md` | `crates/zylos-ponte/src/escada.rs` |
| 73.13 | Erro com classe, nova tentativa e remédio; resposta grande vira resumo e continuação | `crates/zylos-ponte/src/entrega.rs` |
| 73.14 | Piloto com Fossil 2.28 e Joplin 3.7.1 em máquinas do GitHub, com dados inventados | `crates/zylos-ponte/tests/piloto.rs` |

## 3. Blockers Conhecidos

- **73.3 com banco em servidor:** a comparação responde "nada mudou" mesmo quando o programa gravou. Vale para Postgres, MySQL, SQL Server, Firebird e pasta de dBase. O conserto está escrito e ainda não entrou; até lá, use a comparação só com SQLite e Access.

Os outros limites não impedem o uso:

- 73.6: dado pessoal dentro de imagem (captura de tela) não é mascarado.
- 73.10: `.accdb` e arquivo com senha ou cifra não são lidos.
- 73.11: gravação por SQL só em SQLite.
- 73.14: com um agente pelo laço do zylos, só o Fossil foi provado; no Joplin as chamadas do modelo foram repassadas à mão.

## 4. Próximo Passo Esperado

Usar a ponte com um programa de verdade do escritório, quando houver um que precise, começando por `ponte.autorizar`.

## 5. Perguntas Abertas

Nenhuma. A auditoria isolada está em [`evals/audits/f73-audit.md`](../../evals/audits/f73-audit.md): aprovada com ressalvas, com um achado alto (o do 73.3, acima) e quatro baixos.
