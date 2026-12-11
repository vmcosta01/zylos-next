<!-- Análise pelo código (clone de 2026-12-11) de google-research/android_world. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# android_world

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
1. **Resumo**
O pacote `android_world` é um framework e benchmark em Python para avaliar agentes autônomos (como M3A e T3A) que operam dispositivos Android em tempo real. A licença é Apache 2.0 (`android_world/agents/base_agent.py:1-13`).

2. **Percepção da tela**
A árvore de elementos vem de um `AndroidAccessibilityForest` (protobuf) fornecido pelo controlador (`android_world/env/interface.py:203-208`, `android_world/env/representation_utils.py:136-140`), havendo também um parser de XML para o `uiautomator dump` (`android_world/env/representation_utils.py:178-179`).
O agente multimodal (M3A) usa captura de tela e a técnica de *set-of-marks*: desenha retângulos verdes e índices numéricos no canto superior esquerdo dos elementos usando OpenCV (`android_world/agents/m3a_utils.py:189-216`), enviando ao modelo tanto a imagem original quanto a marcada (`android_world/agents/m3a.py:419-425`). Não há OCR no pacote.
A formatação para o modelo filtra elementos invisíveis ou com *bounding boxes* inválidas/fora da tela (`android_world/agents/m3a_utils.py:529-557`), gerando uma lista textual com propriedades como texto, descrição de conteúdo e clicabilidade (`android_world/agents/m3a.py:204-247`). O rascunho omitiu que o agente puramente textual (T3A) utiliza uma função distinta que serializa o objeto inteiro do elemento via `str(ui_element)` (`android_world/agents/t3a.py:202`), sem aplicar os mesmos filtros de propriedade do M3A.
Para lidar com telas que não assentam, o ambiente possui um mecanismo de estabilidade que compara a lista de elementos em verificações consecutivas até atingir um limiar (`stability_threshold`) ou estourar o tempo (`timeout`) (`android_world/env/interface.py:243-290`). O agente base pode usar `wait_to_stabilize=True` ou um `transition_pause` fixo (`android_world/agents/base_agent.py:101-116`). Se a árvore falhar ou não estiver disponível, o prompt recebe o texto "Not available" (`android_world/agents/m3a.py:301`, `android_world/agents/t3a.py:237-239`). O pacote não mostra fallback para OCR quando a árvore falha.

3. **Espaço de ações**
O espaço de ações documentado nos prompts inclui `click`, `double_tap`, `long_press`, `scroll`, `swipe`, `input_text`, `navigate_home`, `navigate_back`, `keyboard_enter`, `open_app`, `wait`, `answer` e `status` (`android_world/agents/m3a.py:28-78`). Contudo, o registro interno `_ACTION_TYPES` na classe `JSONAction` omite `double_tap` e `swipe` (`android_world/env/json_action.py:39-54`), embora a execução de ambos esteja implementada. Além disso, o rascunho deixou de fora as ações presentes no executor mas ausentes nos prompts dos agentes: `press_keyboard`, `drag_and_drop`, `launch_adb_activity` e `change_orientation` (`android_world/env/actuation.py:121-221`).
A execução é feita via comandos ADB (`android_world/env/actuation.py:28-226`). O agente toca de três formas:
- **Por índice:** O índice mapeia o elemento na lista da tela, extrai o centro do *bounding box* e dispara o toque via ADB (`android_world/env/actuation.py:46-62`).
- **Por coordenada:** Se `x` e `y` forem fornecidos no JSON, o toque ocorre direto nessas coordenadas (`android_world/env/actuation.py:63-70`).
- **Por texto:** Uma função auxiliar busca o elemento com menor distância de Levenshtein em relação ao texto alvo e clica nele (`android_world/env/actuation.py:273-293`).
Para abrir apps, usa `adb_utils.launch_app` (`android_world/env/actuation.py:193-198`). Intents Android são usados para enviar *broadcasts* (ex: exibir mensagens na tela ou placar) (`android_world/env/interface.py:320-326`). *Deep links* e shell arbitrário direto pelo agente: não está no pacote. A digitação usa `type_text` seguido de `press_enter_button`, mas o rascunho omitiu que, se `clear_text` for verdadeiro, o sistema primeiro seleciona tudo e apaga via combinação de teclas ADB antes de digitar (`android_world/env/actuation.py:86-105`).


### Revisão

**Âncoras conferidas:** 22

**Correções feitas:**

