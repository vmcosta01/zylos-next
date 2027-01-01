Atualizado em 2027-01-01 · base aed44e66

# APP_FLOW — Zylos-Next (cockpit web + app desktop)

Conceito #18 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md). Este arquivo descreve **o que o código faz hoje**:
cada tela tem entrada, ações, respostas, os 6 estados obrigatórios e saída/recuperação. Quando o código não define um
estado, a célula diz **GAP**. Quando não foi conferido no código, diz **[VERIFICAR]**. O que existe só como plano está
marcado **(planejado)**.

**Por que reescrito.** A versão de 2026-11-05 descrevia telas que o código não tem: React, react-flow, react-virtuoso,
modal "Create Agent", rota `/api/v1/dashboard/stream` e "Skills Registry Browser". O cockpit é Leptos/WASM, navega por
estado (sem rotas de URL) e tem 49 abas (`apps/zylos-cockpit/src/tabs.rs`, `Tab::ALL`).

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

- **Barra lateral** (`components/collapsible_sidebar.rs`): "Nova conversa", "Buscar", os atalhos Chat, Caixa de
  entrada, Projetos, Agentes e Evolução, as conversas por agente e as 7 áreas de `tabs::Area`, que abrem ali mesmo:
  Conversar (6 abas), Agentes (7), Trabalho (11), Conhecimento (11), Qualidade (4), Governança (5) e Sistema (5).
  O que foi aberto ou recolhido fica no `localStorage`. As abas experimentais só aparecem no "Modo avançado".
- **Cabeçalho** (`components/translucent_header.rs`): situação do gateway, tema e entrada na conta. Na tela estreita, a
  barra de baixo tem Chat, Caixa de entrada, Atividade e o celular, e a lateral abre por um botão.
- **Paleta** `Ctrl/Cmd+K` (`components/command_palette.rs`).
- **Atalhos** (`src/tabs.rs::shortcut_for`, com testes): `Ctrl+K` paleta; `Ctrl+1..9` aba N de `Tab::ALL`;
  `Ctrl+Shift+A` aprovações (vale até digitando); `Ctrl+,` preferências; `Ctrl+/` todos os atalhos; e só no desktop `Ctrl+N` (chat com foco no campo)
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

- **Entrada:** aba Aprovações (área Trabalho), `Ctrl+Shift+A`, notificação ou bandeja do desktop, link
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

- **Fora do cockpit** (15.8): a mesma fila se decide pela CLI e, com a conta vinculada por código, pelo Telegram.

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

### 3.12 Caderno — `components/caderno_panel.rs::PainelCaderno`

- **Entrada:** aba Caderno na barra lateral. No celular, só aparece `CadernoNoCelular`, com `Anotar` e o aviso "As páginas e a caixa de entrada ficam no caderno do PC."
- **Ações:** "Nova nota" cria nota com título "Nota de DD-MM-AAAA HHhMM"; "Mostrar mais" carrega mais 50 notas; busca com espera de 300 ms; filtro por etiqueta com `aria-pressed`; cliente com lista de sugestões. Na nota aberta: renomear, mover de caderno, etiquetas, "Fixar no topo" ou "Desafixar", "Apagar" com "Desfazer", "Voltar às notas", "Ver no mapa", "Voltar a este texto" em "Textos anteriores", "Ler" e "Escrever", "Ligar a outra nota", "Anexar arquivo", botões "Título", "Negrito", "Lista" e "Tarefa". Ctrl+B ou Cmd+B aplica negrito. Digitação guarda rascunho no navegador e envia ao servidor 800 ms depois da última tecla; falha tenta de novo a cada 5 s. Ao abrir, rascunhos de outras notas são enviados ao servidor. Ao importar espaços, aviso "N notas dos Espaços vieram para o caderno."
- **Respostas:** lista de notas com título, cliente, caderno, trecho e "📌 " nas fixadas; aviso de apagamento "«{}» foi apagada." com "Desfazer"; aviso de juntar ou separar com "Desfazer" e "Fechar"; aviso de conflito "Esta nota mudou em outro lugar. O que você escreveu ficou nesta cópia." com "Ver a outra"; estado de gravação "Salvo", "Salvando…" ou a mensagem de falha. Erros de gravação: "Sem conexão com o zylos. O texto está guardado neste aparelho." ou "{erro} O texto está guardado neste aparelho." Erro de apagar: "Não deu para apagar. Abra a nota de novo e tente outra vez." Erro de arquivo: "Não deu para ler o arquivo." e "O arquivo não está mais no caderno." Sem nota aberta: "Escolha uma nota ou comece uma nova."

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | "Nenhuma nota ainda. Clique em Nova nota e comece a escrever." ou "Nada encontrado."; sem nota aberta, "Escolha uma nota ou comece uma nova." |
| Error | Aviso com botão "Fechar" para erros de lista e de ações; "Não deu para apagar. Abra a nota de novo e tente outra vez." para apagar; "Não deu para ler o arquivo." para arquivo |
| Success | Lista de notas com busca, etiquetas e "Mostrar mais"; editor com título, campos, botões de formatação, leitura, anexos, ligações "Cita:" e "Citada em:", "Ver no mapa" e "Textos anteriores" |
| Validation | **GAP** |
| Disabled | **GAP** |

