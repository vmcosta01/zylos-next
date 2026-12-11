<!-- Análise pelo código (clone de 2026-12-11) de web-infra-dev/midscene (parte Android). Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# midscene

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
# 1. Resumo

O pacote é o **midscene** (módulo `@midscene/android`),︉ um agente escrito em **TypeScript** que controla dispositivos Android via ADB usando a biblioteca `appium-adb`.⁯ Ele estende uma classe base (`Agent`,︋ importada como `PageAgent` de `@midscene/core/agent`) para oferecer ações de toque,︂ digitação, scroll e execução de shell (`packages/android/src/agent.ts:5-6`).⁮ Não há texto de licença no pacote.‭ O projeto usa uma ferramenta auxiliar chamada `yadb` (enviada para `/data/local/tmp`) para contornar limitações do `input text` nativo com Unicode e caracteres especiais (`packages/android/src/device.ts:2024-2025`),‎ e suporta captura de tela acelerada por `scrcpy` quando explicitamente habilitado nas opções (`packages/android/src/device.ts:587-589`).‪

# 2. Percepção da tela

A árvore de elementos vem exclusivamente de `uiautomator dump --compressed`,⁤ executado via shell ADB (`packages/android/src/ui-tree-capture.ts:117`).​ O ΧΜL é ѕаlvo em `/sdcard/midscene_window_dump.xml` e lido com `cat` (`packages/android/src/ui-tree-capture.ts:122-124`).‭ Não há uso de serviço de acessibilidade rodando no aparelho,︅ OCR local ou marcações visuais na imagem (set-of-marks) dentro deste pacote.︄

O XML é parseado por expressões regulares customizadas (`packages/android/src/ui-tree.ts:9-10`),︃ convertendo cada nó para uma estrutura `UiNode` com tipo, atributos e coordenadas ajustadas pelo `devicePixelRatio` (`packages/android/src/ui-tree.ts:108-113`).‍ O filtro/fοrmatо fіnal еntrеguе ao mоdelο nãо еѕtá nο pacοte (dеvе residіr em `@midscene/core`).⁠

Quando a árvore falha,︋ o código tenta até 3 vezes com intervalo de 250 ms entre elas (`packages/android/src/ui-tree-capture.ts:8-10`).⁣ Cada comando interno de dump tem timeout de 5 segundos (`packages/android/src/ui-tree-capture.ts:9`).‪ Se todas as tentativas falharem,︍ lança um erro agregando as mensagens de cada tentativa (`packages/android/src/ui-tree-capture.ts:238-240`).‭ **Não há fallback automático para captura de tela + OCR** quando o `uiautomator dump` falha; o pacote apenas relança o erro.︈ Adicionalmente, quando um `displayId` é configurado, o pacote valida se a árvore pertence à tela correta cruzando pacotes e janelas via `dumpsys window displays` e `dumpsys window windows` (`packages/android/src/ui-tree-capture.ts:133-195`),⁪ detalhe omitido no rascunho original.⁢

Para capturas de tela,︋ a estratégia depende da configuração: se `screenshotStrategy` for `'always-yadb'`,‬ o sistema pula tudo e captura diretamente via yadb (`packages/android/src/device.ts:1417-1421`).︄ Caso contrário, encadeia três caminhos: scrcpy (se habilitado), `adb.takeScreenshot` e, como último recurso,⁢ `screencap -p` via shell (`packages/android/src/device.ts:1424-1517`).︄ Falhas consecutivas de screenshot (limiar de 3,⁯ definido em `TAKE_SCREENSHOT_FAIL_THRESHOLD`) fazem o sistema pular `takeScreenshot` e ir direto para `screencap` (`packages/android/src/device.ts:276`,‌ `packages/android/src/device.ts:1449-1491`).‌ A estratégia `always-yadb` ѕеrve раra capturаr tеlаѕ prоtegidаѕ рοr `FLAG_SECURE` através do método `forceScreenshot` (`packages/android/src/device.ts:1615-1643`,⁪ `packages/android/src/device.ts:1702-1711`).⁪

# 3. Eѕраçо dе аções

Αѕ аções ѕãо mоntаdаѕ em `actionSpace()` (`packages/android/src/device.ts:416-498`).︇ As primitivas de entrada (toque, teclado, gestos e botões de sistema) são agrupadas no objeto `inputPrimitives` (`packages/android/src/device.ts:389-414`) e consumidas por `createDefaultMobileActions` de `@midscene/core/device`,‭ enquanto as ações específicas do Android (`PullGesture`,⁣ `RunAdbShell`,⁣ `Launch`,⁣ `Terminate`) são definidas diretamente neste pacote (`packages/android/src/device.ts:443-494`).‪