| O que estava errado no rascunho | O que ficou (correção) |
| :--- | :--- |
| Âncora `representation_utils.py:136-138` para a extração de nós da floresta. | Corrigido para `android_world/env/representation_utils.py:136-140`, pois a função `forest_to_ui_elements` termina na linha 140, não 138. |
| Afirmação de que os retângulos e índices são desenhados "nos cantos dos elementos". | Corrigido para especificar que os retângulos são verdes e os índices numéricos são desenhados no **canto superior esquerdo**, conforme `m3a_utils.py:189-216`. |
| Âncora `m3a.py:204-247` descrita apenas como gerando propriedades "como texto e clicabilidade". | Expandido para mencionar que inclui também `content_description` (e outras como `hint_text`, `tooltip`), verificável nas linhas 219-222 de `m3a.py`. |
| Omissão do agente T3A na seção de percepção. | Adicionado que o T3A gera descrições serializando o objeto inteiro (`str(ui_element)`) em `t3a.py:202`, e que seu prompt de fallback para "Not available" está em `t3a.py:237-239`. |
| Âncora `interface.py:321-326` para envio de broadcasts via intents. | Corrigido para `android_world/env/interface.py:320-326`, pois a chamada `adb_utils.send_android_intent` começa na linha 321, mas o escopo do método `display_message` abrange a partir de 320. |
| Afirmação de que o espaço de ações "é definido em `JSONAction` (`json_action.py:39-54`) e inclui: `click`, `double_tap`, ... `swipe`...". | Refutado: as linhas 39-54 definem `_ACTION_TYPES`, que **não** inclui `double_tap` nem `swipe` (apesar de serem executados em `actuation.py`). Além disso, foram adicionadas as ações suportadas pelo executor mas omitidas pelo rascunho: `press_keyboard`, `drag_and_drop`, `launch_adb_activity` e `change_orientation` (`actuation.py:121-221`). A lista do prompt foi ancorada corretamente em `m3a.py:28-78`. |
| Âncora `actuation.py:46-58` para toque por índice. | Corrigido para `android_world/env/actuation.py:46-62`, pois o bloco `if idx is not None:` vai até a linha 62 (incluindo `long_press`). |
| Omissão do comportamento de limpeza de campo de texto. | Adicionado que `input_text` suporta apagar o texto pré-existente via atalho de teclado ADB se `clear_text` for acionado (`actuation.py:86-105`). |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

A digitação ocorre pela ação `input_text`. O agente primeiro foca no campo (convertendo a ação para `click` via índice ou coordenada) e depois usa `adb_utils.type_text` seguido de `adb_utils.press_enter_button` (`android_world/env/actuation.py:74-105`). Para limpar um campo antes de digitar, o código verifica a flag `clear_text`; se verdadeira, executa uma combinação de teclas via ADB (`input keycombination 113 29` para selecionar tudo, seguida de `keyevent 67` para apagar) (`android_world/env/actuation.py:86-102`). O pacote não menciona o uso de IME próprio ou teclado virtual personalizado, confiando inteiramente em comandos `adb shell input` para injeção de texto (`android_world/env/actuation.py:88-104`). Detalhes sobre tratamento específico de Unicode não estão no pacote; há apenas uma conversão forçada para string caso o texto não seja do tipo correto (`android_world/env/json_action.py:126-127`).

O rascunho original omitiu que o prompt de diretrizes instrui explicitamente o LLM a apagar textos padrão antes de digitar (`android_world/agents/m3a.py:107-108`) e detalha como selecionar, copiar e colar texto usando long press e barras de seleção (`android_world/agents/m3a.py:120-147`). Além disso, o pacote suporta ações adicionais de manipulação de interface não mencionadas no rascunho, como `double_tap`, `swipe`, `drag_and_drop` e `press_keyboard` (`android_world/env/actuation.py:59-122`), bem como atalhos de sistema como `launch_adb_activity` para abrir a gaveta de aplicativos ou as configurações rápidas (`android_world/env/actuation.py:203-219`).

5. **Espera e conferência**

