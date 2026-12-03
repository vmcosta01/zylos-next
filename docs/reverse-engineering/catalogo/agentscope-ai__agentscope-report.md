> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# agentscope-ai/agentscope — relatório espectro

## Veredito (uma frase)
Framework Python de agentes maduro (MCP, A2A, realtime, RAG, workspace com gateway embutido), licença Apache-2.0, mas nesta campanha só um arquivo foi lido em cheio — o que sobra de aproveitável para o zylos são pistas de triagem, não mecanismos verificados.

## O que o repositório faz de verdade (lido no código)

Nota de método: nesta campanha apenas `.github/scripts/update_news.py` foi entregue em cheio. Os demais fatos se limitam ao que a árvore de arquivos comprova (existência de caminhos); afirmações sobre comportamento interno de arquivos não mostrados foram removidas.

1. Publicação de novidades automatizada: script que lê as 10 primeiras entradas de `docs/NEWS.md` (linhas iniciadas por `- **[`) e reescreve o trecho entre `<!-- BEGIN NEWS -->` e `<!-- END NEWS -->` em `README.md`, repetindo para `README_zh.md` a partir de `docs/NEWS_zh.md`, com fallback para as notícias em inglês quando o arquivo chinês está ausente ou vazio, e detecção de marcadores ausentes/fora de ordem. Âncoras: `.github/scripts/update_news.py`, símbolos `read_news_items`, `update_readme`, `main` — verificado no código mostrado.
2. Automação de comunidade extensa em CI: workflows de triagem de issues, claim com expiração, monitor de GitHub, retransmissão de revisão de PR, rótulos de estado de PR, checagem de título de PR, stale, pre-commit, publish no PyPI, unittest e web-ui. Âncora: `.github/workflows/issue-triage.yml`, `.github/workflows/pr-review-relay.yml`, `.github/workflows/unittest.yml` — verificado na árvore.
3. Cartão de aprovação de ferramenta para DingTalk empacotado como asset JSON. Âncora: `assets/dingtalk/tool_approval_card.json` — verificado na árvore.
4. Exemplos executáveis cobrindo os fluxos principais: A2A (cliente e servidor), RAG (índice+busca e integração com agente), realtime (mic local e OpenAI Live local), memória de longo prazo (agentic, mem0, reme), pipeline de objetivo, mlflow, console, TUI e serviço de agente. Âncora: `examples/rag/index_and_search.py`, `examples/a2a/server.py`, `examples/realtime/local_mic.py` — verificado na árvore.
5. Frontend web de exemplo completo (React/TS) com renderizadores por ferramenta (arquivos dedicados a bash, edit, write, read, grep, glob, diff), cartões de interação humana (confirmar, perguntar usuário, HITL de subagente), guardas de navegação sobre arquivos abertos e API cliente tipada por domínio (mcp, knowledgeBase, schedule, credential, realtime, voiceProfile, workspace). Âncora: `examples/web_ui/frontend/src/components/chat/tool-renderers/index.tsx`, `examples/web_ui/frontend/src/components/chat/artifacts/useFileLeaveGuard.tsx`, `examples/web_ui/frontend/src/api/` — verificado na árvore.
6. Backend do web-ui de exemplo em TypeScript separado do frontend. Âncora: `examples/web_ui/backend/src/index.ts` — verificado na árvore.
7. Documentação bilíngue mantida por convenção (NEWS, NEWS_zh, changelog, roadmap, CONTRIBUTING em inglês e chinês). Âncora: `docs/NEWS_zh.md`, `docs/roadmap.md` — verificado na árvore.

## Mecanismos que valem para o zylos

**M1. Publicação de novidades por marcadores em comentário HTML** (`update_readme`, `.github/scripts/update_news.py`).
O que é: a fonte canônica de notícias (`docs/NEWS.md`) é injetada por script em pontos marcados dos READMEs, sem edição manual e sem divergência entre idiomas.
Por que importa para o zylos: barato e direto — o zylos tem `docs/estado.md` (F13.6) e CHANGELOG (F26.9); um gerador idêntico evita README desatualizado, e serve de molde para qualquer bloco "gerado, não editado" na documentação.
Ressalva: mecanismo pequeno, valor de higiene, não de produto.

