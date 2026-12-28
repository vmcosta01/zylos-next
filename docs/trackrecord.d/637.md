### 2026-12-28 — aceite no PC: 34.15, 34.21 e 52.3 provados com o programa de verdade

Provas da rodada 6, feitas no Windows com a pasta de dados separada e só dados inventados.

Passam a ✅:

- **34.15 ✅** (#548, #576, #601). Na tela de aprovações, "Permitir nesta conversa" liberou só a mesma ferramenta, do mesmo
  bot, na mesma conversa. Apagar, gasto e pedido com CPF ou senha continuaram perguntando (defeito 225 consertado).
  A lista de rotas que o celular alcança pelo túnel é `rota_do_celular`, em `apps/zylos-gateway/src/celular/acesso.rs`,
  coberta pelo teste `lista_de_rotas_do_celular`.
- **34.21 ✅** (#579). Bancada de 20 tarefas com o `claude-sonnet-5-5` e 48 ferramentas, 40 execuções de cada lado, com a
  poda da 52.3 desligada nos dois. Acerto: 40 de 40 com a lista inteira e 40 de 40 com a lista curta. Tokens de entrada:
  1.292.288 contra 522.961 (60% a menos). O que piora com a lista curta: tokens fora do cache 53% maiores (99.648 contra
  152.081), 187 voltas contra 146 e tempo 30% maior; uma execução parou no limite de 20 passos, com a resposta certa.
  Limite da prova: são tarefas fáceis, e com 48 ferramentas, não 255.
- **52.3 ✅** (#364, #622). Defeito 234: a ferramenta podada some da lista, mas aparece pelo nome em `ferramentas.abrir`.
  Com o `claude-sonnet-5-5`, três rodadas com a poda ligada e três sem: 42 de 42 certas. Memória e relógio nunca saem;
  git, planilha e documentos saíram e voltaram quando o modelo os abriu, também num bot com mais de 16 ferramentas.
  Nenhuma resposta disse ter feito o que não fez. Antes do conserto, com a poda, acertava 1 de 4.

Defeitos consertados e conferidos no PC, sem mudar o estado de nenhum item:

- 147: ler cinco vezes o mesmo arquivo custa 1,2025, 1,08 e 1,04 vezes uma leitura (arquivos de 3, 8 e 16 KB); antes,
  2,83, 1,69 e 1,35. O primeiro valor passa um fio do teto de 1,2.
- 226: pedido de bot, cartão de projeto, passo humano e MCP aparecem e somem sozinhos na tela de aprovações em até
  0,4 s. Correção de documento e assimilador não foram testados. Cancelar um fluxo parado num passo humano ainda deixa o
  pedido pendente (defeito 238).
- 126: 14 de 17 frases sobre testes repetidos são entendidas; as três que faltam têm conserto pronto, fora do master.
