# Comparativo dos agentes de celular (2026-12-11)

Estudo pedido para o zylos tirar o maior placar possível no celular, aprendendo com o google/artemis e
outros 9 projetos parecidos. Método: clone de cada repositório, pacote com os arquivos-chave numerados por
linha, análise por código escrita pelo gpt-6-astra e revisada (refutação das âncoras) pelo
claude-opus-5-5, em conversas separadas pela GhostCLI; um arquivo por repositório nesta pasta. O comparativo
seguiu o mesmo esquema. A parte C foi escrita duas vezes: a primeira versão deixou de fora a fonte da
árvore por acessibilidade, o IME próprio, a espera da tela e o harness do android_world, e foi refeita.
Licenças: o Portal do droidrun é AGPL-3.0 (só ideias); os demais analisados são MIT ou Apache-2.0
conforme os arquivos LICENSE dos clones. Nada aqui copia código: os itens F53.x são para reimplementar
as ideias em Rust (e um app Kotlin mínimo só para acessibilidade, como o plano já permite).

Números do nosso emulador (rodada 5 do zylos e comparação com o Artemis): ver
`evals/mobile/tarefas-resultado.md` e `evals/mobile/artemis-resultado.md`.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
# A. Tabela comparativa

Legenda: **Shell adb** indica se o agente pode rodar comandos arbitrários no aparelho; **Árvore** é a fonte primária da estrutura de UI; **SoM** significa *set-of-marks* (marcações visuais sobre a captura); **A11y** é o serviço de acessibilidade do Android; **VLM** é modelo de linguagem com visão.

