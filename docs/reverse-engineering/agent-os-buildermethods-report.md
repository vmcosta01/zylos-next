# Relatório de engenharia reversa por leitura: buildermethods/agent-os
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | `buildermethods/agent-os` |
| Commit | `e892e61d322759165e7d9173e92c1010406c9f4d` (2026-10-07T00:18:58-04:00) |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Markdown (12), YAML (5), Shell (3), gitignore (1), sem extensão (1) |
| Arquivos versionados | 22 |

**Veredito de trivialidade:** Este repositório é trivial. Não contém um motor, runtime ou biblioteca executável. É um pacote de templates Markdown e scripts Bash de instalação para configurar comandos slash dentro do Claude Code. A prova está na contagem (22 arquivos) e na árvore completa listada na evidência: 5 comandos `.md`, 3 scripts `.sh`, 1 perfil de exemplo, 1 arquivo de configuração e metadados GitHub. O README diz que o projeto "descobre padrões e injeta os relevantes" (`README.md:11-12`); o código confirma isso apenas como instruções textuais para um LLM ler e seguir, não como lógica automatizada.

## 2. Propósito e público

O propósito é fornecer um conjunto de procedimentos operacionais padrão (SOPs) em Markdown para agentes de IA (especificamente o Claude Code) seguirem ao trabalhar em bases de código humanas. O público-alvo são desenvolvedores que usam ferramentas de codificação assistida por IA e desejam impor convenções de projeto consistentes. O README diz que funciona junto com "Claude Code, Cursor, Antigravity" (`README.md:7`), mas o código faz cópia direta dos comandos exclusivamente para a pasta `.claude/commands/agent-os/` (`scripts/project-install.sh:407`), amarrando a execução real ao ecossistema da Anthropic.

## 3. Arquitetura e stack

Não há arquitetura de software tradicional. A "stack" é composta por:
1. **Instruções LLM (Markdown):** Arquivos em `commands/agent-os/` que ditam o comportamento passo a passo do agente via prompts estruturados.
2. **Scripts de Instalação (Bash):** Arquivos em `scripts/` responsáveis por copiar os Markdowns para o projeto alvo e gerenciar perfis de herança.
3. **Configuração (YAML):** `config.yml` define a versão (`config.yml:1`), o perfil padrão (`config.yml:2`) e uma estrutura comentada para herança de perfis (`config.yml:6-10`).
4. **Perfis:** Diretórios em `profiles/` contendo standards pré-fabricados (apenas `profiles/default/global/tech-stack.md` está na evidência).

A interação depende inteiramente da ferramenta `AskUserQuestion` do ambiente hospedeiro (exigida explicitamente em `commands/agent-os/discover-standards.md:7`, `commands/agent-os/shape-spec.md:7`, `commands/agent-os/plan-product.md:7`).

## 4. Funcionalidades principais

