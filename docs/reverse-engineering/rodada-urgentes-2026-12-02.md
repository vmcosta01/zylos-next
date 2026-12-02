# Rodada de repositórios urgentes e novos concorrentes (02/12/2026)

Pedido do Victor em 02/12/2026, depois ampliado: 16 repositórios "urgentes", 1 skill, 10 artigos e páginas sobre harness e 49 concorrentes. Este documento diz, para cada um, o que é, o que o zylos já tem, o que vale adotar e em que item do plano isso entra. **Nada aqui vira tarefa sem o ok do Victor.** Os itens novos estão numerados como **F34 (proposta)**; a outra rodada de concorrentes em andamento usa F35, para não colidir.

## Resumo em uma página

- **Os três mais valiosos são jcode, rust-anything e Tracely.** jcode é um agente de código em Rust (MIT, ~2.400 arquivos `.rs`) com ideias prontas para portar: classificador de risco de comando por raio de explosão, coordenação de vários agentes no mesmo repositório e sessões que gastam ~3 MB cada. rust-anything (MIT/Apache, Rust) é exatamente o "portão diferencial" que falta ao assimilador da F33. Tracely transforma rastro de produção com falha em teste de regressão que roda no CI sem gastar modelo.
- **Os três "pstack" são o mesmo conteúdo.** A origem é `cursor/plugins/pstack` (Lauren Tan). `backnotprop/pstack` é o espelho sincronizado e mais completo (56 skills), `ahmedbenaw/pstack` é um porte para o Claude Code com um servidor MCP em TypeScript, `PickleBoxer/pstack` é um fork com menos skills. Adotar uma vez, a partir do `backnotprop`, como pacote de skills (Markdown, não é código de sistema).
- **WinRust, rustyfile e rustyfiles estão fora do escopo do zylos.** São um substituto do shell do Windows e dois gerenciadores de arquivos. Deles só sai uma ideia pequena cada (P2).
- **Concorrentes:** claude-octopus e RunMaestro/Maestro são orquestradores de agentes de CLI (vários provedores, worktrees, conselho, automação por evento). Octop (Tencent) é um assistente auto-hospedado multiusuário em Python, parecido com o zylos em escopo, mas sem nada que o zylos não tenha ou não tenha planejado, exceto canais chineses. O Maestro da mobile-dev-inc já tem relatório (`maestro-report.md`, PR #94) e linha própria na tabela 25.1; não foi refeito.
- **Lista ampliada:** os artigos convergem numa ideia só: o harness deve melhorar a si mesmo **um módulo por vez, com portão de regressão e teto de tokens** (34.18), e sessões longas precisam de lista de funcionalidades em JSON e protocolo de início e fim (34.19, do artigo da Anthropic). Dos 45 concorrentes novos, os que trazem algo são os sandboxes persistentes em Rust (boxlite, sandstorm), o navegador por refs da árvore de acessibilidade (agent-browser, em Rust) e o índice de ferramentas por nome (mcptoon). browser-use, ecc, agency-agents e paperclip já tinham relatório; CRMs e projetos de pesquisa de memória ficam de fora. firecrawl e Agent-MCP são AGPL.
- **Proposta:** 25 itens F34: 5 P0 (34.1, 34.2, 34.3, 34.18, 34.19), 15 P1 e 5 P2. Quase todos se encaixam em fases que já existem (F5, F21, F22, F25, F31, F32, F33), o que evita abrir uma fase grande nova.

## Método e limites

- Clones rasos (`git clone --depth 1`) dos 19 repositórios em 02/12/2026, leitura do README, da árvore de arquivos, das licenças e de trechos de código escolhidos. Nenhum código dos repositórios foi executado.
- A regra do projeto pede delegar leitura em massa a agentes GhostCLI. Desta vez não deu: a chave só funciona a partir do PC do Victor, e o workflow `delegar` no runner `zylos-noturno` ainda não existe no `master` (só há `noturno.yml`). A leitura foi feita direto, de forma enxuta, só no nível de README, árvore e trechos; os artigos foram lidos pelo resumo (abstract) quando o texto completo não abriu. Daqui em diante, toda verificação mais funda vai para o GhostCLI no PC do Victor, como ele pediu. Se o Victor quiser a verificação linha a linha no padrão "espectro" (relatório por repositório em `docs/reverse-engineering/<repo>-report.md`), dá para rodar depois no PC para os três P0.
- "O README diz" marca afirmação que não conferi no código. Onde li o código, está dito.
- Licenças: tudo é MIT ou Apache-2.0, exceto **RunMaestro/Maestro (AGPL-3.0)**. Do Maestro só tiramos ideias, nunca código.
- Regra Rust: nenhum item propõe código de sistema em TS, Python ou JS. Skills em Markdown e o uso de ferramentas de terceiros como ferramentas externas não violam a regra.

## 1. Repositórios urgentes

### 1.1 1jehuang/jcode (MIT, Rust, ativo em 01/12/2026)

**O que é:** agente de código para terminal, servidor + TUI, ~110 crates. O README diz: 71 MB na primeira sessão e ~3,3 MB por sessão adicional (Claude Code: ~169 MB por sessão), 19 ms até o primeiro caractere aparecer. Tem swarm no mesmo repositório, modo autodesenvolvimento (edita, compila, testa e recarrega o próprio binário sem perder as sessões), code mode, compactação, hibernação de sessão, interrupção suave, "doctor" de provedores, roteamento por limite de uso, OAuth do Claude e do Codex.

**O que li no código:** `crates/jcode-command-risk/src/lib.rs`. É um classificador determinístico de comandos de shell em 4 níveis (`Safe`, `Low`, `Confirm`, `Catastrophic`) que classifica pelo **raio de explosão** e não pelo nome do comando (pega `find -delete`, `shred`, `truncate`, `dd`, `>arquivo`). Prioriza recall: na dúvida, escala. O nível catastrófico (home, raiz, credenciais) é uma negação absoluta por caminho, que não depende de entender o comando e que nenhuma justificativa do modelo destrava. Nasceu de um incidente real (issue #604, usuário perdeu a pasta home).

**O que o zylos já tem:** aprovação canônica (`zylos-approval`, ADR-014), aprovação por risco no `zylos-docker`, revisor automático planejado (32.2), sandbox nativo planejado (32.5), `zylos-swarm-orchestrator` e `zylos-empresa/enxame.rs`, code mode (F30), roteador com reserva (25.1k). Não tem hibernação de sessão nem medição de RAM por sessão.

**Adotar:** o classificador como **estágio 1 do 32.2** (34.1), a coordenação entre agentes no mesmo repositório (34.3), a meta de RAM por sessão com hibernação (34.13) e, com decisão do Victor, o autodesenvolvimento como parte da F33 (34.14). Como é MIT e Rust, dá para portar trechos com atribuição.

### 1.2 erkamyaman/rust-anything (MIT ou Apache-2.0, Rust, ativo em 02/12/2026)

**O que é:** ferramenta para migrar código para Rust e provar que o comportamento é o mesmo. `record` roda o original com entradas geradas e dadas e grava o que cada chamada retorna, lança e imprime; `diff` reexecuta tudo contra o porte; `fuzz` gera entradas novas; `gate` é a definição de pronto. Grava também efeitos colaterais (HTTP e SMTP por dublês locais, banco) para que um porte que "esquece de mandar o webhook" falhe. Tem `selftest` (planta portes errados e confere que o portão recusa), `rules --add` (correções que todo porte futuro respeita), `drift` (o original mudou?), `audit.jsonl`, servidor MCP e GitHub Action. O README diz que está verificado em TS/JS, Python, Go, Ruby, Java, C, C# e PHP, e testado em Kotlin, PowerShell e Swift.

**O que o zylos já tem:** a trilha B da F33 (assimilador que porta skills, MCP e plugins para Rust como plugin wasm32-wasip2 com testes diferenciais) está desenhada mas não implementada.

**Adotar:** é a peça que a trilha B precisa (34.4). Recomendo primeiro usar o próprio `rust-anything` como ferramenta externa do assimilador (é um binário Rust, `cargo install rust-anything`), e só depois trazer para dentro os conceitos que faltarem: gravação de efeitos, selftest com portes errados plantados, regras persistentes e drift.

### 1.3 pstack: PickleBoxer, ahmedbenaw e backnotprop (MIT, Markdown)

**O que é:** um pacote de skills de engenharia rigorosa da Lauren Tan (time do React Compiler, Cursor). O centro é o `poteto-mode` com 23 playbooks: investigação, bug com reprodução e evidência em tempo de execução, perf contra linha de base, hillclimb (uma métrica, hipóteses, um commit por ganho aceito), forense de runtime e de trace, babysit de PR até ficar pronto, shipping, execução autônoma, orquestração de vários dias, pausar com segurança, retomar trabalho de outro agente, limpeza de worktrees. Além disso: 24 skills de princípios, `arena` (N candidatos à mesma tarefa, escolhe uma base e enxerta as melhores partes dos perdedores), `swarm`, `interrogate` (adversários tentam quebrar a mudança e só sobrevive achado provado por execução), `blast-radius`, `show-me-your-work` (log TSV de decisões com evidência), skills para criar skills de verificação, inclusive formal.

**Diferenças entre os três:** `backnotprop` é espelho sincronizado e o mais completo (56 skills, reescritas para qualquer harness, instalável com `npx skills add`). `ahmedbenaw` é porte para o Claude Code com um servidor MCP em TypeScript (Cloudflare Worker) e regras hookify. `PickleBoxer` é um fork com menos skills.

**O que o zylos já tem:** `zylos-skills`, catálogo, minerador de skills (25.1e), perfil programador, juiz independente (`zylos-independent-verifier`), `zylos-proof`, `zylos-evidence-ledger`.

**Adotar:** importar o conteúdo do `backnotprop` como pacote de skills do perfil programador e do coordenador da F31 (34.9), passando pelo controle de integridade do 32.9. Três ideias viram mecanismo e não só texto: `arena` (vários candidatos com enxerto), `interrogate` (achado só vale com execução que prova) e o log de decisões TSV, que conversa com o `zylos-evidence-ledger`.

### 1.4 jwuthri-cloud/Tracely-ai (MIT, Python + TS)

**O que é:** "CI/CD nativo de rastro" para agentes. Recebe rastros por OTLP, promove `agent.id`, `conversation.id`, `turn` e `step` a colunas indexadas, avalia cada execução ao chegar (juiz por conversa, execução ou span, mais checagens estruturais sem modelo), agrupa falhas em issues ("31 execuções quebradas viram uma issue com contagem") e sugere o avaliador que teria pegado. Com um clique, transforma o rastro com falha em **caso hermético**: entrada gravada, saídas de ferramenta e de LLM como fixtures, e contrato *fail-to-pass* (o caso tem de falhar no código velho e passar na correção, senão não é aceito). `tracely gate` roda a suíte no CI contra as fixtures, sem chave e sem gasto de modelo, bloqueia o PR e avisa por Slack, e-mail ou webhook.

**O que o zylos já tem:** spans e OTLP, `/custos`, datasets e 6 critérios (F5), minerador de falhas (25.1e), portão de avaliação planejado na F33. Não tem replay hermético com respostas de LLM gravadas, nem agrupamento de falhas em issues, nem portão de PR.

**Adotar:** o laço inteiro em Rust (34.2). É o item que mais aumenta a confiança em todo o resto, porque cada bug real vira um teste que custa zero para rodar.

### 1.5 tracer-cloud/opensre (Apache-2.0, Python)

**O que é:** agente para CI vermelho e incidentes. Quando um run falha, busca logs, commits e deploys recentes, mascara identificadores sensíveis antes de chamar o LLM, testa hipóteses num laço com ferramentas, **separa falha causada pelo CI de falha causada pelo código**, responde com evidência e empurra a correção para o branch do PR. Mede taxa de falha, horas perdidas e quanto tempo o `main` fica vermelho. Tem modo headless (`opensre ask`) e mais de 60 integrações.

**O que o zylos já tem:** `zylos-soar` (F21, playbooks YAML, triagem, incidentes), `zylos-triage`, `zylos-sentinel`, mascaramento no `zylos-egress` e no `zylos-agent-shield`, agentes de código como ferramenta (F27B).

**Adotar:** um playbook "CI vermelho" no SOAR com o separador CI × código e as métricas de confiabilidade do CI (34.5). O zylos-next sofre exatamente desse problema (fila do Actions, testes de Windows instáveis), então dá para provar no próprio repositório.

### 1.6 anthropics/claude-code-action (MIT, TypeScript)

**O que é:** GitHub Action que responde a menções em PR e issue, revisa, implementa, mantém um comentário com checklist de progresso que se atualiza, e devolve JSON validado como saída da Action.

**O que o zylos já tem:** nada equivalente como Action. Tem o gateway, aprovações e a ferramenta de repositório.

**Adotar:** um "modo GitHub" para o zylos, junto do 34.5: o mesmo binário Rust (`zylos-cli`) chamado por uma Action composta (YAML, sem TS), responde a `@zylos` em PR e issue, mantém o comentário de progresso e devolve saída estruturada. Também dá para usar a própria `claude-code-action` no repositório zylos-next para revisão de PR, por ser ferramenta de terceiros e não código do sistema, mas isso gasta tokens Anthropic e vai contra a regra de economia; não recomendo agora.

### 1.7 HKUDS/RAG-Anything (MIT, Python)

**O que é:** RAG multimodal sobre LightRAG. Decompõe documentos (MinerU) em texto, imagens, tabelas e equações, processa cada tipo com analisador próprio, monta grafo de conhecimento com relações entre modalidades e consulta com VLM quando a resposta depende de imagem.

**O que o zylos já tem:** `zylos-rag` (e5-large + reranker jina, 88% top-5 no F22), `formatos.rs`, `zylos-vlm-ocr`, `zylos-analytics/pdf.rs`. Tabela, equação e figura ainda não são cidadãs de primeira classe na indexação.

**Adotar:** indexação multimodal no F22 (34.7): cada figura ganha legenda por VLM e vira trecho ligado à seção, tabelas viram trechos estruturados, e a resposta cita a figura. Sem MinerU (Python); a extração fica em Rust com o que o zylos já tem e o VLM faz o resto.

### 1.8 HKUDS/CLI-Anything (Apache-2.0, Python)

**O que é:** gera uma CLI "para agentes" para qualquer software (GIMP, Blender, LibreOffice, QGIS, n8n...) num pipeline de 7 fases (analisar, desenhar, implementar, testar, documentar, publicar), com saída JSON, estado de projeto com desfazer e refazer, e um `SKILL.md` gerado automaticamente das definições da CLI. Mantém um catálogo (CLI-Hub).

**O que o zylos já tem:** `zylos-skills`, ferramentas de computador e programador, conectores declarativos (`zylos-integrations`), assimilador da F33.

**Adotar:** a ideia de **skill gerada a partir do `--help`** de qualquer CLI instalada, com verificação por execução, como lote do assimilador (34.8). Os harnesses do CLI-Anything em si são Python e não entram no sistema; o agente pode chamá-los como ferramenta externa se o usuário instalar.

### 1.9 goodnight000/api-anything (MIT, TypeScript)

**O que é:** "API para sites que não têm API". Aprende uma leitura carregando a página com duas entradas de exemplo: o que muda vira parâmetro, o resto é guardado byte a byte, cookies viram referências, sem LLM. Na chamada, tenta HTTP puro (nível 1), depois fetch de dentro de uma página e, por último, o navegador. Quando o site muda, tenta reparar e só salva a operação reparada depois de um replay bem-sucedido. O README diz: 114 sites e 323 operações.

**O que o zylos já tem:** `zylos-rastreador` com login e ações (25.1a), `zylos-browser`, ferramenta HTTP e OpenAPI (28B).

**Adotar:** "operações aprendidas" no rastreador (34.6), com a escada de níveis e o reparo verificado. É a maneira mais barata de o agente ler sites repetidamente sem pagar navegador nem tokens a cada vez.

### 1.10 caldoai/skills (MIT, Markdown)

**O que é:** duas skills. `untangle-codebase` (refatorar um repositório inteiro para agentes, perguntando sempre "essas peças mudam juntas?", com três tipos de erro: ligações escondidas, ligações desnecessárias e peças que sobram sem motivo próprio para mudar) e `prune-tests` (apagar testes que não guardam comportamento: os que testam o passado, os que não podem falhar e os que testam a implementação).

**Adotar:** junto do pacote 34.9. `prune-tests` é útil no próprio zylos-next, que tem muitos testes gerados em fases antigas.

### 1.11 Lemxy/WinRust (MIT/Apache, Rust)

**O que é:** substitui partes do shell do Windows (barra de tarefas, Explorer, gerenciador de tarefas, busca, configurações) e faz debloat. Tudo reversível, com os valores originais salvos.

**Para o zylos:** fora do escopo. Uma ideia pequena: busca de arquivos em todas as unidades NTFS lendo a MFT, muito mais rápida que varrer pastas, como ferramenta `arquivos.buscar` do desktop no Windows (34.16, P2).

### 1.12 zaakirio/rustyfile (MIT, Rust/axum + React)

**O que é:** navegador de arquivos auto-hospedado, binário único, ~15 MB de RAM. Upload retomável por TUS 1.0, streaming HLS, miniaturas, busca indexada em SQLite, JWT + Argon2id.

**Para o zylos:** só o **upload retomável (TUS)** para anexos grandes no gateway e no celular (34.17, P2). O resto o zylos já tem ou não precisa.

### 1.13 gelenmedya/rustyfiles (MIT, Rust)

**O que é:** gerenciador de arquivos para Windows e macOS que nunca trava a interface (listagem, ícones e cópia fora da thread da janela), com motor de cópia próprio e um **teste de velocidade embutido** nas configurações, para o usuário reproduzir os números do README no próprio PC.

**Para o zylos:** a ideia do benchmark embutido no app (Preferências > Medir) vale para o desktop F19 e para provar as metas de RAM e latência do 34.13. Entra dentro do 34.13, sem item próprio.

### 1.14 OrchestratorInc/agent-orchestrator (Apache-2.0, Go + TS)

**O que é:** desktop para uma frota de agentes de código. O agente principal do projeto planeja, abre um trabalhador por pedaço, cada um no seu worktree, e só volta quando precisa da pessoa. As sessões se organizam sozinhas em **raias** pelo estado do agente, do PR, do CI e da revisão, com o que precisa da pessoa no topo. CI falho, comentário de revisão e conflito de merge **voltam para o trabalhador dono do branch** até o PR ser aprovado. Um agente revisor lê cada PR antes da pessoa. Cada trabalhador tem um navegador para testar o próprio app.

**O que o zylos já tem:** F31 (coordenador), 32.10 (painel com worktree), revisor independente.

**Adotar:** as raias por estado e o retorno automático de falhas ao dono do branch entram no 34.5 e no 34.3; não precisa de item próprio.

### 1.15 mattpocock/skills, skill grill-me (MIT, Markdown)

**O que é:** `grill-me` chama a skill `grilling`: uma entrevista implacável para afiar um plano. O agente monta uma **árvore de decisões**, pergunta em rodadas só a "fronteira" (as decisões cujos pré-requisitos já estão resolvidos), numera as perguntas, dá a resposta recomendada em cada uma, redige de modo que "sim" aceite a recomendação, e descobre sozinho os fatos do ambiente em vez de perguntar.

**Adotar:** como modo "afiar o plano" do coordenador da F31 e do assistente de projeto, junto do 34.22.

### 1.16 Artigos e páginas sobre harness

| Fonte | O que mostra | O que adotar |
|---|---|---|
| **Shah e Kathrotia (Google), "Harnesses That Improve Themselves", arXiv 2611.22299, nov/2026** | Harness em 4 partes editáveis (contexto, controle, interface de ação, verificação). Reescrever o harness inteiro dá 42,5% no SWE-bench Lite a 451,6 mil tokens por tarefa; evoluir **um módulo por vez com portão e teto de tokens** dá 40,0% a 46,7 mil tokens, sem saídas "pronto" não verificadas. Reflexão que só acrescenta regras ao prompt piora (2,5%). | Verificador antes de parar **em código** (não deixa dizer "pronto" sem diff e teste rodado); contador que quebra laço de comando que falha repetido; evolução de um módulo por vez com teto de tokens; dados de avaliação fora da área gravável do agente (34.18) |
| **Zhou, "Hierarchical Self-Improvement", arXiv 2608.08466, ago/2026** | Um harness por família de tarefa, trocado num ponto fixo; evoluidor e meta-evoluidor sobre o mesmo modelo congelado. Ganhos de +15 a +39 pontos no BALROG; nenhum ganho onde o modelo base não alcança. | Harness por família de tarefa; não gastar evolução em tarefa onde o modelo base acerta perto de zero (34.18) |
| **Lilian Weng, "Harness Engineering for Self-Improvement", jul/2026** | Panorama: ACE, ADAS, AFlow, Meta-Harness, DGM (SWE-bench Verified de 20% para 50%), STOP (piora com modelo fraco). | Cada edição do harness é uma afirmação falsificável (falha alvo, correção prevista, regressões em risco) conferida na rodada seguinte; arquivo de variantes; permissão fora do laço (34.18) |
| **Zhang et al., "Self-Harness", arXiv 2606.09498** | Mineração de fraquezas nos rastros → proposta mínima → validação por regressão. Melhorou as 9 combinações de modelo e benchmark, ganho relativo de até 132%. | Aceitar edição só com zero regressão no conjunto conhecido e no separado; instrução de harness por modelo (34.18) |
| **Lee et al. (inclui Matei Zaharia), "Recursive Harness Self-Improvement", arXiv 2607.15524** | Comparação par a par contra o próprio histórico; agente com pouco raciocínio passa o de raciocínio máximo, custo até 60% menor; o ganho vem do fluxo de contexto entre agentes. | Melhorar o contexto passado aos subagentes antes de aumentar o esforço de raciocínio (34.18, 25.2) |
| **Xia et al. (Google), "RRSI", arXiv 2609.24972** | Evolução recursiva sobreajusta; com teto de edições que decresce, crítico contra regras específicas de benchmark e podador de edições caras ou inúteis: +4,3 pontos fora da distribuição e 30% menos tokens. | Teto decrescente de edições por candidato, crítico e podador no portão da F33 (34.18) |
| **Anthropic, "Effective harnesses for long-running agents" (Justin Young, nov/2025)** | Agente inicializador cria `init.sh`, arquivo de progresso e commit inicial; lista de funcionalidades em **JSON** com todas começando como `"passes": false` (o modelo estraga menos JSON que Markdown); cada sessão faz uma funcionalidade, testa de ponta a ponta no navegador, termina com commit e nota de progresso; cada sessão começa lendo progresso e `git log` e rodando um teste básico. | Protocolo de sessão longa (34.19) |
| **Tang et al., "WikiSkill", arXiv 2608.27454** | Três camadas separadas: experiência bruta, wiki consolidada e skills executáveis. Modelo pequeno com skills passa modelo grande sem elas; skills evoluídas por outro modelo podem ser melhores. | Memória em três camadas na F33 (34.20) |
| **Bao et al., "Naive RAG Is Stronger Than We Thought", arXiv 2610.30755** | RAG simples com reranker sobre o histórico bruto fica em 1º em 6 de 7 cenários (LoCoMo, LongMemEval...), à frente de sistemas de memória "agêntica". | Manter o histórico bruto recuperável como linha de base antes de qualquer memória transformada; medir cobertura de evidência separada de uso (34.20) |
| **Stanford CS 329Z, "Engineering AI Agents" (outono/2026)** | Curso: engenharia de contexto, RAG, MCP, padrões (ReAct, Reflexion, CodeAct), memória, multiagente, GEPA/GRPO/DGM, avaliação (pass@k × pass^k), LLM como juiz, segurança, agentes de código. | Usar o programa como checklist de cobertura; adotar **pass^k** (acertar k de k vezes) nas avaliações do F5, que hoje medem uma execução (34.18) |

## 2. Concorrentes

| Concorrente | O que ele vende | Onde o zylos está | O que falta para superar | Item |
|---|---|---|---|---|
| **nyldn/claude-octopus** (MIT, plugin do Claude Code em shell e Markdown) | Conselho com até 12 provedores externos (Codex, Copilot, Ollama, OpenRouter, Grok...), quórum de 75% antes de seguir, fases Discover → Define → Develop → Deliver com portões, 31 personas, "Dark Factory" (especificação entra, software sai), motor de reação a eventos de PR (CI falhou → coleta logs, 3 tentativas, escala em 30 min) | Personas, votação e debate na Empresa, coordenador da F31, roteador com vários provedores | Conselho com assentos de **provedores diferentes** (incluindo os modelos GhostCLI) e verificação prévia de quem está pronto; motor de reação a PR | 34.11, 34.5 |
| **TencentCloud/Octop** (MIT, Python + React) | Assistente auto-hospedado multiusuário para casa e times pequenos; canais chineses (Feishu, DingTalk, QQ, WeChat, WeCom) e Telegram/Discord/Slack/WhatsApp; biblioteca e mercado de "experts"; colaboração entre instâncias; personas MBTI; AgentTeams; isolamento por JWT, aprovação de ferramenta, mascaramento de dados pessoais; workspace em disco, Docker, Postgres ou S3; ACP nos dois sentidos; terminal e navegador assistidos; desktop remoto; app desktop | Quase tudo existe ou está planejado: tenants (F16), canais (25.1k), ACP (F27C), aprovação, egress, navegador, `zylos-computer-view`, desktop (F19), A2A para falar com outra instância | Canais chineses (baixa prioridade para o Victor); compartilhar bots entre duas instâncias zylos pelo A2A com o histórico ficando do lado de quem responde | 34.15 (P2) |
| **mobile-dev-inc/maestro** (Apache-2.0, Kotlin) | Testes de app mobile em YAML | Já analisado em 27/11 (`maestro-report.md`, PR #94) e na tabela 25.1 | Sem mudança | — |
| **RunMaestro/Maestro** (**AGPL-3.0**, Electron + TS) | Desktop para orquestrar agentes de CLI em paralelo: worktrees, Auto Run de checklists em Markdown (cada tarefa numa sessão nova), chat em grupo com moderador, `@agente` para consultar outro agente no meio da conversa, controle pelo celular por QR, CLI headless, fila de mensagens enquanto o agente está ocupado, **resiliência a 529 e cota esgotada** (reenvia o mesmo prompt lendo a hora de reset do erro, um cartão de status só, failover para endpoint reserva, lotes retomam sozinhos), descoberta e importação de sessões antigas do Claude Code e do Codex, painel de uso, grafo dos documentos, **Cue** (automação por evento: `file.changed`, `github.*`, tempo, webhook, `agent.completed`) | Desktop F19, F31, pareamento por QR (F29), painel com worktree (32.10), terminais vivos (32.13), cron e webhook nos fluxos | Resiliência de turno, gatilhos por evento num arquivo do projeto, fila de mensagens, importar sessões de outros agentes, `@bot` no chat | 34.10, 34.12, 34.15 |

### 2.1 Concorrentes adicionados na lista ampliada

Já têm relatório em rodadas anteriores e não foram refeitos: **browser-use**, **ecc**, **agency-agents**, **paperclip** (relatórios em `docs/reverse-engineering/`, PR #94).

| Concorrente | O que é | Onde o zylos está | O que aproveitar | Item |
|---|---|---|---|---|
| **firecrawl/firecrawl** (**AGPL-3.0**, TS) | Busca, raspagem, "interact" (clicar e navegar por prompt numa página já raspada), agente de coleta | Rastreador 25.1a com login e ações | Incluir o firecrawl local no benchmark de 50 páginas do 25.1a, ao lado do crawl4AI. Só ideias (AGPL) | 25.1a |
| **vercel-labs/agent-browser** (Apache-2.0, **Rust**) | CLI de navegador para agentes: `snapshot` devolve a página como árvore de acessibilidade compacta com refs `@e1`, o agente age pela ref e relê | `zylos-browser` por CDP | Snapshot por refs da árvore de acessibilidade como formato padrão da página para o modelo | 34.24 |
| **h4ckf0r0day/obscura** (Apache-2.0, **Rust**) | Motor de navegador sem processo Chromium (V8 + CDP), modo furtivo, MCP | Chromium por CDP | Motor leve opcional para leitura rápida; medir antes | 34.24 |
| **boxlite-ai/boxlite** (Apache-2.0, Rust) | Micro-VM com kernel próprio que roda qualquer imagem OCI, **persiste entre turnos**, embutível sem daemon, segredo injetado no cabeçalho pelo proxy do host | F17 (escada de executores), 25.1f, egress | Sandbox persistente e segredo que nunca entra no sandbox | 34.23 |
| **deeplethe/sandstorm** (Apache-2.0, Rust) | Muitos sandboxes numa máquina: quente → congelado (≈0,1 s para voltar) → instantâneo em disco (≈0,2 s) | Sandbox efêmero | Hibernação em níveis dos sandboxes ociosos | 34.23 |
| **agent-substrate/substrate** (Go, Kubernetes) | Milhões de agentes em gVisor ou microVM, identidade SPIFFE por agente, nenhuma credencial dentro do sandbox, rede negada por padrão | Fora do alvo (zylos é pessoal), mas as regras de segurança batem com as nossas | Credencial injetada só no gateway de saída | 34.23 |
| **rivet-dev/agentos** (Apache-2.0, Rust + TS) | Runtime leve de VM compatível com Linux (arquivos, processos, terminal, rede isolados) | F17 | Candidato a degrau da escada de executores; avaliar | 34.23 |
| **tomascupr/sandstorm** (MIT, Python) | Agente em sandbox novo por conversa do Slack, rastro OTel, **replay de uma execução com outro modelo** | Canais, rastro | Replay com outro modelo dentro do 34.2 | 34.2 |
| **activeing123/mcptoon** (Apache-2.0, Python) | Esquemas de ferramenta fora do contexto: índice só de nomes (255 ferramentas = 581 tokens), esquema completo sob demanda; skills por ponteiro | 25.2 (eficiência de tokens) | Índice por nome com esquema sob demanda | 34.21 |
| **shadcn/improve** (MIT, Markdown) | Modelo caro audita e escreve planos autocontidos; modelo barato executa | Roteador 25.1k, F31 | Divisão "modelo forte planeja, barato executa" com plano como contrato | 34.22 |
| **yusufkaraaslan/Skill_Seekers** (MIT, Python) | Documentação, repositório, PDF, vídeo e wiki viram skill empacotada | `zylos-skills` | Fontes extras para o gerador de skills | 34.8 |
| **tigerless-labs/autoharness** (MIT, Python) | Aprende skills das sessões reais, junta as do mesmo cenário, poda as não usadas, **só mexe nas que ele escreveu**; README diz 42% → 78% no CORE-Bench | Desenho da F33 trilha A e 32.6 | Confirma o desenho; adotar a regra "só mexe no que escreveu" e o ranking por taxa de uso | 34.18 |
| **aiming-lab/AutoHarness** (MIT, Python) | Governança de agente: contexto, ferramentas, custo, persistência | Já coberto pelo zylos | Nada novo | — |
| **HKUDS/AutoMemory** (Python) | Harness para desenhar a memória de um agente específico; catálogo de 29 técnicas de 6 sistemas | F22, F33 | Usar o catálogo como lista de conferência do 34.20 | 34.20 |
| **HKUDS/AutoSwarm** (MIT, Python) | Unifica vários agentes (código, pesquisa, navegador, escritório) com contexto compartilhado e aprovações num app | F27B, F31 | Já planejado | — |
| **Tencent/LoopForge** (MIT, Go) | Bot principal abre sandbox Docker com os repositórios e delega a papéis; LOOPs com nós Agente, Script, Portão humano e sub-LOOP; devolver trabalho a um passo escolhido | Fluxos F8, F31 | "Devolver a um passo" e portão humano como nó nos fluxos | 34.12 |
| **mvschwarz/openrig** (Apache-2.0, TS) | Time de agentes em YAML (Claude Code e Codex juntos), agente líder, TUI | Empresa, F31 | Já coberto | — |
| **strands-agents/harness-sdk** (Apache-2.0, Python/TS/**Rust**) | SDK de agentes da AWS, com versão Rust (`strands-rs`) | `zylos-agente` | Referência de API Rust para comparar no 25.2; sem item | — |
| **lastmile-ai/mcp-agent** (Apache-2.0, Python) | Padrões do "Building Effective Agents" compostos sobre MCP, execução durável | Já coberto (F1, F4, F27) | Nada novo | — |
| **rinadelph/Agent-MCP** (**AGPL-3.0**) | Grafo de conhecimento compartilhado entre agentes, agentes de vida curta | F31, memória | Só ideia, já coberta | — |
| **0xranx/OpenContext** (MIT, JS + Rust) | Memória persistente com GUI reaproveitando a CLI do usuário (Codex, Claude) | F27B, F22 | Já coberto | — |
| **SeeRay11/OpenFlow** (MIT, fork do opencode) | Editor visual de pipeline de papéis (planejador → arquiteto → programador) | Fluxos F8 | Já coberto | — |
| **DeadInternetStudios/100x-engineer-skill** (MIT) | Skill de "verificação formal por bloco": estado, transições, pré e pós-condições, invariantes | Juiz, provas | Junto do pacote 34.9 | 34.9 |
| **buildermethods/agent-os** (MIT, Markdown) | Descobrir padrões do código e injetar os relevantes conforme a tarefa | ecc, 25.1 | Junto do 34.9 | 34.9 |
| **SapienXai/AgentOS** (MIT, TS) | Times de "trabalhadores digitais" com supervisão humana | Empresa, F31 | Já coberto | — |
| **The-Swarm-Corporation/AgentOS** (MIT) | Implementação mínima em um arquivo | Já coberto | Nada | — |
| **SoMarkAI/OXR** (licença própria, conferir) | Modelo de 1,3 B para transformar PDF e imagem em Markdown/JSON com coordenadas; 1º no olmOCR-Bench, segundo o README | `zylos-vlm-ocr` | Candidato a extrator local do 34.7, se a licença permitir | 34.7 |
| **Osmantic/ODS** (Apache-2.0) | Instalador de servidor de IA local com detecção do hardware | F28A | Detectar hardware e sugerir o modelo local certo | 34.17b |
| **slimtoolkit/slim** (Go, CNCF) | Diminui imagens de container em até 30× e **gera perfis seccomp e AppArmor** por análise dinâmica | F17, 32.5 | Gerar perfil do sandbox a partir de uma execução de referência | 32.5 |
| **tencentqqgylab/appagent** (MIT, Python) | Agente de Android que explora o app e escreve documentação por app antes de agir | F29 | Fase de exploração que gera "manual do app" para o celular | F29 |
| **melgarafael/DeskcommCRM** (MIT, TS) | CRM com agentes que vendem no WhatsApp, auto-hospedado | Canal WhatsApp (25.1k) | Fora do escopo | — |
| **joschonarth/crm-system** (React + Firebase, 2024) | CRUD simples de clientes | — | Fora do escopo | — |
| **SonicloudTech/mouse-mcp** | MCP para mouse USB de hardware próprio | — | Precisa de hardware; fora do escopo | — |
| **arunv3rma/MeMo**, **openverse-ai/MEMO**, **MemTensor/memos-api-mcp** | Pesquisa de memória por modelo treinado, memória para jogos, MCP de um serviço de memória na nuvem | F22 | Fora do escopo (exigem treino ou nuvem de terceiros) | — |

## 3. Itens propostos (F34)

Prioridade: **P0** muda segurança ou confiança no resultado; **P1** dá vantagem clara; **P2** é bom ter.

| Item | O quê | Origem | Encaixe | Aceite mensurável |
|---|---|---|---|---|
| **34.1 (P0)** | Classificador determinístico de risco de comando por raio de explosão: `Seguro`, `Baixo` (registrado), `Confirmar` (vai para o revisor 32.2 ou para a pessoa), `Catastrófico` (negado sempre, por caminho, sem depender de entender o comando) | jcode | Estágio 1 do **32.2**, antes do juiz por modelo | Banco de 200 comandos com `find -delete`, `shred`, `dd`, `truncate`, `>arquivo`, `sh -c "$(...)"`: 0 catastróficos liberados, ≥95% dos seguros sem escalar, menos de 1 ms por comando |
| **34.2 (P0)** | Rastro com falha vira teste de regressão hermético: fixtures de LLM e ferramenta gravadas, contrato fail-to-pass, falhas agrupadas em issues com contagem, `zylos-cli portao` no CI sem chave e sem gasto, aviso no canal | Tracely | **F5** + minerador **25.1e** + portão da **F33** | 10 falhas reais do zylos promovidas a casos; a suíte roda offline em menos de 60 s com custo zero; um PR que reintroduz uma delas fica vermelho |
| **34.3 (P0)** | Coordenação de agentes no mesmo repositório: quando A edita um arquivo que B leu, B é avisado com o diff; mensagens diretas e para todos; agente pode abrir o próprio enxame | jcode | **32.10** (painel com worktree) e **F31** | 2 agentes no mesmo repositório: B recebe o aviso em menos de 1 s após A editar; 4 agentes terminam sem conflito de merge não detectado |
| **34.4 (P1)** | Portão diferencial do assimilador: gravar comportamento do original (retorno, erro, saída e efeitos HTTP/SMTP por dublês), diff, fuzz, gate, selftest com portes errados plantados, regras persistentes, drift. Começa usando `rust-anything` como ferramenta externa | rust-anything | **F33 trilha B** | Uma skill Python de terceiros portada para plugin WASM passa o gate com 100% dos casos gravados; o selftest recusa 5 de 5 portes errados plantados |
| **34.5 (P1)** | Investigador de CI vermelho + modo GitHub: playbook SOAR que lê logs, separa falha de CI de falha de código, propõe correção no branch do PR; métricas de confiabilidade do CI; `@zylos` em PR e issue por Action composta que chama o binário Rust, com comentário de progresso e saída JSON; reação a eventos de PR (CI, revisão, agente parado) | opensre, claude-code-action, claude-octopus | **F21** (SOAR) + **F27B** | Em 20 runs vermelhos reais do zylos-next, acerta a classe (CI × código) em ≥16 e propõe correção que passa em ≥8 |
| **34.6 (P1)** | Operações de leitura aprendidas para sites sem API: aprender com duas entradas de exemplo, escada HTTP puro → fetch na página → navegador, reparo salvo só após replay bem-sucedido | api-anything | **25.1a** (rastreador) e **28B** | 20 sites do corpus do 25.1a: ≥70% respondem no nível 1 sem navegador; mediana de latência 5× menor que abrir o navegador |
| **34.7 (P1)** | RAG multimodal: figuras com legenda por VLM, tabelas estruturadas e equações como trechos ligados à seção; resposta cita a figura | RAG-Anything | **F22** | Banco de 40 perguntas cuja resposta está numa figura ou tabela: top-5 ≥80%, sem queda no banco atual de 88% |
| **34.8 (P1)** | Skill gerada a partir do `--help` de qualquer CLI instalada, verificada por execução, com saída JSON quando a CLI tiver | CLI-Anything | **F33 trilha B** / `zylos-skills` | 10 CLIs comuns (git, ffmpeg, gh, docker...) geram skill; o agente cumpre 8 de 10 tarefas usando só a skill gerada |
| **34.9 (P1)** | Pacote de método de engenharia: playbooks e princípios do pstack (espelho `backnotprop`) e as skills da Caldo; `arena`, `interrogate` e log de decisões como mecanismos ligados ao `zylos-evidence-ledger` | pstack, caldoai | `zylos-skills`, perfil programador, coordenador **F31**, **F33 trilha C** | Pacote instalado com SHA conferido (32.9); em 10 bugs semeados, o playbook de bug com reprodução corrige ≥8 com evidência de execução anexada |
| **34.10 (P1)** | Resiliência de turno: em 529 ou cota esgotada, reenviar o mesmo prompt lendo a hora de reset do erro, um cartão de status só, failover para endpoint reserva, execuções em lote retomam sozinhas; fila de mensagens enquanto o bot está ocupado | RunMaestro/Maestro | **25.1k** (roteador) e **32.7** | Teste de caos: provedor devolve 529 por 3 min; o turno conclui sem intervenção, 0 mensagens perdidas, um único aviso ao usuário |
| **34.11 (P1)** | Conselho multiprovedor: assentos de provedores diferentes (inclui GhostCLI), limite de chamadas paralelas por provedor, quórum configurável, divergência registrada, verificação prévia de quem está pronto | claude-octopus | Votação e debate da **Empresa**, **F31** | Em 20 revisões de PR com defeito semeado, o conselho de 3 provedores acha ≥15, contra a linha de base de um modelo só |
| **34.12 (P1)** | Gatilhos por evento num arquivo do projeto (`.zylos/gatilhos.toml`): arquivo mudou, evento do GitHub, horário, webhook, bot terminou → prompt para um bot | RunMaestro/Maestro (Cue) | Fluxos (**F8**) e **F31** | Cada tipo de gatilho tem teste de ponta a ponta; editar um arquivo vigiado dispara o bot em menos de 2 s |
| **34.13 (P1)** | Meta de RAM e latência por sessão com hibernação de sessões ociosas, medida por um teste de velocidade embutido no desktop | jcode, rustyfiles | **25.2** (eficiência) e **F19** | Medir hoje; meta inicial: sessão adicional abaixo de 15 MB e primeira tecla abaixo de 100 ms no desktop; números reproduzíveis em Preferências |
| **34.14 (P2, decisão)** | Modo autodesenvolvimento: o zylos edita o próprio código, compila, testa e recarrega o binário mantendo as sessões | jcode | **F33** (promoção ao núcleo por PR) | Só com ok do Victor; aceite a definir |
| **34.15 (P2)** | Importar sessões antigas do Claude Code e do Codex; `@bot` no chat para consultar outro bot no meio da conversa; bots compartilhados entre duas instâncias zylos pelo A2A | RunMaestro/Maestro, Octop | **F31**, **F27C** | Importar 10 sessões do Claude Code com histórico navegável; `@bot` responde em linha |
| **34.16 (P2)** | Busca de arquivos instantânea no Windows lendo a MFT do NTFS | WinRust | Desktop **F19**, ferramenta de arquivos | Encontrar um arquivo por nome em 1 milhão de arquivos em menos de 200 ms |
| **34.17 (P2)** | Upload retomável (TUS 1.0) para anexos grandes no gateway e no celular | rustyfile | Gateway, **F29** | Cortar a rede no meio de um anexo de 1 GB e retomar sem recomeçar |
| **34.18 (P0)** | Laço de melhoria do próprio harness com portão: minerar fraquezas nos rastros, propor edição mínima de **um módulo por vez** com teto de tokens, aceitar só com zero regressão no conjunto conhecido e no separado, teto decrescente de edições, crítico contra regras específicas de benchmark, podador de edições caras; verificador antes de parar **em código**; quebra de laço por repetição; avaliação com pass^k; dados de avaliação fora da área gravável | Artigos 2611.22299, 2606.09498, 2609.24972, 2608.08466, Lilian Weng, autoharness | Portão da **F33 trilha A** e **32.3** | Em 40 tarefas separadas, harness evoluído ≥ seed + 10 pontos com tokens por tarefa ≤ seed; 0 "pronto" sem diff e teste |
| **34.19 (P0)** | Protocolo de sessão longa: inicializador cria lista de funcionalidades em JSON (só o campo `passa` é gravável pelo agente), arquivo de progresso e script de início; cada sessão lê progresso e `git log`, roda teste básico, faz uma funcionalidade, testa de ponta a ponta e fecha com commit e nota | Anthropic | **F31** (coordenador) e **F4** (execução durável) | Projeto de 30 funcionalidades em 10 sessões sem a pessoa: nenhuma funcionalidade marcada como pronta falha no teste de ponta a ponta |
| **34.20 (P1)** | Memória em três camadas (rastro bruto → wiki consolidada → skills) com o histórico bruto sempre recuperável por RAG com reranker como linha de base; medir cobertura e uso da evidência separadamente | WikiSkill, Naive RAG, AutoMemory | **F22** e **F33** | No banco de memória longa, a camada consolidada nunca fica abaixo da linha de base de RAG bruto |
| **34.21 (P1)** | Índice de ferramentas e skills só por nome, esquema completo sob demanda | mcptoon | **25.2** | Com 255 ferramentas ativas, o prompt de ferramentas cai abaixo de 1.000 tokens sem queda no banco de tarefas |
| **34.22 (P1)** | "Modelo forte planeja, barato executa": plano autocontido como contrato; modo "afiar o plano" com árvore de decisões em rodadas e resposta recomendada | shadcn/improve, grill-me | **F31**, roteador **25.1k** | Em 10 tarefas, plano do modelo forte + execução por modelo GhostCLI barato acerta ≥8 com custo ≤40% do modelo forte sozinho |
| **34.23 (P1)** | Sandbox persistente entre turnos com hibernação em níveis (quente, congelado, instantâneo) e segredo injetado só no proxy de saída, nunca dentro do sandbox | boxlite, sandstorm, substrate, rivet agentos | **F17**, **25.1f**, `zylos-egress` | Sandbox ocioso volta em menos de 0,5 s com arquivos e pacotes; varredura no sandbox não encontra nenhuma chave |
| **34.24 (P1)** | Página para o modelo como árvore de acessibilidade com refs (`@e1`), ação pela ref; motor leve opcional sem Chromium para leitura | agent-browser, obscura | `zylos-browser`, **25.1a** | Em 20 tarefas de navegador, tokens por passo caem ≥50% sem queda de acerto |
| **34.17b (P2)** | Detectar o hardware e sugerir o modelo local que cabe | ODS | **F28A** | Em 3 máquinas diferentes, a sugestão roda sem estourar a memória |

### Ordem sugerida

1. 34.1, 34.2, 34.18 e 34.19 primeiro (o 34.18 e o 34.19 dão o método para todo o resto): o 34.1 é pequeno e fecha um risco real; o 34.2 faz cada bug futuro virar teste grátis.
2. 34.3 junto do 32.10, que já está na fila da F32.
3. 34.4, 34.8 e 34.9 entram na F33 quando o Victor aprovar a F33.
4. 34.5 e 34.10 no próximo ciclo de SOAR e roteador. O resto conforme a sobra.

## 4. Decisões para o Victor

1. Aprovar os itens F34 (todos, alguns ou nenhum) para virarem tarefas no PLANO-100 e no TRACKRECORD.
2. 34.14 (autodesenvolvimento) entra ou fica de fora?
3. Rodar a verificação "espectro" com GhostCLI no PC para os cinco P0, gerando relatórios por repositório?
4. Canais chineses do Octop (Feishu, DingTalk, QQ, WeChat, WeCom): recomendo não fazer.
