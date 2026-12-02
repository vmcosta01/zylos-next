# Relatório de engenharia reversa por leitura: tencentqqgylab/appagent
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação
| Campo | Valor |
|---|---|
| repo | tencentqqgylab/appagent |
| commit e data | 2c1900422caf6f9e94e96d5dd984b530e5a5fbf8 2025-03-19 |
| licença | MIT (LICENSE:1) |
| linguagens | Python |
| arquivos versionados | 20 |

O repositório não é trivial no sentido de ser apenas uma demo sem mecanismo, pois implementa um laço de reflexão e geração de documentação, mas é estruturalmente simples (20 arquivos no total, sendo 12 scripts Python, sem testes, sem CI, sem empacotamento). A rodada esperava um agente de Android que explora o app e escreve documentação por app antes de agir. O código confirma exatamente essa expectativa através dos scripts de exploração autônoma, demonstração humana e execução baseada em documentação prévia.

## 2. Propósito e público
O propósito é operar aplicativos de smartphone Android através de um espaço de ação simplificado (toque, deslize, texto) usando modelos de linguagem multimodais (GPT-4V, Qwen-VL), sem necessidade de acesso ao backend do sistema. O público-alvo são pesquisadores de HCI e desenvolvedores de agentes de UI que buscam uma base de código mínima para automatizar tarefas em dispositivos móveis reais ou emulados via ADB.

## 3. Arquitetura e stack
A arquitetura é um conjunto de scripts Python lineares que se comunicam via chamadas de sistema (`os.system`) e arquivos em disco. A stack consiste em Python 3, OpenCV e pyshine para manipulação de imagens e desenho de bounding boxes, `xml.etree.ElementTree` para parsing da hierarquia de UI do Android (uiautomator), e clientes HTTP para as APIs da OpenAI e Dashscope (Qwen). O controle do dispositivo é feito estritamente via binário `adb` invocado por `subprocess.run` (`scripts/and_controller.py:19`).

## 4. Funcionalidades principais
* **Exploração Autônoma**: o script `scripts/self_explorer.py` captura a tela e o XML da UI, rotula elementos clicáveis e focalizáveis com números, envia para o modelo multimodal e executa a ação sugerida. Em seguida, reflete sobre a ação comparando a tela antes e depois para gerar documentação do elemento (`scripts/self_explorer.py:207`).
* **Aprendizado por Demonstração Humana**: `scripts/step_recorder.py` exibe a tela rotulada, pede ao humano para escolher a ação e o alvo, executa no dispositivo e grava o passo. Depois, `scripts/document_generation.py` usa as telas antes e depois para pedir ao modelo que descreva a função do elemento (`scripts/document_generation.py:58`).
* **Execução de Tarefas**: `scripts/task_executor.py` lê a documentação prévia gerada para os elementos visíveis na tela atual, injeta no prompt do modelo como contexto e executa a ação escolhida (`scripts/task_executor.py:178`).
* **Grade de Sobreposição**: quando o modelo não encontra elementos rotulados adequados, pode invocar a ação `grid()`, que desenha uma grade na tela e permite interações por coordenadas de área e subárea (`scripts/task_executor.py:256`, `scripts/utils.py:63`).
* **Controlador Android**: abstrai comandos ADB como `tap`, `swipe`, `text`, `long_press` e `back`, calculando coordenadas centrais a partir dos limites dos elementos extraídos do XML (`scripts/and_controller.py:137`).

## 5. Modelo de extensão / integrações / APIs expostas
Não há APIs expostas, servidor web ou plugins. A extensão é feita adicionando novas classes de modelo em `scripts/model.py` (como `OpenAIModel` e `QwenModel`) que herdam de `BaseModel` e implementam `get_model_response` (`scripts/model.py:12`). A integração com o mundo externo é puramente via ADB e APIs de LLM proprietárias.

## 6. Estado, persistência, memória
O estado é persistido inteiramente no sistema de arquivos. A documentação de cada elemento é salva como um arquivo de texto contendo um dicionário Python serializado via `str()` e lido com `ast.literal_eval` (`scripts/self_explorer.py:234`, `scripts/task_executor.py:184`). As pastas são organizadas por nome do app (`apps/{app}/auto_docs` e `apps/{app}/demo_docs`). Logs de execução, prompts e respostas do modelo são salvos em arquivos `.txt` no formato JSONL dentro de diretórios com timestamp (`scripts/self_explorer.py:131`). Não há banco de dados ou vetorização.

