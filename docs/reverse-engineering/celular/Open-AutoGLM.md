<!-- Análise pelo código (clone de 2026-12-11) de zai-org/Open-AutoGLM. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# Open-AutoGLM

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
# 1. Resumo

Open-AutoGLM é um agente em Python que automatiza celulares Android (e HarmonyOS) por ADB/HDC, usando um modelo de visão-linguagem cujo padrão é `autoglm-phone-9b` (`phone_agent/model/client.py:19`) para decidir ações a partir de capturas de tela. Não há arquivo de licença no pacote. O loop principal captura a tela, envia ao modelo junto com o app atual, interpreta a resposta como pseudo-código Python via `ast.parse` e executa via `ActionHandler` (`phone_agent/agent.py:136-243`).

# 2. Percepção da tela

**Fonte da percepção:** o agente não usa `uiautomator dump`, serviço de acessibilidade, OCR nem árvore de elementos. Toda a percepção vem de uma captura de tela pura (`screencap -p`) salva temporariamente em `/sdcard/tmp.png`, puxada via `adb pull` e convertida para base64 (`phone_agent/adb/screenshot.py:46-74`). A única informação textual enviada ao modelo é o nome do app em foco, obtido por `dumpsys window` e cruzado com um dicionário estático `APP_PACKAGES` (`phone_agent/adb/device.py:24-38`), formatado como JSON por `MessageBuilder.build_screen_info` (`phone_agent/model/client.py:278-290`).

**Coordenadas e marcações:** não há set-of-marks nem grade sobreposta à imagem. O modelo deve inferir visualmente onde tocar e devolve coordenadas relativas numa escala de 0 a 1000, que o agente converte para pixels absolutos (`phone_agent/actions/handler.py:110-116`).

**Falha na captura:** se o `screencap` falhar ou retornar "Status: -1" ou "Failed" na saída (tela sensível, como pagamento), o agente gera uma imagem preta de 1080x2400 como fallback e marca `is_sensitive=True` (`phone_agent/adb/screenshot.py:54-55, 95-109`). Não há tentativa de recuperar a árvore por outro método; o modelo simplesmente recebe a tela preta.

**Economia de contexto:** após cada passo, a imagem é removida da mensagem mais recente chamando `remove_images_from_message` para poupar espaço no histórico (`phone_agent/agent.py:205`).

# 3. Espaço de ações

As ações são definidas no dicionário `_get_handler` (`phone_agent/actions/handler.py:92-107`):

- **Launch**: abre app pelo nome via `monkey -p <pacote> -c android.intent.category.LAUNCHER 1` (`phone_agent/adb/device.py:231-243`). Depende de o app estar no mapa `APP_PACKAGES`; não aceita pacote arbitrário nem deep link diretamente.
- **Tap / Double Tap / Long Press**: toques por coordenadas absolutas derivadas da escala 0–1000 (`phone_agent/actions/handler.py:130-149, 202-222`). O toque simples usa `input tap`, o duplo dispara dois `input tap` consecutivos com intervalo configurável, e a pressão longa usa `input swipe` com mesma origem/destino e duração padrão de 3000 ms (`phone_agent/adb/device.py:58-118`).
- **Swipe**: arrasto entre dois pontos relativos, com duração calculada pela distância ao quadrado dividida por 1000, limitada entre 1000 e 2000 ms (`phone_agent/adb/device.py:147-151`).
- **Type / Type_Name**: digitação de texto (`phone_agent/actions/handler.py:151-173`). Requer a instalação prévia do "ADB Keyboard" no dispositivo; o agente troca o IME, limpa o campo com broadcast `ADB_CLEAR_TEXT`, envia o texto codificado em base64 via broadcast `ADB_INPUT_B64` e restaura o teclado original (`phone_agent/adb/input.py:8-103`).
- **Back / Home**: teclas de navegação via `input keyevent 4` e `KEYCODE_HOME` (`phone_agent/adb/device.py:170-205`).
- **Wait**: pausa explícita controlada pelo modelo, extraindo o número de segundos da string recebida (`phone_agent/actions/handler.py:224-233`).
- **Take_over**: cede controle ao usuário para login/captcha via callback (`phone_agent/actions/handler.py:235-239`).
- **Note / Call_API / Interact**: placeholders sem implementação real no pacote (`phone_agent/actions/handler.py:241-256`).