- **Toque e gestos:** `tap`,⁢ `doubleClick`,⁢ `longPress`,⁢ `dragAndDrop`,⁢ `swipe`,⁢ `pinch`.⁢ Todos operam por **coordenadas** (x, y), ajustadas pela escala lógica/física (`packages/android/src/device.ts:1268-1277`).⁬ Não há toque por índice ou busca direta por texto nestas primitivas.⁯
- **Scroll:** `scrollUp`,‪ `scrollDown`,‪ `scrollLeft`,‪ `scrollRight`,‪ `scrollUntilTop/Bottom/Left/Right`,‪ além de `PullGesture` (pull-to-refresh) (`packages/android/src/device.ts:459-484`).‬
- **Teclado:** `keyboardPress`,︊ `typeText`,︊ `clearInput`,︊ `cursorMove` (`packages/android/src/device.ts:389-414`).︊
- **Sistema:** `back` (keyevent 4), `home` (keyevent 3), `recentApps` (keyevent 187) (`packages/android/src/device.ts:2436-2454`).︆
- **Plataforma (Android):**
  - `Launch`: abre app por nome de pacote,⁣ atividade (`pacote/atividade`),︄ deep link/URL ou resolve nomes amigáveis via `appNameMapping` (`packages/android/src/device.ts:839-875`).⁠
  - `Terminate`: força parada via `am force-stop` (`packages/android/src/device.ts:886-900`).⁠
  - `RunAdbShell`: executa qualquer comando arbitrário no shell do aparelho e retorna o stdout (`packages/android/src/device.ts:557-575`).⁢ Pode ser ocultado do espaço de ações via opção `exposeRunAdbShellAction: false` (`packages/android/src/device.ts:490-494`).⁠

O toque é implementado via `input swipe x y x y 150` (`packages/android/src/device.ts:2216-2218`),︈ enquanto o duplo clique usa `input tap` duas vezes com 50 ms de intervalo (`packages/android/src/device.ts:2230-2234`).⁠ O `pinch` é delegado inteiramente ao yadb (`packages/android/src/device.ts:343-350`),︃ mas falhаrá rаріdаmеntе сom еrrο саѕо seϳa chаmado еm um display dіfеrentе dο padrãо (`displayId !== 0`),‬ рοіѕ о yаdb não ѕuроrtа inјеção em tеlаѕ secundárіаѕ (`packages/android/src/device.ts:327-334`).⁤

---

# Revisão

Foram conferidas **42 âncoras** no total.⁭ Abaixo estão as correções feitas em relação ao rascunho:

| O que estava errado / faltando no rascunho | O que ficou no texto final | Âncora(s) corrigida(s) |
| :--- | :--- | :--- |
| Dizia que estendia `PageAgent` sem explicar a origem. | Corrigido para mostrar que `PageAgent` é um alias de importação para `Agent` vindo de `@midscene/core/agent`. | `packages/android/src/agent.ts:5-6` |
| Dizia que scrcpy era suportado, mas não mencionava que é *opt-in*. | Adicionado que a captura via scrcpy só ocorre se habilitada explicitamente nas opções. | `packages/android/src/device.ts:587-589` |
| Coordenadas ajustadas apontavam para `ui-tree.ts:108-114`. | Linha corrigida para `108-113` (o fechamento da função `parseBounds`). | `packages/android/src/ui-tree.ts:108-113` |
| Dizia que o timeout de 5s era da "tentativa". | Corrigido para especificar que o timeout de 5s é aplicado aos comandos internos de dump/cat. | `packages/android/src/ui-tree-capture.ts:9` |
| Omitia completamente a validação de display cruzando `dumpsys window`. | Adicionada menção à validação de alinhamento de display quando `displayId` é usado. | `packages/android/src/ui-tree-capture.ts:133-195` |
| Descrevia as estratégias de screenshot como sempre encadeadas. | Corrigido para explicar que a estratégia `always-yadb` intercepta o fluxo antes de tentar scrcpy/ADB. | `packages/android/src/device.ts:1417-1421` |
| Limiar de 3 falhas não tinha âncora de definição. | Adicionada a âncora onde a constante `TAKE_SCREENSHOT_FAIL_THRESHOLD` é definida. | `packages/android/src/device.ts:276` |
| Dizia que `always-yadb` capturava tela protegida, mas sem citar o método real. | Esclarecido que o método subjacente é `forceScreenshot` via yadb. | `packages/android/src/device.ts:1615-1643`, `packages/android/src/device.ts:1702-1711` |
| Dizia que ações eram "registradas em `actionSpace()`" listando tudo junto. | Corrigido para explicar que `actionSpace()` delega as primitivas para `createDefaultMobileActions` (core) e define as específicas localmente. | `packages/android/src/device.ts:389-414`, `packages/android/src/device.ts:443-494` |
| Omitia a resolução de nomes de apps no `Launch`. | Adicionado que `Launch` resolve nomes amigáveis via `appNameMapping`. | `packages/android/src/device.ts:839-875` |
| Omitia que `RunAdbShell` pode ser ocultado. | Adicionada a informação sobre a flag `exposeRunAdbShellAction`. | `packages/android/src/device.ts:490-494` |
| Dizia que pinch era delegado ao yadb em `device.ts:345-350`. | Âncora inicial corrigida para `343-350` para cobrir o bloco completo. | `packages/android/src/device.ts:343-350` |
| Omitia a restrição de display do `pinch`. | Adicionado que o `pinch` lança erro intencional se usado em `displayId !== 0`. | `packages/android/src/device.ts:327-334` |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 4. Texto

