<!-- Análise pelo código (clone de 2026-12-11) de droidrun/mobilerun-portal (AGPL-3.0: só ideias). Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# mobilerun-portal

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
# 1. Resumo

O pacote é o **mobilerun-portal**, um aplicativo Android escrito em **Kotlin** que funciona como portal de controle remoto do aparelho. Ele roda um `AccessibilityService` no próprio dispositivo (`MobilerunAccessibilityService`, que herda de `AccessibilityService` — `app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:52`), expõe servidores HTTP e WebSocket (locais ou via conexão reversa na nuvem) e recebe comandos externos para ler a tela, tocar, digitar, abrir apps, tirar captura e instalar APKs. Além disso, o projeto possui um modo alternativo sem acessibilidade (`PortalService` — `app/src/main/java/com/mobilerun/portal/service/PortalService.kt:23`) que hospeda os mesmos servidores locais, mas deixa as APIs de gestos, árvore de UI, overlay e captura indisponíveis. Não há menção a licença de código aberto nos arquivos fornecidos.

# 2. Percepção da tela

A árvore de elementos vem exclusivamente do **serviço de acessibilidade** rodando no aparelho — não há `uiautomator dump`. O resolvedor de janelas coleta múltiplas raízes, incluindo diálogos sobrepostos, ordenadas por camada (`AccessibilityRootResolver.kt:25-120`).

O projeto oferece duas representações:

- **Árvore resumida (overlay/API padrão):** cada nó visível recebe um `overlayIndex` sequencial; o JSON exportado contém `index`, `resourceId`, `className`, `text` e `bounds` (`JsonBuilders.kt:34-42`).
- **Árvore completa:** um JSON massivo com dezenas de propriedades por nó, construído recursivamente (`AccessibilityTreeBuilder.kt:28-368`).

**Filtros aplicados à árvore:**
- Na árvore resumida (overlay), nós fora da tela ou menores que 5×5 px são descartados (`MobilerunAccessibilityService.kt:760-761`).
- Na árvore completa, o filtro de 5×5 px **não existe**; em vez disso, quando o parâmetro de filtro está ativo, nós com menos de 1% de área visível na tela são podados, mas um pai invisível é mantido se tiver filhos válidos (`AccessibilityTreeBuilder.kt:17, 73-78, 122-124`). Se o filtro for desativado, todos os nós passam (`AccessibilityTreeBuilder.kt:76-77`).
- Profundidade máxima de 128 níveis (`AccessibilityTraversalGuard.kt:8`).
- Ciclos e referências ao próprio pai são bloqueados por um conjunto de caminho ativo (`AccessibilityTraversalGuard.kt:12-31`, `AccessibilityTreeBuilder.kt:60-69, 100-108`).

**Captura de tela:** existe suporte nativo. Em API 30+ usa `AccessibilityService.takeScreenshot()` convertido para PNG em Base64 (`AccessibilityScreenshotApi30.kt:15-109`); em APIs anteriores cai para MediaProjection através de `MediaProjectionScreenshotter` (`MobilerunAccessibilityService.kt:1456-1505`). Antes de capturar, o overlay pode ser escondido temporariamente (`MobilerunAccessibilityService.kt:1465-1478`). Não há OCR local nem set-of-marks no pacote.

**Quando a árvore não sai ou trava:** todas as leituras passam pelo `A11yReadGate`, que impõe timeout de 2 segundos por chave (`ApiHandler.kt:94`). Se o binder de acessibilidade travar, o gate devolve o último snapshot bom marcado como `degraded` com o motivo (`a11y_timeout` ou `a11y_saturated`), em vez de bloquear o servidor (`A11yReadGate.kt:49-84, 99-111`). Além disso, se o resolvedor não achar nenhuma raiz mas houver um snapshot recente (até 750 ms, mesmo pacote/atividade/resolução), ele reutiliza essa lista em vez de devolver vazio (`MobilerunAccessibilityService.kt:677-698, 75-96`).

