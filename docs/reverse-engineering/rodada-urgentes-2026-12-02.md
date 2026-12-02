# Rodada de repositórios urgentes e novos concorrentes (02/12/2026)

Pedido do Victor em 02/12/2026: analisar 15 repositórios "urgentes" (ideias e código para trazer ao zylos) e 4 concorrentes. Este documento diz, para cada um, o que é, o que o zylos já tem, o que vale adotar e em que item do plano isso entra. **Nada aqui vira tarefa sem o ok do Victor.** Os itens novos estão numerados como **F34 (proposta)**; a outra rodada de concorrentes em andamento usa F35, para não colidir.

## Resumo em uma página

- **Os três mais valiosos são jcode, rust-anything e Tracely.** jcode é um agente de código em Rust (MIT, ~2.400 arquivos `.rs`) com ideias prontas para portar: classificador de risco de comando por raio de explosão, coordenação de vários agentes no mesmo repositório e sessões que gastam ~3 MB cada. rust-anything (MIT/Apache, Rust) é exatamente o "portão diferencial" que falta ao assimilador da F33. Tracely transforma rastro de produção com falha em teste de regressão que roda no CI sem gastar modelo.
- **Os três "pstack" são o mesmo conteúdo.** A origem é `cursor/plugins/pstack` (Lauren Tan). `backnotprop/pstack` é o espelho sincronizado e mais completo (56 skills), `ahmedbenaw/pstack` é um porte para o Claude Code com um servidor MCP em TypeScript, `PickleBoxer/pstack` é um fork com menos skills. Adotar uma vez, a partir do `backnotprop`, como pacote de skills (Markdown, não é código de sistema).
- **WinRust, rustyfile e rustyfiles estão fora do escopo do zylos.** São um substituto do shell do Windows e dois gerenciadores de arquivos. Deles só sai uma ideia pequena cada (P2).
- **Concorrentes:** claude-octopus e RunMaestro/Maestro são orquestradores de agentes de CLI (vários provedores, worktrees, conselho, automação por evento). Octop (Tencent) é um assistente auto-hospedado multiusuário em Python, parecido com o zylos em escopo, mas sem nada que o zylos não tenha ou não tenha planejado, exceto canais chineses. O Maestro da mobile-dev-inc já tem relatório (`maestro-report.md`, PR #94) e linha própria na tabela 25.1; não foi refeito.
- **Proposta:** 17 itens F34, sendo 3 P0, 10 P1 e 4 P2. Quase todos se encaixam em fases que já existem (F5, F21, F22, F25, F31, F32, F33), o que evita abrir uma fase grande nova.

## Método e limites

- Clones rasos (`git clone --depth 1`) dos 19 repositórios em 02/12/2026, leitura do README, da árvore de arquivos, das licenças e de trechos de código escolhidos. Nenhum código dos repositórios foi executado.
- A regra do projeto pede delegar leitura em massa a agentes GhostCLI. Desta vez não deu: a chave só funciona a partir do PC do Victor, e o workflow `delegar` no runner `zylos-noturno` ainda não existe no `master` (só há `noturno.yml`). A leitura foi feita direto, de forma enxuta. Se o Victor quiser a verificação linha a linha no padrão "espectro" (relatório por repositório em `docs/reverse-engineering/<repo>-report.md`), dá para rodar depois no PC para os três P0.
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

## 2. Concorrentes

| Concorrente | O que ele vende | Onde o zylos está | O que falta para superar | Item |
|---|---|---|---|---|
| **nyldn/claude-octopus** (MIT, plugin do Claude Code em shell e Markdown) | Conselho com até 12 provedores externos (Codex, Copilot, Ollama, OpenRouter, Grok...), quórum de 75% antes de seguir, fases Discover → Define → Develop → Deliver com portões, 31 personas, "Dark Factory" (especificação entra, software sai), motor de reação a eventos de PR (CI falhou → coleta logs, 3 tentativas, escala em 30 min) | Personas, votação e debate na Empresa, coordenador da F31, roteador com vários provedores | Conselho com assentos de **provedores diferentes** (incluindo os modelos GhostCLI) e verificação prévia de quem está pronto; motor de reação a PR | 34.11, 34.5 |
| **TencentCloud/Octop** (MIT, Python + React) | Assistente auto-hospedado multiusuário para casa e times pequenos; canais chineses (Feishu, DingTalk, QQ, WeChat, WeCom) e Telegram/Discord/Slack/WhatsApp; biblioteca e mercado de "experts"; colaboração entre instâncias; personas MBTI; AgentTeams; isolamento por JWT, aprovação de ferramenta, mascaramento de dados pessoais; workspace em disco, Docker, Postgres ou S3; ACP nos dois sentidos; terminal e navegador assistidos; desktop remoto; app desktop | Quase tudo existe ou está planejado: tenants (F16), canais (25.1k), ACP (F27C), aprovação, egress, navegador, `zylos-computer-view`, desktop (F19), A2A para falar com outra instância | Canais chineses (baixa prioridade para o Victor); compartilhar bots entre duas instâncias zylos pelo A2A com o histórico ficando do lado de quem responde | 34.15 (P2) |
| **mobile-dev-inc/maestro** (Apache-2.0, Kotlin) | Testes de app mobile em YAML | Já analisado em 27/11 (`maestro-report.md`, PR #94) e na tabela 25.1 | Sem mudança | — |
| **RunMaestro/Maestro** (**AGPL-3.0**, Electron + TS) | Desktop para orquestrar agentes de CLI em paralelo: worktrees, Auto Run de checklists em Markdown (cada tarefa numa sessão nova), chat em grupo com moderador, `@agente` para consultar outro agente no meio da conversa, controle pelo celular por QR, CLI headless, fila de mensagens enquanto o agente está ocupado, **resiliência a 529 e cota esgotada** (reenvia o mesmo prompt lendo a hora de reset do erro, um cartão de status só, failover para endpoint reserva, lotes retomam sozinhos), descoberta e importação de sessões antigas do Claude Code e do Codex, painel de uso, grafo dos documentos, **Cue** (automação por evento: `file.changed`, `github.*`, tempo, webhook, `agent.completed`) | Desktop F19, F31, pareamento por QR (F29), painel com worktree (32.10), terminais vivos (32.13), cron e webhook nos fluxos | Resiliência de turno, gatilhos por evento num arquivo do projeto, fila de mensagens, importar sessões de outros agentes, `@bot` no chat | 34.10, 34.12, 34.15 |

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

### Ordem sugerida

1. 34.1 e 34.2 primeiro: o 34.1 é pequeno e fecha um risco real; o 34.2 faz cada bug futuro virar teste grátis.
2. 34.3 junto do 32.10, que já está na fila da F32.
3. 34.4, 34.8 e 34.9 entram na F33 quando o Victor aprovar a F33.
4. 34.5 e 34.10 no próximo ciclo de SOAR e roteador. O resto conforme a sobra.

## 4. Decisões para o Victor

1. Aprovar os itens F34 (todos, alguns ou nenhum) para virarem tarefas no PLANO-100 e no TRACKRECORD.
2. 34.14 (autodesenvolvimento) entra ou fica de fora?
3. Rodar a verificação "espectro" no PC para os três P0, gerando relatórios por repositório?
4. Canais chineses do Octop (Feishu, DingTalk, QQ, WeChat, WeCom): recomendo não fazer.