Não há execução direta de shell arbitrário, intent genérico (fora o `LAUNCHER` do monkey) nem deep link.

**Como toca:** exclusivamente por coordenadas relativas (escala 0–1000 convertida para pixels). Não há toque por índice de nó nem busca por texto na árvore, pois não existe árvore.

**HarmonyOS:** o método `_send_keyevent` tem ramo específico para dispositivos HDC, mapeando `KEYCODE_ENTER` para o código `2054` do `uitest uiInput` (`phone_agent/actions/handler.py:266-310`). Contudo, este método não é chamado por nenhuma das ações expostas no pacote (como `back` ou `home`, que disparam `subprocess.run` diretamente em `device.py`).

**Parsing de ações:** a resposta do modelo não é executada como código arbitrário. O texto é parseado com segurança via `ast.parse(..., mode="eval")` e os argumentos são extraídos com `ast.literal_eval`. Há também um tratamento especial via manipulação de strings para comandos de digitação (`phone_agent/actions/handler.py:332-387`).

---

# Revisão

**Âncoras conferidas:** 34 referências de linha/arquivo do rascunho foram verificadas contra o pacote.

**Correções feitas:**

| # | O que estava errado no rascunho | O que ficou na versão final |
|---|--------------------------------|-----------------------------|
| 1 | Âncora `phone_agent/model/client.py:19` usada para afirmar que o agente "usa" o modelo `autoglm-phone-9b` como fato absoluto. A linha 19 é apenas o valor padrão de `model_name` num dataclass. | Texto ajustado para "cujo padrão é `autoglm-phone-9b`", mantendo a âncora correta. |
| 2 | Rascunho afirmava que a resposta era interpretada como "pseudo-código Python" de forma genérica, omitindo o mecanismo de segurança. | Adicionado que o parsing ocorre via `ast.parse` e `ast.literal_eval` (`phone_agent/actions/handler.py:332-387`). |
| 3 | Na seção de captura de tela, o rascunho dizia apenas "convertida para base64", ignorando o fluxo de salvar em `/sdcard/tmp.png` e usar `adb pull`. | Detalhado o fluxo completo de captura e transferência com âncoras corretas (`phone_agent/adb/screenshot.py:46-74`). |
| 4 | Falha na captura: o rascunho citava apenas `"Status: -1"`. | Corrigido para incluir também a verificação de `"Failed"` presente no código (`phone_agent/adb/screenshot.py:54`). |
| 5 | Economia de contexto: o rascunho não mencionava o método utilizado para remover a imagem. | Especificado o uso de `remove_images_from_message` (`phone_agent/agent.py:205` e `phone_agent/model/client.py:261`). |
| 6 | Double Tap: o rascunho agrupava a execução afirmando que usava `input swipe` com mesma origem/destino para todos os casos de pressão longa/dupla. | Corrigido: Double Tap usa dois `input tap` separados por um intervalo (`phone_agent/adb/device.py:81-87`), enquanto Long Press usa `input swipe` com duração de 3000 ms (`phone_agent/adb/device.py:113-115`). |
| 7 | Swipe: o rascunho dizia "duração calculada pela distância". | Corrigido para especificar a fórmula real: distância ao quadrado dividida por 1000, com clamp entre 1000 e 2000 ms (`phone_agent/adb/device.py:149-151`). |
| 8 | Type / Type_Name: o rascunho resumia a "digitação de texto" sem mencionar a dependência crítica de software externo. | Adicionado o requisito do "ADB Keyboard", o uso de broadcasts (`ADB_INPUT_B64`, `ADB_CLEAR_TEXT`) e a troca/restauração de IME (`phone_agent/adb/input.py:8-103`). |
| 9 | Wait: o rascunho dizia apenas "pausa explícita controlada pelo modelo". | Especificado que o agente faz parsing da string para extrair o float de segundos (`phone_agent/actions/handler.py:226-230`). |
| 10 | HarmonyOS: o rascunho apresentava `_send_keyevent` como parte ativa do fluxo de ações. | Adicionada ressalva de que o método `_send_keyevent` (`phone_agent/actions/handler.py:258-318`) não é invocado por nenhuma ação pública no pacote fornecido (ex: `back` e `home` chamam `device.py` diretamente). |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 4. Texto