### 3.13 Painel do dia — `components/painel_dia.rs::PainelDia`

- **Entrada:** tela do painel do dia. O cabeçalho mostra "Painel do dia" e a data de hoje do gateway.
- **Ações:** "Atualizar agora" consulta o Diário. Cada item tem botões por bloco: "Concluir", "Desfazer a conferência", "Marcar como vista" e "Reabrir". Em sugerido e chegou, "Conferi, gravar este prazo" com o campo "Vence em", menos nos cancelados. "Guardar a certidão" ou "Baixar a certidão" quando `pode_certidao`. "Não avisar deste processo" nos parados. "Escrever rascunho para o cliente" com a escolha "Escolha o bot". "Guardar" na configuração da OAB.
- **Respostas:** mostra "Fontes consultadas" e os blocos "Prazos conferidos", "Prazos sugeridos, ainda não conferidos", "Já vencidos quando chegaram, para conferir se o ato foi cumprido", "Chegou", "Processos parados" e "Concluídos". Item sugerido tem o selo "Sugestão, confira". Aviso ao cliente mostra "Rascunho de aviso ao cliente" com "Copiar". A configuração mostra "OAB consultada no Diário".

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | "Nada a fazer hoje. Todas as fontes responderam." quando `nada_a_fazer`. "A lista está vazia, mas nem todas as fontes responderam hoje. Não dá para dizer que não há nada a fazer." quando as listas estão vazias. |
| Error | Falha em `role="alert"` na classe `error-banner`. |
| Success | Blocos em ordem fixa: conferidos, sugeridos, vencidos, chegou, parados e concluídos. "Fontes consultadas" com "última consulta boa: …" ou "nenhuma consulta boa ainda". "Processos não consultados pelo número: {n}" com "não consultado: {motivo}". |
| Validation | **GAP** |
| Disabled | "Atualizar agora" desabilitado durante ação ou atualização. Botões de ação desabilitados durante ação. "Escrever rascunho para o cliente" desabilitado sem bot escolhido. "Conferi, gravar este prazo" desabilitado sem data. |

### 3.14 Protocolos — `components/protocolos_panel.rs::PainelProtocolos`

- **Entrada:** aba Protocolos. A lista carrega ao abrir a aba.
- **Ações:** "Atualizar" recarrega a lista e os limites. "Novo protocolo" abre o formulário de criação. Clicar num item abre o protocolo. No protocolo aberto: juntar arquivo, subir, descer e retirar arquivos; "Conferi"; "Já assinei e enviei no PJe"; "Está lá" e "Protocolar de novo" quando não confirmado; enviar recibo em PDF; "Confirmar limites" na seção de limites.
- **Respostas:** lista com número, representado, situação e prazo. O detalhe mostra arquivos, conferência, roteiro, protocolado e histórico. A seção "Limites do tribunal" mostra os campos de tamanho em MB.

| Estado | O que o código faz |
|---|---|
| Loading | "Carregando limites…" na seção de limites; o restante não tem indicador próprio |
| Empty | **GAP** |
| Error | Erro da lista e do detalhe aparece em `error-banner`; erro de validação do formulário também aparece em `error-banner`; erro de download aparece em `error-banner` |
| Success | Lista atualizada e detalhe aberto com os dados do gateway |
| Validation | "Informe o número do processo."; "Informe quem é representado."; "Petição: informe um tamanho em MB entre 0 e 100."; "Anexo: informe um tamanho em MB entre 0 e 100."; "Áudio: informe um tamanho em MB entre 0 e 100."; "Vídeo: informe um tamanho em MB entre 0 e 100." |
| Disabled | Botões e campos ficam desabilitados enquanto `ocupado` é verdadeiro; "Está lá" também fica desabilitado com observação vazia; "Conferi" fica desabilitado quando há achado que impede e o motivo está vazio |