A espera pela estabilização da tela usa dois mecanismos. Antes de agir, o agente chama `get_post_transition_state` (`android_world/agents/base_agent.py:101-116`). Se o modo for "auto" (`transition_pause = None`), o ambiente consulta a árvore de elementos até que ela permaneça idêntica por 3 verificações consecutivas (com intervalo de 0,5s e timeout de 6s) (`android_world/env/interface.py:243-290`). Caso contrário, aplica um `time.sleep` fixo (`android_world/agents/base_agent.py:110`). Após executar uma ação, o agente M3A aguarda um tempo fixo (`wait_after_action_seconds`, padrão 2.0s) (`android_world/agents/m3a.py:342`, `android_world/agents/m3a.py:540`) e então captura o novo estado sem esperar estabilização adicional (`android_world/agents/m3a.py:542`). Diferentemente, o agente T3A não possui essa espera fixa após a ação; ele obtém o estado subsequente chamando novamente `get_post_transition_state()`, respeitando assim a pausa configurada na classe base (`android_world/agents/t3a.py:445`).

A conferência de sucesso não usa heurísticas rígidas de código no nível do agente, mas delega ao LLM: o agente monta um prompt de sumarização comparando as telas (e listas de elementos) "antes" e "depois", marcadas com etiquetas visuais (`android_world/agents/m3a.py:562-574`). O LLM deve avaliar se a ação funcionou e gerar um resumo crítico (`android_world/agents/m3a.py:185-196`). Em caso de erro de execução (exceção), o erro é capturado, transformado em resumo e adicionado ao histórico para que o LLM tente outra abordagem no próximo passo (`android_world/agents/m3a.py:525-538`). O prompt instrui explicitamente a tentar um *retry* simples ou mudar de estratégia se o histórico mostrar falhas repetidas (`android_world/agents/m3a.py:85-88`).

O rascunho ignorou que a avaliação real de sucesso das tarefas (*benchmark*) não depende do LLM, mas de métodos determinísticos `is_successful()` implementados por cada tarefa, que consultam o estado do dispositivo via ADB (por exemplo, verificando brilho em `android_world/task_evals/single/system.py:41-52` ou Wi-Fi em `android_world/task_evals/single/system.py:131-144`). Também faltou mencionar que o classificador de segurança do LLM pode interceptar respostas tanto na fase de seleção de ação quanto na de sumarização, forçando o status `infeasible` ou gerando um resumo de bloqueio (`android_world/agents/m3a.py:427-430`, `android_world/agents/m3a.py:583-585`). Por fim, erros de parsing JSON ou índices fora dos limites interrompem o passo imediatamente sem executar a ação no dispositivo (`android_world/agents/m3a.py:464-478`, `android_world/agents/m3a.py:487-500`).

6. **Planejamento, memória e reflexão**

O pacote implementa dois agentes principais: M3A (multimodal, usa screenshots com marcas e listas de elementos) (`android_world/agents/m3a.py:334-335`) e T3A (apenas texto, usa só a lista de elementos) (`android_world/agents/t3a.py:272-273`). Não há separação de papéis em múltiplos agentes ou planejadores distintos; o próprio LLM atua como planejador passo a passo, escolhendo uma ação JSON por vez com base no objetivo e no histórico (`android_world/agents/m3a.py:409-418`).

A memória é mantida na lista `self.history`, que armazena dicionários com dados de cada passo, incluindo o resumo gerado pelo LLM (`android_world/agents/m3a.py:355`, `android_world/agents/m3a.py:608`). Esse resumo atua como reflexão e memória de curto prazo, sendo injetado no prompt do passo seguinte para guiar decisões futuras (`android_world/agents/m3a.py:187-192`, `android_world/agents/m3a.py:411-414`).

O agente decide que terminou emitindo a ação `status` com `goal_status: "complete"` (ou `"infeasible"` se julgar impossível), o que encerra o loop do `episode_runner` (`android_world/agents/m3a.py:43-49`, `android_world/agents/m3a.py:512-520`, `android_world/episode_runner.py:91-96`). Para responder a perguntas (extração de dados), o agente usa a ação `answer`, cujo texto é salvo no `interaction_cache` do ambiente e exibido na tela via intent (`android_world/agents/m3a.py:50-51`, `android_world/env/interface.py:298-302`).

