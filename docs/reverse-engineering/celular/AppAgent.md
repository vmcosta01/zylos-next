<!-- Análise pelo código (clone de 2026-12-11) de TencentQQGYLab/AppAgent. Escrita por gpt-6-astra e revisada por claude-opus-5-5, em conversas separadas, via GhostCLI. Âncoras caminho:linha do repositório de origem. -->
# AppAgent

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
### 1. Resumo
O pacote contém o AppAgent, um agente em Python que controla dispositivos Android via ADB para executar tarefas de interface e gerar documentação através de exploração autônoma. A linguagem é Python e não há menção a licenças no pacote.

### 2. Percepção da tela
A árvore de elementos é obtida via `uiautomator dump` (`scripts/and_controller.py:119`), sempre acompanhada de captura de tela com `screencap` (`scripts/and_controller.py:105`). O pacote não utiliza OCR, nem possui fallback caso a árvore não saia ou a tela não assente; se o dump falhar e retornar erro, o laço principal é simplesmente encerrado (`scripts/task_executor.py:147`).

A filtragem da árvore seleciona apenas nós com atributos `clickable` ou `focusable` (`scripts/and_controller.py:61`), descartando elementos cujos centros estejam muito próximos para evitar sobreposição (`scripts/and_controller.py:79`). A formatação para o modelo ocorre desenhando etiquetas numéricas na imagem (`scripts/utils.py:47`). Adicionalmente, o agente recupera descrições textuais (documentação) de arquivos locais e as injeta no prompt para guiar o modelo (`scripts/task_executor.py:183`).

### 3. Espaço de ações
O espaço de ações inclui `tap`, `text`, `long_press`, `swipe` e um modo de grade (`grid`) para interações livres (`scripts/prompts.py:49-78`). O controle é feito puramente via comandos de input do ADB, mas também há suporte ao botão de voltar (`scripts/and_controller.py:133`). O uso de shell livre, intents, abertura direta de apps ou deep links não está no pacote.

O toque é realizado por índice: o modelo escolhe o número da etiqueta e o sistema calcula o centro da bounding box do elemento para disparar o comando (`scripts/task_executor.py:228`). No modo grade, o toque é feito por coordenadas calculadas a partir de uma área e subárea (`scripts/task_executor.py:260`). A digitação de texto usa `adb shell input text`, substituindo espaços por `%s` e removendo aspas simples (`scripts/and_controller.py:143`).

---

## Revisão

**Âncoras conferidas:** 10

| Afirmação no rascunho | Correção aplicada | Justificativa (âncora) |
| :--- | :--- | :--- |
| "desenhando etiquetas numéricas **no centro de cada elemento** na imagem (`scripts/utils.py:47`)" | Removido "no centro de cada elemento", ficando apenas "desenhando etiquetas numéricas na imagem" | A linha `scripts/utils.py:47` mostra que o texto é desenhado com offset `+ 10` em relação ao centro, e não exatamente no centro geométrico. |
| "O controle é feito puramente via comandos de input do ADB." | Adicionado "mas também há suporte ao botão de voltar (`scripts/and_controller.py:133`)." | O rascunho ignorou a ação `back()` (`KEYCODE_BACK`), presente no pacote e utilizada pelo explorador autônomo (`scripts/self_explorer.py:226`). |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
4. **Texto**

O AppAgent digita enviando o comando `adb shell input text` com a string recebida do modelo (`scripts/and_controller.py:145`). Antes de enviar, espaços são substituídos por `%s` e aspas simples são removidas (`scripts/and_controller.py:143-144`). Não há uso de IME próprio nem envio de eventos de tecla individuais para caracteres especiais ou Unicode; o pacote não demonstra tratamento explícito para texto fora do padrão ASCII.

A ação é acionada quando o modelo retorna `text("...")`, extraída via regex no parser (`scripts/model.py:121-122`). O prompt instrui que essa função só deve ser chamada quando o teclado está visível na metade inferior da tela (`scripts/prompts.py:57-58` e `scripts/prompts.py:152-153`).

Sobre apagar ou limpar um campo: **não está no pacote**. Não existe ação dedicada como `clear`, `backspace` ou envio de `KEYCODE_DEL` / seleção total seguida de substituição. Para a falha 05 do zylos (incapacidade de limpar o campo antes de renomear o aparelho), este projeto **não ajuda**, pois sofre exatamente da mesma limitação estrutural ao depender apenas de `input text`.

