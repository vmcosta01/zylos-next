Atualizado em 2026-12-01 · base 69c6add; F16 e 13.7 atualizados em 82a7f56

# APP_FLOW — Zylos-Next (cockpit web + app desktop)

Conceito #18 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md). Este arquivo descreve **o que o código faz hoje**:
cada tela tem entrada, ações, respostas, os 6 estados obrigatórios e saída/recuperação. Quando o código não define um
estado, a célula diz **GAP**. Quando não foi conferido no código, diz **[VERIFICAR]**. O que existe só como plano está
marcado **(planejado)**.

**Por que reescrito.** A versão de 2026-11-05 descrevia telas que o código não tem: React, react-flow, react-virtuoso,
modal "Create Agent", rota `/api/v1/dashboard/stream` e "Skills Registry Browser". O cockpit é Leptos/WASM, navega por
estado (sem rotas de URL) e tem 43 abas (`apps/zylos-cockpit/src/tabs.rs`, `Tab::ALL`).

**Documentos de design que valem.** A proposta de telas em uso é a
[APP_FLOW_v2.1](./docs/cockpit-v2-redesign/APP_FLOW_v2.1.md): Chat, Inbox e Activity como abas principais, aprovação
inline, computador inline e Spaces. A [APP_FLOW v2.0](./docs/cockpit-v2-redesign/APP_FLOW.md) (AF-01 a AF-11) foi
substituída pela v2.1 e fica como histórico. Este arquivo não repete as duas: ele diz o que está implementado e aponta
para elas.

---

## 1. Onde o usuário entra

| Entrada | Como chega | Código |
|---|---|---|
| Navegador | Abre o `dist/` do Trunk. O gateway vem da meta `zylos-gateway-url` | `src/gateway_config.rs`, `index.html` |
| App desktop (Tauri v2) | Instala o NSIS (por usuário, sem admin) e abre o Zylos. O desktop sobe o gateway embutido (sidecar) e carrega o mesmo cockpit | `apps/zylos-desktop/src-tauri/src/gateway.rs`; TRACKRECORD 19.A1, 19.A3 |
| Pergunta rápida (desktop) | Atalho global `CmdOrCtrl+Shift+Space` (configurável; vazio desliga) ou item da bandeja | `src-tauri/src/atalhos.rs`, `config.rs`; cockpit `components/pergunta_rapida.rs` (montado com `?rapida`) |
| Notificação (desktop) | Clica "Ver detalhes", "Aprovar", "Negar" ou "Responder" | `src-tauri/src/notificacoes.rs` |
| Link `zylos://` (desktop) | Lista fechada: `chat`, `execucao`, `aprovacao`, `fluxo`, `instalar-persona` | `src-tauri/src/deep_link.rs`; o cockpit troca de aba em `src/app.rs` (`pedido_abrir`) |
| Bandeja (desktop) | "Abrir Zylos", "Aprovações pendentes (N)" com as 5 mais recentes, "Pergunta rápida", "Iniciar com o Windows", "Sair" (`CmdOrCtrl+Q`) | `src-tauri/src/bandeja.rs` |

A aba inicial é **Chat** (`app.rs`: `signal(Tab::Chat)`). O assistente inicial abre sozinho só na primeira vez sem
nenhum bot (`components/assistente_inicial.rs`, chave `zylos.assistente.feito` no `localStorage`).

## 2. Mapa de navegação

- **Cabeçalho** (`components/translucent_header.rs`): Chat, Inbox (com contador de pendentes) e Activity; no celular,
  barra inferior com as mesmas três.
- **Barra lateral** (`components/collapsible_sidebar.rs`): 6 grupos recolhíveis, com o estado guardado no
  `localStorage` (`zylos-sidebar-group-*`). CORE (4 abas), ORQUESTRAÇÃO (12), SEGURANÇA (5), COMUNICAÇÃO (5),
  FERRAMENTAS (7), CONFIGURAÇÃO (8). Inbox e Activity ficam só no cabeçalho. Rail de Spaces com atalho para Memória,
  Metas e DAG.
