<!-- Análise pelo código (clone de 2026-12-11) de minitap-ai/mobile-use. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# mobile-use

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 1. Resumo

O pacote é um framework de automação mobile multiagente escrito em Python, orquestrado via LangGraph (`minitap/mobile_use/graph/graph.py:100-160`). Divide a tarefa em agentes especializados (Planner, Cortex, Executor, Contextor, Orchestrator) para controlar dispositivos Android e iOS. Não há declaração de licença nos arquivos fornecidos. O sistema usa LLMs para planejar, analisar a tela e executar ferramentas, mantendo um "scratchpad" para memória persistente (`minitap/mobile_use/graph/state.py:66-71`).

### 2. Percepção da tela

A árvore de elementos vem nativamente do sistema: no Android, usa a biblioteca `uiautomator2` para obter o XML e o parseia em uma lista plana de dicionários com atributos como `resource-id`, `text` e `bounds` (`minitap/mobile_use/clients/ui_automator_client.py:39-109`). No iOS, usa `idb` ou WDA e achata a hierarquia (`minitap/mobile_use/controllers/ios_controller.py:213-253`).

O agente também recebe captura de tela em base64, comprimida para JPEG (`minitap/mobile_use/controllers/android_controller.py:299-310`), para dar contexto visual ao modelo (`minitap/mobile_use/agents/cortex/cortex.py:85-90`). O prompt do Cortex instrui explicitamente o modelo a combinar a hierarquia e a captura de tela para anular as limitações de cada uma (`minitap/mobile_use/agents/cortex/cortex.md:30-39`). Além disso, o Contextor injeta no estado a data do aparelho e o pacote do app em foco (`minitap/mobile_use/agents/contextor/contextor.py:34-36`).

Não há uso de OCR, set-of-marks ou marcações na imagem no pacote. Se a árvore falhar ou der erro de parse, o sistema apenas registra o erro e retorna uma lista vazia (`minitap/mobile_use/clients/ui_automator_client.py:61-65`), não havendo fallback para OCR. A formatação para o modelo é via injeção direta do JSON da hierarquia e da imagem base64 no prompt (`minitap/mobile_use/agents/cortex/cortex.py:80-90`).

### 3. Espaço de ações

O espaço de ações é rico e executado via ferramentas (`minitap/mobile_use/tools/index.py:27-44`):

- **Toque e gestos**: `tap` e `long_press_on` usam uma estratégia de fallback encapsulada no objeto `Target` (`minitap/mobile_use/tools/types.py:6-24`): tentam primeiro por coordenadas (centro do `bounds`), depois por `resource_id` e por fim por `text` (`minitap/mobile_use/tools/mobile/tap.py:52-120`). `swipe` aceita porcentagens ou coordenadas (`minitap/mobile_use/tools/mobile/swipe.py:104-146`).
- **Texto e Teclado**: `focus_and_input_text` e `focus_and_clear_text` lidam com foco, posicionamento de cursor e limpar campos com retentativas (`minitap/mobile_use/tools/mobile/focus_and_input_text.py:43-86`, `minitap/mobile_use/tools/mobile/focus_and_clear_text.py:115-154`). Há também `erase_one_char`.
- **Apps e Intents**: `launch_app` descobre o pacote usando um agente LLM ("Hopper") que busca na lista de pacotes do aparelho (`minitap/mobile_use/tools/mobile/launch_app.py:21-38`). `open_link` dispara deep links via `adb shell am start` (`minitap/mobile_use/controllers/android_controller.py:171-177`). Há também `stop_app` e `press_key` (Home, Back, Enter).
- **Espera**: `wait_for_delay` pausa a execução para aguardar animações ou atualizações de UI (`minitap/mobile_use/tools/mobile/wait_for_delay.py:18-45`).
- **Shell/ADB direto**: O controlador Android abstrai o `adbutils`, enviando comandos como `input tap`, `input swipe` e `input keyevent` diretamente via shell (`minitap/mobile_use/controllers/android_controller.py:58-88`).
- **Memória**: Ferramentas de bloco de notas (`save_note`, `read_note`, `list_notes`) para memória entre etapas (`minitap/mobile_use/tools/scratchpad.py:18-52`).
- **Execução Sequencial**: Um detalhe crucial é que o `ExecutorToolNode` executa as chamadas de ferramenta *sequencialmente* (não em paralelo) e aborta as chamadas restantes se uma falhar (`minitap/mobile_use/agents/executor/tool_node.py:19-30`).

