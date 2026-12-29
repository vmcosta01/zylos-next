# zylos-ponte

Pontes para programas que não têm API (F73): lê, e só quando dá para provar grava, os dados de um
programa fechado instalado na máquina. O método vem do bridge-anything e do REA (ambos MIT),
reescrito em Rust.

## Como se faz uma ponte

Cada passo é uma ferramenta dos bots, uma operação da API (`POST /api/v1/operacoes/ponte.<passo>`) e
um comando (`zylos ponte <passo> <ponte> nome=valor …`; `zylos ponte` lista todos).

1. `autorizar`: de quem são os dados, para quê, quais pastas e como ler. Pede aprovação sempre. Sem
   isto nada roda. Furar licença, DRM ou senha cifrada não é aceito.
2. `procurar` e `fonte`: acha o banco (pasta, configurações, registro do Windows) e guarda qual é.
3. As provas de cada tabela: `estrutura`, `codigo` (o comando do programa que usa a tabela),
   `fotografar` antes e depois de UMA ação, e `conferir_tela` em três linhas.
4. `mapear` dá nomes públicos e marca o que é dado pessoal; `duvidas` lista o que falta saber;
   `caminho` escolhe entre API oficial, arquivo de troca, banco só leitura e tela.
5. `gerar`: o contrato, só com as tabelas provadas. Depois, `consultar` e `continuar`.
6. Para gravar: `registrar_gravacao` repete o que uma ação fotografada fez, `simular_gravacao` testa
   numa cópia e `gravar` faz exatamente o que foi aprovado. A mesma `chave` nunca grava duas vezes.

Programa numa versão que a ponte não provou, ou tabela com outra estrutura: a ponte para e pede a
prova de novo.

## Dados de pessoas

- Na conversa, o dado vai etiquetado e o provedor do modelo só vê uma marca (`[[NOME_1]]`). A pessoa,
  no cockpit e na API, vê o dado de verdade. Pelo MCP, onde há outro modelo, sai `[NOME]`.
- Valor de linha não vai para o livro de provas nem para os arquivos da ponte. A foto de `antes` tem
  dado de verdade e é apagada na foto de `depois`.
- `copia_teste` troca as pessoas por inventadas. O caminho de volta fica só no cofre das pontes.

O que se guarda fica em `<dados>/pontes/<empresa>/<ponte>/`: `DATA-PROTECTION.md`, `BRIDGE.md` (o que
está provado), `UNKNOWNS.md` (o que não se sabe) e os arquivos de estado.

## Limites de hoje

- Gravação por comando SQL só em SQLite; nos outros bancos, pela pasta de importação do programa.
- Uma foto de tela feita pelo bot não passa pela troca de nomes: confira a tela por texto.
- Access: só o `.mdb` do Access 97 a 2003, sem senha. O `.accdb` (2007 em diante) é reconhecido e
  recusado; peça ao programa uma exportação ou uma cópia em `.mdb`.

## Provas com programas de verdade

`.github/workflows/ponte-piloto.yml` faz, com dados inventados, uma ponte inteira para o Fossil
(chamados) e outra para o Joplin (notas) num Windows descartável, lê o registro desse Windows e lê um
SQL Server com três agrupamentos. O teste do piloto é `tests/piloto.rs`.