| Projeto | Percepção da tela | Fonte da árvore | OCR / marcações | Ações (shell adb?) | Texto (como apaga) | Espera / conferência | Planejamento / verificador | Benchmark / número declarado | Licença |
| **zylos** | Árvore + fallback OCR local (`ocrs`) | `uiautomator dump` | OCR local, sem SoM | `mobile.*` via adb input/am (sem shell livre) | MOVE_END + 120 DEL | Comparação de árvore/captura; `esperar_ver`; modo cuidadoso (segundo modelo) | Rápido (1 modelo) / Cuidadoso (2 modelos) | Rodada D4 (3 reps): rápido 13/30, cuidadoso 14/30 | Interna |
| **android_world** | Árvore + captura original e marcada | `AndroidAccessibilityForest` (protobuf) ou `uiautomator dump` (`android_world/env/representation_utils.py:136-179`) | Sem OCR; SoM com retângulos verdes e índices no canto superior esquerdo via OpenCV (`android_world/agents/m3a_utils.py:189-216`) | ADB click/swipe/input; ações extras como `launch_adb_activity` e `change_orientation`; sem shell livre para o agente (`android_world/env/actuation.py:28-226`, `android_world/env/actuation.py:121-221`) | `clear_text`: select all + backspace via keycombo ADB (`android_world/env/actuation.py:86-105`) | Estabilização por comparação de elementos consecutivos (`android_world/env/interface.py:243-290`); LLM sumariza antes/depois (`android_world/agents/m3a.py:562-574`); avaliador determinístico externo `is_successful()` (`android_world/task_evals/single/system.py:41-52`) | M3A/T3A passo a passo; classificador de segurança força `infeasible` (`android_world/agents/m3a.py:427-430`) | Harness próprio (`episode_runner`); números não declarados no pacote (`android_world/episode_runner.py:42-70`) | Apache 2.0 (`android_world/agents/base_agent.py:1-13`) |
| **AppAgent** | Árvore filtrada + captura | `uiautomator dump` (`scripts/and_controller.py:119`) | Sem OCR; etiquetas numéricas desenhadas na imagem (`scripts/utils.py:47`) | tap/text/swipe/grid/back via ADB input; sem shell livre (`scripts/prompts.py:49-78`, `scripts/and_controller.py:133`) | Apenas `input text`; não possui rotina de apagar (`scripts/and_controller.py:143-145`) | Sleep fixo configurável (`scripts/task_executor.py:281`); refletor visual só na exploração autônoma (`scripts/self_explorer.py:179`); quebra se dump falhar (`scripts/task_executor.py:147-148`) | Single-agent; reflexão compara imagens antes/depois apenas no explorer (`scripts/prompts.py:182-223`) | Não há benchmark no pacote | Não declarada |
| **midscene** | Árvore parseada por regex + captura | `uiautomator dump --compressed` (`packages/android/src/ui-tree-capture.ts:117`) | Sem OCR, sem SoM | Toque/gestos por coordenadas; expõe `RunAdbShell` livre (`packages/android/src/device.ts:557-575`) | MOVE_END + 100 pares alternados backward/forward delete via keyevents (`packages/android/src/device.ts:1685-1699`) | Retry 3x com timeout 5s (`packages/android/src/ui-tree-capture.ts:8-10`); barreira de frame pós-ação em bloco `finally` (`packages/android/src/visual-action-registry.ts:24-30`) | Planejador externo em `@midscene/core`; stdout do shell vai como feedback (`packages/android/src/device.ts:567-573`) | Não há benchmark no pacote | Não declarada |
| **mobile-mcp** | Árvore filtrada + captura paralela | `mobilecli dump ui` (padrão) ou `uiautomator dump` legado (`src/mobile-device.ts:335`, `src/android.ts:490`) | Sem OCR, sem SoM | Ferramentas MCP; legado usa `adb shell` direto; suporta batch com delay até 10s (`src/server.ts:764-1155`, `src/server.ts:1437-1445`) | `fillText("")` substitui/apaga o campo inteiro (`src/server.ts:1014-1032`, `src/robot.ts:145-149`) | Retry até 10x no dump legado (`src/android.ts:489-497`); batch com `listElementsAtEnd` (`src/server.ts:1491-1497`) | Servidor MCP sem planejador próprio; cliente LLM decide (`src/server.ts:154-161`) | Não há benchmark no pacote | Não declarada |
| **mobile-use** | Árvore achatada + captura base64 | `uiautomator2` Python (`minitap/mobile_use/clients/ui_automator_client.py:39-109`) | Sem OCR, sem SoM | Ferramentas via `adbutils` (tap/swipe/shell) (`minitap/mobile_use/controllers/android_controller.py:58-88`) | `focus_and_clear_text` apaga em loop verificando a árvore (`minitap/mobile_use/tools/mobile/focus_and_clear_text.py:115-154`) | `wait_for_delay` manual (`minitap/mobile_use/tools/mobile/wait_for_delay.py:18-45`); Cortex exige evidência observada (`minitap/mobile_use/agents/cortex/cortex.md:22-23`) | Multiagente LangGraph (Planner/Cortex/Executor/Orchestrator); convergência por grafo (`minitap/mobile_use/graph/graph.py:100-160`, `minitap/mobile_use/graph/graph.py:45-47`) | Não há benchmark no pacote | Não declarada |
| **MobileAgent** | Apenas captura (pixels redimensionados) | Nenhuma (lista esvaziada explicitamente) (`mobile_agent_v3.py:427`) | Sem OCR, sem SoM (oculta ativamente overlays de A11y) (`mobile_agent_v3.py:160`) | Coordenadas absolutas via subprocess ADB/HDC; sem shell livre (`mobile_v3/utils/android_controller.py:26-59`) | Prompt instrui selecionar e apagar/backspace longo (`gui_owl.py:69`, `mobile_agent_v3.py:116`) | Sleep fixo 2-8s (`run_mobileagentv3.py:232-234`); ActionReflector classifica A/B/C comparando telas (`mobile_agent_v3_agent.py:336-340`) | Multiagente (Manager/Executor/ActionReflector/Notetaker) (`mobile_agent_v3_agent.py:7-46`) | Usa harness AndroidWorld; números não declarados no pacote | Apache 2.0 (`mobile_v3/utils/new_json_action.py:1-13`) |
| **mobilerun-portal** | Árvore via A11y nativo + captura | Serviço de Acessibilidade no aparelho (`app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:52`) | Sem OCR, sem SoM | API HTTP/WS; sem shell adb (cliente externo controla) | IME próprio calcula seleção total e substitui (`app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:257-260`) | Timeout 2s retorna snapshot degradado (`app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:49-84`); IME verifica antes/depois (`InputConnectionTextEditor.kt:167-171`) | Apenas "braço" executor; sem LLM/planejador interno | Não há benchmark no pacote | AGPL-3.0 (ideias apenas) |
| **mobilerun** | Árvore via Portal + captura com grid | Serviço de Acessibilidade (Portal) (`mobilerun/tools/ui/provider.py:339-388`) | Sem OCR; grid de coordenadas sobre imagem (`mobilerun/tools/helpers/images.py:110-131`) | Click/swipe/type por índice ou coordenada; sem shell livre (`mobilerun/agent/utils/signatures.py:138-356`) | Parâmetro `clear=True` repassado ao driver (`mobilerun/agent/utils/actions.py:418`) | Retry 7x com backoff crescente + recuperação do Portal (`mobilerun/tools/ui/provider.py:86-194`); Manager compara estados (`mobilerun/agent/manager/manager_agent.py:313-335`) | Multiagente (Manager/Executor/FastAgent) (`mobilerun/agent/droid/droid_agent.py:265-272`) | Não há benchmark no pacote | Não declarada |
| **Open-AutoGLM** | Apenas captura (screencap) | Nenhuma | Sem OCR, sem SoM | Pseudo-código Python parseado via AST; ADB monkey/input; sem shell livre (`phone_agent/actions/handler.py:332-387`) | Broadcast `ADB_CLEAR_TEXT` via ADB Keyboard (`phone_agent/adb/input.py:40-53`) | Delays configuráveis pós-ação (`phone_agent/config/timing.py:37-76`); sem verificador automático | Single-agent VLM (`autoglm-phone-9b` padrão) (`phone_agent/model/client.py:19`) | Não há benchmark no pacote | Não declarada |
| **phone-use** | Árvore A11y + captura anotada (fallback cego) | Snapshot de acessibilidade do backend (`packages/phone-use/src/agent.ts:35`) | Sem OCR; SoM azul/laranja via SVG/sharp (`packages/phone-use/src/annotate.ts:43-116`) | Primitivas tap/fill/swipe; sem shell adb direto (`packages/phone-use/src/skill-actions.ts:14-61`) | `fill` apaga o campo inteiro antes de inserir (`packages/phone-use/src/task.ts:434-436`) | `waitForText`/polling (`packages/phone-use/src/driver.ts:266-268`); `verifyOutcome` checa expectativas (`packages/phone-use/src/verification.ts:61-96`) | Loop tool-calling max 25 iterações; regra de duas greves contra loops (`packages/phone-use/src/tools.ts:72-83`) | Infraestrutura Zod; números não declarados no pacote | Não declarada |
| **Artemis** | Captura + extração de UI | Específico do framework (usa shell adb) | Não detalhado nas análises dos 10 projetos | Possui ferramenta `run_adb_command` (shell livre para ler/gravar configs diretamente) | Não detalhado nas análises dos 10 projetos | Verificador dedicado (checker node) | Flash (1 modelo) / Pro (multi-node) | 1 repetição: Flash 8/10, Pro 4/10 (Pro usou shell em 9/10 tarefas) | Proprietário (Google) |