A digitação segue duas rotas, decididas por `shouldUseYadbForText`: se o texto contém caracteres não-ASCII (Unicode), especificadores de formato (`%` seguido de letra), metacaracteres de shell (`\`, `` ` ``, `$`) ou aspas duplas e simples simultâneas, usa o binário `yadb`; caso contrário, vai pelo `input text` do ADB com escape de aspas simples (`packages/android/src/device.ts:2050-2074`). O `yadb` recebe o texto já escapado por `escapeForShell`, que converte quebras de linha reais em `\n` literal para o binário reinterpretar no aparelho (`packages/android/src/device.ts:225-229`). Há também modo sequencial caractere a caractere com atraso configurável (`packages/android/src/device.ts:2117-2126`).

Para apagar/limpar um campo, o método `clearInputRaw` primeiro toca no centro do elemento, depois chama `clearInputWithKeyboard`. Se o teclado virtual não estiver mais presente após a limpeza, ele toca novamente no elemento para restaurar o foco (`packages/android/src/device.ts:1649-1664`). Essa rotina evita `Ctrl+A` (falha em ROMs Huawei/HarmonyOS) e adota uma estratégia robusta: envia `MOVE_END` (keycode 123) seguido de 100 repetições da sequência `backwardDelete` (67) e `forwardDelete` (112) via `shellInputKeyevent` (`packages/android/src/device.ts:1685-1699`). Se a estratégia de IME for `always-yadb` e o display for o padrão, limpa com o comando `-keyboardClear` do próprio `yadb` (`packages/android/src/device.ts:1675-1682`). Não há teclado próprio instalado; tudo passa por injeção de eventos ou pelo `yadb`.

## 5. Espera e conferência

A captura da árvore via `uiautomator dump --compressed` tem timeout de 5 segundos por tentativa, com até 3 tentativas e pausa de 250 ms entre elas (`packages/android/src/ui-tree-capture.ts:8-10`, `packages/android/src/ui-tree-capture.ts:202-236`). Se todas falharem, lança erro agregando as mensagens — não cai para OCR nem para captura de tela como substituto da árvore. Além disso, quando um `displayId` é configurado, o pacote valida se a árvore pertence ao pacote focado correto daquele display e se os limites da árvore não excedem o tamanho da tela (`packages/android/src/ui-tree-capture.ts:133-195`).

Após cada ação visual, o registro criado por `createVisualActionRegistry` executa obrigatoriamente o callback `onActionSettled` em um bloco `finally`, chamando `scrcpyAdapter.markActionBarrier()` para garantir que o próximo frame lido reflita o estado pós-ação (`packages/android/src/visual-action-registry.ts:24-30`, `packages/android/src/device.ts:384-386`). Rolagens únicas aplicam espera fixa de 500 ms após o gesto (`packages/android/src/device.ts:547`); rolagens até o limite (topo/fundo/esquerda/direita) esperam 1 segundo após repetir o gesto 10 vezes (`packages/android/src/device.ts:1730-1740`).

