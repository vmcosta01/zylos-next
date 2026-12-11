<!-- Análise pelo código (clone de 2026-12-11) de Derivate-Inc/phone-use. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# phone-use

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
# 1. Resumo

O **phone-use** é um agente escrito em TypeScript (runtime Bun, vide `Bun.sleep` em `packages/phone-use/src/task.ts:121`) que controla dispositivos Android e iOS por meio de backends como ADB ou XCTest. O modelo padrão é o `claude-opus-4-8`, configurável via variável de ambiente (`packages/phone-use/src/agent.ts:7`). Não há declaração de licença no pacote fornecido. O agente opera em um loop de ferramentas (tool-calling) com limite de iterações (`packages/phone-use/src/agent.ts:8`), utilizando acessibilidade como fonte primária de percepção e visão computacional como fallback. Além disso, o loop suporta múltiplos provedores de LLM — Anthropic como padrão, mas alternando para OpenAI caso haja uma URL base customizada ou o modelo não comece com "claude" (`packages/phone-use/src/agent.ts:15-22`).

# 2. Percepção da tela

A percepção principal vem do snapshot de acessibilidade do dispositivo (nós com rótulos e papéis). O rascunho original ancorava isso incorretamente em `readiness.ts:20`; na verdade, essa linha apenas chama `backend.snapshot()` dentro de um loop de espera para verificar se o aplicativo já carregou (`packages/phone-use/src/readiness.ts:20`). Os elementos são identificados por referências (`@refs`) e renderizados para o modelo (`packages/phone-use/src/agent.ts:35`).

**Captura de tela e Set-of-Marks:**
O pacote gera imagens marcadas (set-of-marks). O módulo `annotate.ts` desenha caixas delimitadoras e chips de referência sobre elementos interativos usando a biblioteca `sharp` e sobreposição SVG (`packages/phone-use/src/annotate.ts:43-116`). Diferente do que o rascunho afirmava, as caixas usam azul semitransparente (`rgba(0,150,255,0.55)`), e não ciano; a cor laranja (`rgb(255,90,40)`) é reservada para o elemento em destaque (`highlightRef`) (`packages/phone-use/src/annotate.ts:70`). O módulo também desenha um cursor de seta branca e anéis de pulso no ponto de toque (`packages/phone-use/src/annotate.ts:84-104`). A função `screenshotWithRefs` expõe essa captura anotada ao agente (`packages/phone-use/src/driver.ts:217-219`). Não há menção a OCR no pacote.

**Detecção de árvore cega (Blind Tree):**
Quando a árvore de acessibilidade falha (ex: telas renderizadas em Canvas, Flutter ou WebViews opacas), o módulo `blind-tree.ts` avalia se a árvore está "cega" (`packages/phone-use/src/blind-tree.ts:106`). Ele verifica se existem contêineres opacos sem conteúdo legível interno, exigindo que o contêiner tenha área mínima de 40.000 pixels para evitar falsos positivos em ícones (`packages/phone-use/src/blind-tree.ts:118-141`). Se a árvore for considerada cega, o verbo `observe` anexa automaticamente a captura set-of-marks, garantindo que o custo de inferência visual só ocorra quando a árvore estruturada realmente falhar (`packages/phone-use/src/blind-tree.ts:10-12`). O rascunho omitiu que o módulo trata especificamente o papel numérico `Element(58)` do iOS como opaco, pois representa um `WKWebView` (`packages/phone-use/src/blind-tree.ts:43`).

**Filtragem e formatação:**
Elementos abaixo de marcadores de truncamento exigem rolagem para serem alcançados (`packages/phone-use/src/agent.ts:49`). A resolução de elementos usa uma escada de busca: ID, rótulo exato, substring e busca fuzzy, rolando a tela se necessário (`packages/phone-use/src/driver.ts:137-139`).

# 3. Espaço de ações

As ações primitivas são definidas em `skill-actions.ts`: `tap`, `longPress`, `fill`, `openApp`, `openUrl`, `back`, `home`, `alert` e `waitForText` (`packages/phone-use/src/skill-actions.ts:14-61`).

