<!-- Análise pelo código (clone de 2026-12-11) de X-PLUG/MobileAgent. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# MobileAgent

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 1. Resumo
O pacote contém o código do Mobile-Agent-v3 e de variantes como o GUIOwl, frameworks de agentes multimodais para controle de dispositivos Android e HarmonyOS. É escrito em Python e delega o raciocínio a modelos de linguagem com visão (VLMs) via API. A licença identificada no código é a Apache License 2.0 (`android_world/agents/new_json_action.py:1-13` e `mobile_v3/utils/new_json_action.py:1-13`).

### 2. Percepção da tela
A percepção do agente é estritamente visual, sem uso de árvore de elementos (`uiautomator dump`) ou OCR. O sistema captura a tela via `adb shell screencap` (`mobile_v3/utils/android_controller.py:15`) ou `uitest screenCap` do `hdc` (`mobile_v3/utils/harmonyos_controller.py:14`), salva o arquivo e redimensiona a imagem (`android_world/agents/coordinate_resize.py:19-45` e `gui_owl.py:135-142`) para respeitar os limites de tokens do modelo. Embora a estrutura de memória `InfoPool` declare campos para lista de elementos de UI (`android_world/agents/mobile_agent_v3_agent.py:17-18`), estes nunca são populados com dados reais e chegam a ser explicitamente esvaziados (`mobile_agent_v3.py:427`). O agente não usa marcações visuais (set-of-marks); na verdade, o ambiente oculta ativamente as sobreposições de acessibilidade que poderiam revelar coordenadas (`mobile_agent_v3.py:160` e `gui_owl.py:172`). Não há fallback estruturado para quando a percepção falha; o agente confia nas capturas de tela (`before_screenshot` e `after_screenshot` em `mobile_agent_v3.py:238-421` e `gui_owl.py:238`) e no histórico textual de ações para avaliar o estado do aparelho.

### 3. Espaço de ações
O espaço de ações é definido em `ATOMIC_ACTION_SIGNITURES_noxml` (`android_world/agents/mobile_agent_v3_agent.py:189-218` e `mobile_v3/utils/mobile_agent_e.py:158-183`) e nas ferramentas de função (`android_world/agents/function_call_mobile_answer.py:32-41` e `mobile_v3/utils/function_call_mobile_answer.py:36-47`), incluindo: `click`, `long_press`, `swipe`, `type`, `system_button` (Home, Back, Enter), `open_app` / `open`, `wait`, `answer`, `terminate` e `key` (este último apenas na variante `mobile_v3`). A execução ocorre via `subprocess` invocando os binários `adb` (`mobile_v3/utils/android_controller.py:26-59`) ou `hdc` (`mobile_v3/utils/harmonyos_controller.py:26-59`). Não há suporte a shell arbitrário ou intents genéricos; a abertura de apps usa rotinas do ambiente como `adb_utils.launch_app` (`mobile_agent_v3.py:165` e `gui_owl.py:183`). A ação de ir para a tela inicial usa `am start ... HOME` (`mobile_v3/utils/android_controller.py:57-58`). O toque é feito exclusivamente por coordenadas absolutas `(x, y)` (`mobile_v3/utils/android_controller.py:27`). O modelo prevê as coordenadas baseadas na imagem redimensionada (ou em escala 0-1000), e o código as converte para a resolução nativa do aparelho (`mobile_v3/run_mobileagentv3.py:199-202` ou `android_world/agents/coordinate_resize.py:193-219`) antes de disparar o `adb input tap`. O agente não toca por índice de elemento nem por busca de texto na tela.

---

### Revisão

**Correções feitas:**
- **Âncoras de caminho**: Adicionados os prefixos de diretório (`android_world/agents/`, `mobile_v3/utils/`, etc.) a todas as âncoras para torná-las inequívocas, resolvendo a colisão de nomes de arquivos (ex: `new_json_action.py` e `function_call_mobile_answer.py` existem em ambos os subprojetos).
- **Abertura de apps vs Home**: O rascunho afirmava incorretamente que `android_controller.py:58` era usado para "abertura de apps". A linha 57-58 implementa o método `home()` (`am start ... HOME`). A abertura real de apps ocorre via `adb_utils.launch_app` (`mobile_agent_v3.py:165` e `gui_owl.py:183`).
- **Ação `key`**: Especificado que a ação `key` (keyevent) só existe na variante `mobile_v3` (`mobile_v3/utils/function_call_mobile_answer.py:36-47`), não no `android_world` (`android_world/agents/function_call_mobile_answer.py:32-41`).
- **Ocultação de Set-of-Marks**: Adicionado que o agente não apenas "não usa" marcações visuais, mas o ambiente ativamente as remove via `self.env.hide_automation_ui()` (`mobile_agent_v3.py:160` e `gui_owl.py:172`).
- **Esvaziamento de UI Elements**: Adicionado que a lista de elementos de UI é explicitamente esvaziada em `mobile_agent_v3.py:427`, provando que não há injeção oculta de árvore de elementos nos prompts.
- **Percepção no GUIOwl**: Incluídas referências ao `gui_owl.py` (captura de pixels na linha 238 e redimensionamento na 135-142) para demonstrar que a arquitetura de percepção visual se repete na variante.

