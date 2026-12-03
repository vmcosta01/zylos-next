# Relatório de engenharia reversa por leitura: The-Swarm-Corporation/AgentOS
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | The-Swarm-Corporation/AgentOS |
| Commit | a89bb5dca644d348f84614cb11736c362bf87106 |
| Data | 2025-07-10T17:10:09-07:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Python (11 arquivos), YAML (16 arquivos) |
| Arquivos versionados | 39 |

**Veredito de trivialidade:** O repositório é uma demo embrulhada como SDK. A rodada esperava "implementação mínima em um arquivo", e o código confirma parcialmente: o laço principal vive em `agentos_sdk/main.py` (331 linhas), mas há suporte espalhado em mais 6 módulos Python. Não há mecanismo proprietário de orquestração; tudo delega para o framework `swarms`. Prova da árvore: 39 arquivos totais, dos quais 19 são templates/workflows do GitHub (`.github/`), 5 são Markdown, 1 é Dockerfile, 1 é shell script, deixando apenas 11 arquivos `.py` reais.

## 2. Propósito e público

O README diz que é "A minimal, production-ready implementation of Andrej Karpathy's Agent Operating System architecture" (`README.md:14`). O código faz um wrapper fino sobre a biblioteca `swarms`, injetando ferramentas prontas e um sistema RAG baseado em ChromaDB. O público alvo são desenvolvedores que querem instanciar um agente LLM com acesso a navegador, terminal e modelos locais/remotos com uma chamada de método (`example.py:6-10`). O classificador no `pyproject.toml:60` diz "Development Status :: 4 - Beta", contradizendo o "production-ready" do README.

## 3. Arquitetura e stack

A arquitetura é um monolito procedural disfarçado de classe. O ponto de entrada é `AgentOS` (`agentos_sdk/main.py:28`), que instancia um `Agent` da biblioteca `swarms` (`agentos_sdk/main.py:99`).

Stack lida nos fontes:
- Orquestração de agente: `swarms` (`pyproject.toml:60`)
- Abstração de LLM remoto: `litellm` (`pyproject.toml:61`)
- Automação de navegador: `browser-use` via `langchain-openai` (`agentos_sdk/tools.py:103-104`)
- Modelos locais: `transformers` + `torch` (`agentos_sdk/tools.py:15-18`)
- RAG / Vetores: `chromadb` + `sentence-transformers` (`agentos_sdk/rag.py:3-4`)
- Terminal: `claude-code-sdk` (`agentos_sdk/tools.py:9`)
- Vídeo: `google-cloud-aiplatform` / `genai` (`agentos_sdk/tools.py:11`)
- UI de console: `rich` + `psutil` (`agentos_sdk/dashboard.py:4-17`)

Não há servidor, API REST, ou protocolo de comunicação entre agentes. É estritamente um processo síncrono/assíncrono local.

## 4. Funcionalidades principais

**Laço do Agente (`run`)**
Onde: `agentos_sdk/main.py:229-308`
Como funciona: Recebe uma string `task`. Se `plan_on` for True, chama um agente de raciocínio separado usando Groq/DeepSeek (`agentos_sdk/main.py:271-275`). Injeta contexto do RAG (`agentos_sdk/main.py:278-283`). Processa vídeo via Gemini se fornecido (`agentos_sdk/main.py:286-289`). Delega a execução final para `self.agent.run()` do Swarms (`agentos_sdk/main.py:292-295`). Captura exceções genéricas e retorna a string de erro (`agentos_sdk/main.py:292`).

**Registro de Ferramentas**
Onde: `agentos_sdk/main.py:86-97`
Como funciona: Uma lista plana de funções Python é passada para o construtor do `swarms.Agent`. As ferramentas incluem `run_browser_agent`, `call_huggingface_model`, `safe_calculator`, `call_terminal_developer_agent`, `generate_speech`, etc. Não há validação de esquema JSON, tipagem forte ou controle de permissões nativo; o LLM decide o que chamar via prompt.

**Automação de Navegador**
Onde: `agentos_sdk/tools.py:31-138`
Como funciona: A classe `BrowserAgent` usa `asyncio.run` (`agentos_sdk/tools.py:138`) para executar `browser_use.Agent` com um LLM `ChatOpenAI(model="gpt-4o")` fixo (`agentos_sdk/tools.py:108`). Retorna JSON serializado. O modelo é hardcoded, ignorando o `model_name` passado no construtor (`agentos_sdk/tools.py:67`).

**Agente de Terminal**
Onde: `agentos_sdk/tools.py:391-450`
Como funciona: Usa `claude_code_sdk.query` para enviar tarefas ao Claude Code. As ferramentas permitidas são fixas: `["Read", "Write", "Bash"]` (`agentos_sdk/tools.py:415`). O modo de permissão padrão é `"acceptEdits"` (`agentos_sdk/tools.py:397`), o que significa que o agente pode editar arquivos sem aprovação humana explícita por padrão.

