<!-- Análise pelo código (clone de 2026-12-11) de droidrun/mobilerun. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# mobilerun

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 1. **Resumo**

O `mobilerun` é um framework em Python que orquestra agentes (Manager, Executor, FastAgent) para automatizar tarefas em dispositivos móveis Android e iOS usando LLMs (`mobilerun/agent/droid/droid_agent.py:1-8`, `mobilerun/agent/droid/droid_agent.py:265-272`). A linguagem é Python. A licença não está no pacote.

### 2. **Percepção da tela**

A árvore de elementos não vem do `uiautomator dump` padrão, mas de um serviço de acessibilidade customizado chamado "Portal", residente no aparelho (`mobilerun/agent/droid/droid_agent.py:21`, `mobilerun/tools/ui/provider.py:339-388`). Para iOS, usa um portal próprio (`mobilerun/tools/ui/ios_provider.py:1-9`).

O sistema captura a tela (screenshot) e, para modelos de visão, redimensiona a imagem e desenha uma grade de coordenadas (grid) para alinhar o espaço do modelo com os toques reais (`mobilerun/tools/helpers/images.py:110-131`, `mobilerun/tools/ui/provider.py:242-258`). Não há OCR no pacote.

A árvore é filtrada por `ConciseFilter` (remove elementos fora da tela ou muito pequenos) ou `DetailedFilter` (aplica regra de 10% de visibilidade e remove o teclado) (`mobilerun/tools/filters/concise_filter.py:8-68`, `mobilerun/tools/filters/detailed_filter.py:8-160`). Em seguida, o `IndexedFormatter` achata a hierarquia, atribui índices numéricos e formata os limites (`mobilerun/tools/formatters/indexed_formatter.py:10-161`).

Quando a árvore falha ou demora, o `fetch_state_with_retry` tenta até 7 vezes com backoff e executa uma recuperação no meio das tentativas, reiniciando o serviço de acessibilidade do Portal, o servidor TCP e o teclado (`mobilerun/tools/ui/provider.py:86-194`, `mobilerun/tools/ui/provider.py:339-388`). Se a árvore for indisponível (ex: backends visuais remotos), cai para o `ScreenshotOnlyStateProvider`, que fornece apenas a imagem e instrui o modelo a usar coordenadas puras (`mobilerun/tools/ui/screenshot_provider.py:25-116`).

### 3. **Espaço de ações**

As ferramentas registradas incluem: `click` (por índice), `long_press`, `click_at` (coordenada), `click_area`, `long_press_at`, `type`/`type_text` (digitação), `system_button` (voltar, home, enter), `swipe`, `wait`, `open_app`/`open_bundle_id`, `complete` e `type_secret` (`mobilerun/agent/utils/signatures.py:138-356`). Não há ferramentas de shell/adb direto, intent ou deep link expostas ao LLM no registro padrão.

O toque pode ser por índice (`click`), que resolve as coordenadas do elemento (`mobilerun/agent/utils/actions.py:259-287`), ou por coordenada (`click_at`), suportando pixels absolutos, espaço escalonado do modelo de visão ou normalizado 0-1000 (`mobilerun/agent/utils/actions.py:174-191`, `mobilerun/tools/helpers/coordinate.py:14-33`).

Para evitar detecção de automação, o modo "stealth" usa `StealthUIState`, que randomiza o ponto de toque dentro de uma zona segura (40% do centro) do elemento, em vez de clicar sempre no centro exato (`mobilerun/tools/ui/stealth_state.py:16-75`). Também há lógica para desviar de elementos sobrepostos (`tapBlockers`) que obstruem o toque (`mobilerun/tools/ui/state.py:103-125`).

A abertura de apps usa um workflow `AppStarter` com LLM ou o package name exato (`mobilerun/agent/utils/actions.py:532-597`).

---

### Revisão

**Âncoras conferidas:** 20

**Correções aplicadas:**

| O que estava errado | O que ficou |
| :--- | :--- |
| Âncora `mobilerun/tools/ui/provider.py:343-356` apontava para imports internos da função `_recover_portal`, não para o corpo da recuperação em si. | Corrigido para `mobilerun/tools/ui/provider.py:339-388`, que cobre toda a função `_recover_portal`. |
| Afirmação de que a recuperação reinicia apenas o "serviço de acessibilidade do Portal e o servidor TCP". | Adicionado que a recuperação também restaura o teclado IME do Portal (`setup_keyboard`), conforme visto nas linhas 379-386 de `provider.py`. |
| Âncora `mobilerun/agent/utils/signatures.py:138-327` para o registro de ferramentas deixava de fora o registro condicional de `type_secret`. | Estendido para `138-356`, cobrindo também a ferramenta de credenciais. |
| Texto dizia que as ferramentas incluíam apenas `type`/`type_text` entre as de digitação, omitindo `type_secret`. | Adicionado `type_secret` à lista de ferramentas registradas. |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 4. Texto