**Âncoras conferidas:** 25

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 4. Texto

A digitação é feita principalmente via ação `type` (ou `input_text`), que envia o texto para o campo ativado. O controller (`android_controller.py:30-47`) itera sobre os caracteres: espaços e alfanuméricos usam `input text`, quebras de linha são primeiro sanitizadas para `_` e depois disparam `keyevent 66` (Enter) (`android_controller.py:31, 36-38`), e símbolos são escapados. Para Unicode e caracteres fora do conjunto básico, o agente recorre a um broadcast ADB (`ADB_INPUT_TEXT`) (`android_controller.py:46`). Vale notar que o pacote também inclui um `HarmonyOSController` (`harmonyos_controller.py:30-47`) com lógica análoga, mas usando `uitest uiInput inputText` e `keyEvent`.

O projeto assume o uso de um teclado customizado (IME) chamado "ADB Keyboard". O prompt do Executor avisa que o campo está pronto quando a mensagem "ADB Keyboard {on}" aparece na base da tela (`mobile_agent_e.py:185`).

Para APAGAR ou limpar um campo, não há uma ação atômica nativa de "clear" no controller principal. O agente é instruído via prompt a "selecionar o texto e clicar no backspace" ou "pressionar longamente o botão backspace do teclado" (`gui_owl.py:69`, `mobile_agent_v3.py:116`). A definição da ferramenta menciona a ação `key` com o exemplo `"clear"` (`mobile_v3/utils/function_call_mobile_answer.py:23-25`), mas a execução real recai sobre interações de UI (long press + delete) ou keyevents mapeados.

### 5. Espera e conferência

O agente não usa um mecanismo dinâmico de "tela ociosa" (idle state). Ele depende de `time.sleep` fixos: 3 segundos após cada ação no wrapper do Android World (`mobile_agent_v3.py:146`, `mobile_agent_v3.py:415`) ou 2 a 8 segundos no script de execução autônoma (8s na primeira etapa para lidar com pop-ups iniciais de apps, 2s nas demais) (`run_mobileagentv3.py:232-234`). A captura de tela pós-ação é feita com `wait_to_stabilize=False` (`mobile_agent_v3.py:418`). Se o `screencap` falhar, há um loop de até 5 tentativas com espera de 5 segundos (`run_mobileagentv3.py:73-78`).

A conferência é feita pelo agente **ActionReflector** (`mobile_agent_v3_agent.py:309`), que é pulado caso a ação executada seja `answer` (`mobile_agent_v3.py:434`). Ele recebe as capturas de tela "antes" e "depois" e classifica o resultado em: "A" (Sucesso), "B" (Falha, tela errada) ou "C" (Falha, sem mudanças na tela) (`mobile_agent_v3_agent.py:336-340`). Há uma regra explícita para `swipe`: se o conteúdo antes e depois for idêntico, é classificado como "C" (Falha), assumindo que a página chegou ao fim e não há mais conteúdo para rolar (`mobile_agent_v3_agent.py:333`).

Na recuperação de erros, o Executor é instruído a não repetir ações que falharam (`mobile_agent_v3_agent.py:289`). Se as últimas $N$ ações (limiar padrão de 2) resultarem em "B" ou "C", a flag `error_flag_plan` é ativada (`mobile_agent_v3.py:261-271`). Antes de acionar o Manager, o sistema verifica se a última ação foi inválida (`action == 'invalid'`); se sim, o Manager é pulado (`skip_manager`) para dar ao Executor uma chance de retratação imediata (`mobile_agent_v3.py:273-278`). Caso contrário, isso aciona o **Manager** com um bloco "Potentially Stuck!", fornecendo o histórico de erros para que o plano de alto nível seja revisado (`mobile_agent_v3_agent.py:150-158`).

### 6. Planejamento, memória e reflexão

A arquitetura é multiagente, centralizada no objeto `InfoPool` (`mobile_agent_v3_agent.py:7-46`), que atua como memória de trabalho compartilhada (histórico de ações, descrições, resultados, erros, notas e plano).