- **Paleta** `Ctrl/Cmd+K` (`components/command_palette.rs`).
- **Atalhos** (`src/tabs.rs::shortcut_for`, com testes): `Ctrl+K` paleta; `Ctrl+1..9` aba N de `Tab::ALL`;
  `Ctrl+Shift+A` aprovações (vale até digitando); `Ctrl+,` preferências; e só no desktop `Ctrl+N` (chat com foco no campo)
  e `F5` (recarregar). Com o foco num campo de texto, `Ctrl+K` e `Ctrl+1..9` não disparam.
- **Sem rotas de URL.** As rotas `/chat/:space/:thread`, `/inbox` etc. da v2.1 §2 **não existem**: o cockpit troca de
  aba por sinal (v2.1 §14 já registrava "Não feito").

Abas fora do pacote inicial são carregadas sob demanda do módulo WASM `extras` (`components/extra_host.rs`,
`src/bin/extras.rs`, ADR-011). O host tem três estados próprios: carregando (esqueleto), erro (com "Tentar novamente")
e pronto.

---

## 3. Telas principais

### 3.1 Shell (casca persistente)

- **Entrada:** qualquer aba. Ao montar: tema, toasts, i18n (pt-BR), SSE em `/api/v1/events`, Spaces, chat,
  assistente, e `GET /api/v1/health` (`app.rs::fetch_health`).
- **Ações:** trocar de aba (cabeçalho, barra lateral, paleta, atalhos); "Pular para o conteúdo" (skip-link).
- **Respostas:** o status do gateway no cabeçalho vem do health (Healthy / Degraded enquanto carrega / Disconnected).
  A barra de saúde (status, streams, versão) aparece só na aba Agentes.

| Estado | O que o código faz |
|---|---|
| Loading | 3 `skeleton-card` com `pulse` enquanto o health não responde |
| Empty | **GAP**: `DashboardState::Empty` existe, mas nenhum código o constrói (`#[allow(dead_code)]`) |
| Error | `error-banner role="alert"` "Conexão perdida: …" + botão de tentar de novo, que refaz o health. **Atenção:** o erro ocupa a área principal inteira, então nenhuma aba (nem o Chat) abre enquanto o health falha |
| Success | Conteúdo da aba ativa |
| Validation | Não se aplica |
| Disabled | **GAP**: `DashboardState::Disabled` só é desenhado, nunca construído. O texto ("System maintenance") está em inglês |

- **Saída/recuperação:** o botão de tentar de novo refaz o health. A reconexão do SSE fica em `streaming.rs`
  (`max_reconnect_attempts: 10`). Os tempos 1/2/4…30 s da v2.1 §3 são **[VERIFICAR]**.

### 3.2 Chat (aba inicial) — `components/chat_panel.rs`

- **Entrada:** aba Chat, `Ctrl+N` (desktop), notificação ou link `zylos://chat/<bot>`, fim do assistente inicial (bot
  escolhido e pergunta de exemplo no campo).
- **Ações:** escolher o bot (botões `aria-pressed`); escrever (Enter envia, Shift+Enter quebra a linha); soltar arquivos
  (`components/anexos.rs`, limite de 10 MB com aviso); decidir aprovações inline; abrir o computador inline.
- **Respostas:** execução ao vivo (`components/execucao_ao_vivo.rs`: texto, ferramentas). **Fontes da memória
  semântica (F22.7):** o evento `zylos.fontes` junta os trechos sem repetir e a resposta guardada termina com
  "Fontes: [1] …" (teste `fontes_aparecem_sem_repetir_e_ficam_na_resposta`, TRACKRECORD 22.7).

