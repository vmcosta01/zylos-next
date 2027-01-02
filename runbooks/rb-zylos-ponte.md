# Runbook: pontes para programas sem API (`crates/zylos-ponte` e `crates/zylos-bancos-locais`, F73)

## Para que serve

Ler, e só quando dá para provar gravar, os dados de um programa que não tem API. O passo a passo e os limites estão em `crates/zylos-ponte/README.md`; os bancos que se leem, em `crates/zylos-bancos-locais/README.md`.

## Configuração

- Nada para ligar: as ferramentas `ponte.*` já vêm no gateway, na API, no MCP e em `zylos ponte`.
- O estado fica em `pontes/<empresa>/<ponte>/` na pasta de dados. `BRIDGE.md` diz o que está provado, `UNKNOWNS.md` o que falta e `DATA-PROTECTION.md` que dado de pessoa a ponte toca.
- Senha de banco nunca vai no pedido: guarde-a no cofre e passe só o nome dela.
- O caminho de volta das pessoas inventadas fica no cofre separado `cofres-ponte`. Sem ele, a cópia de teste não pode ser desfeita.

## Comandos

- `zylos ponte`: lista os passos.
- `zylos ponte <passo> <ponte> nome=valor …`: roda um passo.

## Problemas comuns

- **"sem autorização gravada".** Rode `autorizar` e aprove. Arquivo fora das pastas autorizadas também é recusado.
- **A ponte parou depois de uma atualização do programa.** É de propósito: a versão ou a tabela mudou. Refaça as provas da tabela (`estrutura`, `codigo`, `fotografar`, `conferir_tela`), depois `mapear` e `gerar`.
- **O usuário do banco foi recusado.** Ele pode escrever. Crie um que só leia; a ponte não aceita outro.
- **A tabela ficou fora do contrato.** Faltou prova. `duvidas` diz qual.
- **A gravação falhou no meio.** Veja o livro de provas: `ponte.gravacao_pedida` sem `ponte.gravacao_feita` quer dizer que o resultado precisa ser conferido no programa antes de tentar de novo. Repetir com a mesma `chave` não grava duas vezes.
- **"o banco tem senha" ou "o banco está cifrado" (Access).** A ponte não passa por cima. Peça ao dono do programa uma cópia sem senha, ou use a exportação do programa.
- **Restou `foto-antes.json`.** A segunda foto não foi tirada. O arquivo tem dado de verdade: tire a foto de `depois` ou apague-o.

## Complemento de 2026-12-26: pontes para programas sem API, item por item

Este complemento mostra como a ponte lê um programa sem API e quando ela pode gravar.
Ele não repete o passo a passo do documento atual.

### Como usar (passo a passo simples)

1. Peça a autorização com `ponte.autorizar`.
  A ferramenta pede aprovação sempre.
  Ela grava dono, quem autorizou, finalidade e oferta do fabricante.
  Ela recusa furar licença, DRM ou senha cifrada antes de abrir qualquer arquivo.
2. Deixe a ponte achar onde o dado mora.
  Ela olha a pasta de instalação, as configurações e o registro do Windows.
  Ela não executa o programa para isso.
  Se a busca parar no meio, o resultado é dito como parcial.
3. Leia o banco pela cópia privada.
  O SQLite é lido com o `-wal`, com teto, prazo e sem views.
  O dBase e o FoxPro são só lidos, com memos e índices.
  O Access antigo (`.mdb`, 97 a 2003) é só lido; o `.accdb`, o cifrado e o que tem senha são recusados.
  Os servidores só aceitam usuário sem escrita.
4. Prove uma ação antes de gravar.
  A ponte fotografa o banco e os arquivos antes e depois.
  Ela faz uma ação no programa e compara as duas fotos.
  Só entra no mapa o que tem estrutura, comando do programa, diff e conferência na tela.
  O resto vai para o `UNKNOWNS.md`.
5. Use a ponte gerada.
  A mesma ponte vira API REST, MCP e comando de terminal.
  O comando de terminal é `zylos-cli ponte`.
  A gravação só usa o caminho observado, simulado e aprovado.
  A gravação não se repete.

### Comandos, variáveis e falhas

| Item | O que usar | Onde aparece |
|---|---|---|
| Autorizar | `ponte.autorizar` | `crates/zylos-ponte/src/autorizacao.rs` |
| Listar passos | `zylos-cli ponte` | `crates/zylos-ponte/src/uso.rs` |
| Rodar um passo | `zylos-cli ponte <passo> <ponte> nome=valor …` | `crates/zylos-ponte/src/uso.rs` |
| Arquivo de autorização | `autorizacao.json` | `crates/zylos-ponte/src/autorizacao.rs` |
| Proteção de dados | `DATA-PROTECTION.md` | `crates/zylos-ponte/src/autorizacao.rs` |
| Mapa de provas | `BRIDGE.md` | `crates/zylos-ponte/src/escada.rs` |
| O que não se sabe | `UNKNOWNS.md` | `crates/zylos-ponte/src/mapa.rs` |
| Teste de Firebird | `ZYLOS_TESTE_PONTE_FB` | `crates/zylos-bancos-locais/src/servidores.rs` |
| Teste de SQL Server | `ZYLOS_TESTE_PONTE_MSSQL` | `crates/zylos-bancos-locais/src/servidores.rs` |
| Teste de MySQL | `ZYLOS_TESTE_PONTE_MYSQL` | `crates/zylos-bancos-locais/src/servidores.rs` |
| Teste de Postgres | `ZYLOS_TESTE_PONTE_PG` | `crates/zylos-bancos-locais/src/servidores.rs` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| "sem autorização gravada" | A autorização ainda não foi aprovada. | Rode `ponte.autorizar` e aprove. |
| Arquivo recusado | O arquivo está fora das pastas autorizadas. | Autorize a pasta antes de abrir o arquivo. |
| Usuário do banco recusado | O usuário pode escrever. | Crie um usuário que só leia. |
| Tabela fora do contrato | Faltou uma prova. | Confira qual prova falta com `duvidas`. |
| `foto-antes.json` restou | A segunda foto não foi tirada. | Tire a foto de `depois` ou apague o arquivo. |
| Gravação sem confirmação | Pediu, mas não confirmou. | Confira no programa antes de tentar de novo. |
| Busca parcial | A busca parou no meio. | Rode a busca de novo. |
| Tabela truncada | A tabela foi cortada na leitura. | O resultado fica "indeciso". |
| Arquivo sem pasta listada | A pasta não foi listada. | O resultado fica "não confirmado". |