**M2 (pista, não verificado). Reparo de JSON de argumentos guiado por esquema** — o rascunho citava `_json_loads_with_repair` em `src/agentscope/_utils/_common.py`, mas esse arquivo não foi mostrado nesta campanha. A pista permanece válida como direção (modelos locais produzem JSON quebrado), porém nenhuma afirmação sobre limites ou comportamento pode ser aceita sem leitura do arquivo. O item correspondente no plano (30.3, caminho único de chamada) é o lugar natural; manter como verificação pendente, não como desenho pronto.

**M3 (pista, não verificado). Agregador de turnos do realtime e bootstrap injetável do worker de RAG** — âncoras citadas (`src/agentscope/agent/__init__.py`, `src/agentscope/app/rag/index_worker/__main__.py`) existem como diretórios plausíveis, mas nenhum símbolo foi visto. Não sustenta item novo; registrar como pista a validar em campanha futura com os arquivos em cheio.

## O que já existe no plano do zylos

- MCP servidor completo, stdio, identidade: 27.1 a 27.6, 27A e 27.24 (o gateway MCP do workspace cruza com 27.2 e 27.16).
- A2A servidor/cliente e ponte AG-UI: 27.17, 27.18, 27.19 (e 27C).
- RAG local: 22.1 a 22.8 (reindexação incremental no 22.8).
- Caminho único de chamada de ferramenta: 30.3 (onde recairia o reparo de JSON, se confirmado).
- Modo sem ferramentas nativas: 28.4.
- Aprovação por canal de chat (cartão DingTalk): 15.8 (aprovação fora do cockpit) e 37.19 (aprovação pelo chat).
- Cartões HITL e subagentes no chat: 15.x, 35.3 e 37.13.
- Skills e renderização por tipo de ferramenta no cockpit: 23.x (cockpit sem casca) e 37.12.
- Preempção e semântica de turnos nos canais: 35.10.
- CHANGELOG e release: 26.9; README de estado: 13.6.

## O que construir no zylos (como e por quê)

Só o que está verificado sobra um mecanismo, e ele é pequeno:

**C1. Gerador de blocos "novidades" nos READMEs** — script ou comando `zylos-cli docs novidades` que lê as primeiras N entradas de `docs/NOVIDADES.md` e reescreve os trechos entre marcadores em `README.md`, com falha ruidosa se os marcadores sumirem.
Passos: (a) definir a fonte canônica de novidades; (b) implementar o gerador com detecção de marcador ausente (o agentscope mostra o padrão certo: avisar e não editar); (c) ligar ao CI (o agentscope tem `update_news.yml` como modelo). Por quê: mantém 13.6 e 26.9 sem divergência entre documentação e README, custo de horas.
Riscos: nenhum relevante; é higiene.

As demais pistas do rascunho (reparo de JSON, bootstrap de worker, agregador de turnos, fábricas de ID, execução dual sync/async) não foram verificadas em código nesta campanha e não entram como construção — aguardam campanha com os arquivos `src/agentscope/_utils/_common.py`, `src/agentscope/app/rag/index_worker/__main__.py` e `src/agentscope/agent/__init__.py` em cheio. Se o reparo de JSON se confirmar, ele é extensão do 30.3/28.4, não item novo.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.39 | P2 | 0,5 d | README e documentação nunca divergem: novidades publicadas em um só lugar aparecem em todos | Gerador reescreve bloco entre marcadores de `docs/NOVIDADES.md` em `README.md`; marcador ausente falha o job de CI com mensagem clara; passo no `ci.yml` |

## Licença e riscos de reaproveitamento
Apache-2.0: permissiva, compatível com uso comercial; exige retenção de aviso se código for copiado. O zylos é Rust e o agentscope é Python, então não há cópia de código — só transposição de desenho, que não cria obrigação de atribuição por inclusão (mesmo assim, registrar a referência em docs/créditos). Risco principal desta campanha: quase todas as afirmações de mecanismo internos não puderam ser conferidas contra código; decidir itens P0/P1 a partir delas seria prematureza.

## Recomendação (uma linha)
Nada do agentscope justifica item novo além de uma automação barata de documentação (F39.39); reabrir a campanha com os arquivos internos em cheio antes de aceitar o reparo de JSON guiado por esquema.

## Conferência automática das âncoras

20 caminhos citados; não encontrados na árvore: `docs/estado.md`. 4 símbolos citados; não achados nos arquivos lidos: `_json_loads_with_repair`.
