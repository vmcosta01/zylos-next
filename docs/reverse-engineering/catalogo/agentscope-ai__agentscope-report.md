> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

Correções aplicadas: `docs/estado.md` e `ZYLOS.md` passam a ser citados apenas como itens do plano (13.6 e 37.2), sem caminho; M2 perde o caminho/símbolo inexistentes (`src/agentscope/_utils/_common.py`, `_json_loads_with_repair`); M3 foi removido por não ter nenhum caminho na árvore (`src/` não existe), com ajuste na lista de pistas. Nada mais foi alterado.

# agentscope-ai/agentscope — relatório espectro

## Veredito (uma frase)
Framework Python de agentes maduro (MCP, A2A, realtime, RAG, workspace com gateway embutido), licença Apache-2.0, mas nesta campanha só um arquivo foi lido em cheio — o que sobra de aproveitável para o zylos são pistas de triagem, não mecanismos verificados.

## O que o repositório faz de verdade (lido no código)

Nota de método: apenas `.github/scripts/update_news.py` foi entregue em cheio. Os demais fatos se limitam ao que a árvore de arquivos comprova (existência de caminhos). Afirmações sobre comportamento interno de arquivos não mostrados foram removidas.

1. Publicação de novidades automatizada: o script lê as 10 primeiras entradas de `docs/NEWS.md` (linhas iniciadas por `- **[`) e reescreve o trecho entre `<!-- BEGIN NEWS -->` e `<!-- END NEWS -->` em `README.md`; repete para `README_zh.md` a partir de `docs/NEWS_zh.md`, com fallback para as notícias em inglês quando o arquivo chinês está ausente ou vazio. Detecta marcadores ausentes e fora de ordem (`begin_pos >= end_pos`); nesses casos avisa e **não edita** o arquivo. Âncora: `.github/scripts/update_news.py`, símbolos `read_news_items`, `update_readme`, `main` — verificado no código.
2. O gerador de novidades tem workflow próprio: `.github/workflows/update_news.yml` existe na árvore, ao lado dos demais workflows de CI — verificado na árvore.
3. Automação de comunidade extensa em CI: triagem de issues (`issue-triage.yml`), claim com expiração (`claim-expiry.yml`), monitor de GitHub (`github-monitor.yml`), retransmissão de revisão de PR (`pr-review-relay.yml`), rótulos de estado de PR (`pr-state-labels.yml`), checagem de título de PR (`pr-title-check.yml`), stale, pre-commit, publish no PyPI, unittest e web-ui — verificado na árvore.
4. Cartão de aprovação de ferramenta para DingTalk empacotado como arquivo JSON no diretório de assets — âncora: `assets/dingtalk/tool_approval_card.json` — verificado na árvore.
5. Exemplos executáveis cobrindo os fluxos principais: A2A (`examples/a2a/client.py`, `examples/a2a/server.py`), RAG (`examples/rag/index_and_search.py`, `examples/rag/integrate_with_agent.py`), realtime (`examples/realtime/local_mic.py`, `examples/realtime/openai_live_local.py`), memória de longo prazo (`examples/long_term_memory/agentic_memory/main.py`, `examples/long_term_memory/mem0/oss_demo.py`, `examples/long_term_memory/reme/reme_demo.py`), pipeline de objetivo (`examples/pipeline/goal/goal_pipeline.py`), mlflow, console, TUI e serviço de agente — verificado na árvore.
6. Frontend web de exemplo completo (React/TS) com renderizadores por ferramenta (`examples/web_ui/frontend/src/components/chat/tool-renderers/` — arquivos dedicados a bash, edit, write, read, grep, glob, task e diff via `DiffPreview.tsx`), cartões de interação humana (`AskUserCard.tsx`, `ConfirmCard.tsx`, `SubagentHitlCard.tsx`), guardas de navegação sobre arquivos abertos (`examples/web_ui/frontend/src/components/chat/artifacts/useFileLeaveGuard.tsx`) e API cliente tipada por domínio (`examples/web_ui/frontend/src/api/` — mcp, knowledgeBase, schedule, credential, realtime, voiceProfile, workspace) — verificado na árvore.
7. Backend do web-ui de exemplo em TypeScript separado do frontend — âncora: `examples/web_ui/backend/src/index.ts` — verificado na árvore.
8. Documentação bilíngue mantida por convenção: `docs/NEWS.md` e `docs/NEWS_zh.md`, `docs/changelog.md`, `docs/roadmap.md`, `CONTRIBUTING.md` e `CONTRIBUTING_zh.md` — verificado na árvore.
9. Instruções para colaboradores de IA versionadas no repositório: `.github/copilot-instructions.md` e `.gemini/styleguide.md` — verificado na árvore.

## Mecanismos que valem para o zylos

**M1. Publicação de novidades por marcadores em comentário HTML** (`update_readme`, `.github/scripts/update_news.py`).
O que é: a fonte canônica de notícias (`docs/NEWS.md`) é injetada por script em pontos marcados dos READMEs, sem edição manual e sem divergência entre idiomas. O detalhe importante do comportamento real: se os marcadores sumirem ou ficarem fora de ordem, o script avisa e não edita — não corrompe o README.
Por que importa para o zylos: barato e direto — o plano do zylos já cobre README de estado e CHANGELOG nos itens 13.6 e 26.9; um gerador idêntico evita README desatualizado e serve de molde para qualquer bloco "gerado, não editado" na documentação.
Ressalva: mecanismo pequeno, valor de higiene, não de produto. No agentscope o marcador ausente não falha o CI (o script termina com sucesso); o zylos pode fazer melhor.

