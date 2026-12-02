# Relatório de engenharia reversa por leitura: HKUDS/AutoMemory
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repo | HKUDS/AutoMemory (clone aponta para `FFFFFFFANG1/Auto_Memory`) |
| Commit e data | f06be29b69da33dade1a278109372a40c9023d49, 2026-10-29T22:55:43+08:00 |
| Licença | Sem arquivo de licença na evidência. Todos os direitos reservados: só ideias. |
| Linguagens | Python (3428 .py), TypeScript (1166 .ts / 386 .tsx), JSON (7623 .json) |
| Arquivos versionados | 25983 (raso) |
| Pastas de topo | use_cases (25935), reference (32), scaffolds (6), commands (4), assets (3), tests (1) |

**Nota de trivialidade e volume:** O repositório não é trivial em volume (25983 arquivos), mas a esmagadora maioria reside em `use_cases/` (25935 arquivos), que contém snapshots de memória gerados para agentes alvo, conforme instruído a remover no `README.md:65`. O mecanismo real do harness vive em `commands/` (4 arquivos Markdown), `reference/` (catálogo de técnicas e CLI Python) e `scaffolds/` (validadores Python). Não há um motor de execução próprio; o código "executável" são prompts orquestrando LLMs externos. A rodada esperava um catálogo de 29 técnicas de 6 sistemas. O código desmente parcialmente: `reference/README.md:69` declara explicitamente "28 techniques across 6 categories", enquanto o badge do `README.md:9` diz "28_Techniques". A expectativa de 29 está incorreta segundo o próprio índice do autor. Os 6 sistemas analisados estão confirmados em `reference/README.md:15-22`.

## 2. Propósito e público

O propósito é fornecer um harness de engenharia de prompts para que agentes de codificação (Cursor, Claude Code, Codex) projetem, implementem e refinem automaticamente um sistema de memória sob medida para um repositório de agente alvo (`README.md:4`). O público são desenvolvedores usando agentes LLM que precisam tornar seus bots stateful sem inchar o contexto. O método parte da arquitetura do agente alvo, não de uma stack de banco de dados genérica (`README.md:37-39`).

## 3. Arquitetura e stack

A arquitetura é um pipeline de 3 fases acionado via comandos slash (slash commands) ou prompts manuais: Design → Implement → Refine (`commands/auto-memory.md:18-44`).
Não há backend, servidor ou framework de agentes embutido. O "motor" é o próprio LLM do agente de codificação seguindo instruções Markdown.

Stack lida no código:
- Python 3.9+ (`reference/hub/pyproject.toml:9`) com Typer (`reference/hub/pyproject.toml:6`) para a CLI `ask_ref`.
- Hatchling como build system (`reference/hub/pyproject.toml:12`).
- JSON para persistência de estado do loop de refino e catálogo de técnicas.
- Markdown como formato de contrato entre fases (`memory_design.md`, `implemented.md`, `note.md`).

## 4. Funcionalidades principais

### 4.1 Pipeline Orquestrado (Design, Implement, Refine)
O que faz: Guia o agente de codificação através de três fases sequenciais.
Onde: `commands/auto-memory.md:18-44`.
Como funciona: O comando `/auto-memory` chama `/auto-memory-design` (produz `memory_design.md`), depois `/auto-memory-implement` (produz `implemented.md` e inicializa `refine_state.json`), e finalmente `/auto-memory-refine` (roda o loop Critic-Improver). O estado cruza as sessões via arquivos no diretório `<agent-repo>/<agent-name>_memory/` (`commands/auto-memory.md:51-53`).

### 4.2 Fase de Design e Análise de Lacunas
O que faz: Explora o agente alvo, identifica o que é esquecido (gap analysis) e projeta tipos de memória, gatilhos de escrita, métodos de recuperação e orçamento de tokens.
Onde: `commands/auto-memory-design.md:53-159`.
Como funciona: Instrui o agente a ler o código alvo, rodar o agente 1-2 vezes, documentar a janela de retenção (`commands/auto-memory-design.md:31`), classificar lacunas por impacto e causa raiz, e decidir classes de peso (light/medium/heavy) e lógica (rigorous/intelligent). Produz `memory_design.md`.

