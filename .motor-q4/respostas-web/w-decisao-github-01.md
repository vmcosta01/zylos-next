<!-- modelo: claude-sonnet-5-5 -->
# Material "decisao / github" (parte 2/12) aplicado ao zylos

## 1) Técnicas concretas que aparecem, com números

**Repo do Ad Spend Autopilot (material truncado; usa Zetaris + Meterless Scout Intent + Nemotron)** — regra central: *"the LLM never decides whether money moves"*, para a decisão ser **replayable**. Peças: contrato de execução assinado (HMAC) pelo Scout Intent; ledger **Ed25519 hash-chained** com *verify, replay, tamper test*; **Replay** re-deriva a decisão a partir da evidência guardada; **H-MEM** baixa a confiança do mesmo movimento de **0.46 → 0.25** depois de um humano rejeitar o move de $5k; bloqueio de injeções *instruction-override, agent-directed, audit-evasion* ("Blocked by Scout", sem contrato nada executa); "Markovian: um passo limitado por decisão". O LLM só escreve o "Why I did this".**SamprasZheng/spacesharks (1★, 2026-05-27)** — *triage* de frota Starlink: **ensemble de 5 modelos leves** classifica/score/rascunha, e só escala casos **vermelhos ou disputados** para o Nemotron "instead of paying large-model costs for every object". Metas declaradas: 50 satélites (caminho para 100), rodar **24 h sem babysitting**, e "lightweight models plus arbitration can be more practical than a single large model". **Status: "Scaffold stage"**, sem nenhum número medido.

**RobbieJ/nemotron-decision-demo (0★)** — padrão mais útil de todos: o modelo **não escreve texto**. Você manda um **estado** e **perguntas nomeadas**; ele devolve **uma probabilidade por opção em uma forward pass**; *seu* código aplica o limiar (**0.90 / 0.70 / 0.50**) e decide allow/block/escalate. Cenários do lab: gatear tool call destrutiva, escolher ferramenta, triar página recuperada, **rotear entre modelo local e frontier**, triar ticket — com knob de **precisão vs. throughput**. Detalhe fino: "Accuracy omits `read_kwargs` (server default `state_sees_own_question`)". Formatos: **NVFP4 recomendado em Blackwell/DGX Spark;

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-sonnet-5-5 via GhostCLI · entrada 12342 / saída 3500 tokens