*   **Descoberta de Standards (`discover-standards`):** O código instrui o LLM a analisar pastas, identificar de 3 a 5 áreas (`commands/agent-os/discover-standards.md:19-23`), perguntar ao usuário qual focar, ler de 5 a 10 arquivos representativos (`commands/agent-os/discover-standards.md:43`), buscar padrões incomuns ou tribais (`commands/agent-os/discover-standards.md:44-48`), questionar o "porquê" (`commands/agent-os/discover-standards.md:74`), rascunhar o standard e salvar em `agent-os/standards/[pasta]/` (`commands/agent-os/discover-standards.md:120`).
*   **Injeção de Standards (`inject-standards`):** Lê o índice YAML (`commands/agent-os/inject-standards.md:21`), analisa o contexto da conversa para determinar se é "Conversa", "Criação de Skill" ou "Planejamento" (`commands/agent-os/inject-standards.md:21`), sugere standards relevantes e formata a saída (lendo o conteúdo completo ou apenas referências `@`) dependendo do cenário (`commands/agent-os/inject-standards.md:98-226`).
*   **Moldagem de Especificação (`shape-spec`):** Exige modo plano (`commands/agent-os/shape-spec.md:13-23`). Coleta escopo, visuais e implementações de referência. Lê o contexto do produto em `agent-os/product/` (`commands/agent-os/shape-spec.md:77-79`). Gera uma estrutura de tarefas onde a Tarefa 1 é sempre salvar a documentação da spec em `agent-os/specs/YYYY-MM-DD-HHMM-{slug}/` contendo `plan.md`, `shape.md`, `standards.md`, `references.md` e `visuals/` (`commands/agent-os/shape-spec.md:136-144`).
*   **Indexação (`index-standards`):** Varre `agent-os/standards/` buscando arquivos `.md` (`commands/agent-os/index-standards.md:13`), compara com o `index.yml` existente, pede descrições para novos arquivos via `AskUserQuestion` (`commands/agent-os/index-standards.md:42-51`) e gera o YAML final ordenado alfabeticamente (`commands/agent-os/index-standards.md:42`).
*   **Planejamento de Produto (`plan-product`):** Cria `mission.md`, `roadmap.md` e `tech-stack.md` dentro de `agent-os/product/` através de perguntas interativas sobre o problema, usuários e tecnologias (`commands/agent-os/plan-product.md:129-183`).
*   **Instalação de Projeto (`project-install.sh`):** Script Bash que valida diretórios, resolve cadeias de herança de perfis (`scripts/project-install.sh:128`), copia standards aplicando sobreposição baseada na ordem de herança (`scripts/project-install.sh:283`), gera o `index.yml` usando `awk` para preservar descrições antigas (`scripts/project-install.sh:310-320`) e instala comandos copiando `.md` para `.claude/commands/agent-os/` (`scripts/project-install.sh:384-411`).
*   **Sincronização para Perfil (`sync-to-profile.sh`):** Permite exportar standards criados num projeto de volta para um perfil base, com seleção interativa de arquivos via terminal (`scripts/sync-to-profile.sh:265-330`) e detecção de conflitos com opção de backup (`scripts/sync-to-profile.sh:352-425`).
*   **Resolução de Herança (`common-functions.sh`):** Implementa `get_profile_inheritance_chain` usando `awk` para ler `inherits_from` (`scripts/common-functions.sh:101-112`) e detecta dependências circulares retornando `CIRCULAR:` (`scripts/common-functions.sh:149`).

## 5. Modelo de extensão / integrações / APIs expostas

Não há APIs programáticas. A extensão ocorre via sistema de **Perfis** definido em `config.yml`. Perfis podem herdar uns dos outros (`config.yml:7-10`). Novos perfis são criados adicionando pastas em `profiles/` e sincronizando standards via `sync-to-profile.sh`. A integração externa é acoplada estritamente à interface de comandos slash do Claude Code (`.claude/commands/`). A menção a `.claude/skills/` (`commands/agent-os/inject-standards.md:36`, `commands/agent-os/inject-standards.md:232`) indica compatibilidade com o sistema de skills da mesma plataforma.

## 6. Estado, persistência, memória

Todo o estado é persistido no sistema de arquivos do projeto alvo dentro da pasta `agent-os/`:
*   `agent-os/standards/**/*.md`: Os standards descobertos.
*   `agent-os/standards/index.yml`: O índice de busca rápida.
*   `agent-os/product/*.md`: Contexto de missão, roadmap e stack.
*   `agent-os/specs/{timestamp-slug}/*`: Histórico de especificações moldadas.
Não há banco de dados, armazenamento em memória ou sincronização remota. A "memória" do agente é estritamente o contexto da janela de tokens alimentado pela injeção desses arquivos Markdown.

## 7. Segurança

Inexistente no nível de código. Os scripts Bash (`scripts/*.sh`) executam operações de sistema de arquivos (`cp`, `mkdir`, `find`, `rm`) sem sanitização avançada de caminhos além das validações básicas de existência de diretório (`scripts/project-install.sh:86-106`). Como as instruções dependem de um LLM interpretando Markdown, o sistema é inerentemente vulnerável a injeção de prompt se um standard ou nome de arquivo contiver instruções maliciosas disfarçadas. Não há isolamento, sandboxing ou controle de permissões.

## 8. Build, testes, CI

Não há processo de build, suite de testes unitários ou de integração para a lógica dos prompts. A evidência mostra workflows do GitHub Actions (`.github/workflows/pr-decline.yml`, `.github/workflows/stale.yml`), mas seu conteúdo não foi fornecido para análise. A validação de sintaxe é inexistente; a correção depende da capacidade do LLM de interpretar o Markdown e do script Bash rodar sem erros de shell (`set -e` em `scripts/project-install.sh:8`).