Os papéis são:
- **Manager (Planejador):** Cria e atualiza o plano de alto nível, quebrando a tarefa em subobjetivos. Decide se a tarefa terminou marcando o plano como "Finished" (`mobile_agent_v3_agent.py:161-162`, `mobile_agent_v3.py:300`). O Manager também injeta `task_specific_note` no prompt para evitar erros conhecidos, como não abrir outros apps antes de terminar tarefas em arquivos `.html` ou não confundir o botão de pause com o de stop no "Audio Recorder" (`mobile_agent_v3_agent.py:86-91`).
- **Executor (Operador):** Escolhe a próxima ação atômica (JSON) com base no plano, no estado atual e nas diretrizes (`mobile_agent_v3_agent.py:220`).
- **ActionReflector (Verificador):** Compara as telas antes/depois para validar a ação e gerar o `error_description` (`mobile_agent_v3_agent.py:311-332`).
- **Notetaker (Memória de longo prazo/Extração):** Analisa a tela pós-ação para extrair e consolidar "notas importantes" (`mobile_agent_v3_agent.py:354-380`). O Notetaker possui *guidelines* condicionais: por exemplo, se a tarefa envolve "transactions" na "Simple Gallery", ele só registra o que está na pasta DCIM; se pede para "enter their product", foca em registrar números para cálculo posterior (`mobile_agent_v3_agent.py:369-372`).

Para responder perguntas, o sistema usa a ação atômica `answer` (`mobile_agent_v3_agent.py:190`). O Manager é forçado por prompt a sempre incluir a ação `answer` como a última etapa do plano quando a instrução do usuário exige uma resposta explícita (`mobile_agent_v3_agent.py:96`). O Notetaker garante que os dados extraídos da tela fiquem salvos no `InfoPool.important_notes` para que o Executor possa lê-los e formatar a resposta final. Essa extração só ocorre se a ação anterior for bem-sucedida ("A") e não for `answer`, e o sistema possui filtros de segurança para pular o Notetaker em cenários propensos a alucinação (como a pasta "'Ideas' folder" no app Joplin) (`mobile_agent_v3.py:475-491`).

---

### Revisão

**Âncoras conferidas:** 32

**Correções e adições feitas:**
- **Seção 4:**
  - Adicionada a lógica de sanitização de quebras de linha (`\n` para `_` e `keyevent 66`) com âncoras `android_controller.py:31, 36-38`.
  - Adicionada a menção ao `HarmonyOSController` (`harmonyos_controller.py:30-47`), que o rascunho omitiu.
  - Corrigida a âncora da ação `key` com `"clear"` de `function_call_mobile_answer.py:25` para `mobile_v3/utils/function_call_mobile_answer.py:23-25`.
  - Ajustada a âncora de `gui_owl.py:68-69` para `gui_owl.py:69` (foco real na instrução de exclusão).
- **Seção 5:**
  - Adicionada a regra de falha "C" para `swipe` sem mudança de tela (`mobile_agent_v3_agent.py:333`).
  - Adicionado o mecanismo de `skip_manager` quando a ação é `invalid` (`mobile_agent_v3.py:273-278`), omitido no rascunho.
  - Adicionado o detalhe de que o `ActionReflector` é pulado em ações `answer` (`mobile_agent_v3.py:434`).
  - Contextualizado o `sleep(8)` inicial como tratamento de pop-ups (`run_mobileagentv3.py:232-234`).
- **Seção 6:**
  - **Correção crítica:** A âncora `mobile_agent_v3_agent.py:483-491` estava errada (o arquivo termina na linha 386). Corrigida para `mobile_agent_v3.py:475-491`.
  - Adicionadas as `task_specific_note` do Manager para `.html` e `Audio Recorder` (`mobile_agent_v3_agent.py:86-91`).
  - Adicionadas as *guidelines* condicionais do Notetaker (`mobile_agent_v3_agent.py:369-372`).
  - Adicionados os filtros de alucinação e a condição de sucesso ("A") para o Notetaker atuar (`mobile_agent_v3.py:475-480`).

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 7. Prompts-chave

Os prompts dos agentes (Manager, Executor, ActionReflector, Notetaker) estão concentrados em `android_world/agents/mobile_agent_v3_agent.py`, com diretrizes complementares em `android_world/agents/gui_owl.py` e `android_world/agents/mobile_agent_v3.py`.