---

## Revisão da parte A

As seguintes correções foram aplicadas ao rascunho original para garantir aderência estrita ao material fornecido:

1. **Inclusão do Artemis:** O rascunho omitiu o Artemis, embora o pedido exija uma linha para os 10 projetos + zylos e forneça o relatório `artemis-resultado.md`. Adicionada a linha do Artemis documentando seu uso de shell livre (`run_adb_command`), placar (Flash 8/10, Pro 4/10) e o fato de o Pro ter usado shell em 9 das 10 execuções.
2. **android_world - Ações omitidas:** O rascunho listava apenas "ADB click/swipe/input". Adicionadas as ações presentes no executor mas ausentes nos prompts: `launch_adb_activity` e `change_orientation` (`android_world/env/actuation.py:121-221`).
3. **android_world - Avaliação determinística:** A coluna de conferência mencionava apenas o LLM sumarizando. Adicionado o avaliador determinístico `is_successful()` (`android_world/task_evals/single/system.py:41-52`), que é o mecanismo real de pontuação do benchmark.
4. **android_world - Segurança e Licença:** Adicionado o classificador de segurança que força `infeasible` (`android_world/agents/m3a.py:427-430`) e ancorada a licença Apache 2.0 (`android_world/agents/base_agent.py:1-13`).
5. **AppAgent - Ação `back` omitida:** Adicionado suporte ao botão de voltar (`scripts/and_controller.py:133`), ignorado pelo rascunho.
6. **midscene - Correção técnica de limpeza:** Corrigido de "100 pares backward/forward delete" para "100 pares *alternados*", conforme revisão do pacote.
7. **midscene - Barreira de frame:** Precisão adicionada indicando que o callback roda dentro de um bloco `finally` (`packages/android/src/visual-action-registry.ts:24-30`).
8. **mobile-mcp - Batch e Delay:** Adicionada menção ao `listElementsAtEnd` (`src/server.ts:1491-1497`) e especificado que o delay no batch é limitado a 10s (`src/server.ts:1437-1445`).
9. **mobile-use - Arquitetura de término:** Substituída a descrição genérica de planejamento pela menção à convergência por grafo (`minitap/mobile_use/graph/graph.py:45-47`), corrigindo a atribuição errônea de leitura de tela ao Orchestrator (quem lê é o Cortex).
10. **MobileAgent - Ocultação ativa de SoM:** Corrigido de "não usa" para "oculta ativamente overlays de A11y" (`mobile_agent_v3.py:160`). Ancorada a licença Apache 2.0 (`mobile_v3/utils/new_json_action.py:1-13`).
11. **zylos - Repetições:** Adicionado "(3 reps)" na coluna de benchmark para contextualizar a diferença metodológica frente ao Artemis (1 repetição), conforme `artemis-resultado.md`.
12. **Consistência geral:** Todas as âncoras foram verificadas contra as revisões adversariais do material de origem, removendo generalizações e substituindo por comportamentos codificados exatos.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## B. O que cada um faz melhor que o zylos hoje

Esta seção cruza as seis falhas reais da rodada D4 do zylos com as soluções encontradas nos 10 projetos analisados e no relatório do Artemis. Todas as referências usam o formato `projeto/caminho:linha`. Nenhuma proposta aqui sugere copiar código; são ideias para reimplementação em Rust (ou app Android mínimo em Kotlin, onde o plano do zylos já permite acessibilidade).

### Falha a) Árvore que não sai ("could not get idle state")

O zylos trava quando o `uiautomator dump` não devolve o XML em telas de Configurações animadas. Vários projetos superam isso sem abandonar o fluxo:

- **midscene** aplica retentativa estruturada: até 3 tentativas com timeout de 5 segundos por comando interno de dump/cat e pausa de 250 ms entre elas (`midscene/packages/android/src/ui-tree-capture.ts:8-10`). Se todas falham, propaga o erro exato agregando as mensagens em vez de travar silenciosamente (`midscene/packages/android/src/ui-tree-capture.ts:238-240`).
- **mobile-mcp** vai além e tenta até 10 vezes seguidas quando recebe "null root node" (`mobile-mcp/src/android.ts:488-502`), usando um timeout global de 30 segundos por execução (`mobile-mcp/src/android.ts:70-71`).
- **mobilerun** usa backoff crescente (atrasos fixos de 1s, 2s, 3s, 5s, 8s, 10s) por até 7 tentativas. Se a leitura falha repetidamente, um gatilho de recuperação reinicia o serviço de acessibilidade do Portal, o servidor TCP e o teclado IME no aparelho (`mobilerun/mobilerun/tools/ui/provider.py:86-194`, `mobilerun/mobilerun/tools/ui/provider.py:339-388`). Se a árvore for irrecuperável, cai para um provedor apenas de captura de tela com grade de coordenadas (`mobilerun/mobilerun/tools/ui/screenshot_provider.py:25-116`).
- **phone-use** detecta automaticamente "árvore cega" (contêineres opacos sem rótulos úteis, exigindo área mínima de 40.000 pixels) e aciona captura set-of-marks como fallback visual (`phone-use/packages/phone-use/src/blind-tree.ts:106-149`, `phone-use/packages/phone-use/src/blind-tree.ts:10-12`). Além disso, reintenta leituras que falham por erros recuperáveis (`phone-use/packages/phone-use/src/recovery.ts:2-35`).
- **mobilerun-portal** (AGPL-3.0, apenas ideia) não usa `uiautomator`; lê a árvore via Serviço de Acessibilidade e implementa um portão (`A11yReadGate`) com timeout rígido de 2 segundos (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/api/ApiHandler.kt:94`). Se estourar, serve o último snapshot válido em cache marcado como degradado (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:71-74`).
- **MobileAgent** e **Open-AutoGLM** eliminam a dependência do XML por completo, operando puramente por visão (VLM) sobre capturas de tela (`MobileAgent/mobile_v3/utils/android_controller.py:15`, `Open-AutoGLM/phone_agent/adb/screenshot.py:46-74`).
- **AppAgent** não resolve o erro do dump (ele também quebra o laço se retornar `"ERROR"` — `AppAgent/scripts/task_executor.py:147-148`), mas oferece a ação `grid()`, que desenha uma grade sobre a captura de tela para tocar por área/subárea quando a árvore falha (`AppAgent/scripts/utils.py:63-95`, `AppAgent/scripts/task_executor.py:117-139`).
- **android_world** possui mecanismo de estabilidade que compara listas de elementos consecutivas até atingir um limiar ou timeout (`android_world/android_world/env/interface.py:243-290`), caindo para `transition_pause` fixo na classe base caso contrário (`android_world/android_world/agents/base_agent.py:101-116`).

### Falha b) 09 versão do Android (OCR leu "16" em vez de "14", valor cortado)

O filtro `contendo` do OCR local do zylos cortou o texto ou o modelo alucinou pela imagem.

- **android_world**, **mobile-mcp**, **mobile-use** e **phone-use** extraem o texto nativo direto dos atributos da árvore de acessibilidade/XML (`text`, `value`, `content_description`), dispensando OCR para dados estruturados (`android_world/android_world/env/representation_utils.py:100-102`, `mobile-mcp/src/format-elements.ts:29-31`, `mobile-use/minitap/mobile_use/clients/ui_automator_client.py:74-75`, `phone-use/packages/phone-use/src/driver.ts:148-149`).
- **AppAgent**, **MobileAgent** e **Open-AutoGLM** enviam a imagem inteira ao modelo de visão (MLLM/VLM) sem filtros heurísticos de substring, permitindo que o modelo leia o contexto espacial completo (`AppAgent/scripts/model.py:30-70`, `MobileAgent/gui_owl.py:238`, `Open-AutoGLM/phone_agent/agent.py:158`).
- **midscene** entrega a árvore completa parseada com coordenadas ajustadas por pixel ratio, evitando recortes visuais (`midscene/packages/android/src/ui-tree.ts:132-141`).

### Falha c) 03 rotação automática (não achou o interruptor, ignorou o painel rápido)

O zylos procurou o toggle apenas na árvore de Configurações e falhou.

- **midscene** expõe a ação `pullDownRaw` calculada a 15% da altura da tela para abrir o painel rápido (`midscene/packages/android/src/device.ts:2480-2499`) e permite executar comandos diretos via `RunAdbShell` (`midscene/packages/android/src/device.ts:2819-2837`).
- **android_world** inclui `launch_adb_activity` com `quick_settings` para abrir o painel via swipe (`android_world/android_world/env/actuation.py:212-219`).
- **mobile-mcp** força a configuração diretamente via shell ADB (`settings put system accelerometer_rotation 0`), ignorando a interface gráfica (`mobile-mcp/src/android.ts:475-480`). O relatório do Artemis confirma que o modo Pro acertou essa tarefa exatamente com esse comando pelo shell (`artemis-resultado.md`).
- **phone-use** possui primitivas dedicadas para switches (`toggleField`). A função `flipHere` mira especificamente na borda direita do retângulo do elemento, pois o centro costuma falhar em interruptores (`phone-use/packages/phone-use/src/task.ts:686-689`).
- **mobile-use** instrui explicitamente o agente Cortex a rolar a tela inteira antes de concluir que um elemento não existe (`mobile-use/minitap/mobile_use/agents/cortex/cortex.md:84`).
- **AppAgent** recorre ao modo `grid()` para tocar em áreas arbitrárias não mapeadas pela árvore (`AppAgent/scripts/prompts.py:74-78`).

### Falha d) 05 renomear aparelho (não limpava o campo; diálogo extra após OK)

O zylos usou MOVE_END + 120 DEL, que falhou, e assumiu o fim do fluxo após o primeiro OK.

- **midscene** implementa a rotina mais robusta: toca no elemento, envia MOVE_END (keycode 123) e depois 100 pares alternados de backward/forward delete (keycodes 67 e 112), contornando bugs de OEMs como Huawei/HarmonyOS onde Ctrl+A falha (`midscene/packages/android/src/device.ts:1666-1699`). Se o teclado some, toca novamente para restaurar o foco (`midscene/packages/android/src/device.ts:1657-1663`).
- **android_world** suporta `clear_text` via combinação de teclas ADB (selecionar tudo + apagar) (`android_world/android_world/env/actuation.py:86-102`).
- **mobile-use** usa a ferramenta `focus_and_clear_text`, que apaga em loop de até 5 tentativas, relendo a árvore a cada passo para confirmar que o campo esvaziou (`mobile-use/minitap/mobile_use/tools/mobile/focus_and_clear_text.py:115-154`).
- **mobilerun-portal** (ideia AGPL-3.0) substitui o texto inteiro via IME customizado selecionando do índice 0 ao fim e aplicando `commitText` vazio (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:257-260`). Para diálogos duplos, usa polling ativo (`waitForUiAction`) buscando o botão do segundo alerta (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/api/ApiHandler.kt:1050-1063`).
- **phone-use** lida com diálogos bloqueantes através de `clearBlockingAlerts`, que aceita dispensar múltiplos alertas em sequência (`phone-use/packages/phone-use/src/driver.ts:276-278`).
- **Open-AutoGLM** dispara o broadcast `ADB_CLEAR_TEXT` via ADB Keyboard para limpar o campo de forma confiável antes de digitar (`Open-AutoGLM/phone_agent/adb/input.py:40-53`).