### Revisão

- **Resumo**: Adicionei âncora para o orquestrador LangGraph (`graph.py:100-160`).
- **Percepção da tela**: Adicionei a instrução do prompt do Cortex sobre combinar hierarquia e screenshot (`cortex.md:30-39`) e a injeção de data/app em foco pelo Contextor (`contextor.py:34-36`).
- **Espaço de ações**: O rascunho omitiu ferramentas essenciais de texto, espera e a arquitetura de execução. Adicionei o objeto `Target` (`types.py:6-24`), as ferramentas de texto (`focus_and_input_text.py:43-86`, `focus_and_clear_text.py:115-154`), a ferramenta de espera (`wait_for_delay.py:18-45`) e a execução sequencial com aborto em falha do `ExecutorToolNode` (`tool_node.py:19-30`).
- **Âncoras originais**: Todas as 11 âncoras do rascunho estavam corretas e foram mantidas.
- **Total de âncoras conferidas**: 17.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

O agente digita usando a ferramenta `focus_and_input_text`, que primeiro foca o elemento (por `resource_id`, coordenadas ou texto) e move o cursor para o fim antes de enviar o texto (`minitap/mobile_use/tools/mobile/focus_and_input_text.py:64-86`). No nível do controlador Android, a digitação usa o método `send_text` do `uiautomator2`, que ativa temporariamente o `FastInputIME` para suportar caracteres especiais e Unicode (como 'ö', e quebras de linha `\n`), restaurando o IME original em seguida (`minitap/mobile_use/clients/ui_automator_client.py:237-252`). Se falhar, há um fallback via ADB shell `input text` com escape manual de caracteres (`minitap/mobile_use/controllers/android_controller.py:121-144`).

Para apagar ou limpar campos, o agente usa `focus_and_clear_text`. A classe `TextClearer` calcula o tamanho do texto e envia comandos de apagar em um loop de até 5 tentativas (`MAX_CLEAR_TRIES`), atualizando a árvore de elementos a cada passo para verificar se o campo esvaziou de fato (`minitap/mobile_use/tools/mobile/focus_and_clear_text.py:115-154`). Também existe a ferramenta `erase_one_char`, que simula a tecla backspace (`KEYCODE_DEL` no Android via ADB, ou tecla 42 no iOS) para apagar caractere por caractere (`minitap/mobile_use/tools/mobile/erase_one_char.py:18-49`, `minitap/mobile_use/controllers/android_controller.py:286-294` e `minitap/mobile_use/controllers/ios_controller.py:313-324`).

5. **Espera e conferência**

O agente não possui um mecanismo automático de "espera de tela assentar" (idle state) nativo no nível de extração de UI, mas conta com a ferramenta `wait_for_delay`, que pausa a execução por um tempo arbitrário em milissegundos (até 60 segundos) para permitir que animações ou transições de UI terminem (`minitap/mobile_use/tools/mobile/wait_for_delay.py:18-46`).

A conferência de sucesso é estritamente baseada em evidências observadas. O prompt do *Cortex* proíbe marcar objetivos como concluídos antecipadamente, exigindo que o *feedback* do *Executor* confirme o sucesso (`minitap/mobile_use/agents/cortex/cortex.md:22-23`). Após ações como digitar ou limpar, o agente atualiza a árvore de UI (`latest_ui_hierarchy`) e lê o texto do elemento para confirmar o estado (`minitap/mobile_use/tools/mobile/focus_and_input_text.py:90-100`).