Regras mais importantes:
1. **Abertura de apps:** Usar sempre a ação `open_app` em vez de navegar pela gaveta de aplicativos (`mobile_agent_v3_agent.py:103`).
2. **Respostas explícitas:** Se a tarefa exige uma resposta do usuário, o plano deve obrigatoriamente terminar com a ação `answer` (`mobile_agent_v3_agent.py:96`).
3. **Recuperação de erros:** O Executor não deve repetir ações que falharam previamente; deve tentar outra abordagem (`mobile_agent_v3_agent.py:289`).
4. **Edição de texto:** Antes de digitar em um campo, é obrigatório apagar o texto padrão (`gui_owl.py:96-99`); a técnica recomendada para limpar o campo é segurar o backspace (`mobile_agent_v3.py:116`).
5. **Validação de swipe:** Se um swipe de rolagem resultar na tela exata de antes, a ação é considerada falha (C), indicando que o fim da lista foi atingido (`mobile_agent_v3_agent.py:333`).

### 8. Avaliação

O pacote não contém o motor de benchmark completo, mas é projetado como uma extensão para o harness **AndroidWorld**. Os agentes herdam de `EnvironmentInteractingAgent` (`gui_owl.py:144`, `mobile_agent_v3.py:123`) e usam o ambiente (`interface.AsyncEnv`) para obter estado e executar ações.

O script autônomo `run_mobileagentv3.py` executa um laço de até `max_step` interações e salva um resumo (`task_result.json` em `run_mobileagentv3.py:60`). Embora a lógica de pontuação, definição de tarefas e validação de sucesso do benchmark estejam na biblioteca externa `android_world` (não havendo números de desempenho declarados no pacote), o script salva o histórico detalhado de prompts e respostas de cada agente (Manager, Executor, Reflector, Notetaker) em arquivos JSON organizados por step (`run_mobileagentv3.py:108-113`), o que viabiliza auditoria e avaliação offline rigorosa.

### 9. Lições para o zylos

- **Árvore que não sai (uiautomator):** O projeto não depende de `uiautomator dump`. Ele captura screenshots e usa Modelos de Linguagem Visuais (VLM) para entender a tela diretamente dos pixels (`gui_owl.py:238`, `mobile_agent_v3.py:238`). **Resolve.**
- **09 (OCR cortando o valor "14"):** O VLM processa a imagem inteira com contexto espacial, superando filtros heurísticos de OCR local que recortam bounding boxes e perdem valores adjacentes. **Resolve.**
- **03 (interruptor de rotação não achado):** O prompt instrui o agente a explorar a tela usando `swipe` em múltiplas direções para revelar conteúdo oculto (`mobile_agent_v3.py:109-110`). **Ajuda** (mas não menciona explicitamente o painel de configurações rápidas).
- **05 (limpar campo e segundo diálogo):** Há instrução direta para apagar textos prévios antes de digitar (`gui_owl.py:96-99`) e a técnica do backspace (`mobile_agent_v3.py:116`). Além disso, o `ActionReflector` compara screenshots "antes" e "depois" (passados como lista para o VLM em `mobile_agent_v3.py:436-439`) e o prompt exige a análise de ambas as imagens (`mobile_agent_v3_agent.py:324`), o que detectaria um segundo diálogo inesperado. **Resolve.**
- **02 (verificador não pegou que a ação falhou):** O agente possui um `ActionReflector` dedicado que recebe as imagens antes e depois da ação e classifica o resultado em Sucesso (A), Página errada (B) ou Sem mudanças (C) (`mobile_agent_v3_agent.py:337-345`). Isso impede que o agente alucine o sucesso. **Resolve.**

### Revisão

- **`gui_owl.py:98` → `gui_owl.py:96-99`**: A linha 98 estava no meio da frase; o intervalo captura a instrução completa sobre apagar o texto padrão antes de digitar.
- **`mobile_agent_v3.py:237` → `mobile_agent_v3.py:238`**: A linha 237 obtém o estado (`get_post_transition_state()`), mas é na linha 238 que os pixels são efetivamente copiados para `before_screenshot`.
- **Seção 8 (Avaliação)**: Adicionado o detalhe de que `run_mobileagentv3.py` salva o histórico de prompts e respostas de todos os agentes em arquivos JSON por step (`run_mobileagentv3.py:108-113`), informação crucial para avaliação offline que estava ausente.
- **Seção 9, Lição 4**: Adicionada a âncora `mobile_agent_v3.py:436-439` para mostrar onde o par de screenshots é efetivamente enviado ao VLM, complementando a âncora do texto do prompt (`mobile_agent_v3_agent.py:324`).
- **Âncoras conferidas:** 16 (incluindo as novas âncoras de auditoria e execução do VLM).
