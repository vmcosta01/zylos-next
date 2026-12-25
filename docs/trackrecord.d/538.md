### 2026-12-24 — F73: pontes para programas sem API (73.1 a 73.9 e 73.11 a 73.13)

- **73.1** ✅ Portão legal antes de tudo (`crates/zylos-ponte/src/autorizacao.rs`): dono, quem autorizou, finalidade e oferta do fabricante; recusa furar licença, DRM ou senha cifrada antes de abrir qualquer arquivo; escreve o `DATA-PROTECTION.md`. `ponte.autorizar` pede aprovação sempre.
- **73.2** 🟡 Onde o dado mora (`crates/zylos-ponte/src/varredor.rs`, `conexoes.rs`, `registro.rs`): pasta de instalação, configurações e registro do Windows, sem executar o programa; busca parada no meio é dita como parcial. A leitura do registro foi compilada para Windows, não rodada. aceite: varrer uma instalação de teste no Windows do PC.
- **73.3** ✅ Diff de uma ação (`crates/zylos-ponte/src/foto.rs`): linhas pela chave primária, ou linha inteira e ocorrência; arquivo sem pasta listada fica "não confirmado" e tabela truncada fica "indeciso".
- **73.4** ✅ Fatos com confiança, autoridade, limitações e cobertura, e lista versionada do que não se sabe (`crates/zylos-evidence-ledger/src/certeza.rs`, `desconhecidos.rs`). Cobertura ausente nunca vira "não existe".
- **73.5** ✅ Tabela só entra no mapa com estrutura, comando do programa, diff e conferência na tela (`crates/zylos-ponte/src/mapa.rs`, `codigo.rs`); o resto vai para o `UNKNOWNS.md`.
- **73.6** ✅ Dado pessoal trocado por marca antes de ir ao modelo (`crates/zylos-egress/src/pessoal.rs`, `mascara.rs`) e cópia de teste com pessoas inventadas, com o caminho de volta só no cofre (`crates/zylos-ponte/src/copia_teste.rs`). Limite: captura de tela em imagem não é mascarada.
- **73.7** ✅ SQLite lido numa cópia privada com o `-wal`, com teto, prazo e sem views (`crates/zylos-bancos-locais/src/sqlite.rs`, `copia.rs`).
- **73.8** ✅ dBase e FoxPro com memos e índices, só leitura (`crates/zylos-bancos-locais/src/dbf.rs`, `indices_dbf.rs`).
- **73.9** 🟡 Firebird, Postgres, MySQL e SQL Server só com usuário sem escrita (`crates/zylos-bancos-locais/src/servidores.rs`). Testado em Postgres, MariaDB e Firebird de verdade, com dados inventados. aceite: rodar o de SQL Server num servidor de teste.
- **73.10** ⬜ Leitor de Access antigo: o plano manda começar só quando um programa real precisar. Hoje a ponte reconhece o arquivo e diz que não lê.
- **73.11** ✅ Ponte gerada do mapa provado: API, MCP e `zylos ponte` pelo mesmo catálogo (`crates/zylos-ponte/src/contrato.rs`, `ferramentas.rs`, `uso.rs`). Grava só o caminho observado, simulado e aprovado, com chave sem repetição (`gravacao.rs`): comando SQL só em SQLite; nos outros, pela pasta de importação do programa.
- **73.12** ✅ Escada de caminhos por área, com o motivo no `BRIDGE.md` (`crates/zylos-ponte/src/escada.rs`).
- **73.13** ✅ Erro com classe, nova tentativa e remédio; resposta grande vira resumo e continuação (`crates/zylos-ponte/src/entrega.rs`).
- **73.14** ⬜ Piloto com 2 programas de teste: depende do PC.
