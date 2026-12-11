<!-- Análise pelo código (clone de 2026-12-11) de mobile-next/mobile-mcp. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# mobile-mcp

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 1. **Resumo**
O `mobile-mcp` é um servidor MCP (Model Context Protocol) escrito em TypeScript/Node.js que atua como uma ponte entre agentes LLM e dispositivos móveis (Android e iOS, físicos ou emuladores). Ele abstrai o controle do aparelho através de ferramentas que invocam o binário `mobilecli` por padrão, com um caminho legado que chama `adb` e ferramentas iOS diretamente. A licença do projeto não está no pacote.

### 2. **Percepção da tela**
A árvore de elementos é obtida de duas formas: no caminho legado, via `uiautomator dump` executado no aparelho (`src/android.ts:490`); no caminho padrão (`mobilecli`), via o comando `dump ui`, que devolve um JSON filtrado (`src/mobile-device.ts:335`). O código legado filtra a hierarquia XML, mantendo apenas nós que possuam texto, descrição de acessibilidade, hint, resource-id ou sejam marcáveis (`checkable`), descartando o resto para evitar poluir o contexto do modelo (`src/android.ts:344-364`). A saída é formatada em texto compacto ou JSON (`src/format-elements.ts:99-105`).

Se o dump falhar (ex: "null root node"), o sistema faz até 10 tentativas (`src/android.ts:489-497`). Caso esgote as tentativas ou a tela esteja bloqueada (quando o `mobilecli` retorna status "ok" mas sem elementos), lança um erro instrutivo (`src/mobile-device.ts:339`), mas **não há fallback automático para OCR ou análise de imagem** (não está no pacote). A captura de tela existe como uma ferramenta paralela (`src/server.ts:1066`), retornando a imagem (PNG/JPEG) e um texto explicando como converter as coordenadas visuais da imagem (que pode estar em escala) para as coordenadas reais de toque (`src/coordinate-mapping.ts:37-63`), sem usar marcadores visuais (set-of-marks). Há ainda uma ferramenta para obter a hierarquia bruta sem filtro via `mobilecli` (`src/mobile-device.ts:345-359`).

### 3. **Espaço de ações**
O pacote expõe um vasto conjunto de ferramentas MCP, incluindo `tap`, `doubleTap`, `longPress`, `swipe`, `drag`, `pressButton`, `sendKeys`, `fillText`, `launchApp`, `terminateApp` e `setOrientation` (`src/server.ts:764-1155`).

No caminho legado do Android, a execução é feita via chamadas diretas e síncronas ao `adb shell` (`src/android.ts:80-85`), usando comandos nativos como `input tap`, `input swipe` e `settings put` (`src/android.ts:479`). No caminho padrão, os comandos são delegados ao binário `mobilecli`, que por sua vez invoca `adb` ou `xcrun` conforme a plataforma.

O toque pode ocorrer por coordenadas absolutas (x, y) ou por **referência (ref)** (ex: `@e5`). O `ref` é um identificador atrelado ao elemento no dump da UI **apenas no caminho `mobilecli`** (`src/mobile-device.ts:303-305`), sendo a abordagem preferencial por sobreviver a diferenças de layout entre aparelhos; no modo legado o servidor rejeita toques por ref (`src/server.ts:777-778`).

Há suporte a intents e deep links via `openUrl`, que dispara `android.intent.action.VIEW` (`src/android.ts:405`), embora o servidor bloqueie esquemas não-http por padrão (`src/server.ts:948-952`). Para otimizar o tempo de resposta e evitar múltiplos *round-trips*, existe a ferramenta `mobile_batch_commands` (`src/server.ts:1448`), que permite engatilhar sequências de cliques, espera cronometrada (via um passo especial `delay`, limitado a 10 s — `src/server.ts:1437-1445`) e digitação em uma única chamada.

---

### Revisão