Na recuperação de erros, a ferramenta de toque (`tap`) usa uma estratégia de fallback em cascata: tenta coordenadas, depois `resource_id` e por fim texto (`minitap/mobile_use/tools/mobile/tap.py:52-120`). O *ExecutorToolNode* executa as ferramentas sequencialmente e aborta as chamadas restantes se uma falhar (`minitap/mobile_use/agents/executor/tool_node.py:19-30` e `minitap/mobile_use/agents/executor/tool_node.py:86-93`). O *Cortex* é instruído a nunca repetir ações que falharam cegamente, mas a mudar a estratégia (`minitap/mobile_use/agents/cortex/cortex.md:9-16`). Se um subobjetivo falha repetidamente, o *Orchestrator* marca o subobjetivo atual como falha (`minitap/mobile_use/agents/orchestrator/orchestrator.py:87-89`), e o grafo de execução (`convergence_gate`) detecta esse estado e roteia para o *Planner* fazer um replanejamento, mantendo o que já foi concluído e pivoteando a estratégia (`minitap/mobile_use/graph/graph.py:45-47` e `minitap/mobile_use/agents/planner/planner.md:52-58`).

6. **Planejamento, memória e reflexão**

O sistema é multiagente com papéis bem definidos:
- **Planner**: Quebra a meta inicial em subobjetivos sequenciais (`minitap/mobile_use/agents/planner/planner.py:25-101`).
- **Orchestrator**: Coordena o fluxo, marca subobjetivos como concluídos e decide se é necessário replanejar (`minitap/mobile_use/agents/orchestrator/orchestrator.py:25-117`).
- **Contextor**: Verifica se o app atual é o app "trancado" (app lock) e decide se deve relançá-lo ou permitir desvio (`minitap/mobile_use/agents/contextor/contextor.py:23-79`).
- **Cortex**: O "cérebro". Analisa a tela (árvore + screenshot) e gera as decisões estruturadas de ação (`minitap/mobile_use/agents/cortex/cortex.py:34-141`).
- **Executor**: As "mãos". Traduz as decisões do Cortex em chamadas de ferramenta (`minitap/mobile_use/agents/executor/executor.py:23-87`).
- **Hopper**: Extrai dados de textos longos (ex: achar o nome do pacote de um app) (`minitap/mobile_use/agents/hopper/hopper.py:23-47`).
- **Outputter**: Gera a resposta final estruturada (`minitap/mobile_use/agents/outputter/outputter.py:18-85`).

A memória de curto prazo é gerenciada pelo *Summarizer*, que poda o histórico de mensagens para no máximo 25 itens (`MAX_MESSAGES_IN_HISTORY`) para evitar estouro de contexto (`minitap/mobile_use/agents/summarizer/summarizer.py:12-36` e `minitap/mobile_use/constants.py:2`). Para memória de longo prazo (explícita), o agente usa um *scratchpad* (bloco de notas) com ferramentas `save_note`, `read_note` e `list_notes`, armazenando pares chave-valor no estado global (`minitap/mobile_use/tools/scratchpad.py:18-124` e `minitap/mobile_use/graph/state.py:66-71`).

O agente decide que terminou quando o grafo de execução (`convergence_gate`) verifica através da função `all_completed` que todos os subobjetivos no plano têm o status `SUCCESS` (`minitap/mobile_use/agents/planner/utils.py:50-51` e `minitap/mobile_use/graph/graph.py:49-51`), fazendo o fluxo convergir para o nó final (`END`). Para responder perguntas ou extrair dados da tela, o *Hopper* busca a informação exata sem reformatar (`minitap/mobile_use/agents/hopper/hopper.md:1-16`), e o *Outputter* compila os pensamentos dos agentes e a última mensagem em um JSON estruturado (`minitap/mobile_use/agents/outputter/outputter.py:18-85`).

---

**Revisão**