### 4.3 Fase de Implementação com Contratos de Componentes
O que faz: Constrói o sistema de memória no código do agente alvo e gera contratos de teste.
Onde: `commands/auto-memory-implement.md:49-175`.
Como funciona: Exige implementação fiel ao design. Força a criação de testes funcionais com provedor LLM real, proibindo mocks (`commands/auto-memory-implement.md:100`, `commands/auto-memory-implement.md:172`). Gera `implemented.md` contendo blocos de contrato por componente (`purpose`, `write_method`, `read_method`, `eval_mode`, `persistence`, etc.) em `commands/auto-memory-implement.md:130-151`.

### 4.4 Loop Adversarial Critic-Improver (Refine)
O que faz: Melhora a qualidade da memória iterativamente até 7 fases.
Onde: `commands/auto-memory-refine.md:58-269`.
Como funciona: O Improver (agente pai) altera o código. O Critic (subagente isolado via Task tool) gera traces, pontua, diagnostica fraquezas e decide parar ou continuar. O Critic nunca modifica código fonte (`commands/auto-memory-refine.md:121-122`). A saída do Critic é controlada por escalonamento por caminho (path escalation): caminhos sobrevivem a 2 escalonamentos com nota ≥ 0.9 para se formarem (`commands/auto-memory-refine.md:182-183`).

### 4.5 Catálogo de Referência e CLI ask_ref
O que faz: Consulta técnica de padrões extraídos de 6 sistemas de memória.
Onde: `reference/hub/ask_ref/cli.py:1-231`, `reference/hub/technique_map.json`.
Como funciona: CLI Typer com comandos `ls`, `cat`, `grep`. Carrega `technique_map.json` (`reference/hub/ask_ref/cli.py:24-26`), busca por palavras-chave nos campos textuais das técnicas (`reference/hub/ask_ref/cli.py:192`), e o comando `cat` costura trechos de arquivos `details.md` usando referências de linha exatas (`reference/hub/ask_ref/cli.py:127`).

### 4.6 Validação de Estado de Refino
O que faz: Garante integridade estrutural do `refine_state.json` antes de rodar traces.
Onde: `scaffolds/check_refine_state.py:1-450`.
Como funciona: Script Python puro que valida chaves permitidas (`ROOT_KEYS`, `SCORE_KEYS`, etc.), verifica continuidade de fases, garante que notas estão entre 0 e 1, e valida que apenas o Critic pode emitir decisão de parada (`scaffolds/check_refine_state.py:146`).

## 5. Modelo de extensão / integrações / APIs expostas

Não há API HTTP, SDK ou plugin system tradicional. O modelo de extensão é baseado em **prompts e templates Markdown**.
- Integração com agentes: Feita via cópia dos arquivos `.md` de `commands/` para a configuração de slash commands do Cursor/Claude Code/Codex (`README.md:86-143`).
- Extensão do catálogo: Novos sistemas de memória são adicionados seguindo o workflow em `reference/create_new_ref/SKILL.md:35-186`, que exige criar `details.md` em 8 seções, salvar prompts e adicionar entradas ao `technique_map.json`.
- Sistemas analisados integrados como referência: Zep/Graphiti, Claude Memory, MIRIX, AMA-Agent, Open-Viking, LightGrep (`reference/README.md:15-22`).

## 6. Estado, persistência, memória

O próprio harness não mantém estado em banco de dados. Todo o estado do processo de construção de memória é persistido em arquivos no diretório do agente alvo:
- `note.md`: Memória de trabalho do agente construtor (`commands/auto-memory-design.md:14-26`).
- `memory_design.md`: Artefato de handoff da fase de design (`commands/auto-memory-design.md:162`).
- `implemented.md`: Artefato de handoff da fase de implementação, contendo contratos de componentes (`commands/auto-memory-implement.md:100-151`).
- `worktraces/refine_state.json`: Único estado ativo durante o refino. Armazena `current_phase`, `step_status` (ready/critic_finished/improver_finished/completed), `runner_path`, `memory_paths` (imutável após Fase 0), `graduated_paths`, `trace_registry` e `phase_history` (`commands/auto-memory-refine.md:203-228`, validado em `scaffolds/check_refine_state.py:27-45`).
- O catálogo de técnicas vive em `reference/hub/technique_map.json` (`reference/hub/ask_ref/cli.py:21`).