### 3.15 Aviso de não confirmado — `components/protocolos_aviso.rs::AvisoNaoConfirmado`

- **Entrada:** aviso global, fora da aba. Aparece quando há petição com situação "nao_confirmado".
- **Ações:** "Abrir Protocolos" pede a abertura da aba Protocolos.
- **Respostas:** lista número e representado, com texto de prazo quando houver. O aviso some quando a lista fica vazia.

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | O aviso não aparece |
| Error | Falha de rede deixa o aviso como estava; erro 403 esconde o aviso |
| Success | "Envio não confirmado no PJe. Confira no processo se a petição está lá." com a lista de pendentes |
| Validation | Não se aplica |
| Disabled | **GAP** |

### 3.16 Evolução — `components/evolucao_panel.rs::PainelEvolucao`

- **Entrada:** aba Evolução na barra lateral.
- **Ações:** "Atualizar" recarrega resumo, propostas, histórico e vetos. "Aprovar" e "Rejeitar" decidem cada proposta pendente. "Desfazer" desfaz uma mudança que o zylos fez sozinho, ou todas as de hoje. "Pode propor de novo" retira uma ideia recusada. "Recusar uma ideia" grava uma nova ideia recusada. A tela também mostra "Qualidade das mudanças" e "Edição sem estragar o resto" quando o resumo traz notas ou medidas.
- **Respostas:** resumo do dia com gasto e teto, propostas pendentes, ideias recusadas, histórico do conhecimento e avisos de ação.

| Estado | O que o código faz |
|---|---|
| Loading | 1 `skeleton-card` enquanto o resumo carrega |
| Empty | "Nenhuma proposta pendente.", "Nenhuma ideia recusada.", "Nada ainda." |
| Error | "Tentar novamente" no resumo; aviso `muted` com a falha de proposta, veto ou desfazer |
| Success | Resumo do dia, propostas pendentes, ideias recusadas, histórico e notas de qualidade |
| Validation | Não se aplica |
| Disabled | "Desfazer tudo que mudou sozinho hoje" desabilitado quando não há mudanças sozinhas hoje |

### 3.17 Tokens e cofre — `components/tokens_panel.rs::PainelTokens`

- **Entrada:** aba Tokens na barra lateral.
- **Ações:** "Criar token" com nome, validade em dias e "Só leitura". "Revogar" invalida um token. "Guardar" grava uma chave no cofre. "Apagar" remove uma chave. "Vincular Telegram" gera um código. "Desvincular" remove um vínculo.
- **Respostas:** lista de tokens com nome, dono, escopos e validade, lista de chaves do cofre só com nomes, código de vínculo e avisos de ação.

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | **GAP** |
| Error | Aviso `erro` com a falha de tokens, cofre ou vínculos |
| Success | Tokens, chaves do cofre, código de vínculo e vínculos listados |
| Validation | "Dê um nome ao token (por exemplo, cli do notebook)." e "Nome (como OPENAI_API_KEY) e valor." |
| Disabled | **GAP** |

### 3.18 Grafos (viagem no tempo) — `components/grafos_panel.rs::PainelGrafos`

- **Entrada:** lista de grafos em `/api/v1/grafos`; botão "Atualizar".
- **Ações:** abrir um grafo; "Novo grafo" com nome e JSON; "Criar"; "Rodar" com entrada em JSON e thread opcional; "Responder e seguir"; "Seguir daqui sem mudar"; "Salvar a edição e seguir"; "Cancelar" enquanto roda; escolher um checkpoint na "Linha do tempo (checkpoints)" para ver o estado e editar.
- **Respostas:** mostra o grafo com o número de nós; lista as threads, com "⏸" quando há interrupção; mostra o estado atual, o passo e os próximos; os checkpoints aparecem em árvore, com "ramo" quando a profundidade é maior que zero.

| Estado | O que o código faz |
|---|---|
| Loading | **GAP** |
| Empty | **GAP** |
| Error | Texto `error-banner` com a falha; "JSON do grafo inválido: …", "JSON inválido: …", "nada mudou", "o estado é um objeto JSON", "entrada: JSON inválido: …", "entrada: um objeto com os campos do estado", "o servidor não devolveu o checkpoint" |
| Success | Lista de grafos, threads, estado atual e linha do tempo de checkpoints |
| Validation | Não se aplica |
| Disabled | **GAP** |

## 4. Telas próprias do app desktop (F19)