- **Âncoras conferidas:** 28 âncoras verificadas no pacote.
- **Correções feitas:**
  - `focus_and_input_text.py` (Seção 4): Âncora `64-84` ajustada para `64-86` para incluir a chamada real de injeção de texto (`_controller_input_text`).
  - `erase_one_char` (Seção 4): Adicionada âncora `minitap/mobile_use/controllers/ios_controller.py:313-324` para comprovar o uso da tecla 42 no iOS, que estava sem apoio no rascunho.
  - `focus_and_input_text.py` (Seção 5): Âncora `89-100` ajustada para `90-100` (início do bloco condicional de verificação de sucesso).
  - `ExecutorToolNode` (Seção 5): Adicionada âncora `86-93` (lógica de abortar em cascata no loop `for`) para complementar a âncora `19-30` (que apontava apenas para a docstring da classe).
  - **Fluxo de replanejamento** (Seção 5): O rascunho dizia que o *Orchestrator* aciona o *Planner*. Corrigido para refletir a arquitetura real do LangGraph: o *Orchestrator* marca o subobjetivo como falha (`orchestrator.py:87-89`), e a `convergence_gate` do grafo (`graph.py:45-47`) é quem detecta o estado de falha e roteia para o *Planner*.
  - **Condição de término** (Seção 6): O rascunho dizia que o *Orchestrator* verifica o status `SUCCESS` para terminar. Corrigido para mostrar que é a `convergence_gate` do grafo (`graph.py:49-51`) que usa `all_completed` (`utils.py:50-51`) para retornar `"end"`.
  - **Classes dos agentes** (Seção 6): Âncoras do *Planner* e *Orchestrator* expandidas para cobrir a declaração da classe (`25-101` e `25-117`), e não apenas o método `__call__`.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

Os prompts do sistema estão espalhados em arquivos `.md` ao lado de cada nó do agente. As regras mais importantes que ditam o comportamento do modelo estão no **Cortex** (o "cérebro" que decide as ações), no **Planner**, no **Executor** e no **Contextor**:

1. **Análise de falhas e não-repetição:** O Cortex deve revisar o histórico de pensamentos para detectar falhas repetidas e mudar a estratégia, sendo proibido tentar a mesma ação cegamente (`minitap/mobile_use/agents/cortex/cortex.md:9-16`).
2. **Isolamento de ações imprevisíveis:** Ações que mudam a tela de forma imprevisível (como `back`, `launch_app`, `stop_app` ou `open_link`) devem ser a **única** ação do turno. O agente deve esperar a nova tela assentar antes de decidir o próximo passo (`minitap/mobile_use/agents/cortex/cortex.md:18-20`).
3. **Evidência estritamente observada:** É proibido marcar um objetivo como completo "no advance" ou por suposição. A conclusão só ocorre se o feedback do Executor confirmar o sucesso visual na tela (`minitap/mobile_use/agents/cortex/cortex.md:22-23`).
4. **Fidelidade de dados:** Em tarefas de extração, o conteúdo deve ser transcrito exatamente como aparece na tela, priorizando a fidelidade sobre a "ajuda" ou formatação (`minitap/mobile_use/agents/cortex/cortex.md:25-26`).
5. **Mira com fallback (Targeting):** Ao mirar em qualquer elemento, o Cortex deve fornecer todos os localizadores disponíveis (resource-id, bounds, text e seus índices) para que o Executor possa tentar um e cair para o outro em caso de falha (`minitap/mobile_use/agents/cortex/cortex.md:43-63`).
6. **Replanejamento inteligente:** Se um plano falhar, o Planner deve manter os subobjetivos já concluídos, usar os pensamentos do agente como fonte da verdade e pivotar a estratégia a partir do estado atual, não do zero (`minitap/mobile_use/agents/planner/planner.md:54-58`).
7. **Executor sem estratégia:** O prompt do Executor proíbe explicitamente que ele raciocine sobre estratégias; seu único papel é parsear as decisões do Cortex e chamar as ferramentas na ordem exata (`minitap/mobile_use/agents/executor/executor.md:38-42`).
8. **Fiscal de App Lock:** O Contextor atua como um agente de compliance, decidindo se um desvio de aplicativo é intencional/necessário ou se o app travado (`locked_app`) deve ser relançado imediatamente (`minitap/mobile_use/agents/contextor/contextor.md:16-28`).

## 8. Avaliação

Não está no pacote. O código fornecido contém apenas a arquitetura do agente (nós LangGraph, ferramentas, controllers e prompts), sem nenhum harness de benchmark (como AndroidWorld), scripts de pontuação, tarefas de teste ou métricas de avaliação declaradas.

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state"):**
  O projeto abandona o `uiautomator dump` via adb shell e usa a biblioteca Python `uiautomator2` (`minitap/mobile_use/clients/ui_automator_client.py:14`), chamando `dump_hierarchy` (`minitap/mobile_use/clients/ui_automator_client.py:262`), que costuma ser mais resiliente a animações de sistema. Além disso, o cliente lida automaticamente com a desinstalação do Maestro (`minitap/mobile_use/clients/ui_automator_client.py:166-178`), que conflita com a conexão do `u2`. O agente também tem a ferramenta `wait_for_delay` (`minitap/mobile_use/tools/mobile/wait_for_delay.py:20`) para pausar a execução e deixar a tela assentar antes de tentar uma nova leitura.