### Falha e) 02 tempo limite (afirmou que fez sem ter feito; verificador não pegou)

O zylos confiou na ausência de erro do ADB ou na palavra do modelo.

- **android_world** não confia no LLM para pontuar no benchmark. O avaliador usa métodos determinísticos `is_successful()` que consultam o estado real do dispositivo via ADB (ex: `settings get system screen_off_timeout`) (`android_world/android_world/task_evals/single/system.py:41-52`).
- **phone-use** proíbe confiar em mensagens de sucesso no prompt (`phone-use/packages/phone-use/src/agent.ts:47`). No código, exige verificação pós-ação relendo o estado com `observe({expect: ...})` (`phone-use/packages/phone-use/src/agent.ts:39`) e validando expectativas contra o snapshot real (`phone-use/packages/phone-use/src/verification.ts:61-96`). Além disso, bloqueia mecanicamente loops com `isLoopingAction` se a mesma ação repetir duas vezes nas últimas seis etapas (`phone-use/packages/phone-use/src/tools.ts:72-83`).
- **mobile-use** proíbe o Cortex de marcar objetivos como concluídos antecipadamente, exigindo feedback visual do Executor (`mobile-use/minitap/mobile_use/agents/cortex/cortex.md:22-23`).
- **MobileAgent** usa o nó `ActionReflector` para comparar screenshots "antes" e "depois" e classificar o resultado em Sucesso (A), Página errada (B) ou Sem mudanças (C) (`MobileAgent/android_world/agents/mobile_agent_v3_agent.py:336-340`).
- **AppAgent** tira captura antes e depois na exploração autônoma e usa um refletor para decidir se a ação foi `INEFFECTIVE` (`AppAgent/scripts/self_explorer.py:93`, `AppAgent/scripts/self_explorer.py:179`, `AppAgent/scripts/prompts.py:198-201`).
- **midscene** injeta o stdout do shell como `planningFeedback` para o modelo validar o estado real antes de concluir (`midscene/packages/android/src/device.ts:567-573`).
- **mobilerun** obriga o encerramento via chamada estruturada à ferramenta `complete(success, message)`, interceptada e validada pelo framework (`mobilerun/mobilerun/agent/fast_agent/fast_agent.py:644-680`).

### Falha f) Custo (estoura US$ 1 por ler capturas a cada passo)

Enviar imagens grandes para modelos de visão a cada iteração destrói o orçamento.

- **phone-use** só anexa a captura set-of-marks quando a detecção de árvore cega falha (`phone-use/packages/phone-use/src/blind-tree.ts:10-12`), poupando tokens visuais na maioria dos passos.
- **Open-AutoGLM** remove a imagem da última mensagem do contexto após cada step (`Open-AutoGLM/phone_agent/agent.py:205`), mantendo apenas o histórico textual para evitar inchaço.
- **mobile-mcp** instrui explicitamente o cliente a preferir `mobile_list_elements_on_screen` (texto estruturado) em vez de screenshots, e agrupa comandos em `mobile_batch_commands` para reduzir idas e vindas (`mobile-mcp/src/server.ts:104-110`).
- **android_world** filtra elementos invisíveis ou fora da tela antes de gerar descrições para o modelo (`android_world/android_world/agents/m3a_utils.py:529-557`), reduzindo o tamanho do prompt.

### O que o android_world oferece para rodarmos as tarefas dele contra o zylos

O pacote `android_world` fornece um harness de benchmark completo e reutilizável (Apache 2.0). Ele cria suítes de tarefas instanciando objetos com parâmetros aleatórios ou fixos (`android_world/android_world/suite_utils.py:106-113`) e executa o agente passo a passo via `run_episode` até o limite de etapas, função de término ou conclusão (`android_world/android_world/episode_runner.py:42-70`). O orçamento de passos é alocado dinamicamente multiplicando a complexidade da tarefa por 10 (`android_world/android_world/suite_utils.py:491-502`).

A pontuação não depende do LLM: a função `is_successful` de cada tarefa consulta o estado real do dispositivo via ADB (ex: brilho, Wi-Fi) e retorna `1.0` ou `0.0` (`android_world/android_world/task_evals/single/system.py:41-52`, `android_world/android_world/task_evals/task_eval.py:166-180`). Os resultados são agregados em DataFrame por template (`android_world/android_world/suite_utils.py:681-698`). Isso permite adaptar o zylos como um agente externo (implementando a interface esperada) e avaliar seu desempenho de forma determinística e automatizada nas mesmas tarefas sistêmicas onde ele falhou na rodada D4.

---

## Revisão da parte B