## 7. Segurança
A segurança é inexistente ou delegada. As chaves de API são lidas de `config.yaml` ou variáveis de ambiente (`scripts/config.py:5`) e passadas diretamente nos cabeçalhos HTTP. O agente executa comandos ADB arbitrários sugeridos pelo modelo ou pelo humano, sem sanitização além da substituição de espaços por `%s` em entradas de texto (`scripts/and_controller.py:143`). O uso de `ast.literal_eval` para ler a documentação persistida evita a execução de código arbitrário via `eval`, mas o formato é frágil. O modelo de prompt não possui guardrails contra injeção de prompt via texto exibido na tela do aplicativo.

## 8. Build, testes, CI
Não há arquivos de build, testes automatizados, configuração de CI ou empacotamento. A instalação de dependências é feita via `pip install -r requirements.txt` (`README.md:90`). O repositório é essencialmente um rascunho de pesquisa e não um produto de software maduro.

## 9. Pontos de atenção e riscos
* **Licença**: MIT (LICENSE:1), permissiva, permite uso comercial e modificação, mas exige manutenção do aviso de copyright.
* **Fragilidade de Parsing**: a extração de respostas do modelo é feita com regex rígido (`re.findall(r"Observation: (.*?)$", rsp, re.MULTILINE)` em `scripts/model.py:103`). Qualquer variação na formatação da saída do LLM quebra o fluxo.
* **Custo e Latência**: o agente faz múltiplas chamadas de reflexão e documentação por passo, o que consome muitos tokens de imagem e texto, gerando alto custo financeiro e latência.
* **Ausência de Memória Semântica**: a documentação é recuperada por correspondência exata de ID de recurso ou presença na tela atual, sem busca vetorial ou semântica.
* **Injeção de Prompt**: o texto extraído da tela ou a descrição da tarefa não são sanitizados antes de serem interpolados nos templates de prompt (scripts/prompts.py).

## 10. Escopo da leitura
Foi lido o clone raso completo (20 arquivos). Todos os scripts Python, templates de prompt, configuração e o README foram analisados. Não houve execução do código, interação com dispositivos Android reais ou chamadas às APIs de LLM. A análise cobriu 100% dos arquivos versionados.

## 11. Para o zylos-next (F34)
O que construir: um sistema de extração e indexação de acessibilidade acoplado a um ciclo de reflexão que gera documentação determinística ou via LLM para elementos de interface, permitindo que agentes futuros consultem o significado de botões e campos antes de agir.
Como (em Rust): estender o crate existente `zylos-learn` (crates/zylos-learn/src/lib.rs) para consumir dumps de acessibilidade [corrigido 02/12] (via ADB para Android, UI Automation para Windows, ou AXTree para Web), aplica heurísticas de deduplicação de bounding boxes e usa o `zylos-pensar` para gerar descrições curtas. As descrições seriam armazenadas no `zylos-memory-system` atreladas ao seletor ou ID do elemento.
Por quê: o zylos já possui `zylos-browser` e `zylos-mobile`, mas falta a camada de aprendizado de interface por app que o AppAgent propõe. O AppAgent prova que documentar elementos antes da execução reduz alucinações e tentativas cegas.
O que o zylos já tem na área: `zylos-browser` (anti-detect e WebMCP em crates/zylos-browser/src/context.rs:59), `zylos-mobile` (MCP server mobile em crates/zylos-mobile/src/mcp_server.rs:388), `zylos-rastreador` (extração de markdown e ajuste BM25 em crates/zylos-rastreador/src/rastrear.rs:316), `zylos-learn` (loop aprender, persistir, aplicar em crates/zylos-learn/src/lib.rs:81). [corrigido 02/12]
Veredito final em uma linha: ADOTAR (34.24 árvore de acessibilidade e 34.6 leitura aprendida de sites), pois o mecanismo de reflexão sobre diffs de tela para gerar documentação de UI é um padrão valioso para reduzir a cegueira do agente em interfaces desconhecidas, devendo ser implementado como um skill ou adaptador no `zylos-learn`.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 15 |
| Corretas de primeira | 15 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