- **09 (versão do Android - OCR leu "16" em vez de "14"):**
  O projeto extrai o texto nativo direto do XML da árvore (`minitap/mobile_use/clients/ui_automator_client.py:74-75`), dispensando OCR para ler valores de campos de texto do sistema. Somado à regra de "Fidelidade de Dados" (`minitap/mobile_use/agents/cortex/cortex.md:25-26`), o agente leria o atributo `text="14"` exato, ignorando ruídos visuais.
- **03 (desligar rotação - não achou interruptor, ignorou painel rápido):**
  O prompt do Cortex instrui explicitamente a rolar a tela inteira antes de concluir que um elemento não existe (`minitap/mobile_use/agents/cortex/cortex.md:84`). O Planner pode replanejar (`minitap/mobile_use/agents/planner/planner.md:54-58`) e o Executor possui a ferramenta `swipe` com suporte a porcentagens (`minitap/mobile_use/tools/mobile/swipe.py:126`), permitindo que o agente decida deslizar do topo para abrir o painel rápido.
- **05 (renomear aparelho - não limpava campo; segundo diálogo):**
  Existe uma ferramenta robusta e dedicada `focus_and_clear_text` (`minitap/mobile_use/tools/mobile/focus_and_clear_text.py:252`). Ela foca no elemento, move o cursor para o fim e apaga em loop (`minitap/mobile_use/tools/mobile/focus_and_clear_text.py:124-154`), verificando a árvore a cada tentativa para garantir que o campo esvaziou. Para o segundo diálogo de aviso, o ciclo contínuo do grafo (`minitap/mobile_use/graph/graph.py:133-158`) lerá a nova tela e o Executor tocará no novo botão usando fallback de localizadores (`minitap/mobile_use/tools/mobile/tap.py:52-120`).
- **02 (tempo limite da tela - falso positivo do verificador):**
  A regra crítica do Cortex proíbe conclusões antecipadas, exigindo evidência observada na tela (`minitap/mobile_use/agents/cortex/cortex.md:22-23` e `104`). O rascunho atribuiu erroneamente essa função de "forçar a leitura pós-ação" ao Orchestrator. Na verdade, o nó `Orchestrator` (`minitap/mobile_use/agents/orchestrator/orchestrator.md:11-15`) não lê a tela; ele apenas coordena a marcação dos subobjetivos com base na lista de IDs (`complete_subgoals_by_ids`) que o Cortex passou, confiando cegamente na validação visual que o Cortex já fez.

## Revisão

- **Seção 7 (Prompts-chave):** Adicionados dois novos pontos que o rascunho omitiu e são cruciais para a arquitetura multi-agente: a regra do **Executor** de não raciocinar sobre estratégia (`executor.md:38-42`) e o papel do **Contextor** como fiscal de App Lock (`contextor.md:16-28`).
- **Seção 8 (Avaliação):** Mantida a afirmação de que não há código de avaliação no pacote, pois a busca por benchmarks, testes ou métricas confirmou a ausência total desses artefatos.
- **Seção 9 (Lições - Árvore que não sai):** Adicionada a menção à remoção automática do pacote Maestro (`ui_automator_client.py:166-178`), que é um detalhe crítico do pacote para evitar que a conexão do UIAutomator2 falhe.
- **Seção 9 (Lições - 02 tempo limite):** Corrigida a atribuição de responsabilidade. O rascunho dizia que o Orchestrator "força o agente a ler a tela". O pacote mostra que o Orchestrator (`orchestrator.md:11-15`) apenas recebe os IDs validados pelo Cortex (`cortex.md:104`), que é o verdadeiro responsável por exigir a evidência observada.
- **Âncoras conferidas:** 21 âncoras de linha/caminho verificadas e validadas (todas as originais do rascunho estavam com os números de linha corretos, apenas a interpretação arquitetural do Orchestrator na seção 9 estava equivocada).