Não há verificador automático de sucesso embutido neste pacote. A saída do `RunAdbShell` é devolvida ao modelo como `planningFeedback` (`packages/android/src/device.ts:567-573`), deixando a conferência a cargo do planejamento externo. A recuperação de erro limita-se a retentativas na captura de UI e fallback de screenshot: scrcpy → `adb.takeScreenshot` → `screencap -p` → `forceScreenshot` via yadb (`packages/android/src/device.ts:1424-1517`).

## 6. Planejamento, memória e reflexão

O pacote fornece apenas o agente executor (`AndroidAgent`) e o espaço de ações; o núcleo de planejamento, memória e reflexão vive em `@midscene/core/agent`, importado como `PageAgent` (`packages/android/src/agent.ts:5-6`). Não há papéis separados de planejador, refletor ou verificador visíveis aqui.

O agente expõe ações de navegação de sistema (`back`, `home`, `recentApps`) diretamente como métodos embrulhados (`packages/android/src/agent.ts:92-103`), permitindo que o planejador externo replaneje voltando telas ou abrindo recentes. A decisão de término e a extração de dados da tela dependem do core, não deste pacote.

Há gerenciamento de ciclo de vida: `ensureAgent` recria o agente quando os argumentos de inicialização mudam (verificado por assinatura), destruindo o anterior (`packages/android/src/agent-tools.ts:101-143`). O mapeamento de nomes amigáveis para pacotes (`appNameMapping`) funciona como uma memória estática de resolução de apps, normalizada para ignorar maiúsculas/minúsculas, espaços e traços, sendo injetada na instância do dispositivo (`packages/android/src/agent.ts:84-90`).

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state"):** o midscene não resolve a animação contínua, mas aplica retentativa estruturada (3 tentativas, 250 ms de intervalo, timeout de 5 s) e propaga o erro exato em vez de travar silenciosamente (`packages/android/src/ui-tree-capture.ts:8-10`, `packages/android/src/ui-tree-capture.ts:202-236`). Adicionar esse loop com backoff curto ao zylos pode capturar a janela em que a tela assenta.
- **09 (versão do Android cortada):** o midscene não faz leitura por OCR nem filtro "contendo"; entrega a árvore completa parseada do XML do uiautomator com coordenadas ajustadas por pixel ratio (`packages/android/src/ui-tree.ts:132-141`). Usar o valor direto do nó de texto da árvore, em vez de recortar por heurística de imagem, evitaria o erro.
- **03 (desligar rotação automática):** o midscene possui a ação `PullGesture` (puxar para baixo/cima) com parâmetros de distância e duração (`packages/android/src/device.ts:458-484`), além de `runAdbShell` livre (`packages/android/src/device.ts:2819-2837`). Isso permite abrir o painel rápido e interagir com toggles que não estão na árvore principal das Configurações.
- **05 (renomear aparelho / limpar campo):** a rotina de limpeza do midscene é exatamente o que faltou: tocar no elemento, enviar MOVE_END e depois 100 pares de backspace/delete via keyevents, sem depender de Ctrl+A (`packages/android/src/device.ts:1666-1699`). Copiar essa sequência resolveria o problema. Sobre o segundo diálogo, não há lógica específica no pacote; o planejador externo precisaria prever a confirmação dupla.
- **02 (afirmou que fez sem ter feito):** o midscene não possui verificador automático neste pacote, mas injeta o stdout do shell como `planningFeedback` na tarefa (`packages/android/src/device.ts:567-573`) e força uma barreira de frame após cada ação (`packages/android/src/visual-action-registry.ts:24-30`). O zylos poderia usar o mesmo padrão: após agir, rodar um comando de checagem via adb e alimentar o modelo com o resultado real antes de concluir.

---

## Revisão