| Estado | O que o código faz |
|---|---|
| Loading | "Carregando os bots…" enquanto a lista carrega; "Pensando..." com três pontos enquanto o agente responde sem texto |
| Empty | Sem bots: "Nenhum bot configurado. Crie uma pasta com bot.toml e ALMA.md…". Sem bot escolhido: "Selecione um bot…". Conversa vazia: "Envie uma mensagem para começar" |
| Error | Falha ao ler os bots: "Não foi possível ler os bots do gateway: …". Falha na conversa: mensagem + "Tentar novamente". Falha ao guardar: faixa "Não foi possível guardar esta conversa no gateway. Ela some ao recarregar." |
| Success | Bolhas de usuário e agente (o agente aparece com o próprio nome), painel ao vivo e fontes |
| Validation | Parcial: "Enviar" fica desabilitado com o campo vazio. Anexo acima de 10 MB recebe aviso (`anexos.rs`). Sem mensagem inline de campo inválido (**GAP**) |
| Disabled | Campo e "Enviar" desabilitados durante a resposta; "Enviar" também enquanto há anexo subindo |

- **Saída:** "Tentar novamente" volta ao estado ativo. A conversa fica por (Space, bot) (v2.1 §14).

### 3.3 Aprovações: caixa única (F15) — `components/hitl_approval_panel.rs`

