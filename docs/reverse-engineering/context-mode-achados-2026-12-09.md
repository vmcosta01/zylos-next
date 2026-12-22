# Achados do código do context-mode (mksglu/context-mode @143b33c, 2026-12-09, Elastic-2.0)

Leitura do código via GhostCLI (GPTAstra pacotes 1 e 2, GLM-5.3 pacote 3). TypeScript, ~25 mil linhas em src/, plugin para 11 agentes de código (Claude Code, Codex, Gemini CLI, Copilot, Cursor/VS Code, OpenCode, Qwen, Kiro...).

## Ferramentas (registry.ts)
- ctx_execute {language, code, file?, intent?, timeoutMs?}: roda código; devolve só o stdout. Acima de OUTPUT_CAP=16384 B indexa tudo e devolve prévia + linha `more:` com handle. Com `intent`, devolve só os trechos que casam com a intenção + palavras do pedido atual do usuário.
- ctx_batch {commands[], queries[]}: roda vários comandos em sequência, indexa a saída junta como uma fonte, e responde cada query com trechos. Um só prazo para tudo.
- ctx_index {path|content|url}: indexa; HTML vira texto legível (tabelas, listas, código com linguagem), detecta página vazia de JS.
- ctx_search {queries[], scope, source, offset, after}: linhas `fonte #n: trecho`, paginação; fonte JSON devolve objetos inteiros; zero resultado diz o escopo pesquisado.
- ctx_resume (bloco de estado ≤ 2 KB, ou linha integral por seq), ctx_stats, ctx_doctor (checks D1–D11, relatório em arquivo), ctx_upgrade.

## Índice e busca (store/, index/)
- Fatiamento: markdown nunca cruza título; título do pedaço = caminho "A > B > C"; bloco de código grande é dividido repetindo a abertura/fechamento (cada pedaço é código válido); HTML por tokenizador próprio; corte nunca no meio de caractere UTF-8. MAX_CHUNK_BYTES=4096.
- SQLite FTS5 `porter unicode61 remove_diacritics 2` + tabela trigram (identificadores, caminhos, substrings) + fts5vocab para corrigir digitação (Levenshtein ≤ 2 em palavras ≥ 5 letras quando não há resultado).
- Fusão por RRF (k=60) das listas porter e trigram (e recência no escopo projeto). Ordem: sessão atual → worktree atual → pontuação → fonte mais nova.
- Trecho devolvido é literal (nunca resumo): janela escolhida por BM25 sobre blocos (k1=1.2, b=0.75), símbolos camelCase pesam 2; prosa ≤ 800 B, código ≤ 2048 B com marca `[lines a-b of N]`.
- "Shape digest": JSON com ≥ 20 objetos parecidos, ou logs (minerador estilo Drain), devolvem só as linhas raras + cabeçalho de contagem.
- "Line units": cada linha de log/JSON indexada com seus pais de indentação, para a recuperação trazer a linha com contexto.
- BM25 em banco :memory: com o mesmo tokenizador para rankear textos sem gravar.

## Compactação e memória (compaction/, journal/)
- Journal SQLite de eventos: prompt, edit, cmd, toolerr, index, decision, cost. Chave canônica de comando (sem regex) para juntar repetições e saber quando um erro foi resolvido por um sucesso depois.
- Antes de compactar: candidatos em 5 seções (último pedido fixado, erros abertos, arquivos editados com contagem, decisões "a última vence por chave", pedidos antigos, fontes indexadas). Pontuação inteira: pesos toolerr 900, prompt 500, edit 400, index 200, meia-vida de 4 turnos, bônus log2 de repetição.
- Seleção gulosa por pontuação/bytes, orçamento 2048 B; linha > 640 B vira ponteiro `#seq (N B) ctx_resume(seq:N)`; nada é cortado no meio ("NO-LOSSY-CUT", com teste no repo). Saída idêntica byte a byte para a mesma entrada.
- Depois da compactação: no próximo pedido do usuário, "push, not pull": busca BM25 com o texto do pedido sobre o journal anterior à compactação e injeta só as linhas que passam de uma nota mínima, cada uma uma vez por sessão.