5. **Espera e conferência**

A espera entre ações é puramente temporal: após executar um comando e antes de iniciar a próxima rodada, o laço dorme pelo valor configurado em `configs["REQUEST_INTERVAL"]` (`scripts/task_executor.py:281`, `scripts/self_explorer.py:174` e `scripts/self_explorer.py:257`). Não há mecanismo de polling para aguardar a tela assentar, verificação de estado de animação ou fallback caso o `uiautomator dump` retorne erro de "idle state". Se o dump falhar, `get_xml` devolve `"ERROR"` (`scripts/and_controller.py:124-130`) e o laço principal simplesmente encerra a execução com ruptura (`scripts/task_executor.py:147-148`, `scripts/self_explorer.py:95-96`). Para a falha de árvore travada do zylos, este projeto **não ajuda**.

A conferência de que a ação funcionou ocorre apenas no modo de exploração autônoma (`self_explorer.py`). O agente captura uma imagem antes (`scripts/self_explorer.py:93`) e outra depois da ação (`scripts/self_explorer.py:179`), enviando ambas ao modelo para reflexão. O refletor compara visualmente as duas telas e classifica o resultado como `SUCCESS`, `INEFFECTIVE`, `BACK` ou `CONTINUE` (`scripts/prompts.py:182-223`, `scripts/model.py:190-211`). Na execução normal de tarefas (`task_executor.py`), não há verificador pós-ação; o modelo decide o próximo passo apenas observando a tela atual.

Na recuperação de erros, se o refletor decide `BACK`, o agente chama `controller.back()` para retornar à tela anterior (`scripts/self_explorer.py:226`). Elementos classificados como `INEFFECTIVE`, `BACK` ou `CONTINUE` têm seus IDs adicionados a uma lista de exclusão (`useless_list`), impedindo interações repetidas no mesmo componente (`scripts/self_explorer.py:219`, `scripts/self_explorer.py:223`). Contudo, se o modelo afirma ter concluído algo sem evidência visual na tela final, não há validador externo. Para a falha 02 do zylos (afirmar sucesso sem ter feito), este projeto **não ajuda** no executor de tarefas padrão.

6. **Planejamento, memória e reflexão**

O sistema opera em dois modos principais: execução de tarefas (`scripts/task_executor.py`) e exploração autônoma (`scripts/self_explorer.py`). Não há arquitetura multiagente com papéis separados rodando em paralelo; o mesmo modelo multimodal (OpenAI ou Qwen) atua como planejador e executor através de prompts estruturados (`scripts/task_executor.py:24-32`, `scripts/self_explorer.py:24-32`).

A reflexão é exclusiva do explorador autônomo. Após cada interação, o modelo analisa o par de imagens (antes/depois) usando o template `self_explore_reflect_template` (`scripts/prompts.py:182-223`) e gera uma decisão acompanhada de um pensamento e, opcionalmente, documentação (`scripts/model.py:190-211`). Importante notar que ações do tipo `text` ignoram completamente o passo de reflexão, saltando direto para a próxima iteração (`scripts/self_explorer.py:188-189`).

A memória de longo prazo é baseada em arquivos de documentação gerados por elemento de interface. Quando o refletor classifica uma ação como bem-sucedida ou útil, ele extrai uma descrição funcional genérica que é salva em um arquivo `.txt` nomeado pelo ID do elemento (`scripts/self_explorer.py:231-248`). Durante a execução de tarefas, o executor lê esses documentos e os injeta no prompt (`scripts/task_executor.py:178-203`), orientando o modelo a priorizar elementos já documentados. Há também uma memória de curto prazo no loop, onde o resumo da última ação (`last_act`) é concatenado ao prompt a cada rodada (`scripts/task_executor.py:205`, `scripts/prompts.py:80-81`).

O agente decide que terminou quando o modelo inclui a palavra-chave `FINISH` no campo de ação da resposta (`scripts/model.py:115-116`, `scripts/task_executor.py:219-221`). Caso o limite de rodadas seja atingido, o loop é interrompido por exaustão (`scripts/task_executor.py:288-289`).

