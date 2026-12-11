# Pedido: comparativo dos agentes de celular e itens propostos para o zylos

Você recebe:
- as análises por código de 10 projetos de agente de celular (cada uma revisada por outro modelo, com
  âncoras `caminho:linha` do repositório correspondente);
- o relatório da nossa comparação com o google/artemis no mesmo emulador (`artemis-resultado.md`);
- a descrição do estado atual do zylos (abaixo).

Regras: use só o que está nas análises e no relatório; mantenha as âncoras como `projeto/caminho:linha`.
Não proponha copiar código: todas as propostas são para reimplementar a IDEIA em Rust (e, onde não houver
outro jeito, um app Android mínimo em Kotlin, que o plano do zylos já permite só para acessibilidade).
O Portal do droidrun (mobilerun-portal) é AGPL-3.0: dele, só ideias. Português do Brasil, direto.

## Estado atual do zylos (Rust, controla o celular por adb)
- Ferramentas `mobile.*`: `tela` (árvore via `uiautomator dump`; quando a árvore não sai, captura + OCR local
  `ocrs` com texto e coordenadas; filtro `contendo` que devolve só as linhas que contêm o texto), `captura`
  (imagem para o modelo), `tocar` (por índice, texto, id ou coordenada; confere depois comparando árvore ou
  capturas; `esperar_ver`), `digitar` (com `limpar: true` = MOVE_END + 120 DEL), `tecla`, `deslizar`, `abrir`
  (app, intent, URL), `fluxo` (sequência). Sem shell adb livre para o agente (decisão de segurança).
- Modos: rápido (um modelo age) e cuidadoso (um segundo modelo confere cada ação).
- Falhas reais na nossa rodada D4 (Android 14, emulador):
  a) telas de Configurações onde o `uiautomator dump` responde "could not get idle state" (árvore não sai);
  b) 09 versão do Android: o valor "14" ficava abaixo da borda ou cortado pelo filtro `contendo`; o agente
     respondeu "16" lendo a imagem;
  c) 03 rotação automática: não achou o interruptor em Configurações (rotação por postura) e não tentou o
     painel rápido;
  d) 05 renomear aparelho: não limpava o campo; diálogo extra de aviso depois do OK;
  e) 02 tempo limite: afirmou que fez sem ter feito (verificador não pegou);
  f) custo: execuções que estouram o teto de US$ 1 por ler capturas (imagens) a cada passo.
- Placar: zylos rodada 5 rápido 13/30, cuidadoso 14/30; Artemis Flash 8/10, Pro 4/10 (1 repetição,
  Pro usando shell adb).

## Seções da saída (o pedido diz quais escrever em cada parte)
A. **Tabela comparativa**: uma linha por projeto (os 10 + zylos): percepção da tela, fonte da árvore,
   OCR/marcações, ações (shell adb?), texto (como apaga), espera/conferência, planejamento/verificador,
   benchmark/número declarado (se a análise trouxer), licença.
B. **O que cada um faz melhor que o zylos hoje**, organizado pelas falhas a–f acima (para cada falha, os
   projetos que a resolvem e como, com âncora), e o que o android_world oferece para rodarmos as tarefas
   dele contra o zylos.
C. **Itens propostos F53.x** (numerados F53.1, F53.2…): para cada um — o que construir; como (em Rust, e o
   Kotlin mínimo se precisar); por quê (qual falha resolve e qual projeto inspira, com âncora); esforço
   (P/M/G); prioridade (P0/P1/P2); como medir que funcionou. Ordene por prioridade.