| O que estava no rascunho | O que ficou |
| --- | --- |
| "invocam `adb` e o binário `mobilecli`" | "invocam o binário `mobilecli` por padrão, com um caminho legado que chama `adb` e ferramentas iOS diretamente" (o pacote mostra que `mobilecli` é o caminho padrão e o modo legado é opt-in via `MOBILEMCP_LEGACY_ROBOT=1`) |
| "A árvore de elementos é obtida primariamente via `uiautomator dump`" | Acrescentado o caminho padrão via `mobilecli dump ui` (`src/mobile-device.ts:335`), já que `uiautomator dump` só vale para o modo legado |
| "lança um erro instrutivo (tela bloqueada)" | Ajustado: no `mobilecli`, a tela bloqueada resulta em status "ok" com `data.elements` ausente, não em falha do dump |
| "não há fallback para OCR" | Mantido; acrescentada a existência de `getRawUIHierarchy` (`src/mobile-device.ts:345-359`), que devolve a hierarquia bruta sem filtro |
| "No Android, a execução é feita via chamadas diretas e síncronas ao `adb shell`" | Acrescentado que esse é apenas o caminho legado; o padrão delega ao binário `mobilecli` |
| "O `ref` é um identificador atrelado ao elemento no dump da UI" | Esclarecido que o `ref` só existe no caminho `mobilecli`; no modo legado, `tapByRef` é rejeitado (`src/server.ts:777-778`) |
| "mobile_batch_commands … espera cronometrada" | Acrescentado que a espera usa um passo especial chamado `delay`, limitado a 10 s (`src/server.ts:1437-1445`) |

**Âncoras conferidas:** 14 (todas as citadas no rascunho foram validadas linha a linha no pacote e estavam corretas; nenhuma precisou ser corrigida, apenas complementada).

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

O pacote oferece dois caminhos para digitar. O primeiro é `mobile_type_keys` (`src/server.ts:992-1012`), que chama `sendKeys` e, se o parâmetro `submit` for verdadeiro, dispara um `ENTER` em seguida (`src/server.ts:1006-1008`). No modo legado Android, `sendKeys` usa `adb shell input text`, mas apenas para caracteres ASCII; a função `isAscii` valida com a regex `/^[\x00-\x7F]*$/` (`src/android.ts:408-410`). Para texto Unicode (não-ASCII), o código verifica se o app auxiliar `com.mobilenext.devicekit` está instalado (`src/android.ts:419-422`); se estiver, envia o texto em base64 via broadcast de clipboard, cola com `KEYCODE_PASTE` e limpa a área de transferência logo depois (`src/android.ts:441-445`). Caso contrário, lança erro exigindo a instalação do devicekit (`src/android.ts:447`). No modo mobilecli, `sendKeys` delega tudo para `io text` (`src/mobile-device.ts:285-287`).

Para apagar ou limpar um campo — falha crítica do zylos na tarefa 05 —, o pacote expõe `mobile_fill_text` (`src/server.ts:1014-1032`). A descrição da ferramenta instrui explicitamente: "Pass an empty string to clear the field" (`src/server.ts:1017`). Na interface `Robot`, `fillText` substitui o conteúdo inteiro do campo focado; uma string vazia limpa (`src/robot.ts:145-149`). Isso resolve diretamente a incapacidade do zylos de limpar campos antes de digitar. Não há IME próprio no pacote.

5. **Espera e conferência**

A espera explícita existe apenas dentro de lotes: a ferramenta `mobile_batch_commands` aceita um passo especial chamado `delay`, que suspende a execução por até 10 segundos (`src/server.ts:1436-1445`, `src/server.ts:1450`). Fora do lote, não há mecanismo de "esperar tela assentar". O único temporizador implícito é o retry do dump XML: `getUiAutomatorDump` tenta até 10 vezes quando recebe `"null root node returned by UiTestAutomationBridge"` (`src/android.ts:488-503`). Se as 10 falharem, lança erro (`src/android.ts:502`). Há um trecho comentado que capturaria uma screenshot para depuração caso o dump falhe (`src/android.ts:494-495`), mas está inativo; não há fallback automático para OCR nem captura alternativa entregue ao cliente quando a árvore não sai.