| O que estava no rascunho | Correção aplicada | Motivo / Âncora |
| **Falha a - midscene:** "timeout de 5 segundos por comando" | Corrigido para "timeout de 5 segundos por comando interno de dump/cat" e adicionado que o erro propagado agrega as mensagens. | A análise mostra que o timeout de 5s aplica-se aos comandos internos (`ui-tree-capture.ts:9`) e que o erro final é agregado (`ui-tree-capture.ts:238-240`). |
| **Falha a - mobilerun:** "reinicia o serviço de acessibilidade... e o servidor TCP" | Adicionado que a recuperação também restaura o teclado IME do Portal. | A análise aponta que `setup_keyboard` faz parte da recuperação (`provider.py:379-386`). |
| **Falha a - phone-use:** "detecta automaticamente 'árvore cega' (contêineres opacos sem rótulos)" | Adicionados os critérios técnicos: "sem rótulos úteis, exigindo área mínima de 40.000 pixels". Também adicionada a menção ao `readWithRecovery`. | A análise detalha que o módulo exige área mínima de 40.000 px para evitar falsos positivos (`blind-tree.ts:118-141`) e cita o helper de recuperação (`recovery.ts:2-35`). |
| **Falha a - AppAgent:** "ele também quebra o laço se retornar 'ERROR'" | Adicionada a âncora exata da ruptura. | A análise ancora a ruptura em `scripts/task_executor.py:147-148`. |
| **Falha e - android_world:** "não confia no LLM para pontuar. O benchmark usa..." | Ajustado para "não confia no LLM para pontuar no benchmark. O avaliador usa...". | A análise faz distinção crítica: o *agente* M3A delega conferência de ações ao LLM via sumarização, mas o *benchmark/harness* avalia deterministicamente. O rascunho original generalizava indevidamente. |
| **Falha e - mobile-use:** "exigindo feedback visual do Executor" | Mantido, mas revisado o contexto arquitetural. | A análise corrigiu o rascunho anterior que atribuía a validação ao Orchestrator; é de fato o Cortex que exige evidência observada (`cortex.md:22-23`). O rascunho desta Parte B já estava correto neste ponto. |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## C. Itens propostos F53.x

### F53.1 — Serviço de acessibilidade para árvore de UI (Kotlin mínimo)
- **O que construir:** App Android mínimo em Kotlin rodando um `AccessibilityService` que expõe a árvore de nós via socket local ou HTTP, substituindo o `uiautomator dump`. Deve incluir timeout de leitura e cache do último snapshot válido marcado como "degradado" se o binder travar.
- **Como:** Kotlin (`MobilerunAccessibilityService.kt`, permitido pelo plano do zylos apenas para acessibilidade). O serviço coleta as raízes de janela e exporta JSON. Rust conecta via loopback e lê com timeout estrito.
- **Por quê:** Resolve a falha (a) persistente em telas animadas. Retentativas do dump não resolvem quando o sistema nega o estado ocioso continuamente. Inspirado no Portal do mobilerun-portal (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:677-698`) e no gate de timeout (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:71-74`), além do helper do Artemis (`artemis-resultado.md`).
- **Esforço:** G | **Prioridade:** P0
- **Como medir:** Tarefa 01 ou tela de Configurações animada deve retornar a árvore sem erro de "idle state".

### F53.2 — Retentativa estruturada e validação XML do `uiautomator dump`
- **O que construir:** Enquanto o app Kotlin (F53.1) não estiver instalado, substituir a tentativa única por um loop de 3 tentativas (timeout 5s, pausa 250ms) ou até 10 rápidas. Validar se o XML contém `<hierarchy` seguido de espaço ou `>`, e `</hierarchy>`.
- **Como (Rust):** Envolver a chamada ao adb em `tokio::time::sleep` e aplicar regex antes de parsear.
- **Por quê:** Mitiga a falha (a) intermitente. Inspirado no midscene (`midscene/packages/android/src/ui-tree-capture.ts:8-10`, `midscene/packages/android/src/ui-tree-capture.ts:26-34`) e mobile-mcp (`mobile-mcp/src/android.ts:488-502`).
- **Esforço:** P | **Prioridade:** P0
- **Como medir:** Log deve mostrar retentativas; execuções não devem abortar na primeira falha transitória.

