# bridge-anything e REA: o que serve ao zylos (19/12/2026)

## Em uma frase
O bridge-anything ensina um agente a criar uma "ponte" (uma API REST, um servidor MCP e um comando de terminal) para programas que não têm API, como sistema de clínica, ERP antigo ou programa de contabilidade no Windows. O cuidado principal é nunca chutar: cada tabela só é aceita com prova.

## O que é cada coisa
- **bridge-anything** (github.com/duozokker/bridge-anything, licença MIT, Artesiana GmbH): só um roteiro para o agente, 6 arquivos de texto (~22 KB). Não tem código.
- **REA** (github.com/morluto/rea, licença MIT): o motor que o roteiro usa. São ~11 mil arquivos em TypeScript: servidor MCP e linha de comando para inspecionar programas (binários, .NET, Electron, sites, bancos SQLite) e devolver conclusões com prova.

## Como foi feito
Leitura do código, não do README: mapas do roteiro, do guia do REA, das regras de design de ferramentas, da parte de programas de desktop e do código-fonte inteiro (3.847 arquivos), feitos pela GhostCLI (Sonnet 5.5). Depois, leitura completa de 23 arquivos-chave (evidência, desconhecidos, leitura de SQLite, diff de estado, checagem de tarefa, ferramentas MCP) com Opus 5.5, comparação com o código do zylos (master 26a3da8) e com o índice do plano, rascunho da fase com Opus e auditoria por outro modelo (GPTAstra, "aprovar com ajustes"). Os ajustes já estão aplicados abaixo. Os pacotes de leitura ficaram fora do repositório.

## O método do roteiro (7 passos, cada um com uma checagem)
1. **Direito de analisar.** De quem é a instalação, quem autorizou, para quê, e o que o fabricante já oferece. Se a única entrada é furar licença, DRM ou senha cifrada, o agente para.
2. **Onde o dado mora.** Inspeciona a pasta do programa, os arquivos de configuração e o registro do Windows. Reconhece cada tipo de banco pelos rastros que deixa no disco: SQL Server, Firebird, SQL Anywhere, Btrieve, Access, dBase/FoxPro, SQLite, Postgres/MySQL, Caché e Oracle.
3. **Mapear cada área.** Uma tabela só entra no mapa com três provas: a estrutura do banco, o comando achado no código do programa e o "diff de uma ação" (fotografa o banco, faz UMA ação no programa, fotografa de novo e vê o que mudou). Depois confere 3 a 5 registros com a tela. O que não tem prova vai para a lista de perguntas abertas.
4. **Escolher o caminho.** API oficial, depois arquivos de troca que o programa já usa (pastas de importação, HL7 etc.), depois o banco só para leitura, e por último automação de tela. Gravar só pelo caminho que o próprio programa usa e que foi observado, com simulação por padrão, proteção contra repetição e recusa se a versão do programa for desconhecida.
5. **Construir a ponte.** Contrato primeiro, uma camada só sabe os nomes das tabelas, testes com cópia anonimizada.
6. **Ligar o aplicativo à ponte**, nunca direto ao banco.
7. **Publicar (opcional)** no OpenCoupler, um mercado de pontes.

O agente mantém três arquivos: BRIDGE.md (mapa e provas), UNKNOWNS.md (o que ainda não se sabe e como descobrir) e DATA-PROTECTION.md (que dado pessoal a ponte toca e para onde vai).

## O que o zylos já tem
- Livro de evidências assinado, com uma entrada por chamada (14.4 a 14.9). Falta dizer se cada fato foi visto, deduzido ou só suposto, e falta guardar o que ainda não se sabe.
- Operações aprendidas para **sites** sem API (34.6, falta aceite) e importação de OpenAPI (28.8).
- Ações externas sem repetição (32.4), controle do computador (19.G1), conferir clique pela tela (61.11), perguntar a bancos SQLite/Postgres/CSV (47.8), catálogo único que gera API e MCP (56.8), filtro de dado pessoal (35.7).
- **Não tem** nada para programas de desktop: achar onde guardam dados, ler bancos locais como Access, dBase ou Firebird, comparar o banco antes e depois de uma ação, nem gerar uma ponte a partir de um mapa provado.

## Fase F73 "Ponte para programas sem API" (aprovada pelo Victor em 2026-12-19, 14 itens, ~55 dias sem o leitor de Access)