# 3. Espaço de ações

As ações são despachadas pelo `ApiHandler` via HTTP/WebSocket. Não há execução direta de shell ou `adb` pelo app; o controle vem de fora pela rede.

**Toque e gestos:**
- Toque por coordenada absoluta: `performTap(x, y)` chama `GestureController.tap` (`ApiHandler.kt:701-707`).
- Deslize por coordenadas e duração: `performSwipe(...)` (`ApiHandler.kt:709-715`).
- Ações globais de navegação (voltar, home, recentes) via `performGlobalAction` (`ApiHandler.kt:717-723`, mapeamento em `ApiHandler.kt:547-551`).
- Clique direto em nó de acessibilidade por `ACTION_CLICK` no `nodeInfo` (usado internamente, ex.: forçar parada de app, `ApiHandler.kt:1081`).
- Não há toque por índice de overlay diretamente no `ApiHandler`; o índice serve para o cliente externo calcular a coordenada central do `bounds` e chamar o tap.

**Texto e teclado:**
- Digitação via IME próprio (`MobilerunKeyboardIME`): aceita texto em Base64, decodifica UTF-8 e insere via `InputConnection.commitText`, com verificação pós-inserção (`MobilerunKeyboardIME.kt:70-110`, `InputConnectionTextEditor.kt:42-178`).
- Fallback por acessibilidade: `ACTION_SET_TEXT` no nó focado/editável (`MobilerunAccessibilityService.kt:1036-1043`).
- Limpar campo: `clearText()` do IME chama `inputTextResult("", clear = true)` (`MobilerunKeyboardIME.kt:116-122`); via acessibilidade, calcula o texto final substituindo a seleção inteira (`MobilerunAccessibilityService.kt:144-169`).
- Teclas especiais (Enter, Del, Tab): enviadas como `KeyEvent` pelo IME ou via ações de acessibilidade (`ApiHandler.kt:545-647`).

**Apps e intents:**
- Abrir app por pacote/atividade via `Intent` (`ApiHandler.kt:725-776`).
- Deep links: descobrir, resolver e abrir via `Intent.ACTION_VIEW` com URI (`ApiHandler.kt:778-834`).
- Forçar parada de app: mata o processo em background e, se falhar, abre a tela de Configurações do app e clica no botão "Forçar parada" navegando pela árvore de acessibilidade (`ApiHandler.kt:836-1064`).
- Instalar APK: via `PackageInstaller` com sessão, suportando download de URL e auto-aceite do diálogo de confirmação (`ApiHandler.kt:1543-1764`).

**Outras ações:** leitura/escrita de clipboard (`ApiHandler.kt:472-504`), operações de arquivo (`ApiHandler.kt:2370-2497`), envio de SMS (`ApiHandler.kt:209-225`), streaming WebRTC da tela (`ApiHandler.kt:2076-2343`) e controle de keep-alive da tela (`ApiHandler.kt:2345-2355`).

---

## Revisão

| # | Afirmação no rascunho | Correção aplicada | Âncoras conferidas |
|---|-----------------------|-------------------|--------------------|
| 1 | "roda um `AccessibilityService` no próprio dispositivo" | Adicionado que herda de `AccessibilityService` com âncora correta (`MobilerunAccessibilityService.kt:52`). | 1 |
| 2 | "exposes servidores HTTP e WebSocket (locais ou via conexão reversa na nuvem)" | Adicionada a existência do `PortalService` (`PortalService.kt:23`), um modo alternativo sem acessibilidade que também hospeda servidores locais, omitido no rascunho. | 1 |
| 3 | "Nós fora da tela ou menores que 5×5 px são descartados (`MobilerunAccessibilityService.kt:760-761`)" aplicado genericamente | Corrigido: esse filtro de tamanho mínimo (5×5 px) aplica-se **apenas** à árvore resumida/overlay. A árvore completa (`AccessibilityTreeBuilder`) não usa esse limite; ela usa o limiar de 1% de visibilidade apenas quando o filtro está ativado. | 2 |
| 4 | "em APIs anteriores cai para MediaProjection (`MobilerunAccessibilityService.kt:1456-1505`)" | Esclarecido que a chamada passa por `MediaProjectionScreenshotter` (`MobilerunAccessibilityService.kt:1513`), conforme comentário no código (`MobilerunAccessibilityService.kt:1456-1460`). | 1 |
| 5 | "timeout de 2 segundos por chave" sem âncora explícita do valor | Adicionada âncora `ApiHandler.kt:94` onde `A11Y_READ_TIMEOUT_MS = 2_000L` é definido. | 1 |