### F53.3 — Cache degradado da última árvore válida
- **O que construir:** Guardar o último XML válido em memória. Se o dump estourar o limite (F53.2), devolver o cache marcado como "degradado", reutilizando apenas se tiver menos de 750ms e pertencer ao mesmo pacote/atividade/resolução.
- **Como (Rust):** `Arc<Mutex<Option<(String, Instant, Metadata)>>>` verificado no método `tela()`.
- **Por quê:** Evita travamento total na falha (a). Ideia do mobilerun-portal (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:71-74`, `mobilerun-portal/app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:677-698`).
- **Esforço:** M | **Prioridade:** P0
- **Como medir:** Forçar falha de dump e confirmar que o agente recebe nós antigos válidos sem abortar.

### F53.4 — Digitação e limpeza por IME próprio
- **O que construir:** Substituir a limpeza por keyevents (MOVE_END + DEL) por um IME customizado no aparelho que receba texto via broadcast/socket, limpe o campo selecionando tudo e substituindo por vazio via `commitText`, e confira o resultado antes/depois.
- **Como:** Kotlin mínimo para o IME (`MobilerunKeyboardIME`). Rust envia o texto e o comando de limpeza. Conferência via snapshot do `InputConnection`.
- **Por quê:** Resolve a falha (d) onde o zylos não limpava o campo. Keyevents falham em ROMs específicas e perdem o foco. Inspirado no Portal (`mobilerun-portal/app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:257-260`, `mobilerun-portal/app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:167-171`), no `focus_and_clear_text` do mobile-use (`minitap/mobile_use/tools/mobile/focus_and_clear_text.py:115-154`) e no `fill` do phone-use (`phone-use/packages/phone-use/src/task.ts:434-436`).
- **Esforço:** G | **Prioridade:** P0
- **Como medir:** Tarefa 05 deve apagar o nome antigo completamente antes de digitar o novo.

### F53.5 — Verificador por evidência de tela (sem shell livre)
- **O que construir:** Impedir que o agente afirme sucesso sem evidência. Após ações mutantes, o verificador exige uma nova leitura da tela (árvore ou OCR) buscando o valor esperado. Não usar comandos `settings get` ou `getprop` diretos no verificador, pois o zylos bloqueia shell livre por segurança e validar via adb mede o benchmark, não a capacidade visual do agente em tarefas novas.
- **Como (Rust):** Gancho no executor que invalida o estado e força chamada a `tela()` comparando o texto extraído com a meta antes de aceitar "concluído".
- **Por quê:** Resolve a falha (e) onde o modelo mentiu sobre o tempo limite. Inspirado na regra de evidência observada do Cortex (`minitap/mobile_use/agents/cortex/cortex.md:22-23`), na proibição de confiar em mensagens de sucesso do phone-use (`phone-use/packages/phone-use/src/agent.ts:47`) e no `ActionReflector` do MobileAgent (`MobileAgent/android_world/agents/mobile_agent_v3_agent.py:336-340`).
- **Esforço:** M | **Prioridade:** P0
- **Como medir:** Tarefa 02 deve falhar explicitamente se a tela pós-ação não contiver o novo valor lido por texto.

### F53.6 — Espera ativa pela estabilização da tela
- **O que construir:** Antes de ler a árvore após uma ação, aguardar a tela assentar. Comparar a lista de elementos em verificações consecutivas até ficarem idênticas por 3 vezes (intervalo de 0,5s, timeout de 6s), ou aplicar pausa configurável.
- **Como (Rust):** Loop de polling chamando `tela()` e comparando o hash dos nós visíveis, similar ao `get_post_transition_state`.
- **Por quê:** Evita ler árvores incompletas durante animações. Inspirado no android_world (`android_world/env/interface.py:243-290`, `android_world/agents/base_agent.py:101-116`), no `wait_for_delay` do mobile-use (`minitap/mobile_use/tools/mobile/wait_for_delay.py:18-45`) e no `waitForAppReady` do phone-use (`phone-use/packages/phone-use/src/readiness.ts:8-49`).
- **Esforço:** M | **Prioridade:** P0
- **Como medir:** Ações seguidas de transições de tela não devem mais gerar erros de parse ou cliques em coordenadas erradas.

### F53.7 — Extração estrutural de dados (responder pelo texto)
- **O que construir:** Para perguntas (ex: versão do Android), buscar o par rótulo-valor diretamente nos atributos `text` ou `content_description` dos nós da árvore, ignorando o filtro `contendo` e o OCR de imagem.
- **Como (Rust):** Percorrer a árvore procurando nós adjacentes ao rótulo solicitado e extrair o texto exato do atributo.
- **Por quê:** Resolve a falha (b) onde o OCR cortou o "14" e o modelo leu "16" na imagem. Inspirado no Hopper/Outputter do mobile-use (`minitap/mobile_use/agents/hopper/hopper.py:23-47`, `minitap/mobile_use/agents/outputter/outputter.py:18-85`), no `readField` do phone-use (`phone-use/packages/phone-use/src/driver.ts:148-149`) e na extração do android_world (`android_world/env/representation_utils.py:100-102`).
- **Esforço:** M | **Prioridade:** P1
- **Como medir:** Tarefa 09 deve responder "14" lendo o XML, sem enviar captura de tela ao modelo.

### F53.8 — Modo grid visual como fallback de percepção
- **O que construir:** Se a árvore falhar e o cache estiver vazio, dividir a captura de tela em grade numerada e enviar apenas essa imagem ao modelo para toque por coordenadas relativas.
- **Como (Rust):** Usar a crate `image` para desenhar linhas e índices sobre o screencap.
- **Por quê:** Permite interação quando o XML não sai ou o elemento não está mapeado (falhas a e c). Ideia do AppAgent (`AppAgent/scripts/utils.py:63-95`, `AppAgent/scripts/prompts.py:74-78`) e do ScreenshotOnlyStateProvider do mobilerun (`mobilerun/mobilerun/tools/ui/screenshot_provider.py:25-116`).
- **Esforço:** M | **Prioridade:** P1
- **Como medir:** Desativar o uiautomator manualmente e confirmar que o agente completa a ação usando a grade.

### F53.9 — Detecção de árvore cega e ativação de visão
- **O que construir:** Analisar a árvore retornada; se contiver apenas contêineres opacos sem texto legível (com área mínima de 40k pixels para evitar falsos positivos em ícones), forçar envio de captura anotada ao modelo.
- **Como (Rust):** Função `is_blind_tree` iterando nós, calculando área e checando atributos vazios.
- **Por quê:** Evita agir cego em telas nativas mal mapeadas. Inspirado no phone-use (`phone-use/packages/phone-use/src/blind-tree.ts:106-141`).
- **Esforço:** M | **Prioridade:** P1
- **Como medir:** Abrir app com WebView opaco e verificar troca automática para captura.

### F53.10 — Gesto dedicado para painel rápido
- **O que construir:** Adicionar à ferramenta `deslizar` um atalho `painel_rapido: true` que calcula o ponto de partida a 15% da altura da tela e desliza 50% para baixo.
- **Como (Rust):** Calcular coordenadas via `adb shell wm size` e disparar `input swipe`.
- **Por quê:** Resolve a falha (c) onde o agente não tentou o painel rápido. Inspirado no midscene (`midscene/packages/android/src/device.ts:2480-2499`).
- **Esforço:** P | **Prioridade:** P1
- **Como medir:** Tarefa 03 deve usar o painel rápido caso não ache o toggle nas Configurações.

### F53.11 — Toque em interruptores mirando na borda direita
- **O que construir:** Ao tocar num elemento cujo tipo seja `Switch` ou `ToggleButton`, calcular o X como `x + width - 24` em vez do centro.
- **Como (Rust):** Modificar a lógica de resolução de alvo na ferramenta `tocar` verificando o atributo `class` do nó.
- **Por quê:** Resolve a falha (c) onde o clique no centro da linha falhou. Ideia do phone-use (`phone-use/packages/phone-use/src/task.ts:686-689`).
- **Esforço:** P | **Prioridade:** P1
- **Como medir:** Tarefa 03 deve acionar o switch na primeira tentativa.

### F53.12 — Re-leitura obrigatória após diálogos de confirmação
- **O que construir:** Após qualquer `tocar` em botões como "OK" ou "Salvar", forçar nova chamada a `tela` antes de permitir status de conclusão.
- **Como (Rust):** Gancho no executor que invalida o estado atual se o alvo tiver heurística de diálogo.
- **Por quê:** Resolve a falha (d) onde o segundo diálogo foi ignorado. Baseado no ciclo contínuo do mobilerun (`mobilerun/mobilerun/agent/fast_agent/fast_agent.py:644-680`).
- **Esforço:** M | **Prioridade:** P1
- **Como medir:** Tarefa 05 deve detectar e fechar o segundo diálogo automaticamente.

### F53.13 — Bloqueio mecânico de loops repetidos
- **O que construir:** Histórico das últimas 6 ações. Se a mesma ferramenta com mesmos argumentos for chamada mais de 2 vezes seguidas, bloquear e devolver erro forçando replanejamento.
- **Como (Rust):** `VecDeque<ActionSignature>` comparado por hash antes de enviar ao ADB.
- **Por quê:** Impede gasto infinito (falhas e e f). Inspirado no phone-use (`phone-use/packages/phone-use/src/tools.ts:72-83`).
- **Esforço:** P | **Prioridade:** P1
- **Como medir:** Sistema deve abortar mecanicamente no 3º clique inútil.

### F53.14 — Harness do android_world para medição
- **O que construir:** Adaptador em Rust para rodar as 116 tarefas do android_world contra o zylos. As tarefas são instanciadas com parâmetros (`android_world/suite_utils.py:106-113`), executadas passo a passo até o limite (`android_world/episode_runner.py:42-70`) e pontuadas deterministicamente por funções `is_successful` que consultam o estado real via ADB (`android_world/task_evals/single/system.py:41-52`, `android_world/task_evals/task_eval.py:166-180`).
- **Como (Rust/Python):** Script Python externo que prepara o ambiente, chama o binário do zylos para agir e usa os avaliadores originais do android_world para pontuar.
- **Por quê:** Item estrito de medição para validar todas as melhorias acima em escala, superando as 10 tarefas manuais atuais.
- **Esforço:** G | **Prioridade:** P2
- **Como medir:** Placar agregado das 116 tarefas rodando sem intervenção manual.

### F53.15 — Loteamento de comandos previsíveis
- **O que construir:** Permitir que o fluxo envie sequências conhecidas em bloco único, reduzindo inferências do modelo. Passos de espera cronometrada limitados a 10s.
- **Como (Rust):** Expandir a ferramenta `fluxo` para executar toques sequenciais e delays internos sem chamar o LLM entre eles.
- **Por quê:** Reduz custo de tokens e latência (falha f). Ideia do mobile-mcp (`mobile-mcp/src/server.ts:1448`, `mobile-mcp/src/server.ts:109-110`, `mobile-mcp/src/server.ts:1437-1444`).
- **Esforço:** G | **Prioridade:** P2
- **Como medir:** Número de chamadas à API por tarefa deve cair pela metade em fluxos lineares.

Mudanças em relação à versão anterior: inclusão do serviço de acessibilidade em Kotlin (P0), substituição da limpeza por keyevents pelo IME próprio, adição da estabilização de tela, reformulação do verificador para exigir evidência na tela (removendo o shell adb proibido), integração do extrator estrutural de dados, adoção do harness do android_world para medição e ajuste das âncoras conforme o material revisado.

---

Revisão da parte C: O rascunho original já estava factualmente alinhado com o material fornecido. Nenhuma afirmação precisou ser cortada por falta de apoio, e todas as âncoras cruzadas (`mobilerun-portal`, `midscene`, `mobile-mcp`, `mobile-use`, `phone-use`, `AppAgent`, `android_world`) correspondem exatamente aos trechos descritos nas análises revisadas. A justificativa do item F53.5 (verificador) foi mantida intacta pois reflete corretamente a restrição de segurança do zylos (sem shell livre) apontada no pedido, contrastando com o uso de `settings get` / `getprop` pelo avaliador determinístico do android_world (`system.py:41-52`), que mede o benchmark e não a capacidade geral do agente.