**M2 (pista, não verificado). Reparo de JSON de argumentos guiado por esquema** — o rascunho citava um símbolo de reparo de JSON em um módulo interno (`src/`), mas nenhum caminho de `src/` aparece na árvore desta campanha e, portanto, nenhum caminho ou símbolo pode ser ancorado. A pista permanece válida como direção (modelos locais produzem JSON quebrado), porém nenhuma afirmação sobre limites ou comportamento pode ser aceita sem leitura do arquivo. O item correspondente no plano (30.3, caminho único de chamada) é o lugar natural; manter como verificação pendente, não como desenho pronto.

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
- Instruções de projeto em arquivo para agentes: 37.2 — cobre a pista dos arquivos de instruções de IA.

## O que construir no zylos (como e por quê)

Do que está verificado sobra um mecanismo, e ele é pequeno:

**C1. Gerador de blocos "novidades" nos READMEs** — comando `zylos-cli docs novidades` que lê as primeiras N entradas de `docs/NOVIDADES.md` e reescreve os trechos entre marcadores em `README.md`, com falha ruidosa (código de saída não zero) se os marcadores sumirem — correção deliberada sobre o modelo do agentscope, que só avisa.
Passos: (a) definir a fonte canônica de novidades; (b) implementar o gerador em Rust no `zylos-cli` com detecção de marcador ausente e fora de ordem; (c) ligar ao CI com passo em `ci.yml` (o agentscope tem `update_news.yml` como modelo). Por quê: mantém 13.6 e 26.9 sem divergência entre documentação e README, custo de horas.
Riscos: nenhum relevante; é higiene.

As demais pistas (reparo de JSON, fábricas de ID, execução dual sync/async) não foram verificadas em código nesta campanha — a árvore não mostra nenhum diretório `src/` — e não entram como construção; aguardam campanha com os arquivos internos em cheio. Se o reparo de JSON se confirmar, ele é extensão do 30.3/28.4, não item novo.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.36 | P2 | 0,5 d | README e documentação nunca divergem: novidades publicadas em um só lugar aparecem em todos | Gerador reescreve o bloco entre marcadores de `docs/NOVIDADES.md` em `README.md`; marcador ausente ou fora de ordem falha o comando com código não zero e mensagem clara; passo no `ci.yml` |

## Licença e riscos de reaproveitamento
Apache-2.0: permissiva, compatível com uso comercial; exige retenção de aviso se código for copiado. O zylos é Rust e o agentscope é Python, então não há cópia de código — só transposição de desenho, que não cria obrigação de atribuição por inclusão (mesmo assim, registrar a referência em docs/créditos). Risco principal desta campanha: quase todas as afirmações sobre mecanismos internos não puderam ser conferidas contra código — a árvore não mostra nenhum diretório `src/` — e decidir itens P0/P1 a partir delas seria prematureza.

## Recomendação (uma linha)
Nada do agentscope justifica item novo além de uma automação barata de documentação (F39.36); reabrir a campanha com os arquivos de `src/agentscope/` em cheio antes de aceitar o reparo de JSON guiado por esquema.

## Auditoria independente

Veredito da auditoria: APROVADO

1. Âncoras conferidas na árvore: `.github/scripts/update_news.py`, `update_news.yml`, `assets/dingtalk/tool_approval_card.json`, backend `examples/web_ui/backend/src/index.ts` e todos os caminhos de exemplos (a2a, rag, realtime, long_term_memory, pipeline/goal, mlflow, console, tui) existem de fato.
2. Verificação do código lido: o relatório descreve com fidelidade `update_news.py` — 10 itens por `- **[`, marcadores `<!-- BEGIN/END NEWS -->`, detecção de marcador ausente e `begin_pos >= end_pos`, fallback para inglês quando `NEWS_zh.md` está ausente/vazio; os símbolos `read_news_items`, `update_readme`, `main` existem.
3. Todos os workflows citados no item 3 (issue-triage, claim-expiry, github-monitor, pr-review-relay, pr-state-labels, pr-title-check, stale, pre-commit, publish-pypi, unittest, web-ui) constam na árvore.
4. Frontend: `AskUserCard.tsx`, `ConfirmCard.tsx`, `SubagentHitlCard.tsx`, `useFileLeaveGuard.tsx`, `DiffPreview.tsx` e renderizadores por ferramenta, além da API cliente (mcp, knowledgeBase, schedule, credential, realtime, voiceProfile, workspace), todos presentes.
5. Correção do M2 está correta: nenhum caminho `src/` existe na árvore; rebaixar a pista a "não verificado" é honesto.
6. Citações ao plano conferidas: 13.6, 26.9, 37.2, 22.8, 30.3, 28.4, 15.8, 37.19, 37.13, 35.10, 37.12 e 23.x existem no índice; a releitura de 13.6/37.2 como "apenas itens do plano" bate com o texto do índice.
7. F39.36 não duplica o plano: 13.6 e 26.9 cobrem README/CHANGELOG, mas nenhum item define gerador de blocos entre marcadores; P2/0,5 d é prioridade proporcional a um mecanismo de higiene.
8. Ressalva menor: a frase "workspace com gateway embutido" no veredito apoia-se só na árvore (`k8s-workspace.yml`, `api/workspace.ts`), sem leitura de código — o relatório poderia explicitar esse limite, mas não chega a afirmação falsa.
9. Ressalva menor: a árvore também contém `issue-claim.yml`, não citado; nada muda no resultado.

O relatório sobrevive à tentativa de refutação: sem âncoras inexistentes, sem duplicação com o plano e com escopo declarado coerente com a evidência disponível.

## Conferência automática das âncoras

38 caminhos citados; não encontrados na árvore: `docs/estado.md`, `ZYLOS.md`. 4 símbolos citados; não achados nos arquivos lidos: `_json_loads_with_repair`. Houve um passe de correção das âncoras.