- **Digitação:** O agente usa as ferramentas `type` (foca no elemento pelo índice, se fornecido, e digita) e `type_text` (digita direto no campo já focado). Ambas delegam a ação ao driver subjacente através de `ctx.driver.input_text(text, clear)` (`mobilerun/agent/utils/actions.py:402-435`, `mobilerun/agent/utils/actions.py:438-458`).
- **Limpeza de campo:** O parâmetro `clear` tem padrão `False`; quando `True`, é repassado diretamente ao driver para apagar o conteúdo antes da digitação (`mobilerun/agent/utils/signatures.py:203`, `mobilerun/agent/utils/actions.py:418`).
- **Teclado e Unicode:** O pacote não implementa um IME próprio; a injeção de texto e o suporte a Unicode dependem exclusivamente da implementação de `input_text` no driver do aparelho. Há também a ferramenta `type_secret` para injetar credenciais salvas sem expor o valor real ao modelo (`mobilerun/agent/utils/actions.py:627-680`).

### 5. Espera e conferência

- **Espera e assentamento:** Existe a ferramenta `wait` que aplica `asyncio.sleep(duration)` (`mobilerun/agent/utils/actions.py:600-603`). Adicionalmente, o `ExecutorAgent` (`mobilerun/agent/executor/executor_agent.py:260`) e o `FastAgent` (`mobilerun/agent/fast_agent/fast_agent.py:706`) aplicam uma pausa configurável (`after_sleep_action`) após cada execução.
- **Árvore que não sai:** O `AndroidStateProvider` utiliza `fetch_state_with_retry`, que tenta até 7 vezes com backoff crescente (atrasos fixos de 1s, 2s, 3s, 5s, 8s, 10s). Se a leitura falhar repetidamente, um gatilho de recuperação reinicia o serviço de acessibilidade do Portal no aparelho (`mobilerun/tools/ui/provider.py:86-194`, `mobilerun/tools/ui/provider.py:339-388`).
- **Conferência e recuperação:** O `ManagerAgent` recebe o estado anterior (`previous_formatted_device_state`) e o atual para comparar e avaliar o progresso (`mobilerun/agent/manager/manager_agent.py:313-335`). Se ocorrerem erros consecutivos (limiar `err_to_manager_thresh=2`), o flag `error_flag_plan` é ativado e o histórico de erros é injetado no prompt do Manager para forçar um replanejamento (`mobilerun/agent/droid/droid_agent.py:1143-1154`, `mobilerun/agent/manager/manager_agent.py:198-209`). No `FastAgent`, se uma ferramenta falha, as chamadas subsequentes no mesmo bloco são canceladas (`mobilerun/agent/fast_agent/fast_agent.py:683-699`).

### 6. Planejamento, memória e reflexão

- **Agentes e papéis:** A arquitetura é orquestrada pelo `MobileAgent` (`mobilerun/agent/droid/droid_agent.py:265`). No modo de raciocínio, usa o `ManagerAgent` (planejador) (`mobilerun/agent/manager/manager_agent.py:77`) e o `ExecutorAgent` (executor) (`mobilerun/agent/executor/executor_agent.py:46`). No modo direto, usa o `FastAgent` (ciclo ReAct) (`mobilerun/agent/fast_agent/fast_agent.py:126`).
- **Planejamento:** O Manager gera planos estruturados em XML usando as tags `<plan>`, `<thought>` e `<current_subgoal>` (`mobilerun/agent/manager/prompts.py:175-291`).
- **Memória:** O estado compartilhado mantém uma `agent_memory` unificada (`mobilerun/agent/droid/state.py:87`). O modelo salva memórias emitindo a tag `<add_memory>` em seu pensamento, que é extraída via regex e anexada ao estado (`mobilerun/agent/fast_agent/xml_parser.py:249-260`, `mobilerun/agent/fast_agent/fast_agent.py:481-483`). Essa memória é reinjetada nos prompts seguintes (`mobilerun/agent/manager/manager_agent.py:307-311`).
- **Reflexão:** O Manager reflete sobre a última ação e seu resumo (`last_action`, `last_summary`) para decidir o próximo passo (`mobilerun/agent/manager/manager_agent.py:257-276`). O FastAgent reflete através do ciclo ReAct, recebendo `<function_results>` como observação (`mobilerun/agent/fast_agent/xml_parser.py:208-232`).
- **Término:** O FastAgent encerra ao chamar a ferramenta `complete(success, message)`, que marca `shared_state.finished = True` (`mobilerun/agent/utils/actions.py:615-624`, `mobilerun/agent/fast_agent/fast_agent.py:645-680`). O Manager encerra ao emitir `<request_accomplished>` ou `<answer>` com o atributo `success` (`mobilerun/agent/manager/prompts.py:8`, `mobilerun/agent/droid/droid_agent.py:1094-1104`).
- **Extração de dados:** No estágio de finalização, se um modelo Pydantic (`output_model`) for fornecido, o `StructuredOutputAgent` é executado para extrair dados estruturados da resposta final (`mobilerun/agent/droid/droid_agent.py:1204-1224`).