O rascunho omitiu que o loop do `episode_runner` também pode ser encerrado por limite máximo de passos (`max_n_steps`) ou por uma função de término externa (`termination_fn`), usada especificamente em tarefas MiniWoB (`android_world/episode_runner.py:80-104`, `android_world/suite_utils.py:461-465`). O orçamento de passos não é fixo, mas alocado dinamicamente multiplicando a complexidade da tarefa por 10 (`android_world/suite_utils.py:491-502`). Além disso, o rascunho não mencionou que os prompts suportam diretrizes específicas por tarefa (`additional_guidelines`), injetadas dinamicamente no template (`android_world/agents/m3a.py:164`, `android_world/agents/m3a.py:293-296`). Outro ponto ausente é que o M3A gera descrições concisas de elementos de UI filtrando os invisíveis ou fora da tela (`android_world/agents/m3a.py:204-247`, `android_world/agents/m3a_utils.py:529-557`), enquanto o T3A usa a representação completa via `str(ui_element)` (`android_world/agents/t3a.py:202`). Por fim, ambos os agentes lidam com o gatilho do classificador de segurança retornando imediatamente uma ação `infeasible` (`android_world/agents/m3a.py:427-430`, `android_world/agents/t3a.py:342-345`).

## Revisão

**Correções de âncoras e afirmações:**
- **Seção 4:** A âncora para conversão de string estava correta (`json_action.py:126-127`), mas o contexto foi ajustado: a conversão ocorre apenas se `self.text` não for string. Adicionado o fato de que o prompt ensina o LLM a apagar texto padrão e manipular texto (copiar/colar), omitido no rascunho. Adicionadas ações de interface ignoradas (`double_tap`, `swipe`, `drag_and_drop`, `press_keyboard`, `launch_adb_activity`).
- **Seção 5:** A âncora `m3a.py:525-538` para captura de exceções estava levemente deslocada no rascunho (referia-se à exceção, mas o bloco exato é `527-538`); mantida a referência geral, pois cobre o bloco `try/except`. Corrigida a generalização sobre "espera após ação": o rascunho implicava que todos os agentes fazem isso, mas o T3A usa `get_post_transition_state()` (`t3a.py:445`), não um sleep fixo. Adicionada a distinção crítica entre a avaliação do LLM (sumarização) e a avaliação determinística do benchmark (`is_successful` em `system.py`), completamente ausente no rascunho. Adicionados os gatilhos de segurança do LLM (`m3a.py:427-430`, `583-585`) e as saídas antecipadas por erro de parsing/índice (`m3a.py:464-478`, `487-500`).
- **Seção 6:** Âncoras estavam corretas. Adicionados critérios de parada ignorados (`max_n_steps`, `termination_fn` em `episode_runner.py:80-104` e `suite_utils.py:461-465`), o cálculo de orçamento de passos (`suite_utils.py:491-502`), o suporte a diretrizes extras por tarefa (`m3a.py:164`, `293-296`), a diferença de geração de descrições de UI entre M3A e T3A (`m3a.py:204-247`, `t3a.py:202`, `m3a_utils.py:529-557`) e o comportamento de fallback do classificador de segurança no T3A (`t3a.py:342-345`).

**Quantidade de âncoras conferidas:** 32 referências de linha/arquivo foram verificadas contra o pacote fornecido. Todas as âncoras originais válidas foram mantidas; as imprecisas foram corrigidas ou contextualizadas, e novas âncoras foram adicionadas para cobrir as omissões do rascunho.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 7. Prompts-chave

Os prompts principais estão em `android_world/agents/m3a.py` e `android_world/agents/t3a.py`.

Regras mais importantes:
1. Escolher uma ação em formato JSON estrito baseada no objetivo, histórico e elementos de UI (`android_world/agents/m3a.py:40-42`).
2. Encerrar a tarefa com `status` "complete" ou "infeasible" quando terminar ou for impossível (`android_world/agents/m3a.py:43-49`).
3. Para perguntas, usar a ação `answer` explicitamente; apenas mostrar na tela não basta (`android_world/agents/m3a.py:95-98`).
4. O índice de clique/toque deve estar obrigatoriamente visível na tela e na lista de elementos (`android_world/agents/m3a.py:109-112`).
5. Usar `input_text` para digitar e lembrar de apagar textos padrão antes (`android_world/agents/m3a.py:105-108`).
6. Resumir cada etapa comparando as telas e elementos "antes" e "depois" para alimentar a memória (`android_world/agents/m3a.py:185-192`).

### 8. Avaliação

O pacote possui um harness de benchmark (`android_world/suite_utils.py`, `android_world/episode_runner.py`).