### Limites e riscos

- Itens 🟡 têm código pronto, mas ainda sem prova em uso real.
  O item 73.2 ainda não varreu uma instalação de teste no Windows do PC.
  O item 73.9 ainda não rodou o de SQL Server num servidor de teste.
- A ponte não fura licença, DRM ou senha cifrada.
- A ponte não executa o programa para achar onde o dado mora.
- A ponte lê o SQLite numa cópia privada com o `-wal`.
- A ponte não executa views nem tabelas virtuais do SQLite.
- A ponte só lê dBase, FoxPro e Access; não grava neles.
- A ponte recusa usuário de servidor que possa gravar.
- A captura de tela em imagem não é mascarada.
- Cobertura ausente nunca vira "não existe".
- A gravação só usa o caminho observado, simulado e aprovado.
- O comando SQL só é usado no SQLite.
- Nos outros bancos, a gravação usa a pasta de importação do programa.
- A gravação não se repete.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 73.1 | Portão legal e de privacidade antes de tudo: ferramenta `ponte.autorizar` grava dono, quem autorizou, finalidade e oferta do fabricante; recusa furar licença, DRM ou senha cifrada antes de abrir qualquer arquivo; `ponte.autorizar` pede aprovação sempre. | `crates/zylos-ponte/src/autorizacao.rs` |
| 73.2 | Onde o dado mora: varre a pasta de instalação, configurações e registro do Windows, sem executar o programa; leitura do registro compilada para Windows, não rodada. | `crates/zylos-ponte/src/varredor.rs`, `crates/zylos-ponte/src/conexoes.rs` e `crates/zylos-ponte/src/registro.rs` |
| 73.3 | Diff de uma ação: fotografa banco e arquivos, faz uma ação no programa, compara as duas fotos; arquivo sem pasta listada fica "não confirmado" e tabela truncada fica "indeciso". | `crates/zylos-ponte/src/foto.rs` |
| 73.4 | Evidência com grau de certeza: cada fato do livro ganha `confianca`, autoridade, limitações e cobertura; lista versionada do que não se sabe; cobertura ausente nunca vira "não existe". | `crates/zylos-evidence-ledger/src/certeza.rs` e `crates/zylos-evidence-ledger/src/desconhecidos.rs` |
| 73.5 | Mapa com três provas: tabela só entra no mapa com estrutura do banco, comando do programa, diff e conferência na tela; o resto vai para o `UNKNOWNS.md`. | `crates/zylos-ponte/src/mapa.rs` e `crates/zylos-ponte/src/codigo.rs` |
| 73.6 | Anonimizar antes de sair da máquina: nomes, CPF, telefones e e-mails trocados por marca antes do modelo; cópia de teste com pessoas inventadas. Limite: captura de tela em imagem não é mascarada. | `crates/zylos-egress/src/pessoal.rs`, `crates/zylos-egress/src/mascara.rs` e `crates/zylos-ponte/src/copia_teste.rs` |
| 73.7 | SQLite lido com segurança: sempre numa cópia privada com o `-wal` (teto de tamanho, prazo e sem views). | `crates/zylos-bancos-locais/src/sqlite.rs` e `crates/zylos-bancos-locais/src/copia.rs` |
| 73.8 | Leitor de dBase/FoxPro (`.dbf`, índices `.cdx/.ndx`, memos `.dbt/.fpt`) só leitura. | `crates/zylos-bancos-locais/src/dbf.rs` e `crates/zylos-bancos-locais/src/indices_dbf.rs` |
| 73.9 | Firebird, SQL Server, Postgres e MySQL só com usuário de leitura numa cópia ou servidor de teste. | `crates/zylos-bancos-locais/src/servidores.rs` |
| 73.10 | Leitor de Access antigo (`.mdb` do Access 97 a 2003) só leitura; `.accdb` recusado com explicação. | `crates/zylos-bancos-locais/src/access/` |
| 73.11 | Ponte gerada: do mapa provado sai API REST, MCP e comando de terminal pelo catálogo; grava só o caminho observado, simulado e aprovado, sem repetição; SQL só em SQLite. | `crates/zylos-ponte/src/contrato.rs`, `crates/zylos-ponte/src/ferramentas.rs`, `crates/zylos-ponte/src/uso.rs` e `crates/zylos-ponte/src/gravacao.rs` |
| 73.12 | Escada de caminhos por área: API oficial → arquivos de troca que o programa já usa → banco direto; com o motivo no `BRIDGE.md`. | `crates/zylos-ponte/src/escada.rs` |
| 73.13 | Ferramentas da ponte que não travam o agente: erro com tipo (`selecao`, `nao_repetir`, `indeciso`), nova tentativa e remédio; resposta grande vira resumo e continuação. | `crates/zylos-ponte/src/entrega.rs` |

## Ver também

- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