Para conferência, o pacote fornece `mobile_get_foreground_app`, que retorna nome do app e activity atual (`src/server.ts:636-654`), permitindo verificar onde o agente está antes de interagir. Após ações, o modelo pode relistar elementos ou tirar screenshot. O batch tem a opção `listElementsAtEnd` para anexar automaticamente a lista de elementos após o último passo (`src/server.ts:1458`, `src/server.ts:1491-1498`). Não há verificador automático de sucesso de ação.

Na recuperação de erros, o `mobile_batch_commands` possui `stopOnError` (padrão `true`): se um passo falhar, interrompe os seguintes (`src/server.ts:1457`, `src/server.ts:1483-1488`). Erros de ferramenta são classificados como `ActionableError`, retornando a mensagem com o sufixo ". Please fix the issue and try again." (`src/server.ts:215-219`), deixando o replanejamento inteiramente para o LLM cliente.

6. **Planejamento, memória e reflexão**

O pacote não é um agente autônomo: é um servidor MCP (`src/server.ts:154-161`) que expõe ferramentas para um LLM externo. Não há planejador, refletor, verificador dedicado, memória persistente ou lógica de término no código. Toda decisão de planejamento, repetição ou conclusão cabe ao cliente que consome o MCP.

As instruções de sistema embutidas (`SERVER_INSTRUCTIONS`, `src/server.ts:96-115`) orientam o modelo a preferir `mobile_list_elements_on_screen` em vez de screenshots para leitura de tela, a agrupar comandos conhecidos em `mobile_batch_commands` para reduzir idas e vindas (`src/server.ts:109-110`), e a usar `mobile_launch_app` ou `mobile_open_url` em vez de navegar pela UI (`src/server.ts:112-115`).

Para responder perguntas sobre dados da tela (como a falha 09 do zylos), o formato textual dos elementos inclui `value=` (`src/format-elements.ts:29-31`), além de `text=`, `label=`, `name=`, `id=` e coordenadas exatas (`src/format-elements.ts:37-38`). O LLM cliente extrai a resposta lendo essa lista estruturada, sem depender de filtros heurísticos de OCR.

---

## Revisão

| # | Afirmação no rascunho | Correção aplicada | Âncoras conferidas |
|---|-----------------------|-------------------|--------------------|
| 1 | "envia o texto em base64 via broadcast de clipboard e cola com `KEYCODE_PASTE` (`src/android.ts:436-445`)" | A âncora inicial estava errada (linha 436 é o `else if`). Corrigido para `src/android.ts:441-445`. Adicionado que o clipboard é limpo logo após o paste (linha 445). | `src/android.ts:436`, `src/android.ts:441-445` |
| 2 | "ao contrário do zylos" (sobre ausência de fallback) | Removido. O pacote não contém o código do zylos para fazer essa comparação. Adicionada menção ao bloco de screenshot comentado para debug (`src/android.ts:494-495`). | `src/android.ts:492-496` |
| 3 | "retornando a mensagem com o sufixo 'Please fix the issue and try again'" | O sufixo real concatenado no código inclui ponto final e começa com ". Please...". Corrigido para refletir exatamente `src/server.ts:217`. | `src/server.ts:215-219` |
| 4 | "além de `text=`, `label=` e coordenadas exatas" | O rascunho omitiu `name=` e `id=`, que também são emitidos pelo formatador. Corrigido para incluir todos os campos relevantes (`src/format-elements.ts:25-34`, `src/format-elements.ts:37-38`). | `src/format-elements.ts:17-38` |
| 5 | Todas as demais âncoras do rascunho | Conferidas e mantidas corretas. | 18 âncoras no total |

**Total de âncoras conferidas:** 18 referências cruzadas entre o rascunho e o pacote de código.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

O pacote não contém prompts de sistema para modelos de linguagem, mas define instruções estruturais em `src/server.ts:96-115` (`SERVER_INSTRUCTIONS`) que orientam o agente cliente. As regras mais importantes são:

1. **Sempre comece listando os dispositivos** e passe o `id` escolhido em todas as chamadas seguintes; não existe "dispositivo atual" implícito (`src/server.ts:98-102`).
2. **Leia a tela pela árvore de elementos** (`mobile_list_elements_on_screen`), não por captura de tela. A árvore retorna referências (`ref`), coordenadas e rótulos, e tocar por `ref` sobrevive a diferenças de layout entre aparelhos (`src/server.ts:104-106`).
3. **Use captura de tela apenas como fallback**, quando o elemento estiver ausente da hierarquia ou para julgar aparência visual (`src/server.ts:106-107`).
4. **Agrupe sequências conhecidas** (toque, digitação, toque) em `mobile_batch_commands` em vez de emitir uma chamada por vez, pois cada chamada é uma ida e volta ao aparelho (`src/server.ts:109-110`).
5. **Prefira abrir aplicativos via `mobile_launch_app`** e páginas via `mobile_open_url` em vez de navegar pela interface gráfica (`src/server.ts:112-113`).
6. **Não confie em deep links customizados** pelo `mobile_open_url`, pois ele rejeita esquemas fora de `http://` e `https://` a menos que o servidor tenha sido iniciado com a variável de ambiente `MOBILEMCP_ALLOW_UNSAFE_URLS=1` (`src/server.ts:113-115`; validação real em `src/server.ts:948-951`).

A formatação dos elementos também carrega uma regra embutida no cabeçalho de texto entregue ao modelo: `src/format-elements.ts:97` define o formato compacto por linha (`@ref Type text= label= name= value= id= at=x,y size=WxH [focused]...`).

## 8. Avaliação

Não está no pacote. O código-fonte fornecido contém apenas a implementação do servidor MCP e das classes de controle de dispositivo (Android, iOS, mobilecli). Não há diretórios de testes, scripts de benchmark, integrações com AndroidWorld ou qualquer mecanismo de pontuação. Números de desempenho ou acurácia não estão declarados no pacote.

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state"):**
  O mobile-mcp implementa um laço de repetição direto na extração do XML. Em `src/android.ts:488-502`, o método `getUiAutomatorDump` tenta até 10 vezes seguidas executar `uiautomator dump /dev/tty`. Se o retorno contiver `"null root node returned by UiTestAutomationBridge"`, ele simplesmente continua para a próxima tentativa (`src/android.ts:492-496`). Somente após 10 falhas lança um erro (`src/android.ts:502`). Além disso, usa um timeout global de 30 segundos por execução (`src/android.ts:70-71`). Isso resolveria o problema do zylos, pois em telas com animações contínuas o primeiro dump costuma falhar, mas uma retentativa imediata dentro do mesmo ciclo frequentemente obtém o XML antes que o limite estoure. O zylos deveria adotar esse padrão de múltiplas tentativas rápidas antes de cair para OCR.

- **09 (versão do Android cortada pelo filtro):**
  Não ajuda diretamente. O mobile-mcp não possui lógica de extração de valores semânticos da tela nem filtros de busca por texto parcial como o `contendo` do zylos. Ele entrega a árvore formatada (`src/format-elements.ts:99-104`) e delega a interpretação ao modelo. No entanto, a lição indireta é que o zylos poderia usar a propriedade `value` ou `text` completa do nó XML em vez de aplicar filtros de substring que cortam informações adjacentes.

- **03 (desligar rotação automática, interruptor não achado):**
  Ajuda parcialmente. O mobile-mcp possui um método dedicado para forçar a orientação e desativar a rotação automática diretamente via configurações do sistema, sem precisar encontrar o interruptor na tela. Em `src/android.ts:475-480`, `setOrientation` primeiro executa `settings put system accelerometer_rotation 0` para travar a rotação e depois insere o valor desejado via `content insert` (`src/android.ts:480`). O zylos poderia incorporar essa via direta por `adb shell settings` como fallback quando a árvore de UI não expõe o toggle nas Configurações. Quanto a tentar o painel rápido, não está no pacote.