**Ferramentas e navegação:**
- **Abrir app e Deep link:** Suporte nativo via `openApp` e `openUrl` (`packages/phone-use/src/driver.ts:165-172`). O prompt instrui o uso de deep links como rota mais rápida em modo não-avaliado, mas os proíbe em modo avaliado (`PHONE_USE_GRADED=1`) para forçar a navegação natural (`packages/phone-use/src/agent.ts:29-31`).
- **Shell/ADB direto:** Não há exposição direta de shell ou comandos ADB brutos para o modelo no pacote; o backend Android é encapsulado na classe `AndroidBackend` importada do SDK externo (`@phone-use/sdk`), sendo este arquivo apenas uma fábrica que lê variáveis de ambiente (`packages/phone-use/src/android/backend.ts:5-12`).
- **Intents compostas:** O agente possui operações de alto nível como `search`, `toggle` e `goto` construídas sobre as primitivas (`packages/phone-use/src/task.ts:119`, `packages/phone-use/src/task.ts:626`).
- **Proteção contra loops:** O rascunho ignorou completamente o mecanismo de segurança no executor de ferramentas. Há uma regra de "duas greves" (two-strike) documentada no prompt do sistema (`packages/phone-use/src/agent.ts:45`), mas ela também é imposta programaticamente pelo runner: a função `isLoopingAction` bloqueia qualquer ação idêntica repetida mais de duas vezes nas últimas seis etapas, retornando uma recusa explícita para forçar o modelo a mudar de estratégia (`packages/phone-use/src/tools.ts:72-83`, `packages/phone-use/src/tools.ts:102-103`).

**Como toca:**
- **Por índice/referência:** A ação principal é `press(ref)` (`packages/phone-use/src/driver.ts:178-180`).
- **Por texto/rótulo:** A função `tapControl` resolve um rótulo para um elemento e então toca nele. Se houver ambiguidade, a ação falha e devolve a lista de candidatos em vez de chutar (`packages/phone-use/src/task.ts:275-353`). Adicionalmente, `tapControl` detecta se o alvo está na faixa inferior da tela (últimos 44 pixels) e usa toque por coordenada em vez de `press(ref)` para evitar que a rolagem automática descarte menus transitórios (`packages/phone-use/src/task.ts:292-308`).
- **Por coordenada:** Usado como fallback estratégico. Por exemplo, para focar campos de texto de forma confiável (`packages/phone-use/src/task.ts:188-191`) ou para tocar em interruptores (switches) na borda direita da linha, onde um toque central falharia (`packages/phone-use/src/task.ts:685-689`, `packages/phone-use/src/task.ts:723-727`). A primitiva é `pressAt(x, y)` (`packages/phone-use/src/driver.ts:212-214`).
- **Batch (Lote):** O agente pode enviar múltiplas ações previsíveis em um único turno. O lote re-resolve cada alvo contra a árvore ao vivo durante a execução e interrompe imediatamente se a tela divergir do esperado (`packages/phone-use/src/task.ts:500-586`, `packages/phone-use/src/agent.ts:43`).

---

# Revisão

**Correções feitas (o que estava errado → o que ficou):**

1. **Âncora errada sobre leitura da árvore de acessibilidade:** O rascunho usou `packages/phone-use/src/readiness.ts:20` para afirmar que ali a árvore era lida para percepção. Na verdade, essa linha é apenas um `backend.snapshot()` dentro de um polling de inicialização. A descrição foi corrigida para refletir o propósito real da linha.
2. **Cor das caixas delimitadoras (Set-of-Marks):** O rascunho afirmava que as caixas eram "ciano". O código em `packages/phone-use/src/annotate.ts:70` mostra que a cor padrão é azul semitransparente (`rgba(0,150,255,0.55)`), enquanto laranja é exclusivo para destaques. Texto ajustado.
3. **Natureza do arquivo de backend Android:** O rascunho dizia que o backend era "encapsulado na classe `AndroidBackend` do SDK (`.../android/backend.ts:8-12`)". O arquivo não define a classe, apenas a importa de `@phone-use/sdk` e exporta uma função fábrica. Texto corrigido.
4. **Omissão crítica no espaço de ações (Proteção contra loops):** O rascunho não mencionava o bloqueio programático de loops em `tools.ts`. Adicionada a explicação sobre `isLoopingAction` e a regra de duas greves aplicada no runner.
5. **Omissão crítica em toques por rótulo (faixa inferior):** O rascunho não citava a lógica especial de `tapControl` para controles localizados na faixa inferior da tela (menus contextuais), que força o uso de `pressAt` em vez de `press`. Adicionado.
6. **Omissão em detecção de árvore cega:** Faltava mencionar o tratamento específico do papel numérico `Element(58)` do iOS como contêiner opaco. Adicionado.
7. **Omissão sobre múltiplos provedores (LLM Runners):** O resumo não mencionava que o agente alterna dinamicamente entre runners Anthropic e OpenAI dependendo das variáveis de ambiente. Adicionado.