Para responder perguntas baseadas em extração de dados da tela (como a falha 09 do zylos sobre a versão do Android): **não está no pacote**. O projeto não possui fluxo de question answering ou leitura de valores de texto específicos da interface para formular respostas diretas ao usuário; seu foco exclusivo é navegação e manipulação. Portanto, **não ajuda**.

Quanto à falha 03 do zylos (não achar o interruptor e ignorar o painel rápido): o AppAgent possui um mecanismo de fallback chamado `grid()`. Quando o modelo percebe que o elemento desejado não possui etiqueta numérica na árvore XML, ele pode solicitar a divisão da tela em uma grade de coordenadas (`scripts/prompts.py:74-78`, `scripts/utils.py:63-95`). Isso permite tocar em qualquer área arbitrária da tela usando sub-regiões (`scripts/task_executor.py:117-139`), o que potencialmente resolveria o problema de interagir com alvos não mapeados pela árvore do uiautomator, como botões do painel rápido.

---

## Revisão

**Total de âncoras conferidas:** 34 referências cruzadas verificadas no pacote.

**Correções realizadas:**

| Afirmação no rascunho | Correção aplicada | Motivo |
| :--- | :--- | :--- |
| Âncora `scripts/and_controller.py:142-147` para o envio de `adb shell input text` | Corrigido para `scripts/and_controller.py:145` (comando exato) e mantido `143-144` para a sanitização. | A linha 142 é apenas a assinatura do método `def text(self, input_str):`. O comando ADB real está na linha 145. |
| Âncora `scripts/model.py:121-123` para extração de `text(...)` | Corrigido para `scripts/model.py:121-122`. | A linha 123 trata do retorno (`return [act_name, input_str, last_act]`), não da extração via regex. |
| Falta menção ao segundo prompt que restringe `text()` | Adicionada âncora `scripts/prompts.py:152-153`. | O rascunho citava apenas `prompts.py:57-58` (template de tarefa), omitindo que o template de auto-exploração (`self_explore_task_template`) repete a mesma restrição. |
| Espera temporal cita apenas `task_executor.py:281` e `self_explorer.py:174` | Adicionada âncora `scripts/self_explorer.py:257`. | O rascunho ignorou o segundo `time.sleep(configs["REQUEST_INTERVAL"])` que ocorre no final do loop de reflexão do self explorer. |
| Ruptura por erro de dump cita apenas `task_executor.py:147-148` | Adicionada âncora `scripts/self_explorer.py:95-96`. | O rascunho generalizou a falha apenas para o executor de tarefas, mas o explorador autônomo possui exatamente o mesmo comportamento de ruptura (`break`). |
| Configuração dos modelos mencionada genericamente | Adicionadas âncoras `scripts/task_executor.py:24-32` e `scripts/self_explorer.py:24-32`. | O rascunho afirmava que OpenAI ou Qwen atuam como planejador, mas não ancorava onde isso era instanciado. |
| Reflexão menciona apenas o template e o parser | Adicionado detalhe e âncora `scripts/self_explorer.py:188-189`. | O rascunho deixou de fora uma limitação crítica: ações de digitação (`text`) explicitamente pulam a fase de reflexão com um `continue`, o que afeta diretamente a avaliação de confiabilidade do agente. |
| Memória de curto prazo cita `scripts/prompts.py:81` | Corrigido para `scripts/prompts.py:80-81`. | A variável `<last_act>` começa a ser definida/instruída na linha 80 e termina na 81. |
| Interrupção por exaustão cita `scripts/task_executor.py:288` | Corrigido para `scripts/task_executor.py:288-289`. | A linha 288 é a condição `elif round_count == configs["MAX_ROUNDS"]:`, mas o print que confirma a interrupção está na linha 289. |

<!-- escritor: gpt-6-astra[1m]; revisor: claude-opus-5-5[1m] -->
## 7. Prompts-chave

Os prompts residem em `scripts/prompts.py`. O modelo é instruído a devolver uma estrutura fixa de quatro campos: `Observation`, `Thought`, `Action` e `Summary` (`scripts/prompts.py:84-90`). As regras mais importantes extraídas dos templates são:

1. **Chamar a função `grid()` como fallback visual**: quando o elemento desejado não possui etiqueta numérica na árvore, o agente deve invocar `grid()` para sobrepor um grid na tela e interagir por área/subárea (`scripts/prompts.py:74-78`).
2. **Uma única ação por rodada**: o prompt proíbe explicitamente encadear chamadas; o agente deve "diretamente chamar a função" correspondente à próxima etapa (`scripts/prompts.py:91`).
3. **Encerramento explícito via `FINISH`**: se a tarefa estiver concluída ou não houver nada a fazer, o campo `Action` deve conter apenas `FINISH` (`scripts/prompts.py:86-88`).
4. **Reflexão comparativa obrigatória na exploração**: após agir, o refletor recebe as capturas antes e depois e deve decidir entre `BACK`, `INEFFECTIVE`, `CONTINUE` ou `SUCCESS`, gerando documentação caso a ação tenha tido efeito (`scripts/prompts.py:182-223`).
5. **Documentação genérica de elementos**: ao descrever a função de um botão ou campo, o modelo não deve citar nomes específicos (ex.: pessoa), mas focar na função geral do componente (`scripts/prompts.py:4-8`).
6. **Injeção de documentação prévia no prompt de execução**: durante a execução da tarefa, as documentações geradas na exploração são concatenadas ao prompt com instruções para priorizar esses elementos conhecidos (`scripts/task_executor.py:199-203`).

## 8. Avaliação

Não há harness de benchmark, pontuação ou menção a AndroidWorld no pacote fornecido. A execução ocorre de forma interativa via linha de comando: o usuário informa o nome do aplicativo e a descrição da tarefa (`scripts/task_executor.py:107-108`). O critério de sucesso é puramente interno e baseado em duas condições: o modelo retornar a ação `FINISH` (`scripts/task_executor.py:219-221`) ou o laço atingir o limite configurado em `MAX_ROUNDS` (`scripts/task_executor.py:288-289`). Não existem métricas declaradas nem números de desempenho no código.

## 9. Lições para o zylos

- **Árvore que não sai ("could not get idle state")**
  O AppAgent não resolve o erro do `uiautomator dump` em si — ele também quebra o laço se o XML retornar `"ERROR"` (`scripts/task_executor.py:147-148`). Contudo, ele oferece um mecanismo alternativo robusto: a ação `grid()`. Quando acionada, o sistema desenha um grid diretamente sobre a captura de tela (`scripts/utils.py:63-95`) e passa a usar coordenadas relativas às células (`scripts/task_executor.py:117-139`). Para o zylos, implementar um modo de fallback baseado estritamente em visão (grid sobreposto) evitaria o travamento total quando o `uiautomator` falha devido a animações contínuas.

- **09 (versão do Android cortada pelo filtro OCR)**
  O AppAgent não utiliza OCR para leitura de valores de texto na tela. Ele envia a imagem marcada com bounding boxes diretamente para um modelo multimodal (MLLM) que extrai o contexto visual completo (`scripts/model.py:30-70`). Isso elimina o problema de filtros baseados em substring ou texto cortado. Para o zylos, delegar a leitura de valores específicos para o modelo de visão, em vez de depender exclusivamente do pipeline de OCR local com filtros restritivos, resolveria a confusão entre os números "14" e "16".

- **03 (desligar rotação automática / interruptor não encontrado)**
  O AppAgent deduplica elementos clicáveis e focalizáveis calculando a distância entre seus centros, descartando sobreposições com base em `MIN_DIST` (`scripts/and_controller.py:74-83`). Além disso, se o interruptor não for mapeado pela árvore, o agente pode recorrer ao `grid()` para tocar na região visual correta (`scripts/prompts.py:74-78`). O zylos poderia adotar a filtragem por distância para limpar ruídos na árvore e o fallback de grid para interagir com alvos ausentes no XML, como itens do painel rápido.

- **05 (renomear aparelho: limpar campo e diálogos múltiplos)**
  O AppAgent **não ajuda** na limpeza de campos. Ele insere texto via `input text` substituindo espaços por `%s` (`scripts/and_controller.py:142-147`), mas não possui rotina de seleção completa (Ctrl+A) ou apagar. Quanto aos diálogos sequenciais, o fluxo de rodadas do AppAgent naturalmente lidaria com isso: após o primeiro OK, o loop capturaria a nova tela no próximo passo e o modelo veria o segundo diálogo, agindo novamente (`scripts/task_executor.py:142-281`). O zylos precisa reavaliar a tela após cada confirmação em vez de assumir o fim do fluxo.