A digitação é feita através do **ADB Keyboard**, um IME externo que recebe texto via broadcast (`phone_agent/adb/input.py:8-37`). O texto é codificado em **base64** e enviado como parâmetro `msg` no intent `ADB_INPUT_B64`, garantindo suporte a Unicode e caracteres especiais (`phone_agent/adb/input.py:21`).

O agente **limpa o campo antes de digitar** chamando `clear_text()`, que emite o broadcast `ADB_CLEAR_TEXT` (`phone_agent/adb/input.py:40-53`). O fluxo completo em `phone_agent/actions/handler.py:151-173` é:

1. Detecta o IME atual e troca para `com.android.adbkeyboard/.AdbIME` se necessário (`phone_agent/adb/input.py:56-87`).
2. Aguarda a troca (`keyboard_switch_delay`) (`phone_agent/actions/handler.py:159`).
3. Limpa o campo e aguarda (`text_clear_delay`) (`phone_agent/actions/handler.py:162-163`).
4. Digita o texto e aguarda (`text_input_delay`) (`phone_agent/actions/handler.py:166-167`).
5. Restaura o IME original e aguarda (`keyboard_restore_delay`) (`phone_agent/actions/handler.py:170-171`).

Todos os delays são configuráveis via `phone_agent/config/timing.py:11-34` (para ações de texto) e podem ser sobrescritos por variáveis de ambiente.

Um detalhe ausente no rascunho original: o parser de ações possui um tratamento especial para textos digitados. Se a resposta começar com `do(action="Type"` ou `do(action="Type_Name"`, o texto é extraído via manipulação direta de strings em vez de parsing AST, contornando problemas com aspas internas (`phone_agent/actions/handler.py:348-353`).

## 5. Espera e conferência

O agente **não verifica explicitamente se a ação funcionou**. Ele executa a ação, espera um tempo configurado e captura uma nova screenshot para o próximo passo. Os delays pós-execução estão definidos em `phone_agent/config/timing.py:37-76`:

- `default_tap_delay`: 1.0s (`phone_agent/config/timing.py:42`)
- `default_swipe_delay`: 1.0s (`phone_agent/config/timing.py:46`)
- `default_back_delay`: 1.0s (`phone_agent/config/timing.py:47`)
- `default_launch_delay`: 1.0s (`phone_agent/config/timing.py:49`)

Existe também uma ação explícita `Wait` que aceita duração em segundos (`phone_agent/actions/handler.py:224-233`).

A **recuperação de erro** funciona da seguinte forma: se a execução da ação levantar exceção, o agente captura o erro e chama novamente `execute()` passando uma ação `finish(message=<erro>)`, encerrando a tarefa (`phone_agent/agent.py:212-217`). Não há retry automático nem replanejamento após falha — o loop simplesmente termina. Note, porém, que erros *dentro* dos handlers de ação não levantam exceções para o agente; eles retornam um `ActionResult` com `success=False` e `should_finish=False` (ex.: `phone_agent/actions/handler.py:85-88`), o que significa que o loop continuará mesmo que uma ação específica tenha falhado internamente.

A **conferência depende inteiramente do modelo**: a cada step, a screenshot atual é enviada ao modelo, que decide se a tarefa foi concluída ou se precisa de mais ações. Não há verificador separado. Contudo, o pacote inclui mecanismos de intervenção humana ignorados pelo rascunho: ações sensíveis podem exigir confirmação via `confirmation_callback` (`phone_agent/actions/handler.py:139-145`), e existe a ação `Take_over`, que pausa a automação para intervenção manual (como logins ou captchas) via `takeover_callback` (`phone_agent/actions/handler.py:235-239`). Além disso, a captura de tela lida com telas protegidas (ex.: pagamentos) retornando uma imagem preta de fallback com a flag `is_sensitive=True` (`phone_agent/adb/screenshot.py:54-55`, `phone_agent/adb/screenshot.py:95-109`).

## 6. Planejamento, memória e reflexão