**Total de âncoras conferidas/corrigidas nesta revisão:** 6 (além das ~25 âncoras originais do rascunho que foram validadas linha a linha contra o pacote e mantidas por estarem corretas).

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

A digitação é feita primariamente por um IME próprio (`MobilerunKeyboardIME`), que recebe texto em Base64, decodifica em UTF-8 e usa o `InputConnectionTextEditor` para injetar caracteres via `commitText` (`app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:137`).

Para **apagar ou limpar** um campo, o IME chama a rotina de entrada com a flag `clear = true`. O editor calcula uma seleção que abrange todo o texto existente (`app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:257-260`) e substitui pelo novo texto (ou por vazio) via `commitText`. Se o IME falhar ou não estiver ativo, há fallback via Acessibilidade, usando `ACTION_SET_TEXT` diretamente no nó focado (`app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:1042`). Teclas como *Delete* e *Backspace* são tratadas pela função utilitária `calculateDeleteText`, que manipula a seleção e reescreve o texto via Acessibilidade (`app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:1086`). O suporte a Unicode é nativo, tanto via `commitText` no IME quanto pelo mapeamento de `KeyEvent.getUnicodeChar` no fallback (`app/src/main/java/com/mobilerun/portal/api/ApiHandler.kt:636`).

5. **Espera e conferência**

O pacote **não possui** um mecanismo global de "esperar a tela assentar" (idle state) antes de agir. Para evitar travamentos na leitura da árvore, o `A11yReadGate` impõe um *timeout* rígido de 2 segundos; se a árvore não responder, ele serve o último snapshot válido em cache marcado como "degradado" (`app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:74`).

A **conferência** de ações de texto é robusta: o `InputConnectionTextEditor` tira um `Snapshot` do campo antes e depois da injeção via `getExtractedText`, comparando o resultado real com o esperado para retornar `TextInputResult.Verified` (`app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:167-171`).

Na **recuperação de erros** de texto, o editor tenta até duas vezes (`MAX_ATTEMPTS = 2`) com um atraso de 100ms (`app/src/main/java/com/mobilerun/portal/input/InputConnectionTextEditor.kt:45`). Se a sessão de entrada mudar ou o IME falhar, o `ApiHandler` faz fallback automático para a API de Acessibilidade (`app/src/main/java/com/mobilerun/portal/api/ApiHandler.kt:428`). Para ações de toque ou clique, não há verificação pós-ação no pacote; o servidor apenas retorna o sucesso do comando de acessibilidade.

6. **Planejamento, memória e reflexão**

O código fornecido **não contém** o cérebro do agente (LLM, planejador, refletor ou memória de longo prazo). O `mobilerun-portal` atua estritamente como um "braço" executor e servidor local (HTTP/WebSocket) que expõe as APIs do Android para um cliente externo.

A **memória** de curto prazo limita-se a caches de estado: o `A11yReadGate` armazena o último snapshot da árvore para servir em caso de timeout (`app/src/main/java/com/mobilerun/portal/api/A11yReadGate.kt:89`), e o `StateRepository` mantém o estado atual do dispositivo (`app/src/main/java/com/mobilerun/portal/core/StateRepository.kt:20`).