| Tela | Código | Estados |
|---|---|---|
| **Partida** (antes do cockpit) | `apps/zylos-cockpit/src/nativo.rs::PartidaDesktop` (`Tela::Iniciando / Cockpit / Erro`) | Loading: "Iniciando o Zylos…" (`role="status"`, mensagem "tentando de novo…"). Error: causa, fim do log, "Tentar de novo" (desabilitado enquanto tenta) e "Abrir pasta de logs" (`role="alert"`). Success: cockpit. Empty e Validation: não se aplicam. Testes de transição em `nativo.rs` |
| **Pergunta rápida** | `components/pergunta_rapida.rs`; janela `rapida` sem borda, sempre na frente | Empty: "Pergunte algo e aperte Enter". Error: `error-banner role="status"`. Success: resposta final (`data-teste="final"`). Disabled: "Abrir no Zylos" até haver pergunta enviada. Loading: **[VERIFICAR]**. Esc ou perder o foco esconde a janela |
| **Bandeja** | `src-tauri/src/bandeja.rs` | 3 ícones (ok, trabalhando, atenção); a dica e o menu trazem o nº de pedidos. E2E pelo D-Bus em TRACKRECORD 19.B1 |
| **Notificações** | `src-tauri/src/notificacoes.rs` | Aprovação: Aprovar, Negar e Ver detalhes. Com `alto_risco` só aparecem Ver detalhes e Negar. Também pergunta do agente (Responder), concluída (só com a janela fora de foco por 20 s ou mais), falha e "não perturbe" |
| **Barra do modo assistido** (19.G2) | `apps/zylos-cockpit/barra.html` (sem script) | "O agente está controlando seu computador. Esc para parar" + botão "Parar". Aparece enquanto houve ação nos últimos 20 s. Esc global para todas as sessões e cancela a execução |
| **Controle do computador** (19.G) | `src-tauri/src/computador/{regras,maquina}.rs`; seção nas Preferências | Desligado de fábrica (`regras.rs`: `ligado: false`); apps permitidos por bot; títulos bloqueados (senhas, bancos, Pix); nada de digitar em telas de login. Ferramentas `computador.*` pedem aprovação por padrão (TRACKRECORD 19.G1 a 19.G3) |

## 5. Demais abas: matriz de estados

Fonte: marcadores no código do componente principal de cada aba em 2027-01-01 (`skeleton` ou "Carregando";
`empty-state`, "Nenhum" ou "Nada"; `error-banner` ou `role="alert"`; `disabled`). "—" quer dizer que nenhum marcador foi
achado, e não que o estado falta com certeza: o componente pode usar outro que o tem. Achar um marcador também **não
prova** que o estado aparece certo na tela. O que é provado: o teste de navegador (F23.4) abre todas as abas no CI, sem
erro no console nem requisição com falha, e confere a acessibilidade. As rotas que cada aba chama estão em
[docs/cockpit-abas.md](./docs/cockpit-abas.md), gerado pelo mesmo teste.