## Revisão

| # | Afirmação original (rascunho) | Correção aplicada | Âncoras conferidas |
|---|---|---|---|
| 1 | "O agente usa as ferramentas `type` (foca no elemento pelo índice e digita)" | Corrigido para "(foca no elemento pelo índice, **se fornecido**, e digita)", pois `index` é opcional (`default=None`) e a função pula o tap quando ausente. | `mobilerun/agent/utils/actions.py:402-403`, `mobilerun/agent/utils/signatures.py:202` |
| 2 | Âncora das ferramentas de digitação: `mobilerun/agent/utils/actions.py:402-458` | Dividida nas âncoras corretas de cada função: `type_text` termina na linha 435 e `type_text_direct` vai de 438 a 458. | `mobilerun/agent/utils/actions.py:402-435`, `mobilerun/agent/utils/actions.py:438-458` |
| 3 | "O parâmetro `clear=True` é repassado diretamente ao driver" | Corrigido para mencionar que o padrão é `False` e só limpa quando explicitamente `True`. | `mobilerun/agent/utils/signatures.py:203`, `mobilerun/agent/utils/actions.py:418` |
| 4 | "`fetch_state_with_retry`, que tenta até 7 vezes com backoff exponencial" | Corrigido para "backoff crescente (atrasos fixos de 1s, 2s, 3s, 5s, 8s, 10s)". A sequência é uma lista pré-definida inspirada em Fibonacci, não um cálculo exponencial puro. | `mobilerun/tools/ui/provider.py:38-39`, `mobilerun/tools/ui/provider.py:86-194` |

**Total de âncoras conferidas:** 15 referências únicas de caminho:linha foram verificadas contra o pacote de código-fonte. Todas existem e correspondem ao comportamento descrito nas seções corrigidas.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 7. Prompts-chave

Os prompts são carregados dinamicamente via `PromptResolver`, que aceita templates Jinja2 ou strings customizadas (`mobilerun/agent/utils/prompt_resolver.py:14-47`). As regras mais importantes embutidas no framework e nas descrições de ferramentas são:

1. **Unicidade de blocos e memória**: O modelo deve emitir exatamente um bloco `<function_calls>` por resposta e usar a tag `<add_memory>` antes dele, nunca em seu interior (`mobilerun/agent/fast_agent/fast_agent.py:86-88`, `mobilerun/agent/fast_agent/fast_agent.py:119-121`).
2. **Limpeza explícita de campos**: A descrição da ferramenta `type` avisa que o texto é anexado por padrão e exige `clear=True` para apagar o campo antes de digitar (`mobilerun/agent/utils/signatures.py:213-215`).
3. **Conclusão estruturada**: O Manager não aceita texto livre para encerrar. Ele exige exatamente uma tag `<plan>` ou uma tag final (`<request_accomplished>` ou `<answer>`) contendo o atributo `success="true|false"` (`mobilerun/agent/manager/prompts.py:311-350`).
4. **Modo apenas screenshot**: Quando a árvore de acessibilidade falha, o prompt instrui o uso de ações por coordenadas baseadas na grade de pixels sobreposta à imagem (`mobilerun/tools/ui/screenshot_provider.py:96-105`).
5. **Validação e retentativa**: O framework valida a estrutura XML da resposta do Manager e força até 3 retentativas com mensagens de erro estruturais se houver tags aninhadas ou múltiplos planos (`mobilerun/agent/manager/manager_agent.py:340-382`).