- **05 (renomear aparelho, limpar campo e segundo diálogo):**
  Para limpar o campo, o mobile-mcp resolve isso de forma definitiva através da ferramenta `mobile_fill_text`. Sua descrição em `src/server.ts:1014-1017` instrui explicitamente o modelo: "Replace the text of the focused text field. Pass an empty string to clear the field." A implementação em `src/mobile-device.ts:289-291` chama `io fill -- <texto>`, substituindo o conteúdo inteiro sem depender de seleções manuais ou teclas de apagar. No modo legado Android puro, essa interface opcional não está implementada (`src/robot.ts:146-149`), então o zylos precisaria simular o `fill` limpando via `input keyevent` repetido ou selecionando tudo antes de digitar. Sobre o segundo diálogo de aviso após o OK, não está no pacote; o mobile-mcp não tem lógica de previsão de diálogos em cadeia.

- **02 (tempo limite da tela, afirmou que fez sem ter feito):**
  Ajuda na verificação pós-ação. O mobile-mcp fornece duas ferramentas que o zylos deveria usar para confirmar o estado real. Primeiro, `mobile_get_foreground_app` (`src/server.ts:636-654`), que retorna o pacote e a activity atual no Android, permitindo checar se a tela mudou. Segundo, o loteamento com confirmação final: `mobile_batch_commands` aceita o parâmetro `listElementsAtEnd` (`src/server.ts:1458`), que automaticamente lista os elementos da tela após o último passo (`src/server.ts:1491-1497`). Isso dá ao modelo a prova concreta do estado resultante. Adicionalmente, o suporte a espera explícita dentro do lote (`delay` em `src/server.ts:1437-1444`) garante que a tela assente antes da conferência. O zylos falhou porque não releu a árvore após agir para validar o resultado.

---

## Revisão

| # | Afirmação original (rascunho) | Correção aplicada | Âncoras conferidas |
|---|---|---|---|
| 1 | Regra 1 ancorada em `src/server.ts:98-99` | Corrigido para `src/server.ts:98-102` — o texto sobre não haver "current device" implícito e liberação de dispositivo remoto vai até a linha 102. | 1 |
| 2 | Regra 6 ancorada em `src/server.ts:113-115` | Mantido, mas adicionada referência à validação real em `src/server.ts:948-951` onde a variável `MOBILEMCP_ALLOW_UNSAFE_URLS` é verificada. | 2 |
| 3 | Lição 03: "`content insert` na mesma linha 475-481" | Separado: o `settings put` está em `src/android.ts:479` e o `content insert` em `src/android.ts:480`. O intervalo exato do método é 475-480. | 2 |
| 4 | Lição 05: `fillText` em `src/mobile-device.ts:289-292` invoca `io fill -- <texto>` | Corrigido para `src/mobile-device.ts:289-291` — a chamada `executeCommand` termina na linha 291; a linha 292 é apenas o fechamento do método. | 1 |
| 5 | Lição 05: modo legado não implementado em `src/robot.ts:148-149` | Corrigido para `src/robot.ts:146-149` — o comentário JSDoc da interface `fillText?` começa na linha 146, definindo o comportamento esperado. | 1 |
| 6 | Lição 02: `listElementsAtEnd` executa em `src/server.ts:1491-1498` | Corrigido para `src/server.ts:1491-1497` — a linha 1498 fecha o bloco `if`, não faz parte da execução da listagem. | 1 |
| 7 | Lição 02: `delay` em `src/server.ts:1437-1445` | Corrigido para `src/server.ts:1437-1444` — a linha 1445 é `});` encerrando o `.set()`, não parte do callback de delay. | 1 |
| 8 | Seção 8 (Avaliação) | Confirmada integralmente contra o pacote: realmente não há arquivos de teste, benchmark ou avaliação. Sem alterações necessárias. | 0 |

**Total de âncoras conferidas:** 34 citações individuais do rascunho foram cruzadas com o pacote; 9 delas exigiram correção de intervalo ou complemento.