## Ganchos (hooks/dispatch.ts) e política (policy/)
- PreToolUse: nega WebFetch (manda usar ctx_index url), nega curl/wget para a tela, nega Read de arquivo > 16 KB (manda ler com faixa ou ctx_execute file=), nega `cat`/`jq .` de arquivo inteiro sem limite. Parser de shell e de PowerShell próprios, sem regex, que desembrulham sudo/env/timeout/bash -c/powershell -Command.
- PostToolUse: nos hosts que permitem, deixa o comando rodar e SUBSTITUI a saída grande pelos trechos relevantes + handle (em vez de negar).
- "Aposta perdida": se o modelo precisou paginar uma saída substituída, a próxima leitura igual passa inteira (aprende por sessão).
- Falha do gancho nunca quebra o host: decide só pela tabela de ferramentas e grava erro em log que o doctor lê.
- Spool: se o SQLite está ocupado, a escrita vira JSON em pasta pending (renomeação atômica) e é aplicada depois, sem perda.
- Subagentes: detecta se o subagente tem a ferramenta ctx_execute; se não tiver, só nega por tamanho.
- Regras do usuário (settings.json deny/ask) valem também dentro do código que o ctx_execute roda.
- ctx_stats: economia = bytes produzidos − bytes devolvidos ao modelo, por ferramenta, agente e subagente; tokens ≈ bytes/4.

## Fraquezas reais
- ctx_execute NÃO tem isolamento: roda código com acesso total a disco e rede (só limpa variáveis de ambiente).
- Parsers manuais dependem do formato exato de cada host; quebram com atualizações.
- Licença Elastic-2.0: pode copiar ideias e adaptar, não oferecer como serviço hospedado. Reescrever em Rust no zylos (ideias, não código) é seguro.

# Guias do Notion (promptible) e skills
- TRIM: guia de instalação do context-mode (2 linhas de /plugin, ctx-doctor, ctx-stats, barra de status de economia). Nada técnico além do repo.
- TEAM ("Team Folder"): pasta compartilhada de Claude Code para equipe: CLAUDE.md de regras, memory/team.md (quem é dono do quê, onde as coisas estão, decisões), private/<pessoa>/ fora do git, skill /catch-up (lê Slack/email/agenda dos últimos 1-3 dias e devolve 3 listas: a quem eu devo, o que espera minha decisão, o que mudou; cada item com fonte; nunca envia nada), /new-teammate (5 perguntas), gancho SessionStart que faz git fetch com 5 s de limite e avisa "rode git pull" sem puxar sozinho; regra de cortar skills sem uso (Figma: ~1000 → 31).
- WARM: guia do follow-up-master.
- hook-master-skill (MIT): roteador de 9 skills em estágios (tabela), fallback se uma skill falta; painel de 6 personas com veredito + citação exata, depois "conselho" que dá exatamente 3 mudanças ranqueadas com antes/depois, custo e "o que não fazer"; regras que nunca dobram no topo; rótulos de procedência de números "(seu)", "(estimativa)", "[a preencher]"; checklist de autoconferência no fim.
- follow-up-master-skill (MIT): diagnóstico por conjunto fechado de 11 causas, cada uma com sinais, ação e o que evitar; citação literal obrigatória como prova + causa vice; limite de tentativas pelo número de mensagens sem resposta (3+ = só uma última e para); referências separadas (mapa de diagnóstico, exemplo trabalhado, casos de borda, CREDITS com licença das fontes).
- PDF "7-Test Checklist" (Algo Operator): 7 testes para matar estratégia de trading ruim: fora da amostra com fatia selada aberta uma vez; mais história com regras congeladas; outros mercados; custos ×1,5; platô de parâmetros + contar quantas variantes testou; Monte Carlo P90-P95 do drawdown; teste de "olhar o futuro" cortando os dados num ponto aleatório (sinais antes do corte não podem mudar); depois teste em demo com o mesmo código.
- affectui.com: já analisado na rodada de 2026-12-03 (F38); não repetido.