**Sistema RAG**
Onde: `agentos_sdk/rag.py:12-450`
Como funciona: Usa `chromadb.Client()` em memória (`agentos_sdk/rag.py:45`). Divide texto por contagem de palavras grosseira (`agentos_sdk/rag.py:266`). Suporta PDF (`PyPDF2`), CSV (`pandas`), HTML (`BeautifulSoup`) e JSON. O limite de tokens no contexto é controlado por contagem de palavras (`agentos_sdk/rag.py:450`), não por tokenização real.

**Dashboard de Console**
Onde: `agentos_sdk/dashboard.py:23-386`
Como funciona: Classe baseada em `rich` que lê métricas via `psutil` (`agentos_sdk/dashboard.py:45-46`). [NÃO-VERIFICADO] se esta classe é efetivamente instanciada durante o fluxo normal de `main.py`, pois não há importação de `dashboard` em `agentos_sdk/main.py`.

## 5. Modelo de extensão / integrações / APIs expostas

Não há API exposta, webhook, ou interface MCP/A2A. A extensão ocorre exclusivamente pela adição de funções Python na lista `tools` em `agentos_sdk/main.py:86-97`. Qualquer função adicionada ali precisa ser compreendida pelo prompt do LLM (`agentos_sdk/prompt.py:2-110`). O README menciona "Extensible Architecture" (`README.md:37`), mas o código faz apenas injeção de lista de funções.

## 6. Estado, persistência, memória

O estado é efêmero. O cliente ChromaDB é inicializado sem caminho de persistência (`agentos_sdk/rag.py:63`), operando puramente em memória. O conjunto de arquivos processados é um `set()` em memória (`agentos_sdk/rag.py:63`). O histórico de conversação é gerenciado internamente pelo objeto `swarms.Agent` [NÃO-VERIFICADO como o Swarms persiste isso, pois o código do Swarms não está neste repo]. O diretório de artefatos padrão é `"artifacts"` (`agentos_sdk/workspace.py:4`), configurável via variável de ambiente `ARTIFACTS_DIR` (`agentos_sdk/workspace.py:11`). Nota: `tests/test_workspace.py:10` importa `Workspace` e `get_workspace` de `agentos_sdk.workspace`, mas a evidência de `agentos_sdk/workspace.py` mostra apenas a função `check_workspace_dir`. Isso indica que o teste está quebrado ou desatualizado em relação ao código fonte.

## 7. Segurança

Inexistente no nível de infraestrutura.
- **Execução de código arbitrário:** A ferramenta de terminal permite `Bash` com permissão `acceptEdits` (`agentos_sdk/tools.py:415, 397`).
- **Validação de chaves:** O método `env_warning` (`agentos_sdk/main.py:173-188`) tem falha lógica severa: usa `elif` em vez de `if`. Se `OPENAI_API_KEY` estiver definida, mas `ANTHROPIC_API_KEY` não estiver, o aviso para Anthropic nunca será emitido porque o primeiro bloco `if` falhará e o `elif` não será avaliado corretamente para as outras chaves independentes. Na verdade, se `OPENAI_API_KEY` for None, avisa e ignora o resto. Se estiver definida, checa Anthropic. Se Anthropic estiver definida, checa Gemini. Ou seja, exige que TODAS estejam ausentes na ordem exata para avisar, ou avisa apenas a primeira faltante na cadeia.
- **Sanitização de input:** A calculadora segura (`safe_calculator`) é testada contra injeção (`tests/tests.py:292-294`), mas sua implementação não consta na evidência fornecida de `tools.py` (o arquivo foi truncado na linha 450).
- **Isolamento:** Não há sandboxing, containers, ou limites de cgroup. Tudo roda no processo do usuário.

## 8. Build, testes, CI

- **Build:** Poetry (`pyproject.toml:2-3`). Dockerfile básico (`Dockerfile:1-18`) que instala Node.js apenas para instalar `@anthropic-ai/claude-code` globalmente via `setup.sh:3`.
- **Testes:** `pytest` é dependência (`pyproject.toml:85`), mas os testes em `tests/tests.py` usam funções customizadas (`assert_equal`, `assert_true`) em vez de `assert` nativo ou fixtures do pytest. Os testes tentam rodar chamadas reais de API e navegação, falhando graciosamente com `try/except` (`tests/tests.py:218-227, 380-388`). O arquivo `tests/test_workspace.py` testa classes que não existem no módulo atual (`agentos_sdk/workspace.py`).
- **CI:** 13 workflows no `.github/workflows/` (CodeQL, lint, test, release, etc.), mas nenhum código no repo valida se passam.

## 9. Pontos de atenção e riscos