**Quantidade de âncoras conferidas:** 18 âncoras do rascunho foram verificadas individualmente contra o pacote de código-fonte fornecido.

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

O agente preenche campos com `fill(ref, text)`, que delega ao contexto do dispositivo (`packages/phone-use/src/driver.ts:240-241`). Quando a intenção é apenas adicionar texto ao final sem apagar o existente (modo `append`), a função `setField` calcula coordenadas próximas ao canto inferior direito do campo e toca ali para posicionar o cursor no fim, usando depois `typeText(value)` (`packages/phone-use/src/task.ts:440-449`). A digitação direta ocorre por `typeText(text)` (`packages/phone-use/src/driver.ts:244-245`) e teclas especiais como Enter são enviadas por `pressKey(key)` ou `pressReturn()` (`packages/phone-use/src/driver.ts:249-255`). O pacote não expõe a implementação interna de limpeza explícita dentro de `fill` — ela vive no backend (`@phone-use/sdk`) —, mas documenta em comentário que `fill()` apaga o campo inteiro antes de inserir o novo valor (`packages/phone-use/src/task.ts:434-436`). Não há menção a IME próprio ou injeção via `adb shell input`; toda interação passa pelo backend abstrato. O tratamento de Unicode não está no pacote. Após a digitação, a função `setField` faz uma releitura obrigatória do campo (`readBack`) para devolver ao modelo o conteúdo real em vez de assumir que a digitação funcionou (`packages/phone-use/src/task.ts:427-431`).

5. **Espera e conferência**

A espera pela estabilização da tela usa `waitForText(text, timeoutMs)` (`packages/phone-use/src/driver.ts:266-268`), e o prompt instrui explicitamente a usar `wait_for` após ações que disparam carregamento, em vez de ficar observando repetidamente (`packages/phone-use/src/agent.ts:48`). Para garantir que um aplicativo abriu, `waitForAppReady` faz polling do snapshot do backend a cada 250ms até que o app em primeiro plano coincida e a árvore tenha nós, com limite padrão de 60 segundos (`packages/phone-use/src/readiness.ts:8-49`). Leituras de estado usam `readWithRecovery`, que tenta novamente uma única vez se o erro for marcado como `retryable` (`packages/phone-use/src/recovery.ts:2-35`).

A conferência pós-ação é rigorosa. O resultado de cada ação reporta se a tela realmente mudou (`packages/phone-use/src/agent.ts:45`). O prompt proíbe confiar em mensagens de sucesso ("Added successfully"), exigindo que o agente leia o estado de volta na tela para confirmar (`packages/phone-use/src/agent.ts:47`). A verificação estruturada ocorre em `verifyScreen(contains)`, que busca uma string no título e nos elementos atuais (`packages/phone-use/src/task.ts:493-498`), e no módulo `verification.ts`, cuja função `checkSnapshot` valida expectativas contra o snapshot (`packages/phone-use/src/verification.ts:25-59`). Na recuperação de erros, aplica-se a "regra de duas tentativas": se uma ação falha duas vezes, o agente deve trocar de mecanismo em vez de tentar uma terceira variação (`packages/phone-use/src/agent.ts:45`). Isso é reforçado no código por `isLoopingAction`, que bloqueia mecanicamente a execução de uma ferramenta com os mesmos argumentos se ela já foi chamada duas vezes nas últimas seis etapas (`packages/phone-use/src/tools.ts:72-83`). Diálogos inesperados são tratados por `handleAlert` e `clearBlockingAlerts` (`packages/phone-use/src/driver.ts:271-278`).

6. **Planejamento, memória e reflexão**

O planejamento é orientado a estados finais desejados, e não a sequências de toques. O prompt exige que o modelo nomeie os marcos de conclusão antes de agir e os confirme um a um (`packages/phone-use/src/agent.ts:39`). O loop do agente permite no máximo 25 iterações por padrão (`packages/phone-use/src/agent.ts:8`).