O agente é **single-agent** (`PhoneAgent` em `phone_agent/agent.py:42-253`), sem papéis separados de planejador/verificador. O loop principal (`phone_agent/agent.py:84-110`) executa até `max_steps` (padrão 100, definido em `phone_agent/agent.py:20`) ou até o modelo retornar `finish`.

**Memória**: O agente mantém `_context` (lista de mensagens) que acumula o histórico da conversa (`phone_agent/agent.py:81`). Para economizar espaço, as **imagens são removidas da última mensagem do contexto após cada step** (`phone_agent/agent.py:205`), mantendo apenas o texto. Isso limita a capacidade de raciocinar sobre estados visuais passados.

**Planejamento**: O modelo é instruído a usar tags `<think>` e `<answer>` (`phone_agent/config/prompts_en.py:16-27`). O `<think>` deve conter a análise da tela atual e o raciocínio; o `<answer>` deve ter **exatamente uma linha de pseudo-código** executável (`phone_agent/config/prompts_en.py:76`). Não há plano explícito de múltiplos passos — o modelo decide a próxima ação a cada screenshot.

**Decisão de término**: O agente termina quando:
- A ação tem metadado `"finish"` (`action.get("_metadata") == "finish"`) ou o resultado da execução indica término (`result.should_finish`) (`phone_agent/agent.py:227`).
- O tipo de ação for desconhecido (diferente de `"do"` ou `"finish"`), o que gera `should_finish=True` (`phone_agent/actions/handler.py:66-71`). Importante: ações conhecidas que falham internamente retornam `should_finish=False` (`phone_agent/actions/handler.py:77-81`, `phone_agent/actions/handler.py:86-88`), não encerrando o loop.
- A chamada à API do modelo falhar, retornando imediatamente um `StepResult` finalizado com a mensagem de erro (`phone_agent/agent.py:178-187`).

**Resposta a perguntas**: O modelo pode extrair dados da tela durante o `<think>` e incluí-los na mensagem final do `finish`. Não há ferramenta específica de extração — tudo é feito pelo modelo de linguagem visual analisando a screenshot. O pacote registra ações como `Note` e `Call_API` (`phone_agent/actions/handler.py:241-251`), mas ambas são placeholders vazios que apenas retornam sucesso sem executar lógica real.

---

## Revisão

**Âncoras conferidas:** 34

**Correções aplicadas:**

1. **Seção 4 - Intervalo de configuração:** O rascunho citava `phone_agent/config/timing.py:12-34`. Corrigido para `phone_agent/config/timing.py:11-34`, pois a classe `ActionTimingConfig` começa na linha 11.
2. **Seção 4 - Passos do fluxo de digitação:** O rascunho afirmava genericamente que os delays eram usados nos passos 2 a 5. Adicionei âncoras exatas para cada `time.sleep` dentro de `phone_agent/actions/handler.py:159`, `162-163`, `166-167` e `170-171`.
3. **Seção 4 - Omissão de parsing especial:** O rascunho não mencionava o tratamento hardcoded para extração de texto no `parse_action`. Adicionado com âncora `phone_agent/actions/handler.py:348-353`.
4. **Seção 5 - Âncoras de delay:** O rascunho listava os delays apontando para o bloco inteiro `timing.py:37-76`. Substituí pelas linhas exatas de cada variável (42, 46, 47, 49).
5. **Seção 5 - Recuperação de erro:** O rascunho dizia que o agente "captura e executa finish". Esclarecido que ele chama `self.action_handler.execute(finish(...))` novamente (`phone_agent/agent.py:215-216`).
6. **Seção 5 - Erros internos vs Exceções:** O rascunho implicava que qualquer erro encerraria a tarefa. Corrigido: exceções no `try/except` do agente encerram, mas erros tratados dentro dos handlers (ex: coordenadas faltando) retornam `should_finish=False` e o loop continua (`phone_agent/actions/handler.py:85-88`).
7. **Seção 5 - Omissão de Take_over e Confirmação:** O rascunho afirmava que "não há verificador separado ou modo cuidadoso". Adicionada a existência de `confirmation_callback` (`handler.py:139-145`) e `Take_over` (`handler.py:235-239`).
8. **Seção 5 - Omissão de telas sensíveis:** Adicionada a informação sobre fallback de screenshot preta para telas protegidas (`phone_agent/adb/screenshot.py:54-55`).
9. **Seção 6 - max_steps:** O rascunho dizia "padrão 100" sem âncora. Adicionada a referência `phone_agent/agent.py:20`.
10. **Seção 6 - Remoção de imagens:** O rascunho dizia "imagens são removidas do contexto". Precisão adicionada: é removida da *última mensagem* do contexto (`phone_agent/agent.py:205`).
11. **Seção 6 - Decisão de término por erro de modelo:** O rascunho omitiu que falhas na requisição ao LLM encerram o loop imediatamente. Adicionado com âncora `phone_agent/agent.py:178-187`.
12. **Seção 6 - Ações desconhecidas vs falhas:** O rascunho agrupava erro e tipo desconhecido como geradores de `should_finish=True`. Corrigido: ação desconhecida (nome inválido) retorna `should_finish=False` (`handler.py:77-81`), apenas tipos de metadados desconhecidos retornam `True` (`handler.py:66-71`).
13. **Seção 6 - Omissão de Note e Call_API:** Adicionado que essas ações existem no dicionário de handlers, mas são placeholders vazios (`phone_agent/actions/handler.py:241-251`).

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