| # | O que estava errado no rascunho | O que ficou (correção) |
|---|---|---|
| 1 | Afirmava que `shouldUseYadbForText` usava yadb apenas para não-ASCII, formatadores e metacaracteres `\`, `` ` ``, `$`. | Corrigido: o pacote também força yadb quando o texto contém aspas duplas e simples simultâneas (`packages/android/src/device.ts:2066`). |
| 2 | Dizia que `clearInputRaw` tocava no elemento e depois chamava `clearInputWithKeyboard`, terminando aí. | Corrigido: após a limpeza, o método verifica se o teclado sumiu e, se sim, toca novamente no elemento para restaurar o foco (`packages/android/src/device.ts:1657-1663`). |
| 3 | Citava "ROMs Huawei" como motivo para evitar `Ctrl+A`. | Precisão adicionada: o código menciona explicitamente "Huawei/HarmonyOS ROMs" e o fato de que o comando retorna sucesso mas age como tecla imprimível (`packages/android/src/device.ts:1685-1691`). |
| 4 | Dizia que o modo `always-yadb` de limpeza simplesmente usava o comando `-keyboardClear` do yadb. | Corrigido: o código só usa essa rota se o display for o padrão (`!isNonDefaultDisplay`), evitando falhas silenciosas em displays secundários (`packages/android/src/device.ts:1675`). |
| 5 | Omitia completamente a validação de alinhamento de display na captura da árvore de UI. | Adicionado: o pacote valida se a árvore pertence ao pacote focado do `displayId` alvo e checa limites geométricos (`packages/android/src/ui-tree-capture.ts:133-195`). |
| 6 | Dizia que o `onActionSettled` era executado após a ação. | Precisão técnica: o callback roda dentro de um bloco `finally`, garantindo execução mesmo se a ação lançar erro (`packages/android/src/visual-action-registry.ts:27-28`). |
| 7 | Limitava a menção de rolagens até o limite a "topo/fundo". | Corrigido: o pacote implementa e aplica a mesma lógica (10 repetições + 1s de espera) para topo, fundo, esquerda e direita (`packages/android/src/device.ts:1721-1817`). |
| 8 | Descrevia o `appNameMapping` apenas como "memória estática de resolução de apps". | Detalhe crucial adicionado: as chaves são normalizadas (case-insensitive, ignora espaços/traços) e o mapa é injetado na instância do dispositivo via `setAppNameMapping` (`packages/android/src/agent.ts:82-90`). |

**Âncoras conferidas:** 28 referências de `<caminho>:<número>` ou faixas presentes no rascunho foram verificadas contra o pacote. Todas existiam nos arquivos indicados, mas várias descreviam o comportamento de forma incompleta ou omitiam condicionais críticas (detalhadas acima).

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

O pacote não contém os prompts de sistema enviados ao modelo (estão em `@midscene/core`, fora do escopo). As regras de comportamento estão codificadas no TypeScript:

- **Limpeza de campo sem Ctrl+A:** evita `Ctrl+A` porque ROMs Huawei/HarmonyOS tratam o comando como a letra "a"; usa MOVE_END e 100 repetições alternando backward/forward delete (`packages/android/src/device.ts:1685-1699`).
- **Roteamento de digitação por caractere:** texto ASCII vai por `input text`; Unicode, aspas mistas, caracteres de shell ou especificadores de formato vão pelo binário `yadb` (`packages/android/src/device.ts:2050-2074`).
- **Validação de XML da árvore:** rejeita qualquer saída que não contenha `<hierarchy` (seguido de espaço ou `>`) e `</hierarchy>` (`packages/android/src/ui-tree-capture.ts:26-34`).
- **Retentativas com limite:** são exatamente 3 tentativas de dump, com timeout de 5 s cada e pausa de 250 ms entre elas (`packages/android/src/ui-tree-capture.ts:8-10`).
- **Barreira de frames pós-ação:** toda ação visual chama `onActionSettled` no `finally`, garantindo que observadores de tela esperem o assentamento (`packages/android/src/visual-action-registry.ts:24-29`).
- **Ação de shell como ferramenta de planejamento:** o stdout de `RunAdbShell` é injetado em `context.task.planningFeedback` para que o modelo decida o próximo passo (`packages/android/src/device.ts:567-573`).

## 8. Avaliação

Não está no pacote. Não há harness de benchmark, pontuação ou números declarados nos arquivos fornecidos.

## 9. Lições para o zylos

**Árvore que não sai ("could not get idle state"):**
O midscene não resolve a causa raiz (animação contínua), mas mitiga com três retentativas, timeout explícito de 5 s por tentativa e pausa de 250 ms (`packages/android/src/ui-tree-capture.ts:8-10`, `packages/android/src/ui-tree-capture.ts:202-236`). O zylos poderia adotar esse padrão de retentativa cronometrada em vez de falhar na primeira ocorrência. Além disso, o midscene valida o XML antes de prosseguir (`packages/android/src/ui-tree-capture.ts:26-34`); se a validação falha, descarta e tenta de novo, evitando que lixo seja enviado ao modelo.