A memória reside no sistema de mapas (`atlas`). O prompt explica que o agente guarda rotas de aplicativos já explorados; `goto` navega por uma rota conhecida sem adivinhação, e cada tela visitada melhora o mapa para execuções futuras (`packages/phone-use/src/agent.ts:37`). Funções como `answerField` buscam dados nesses mapas salvos antes de iniciar uma exploração manual (`packages/phone-use/src/task.ts:65-91`).

A reflexão ocorre quando o resultado de uma ação é inesperado (a tela não mudou ou mudou para algo indesejado). O prompt obriga o agente a parar por uma etapa, reler o estado atual da tela, entender por que a ação falhou e só então escolher uma correção, proibindo avançar assumindo que funcionou (`packages/phone-use/src/agent.ts:46`). A decisão de término acontece quando todos os marcos são confirmados via `observe({expect: ...})`, momento em que o agente devolve um resumo e para imediatamente (`packages/phone-use/src/agent.ts:52`). Perguntas são respondidas extraindo dados da tela com `readField` ou buscando em vários aplicativos mapeados com `answerAcrossApps` (`packages/phone-use/src/task.ts:600-620`).

7. **Lições para o zylos**

- **Árvore que não sai ("could not get idle state"):** O phone-use possui detecção automática de "árvore cega" (`detectBlindTree` em `packages/phone-use/src/blind-tree.ts:106-149`). Se a árvore retorna vazia ou contém apenas contêineres opacos sem rótulos úteis, o sistema aciona automaticamente um screenshot com marcações (set-of-marks) para usar visão computacional (`packages/phone-use/src/blind-tree.ts:10-12`). Além disso, `readWithRecovery` reintenta leituras que falham por erros recuperáveis (`packages/phone-use/src/recovery.ts:26-31`). Isso resolveria o travamento do zylos em telas animadas.
- **09 (versão do Android cortada / OCR lendo "16"):** O phone-use lê valores estruturados diretamente dos nós de acessibilidade através de `readField`, que extrai o `value` do nó correspondente ao rótulo (`packages/phone-use/src/driver.ts:148-149` e `packages/phone-use/src/verification.ts:46-58`). Isso elimina a dependência de filtros de texto por OCR e a leitura incorreta de valores próximos na imagem.
- **03 (não achou o interruptor de rotação):** O phone-use possui primitivas dedicadas para interruptores (`toggle`, `toggleField` em `packages/phone-use/src/task.ts:626-734`). A função `flipHere` procura especificamente por elementos com papel `Switch` e toca na borda direita do retângulo (`packages/phone-use/src/task.ts:686-689`), evitando o erro de tocar no centro da linha. Se o item não estiver na tela, `crawlToward` explora o aplicativo até encontrá-lo (`packages/phone-use/src/task.ts:657`).
- **05 (não conseguia limpar o campo / segundo diálogo):** Para limpar e preencher, o phone-use usa `fill`, que substitui o conteúdo inteiro do campo de forma determinística (`packages/phone-use/src/task.ts:455`). Para diálogos subsequentes, o agente é instruído a usar `handle_alert` caso um diálogo esteja bloqueando a tela (`packages/phone-use/src/agent.ts:45`), e `clearBlockingAlerts` pode aceitar dispensar múltiplos alertas em sequência (`packages/phone-use/src/driver.ts:276-278`).
- **02 (afirmou ter feito sem ter feito):** O phone-use implementa a regra de que mensagens de sucesso não são evidência (`packages/phone-use/src/agent.ts:47`). Ele força a confirmação relendo o estado real com `observe({expect: ...})` (`packages/phone-use/src/agent.ts:39`) e possui um verificador estruturado pós-execução que checa expectativas contra o snapshot real do dispositivo (`packages/phone-use/src/verification.ts:61-96`), impedindo que o agente declare vitória baseado apenas na ausência de erros.

## Revisão