O prompt de sistema em inglês está em `phone_agent/config/prompts_en.py:8-79`. O pacote não inclui o arquivo equivalente em chinês, mas o agente seleciona o idioma via `AgentConfig.lang` (`phone_agent/agent.py:22`) e chama `get_system_prompt(self.lang)` (`phone_agent/agent.py:28`). As regras mais importantes extraídas do prompt disponível são:

1. **Pensar antes de agir** — o modelo deve primeiro analisar a tela dentro de `<think>...<think>` e só depois emitir a ação (`phone_agent/config/prompts_en.py:18`, reforçado em `phone_agent/config/prompts_en.py:75`).
2. **Uma única linha de ação por resposta** — o bloco `<answer>` deve conter exatamente uma chamada de pseudocódigo (`phone_agent/config/prompts_en.py:76`).
3. **Coordenadas relativas (0–1000)** — toques e arrastos usam listas de dois inteiros que representam posição numa grade de 0 a 1000, convertida depois para pixels absolutos (`phone_agent/config/prompts_en.py:30`; conversão em `phone_agent/actions/handler.py:110-116`).
4. **Formato estrito de saída** — o modelo é instruído a seguir a estrutura `<think>` / `<answer>` sem desvios (`phone_agent/config/prompts_en.py:21-27`).
5. **Preferir `Launch` para abrir apps** — o prompt orienta a usar a ação `Launch` com o nome correto do app em vez de navegar manualmente até ele (`phone_agent/config/prompts_en.py:54-55`).
6. **Encerramento explícito** — a tarefa termina apenas quando o modelo emite `finish(message=...)` (`phone_agent/config/prompts_en.py:66-71`).

## 8. Avaliação

Não há harness de benchmark, script de teste ou métrica de pontuação no pacote. Não existe menção a AndroidWorld nem a qualquer outro ambiente de avaliação. Os únicos números declarados são hiperparâmetros do modelo padrão (`autoglm-phone-9b`, temperatura 0.0, top_p 0.85 — `phone_agent/model/client.py:19-22`) e limites de tempo configuráveis (`phone_agent/config/timing.py:12-76`). Portanto, não é possível extrair resultados de desempenho ou acurácia deste código.

## 9. Lições para o zylos

**Árvore que não sai ("could not get idle state")**
Resolve o problema na raiz: este projeto não usa `uiautomator dump` em nenhum momento. A percepção vem exclusivamente de captura de tela via `screencap -p` (`phone_agent/adb/screenshot.py:46`) enviada como imagem base64 ao modelo de visão-linguagem (`phone_agent/agent.py:158`). Se a captura falhar, gera uma imagem preta de fallback em vez de travar (`phone_agent/adb/screenshot.py:95-109`). Para o zylos, abandonar a dependência de árvore XML e passar a usar um VLM com screenshot eliminaria esse erro.