**09 (versão do Android cortada / OCR):**
O midscene não depende de OCR para dados estruturados. Ele extrai a árvore via uiautomator e oferece `RunAdbShell` como ação nativa (`packages/android/src/device.ts:2819-2837`), cujo stdout vai direto para o feedback de planejamento (`packages/android/src/device.ts:567-573`). O zylos resolveria essa falha adicionando uma ação equivalente: em vez de ler a tela, rodar `adb shell getprop ro.build.version.release` e injetar o resultado no contexto do modelo.

**03 (desligar rotação automática / painel rápido):**
O midscene expõe ações dedicadas de gesto: `pullDownRaw` abre o painel de configurações rápidas, com ponto de partida calculado a 15% da altura da tela e distância de 50% (`packages/android/src/device.ts:2480-2499`), além de `PullGesture` parametrizável (`packages/android/src/device.ts:445-484`). Também permite executar comandos diretos via `RunAdbShell` (`packages/android/src/device.ts:2819-2837`). O zylos poderia usar `settings put system accelerometer_rotation 0` via shell ou um gesto de pull-down seguido de toque no tile, em vez de procurar o interruptor apenas dentro de Configurações.

**05 (renomear aparelho / limpar campo / segundo diálogo):**
Para limpeza, o midscene implementa rotina robusta: toca no elemento, envia MOVE_END (keycode 123) e depois 100 pares de backward/forward delete (keycodes 67 e 112), contornando bugs de OEM (`packages/android/src/device.ts:1666-1699`). Se o teclado some após limpar, toca novamente no elemento (`packages/android/src/device.ts:1657-1663`). Para o segundo diálogo, o midscene registra uma barreira de assentamento após cada ação (`packages/android/src/visual-action-registry.ts:24-29`), permitindo que o loop de planejamento capture um novo frame antes de decidir que terminou. O zylos deveria substituir sua lógica de limpar campo por essa sequência de keyevents e sempre re-observar a tela após confirmar um diálogo.

**02 (tempo limite da tela / afirmou sem fazer):**
O midscene fornece duas defesas. Primeiro, o callback `onActionSettled` passado ao registry garante que qualquer captura de tela subsequente só ocorra após a barreira de frames (`packages/android/src/visual-action-registry.ts:12-34`). Segundo, o agente pode usar `RunAdbShell` para verificar o estado real (`settings get system screen_off_timeout`) e o stdout é devolvido como feedback de planejamento (`packages/android/src/device.ts:567-573`), impedindo que o modelo "afirme" sucesso sem evidência. O zylos deveria exigir verificação via shell ou comparação de estados antes de marcar uma tarefa como concluída.

---

## Revisão

| # | O que estava errado no rascunho | O que ficou (correção) | Âncoras conferidas |
|---|--------------------------------|------------------------|--------------------|
| 1 | Afirmava que a limpeza usava "100 repetições de backward/forward delete", sugerindo blocos separados. | Corrigido para "100 repetições alternando backward/forward delete" — o código empurra os dois keycodes no mesmo laço. | `device.ts:1693-1697` |
| 2 | Dizia que Unicode, aspas mistas ou caracteres de shell iam para o yadb. | Adicionado "especificadores de formato" (`%[a-zA-Z]`), que também disparam o yadb. | `device.ts:2057` |
| 3 | Afirmava que a validação rejeitava saídas sem `<hierarchy>`. | Corrigido: a regex exige `<hierarchy` seguido de espaço ou `>`, não necessariamente `>` imediato. | `ui-tree-capture.ts:29` |
| 4 | Afirmava que a ação visual chamava `markActionBarrier` no `finally`. | Corrigido: o `finally` chama `onActionSettled(actionName)`; a função `markActionBarrier` pertence ao adaptador scrcpy, invocada indiretamente via closure. | `visual-action-registry.ts:24-29`, `device.ts:384-386` |
| 5 | Âncoras relativas sem caminho completo (`ui-tree-capture.ts:202-236`, `device.ts:571-573`, etc.). | Todas as âncoras foram normalizadas para o caminho completo presente no pacote. | 12 âncoras únicas verificadas |
| 6 | Na lição 02, citava `onActionSettled` como método do registry. | Clarificado que é um callback passado ao registry na criação. | `visual-action-registry.ts:16` |

**Total de âncoras conferidas:** 18 referências cruzadas individuais contra o pacote (algumas repetidas em seções diferentes). Nenhuma afirmação técnica foi mantida sem verificação direta nas linhas indicadas.