### 8. Avaliação

Não está no pacote. O código fornecido contém a arquitetura do agente, drivers, ferramentas e integrações, mas não há harness de benchmark (como AndroidWorld), rotinas de pontuação ou métricas de avaliação declaradas.

### 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state")**:
  O `mobilerun` não usa `uiautomator dump`. Ele lê a árvore via um serviço de acessibilidade (Portal) com retry e recuperação automática (reinicia o serviço e o servidor TCP se falhar) (`mobilerun/tools/ui/provider.py:339-388`). Se a árvore estiver indisponível, cai para um `ScreenshotOnlyStateProvider` que gera uma grade de coordenadas sobre a captura de tela para o modelo usar visão pura (`mobilerun/tools/ui/screenshot_provider.py:25-116`).
- **09 (versão do Android cortada pelo filtro `contendo`)**:
  O filtro detalhado (`DetailedFilter`) remove elementos baseado em porcentagem de visibilidade na tela (regra de 10%) e limites espaciais, e não por filtros de texto cegos que podam valores adjacentes (`mobilerun/tools/filters/detailed_filter.py:130-156`).
- **03 (desligar rotação automática, não tentou painel rápido)**:
  O espaço de ações inclui `swipe` com coordenadas e duração (`mobilerun/agent/utils/signatures.py:253-263`), permitindo que o Planejador deduza e execute um swipe de cima para baixo para abrir o painel rápido, em vez de ficar preso na tela de Configurações.
- **05 (renomear aparelho: limpar campo e segundo diálogo)**:
  **Limpar campo**: A ação `type_text` suporta nativamente o parâmetro `clear=True` para apagar o campo antes da inserção (`mobilerun/agent/utils/actions.py:402-404`).
  **Segundo diálogo**: O ciclo de execução (ReAct/Manager-Executor) continua rodando e reavaliando o estado da tela a cada passo até que a ferramenta `complete` seja chamada (`mobilerun/agent/fast_agent/fast_agent.py:644-680`), lidando com diálogos em cascata naturalmente.
- **02 (tempo limite da tela: afirmou que fez sem ter feito)**:
  O agente não "afirma" conclusão em texto livre. Ele é obrigado a invocar a ferramenta `complete(success, message)` (`mobilerun/agent/utils/signatures.py:315-327`). O framework intercepta essa chamada, valida o JSON e só então encerra o workflow (`mobilerun/agent/fast_agent/fast_agent.py:644-680`), impedindo que o modelo alucine o sucesso sem executar a ação real. Além disso, há escalonamento de erros para o Manager após falhas consecutivas (`mobilerun/agent/droid/droid_agent.py:1143-1154`).

---

## Revisão

**Âncoras conferidas:** 13

**Correções realizadas:**

| Afirmação / Âncora no rascunho | Problema encontrado no pacote | Correção aplicada |
| :--- | :--- | :--- |
| `fast_agent.py:119-122` (unicidade de blocos) | A linha 122 é apenas `)`. O trecho relevante termina na 121. | Corrigido para `fast_agent.py:119-121`. |
| `signatures.py:214-215` (limpeza de campos) | O aviso sobre `clear=True` começa na linha 213 (`"If a visible input is missing..."`). | Corrigido para `signatures.py:213-215`. |
| `actions.py:402-435` (suporte ao `clear=True`) | A assinatura da função `type_text` com o parâmetro `clear` está nas linhas 402-404. O restante do intervalo é o corpo da função. | Corrigido para `actions.py:402-404` (mantendo o limite de 2 linhas por citação). |
| *Nenhuma âncora incorreta mantida* | Todas as demais âncoras (`prompt_resolver.py:14-47`, `fast_agent.py:86-88`, `prompts.py:311-350`, `screenshot_provider.py:96-105` e `25-116`, `manager_agent.py:340-382`, `provider.py:339-388`, `detailed_filter.py:130-156`, `signatures.py:253-263`, `fast_agent.py:644-680`, `signatures.py:315-327`, `droid_agent.py:1143-1154`) existem e correspondem ao conteúdo descrito. | Mantidas como estavam. |
| Seção 8 (Avaliação) | Verificado todo o pacote; não há arquivos de testes, benchmarks ou métricas. | Confirmado que "Não está no pacote". |