O agente externo **decide que terminou** e faz o **replanejamento**. O portal apenas responde a perguntas extraindo dados da tela sob demanda através de *endpoints* como `getTreeFull` (árvore completa com filtros de visibilidade, `app/src/main/java/com/mobilerun/portal/core/AccessibilityTreeBuilder.kt:28`), `getState` e `getPhoneState` (que informa o app atual, se o teclado está visível e qual nó está focado, `app/src/main/java/com/mobilerun/portal/service/MobilerunAccessibilityService.kt:860`). A extração de dados para respostas (ex: ler a versão do Android) depende inteiramente de como o cliente externo parseia o JSON da árvore fornecido por estas APIs.

---

## Revisão

Foram conferidas **13 âncoras** citadas no rascunho. Apenas uma exigiu correção substancial; as demais estavam corretas.

| O que estava no rascunho | O que ficou (correção) | Motivo |
| :--- | :--- | :--- |
| "o IME chama a rotina de entrada com a flag `clear = true`. O editor lê o texto atual, seleciona tudo (`...InputConnectionTextEditor.kt:257-260`) e substitui por vazio ou pelo novo texto." | "o IME chama a rotina de entrada com a flag `clear = true`. O editor calcula uma seleção que abrange todo o texto existente (`...InputConnectionTextEditor.kt:257-260`) e substitui pelo novo texto (ou por vazio) via `commitText`." | A âncora 257-260 aponta para `selectionFor()`, que apenas calcula os índices da seleção (início 0, fim = tamanho do texto). Ela não "lê o texto atual" nem executa a substituição. A substituição ocorre posteriormente na linha 137 via `connection.commitText(text, 1)`. |
| "Teclas como Delete e Backspace são tratadas via `calculateDeleteText`, que manipula a seleção e reescreve o texto via Acessibilidade" | "Teclas como Delete e Backspace são tratadas pela função utilitária `calculateDeleteText`, que manipula a seleção e reescreve o texto via Acessibilidade" | Ajuste de redação para deixar claro que `calculateDeleteText` (linhas 172-210) é uma função utilitária pura de cálculo de string, enquanto a reescrita via Acessibilidade de fato ocorre nas linhas 1086-1116 de `MobilerunAccessibilityService.kt`. |

**Âncoras conferidas e validadas sem alteração:**
- `InputConnectionTextEditor.kt:137` (uso de `commitText`)
- `MobilerunAccessibilityService.kt:1042` (fallback `ACTION_SET_TEXT`)
- `MobilerunAccessibilityService.kt:1086` (chamada de `calculateDeleteText`)
- `ApiHandler.kt:636` (mapeamento `getUnicodeChar`)
- `A11yReadGate.kt:74` (retorno de snapshot degradado em timeout)
- `InputConnectionTextEditor.kt:167-171` (verificação via `Snapshot` retornando `Verified`)
- `InputConnectionTextEditor.kt:45` (loop de `repeat(MAX_ATTEMPTS)`)
- `ApiHandler.kt:428` (fallback para `stateRepo.inputText`)
- `A11yReadGate.kt:89` (armazenamento de snapshot no cache)
- `StateRepository.kt:20` (manutenção de estado via serviço)
- `AccessibilityTreeBuilder.kt:28` (assinatura de `buildFullAccessibilityTreeJson`)
- `MobilerunAccessibilityService.kt:860` (assinatura de `getPhoneState`)

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

O pacote **não contém** prompts de modelo de linguagem, agentes, planejadores ou refletores. Trata-se exclusivamente do aplicativo Android "mobilerun-portal" (Kotlin), que funciona como uma ponte de controle via serviço de acessibilidade e servidores locais/reversos. Não há licença declarada nos arquivos fornecidos.

Como não há prompts, listo as regras técnicas mais importantes extraídas do código:

1. **Limite de profundidade e ciclos na árvore:** A travessia da árvore de acessibilidade é interrompida se ultrapassar 128 níveis (`AccessibilityTraversalGuard.kt:8-10`) ou se detectar referências cíclicas entre nós (`AccessibilityTraversalGuard.kt:16`, `AccessibilityTreeBuilder.kt:60`).
2. **Timeout para leituras bloqueadas:** Leituras da árvore de acessibilidade passam por um portão com limite rígido de 2000 ms (`ApiHandler.kt:94`); se estourar o tempo, retorna o último snapshot válido marcado como degradado (`A11yReadGate.kt:71-74`).
3. **Filtro de visibilidade por área:** Nós da árvore completa são descartados se tiverem menos de 1% de visibilidade na tela (`AccessibilityTreeBuilder.kt:17`, `AccessibilityTreeBuilder.kt:74-75`).
4. **Verificação de digitação:** O IME próprio verifica se o texto foi inserido corretamente comparando o estado antes e depois via `InputConnection`, retornando resultados tipados como `Verified` ou `Rejected` (`InputConnectionTextEditor.kt:167-171`).
5. **Limpeza de campo garantida:** Para limpar um campo, o editor seleciona todo o texto existente (do índice 0 ao fim) e substitui pelo novo texto, validando se o snapshot cobre o campo inteiro (`InputConnectionTextEditor.kt:257-260`).
6. **Espera ativa por elementos de UI:** Ações críticas (como forçar parada de app) usam um loop de polling (`waitForUiAction`) que testa uma condição repetidamente com intervalos curtos até um timeout (`ApiHandler.kt:1439-1450`).

## 8. Avaliação

Não está no pacote. Não há harness de benchmark, testes de avaliação (AndroidWorld ou outro), rotinas de pontuação ou números de desempenho declarados nos arquivos fornecidos.

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state"):**
  O mobilerun-portal resolve isso de duas formas. Primeiro, não usa `uiautomator dump`; ele lê a árvore diretamente em memória via Serviço de Acessibilidade (`MobilerunAccessibilityService.kt:676`). Segundo, e mais importante para o zylos, ele implementa o `A11yReadGate`. Se a leitura da árvore trava ou demora demais, o portão aplica um timeout de 2 segundos (`ApiHandler.kt:94`) e serve imediatamente o último snapshot válido (cache), marcando a resposta como degradada (`A11yReadGate.kt:71-74`). O zylos deveria implementar um cache de última árvore válida com timeout estrito para não travar o agente quando o `uiautomator` não assenta.

- **09 (versão do Android cortada pelo filtro OCR):**
  O portal extrai textos e propriedades estruturais completas diretamente dos nós da árvore de acessibilidade, incluindo `text`, `contentDescription` e limites exatos (`AccessibilityTreeBuilder.kt:134-135`, `JsonBuilders.kt:25-28`). Não depende de OCR nem de filtros heurísticos de imagem que cortam bordas. O zylos deve priorizar a extração de texto via árvore XML (quando disponível) em vez de depender primariamente de OCR, pois o XML entrega o texto integral do nó sem risco de corte visual.

- **03 (desligar rotação automática / não achou o interruptor):**
  O portal possui acesso a ações globais do sistema, executadas via `GestureController.performGlobalAction` (`ApiHandler.kt:717-723`), e lê janelas sobrepostas e painéis através do `AccessibilityRootResolver`, que varre múltiplas janelas ordenadas por camada (`AccessibilityRootResolver.kt:56-73`). O zylos poderia resolver isso tentando acionar o painel rápido via intent global ou expandindo a busca de nós para incluir camadas de sistema, em vez de procurar apenas na árvore da activity principal.