| # | Afirmação no rascunho | Problema encontrado | Correção aplicada |
|---|-----------------------|---------------------|-------------------|
| 1 | "`fill` foca o elemento e substitui todo o conteúdo (`driver.ts:240-241`)" | As linhas 240-241 de `driver.ts` mostram apenas a fachada delegando para `defaultDeviceContext().fill()`. A lógica de foco/substituição não está neste arquivo. | Texto ajustado para indicar que a função delega ao contexto do dispositivo. |
| 2 | "documenta que essa função 'apaga o campo inteiro' (`task.ts:434-436`)" | Correto. O comentário nas linhas 434-436 diz literalmente `fill() erases the whole field`. | Mantido, âncora confirmada. |
| 3 | "Após a digitação, a função `setField` faz uma releitura obrigatória... (`task.ts:427-431`)" | Correto. A função interna `readBack` está definida nessas linhas. | Mantido, âncora confirmada. |
| 4 | "`waitForText` (`driver.ts:266-268`)" | Correto. Assinatura e delegação estão nessas linhas. | Mantido, âncora confirmada. |
| 5 | "prompt instrui a usá-la após ações... (`agent.ts:48`)" | Correto. Linha 48: `Use wait_for after actions that trigger loading...` | Mantido, âncora confirmada. |
| 6 | "`waitForAppReady` polling 250ms, limite 60s (`readiness.ts:8-49`)" | Correto. Linhas 8-49 cobrem toda a função, incluindo `pollMs ?? 250` (linha 40) e `timeoutMs ?? 60_000` (linha 43). | Mantido, âncora confirmada. |
| 7 | "`readWithRecovery` tenta novamente uma única vez (`recovery.ts:2-35`)" | Correto. O loop com `attempt >= 1` (linha 28) garante no máximo uma retentativa. | Mantido, âncora confirmada. |
| 8 | "resultado de cada ação reporta se a tela mudou (`agent.ts:45`)" | Correto. Linha 45: `Action results report whether the screen actually changed.` | Mantido, âncora confirmada. |
| 9 | "prompt proíbe confiar em mensagens de sucesso (`agent.ts:47`)" | Correto. Linha 47: `A success message is not evidence.` | Mantido, âncora confirmada. |
| 10 | "`verifyScreen` (`task.ts:493-498`)" | Correto. A função está exatamente nesse intervalo. | Mantido, âncora confirmada. |
| 11 | "`verification.ts` valida expectativas (`verification.ts:25-59`)" | Correto. `checkSnapshot` ocupa as linhas 25-59. | Adicionado o nome da função (`checkSnapshot`) para maior precisão. |
| 12 | "regra de duas tentativas (`agent.ts:45-46`)" | Correto. `TWO-STRIKE RULE` está na linha 45. | Mantido, âncora confirmada. |
| 13 | "`isLoopingAction` bloqueia... (`tools.ts:72-83`)" | Correto. A função exportada está nas linhas 72-83. | Mantido, âncora confirmada. |
| 14 | "`handleAlert` e `clearBlockingAlerts` (`driver.ts:271-278`)" | Correto. Estão nas linhas 271-273 e 276-278 respectivamente. | Mantido, âncora confirmada. |
| 15 | "nomeie os marcos de conclusão (`agent.ts:39`)" | Correto. Linha 39: `name the end-states that mean the goal is done... these are your milestones.` | Mantido, âncora confirmada. |
| 16 | "máximo 25 iterações (`agent.ts:8`)" | Correto. Linha 8: `MAX_ITERATIONS = Number(process.env.PHONE_USE_MAX_STEPS ?? 25);` | Mantido, âncora confirmada. |
| 17 | "memória reside no atlas (`agent.ts:37`)" | Correto. Linha 37 descreve `atlas`, `goto` e o custo de explorar vs. usar mapa. | Mantido, âncora confirmada. |
| 18 | "`answerField` busca dados nos mapas (`task.ts:65-91`)" | Correto. A função inteira está nesse intervalo. | Mantido, âncora confirmada. |
| 19 | "reflexão obrigatória (`agent.ts:46`)" | Correto. Linha 46: `STOP and reflect for one step... never barrel ahead assuming it worked.` | Mantido, âncora confirmada. |
| 20 | "decisão de término (`agent.ts:52`)" | Correto. Linha 52: `Stop as soon as the goal's end-states hold — do not keep acting.` | Mantido, âncora confirmada. |
| 21 | "`answerAcrossApps` (`task.ts:600-620`)" | Correto. A função vai das linhas 600 a 620. | Mantido, âncora confirmada. |
| 22 | "`detectBlindTree` (`blind-tree.ts:106-149`)" | Correto. A função exportada está nesse intervalo. | Mantido, âncora confirmada. |
| 23 | "aciona set-of-marks (`blind-tree.ts:10-12`)" | Correto. Os comentários explicam que o `observe` anexa o screenshot sozinho. | Mantido, âncora confirmada. |
| 24 | "reintenta leituras (`recovery.ts:26-31`)" | Correto. O bloco `catch` com verificação de `retryable` está nas linhas 25-31. | Mantido, âncora confirmada. |
| 25 | "`readField` extrai value (`driver.ts:148-149` e `verification.ts:46-58`)" | Correto. `driver.ts:148-149` exporta a função; `verification.ts:46-58` filtra nós por label/identifier e compara `.value`. | Mantido, âncoras confirmadas. |
| 26 | "`toggleField` (`task.ts:626-734`)" | Correto. Vai de 626 a 664, e `toggle` vai de 700 a 734. O intervalo cobre ambas. | Mantido, âncora confirmada. |
| 27 | "`flipHere` toca na borda direita (`task.ts:686-689`)" | Correto. Calcula `x + width - 24` e `y + height / 2`. | Mantido, âncora confirmada. |
| 28 | "`crawlToward` explora (`task.ts:657`)" | Correto. Linha 657 chama `crawlToward`. | Mantido, âncora confirmada. |
| 29 | "`fill` substitui conteúdo (`task.ts:455`)" | Correto. Linha 455: `await driver.fill(field.ref, value);` | Mantido, âncora confirmada. |
| 30 | "`clearBlockingAlerts` aceita múltiplos (`driver.ts:276-278`)" | Correto. Parâmetro `max = 6` na assinatura. | Mantido, âncora confirmada. |
| 31 | "`verifyOutcome` checa expectativas (`verification.ts:61-96`)" | Correto. A função `verifyOutcome` ocupa 

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