## 9. Pontos de atenção e riscos

*   **Licença:** MIT (`LICENSE:1`), permitindo uso, cópia, modificação e distribuição. Risco legal baixo para adoção de ideias ou código.
*   **Acoplamento de Plataforma:** O sistema é inútil fora do Claude Code devido à dependência de `AskUserQuestion` e da pasta `.claude/commands/`.
*   **Fragilidade de Parsing:** O parsing de YAML em `scripts/common-functions.sh:76` usa `grep` e `sed`, sendo extremamente frágil para qualquer desvio de formatação.
*   **Custo de Tokens:** O próprio documento alerta que standards devem ser concisos porque "cada palavra custa tokens" (`commands/agent-os/discover-standards.md:168`), mas o fluxo de injeção pode facilmente estourar janelas de contexto se muitos standards forem selecionados.
*   **Ausência de Automação Real:** O que o README vende como "Deploy Standards" e "Discover Standards" é, na prática, um manual de instruções para um humano/LLM seguir interativamente, não um motor autônomo.

## 10. Escopo da leitura

*   **Lido:** Todos os 22 arquivos listados pelo `git ls-files` foram cobertos na evidência, incluindo os 5 comandos Markdown, os 3 scripts Bash, o `config.yml`, o `README.md`, o `LICENSE` e o arquivo de perfil padrão.
*   **De fora:** O conteúdo exato dos arquivos `.github/` (exceto seus nomes) e do `CHANGELOG.md` não constam na evidência detalhada e não foram analisados. Nenhuma execução de script ocorreu.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

**O que a rodada esperava:** Descobrir padrões do código e injetar os relevantes conforme a tarefa; proposto junto do pacote de método 34.9.
**O que o código confirma:** O repositório implementa exatamente esse fluxo conceitual, mas de forma puramente textual/interativa via LLM, sem automação mecânica de extração de padrões.

**O que o zylos já tem na área:**
*   **Extração de Padrões/Métodos:** `crates/zylos-learn` ("Loop Aprender→Persistir→Aplicar com classificação de desfechos, recorrência mecânica e witness anti-regressão") cobre a descoberta automatizada de padrões de forma muito superior à leitura manual de 5-10 arquivos proposta pelo agent-os.
*   **Injeção de Contexto/Skills:** `crates/zylos-skills` ("SKILLS_REGISTRY soberano... index.json discovery <100ms, JSON Schema compilado") e `crates/zylos-router` ("Roteamento aterrado com coleira") já resolvem o problema de injetar regras e contextos relevantes para o agente de forma determinística e rápida.
*   **Especificação/Planejamento:** `crates/zylos-fluxos` ("Fluxos do editor visual... Um Fluxo é um grafo de blocos... validado e vira o DAG") substitui o conceito de `shape-spec` baseado em Markdown por grafos executáveis reais.
*   **Memória/Persistência:** `crates/zylos-memory-system` ("Persistent context graph with SQLite WAL backend") supera amplamente o armazenamento em arquivos `.md` soltos.

**O que construir (Ideia para 34.9):**
Não portar os scripts Bash nem os prompts Markdown. A ideia a ser extraída para o item 34.9 (pacote de método) é o **conceito de herança de perfis de standards** (`config.yml:6-10` e `scripts/common-functions.sh:107`). No zylos, pacotes de método poderiam suportar herança declarativa (ex: um método "API REST" herda automaticamente as regras do método "Projeto Base"). Isso deve ser implementado em Rust adicionando um campo de `inherits_from: Vec<String>` no schema TOML/YAML dos métodos dentro de `crates/zylos-skills` ou `crates/zylos-templates`, resolvido topologicamente antes da injeção no contexto do agente.

**Veredito Final:**
SÓ IDEIA (para 34.9), O repositório é trivial (apenas prompts e scripts Bash acoplados ao Claude Code), não possui motor de extração real, e o zylos já cobre toda a mecânica subjacente (aprendizado, injeção de skills, roteamento e fluxos) de forma nativa e superior em Rust; aproveita-se apenas o conceito de herança de perfis para enriquecer o pacote de método.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 43 |
| Corretas de primeira | 42 |
| Caminho completado (sufixo único no clone) | 1 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