- **05 (renomear aparelho / limpar campo e segundo diálogo):**
  Esta é a maior lição. Para limpar o campo, o portal usa seu IME customizado (`MobilerunKeyboardIME.kt:116-122`), que chama `inputTextResult("", clear = true)`. O `InputConnectionTextEditor` calcula a seleção do início ao fim do texto atual e a substitui por vazio, verificando o resultado final (`InputConnectionTextEditor.kt:257-260`, `InputConnectionTextEditor.kt:167-171`). Além disso, o portal tem lógica explícita para lidar com diálogos de confirmação sequenciais: após clicar em "Forçar parada", ele entra num loop de espera (`waitForUiAction`) procurando ativamente pelo botão do segundo diálogo de confirmação e clicando nele (`ApiHandler.kt:1050-1063`). O zylos deve substituir o envio de backspaces por uma ação de "selecionar tudo e substituir" e adicionar loops de verificação pós-ação para confirmar se novos diálogos surgiram.

- **02 (tempo limite da tela / afirmou que fez sem ter feito):**
  O portal não confia cegamente no sucesso retornado pelas ações. Ele implementa verificação ativa. Para digitação, compara o snapshot do campo antes e depois (`InputConnectionTextEditor.kt:167-171`). Para cliques em diálogos complexos, faz polling contínuo na árvore para verificar se o elemento alvo desapareceu ou se o estado mudou (`ApiHandler.kt:1439-1450`). O zylos precisa abandonar a confiança cega no output do comando `adb` e introduzir uma etapa obrigatória de re-leitura da tela (via árvore ou OCR) após cada ação de mudança de estado para confirmar que a alteração realmente ocorreu.

---

## Revisão

**Âncoras conferidas:** 17

**Correções feitas:**

| Afirmação no rascunho | Correção aplicada |
| :--- | :--- |
| **Seção 7, item 2:** Citava `ApiHandler.kt:94` como parte da explicação do retorno do snapshot degradado junto com `A11yReadGate.kt:71-74`. | Corrigido: `ApiHandler.kt:94` define a constante `A11Y_READ_TIMEOUT_MS = 2_000L`. O comportamento de retornar o snapshot degradado ocorre exclusivamente dentro de `A11yReadGate.kt:71-74`. |
| **Seção 9, lição "Árvore que não sai":** Citava `A11yReadGate.kt:71-74` para explicar tanto o timeout de 2 segundos quanto o retorno do snapshot degradado. | Corrigido: O valor de 2 segundos vem de `ApiHandler.kt:94`. O `A11yReadGate.kt:71-74` lida apenas com a captura da exceção de timeout e o retorno do cache degradado. |
| **Seção 9, lição "03":** Dizia que o `AccessibilityRootResolver` "varre múltiplas janelas ordenadas por camada" citando `AccessibilityRootResolver.kt:56-73`. | Refinado: As linhas exatas mostram que o filtro separa janelas por tipo (`TYPE_APPLICATION` vs `TYPE_SYSTEM`) e as ordena por camada de forma descendente (`thenByDescending { it.layer }` nas linhas 67-71). A descrição foi mantida, mas a âncora aponta especificamente para a construção da sequência e ordenação. |
| **Demais âncoras** (`AccessibilityTraversalGuard.kt:8-10`, `AccessibilityTraversalGuard.kt:16`, `AccessibilityTreeBuilder.kt:60`, `AccessibilityTreeBuilder.kt:17`, `AccessibilityTreeBuilder.kt:74-75`, `InputConnectionTextEditor.kt:167-171`, `InputConnectionTextEditor.kt:257-260`, `ApiHandler.kt:1439-1450`, `MobilerunAccessibilityService.kt:676`, `AccessibilityTreeBuilder.kt:134-135`, `JsonBuilders.kt:25-28`, `ApiHandler.kt:717-723`, `MobilerunKeyboardIME.kt:116-122`, `ApiHandler.kt:1050-1063`) | Todas verificadas e confirmadas corretas no pacote. Nenhuma alteração necessária. |