| # | Prio. | O que faz | Encaixe | Dias |
|---|---|---|---|---|
| 73.1 | P0 | **Portão legal e de privacidade antes de tudo:** registra dono, autorização, finalidade e oferta do fabricante; recusa se a única entrada é furar licença/DRM; abre o DATA-PROTECTION.md já no início | crate novo `zylos-ponte` | 3 |
| 73.2 | P0 | **Onde o dado mora:** varre a pasta do programa e o registro do Windows e reconhece o tipo de banco pelos rastros no disco | `zylos-ponte` | 5 |
| 73.3 | P0 | **Diff de uma ação:** fotografa banco e arquivos, faz uma ação no programa, fotografa de novo; linhas comparadas pela chave; o que não dá para confirmar fica "indeciso", nunca inventado | `zylos-ponte`, usa 19.G1, ideia da 72.8 | 5 |
| 73.4 | P0 | **Evidência com grau de certeza:** cada fato marcado como visto, deduzido ou suposto, com origem e limites; lista versionada do que ainda não se sabe | estende o livro (14.4), junto de 56.3 e 72.9 | 5 |
| 73.5 | P0 | **Mapa com três provas:** tabela só entra com estrutura + código + diff + conferência na tela; gera BRIDGE.md e UNKNOWNS.md | `zylos-ponte` | 4 |
| 73.6 | P0 | **Anonimizar antes de sair da máquina:** nomes, CPF, telefones e e-mails trocados em cópias de teste, logs e capturas | estende 35.7 e 57.6 | 3 |
| 73.7 | P1 | **SQLite lido com segurança:** sempre numa cópia (com o arquivo -wal), com prazo, sem rodar nada de dentro do banco | estende 47.8 e 57.2 | 2 |
| 73.8 | P1 | **Leitor de dBase/FoxPro** (arquivos .dbf) só para leitura, em Rust | crate novo `zylos-bancos-locais` | 3 |
| 73.9 | P1 | **Firebird, SQL Server, Postgres e MySQL** só com usuário de leitura numa cópia; a ponte recusa subir se o usuário puder gravar | `zylos-bancos-locais` | 7 |
| 73.10 | P2 | **Leitor de Access antigo (.mdb):** formato fechado, caro; só se um programa real precisar. Access novo (.accdb) fica como "não suportado, declarado" | `zylos-bancos-locais` | 20 |
| 73.11 | P1 | **Ponte gerada:** do mapa provado sai API, MCP e comando de terminal pelo catálogo único. Primeiro só leitura; gravar só pelo caminho observado, com simulação por padrão, sem repetição (32.4) e recusa em versão desconhecida do programa | estende 56.8 | 7 |
| 73.12 | P1 | **Escada de caminhos por área:** prefere API e arquivos de troca (pasta vigiada) antes de automação de tela | usa 59.6 e 19.G1 | 4 |
| 73.13 | P1 | **Ferramentas que não travam o agente:** erro com tipo e remédio, e resposta grande vira resumo + continuação em vez de recusa | estende 60.12 | 3 |
| 73.14 | P2 | **Piloto com 2 programas reais** de teste, com dados anonimizados | testes no PC | 4 |

**Ordem sugerida:** 73.1 → 73.2 → 73.3 + 73.4 → 73.5 + 73.6, e só depois os leitores e a ponte gerada.

## O que NÃO copiar
- **O motor do REA em TypeScript:** o zylos é todo em Rust e já tem servidor MCP próprio. Só aproveitamos as ideias e o formato dos dados.
- **A captura de apps do REA:** só funciona em Linux com X11. No Windows do Victor a automação de tela fica como último recurso.
- **Ler ou gravar no banco do programa em uso:** sempre numa cópia. Gravar repetindo SQL "parecido" pode quebrar o programa: só grava pelo caminho que foi observado.

## Riscos
- **Jurídico e LGPD:** copiar o banco de um cliente é tratar dados pessoais. Por isso o portão legal e o DATA-PROTECTION vêm antes de qualquer leitura (73.1), e as cópias de teste são anonimizadas (73.6).
- **Segurança do PC:** só leitura, em cópia, com prazo e limite de tamanho. Nenhum programa do fabricante é executado pela análise.