## 7. Segurança

Não há mecanismos de segurança, sandboxing, controle de acesso ou criptografia no código do harness.
- O README menciona privacidade apenas citando o comportamento do sistema analisado claude-mem, onde tags `<private>` são removidas na camada de hook (`reference/claude-mem/details.md:107`).
- O script `check_refine_state.py` resolve caminhos simbólicos `@Auto_Memory/` para o diretório do harness (`scaffolds/check_refine_state.py:63-65`), o que poderia ser vetor de path traversal se o `refine_state.json` for manipulado por entidade maliciosa, embora o contexto seja um agente de codificação confiável.
- Como não há arquivo de licença, todo o código é "todos os direitos reservados".

## 8. Build, testes, CI

- Build: Apenas para a CLI `ask_ref`, usando Hatchling (`reference/hub/pyproject.toml:12-13`). Instalável via `pip install -e reference/hub/` (`README.md:65`).
- Testes: O diretório `tests/` possui apenas 1 arquivo na contagem global. O harness não testa a si mesmo com testes unitários automatizados; ele *instrui* o agente alvo a escrever testes funcionais reais sem mocks (`commands/auto-memory-implement.md:68-77`). A validação interna é feita pelo script `check_refine_state.py` invocado manualmente ou pelo agente durante o loop.
- CI: Nenhum arquivo de workflow (GitHub Actions, etc.) foi encontrado na evidência.

## 9. Pontos de atenção e riscos

- **Licença (Risco Crítico):** Ausência de arquivo de licença significa todos os direitos reservados. Para o zylos, é estritamente proibido copiar qualquer código Python ou estrutura JSON direta. Apenas as ideias arquiteturais e taxonomias podem ser inspiradas.
- **Volume Inflado:** 25935 arquivos em `use_cases/` são artefatos gerados. Clonar o repo inteiro sem limpar consome espaço desnecessário (`README.md:56-57`).
- **Dependência de LLM Real:** O protocolo proíbe mocks nos testes gerados (`commands/auto-memory-implement.md:76-77`). Isso torna o ciclo de refino caro e lento, dependendo de latência e custo de API externa.
- **Critic-Improver Assíncrono via Prompt:** O isolamento do Critic depende da disciplina do LLM em seguir o prompt ("You are the Improver, you NEVER run traces or score", `commands/auto-memory-refine.md:66`). Não há garantia mecânica de isolamento; é puramente instrucional.
- **Discrepância de Contagem:** A rodada esperava 29 técnicas; o código documenta 28 (`reference/README.md:35`).

## 10. Escopo da leitura

- **Lido:** `README.md`, todos os 4 arquivos em `commands/`, a CLI Python completa em `reference/hub/ask_ref/cli.py`, `reference/hub/pyproject.toml`, `reference/hub/technique_map.json` (trecho inicial mostrando a estrutura), `reference/README.md`, `reference/template/`, `reference/create_new_ref/SKILL.md`, e os arquivos `details.md` e `prompts/` dos 6 sistemas analisados (zep, MIRIX, ama-agent, claude-mem, open-viking, lightgrep), além do validador `scaffolds/check_refine_state.py`.
- **Fora do escopo:** Os 25935 arquivos em `use_cases/` (snapshots de memória de agentes terceiros), os 2998 arquivos `.parquet` e `.sha256` (dados brutos de benchmark/dataset), e o conteúdo integral dos outros 3428 arquivos `.py` que compõem os projetos originais dos 6 sistemas analisados (o Auto_Memory traz apenas a documentação extraída deles, não o código fonte original completo).

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

**O que o zylos já tem:**
O zylos possui infraestrutura de memória pesada e nativa em Rust. `crates/zylos-memory-system` fornece um grafo de contexto persistente com SQLite WAL e petgraph, isolamento em 4 escopos (Global, Team, Agent, Task) e busca por similaridade de embeddings. `crates/zylos-memory-sync` unifica sincronização cross-harness. `crates/zylos-learn` implementa o loop Aprender→Persistir→Aplicar com classificação de desfechos e witness anti-regressão. O gateway já instancia `MemoryStore::open` (`apps/zylos-gateway/src/main.rs:145`). O zylos também possui o loop adversarial determinístico em `crates/zylos-panel` e `crates/zylos-independent-verifier`, cobrindo a ideia do Critic-Improver de forma mecânica e segura em Rust, ao contrário da abordagem baseada em prompt do Auto_Memory. Buscas por deduplicação já usam hashing SHA (`crates/zylos-search-mcp/README.md:48`).