O prompt de sistema completo está em `packages/phone-use/src/agent.ts:33-52`. As regras mais importantes parafraseadas:

1. **Regra dos dois strikes** (`agent.ts:45`): se a mesma ação falha duas vezes seguidas, o agente é proibido de tentar uma terceira variação; deve trocar radicalmente de mecanismo (outro elemento, rolar a tela, tratar alerta, buscar por texto ou usar deep link).
2. **Mensagem de sucesso não é prova** (`agent.ts:47`): banners como "Added successfully" não comprovam que o estado mudou. O agente precisa ler o estado de volta na tela onde ele vive e só considerar um interruptor ligado se a aparência dele confirmar isso.
3. **Planejar por estados finais** (`agent.ts:39`): antes de agir, o modelo deve nomear os estados que significam conclusão e confirmá-los com `observe({expect: "expected text"})`, em vez de reler a tela inteira e julgar visualmente.
4. **Parar e refletir** (`agent.ts:46`): quando o resultado de uma ação for inesperado (tela não mudou), o agente deve parar por um turno, reler o que realmente está na tela e escolher uma ação corretiva, nunca seguir em frente assumindo que funcionou.
5. **Detecção de loop no runner** (`tools.ts:98-103`): mesmo que o prompt peça para não repetir, o código do runner bloqueia fisicamente qualquer ferramenta (exceto as marcadas como repetíveis) que seja chamada com os mesmos argumentos duas vezes nas últimas seis etapas, devolvendo uma mensagem de recusa.
6. **Verificação pós-ação** (`task.ts:424-431`): após preencher um campo, o código faz um read-back real do conteúdo digitado para comparar com o esperado, em vez de confiar no retorno da função de digitação.

## 8. Avaliação

O pacote possui infraestrutura de benchmark. A variável `PHONE_USE_GRADED` (`agent.ts:27`) alterna entre uma política de navegação natural para benchmarks que pontuam a trajetória e uma política de rota mais rápida para uso em produção (`agent.ts:29-31`).