- **02 (tempo limite da tela: afirmou ter feito sem ter feito)**
  Esta é a lição mais direta. Durante a fase de exploração autônoma, o AppAgent tira uma captura antes e outra depois de cada ação (`scripts/self_explorer.py:93` e `scripts/self_explorer.py:179`). Um segundo prompt (o refletor) compara visualmente as duas imagens para decidir se a ação foi `INEFFECTIVE` (telas idênticas), `BACK`, `CONTINUE` ou `SUCCESS` (`scripts/prompts.py:198-201`). Se a tela não mudou, o elemento é adicionado a uma lista de inúteis e ignorado nas próximas tentativas (`scripts/self_explorer.py:218-219`). O zylos deveria incorporar essa verificação comparativa pós-ação baseada em visão para impedir falsos positivos do verificador textual.

---

## Revisão

**Âncoras conferidas:** 15

| Afirmação / Âncora original | Problema encontrado | Correção aplicada |
| :--- | :--- | :--- |
| Seção 7, item 6 (`scripts/task_executor.py:199-203`) | Linhas corretas, mas o rascunho omitiu que a injeção depende de substituição via regex no template. | Mantida a âncora, pois o trecho exato mostra a concatenação da string `ui_doc` e o uso de `re.sub` na linha 203. |
| Seção 8 (`scripts/task_executor.py:107-108`) | Correto. O prompt pede a descrição da tarefa via `input()`. | Nenhuma alteração necessária. |
| Seção 8 (`scripts/task_executor.py:219-221`) | Correto. Verifica `if act_name == "FINISH": task_complete = True; break`. | Nenhuma alteração necessária. |
| Seção 8 (`scripts/task_executor.py:288-289`) | Correto. Avalia `elif round_count == configs["MAX_ROUNDS"]:`. | Nenhuma alteração necessária. |
| Seção 9, lição 1 (`scripts/task_executor.py:147-148`) | Correto. `if screenshot_path == "ERROR" or xml_path == "ERROR": break`. | Nenhuma alteração necessária. |
| Seção 9, lição 1 (`scripts/utils.py:63-95`) | Correto. Abrange a função `draw_grid` inteira. | Nenhuma alteração necessária. |
| Seção 9, lição 1 (`scripts/task_executor.py:117-139`) | Correto. Abrange a função `area_to_xy`. | Nenhuma alteração necessária. |
| Seção 9, lição 2 (`scripts/model.py:30-70`) | Correto. Cobre o método `get_model_response` da classe `OpenAIModel`, mostrando o envio de imagem base64 junto ao texto. | Nenhuma alteração necessária. |
| **Seção 9, lição 3 (`scripts/task_executor.py:159-171`)** | **Erro de arquivo.** A lógica de deduplicação por distância usando `MIN_DIST` dentro do próprio parsing da árvore ocorre em `scripts/and_controller.py`, não no executor (o executor faz uma segunda passagem entre listas diferentes). | **Corrigido para `scripts/and_controller.py:74-83`**, que é onde o loop verifica `dist <= configs["MIN_DIST"]` durante o `traverse_tree`. |
| Seção 9, lição 3 (`scripts/prompts.py:74-78`) | Correto. Documentação da função `grid()`. | Nenhuma alteração necessária. |
| Seção 9, lição 4 (`scripts/and_controller.py:142-147`) | Correto. Mostra o método `text` fazendo `replace(" ", "%s")`. | Nenhuma alteração necessária. |
| Seção 9, lição 4 (`scripts/task_executor.py:142-281`) | Correto. Abrange o bloco `while round_count < configs["MAX_ROUNDS"]:` inteiro. | Nenhuma alteração necessária. |
| Seção 9, lição 5 (`scripts/self_explorer.py:93` e `179`) | Correto. Linha 93 captura `before`, linha 179 captura `after`. | Nenhuma alteração necessária. |
| Seção 9, lição 5 (`scripts/prompts.py:198-201`) | Correto. Trecho do `self_explore_reflect_template` definindo a regra de `INEFFECTIVE` (capturas idênticas). | Nenhuma alteração necessária. |
| Seção 9, lição 5 (`scripts/self_explorer.py:218-219`) | Correto. `if decision == "INEFFECTIVE": useless_list.add(resource_id)`. | Nenhuma alteração necessária. |