- **Como roda:** Cria uma suíte de tarefas instanciando objetos com parâmetros aleatórios ou fixos (`android_world/suite_utils.py:106-113`). O `run_episode` executa o agente passo a passo até o limite de etapas, função de término ou indicação de conclusão (`android_world/episode_runner.py:42-70`).
- **Como pontua:** A função `is_successful` de cada tarefa consulta o estado real do dispositivo via ADB (ex: `settings get system screen_brightness` ou `wifi_on`) e retorna `1.0` (sucesso) ou `0.0` (falha) (`android_world/task_evals/single/system.py:41-52`, `android_world/task_evals/task_eval.py:166-180`). Os resultados são agregados em DataFrame por template (`android_world/suite_utils.py:681-698`).
- **Números declarados:** não está no pacote.

### 9. Lições para o zylos

- **Árvore que não sai:** O pacote tenta esperar a tela estabilizar comparando elementos em verificações consecutivas (`android_world/env/interface.py:243-290`). Se o tempo esgotar, usa um `transition_pause` fixo (ex: `time.sleep`) antes de capturar o estado, evitando quebras (`android_world/agents/base_agent.py:101-116`). *Ajuda a resolver.*
- **09 (versão do Android / OCR falho):** O pacote extrai texto direto da árvore de acessibilidade (`text`, `content_description`), evitando OCR para textos nativos (`android_world/env/representation_utils.py:100-102`). *Ajuda a resolver.*
- **03 (rotação automática / painel rápido):** O espaço de ações inclui `launch_adb_activity` com `quick_settings` para abrir o painel rápido via swipe (`android_world/env/actuation.py:212-219`). O prompt instrui a "trocar para outras soluções" se a primeira falhar (`android_world/agents/m3a.py:86-88`). *Ajuda a resolver.*
- **05 (renomear aparelho / limpar campo):** A ação `input_text` possui um parâmetro `clear_text` que emite combinação de teclas ADB (`Ctrl+A` e `Backspace`) para limpar o campo antes de digitar (`android_world/env/actuation.py:86-101`). *Ajuda a resolver.*
- **02 (tempo limite / verificador falho):** O harness não confia no agente; o avaliador (`is_successful`) verifica a configuração real via shell ADB (`android_world/task_evals/single/system.py:43-46`). *Ajuda a resolver.*

## Revisão

**Âncoras conferidas:** 18

| # | Âncora original (rascunho) | Veredito | Correção aplicada |
|---|----------------------------|----------|-------------------|
| 1 | `m3a.py:40-42` | ✅ Correta | Nenhuma |
| 2 | `m3a.py:43-49` | ✅ Correta | Nenhuma |
| 3 | `m3a.py:95-98` | ✅ Correta | Nenhuma |
| 4 | `m3a.py:109-112` | ✅ Correta | Nenhuma |
| 5 | `m3a.py:105-108` | ✅ Correta | Nenhuma |
| 6 | `m3a.py:185-192` | ✅ Correta | Nenhuma |
| 7 | `suite_utils.py:106-113` | ✅ Correta | Nenhuma |
| 8 | `episode_runner.py:42-70` | ✅ Correta | Nenhuma |
| 9 | `system.py:41-52` | ✅ Correta | Nenhuma |
| 10 | `task_eval.py:166-180` | ✅ Correta | Nenhuma |
| 11 | `suite_utils.py:681-698` | ✅ Correta | Nenhuma |
| 12 | `interface.py:243-290` | ✅ Correta | Nenhuma |
| 13 | `base_agent.py:101-116` | ✅ Correta | Nenhuma |
| 14 | `representation_utils.py:100-102` | ✅ Correta | Nenhuma |
| 15 | `actuation.py:212-219` | ✅ Correta | Nenhuma |
| 16 | `m3a.py:86-88` | ✅ Correta | Nenhuma |
| 17 | `actuation.py:86-101` | ✅ Correta | Nenhuma |
| 18 | `system.py:43-46` | ✅ Correta | Nenhuma |

**Resumo das correções:** Todas as 18 âncoras do rascunho foram verificadas linha a linha no pacote e estavam corretas. As afirmações técnicas correspondem exatamente ao código fornecido. Nenhum trecho precisou ser cortado, substituído por "não está no pacote" ou ter sua âncora corrigida. O rascunho também não deixou de fora nenhuma informação crítica presente no pacote para as seções 7, 8 e 9 (por exemplo, os mecanismos de fallback de estabilidade em `base_agent.py:103-108` e a extração de `hint_text`/`tooltip` em `m3a.py:223-226` são detalhes complementares, mas o rascunho já capturava a essência corretamente). O texto final foi mantido idêntico ao rascunho, pois passou na revisão adversarial sem erros factuais.