| Aba (`Tab`) | Componente | Loading | Empty | Error | Disabled |
|---|---|---|---|---|---|
| Agentes (`Agents`) | `agents_panel.rs` | ✓ | ✓ | ✓ | — |
| Tarefas (`Tasks`) | `tasks_dag.rs` | ✓ | ✓ | ✓ | — |
| Memória (`Memory`) | `memory_timeline.rs` + `memoria_bots.rs` | ✓ | ✓ | ✓ | ✓ |
| Metas (`Goals`) | `goals_panel.rs` + `plano_forte.rs` + `conselho.rs` | ✓ | ✓ | ✓ | ✓ |
| Personalidades (`Personalities`) | `personalities_panel.rs` | ✓ | ✓ | ✓ | — |
| DAG do Swarm (`SwarmDag`) | `swarm_dag_panel.rs` | ✓ | ✓ | ✓ | — |
| Sentinela (`Sentinel`) | `sentinel_panel.rs` + `fila_rastro.rs` | ✓ | ✓ | ✓ | — |
| Livro de Evidências (`EvidenceLedger`) | `evidence_ledger_panel.rs` | ✓ | ✓ | ✓ | — |
| Skills (`Skills`) | `skills_panel.rs` | ✓ | ✓ | ✓ | — |
| SOAR (`Soar`) | `soar_dashboard.rs` | ✓ | ✓ | — | — |
| Segurança (`Security`) | `security_panel.rs` | ✓ | — | — | — |
| Consciência (`Awareness`) | `agent_awareness_panel.rs` | ✓ | ✓ | — | — |
| Evolução de Skills (`SkillEvolution`) | `skill_evolution_panel.rs` | ✓ | — | — | — |
| Governança (`EmployeeGovernance`) | `employee_governance_panel.rs` | ✓ | — | — | — |
| Triagem (`TaskTriage`) | `task_triage_panel.rs` | ✓ | ✓ | — | — |
| Threads (`Threads`) | `thread_manager.rs` | ✓ | ✓ | ✓ | — |
| Subagentes (`Subagents`) | `subagent_status_cards.rs` + `terminais.rs` | ✓ | ✓ | ✓ | ✓ |
| Arquivos (`Files`) | `file_manager.rs` | ✓ | ✓ | ✓ | — |
| Voz (`Voice`) | `voice_panel.rs` | — | ✓ | ✓ | ✓ |
| Reações (`Reactions`) | `channel_panel.rs` | ✓ | ✓ | ✓ | — |
| Avatares (`Avatars`) | `agent_avatars.rs` | ✓ | ✓ | ✓ | — |
| Temas (`Skins`) | `skin_themes.rs` | — | — | — | — |
| Frota (`Fleet`) | `fleet_auditor.rs` | ✓ | ✓ | ✓ | — |
| Federação (`Federation`) | `federation_dashboard.rs` | — | ✓ | ✓ | — |
| Canais (`Channels`) | `channel_panel.rs` | ✓ | ✓ | ✓ | — |
| Celular (`PhoneRelay`) | `phone_relay_panel.rs` | ✓ | ✓ | ✓ | ✓ |
| Integrações (`Integrations`) | `conectores_painel.rs` + `integrations_panel.rs` + `composio_painel.rs` + `openapi_panel.rs` | — | ✓ | ✓ | ✓ |
| Topologia Swarm (`SwarmTopology`) | `swarm_topology_panel.rs` | ✓ | — | — | — |
| Editor de Skills (`SkillEditor`) | `skill_editor_panel.rs` | ✓ | — | — | — |
| Analytics (`Analytics`) | `analytics_panel.rs` | ✓ | ✓ | ✓ | — |
| Colaboração (`Collab`) | `collab_panel.rs` | — | — | — | — |
| Avaliações (`Avaliacoes`) | `avaliacoes_panel.rs` | — | — | ✓ | — |
| Rastreamentos (`Rastreios`) | `rastreios_panel.rs` | — | — | ✓ | — |
| Fluxos (`Fluxos`) | `fluxos_panel.rs` | — | — | ✓ | ✓ |
| Projetos (`Empresas`) | `projetos_panel.rs` | — | ✓ | ✓ | ✓ |

Success, em todas: o painel com dados. Validation não foi conferida aba por aba **[VERIFICAR]**.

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
| Gateway embutido cai (desktop) | Reinício 1/2/4/8/30 s e aviso depois de 3 quedas (19.A3); E2E mata o gateway no meio de uma execução e confere a retomada (19.F4) |
| Versão nova não sobe (desktop) | Volta a cópia dos bancos (`backups/antes-de-<versão>-*`) e a tela de erro diz qual versão rodou (19.E2) |
| Erro técnico (stack WASM/JS) | `ui_error::report` mostra uma frase curta; o detalhe vai para o console |
| Sessão expirada / login | 401/403 mostram "Acesso negado. Faça login."; o botão de entrar fica no cabeçalho (`auth_login.rs::AuthHeaderButton`) e não aparece no celular |

## 8. Acessibilidade (o que existe)

Skip-link "Pular para o conteúdo"; `role="main"`; `aria-live` no status do cabeçalho; `role="tablist"` e
`aria-selected` nas abas; `aria-label` nos botões do cartão de aprovação; `:focus-visible` global;
`prefers-reduced-motion`, `prefers-reduced-transparency` e `prefers-contrast` no CSS. O axe-core roda em cada aba no CI
(F23.6) e cada violação reprova. Detalhes em [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) §7.

## Referências

- [DESIGN_SYSTEM.md](./DESIGN_SYSTEM.md) · [TESTING.md](./TESTING.md) · [EVALUATION.md](./EVALUATION.md) · [PRD.md](./PRD.md) · [ARCHITECTURE.md](./ARCHITECTURE.md)
- [docs/cockpit-v2-redesign/APP_FLOW_v2.1.md](./docs/cockpit-v2-redesign/APP_FLOW_v2.1.md) (spec em uso) · [APP_FLOW.md v2.0](./docs/cockpit-v2-redesign/APP_FLOW.md) (histórico)
- [docs/TRACKRECORD.md](./docs/TRACKRECORD.md) (F15, F19, F22, F23) · [docs/PLANO-100.md](./docs/PLANO-100.md) §F23
- [apps/zylos-desktop/README.md](./apps/zylos-desktop/README.md)