- **Licença:** MIT (`LICENSE:1`). Permite cópia, modificação e uso comercial. Risco legal baixo, mas risco técnico alto devido à qualidade.
- **Engenharia de Prompt Frágil:** O comportamento inteiro depende de um prompt de sistema estático de 110 linhas (`agentos_sdk/prompt.py:2-110`). Mudanças no modelo subjacente podem quebrar a seleção de ferramentas.
- **Dependências Pesadas:** Exige `torch` e `transformers` (`pyproject.toml:63-64`) mesmo que o usuário só queira usar APIs remotas, inflando o tamanho do ambiente.
- **Código Morto / Quebrado:** `dashboard.py` não é usado no fluxo principal. `test_workspace.py` testa símbolos inexistentes.
- **Risco de Comando:** O agente de terminal executa bash diretamente sem gate humano obrigatório.

## 10. Escopo da leitura

Lido integralmente: `agentos_sdk/main.py`, `agentos_sdk/tools.py` (até linha 450, truncado), `agentos_sdk/workspace.py`, `agentos_sdk/rag.py`, `agentos_sdk/prompt.py`, `agentos_sdk/__init__.py`, `agentos_sdk/dashboard.py`, `agentos_sdk/banner.py`, `tests/tests.py`, `tests/test_workspace.py`, `example.py`, `pyproject.toml`, `requirements.txt`, `Dockerfile`, `setup.sh`, `.env.example`, `LICENSE`, `README.md`.
Ficou de fora: O conteúdo exato das 16 configurações YAML do `.github/` (apenas listados na árvore). O restante de `agentos_sdk/tools.py` após a linha 450 (incluindo a implementação de `safe_calculator`, `create_file`, `update_file`, `generate_speech`, `respond_to_user`, `generate_video_single_clip`).

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

**O que o zylos já tem:**
O zylos-next já possui uma arquitetura infinitamente superior e modular para cada peça deste repositório:
- Laço do agente e gestão de ferramentas: `crates/zylos-agente` e `crates/zylos-ferramentas` (com validação de esquema JSON e políticas de efeito).
- RAG e embeddings: `crates/zylos-rag` (suporte a embeddings locais via `Hash` e remotos, chunking inteligente).
- Automação de navegador: `crates/zylos-browser` e `crates/zylos-browser-persistent` (isolamento de perfil, anti-detect).
- Terminal/Sandbox: `crates/zylos-sandbox` e `crates/zylos-docker` (isolamento WASM/Docker).
- Aprovação humana: `crates/zylos-approval` (gates HITL reais, não `acceptEdits` cego).
- Roteamento de modelos: `crates/zylos-pensar` e `crates/zylos-model-config`.
- Multi-agente: `crates/zylos-swarm-orchestrator` e `crates/zylos-a2m`.

**O que construir (Ideias extraídas):**
1. **Separação Planejar/Executar (Plan-on):** O conceito de usar um modelo barato/rápido para gerar o plano e passar para o executor (`agentos_sdk/main.py:270-275`) é útil. No zylos, isso deve ser feito via `crates/zylos-resolver` ou configurando um pipeline no `crates/zylos-fluxos` onde o nó inicial usa um modelo leve (ex: via `crates/zylos-model-config` tier strategy) para estruturar o DAG antes da execução pesada.
2. **Warning de Ambiente Faltante:** A ideia de checar variáveis de ambiente antes de rodar (`agentos_sdk/main.py:173`) é básica, mas estender o comando `zylos-cli doctor` em `apps/zylos-cli/src/doutor.rs` para validar se as chaves necessárias para as skills registradas estão presentes no `crates/zylos-vault` ou no ambiente, falhando cedo. [corrigido 02/12]
3. **Dashboard TUI:** O `agentos_sdk/dashboard.py` tenta fazer uma UI rica. O zylos poderia implementar um modo TUI opcional no `apps/zylos-cli` usando a crate `ratatui`, exibindo métricas do `crates/zylos-analytics` em tempo real.

**Por quê:** O código Python deste repo é inseguro, acoplado e cheio de bugs lógicos (como o `elif` de chaves API). Copiar o código é suicídio técnico. Mas a *ideia* de um modo "planejamento prévio" com modelo distinto e a validação preventiva de credenciais são padrões de UX úteis para operadores de agentes.

**Veredito final:**
SÓ IDEIA (para os itens 34.22 forte planeja/barato executa e 34.8 skill do --help/doctor), motivo: o repo é um wrapper Python trivial, inseguro e parcialmente quebrado sobre a lib `swarms`; o zylos já implementa todos os mecanismos subjacentes (laço, RAG, browser, sandbox, aprovação) em Rust com isolamento real, restando apenas extrair o padrão de UX de planejamento em duas etapas e checagem prévia de ambiente.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 53 |
| Corretas de primeira | 52 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
