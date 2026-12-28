### 2026-12-28 — 45.7, 46.5, 57.10, 57.15, 60.5, 62.1, 63.18, 65.16 e 72.7: as peças que faltavam

Nove itens que já tinham código, cada um com uma peça por fazer. Rascunho do GPT-6.3 Astra e
revisão do Opus 5.6, pela GhostCLI. Testes na nuvem; nada disto rodou ainda em uso real.

- 🟡 **45.7** A saída de cada etapa de agente é conferida contra a lista de termos proibidos
  antes de ser gravada ou passada adiante, com e sem contrato, e também quando o próprio agente
  grava o arquivo (`apps/zylos-gateway/src/proibidos.rs`, `orchestrate_api.rs`). A lista fica em
  `<dados>/proibidos.txt`; sem o arquivo nada muda, e lista ilegível faz a etapa falhar. O aviso
  diz a linha, nunca o termo. aceite: uma orquestração real barrada por um termo da lista.
- 🟡 **46.5** Cartão da fila do rastro (na fila, enviados, falhas e descartes) na aba Sentinel do
  cockpit (`components/fila_rastro.rs`); sem exportador configurado, o cartão não aparece.
  aceite: o cartão visto com um coletor OTLP de verdade.
- 🟡 **57.10** Nada a escrever: a decisão da pessoa já vai para a memória (`guardar_decisoes`,
  teste `decisao_da_pessoa_vai_para_a_memoria`); o registro é que estava velho. aceite: uso real.
- 🟡 **57.15** A porta do GitHub troca o próprio "Recebi" pelo resultado, no mesmo comentário e
  com os dois marcadores escondidos; se não achar ou não puder editar, comenta como antes
  (`porta_github.rs`). O fechamento de issue só com a correção numa versão já existia em
  `zylos_prs::issues`. aceite: um pedido real numa issue.
- 🟡 **60.5** Os mods instalados do catálogo entram no manifesto de arquivos com dono: atualizar
  não apaga o que a pessoa editou (`--trocar-editados` para trocar mesmo assim) e o novo
  `zylos-cli mods desinstalar` tira só o que continua como foi instalado. As skills já têm o
  próprio `skills.lock`. aceite: instalar, editar e atualizar um mod no PC.
- ✅ **62.1** `semente::para_cada` agora também sorteia as execuções duráveis e a retomada
  (`zylos-agente/src/duravel.rs`) e o contador de quedas do daemon (`supervisor.rs`).
- 🟡 **63.18** Recibos de saída, sentinela, fila de PRs e limpeza da memória gravam marcador, cada
  um com a própria idade máxima, e aparecem em `verificacoes` e nas componentes de
  `GET /health/detalhada`; teste `verificacao_que_parou_vira_alerta`. aceite: ver o alerta no PC.
- 🟡 **65.16** O indexador do mapa do código (`zylos-ferramentas/src/mapa_codigo.rs`) usa a
  proteção: arquivo que parece mal lido é comparado com o texto do commit anterior e mantém a
  versão antiga por uma rodada; teste com git de verdade
  `arquivo_mal_lido_mantem_a_versao_anterior_e_a_ligacao`. aceite: uso real num projeto.
- 🟡 **72.7** O gateway inicia a limpeza da memória uma vez por dia (`limpeza_memoria.rs`;
  `ZYLOS_LIMPEZA_MEMORIA=0` desliga). Apaga o que perdeu a força, contando o uso, e junta as
  repetidas do mesmo dono. O que saiu pode voltar por 180 dias: `GET /cerebro/lapides` e
  `POST /cerebro/lapides/:id/restaurar`, só do próprio tenant. aceite: uma limpeza e uma volta no PC.

Defeitos achados no caminho e consertados: a limpeza apagava só pela idade, mesmo a lembrança
usada ontem; juntava repetidas de donos diferentes; e a lembrança trazida de volta seria apagada
de novo na limpeza seguinte (trazer de volta agora conta como uso). Em `/health/detalhada`, a
componente `backup` saía sempre como desconhecida, porque o código esperava `healthy` e o
marcador diz `Healthy`; agora a situação vem do tipo, não do texto.
