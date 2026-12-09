# Relatório por leitura: rerun-build/rerun (rodada de 2026-12-02)

> Lido na nuvem, num clone raso: commit `8a0b679`, de 01/12/2026. Nenhum código do repositório foi executado. Este relatório é mais curto que os do espectro: foi conferido à mão em pontos escolhidos, sem rascunho pela GhostCLI, que só funciona a partir do PC.
> Atenção: **não é** o rerun-io/rerun (visualizador de dados). O `git ls-remote` dá HEADs diferentes: rerun-build em `8a0b679`, rerun-io em `c21c6a3`. A cópia que estava no PC era do rerun-io.

## 1. O que é

"Contrate colegas de trabalho de IA para o seu time". Um **Chief of Staff** entrevista o usuário, planeja um time e contrata os colegas. Cada colega tem função, memória, skills e computador próprios. O usuário vê todos num quadro, fala com qualquer um e é consultado antes de enviar, pagar ou apagar algo. Licença AGPL-3.0. Há uma versão hospedada (Rerun Cloud) com o mesmo código.

Pilha: monorepo pnpm em TypeScript (Next.js, Supabase, Vercel AI SDK, Hono, libSQL, Patchright, Docker). Apps: `apps/engine` (uma instância por workspace), `apps/ui`, `apps/desktop-app`, `apps/mobile` e `apps/docs`.

## 2. O que o código faz (conferido)

- **Pedidos ao humano como ferramentas tipadas** (`apps/engine/src/tools/builtin/hitl.ts:11`): `ask_user`, `request_approval`, `suggest_service`, `request_secret`, `request_mcp_sign_in`, `request_takeover`, `request_spend`, `request_computer_access` e `request_feature`. O turno termina no cartão e o run fica em "awaitingHuman" (`runtime/loop.ts:75`).
- **Consentimento de gasto imposto em código** (`tools/builtin/spend-consent.ts:85,116`): uma ferramenta paga não roda sem um `request_spend` aprovado. O gasto é somado contra a estimativa aprovada, e ao passar dela a ferramenta recusa e manda pedir de novo, informando o que já foi obtido. Isso é mais forte que um aviso no prompt.
- **Pisos fixos para comandos no computador da pessoa** (`remote/command-policy.ts`): sudo/doas/runas e comandos destrutivos (rm -rf /, mkfs, shutdown, diskpart, format etc.) ficam bloqueados "seja qual for o cartão". Um sim do usuário não libera; a pessoa roda o comando ela mesma. Arquivos sensíveis no computador remoto pedem aprovação (`tools/builtin/remote-files.ts:36`).
- **Aprovação de envio e de exclusão**: não achei um portão em código para "enviar e-mail" ou "apagar". Pelo que li, depende do modelo chamar `request_approval` por instrução do prompt (`agents/systemPrompt.ts`). Conferência parcial: pode existir um portão em `apps/ui/lib/apps`, que não li.
- **Memória "brain" com propostas** (`brain/proposals.ts`): o colega propõe criar ou editar uma página de memória com título, destaques, fontes e `baseHash` (detecta conflito se a página mudou). Um humano aceita. Há manutenção, embeddings e busca (`brain/maintenance.ts`, `embedding.ts`, `search.ts`). Skills novas também vêm como proposta (`skill_propose`, `hitl.ts:17`).
- **Check-ins proativos do Chief of Staff** (`checkins/rules.ts`): uma regra em código decide entre `checkin`, `skip` e `ask`. Há check-in diário nos primeiros 14 dias, no mínimo um por semana, e um imediato se houver 3 ou mais runs com falha em 24 h, pergunta pendente ou app precisando de login. Pulsos ficam a pelo menos 20 h um do outro, e o workspace é deixado em paz após 30 dias sem mensagem humana. Há ainda digest, triagem e brief.
- **Agenda e gatilhos** (`schedules/cron.ts`, `triggers/url.ts`): cron e webhooks; agendas podem rodar scripts remotos (`schedules/script-remote.ts`).
- **Computador próprio com tomada de controle** (`desktop/takeover.ts`): o usuário assiste à tela e assume quando quiser.
- **Pareamento e computador remoto** (`pairing/`, `remote/`): liga um computador da pessoa ao workspace, com política de acesso, tickets e uma fila de jobs que acorda o agente.
- **Limites de recursos por cgroup v2** (`runtime/resources/cgroups.ts`), quando disponível.
- **Delegação entre colegas** (`tools/builtin/delegate.ts`): sessões filhas. Resultados parciais são mantidos quando o usuário interrompe (`runtime/partial-results.ts`).
- **Modelos**: chave de API ou a assinatura Claude, ChatGPT ou Grok que a pessoa já paga, além de Ollama, LM Studio, vLLM e OpenAI-compatível (README).
- **Integrações**: catálogo com mais de 200 serviços, qualquer MCP e mais de 2.000 apps via Composio. LinkedIn e WhatsApp via Linkup e dados pagos via Treg, só na nuvem.

## 3. Onde o zylos já está à frente

Rust e binário local, sandbox Docker/WASM/WSL (32.5 traz sandbox nativo), F31 Projetos com coordenador (equivale ao Chief of Staff + quadro), F32.2 com revisor automático e pisos fixos, e F32.1 com marcador nonce.

## 4. O que vale trazer (proposto, ver comparação de 2026-12-02)

1. **Orçamento de gasto aprovado e contabilizado em código**: estende 32.15 para créditos e APIs pagas, não só cartão.
2. **Check-ins proativos por regra** (início guiado, semanal, falhas, pendências e silêncio após dormência): encaixa em F31/F20.
3. **Pedidos ao humano como ferramentas tipadas com um "awaitingHuman" de primeira classe**: o zylos tem aprovação, mas não esse catálogo uniforme (segredo, login MCP, tomada de controle, gasto, acesso ao computador).
4. **Propostas de memória com `baseHash`**: casa com 32.6 (curador de memória versionado).