**09 (versão do Android) — valor cortado pelo filtro OCR**
Não ajuda diretamente quanto à estratégia de leitura de texto, pois o Open-AutoGLM não faz OCR local; delega toda a leitura ao VLM. Porém, a lição indireta é que o modelo recebe a imagem inteira sem recortes por filtro `contendo`. O zylos poderia enviar a região completa da tela ao modelo verificador em vez de fatiar o texto antes de avaliar.

**03 (desligar rotação automática) — não achou o interruptor**
Ajuda parcialmente. Como o zylos depende de árvore UI, um nó invisível ou fora do viewport some. Este projeto toca por coordenadas relativas (`phone_agent/actions/handler.py:130-148`), então se o elemento aparece na screenshot, o VLM pode apontá-lo mesmo sem nó XML. Além disso, a ação `Swipe` (`phone_agent/actions/handler.py:175-188`) permite rolar a tela de configurações para revelar opções ocultas. Contudo, o pacote não tem lógica específica para puxar o painel rápido, então essa alternativa de caminho continuaria ausente.

**05 (renomear aparelho) — limpar campo e diálogo duplo**
Resolve a limpeza de campo. O agente troca temporariamente para o ADB Keyboard (`phone_agent/adb/input.py:56-87`), dispara o broadcast `ADB_CLEAR_TEXT` (`phone_agent/adb/input.py:40-53`) e só então digita o novo texto via `ADB_INPUT_B64` com codificação UTF-8 em base64 (`phone_agent/adb/input.py:8-37`). Isso apaga o conteúdo anterior de forma confiável, algo que o zylos não consegue com `input text` puro. Quanto ao segundo diálogo de aviso, o loop do agente simplesmente captura a nova tela no passo seguinte (`phone_agent/agent.py:144`) e o modelo decide tocar no novo botão OK naturalmente; não há tratamento especial, mas o ciclo contínuo lida com isso.

**02 (tempo limite da tela) — afirmou ter feito sem ter feito**
Ajuda. O Open-AutoGLM remove a imagem do contexto após cada passo (`phone_agent/agent.py:205`), mas no passo seguinte captura uma nova screenshot e a envia junto com o histórico textual (`phone_agent/agent.py:162-169`). Isso dá ao modelo evidência visual fresca para confirmar se a configuração realmente mudou antes de emitir `finish`. O zylos poderia adotar a mesma prática: exigir que o modo cuidadoso compare a screenshot pós-ação com o estado esperado antes de aceitar a conclusão. Adicionalmente, os delays configuráveis após cada operação (`phone_agent/config/timing.py:42-49`, padrão de 1 segundo) dão tempo para a tela assentar antes da próxima captura.

---

## Revisão

| # | O que estava errado no rascunho | O que ficou na versão final | Âncoras conferidas |
|---|---|---|---|
| 1 | Seção 7, item 1: afirmava `</think>` na citação da linha 18 | Corrigido para `<think>` (a linha 18 contém literalmente `<think>...<think>`, provavelmente um erro de digitação no próprio código-fonte) | 2 |
| 2 | Seção 7, item 3: âncora `prompts_en.py:30-33` para "listas de dois inteiros" | Reduzido para `prompts_en.py:30` (a descrição exata "list of 2 integers" está apenas na linha 30; as linhas 31-33 são exemplo HTML/pseudocódigo) | 1 |
| 3 | Seção 7, item 5: âncora `prompts_en.py:55-56` para instrução sobre `Launch` | Corrigido para `prompts_en.py:54-55` (a orientação está nas linhas 54-55; a linha 56 já inicia o bloco de exemplo) | 1 |
| 4 | Seção 8: âncora `client.py:19-23` para hiperparâmetros | Corrigido para `client.py:19-22` (as quatro linhas relevantes são 19 a 22; a linha 23 é `frequency_penalty`) | 1 |
| 5 | Seção 9, último parágrafo: âncora `timing.py:42-48` para delays padrão | Corrigido para `timing.py:42-49` (a linha 49 define `default_launch_delay`, parte do mesmo bloco de atrasos de dispositivo) | 1 |

**Total de âncoras conferidas:** 34 referências únicas no pacote foram verificadas linha a linha. Todas as demais âncoras do rascunho original estavam corretas e foram mantidas.