**O que construir (Ideias a portar para Rust, sem copiar código devido à ausência de licença):**

1.  **Contrato de Componentes de Memória (Trait `MemoryComponentContract`):**
    - *Como:* Criar uma trait em `crates/zylos-memory-system` que force implementações de memória a declararem `write_trigger` (System, AgentToolCall, UserManual), `eval_mode` (QA, HitRate), `requires_flush_window` e assinaturas tipadas de leitura/escrita.
    - *Por quê:* O Auto_Memory descobriu que forçar o agente a documentar contratos explícitos (`commands/auto-memory-implement.md:130-151`) permite que o Critic gere testes automaticamente. No zylos, isso permitiria que o `zylos-learn` ou o `zylos-panel` testassem módulos de memória de forma genérica e determinística.
2.  **Taxonomia de Técnicas de Memória (Enum/Registry de Padrões):**
    - *Como:* Portar as 6 categorias e os conceitos de peso/lógica do `technique_map.json` para um registry Rust em `crates/zylos-skills` ou num novo módulo de `zylos-memory-system`. Ex: enums para `ExtractionStrategy` (ReflexionLoop, ToolObservation, MultimodalBatch), `DedupStrategy` (BitemporalInvalidation, VectorLlmDedup), `RetrievalTier` (L0Abstract, L1Overview, L2Full).
    - *Por quê:* Serve exatamente como lista de conferência para o item 34.20. O zylos pode usar esses padrões para configurar dinamicamente como um agente específico extrai e recupera memória, em vez de hardcodar o comportamento.
3.  **Escalonamento por Caminho (Path Graduation) no Harness de Teste:**
    - *Como:* Integrar a lógica de "graduated_paths" (sobreviver a 2 escalonamentos com score ≥ 0.9) dentro do `crates/zylos-learn` ou no `test-ratchet` do `crates/zylos-cerebelo`.
    - *Por quê:* Evita regressões em memórias complexas. Se um caminho de memória (ex: gravação de skill -> recuperação) passa no ratchet, ele é graduado e travado.
4.  **Descarte por Janela de Retenção (Window Flush Hook):**
    - *Como:* Adicionar um hook no laço do `crates/zylos-agente` que detecte quando o buffer de contexto atinge N tokens ou K turnos e dispare um evento de flush para o `zylos-memory-system`, consolidando fatos antes do descarte.
    - *Por quê:* O conceito de `requires_flush_window` (`commands/auto-memory-implement.md:142`) é vital para agentes de sessão longa (34.19).

**Mapeamento para itens F34:**
- **34.20 (memória em três camadas):** A ideia de representação L0/L1/L2 do Open-Viking (`reference/open-viking/details.md:46`, `reference/hub/technique_map.json:425-449`) deve ser usada como especificação arquitetural para estender o `zylos-memory-system`. O zylos precisa suportar retornar resumos de ~100 tokens (L0) para ranqueamento rápido antes de carregar o conteúdo total (L2).
- **34.18 (laço de melhoria do harness):** O loop Critic-Improver mapeia diretamente para melhorar o `zylos-learn` e o `zylos-panel`.
- **34.19 (sessão longa):** O conceito de "Retention Window" e "Window Flush" (`commands/auto-memory-design.md:70-78`) dita como o `zylos-agente` deve descarregar contexto para o `zylos-memory-system` antes de estourar a janela.
- **34.2 (rastro→teste de regressão):** Os contratos de componentes (`implemented.md`) ditam como transformar rastros de ferramentas em testes de memória automatizados.

**Veredito final:**
SÓ IDEIA (para o item 34.20 e 34.18): adotar a taxonomia de 28 técnicas, os contratos de componentes e o modelo L0/L1/L2 como especificação de design para estender o `zylos-memory-system` e o `zylos-learn` em Rust, descartando totalmente o harness de prompts e o código Python devido à ausência de licença e à natureza instrucional (não mecânica) da ferramenta.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 52 |
| Corretas de primeira | 52 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
