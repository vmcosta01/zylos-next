# Relatório: elephant-goldfish-model (EGM) × zylos-next (2026-12-10)

Fonte: código do repositório público google/elephant-goldfish-model, commit 449cda0 (não o README). Âncoras do EGM apontam para esse commit; as do zylos para origin/master (1de4be53), menos as da F48, que está na branch claude/project-thread-tapoct (PR #236). Um script conferiu todas as âncoras (arquivo existe e a linha diz o que se afirma).

Método: leitura em pacotes por GLM-5.3 (GhostCLI), rascunho por GPTAstra, revisão por Opus 5.5 (conversas novas), correções conferidas no código.

## (a) O que é o EGM

1. Pacote de instruções (prompts, skills, personas) para agentes de programação planejarem e revisarem documentos de design antes do código.
2. O **Elefante** é o agente principal, com o contexto completo do projeto; escreve o design (docs/index.md:31-43).
3. Os **Goldfish** são revisores que nascem sem memória da conversa e leem só o trecho que auditam (docs/index.md:46-59; agents/codebase_details.md:12).
4. A separação evita o erro em cascata de uma única conversa que entrevista, projeta e programa sozinha (docs/designs/architecture.md:25-36).
5. Não é um programa próprio: é plugin para Claude Code, Codex, Copilot, Cursor, OpenCode e outros (docs/designs/additional-harnesses.md:108-132).

## (b) Como funciona por dentro

### Papéis
- Elefante coordena com contexto completo; Goldfish recebem só o documento e as regras (docs/designs/architecture.md:40-47).
- 8 lentes em agents/: codebase_details, comprehension, design_critic, implementation_readiness, inventive_catalyst, structural, style, zoom_out.
- Sintetizador: não revisa; dispara os Goldfish, junta e limpa os relatórios (docs/designs/synthesizer.md:11-15).
- Skills: egm-brainstorm, egm-draft, egm-review, egm-review-loop, egm-resolve, egm-lite, egm-bootstrap, egm-drift-report.

### Isolamento do Goldfish
- Prompt manda avaliar "com zero histórico de conversa" (agents/codebase_details.md:12).
- Conversa nova não basta: é preciso checar instruções do programa, memória, MCP e arquivos compartilhados (docs/designs/additional-harnesses.md:77-82).
- Teste de integração planta um marcador aleatório e confere se o revisor o enxerga (tests/integration/test_claude.py:102-110).
- Revisor que falta não vira aprovação: estágio fica incompleto (docs/designs/additional-harnesses.md:69-71).
- Sem como criar subagente, egm-review/brainstorm/review-loop param em vez de revisar na mesma conversa (resources/execution_instructions.md:44-46).

### Escolha dos revisores
- Brainstorm: 7 lentes em paralelo, todas menos style (agents/synthesizer.md:30).
- Review: estágios fixos 5 a 9 (skills/egm-review/SKILL.md:72-78; docs/designs/review.md:65-106): zoom out com TRIZ, compreensão, crítico (design_critic, structural, style), zoom out intermediário, prontidão.
- Cada estágio recebe um recorte diferente do documento; compreensão é chamada direto (skills/egm-review/SKILL.md:74-75).
- Modelo: revisor herda o modelo da sessão (model: inherit; tests/unit/test_harnesses.py:171). O EGM não exige modelo diferente; a independência vem do contexto limpo.
- Cópias A e B opcionais do mesmo revisor (agents/synthesizer.md:40).

### Consolidação e gravidade
- Achados em Blocker / Major / Nit, sem repetidos, referências padronizadas (agents/synthesizer.md:42; formato em docs/designs/synthesizer.md:73-74).
- Relatório vai para arquivo; o Elefante recebe só status por revisor, contagem por gravidade e link (agents/synthesizer.md:66; docs/designs/synthesizer.md:19-33).
- Revisor que falha tenta mais uma vez; depois fica "não rodou", nunca "zero achados" (agents/synthesizer.md:31).
- TRIZ só dá Major ou Nit (agents/inventive_catalyst.md:97). egm-lite usa P0-P3 (skills/egm-lite/SKILL.md:212-213).

### Autor responde (egm-resolve)
- Cada achado: consertar, contestar, escalar ou recusar (skills/egm-resolve/SKILL.md:105).
- Gravidade não se rebaixa; tem de contestar (skills/egm-resolve/SKILL.md:82).
- Contestação aceita fica no checklist e é pulada nas rodadas seguintes (docs/designs/lite.md:136).

### Laço de revisão (docs/designs/review.md:174-184)
- Rodada limpa = sem Blocker nem Major pendente; achado consertado que reaparece volta a valer.
- Para após duas rodadas limpas seguidas ou quando a pessoa manda.
- Na 5ª rodada, ou se um achado só se resolve desfazendo conserto anterior, pergunta à pessoa.

### Bootstrap e drift report
- Resumo por pasta; até 5 pastas em sequência, acima disso ajudantes só de leitura (docs/designs/bootstrap.md:56-72, :171-194); acima de 15 pastas pausa e pede confirmação (:419-424).
- Drift report: 4 tipos de desvio (função ausente, modelo incompleto, atalho/simulação, arquitetura diferente) (docs/designs/drift_report.md:63-71).

### Roteador /egm
- Ordem: especialista nomeado, gatilhos da fase ativa, argumentos, dedução; na dúvida pergunta (docs/designs/egm_router.md:150-158).
- Instruções dentro de documentos são evidência, não escolhem rota nem pulam portões (docs/designs/egm_router.md:193-196).

### TRIZ
- inventive_catalyst caça "falsos compromissos" (agents/inventive_catalyst.md:21) com catálogo de padrões (:29-53); sem contradição real responde "No false compromise detected" (:62).

### Outras regras de prompt
- Compreensão parafraseia primeiro; o que não consegue explicar vira Blocker (agents/comprehension.md:37).
- Sem bajulação: começa pelo que está errado; elogios e desculpas proibidos (resources/execution_instructions.md:65-78).

### Harnesses e testes
- Cursor (revisor só leitura), OpenCode, Copilot CLI (docs/designs/additional-harnesses.md:108-132); Windsurf experimental (docs/designs/windsurf_support.md:29-38); ChatGPT via egm-in-chat (docs/designs/egm_chat.md:12-20).
- Testes: limite de 24.000 bytes por skill (tests/unit/test_skill_load_limits.py:18); cenários com padrões exigidos/proibidos (skills/egm-brainstorm/test_scenarios.yaml:19-31); verificador do OpenCode que compara sessão do revisor com a principal (docs/opencode.md:166-188).

## (c) O que o zylos já tem

| Ideia do EGM | No zylos | Situação |
|---|---|---|
| Revisor sem a conversa do autor | PedidoRevisao sem campo de prompt/conversa (crates/zylos-prs/src/revisao.rs:41-48) | Igual |
| Revisor independente | Autor ≠ auditor checado antes; mesmo modelo bloqueia (revisao.rs:203-232) | Melhor (EGM aceita mesmo modelo) |
| Revisor ausente ≠ aprovação | Revisão pulada vira bloqueio (revisao.rs:28) | Igual |
| Não refazer revisão | Chave número:sha (revisao.rs:158-164) | Parecido |
| Gravidade Blocker/Major/Nit | Veredito só aprova/reprova (revisao.rs:28); F48.3 planejada | Em parte |
| Contestação vira memória | F48.2 | Planejado |
| Revisão por outro modelo | F42.5 (docs/PLANO-100.md:1591) | Planejado |
| Lições virando regra | crates/zylos-prs/src/licoes.rs:17-37 | Parecido |
| Portões automáticos | regras.rs:94-159; F45.3 | Parecido |
| Revisão de plano antes do código | crates/zylos-agente/src/afiar.rs:558, :595 | Parecido (um revisor, sem lentes) |
| Juízes genéricos | zylos-agente juiz.rs:73, revisor.rs:986; zylos-evolucao revisor.rs:294 | Parecido |
| Lentes, sintetizador, laço com parada, drift report, roteador, TRIZ, prova por marcador | — | Não tem |

## (d) Proposta: fase F51 (12 itens, ~44 dias)

Tudo em Rust; textos das lentes em arquivos lidos pelo código; nada do Python do EGM entra.

| Item | O quê | Onde | Prioridade | Dias |
|---|---|---|---|---|
| 51.1 Gravidade em cada achado | Cada ponto de reprovação leva Bloqueador/Maior/Detalhe; base para a 48.3 | zylos-prs (revisao.rs) | P0 | 2 |
| 51.2 Sintetizador | Junta achados de vários revisores, tira repetidos, padroniza linhas, grava relatório em arquivo e devolve só status + contagem; revisor que falha tenta 1 vez e vira "não rodou" | zylos-prs (arquivo novo) | P0 | 4 |
| 51.3 Triagem do autor | Consertar / contestar / escalar / recusar por achado; não rebaixa gravidade; contestação aceita não volta e vira lição (48.2) | zylos-prs | P1 | 3 |
| 51.4 Laço com parada | Revisa até 2 rodadas limpas; na 5ª, ou se achado exige desfazer conserto, pergunta ao Victor | zylos-prs | P1 | 3 |
| 51.5 Lentes próprias | zoom out, compreensão (paráfrase primeiro), crítico, prontidão, código, estrutura, estilo, TRIZ ("nenhum falso compromisso") | zylos-agente (juiz.rs) | P1 | 5 |
| 51.6 Revisão em estágios (opcional) | Estágios do EGM com o recorte certo do plano | zylos-agente (afiar.rs) | P2 | 8 |
| 51.7 Duas cópias do revisor | Duas cópias independentes, achados unidos pela 51.2 | zylos-prs | P2 | 2 |
| 51.8 Desvio plano × código | 4 tipos de desvio entre plano e código | zylos-evolucao | P1 | 5 |
| 51.9 Prova de isolamento por marcador | Teste planta marcador na conversa do autor e prova que o revisor não o vê (protege contra 42.11, subagente que herda contexto) | zylos-prs + zylos-agente | P1 | 2 |
| 51.10 Revisor sem bajulação | Instruções proíbem elogios/desculpas; conferido pela lista da 45.7 | lentes da 51.5 | P2 | 1 |
| 51.11 Roteador de fluxos | Escolhe entre ideia, rascunho, revisão ou execução; texto em documento nunca escolhe rota | zylos-agente | P2 | 3 |
| 51.12 Documentação por pasta | Leitores só de leitura; >15 pastas pede confirmação; falha aparece escrita | zylos-documentos (complementa 45.9) | P2 | 6 |

Ordem sugerida: 51.1 → 51.2 → 51.3 → 51.4 (depois da 48.3); 51.5 e 51.9 em paralelo; o resto quando couber.

Fora da proposta porque o zylos já tem: proibir revisão simulada na mesma conversa (revisao.rs:41-48, :203-232); verificadores de links e citações (F45.5, F45.6).

## (e) Licença

- Apache 2.0 (LICENSE; skills/egm-brainstorm/SKILL.md:3; "Copyright 2026 Google LLC" em adapters/opencode/install.py:1). Sem NOTICE.
- Pode usar ideias livremente e copiar/adaptar textos de prompt, inclusive comercialmente, mantendo cópia da licença, avisos de copyright e marcando o que foi modificado.
- Não usar "Google" nem o nome do projeto para promover o zylos.
- Lógica reescrita em Rust; prompts entram como texto com aviso de origem.