Uma só fila no gateway: `GET /api/v1/aprovacoes?estado=pendente`, `POST /api/v1/aprovacoes/:id/decidir`,
`POST /api/v1/aprovacoes/grupos/:hash/decidir` (TRACKRECORD 15.4 e 15.7, PRs #77 e #79). As rotas antigas
(`/approvals`, `/approvals/resolve`, `/approval/resolve`) respondem com `Deprecation` e `Link`. O mesmo cartão
(`InlineApprovalCard`) aparece em três lugares: na aba **Aprovações** (`HitlApprovalPanel`), no **Inbox**
(`InboxApprovals`) e **inline no Chat** (`InlineApprovals`). O painel do Sentinela e a Triagem também decidem pela rota
única (`sentinel_panel.rs`, `task_triage_panel.rs`).

- **Entrada:** aba Aprovações (grupo SEGURANÇA), `Ctrl+Shift+A`, notificação ou bandeja do desktop, link
  `zylos://aprovacao/<id>`.
- **Ações:** Recusar (com motivo opcional), Permitir uma vez, Sempre permitir (com confirmação inline; desabilitado para
  risco alto: "Indisponível para risco alto"), revogar regra.
- **Respostas:** o cartão sai da lista e vira recibo no `localStorage`. O SSE (`approvals_tick`) recarrega a lista sem
  piscar. O toast "Aprovação expirou" vem do evento `ApprovalTimeout` (15.6).

| Estado | O que o código faz |
|---|---|
| Loading | 2 `skeleton-card`, só na primeira carga |
| Empty | "Nenhuma aprovação pendente" + explicação |
| Error | `error-banner` "Erro ao carregar aprovações: …" + "Tentar novamente". No cartão, "Falha ao resolver: …". 401/403 viram a mensagem de login de admin (`auth::approval_error`). **GAP:** 409 (já decidido) e 410 (expirado) aparecem só como "O gateway respondeu HTTP 409/410." (`ui_error::user_message`) |
| Success | Métrica de pendentes, cartões e recibos |
| Validation | **GAP**: o motivo da recusa é opcional e não é validado |
| Disabled | "Sempre permitir" desabilitado para risco alto; cartão em `Resolving` enquanto decide; "Aprovar os N" desabilitado durante o envio |

- **(planejado)** 15.8 "Aprovação fora do cockpit" ⬜. Aceite do F15 ainda aberto: contador de pendentes igual no
  cockpit, CLI e desktop (TRACKRECORD).

### 3.4 Inbox — `components/inbox_panel.rs::InboxPanel`

- **Entrada:** aba Inbox no cabeçalho (o contador mostra os pendentes).
- **Ações:** decidir cada cartão; **"Aprovar os N"** para pedidos iguais (mesmo `hash_equivalencia`, F15.7).
- **Respostas:** agrupa por bot (`section aria-label="Pendências de <bot>"`) e filtra pelo Space ativo.

| Estado | O que o código faz |
|---|---|
| Loading | 1 `skeleton-card` até a primeira resposta |
| Empty | "Nada esperando por você" |
| Error | "Não foi possível carregar o Inbox: …" + "Tentar novamente"; falha do lote aparece ao lado do botão |
| Success | Grupos por bot, lotes de iguais e cartões |
| Validation | Não se aplica |
| Disabled | "Aprovar os N" desabilitado durante o envio |

### 3.5 Activity — `components/inbox_panel.rs::ActivityPanel`

- **Ações:** filtro Tudo / Aprovações / Alertas e erros (`aria-pressed`); "Revogar regra" nas linhas resolvidas por
  regra (`/approvals/handled`).

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | "Nenhuma decisão ainda…", "Nada ainda. Quando uma regra Sempre permitir liberar um pedido…", "Sem atividade ainda…" |
| Error | Texto `muted` "Não foi possível carregar: …" (sem botão de tentar de novo) |
| Success | Recibos de 7 dias e avisos do SSE **desta sessão**, guardados só em memória (v2.1 §11) |
| Validation | Não se aplica |
| Disabled | **GAP** |

### 3.6 Execuções — `components/linha_do_tempo.rs::PainelExecucoes`

- **Ações:** "Atualizar"; escolher uma execução; bifurcar a partir de um passo com mensagem opcional
  (`POST /api/v1/execucoes/:id/bifurcar`).
- **Respostas:** custo de 7 dias por bot; linha do tempo de passos; origem "Bifurcada de … no passo N"; selos de
  egress, injeção e hash da evidência (TRACKRECORD 14.8).

| Estado | O que o código faz |
|---|---|
| Loading | **GAP**: enquanto carrega, aparece "Nenhuma execução ainda." |
| Empty | "Nenhuma execução ainda." |
| Error | `error-banner role="status"` com a falha; erro da execução em `error-banner` |
| Success | Lista + linha do tempo |
| Validation | **GAP** |
| Disabled | **GAP** |

### 3.7 Documentos (memória semântica, F22) — `components/documentos_panel.rs`

- **Ações:** escolher a coleção; indexar (nome + texto); importar um rastreamento; reindexar ("Refaz os vetores com o
  modelo de embeddings atual"); buscar ("Pergunte aos documentos").
- **Respostas:** resultados com origem e "como veio" (palavras e/ou significado); lista com nº de pedaços. Coleção
  inexistente cai na primeira (`colecao_que_nao_existe_cai_na_primeira`; aceite do F22).

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** [VERIFICAR] |
| Empty | Coleção padrão ainda inexistente não é pedida (evita o 404); lista vazia [VERIFICAR texto] |
| Error | `div class="alert alert-error" role="alert"`. As classes `.alert` e `.alert-error` **não existem no CSS** (ver [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) §6) |
| Success | Aviso `role="status"` e resultados |
| Validation | **GAP** (nome e texto vazios não são barrados na tela) [VERIFICAR] |
| Disabled | **GAP** |

### 3.8 Preferências (F19.C2) — `components/preferencias.rs`

- **Entrada:** aba Preferências (grupo CONFIGURAÇÃO), `Ctrl+,`, menu do macOS.
- **Seções no navegador e no desktop:** Assistente inicial, Aparência e idioma, Provedores e chaves, Modelo padrão,
  Busca na web, Execução de código, Privacidade.
- **Só no desktop** (`nativo::no_desktop()`): Pergunta rápida, Notificações, Inicialização, Chaves no cofre do
  sistema, Pastas de trabalho dos bots, **Controle do computador** (19.G3), Gateway, Pasta de dados, Atualizações e
  Ajuda (Gerar diagnóstico).

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** na maioria das seções; o atualizador mostra a fase (`procurando`, `baixando`, `pronta`) |
| Empty | Listas vazias de chaves e pastas [VERIFICAR texto] |
| Error | Mensagens `role="status"` ou `role="alert"` em `var(--err)` |
| Success | "salvo"; "salvo; feche e abra o Zylos para trocar de gateway"; "Pronto: <caminho>" do diagnóstico |
| Validation | Atalho inválido: "atalho inválido: …", conferido antes de gravar |
| Disabled | Botões desabilitados durante o envio (`ocupado`, `movendo`, `gerando`); "Procurar agora" desabilitado em `desligado`, `procurando`, `baixando` e `pronta` |

### 3.9 Assistente inicial (F19.C1) — `components/assistente_inicial.rs`

- **Passos:** Boas-vindas, Provedor de modelos, Modelo padrão, Execução de código, Busca na web, Primeiro bot,
  Neste computador (só no desktop) e Primeira pergunta. "Pular" a qualquer hora; reabre pelas Preferências.
- **Validation/Disabled:** `pode_avancar` bloqueia "avançar" sem provedor testado, sem modelo ou sem bot criado.
- **Saída:** vai para o Chat com o bot recém-criado e a pergunta de exemplo no campo.
- **Loading / Empty / Error:** o "Testar" chama `GET /provedores/:nome/modelos` e mostra o erro do gateway
  (TRACKRECORD 19.C1). O estado de carregamento do teste é **[VERIFICAR]**.

### 3.10 Paleta de comandos — `components/command_palette.rs`

`role` de diálogo (`aria-modal="true"`), "Buscar telas, agentes, comandos...", Esc fecha. Empty: "Nenhum resultado
encontrado". Loading, Error, Validation e Disabled: não se aplicam.

### 3.11 Logs — `components/logs_do_app.rs` + `LiveEventFeed`

A aba Logs mostra "Logs do app" (desktop: `ler_logs`, até 5.000 linhas mascaradas, TRACKRECORD 19.E4) e o feed ao vivo
do SSE. Error: `role="alert"`. Loading, Empty e Disabled: **[VERIFICAR]**.

---

## 4. Telas próprias do app desktop (F19)

| Tela | Código | Estados |
|---|---|---|
| **Partida** (antes do cockpit) | `apps/zylos-cockpit/src/nativo.rs::PartidaDesktop` (`Tela::Iniciando / Cockpit / Erro`) | Loading: "Iniciando o Zylos…" (`role="status"`, mensagem "tentando de novo…"). Error: causa, fim do log, "Tentar de novo" (desabilitado enquanto tenta) e "Abrir pasta de logs" (`role="alert"`). Success: cockpit. Empty e Validation: não se aplicam. Testes de transição em `nativo.rs` |
| **Pergunta rápida** | `components/pergunta_rapida.rs`; janela `rapida` sem borda, sempre na frente | Empty: "Pergunte algo e aperte Enter". Error: `error-banner role="status"`. Success: resposta final (`data-teste="final"`). Disabled: "Abrir no Zylos" até haver pergunta enviada. Loading: **[VERIFICAR]**. Esc ou perder o foco esconde a janela |
| **Bandeja** | `src-tauri/src/bandeja.rs` | 3 ícones (ok, trabalhando, atenção); a dica e o menu trazem o nº de pedidos. E2E pelo D-Bus em TRACKRECORD 19.B1 |
| **Notificações** | `src-tauri/src/notificacoes.rs` | Aprovação: Aprovar, Negar e Ver detalhes. Com `alto_risco` só aparecem Ver detalhes e Negar. Também pergunta do agente (Responder), concluída (só com a janela fora de foco por 20 s ou mais), falha e "não perturbe" |
| **Barra do modo assistido** (19.G2) | `apps/zylos-cockpit/barra.html` (sem script) | "O agente está controlando seu computador. Esc para parar" + botão "Parar". Aparece enquanto houve ação nos últimos 20 s. Esc global para todas as sessões e cancela a execução |
| **Controle do computador** (19.G) | `src-tauri/src/computador/{regras,maquina}.rs`; seção nas Preferências | Desligado de fábrica (`regras.rs`: `ligado: false`); apps permitidos por bot; títulos bloqueados (senhas, bancos, Pix); nada de digitar em telas de login. Ferramentas `computador.*` pedem aprovação por padrão (TRACKRECORD 19.G1 a 19.G3) |

## 5. Demais abas: matriz de estados (inventário parcial)

Fonte: marcadores encontrados no código de cada componente em 2026-12-01 (classes `skeleton`, `empty-state`,
`error-banner` e `role="alert"`, atributo `disabled`, textos "Carregando" e "Nenhum"). Achar um marcador **não prova**
que o estado aparece certo na tela: a prova por aba é o teste de navegador do F23.4 **(planejado)**. "—" = **GAP**
(nenhum marcador). Validation só conta em abas com formulário.

| Aba (`Tab`) | Componente | Loading | Empty | Error | Disabled | Observação |
|---|---|---|---|---|---|---|
| Agents | `agents_panel.rs` | ✓ | ✓ | ✓ | — | |
| Tasks | `tasks_dag.rs` | ✓ | ✓ | ✓ | ✓ | |
| Memory | `memory_timeline.rs` | ✓ | ✓ | ✓ | ✓ | por Space (`SpaceScopedHost`) |
| Goals | `goals_panel.rs` | ✓ | ✓ | ✓ | — | |
| Personalities | `personalities_panel.rs` | ✓ | ✓ | ✓ | — | casca conhecida: "requer endpoint dedicado (Sprint 6.2.7)" (linha 74; F23.2 planejado) |
| SwarmDag | `swarm_dag_panel.rs` | ✓ | ✓ | ✓ | — | |
| Sentinel | `sentinel_panel.rs` | ✓ | ✓ | ✓ | — | decide pela rota única (F15.4) |
| EvidenceLedger | `evidence_ledger_panel.rs` | ✓ | ✓ | ✓ | — | 14.8 🟡: falta a conferência visual |
| Skills | `benchmarks.rs::BenchmarkPanel` | — | ✓ | — | ✓ | casca conhecida: a aba "Skills" mostra benchmarks (F23.2 planejado) |
| Logs | ver §3.11 | | | | | |
| Soar | `soar_dashboard.rs` | — | ✓ | ✓ | — | dados inventados segundo o PLANO-100 §F23.1; SOAR real é o F21 ⬜ |
| Security | `security_panel.rs` | ✓ | — | — | — | |
| Awareness | `agent_awareness_panel.rs` | ✓ | ✓ | — | — | |
| SkillEvolution | `skill_evolution_panel.rs` | ✓ | ✓ | — | — | |
| EmployeeGovernance | `employee_governance_panel.rs` | ✓ | — | — | — | |
| TaskTriage | `task_triage_panel.rs` | ✓ | ✓ | ✓ | — | lê `/aprovacoes?estado=pendente` |
| Threads | `thread_manager.rs` | ✓ | ✓ | ✓ | — | por Space |
| Subagents | `subagent_status_cards.rs` | ✓ | ✓ | ✓ | — | |
| Files | `file_manager.rs` | ✓ | ✓ | ✓ | — | |
| Voice | `voice_panel.rs` | — | ✓ | ✓ | ✓ | |
| Reactions | `emoji_reactions.rs` | — | — | ✓ | — | experimental (F23.3 planejado) |
| Avatars | `agent_avatars.rs` | ✓ | ✓ | ✓ | — | usa `--role-*`, que não estão definidos (ver DESIGN_SYSTEM §6) |
| Skins | `skin_themes.rs` | — | — | — | — | nenhum marcador |
| Fleet | `fleet_auditor.rs` | ✓ | ✓ | ✓ | — | |
| Federation | `federation_dashboard.rs` | ✓ | ✓ | ✓ | — | |
| Channels | `channel_panel.rs` | ✓ | ✓ | ✓ | — | |
| PhoneRelay | `phone_relay_panel.rs` + `vnc_canvas.rs` | ✓ | ✓ | ✓ | — | |
| Integrations | `integrations_panel.rs` | — | — | — | ✓ | |
| SwarmTopology | `swarm_topology_panel.rs` | ✓ | — | — | — | |
| SkillEditor | `skill_editor_panel.rs` | ✓ | ✓ | — | — | tem formulário: validação [VERIFICAR] |
| Analytics | `analytics_panel.rs` | ✓ | ✓ | ✓ | — | |
| Collab | `collab_panel.rs` | — | ✓ | — | — | experimental |
| Avaliacoes | `avaliacoes_panel.rs` | — | ✓ | ✓ | — | |
| Rastreios | `rastreios_panel.rs` | — | ✓ | ✓ | — | |
| Fluxos | `fluxos_panel.rs` | — | ✓ | ✓ | ✓ | cores fora dos tokens (DESIGN_SYSTEM §6) |
| Empresas | `empresas_panel.rs` | — | ✓ | ✓ | ✓ | |

Success, em todas: o painel com dados. Validation: **GAP** em todas, salvo as já citadas.

## 6. Jornadas principais (o que funciona hoje)

1. **Primeira vez no desktop:** instalar → partida → assistente (provedor, modelo, bot) → Chat com a pergunta de
   exemplo → resposta em streaming. O E2E do app instalado cobre a jornada no Windows x64 e ARM64
   (`apps/zylos-desktop/e2e`, `desktop-e2e.yml`; TRACKRECORD 19.F2 e 19.E8). O aceite do F19 ainda está aberto.
2. **Aprovação:** agente pede → cartão no Chat, Inbox e aba Aprovações, notificação e bandeja no desktop → decidir →
   a execução retoma ou recebe a recusa; com prazo, expira em "negado por tempo" (F15.6).
3. **Pergunta com fontes:** Documentos (indexar) → Chat → resposta com "Fontes: [1] …" (F22.7).
4. **Controle do computador:** ligar nas Preferências → liberar `computador.*` no `bot.toml` → cada ação pede
   aprovação → barra vermelha com Esc para parar (19.G).
5. **Execução e bifurcação:** Execuções → abrir → bifurcar de um passo.

## 7. Recuperação de erros

| Falha | Comportamento no código |
|---|---|
| Health falha | Banner com tentar de novo; a área principal fica bloqueada (§3.1) |
| SSE cai | Reconexão em `streaming.rs` (até 10 tentativas); o painel do desktop reconecta de 1 a 10 s e trata 45 s de silêncio como conexão morta (`src-tauri/src/eventos.rs`, 19.B2) |
| Gateway embutido cai (desktop) | Reinício 1/2/4/8/30 s e aviso depois de 3 quedas (19.A3 🟡); E2E mata o gateway no meio de uma execução e confere a retomada (19.F4) |
| Versão nova não sobe (desktop) | Volta a cópia dos bancos (`backups/antes-de-<versão>-*`) e a tela de erro diz qual versão rodou (19.E2) |
| Erro técnico (stack WASM/JS) | `ui_error::report` mostra uma frase curta; o detalhe vai para o console |
| Sessão expirada / login | **GAP**: 401/403 mostram "Acesso negado. Faça login."; não há tela de login no fluxo principal (`auth_login.rs` existe, uso [VERIFICAR]) |

## 8. Acessibilidade (o que existe)

Skip-link "Pular para o conteúdo"; `role="main"`; `aria-live` no status do cabeçalho; `role="tablist"` e
`aria-selected` nas abas; `aria-label` nos botões do cartão de aprovação; `:focus-visible` global;
`prefers-reduced-motion`, `prefers-reduced-transparency` e `prefers-contrast` no CSS. Auditoria com axe-core por aba:
F23.6 **(planejado)**. Detalhes em [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) §7.

## Referências

- [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [TESTING.md](./TESTING.md) · [EVALUATION.md](./EVALUATION.md) · [PRD.md](./PRD.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)
- [docs/cockpit-v2-redesign/APP_FLOW_v2.1.md](./docs/cockpit-v2-redesign/APP_FLOW_v2.1.md) (spec em uso) · [APP_FLOW.md v2.0](./docs/cockpit-v2-redesign/APP_FLOW.md) (histórico)
- [docs/TRACKRECORD.md](./docs/TRACKRECORD.md) (F15, F19, F22, F23) · [docs/PLANO-100.md](./docs/PLANO-100.md) §F23
- [apps/zylos-desktop/README.md](./apps/zylos-desktop/README.md)