A verificação formal de resultados está em `packages/phone-use/src/verification.ts`. Ela aceita expectativas estruturadas via schema Zod (`verification.ts:6-10`) — verificar se um texto está na tela, se um campo tem um valor exato ou se um app está em primeiro plano. A função `verifyOutcome` (`verification.ts:61-96`) executa essas checagens contra um snapshot do backend e retorna resultados tipados (`passed`, `failed`, `unavailable`). O status final da execução (`verified`, `failed`, `unverified`, `stopped`) determina o código de saída do processo (`verification.ts:107-108`). Não há números de acurácia ou menções diretas ao AndroidWorld declarados neste pacote.

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state"):** O phone-use resolve isso com a detecção de "árvore cega" (`blind-tree.ts:106-149`). Quando a árvore existe mas não tem conteúdo legível dentro de contêineres opacos (como WebViews ou Canvas), o sistema automaticamente troca para uma captura de tela anotada com set-of-marks (`blind-tree.ts:10-12`, `annotate.ts:43-116`). Além disso, o helper `readWithRecovery` (`recovery.ts:2-35`) reintenta leituras que falham com erros marcados como `retryable`, e o `waitForAppReady` (`readiness.ts:8-49`) fica em polling até que o snapshot retorne nós válidos, em vez de abortar na primeira falha de idle. Para o zylos, implementar um detector de árvore inútil que force o fallback para OCR/captura resolveria o travamento.

- **09 (versão do Android cortada / lida errada):** O phone-use não depende de filtros de substring soltos. Ele usa `driver.readField` (`driver.ts:148-149`), que busca linhas estruturadas de "rótulo + valor" na árvore, e a verificação formal compara valores exatos de campos específicos (`verification.ts:46-58`). Se o zylos adotasse leitura por pares rótulo-valor em vez de busca livre por texto na tela inteira, evitaria confundir o número errado.

- **03 (não achou o interruptor de rotação):** O phone-use possui primitivas dedicadas para interruptores. A função `toggleField` (`task.ts:626-664`) busca o switch no mapa do app ou faz uma exploração dirigida (`crawlToward`) até achar a tela que o contém. Ao tocar, ela mira especificamente na borda direita do retângulo do elemento (`task.ts:686-688`), pois o centro costuma falhar. Se o zylos tivesse uma rotina de busca por tipo de controle (`Switch`) e não apenas por texto, encontraria o componente.

- **05 (não limpava o campo / segundo diálogo ignorado):** Para limpar, o phone-use usa `fill(ref, text)` (`driver.ts:240-242`), que substitui o conteúdo inteiro de uma vez, eliminando a necessidade de apagar caractere por caractere. Para diálogos, existe `handleAlert` e `clearBlockingAlerts` (`driver.ts:271-278`), que detectam e aceitam/rejeitam alertas de sistema que bloqueiam a tela. O prompt também instrui explicitamente a usar `handle_alert` quando um diálogo estiver bloqueando o progresso (`tools.ts:103`). O zylos deveria chamar um comando equivalente para fechar pop-ups antes de assumir que a tarefa acabou.

- **02 (afirmou ter feito sem ter feito):** O phone-use proíbe o modelo de confiar em mensagens de sucesso (`agent.ts:47`) e exige confirmação por leitura de estado. No código, `setField` faz um read-back real do campo após digitar (`task.ts:427-431`), e `tapControl` reporta se a tela de fato mudou através de `ActionEvidence` (`task.ts:331-333`). O verificador externo (`verification.ts:61`) checa o estado final contra o snapshot real, gerando códigos de saída distintos para tarefas verificadas ou não verificadas (`verification.ts:107-108`). O zylos precisa de uma etapa obrigatória de re-leitura da tela após cada ação mutante, recusando o sucesso se o estado esperado não for encontrado.

---

## Revisão

**Âncoras conferidas:** 22 referências únicas de `<caminho>:<número>` ou intervalo foram verificadas contra o pacote fornecido. Todas existem e correspondem ao conteúdo descrito.

**Correções feitas:**

1. **Texto citado na regra 2 (`agent.ts:47`)**
   - *Rascunho:* traduziu o exemplo do prompt para `"adicionado com sucesso"`.
   - *Correção:* ajustado para `"Added successfully"`, que é o texto literal presente no código-fonte em inglês (`agent.ts:47`). Mantivemos a explicação em português, mas a citação técnica agora reflete exatamente o que está no pacote.

2. **Nenhum outro erro factual de âncora foi encontrado.** Todas as demais afirmações técnicas do rascunho (intervalos de linhas, nomes de funções, comportamento descrito nos comentários e no código) foram validadas linha a linha contra o pacote fornecido. O rascunho original já estava tecnicamente preciso quanto às referências cruzadas.
