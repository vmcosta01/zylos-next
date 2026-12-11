# Integrações com Google, Meta e Telegram — o que existe e o que o zylos deve construir

Data: 11/12/2026. Análise feita lendo o código dos repositórios (clonados com `git clone --depth 1`),
não só o README, e as páginas oficiais do Google e da Meta. Nada foi implementado: este documento só
propõe o caminho.

Onde aparece **[VERIFICAR]** é porque a fonte não permitiu afirmar com certeza.

---

## 1. Resposta curta

**Hoje o zylos não acessa "tudo".** Ele tem:

- **Gmail** pela metade: enviar e-mail (pede aprovação), listar e ler mensagens.
- **Google Agenda** só leitura (listar os próximos eventos).
- **WhatsApp Business** (a API oficial da Meta) como canal de conversa.
- **Telegram** por bot (o bot conversa com quem você liberar).
- **Discord** como canal.

Não tem: Drive, Docs, Planilhas, Google Ads, Analytics, Instagram, Facebook/Messenger, Meta Ads,
WhatsApp pessoal nem Telegram da sua conta pessoal.

**A boa notícia — e é a coisa que o Victor lembrava:** em 2026 o Google e a Meta lançaram
**servidores MCP oficiais**, feitos justamente para agentes de IA. MCP é a "tomada padrão" pela qual
um agente pluga numa ferramenta. E **o zylos já tem essa tomada pronta** (um cliente MCP que fala
com servidores remotos e faz o login OAuth sozinho). Então a maior parte do caminho é
**configurar e testar**, não programar do zero.

- **Google Workspace MCP** (oficial): um servidor para cada produto — Gmail, Drive, Docs, Planilhas,
  Apresentações, Agenda, Chat, Tarefas, Contatos (e, em prévia, Classroom e uma busca geral).
- **Google Cloud MCP** (oficial): BigQuery, Maps, Cloud SQL, Cloud Run e outros. **Não inclui
  Google Ads nem Analytics** — para esses o Google publicou servidores de código aberto separados
  (ver fichas abaixo).
- **Meta MCP** (oficial): Meta Ads, WhatsApp Business Tools (lançado em 15/09/2026) e um de
  ferramentas de desenvolvedor.
- **Telegram** não tem MCP oficial.

E o lançamento do Google que o Victor mencionou é o **`googleworkspace/cli`** (programa de linha de
comando do Google, escrito em Rust, feito para agentes) — ficha 2.1.

---

## 2. Fichas por repositório

Legenda do veredito: **usar como crate** (pôr a biblioteca Rust dentro do zylos) · **rodar ao lado**
(o zylos chama o programa pronto pela tomada MCP, sem copiar código) · **portar** (reescrever em Rust
dando crédito) · **só ideias** · **descartar**.

### 2.1 Google

#### googleworkspace/cli — o lançamento do Google para agentes
- **Licença:** Apache-2.0 (livre, permite uso comercial).
- **O que faz no código:** são duas partes. `crates/google-workspace-cli` é o programa (`gws`); ele
  lê o catálogo oficial de APIs do Google (Discovery) e monta os comandos sozinho, por isso cobre
  praticamente toda API do Workspace. Atalhos prontos para Gmail, Drive, Agenda, Docs, Planilhas,
  Apresentações e Chat ficam em `src/helpers/`. Vem com dezenas de "skills" (receitas em texto para
  agentes). `crates/google-workspace` é a biblioteca, **publicada no crates.io (versão 0.22.5, conferida lá)**, mas ela só
  traz o básico: tipos do catálogo, registro de serviços, cliente HTTP e validação. Os atalhos e o
  login ficam no programa, não na biblioteca.
- **Manutenção:** ativa (último commit em 24/11/2026), com integração contínua e testes de cobertura.
- **Como autentica:** OAuth do Google (biblioteca `yup-oauth2`), credenciais padrão do Google Cloud,
  conta de serviço, ou um token pronto por variável de ambiente. Guarda a credencial cifrada
  (AES-256-GCM).
- **Aprovação do Google:** precisa de um projeto no Google Cloud e de um cliente OAuth. Para uso
  pessoal (só você), o app pode ficar em modo "teste" com você como testador; para outras pessoas,
  escopos como Gmail e Drive exigem a verificação do app pelo Google [VERIFICAR o prazo e o custo da
  avaliação de segurança no caso de escopos restritos].
- **Riscos:** baixo. É do Google.
- **Veredito:** **só ideias + crate opcional.** O caminho principal é a tomada MCP oficial (abaixo),
  que não exige código. Vale copiar a ideia das "skills" (receitas por tarefa) e a forma de guardar a
  credencial cifrada. A biblioteca `google-workspace` só compensa se um dia o zylos quiser chamar uma
  API do Google que o MCP oficial não tenha.

#### google/mcp
- **Licença:** Apache-2.0.
- **O que faz:** não é um servidor. É uma **página-índice** do Google com links para os servidores MCP
  oficiais e três exemplos (em Python e TypeScript).
- **Manutenção:** último commit 17/08/2026.
- **Veredito:** **descartar como código**; serve só como lista de endereços.

#### googleads/google-ads-mcp (oficial do Google)
- **Licença:** Apache-2.0.
- **O que faz no código:** servidor MCP em Python para o Google Ads. Ferramentas em `ads_mcp/tools/`:
  listar contas, consultas na linguagem do Ads (GAQL), criar recursos, subir vídeo, rótulos e
  palavras-chave negativas. Tem um padrão de segurança bom: **"propor e confirmar"**
  (`propose_and_confirm.py`) — antes de alterar a conta, mostra a mudança e exige confirmação. Grava
  auditoria apagando dados pessoais (`audit.py`).
- **Manutenção:** muito ativa (último commit 10/12/2026).
- **Como autentica:** credenciais do Google Cloud ou OAuth próprio; escopo `adwords`; **exige o
  "developer token" do Google Ads**.
- **Aprovação do Google:** o developer token começa em nível de teste (só contas de teste). Para mexer
  em conta real é preciso pedir ao Google o nível **Básico** (formulário e análise manual).
- **Riscos:** o agente pode gerar consultas pesadas; alterações em anúncio gastam dinheiro — por isso
  a confirmação é obrigatória.
- **Veredito:** **rodar ao lado.** O zylos liga esse servidor como processo (stdio) ou por HTTP, sem
  portar nada. Copiar a ideia do "propor e confirmar" para a política de MCP do zylos.

#### googleanalytics/google-analytics-mcp (oficial do Google)
- **Licença:** Apache-2.0.
- **O que faz no código:** servidor MCP em Python para o GA4: resumo das contas, detalhes da
  propriedade, relatórios, funis, conversões e tempo real. Escrita (criar dimensão/evento) só com a
  opção `--allow-write`.
- **Manutenção:** ativa (último commit 07/12/2026); versão estável.
- **Como autentica:** escopo `analytics.readonly` (e `analytics.edit` se escrever); pode rodar local
  ou remoto com OAuth para vários usuários.
- **Veredito:** **rodar ao lado**, só leitura.

#### taylorwilsdon/google_workspace_mcp
- **Licença:** MIT.
- **O que faz no código:** o servidor comunitário mais completo (cerca de 330 arquivos Python): Gmail, Drive,
  Docs, Planilhas, Apresentações, Agenda, Chat, Formulários, Tarefas, Contatos, Apps Script e busca.
  Tem "níveis de ferramentas" (`core/tool_tiers.yaml`) e cofre de credenciais com várias opções.
- **Manutenção:** muito ativa (versão 2.10.0, último commit 08/12/2026); um mantenedor principal.
- **Veredito:** **só ideias** (os "níveis de ferramentas" — ligar só o conjunto pequeno por padrão —
  são uma boa ideia). Com os servidores oficiais do Google, não há motivo para depender de um terceiro
  guardando as suas credenciais. Fica como **plano B** se algum produto faltar no oficial (ex.:
  Formulários, Apps Script).

#### mhuang74/googleads-rs
- **Licença:** Apache-2.0.
- **O que faz no código:** biblioteca **Rust** para a API do Google Ads (gRPC). Gera o código a partir
  de mais de mil arquivos `.proto` oficiais no momento da compilação e permite ler qualquer campo das
  respostas pelo nome.
- **Manutenção:** ativa; publicada no crates.io (26.0.0; o repositório já está em 26.2.0); atualiza a
  versão da API automaticamente.
- **Riscos:** compilação pesada e exige o programa `protoc` instalado; um mantenedor.
- **Veredito:** **crate de reserva.** Só vale se o zylos precisar de Google Ads nativo, sem Python
  (ex.: relatórios de muitas contas). Para começar, o servidor oficial acima basta.

### 2.2 Meta

#### pipeboard-co/meta-ads-mcp
- **Licença:** **Business Source License 1.1** (vira Apache-2.0 só em 01/01/2029):
  pode usar em produção, desde que não seja como serviço hospedado que concorra com a empresa dona.
- **O que faz no código:** servidor MCP em Python bem completo para Meta Ads: contas, campanhas,
  conjuntos, anúncios e criativos, relatórios, biblioteca de anúncios, duplicação, públicos, upload
  de imagem e vídeo.
- **Manutenção:** ativa (último commit 01/12/2026), com testes. O README deixa claro que é um serviço
  pago hospedado (11 plataformas de anúncio) e que **não é o servidor oficial da Meta**.
- **Veredito:** **só ideias.** A licença não proíbe o uso que o zylos faria, mas a Meta já tem o
  servidor oficial; este fica como plano B se o oficial recusar o zylos.

#### gomarble-ai/facebook-ads-mcp-server
- **Licença:** MIT.
- **O que faz no código:** um único arquivo Python com 21 ferramentas, **todas de leitura** (contas,
  campanhas, anúncios, relatórios). O token entra por argumento.
- **Manutenção:** último commit 05/08/2026; sem testes; o README empurra para o instalador pago.
- **Veredito:** **descartar.**

#### irinabuht12-oss/google-ads-meta-ads-mcp
- **Licença:** MIT, mas **não há código**: só README e arquivos de configuração apontando para um
  serviço pago hospedado.
- **Veredito:** **descartar** (é propaganda de um SaaS).

#### WhatsApp/WhatsApp-Nodejs-SDK (oficial da Meta)
- **Licença:** licença própria da Meta (uso só junto das APIs da Meta).
- **Situação:** **arquivado pela própria Meta**; último commit em 07/06/2023, preso a uma versão velha
  da API.
- **Veredito:** **descartar.** O zylos já fala com a mesma API (Cloud API) direto em Rust.

#### tulir/whatsmeow — WhatsApp pessoal (NÃO oficial)
- **Licença:** MPL-2.0.
- **O que faz no código:** biblioteca em Go que **se passa por um aparelho conectado** à sua conta
  pessoal (como o WhatsApp Web), usando o protocolo interno descoberto por engenharia reversa: aperto
  de mão criptográfico (`socket/noisehandshake.go`), pareamento por QR ou código (`pair.go`,
  `pair-code.go`), mensagens, mídia, grupos. É o motor de várias pontes (ex.: mautrix-whatsapp).
- **Manutenção:** muito ativa (último commit 09/12/2026), mas quase sem testes automáticos (1 arquivo).
- **Risco de banimento: ALTO.** Viola os Termos do WhatsApp (proíbem cliente não autorizado e acesso
  automatizado). O risco cresce com volume, mensagens para quem não tem você salvo, número novo e
  servidor em nuvem. Banimento pode ser permanente e leva o número junto.
- **Veredito:** **não usar** para conta principal. No máximo "só ideias".

#### devlikeapro/waha — WhatsApp pessoal (NÃO oficial)
- **Licença:** Apache-2.0 (o pacote "Plus", antes pago, foi incorporado ao principal em 2026).
- **O que faz no código:** API HTTP (TypeScript) que **controla o WhatsApp Web** por dois motores: um
  navegador automatizado (`webjs`) ou uma biblioteca de engenharia reversa (`noweb`). Tem integração
  com Chatwoot e um MCP próprio.
- **Manutenção:** muito ativa (último commit 02/12/2026), projeto grande.
- **Risco de banimento: ALTO**, pelos mesmos motivos do whatsmeow (e o navegador automatizado ainda é
  mais fácil de detectar).
- **Veredito:** **descartar.** O zylos já tem o WhatsApp Business oficial.

#### subzeroid/instagrapi — Instagram (NÃO oficial)
- **Licença:** MIT.
- **O que faz no código:** biblioteca Python que **imita o aplicativo do Instagram** (login com usuário
  e senha, impressão digital de aparelho, disfarce da conexão TLS para parecer o app). Faz tudo:
  postar, stories, Reels, Direct, comentários.
- **Manutenção:** muito ativa (último commit 08/12/2026). O próprio README avisa que automação pela
  API privada é frágil em produção.
- **Risco de banimento: ALTO** (viola os Termos do Instagram; pede senha real; costuma exigir proxy).
- **Veredito:** **descartar.** Usar a API oficial do Instagram (para contas Profissionais).

### 2.3 Telegram

#### teloxide/teloxide
- **Licença:** MIT.
- **O que faz no código:** a biblioteca Rust mais usada para **bots** de Telegram. Cobre a API de bots
  inteira (mensagens, botões, mídia, edição, webhooks), com diálogos e limitador de velocidade.
- **Manutenção:** ativa (último commit 08/12/2026); versão 0.17.0 no crates.io, com mais de
  2,5 milhões de downloads.
- **Como autentica:** token do BotFather. Nenhuma aprovação do Telegram.
- **Veredito:** **crate opcional.** O canal Telegram do zylos foi feito à mão e funciona. Trocar só
  vale se o bot precisar de muito mais coisa (mídia, edição, comandos ricos). Se for só texto e
  botões, ficar como está evita dezenas de dependências.

#### Lonami/grammers — Telegram da sua conta pessoal, em Rust
- **Licença:** MIT ou Apache-2.0 (à escolha).
- **O que faz no código:** implementa em Rust o protocolo das **contas de usuário** do Telegram
  (MTProto): login com telefone e código (`grammers-client/src/client/auth.rs`), 2FA, conversas,
  mensagens, arquivos, atualizações, e guarda a sessão (`grammers-session`).
- **Manutenção:** o repositório do GitHub parou em 10/02/2026 porque o projeto **mudou para o
  Codeberg**; lá segue vivo — segundo o crates.io, o crate `grammers-client` está na versão 0.12.0 (atualizado em novembro de 2026). Um
  mantenedor; o autor avisa que a parte de criptografia não passou por auditoria.
- **Como autentica / aprovação:** precisa de `api_id` e `api_hash` criados em my.telegram.org, mais o
  número e o código. **O arquivo de sessão vale como a senha da conta**: tem de ficar cifrado.
- **Riscos:** automação em conta pessoal é permitida pela API oficial do Telegram, mas spam, envio em
  massa e comportamento robótico levam a bloqueio. Risco **médio** se usado com calma (ler e responder
  a pessoas conhecidas); alto se for disparo em massa.
- **Veredito:** **usar como crate**, se o Victor quiser o Telegram pessoal. É o único caminho nativo em
  Rust. Começar só com leitura e rascunho; envio sempre com aprovação.

#### pIat0n/telegram-mcp-server
- **Licença:** MIT.
- **O que faz no código:** servidor MCP em Python para a conta pessoal (biblioteca Pyrofork): listar e
  buscar conversas, ler mensagens, baixar mídia, salvar rascunho; **envio desligado por padrão**
  (precisa da opção `--allow-send`). Sessão cifrada com frase-senha (`telegram_mcp/crypto.py`).
  README em russo.
- **Manutenção:** ativa (último commit 06/12/2026), com testes.
- **Veredito:** **só ideias** (o desenho de segurança — envio desligado por padrão, sessão cifrada,
  lista de conversas permitidas — é exatamente o que o zylos deve copiar no item com grammers).
  Também serve como solução imediata "rodar ao lado", se o Victor quiser testar antes.

### 2.4 Páginas oficiais (sem repositório)

| Serviço | Endereço | O que dá | Observação |
|---|---|---|---|
| Google Workspace MCP | `https://<produto>mcp.googleapis.com/mcp/v1` (gmail, drive, docs, sheets, slides, calendar, chat, tasks) e `people.googleapis.com/mcp/v1` | ler e agir em cada produto | precisa de um cliente OAuth marcado "para agente de IA"; existe um modo pessoal (só você); ações sensíveis pedem confirmação pelo próprio MCP (elicitação, que o zylos já suporta) |
| Google Cloud MCP | `https://<produto>.googleapis.com/mcp` | BigQuery, Maps, Cloud SQL, Cloud Run etc. | não cobre Ads nem Analytics |
| Meta Ads MCP | `https://mcp.facebook.com/ads` | relatórios, criar e editar campanhas e anúncios | ver alerta abaixo |
| WhatsApp Business Tools MCP | `https://mcp.facebook.com/whatsapp_business_tools` | configurar conta, número, modelos de mensagem, webhooks, mensagens de teste | a própria Meta diz que **não é para envio em escala** |
| Meta Social Technologies MCP | `https://mcp.facebook.com/devtools` | criar e configurar apps de desenvolvedor | útil só para montar o app |

**Alerta Meta:** a página oficial diz que **só funcionam os clientes que a Meta validou** (Claude,
ChatGPT, Codex, Cursor). O zylos não está na lista, então o login OAuth pode ser recusado
[VERIFICAR na prática — é o primeiro teste da fase]. Se recusar, o caminho é chamar a API de anúncios
(Graph API) direto, pelo motor de integrações que o zylos já tem.

---

## 3. Tabela final por plataforma

Esforço em dias de trabalho de agente, com teste. P0 = fazer primeiro; P2 = depois.

| Plataforma | O que o zylos tem hoje | O que falta | Caminho recomendado | Esforço | Prioridade |
|---|---|---|---|---|---|
| **Gmail** | enviar (com aprovação), listar, ler | rascunho, responder, marcadores, anexos, busca boa | ligar o **Gmail MCP oficial** pela tomada MCP do zylos; manter o envio com aprovação | 1 | **P0** |
| **Agenda** | listar eventos (só leitura) | criar, mudar, responder convites | **Calendar MCP oficial** | 0,5 | **P0** |
| **Drive** | nada | buscar, ler, criar, compartilhar | **Drive MCP oficial** | 0,5 | **P0** |
| **Docs / Planilhas** | nada | ler e editar | **Docs e Sheets MCP oficiais** (Slides junto) | 0,5 | **P0** |
| **Google Ads** | nada | relatórios e ajustes de campanha | `googleads/google-ads-mcp` rodando ao lado; pedir ao Google o developer token nível Básico | 2 (+ espera da aprovação) | P1 |
| **Analytics** | nada | relatórios GA4 | `googleanalytics/google-analytics-mcp` ao lado, só leitura | 1 | P1 |
| **WhatsApp Business** | canal oficial (texto e botões) | modelos de mensagem (para iniciar conversa após 24 h), mídia, status de entrega | completar o canal nativo em Rust; usar o WhatsApp Business Tools MCP só para configurar | 2–3 | P1 |
| **WhatsApp pessoal** | nada | — | **não fazer** (risco alto de banir o número). Se for indispensável: número secundário, via whatsmeow numa ponte separada, com aviso explícito | — | não recomendado |
| **Instagram** | nada | Direct e comentários de conta Profissional | API oficial do Instagram (login do Instagram + webhook), reaproveitando o código do webhook do WhatsApp; exige **App Review** da Meta para mensagens | 3–4 (+ espera do App Review) | P1 |
| **Facebook / Messenger** | nada | mensagens da Página | Messenger Platform pelo mesmo webhook; exige App Review (`pages_messaging`) | 2–3 (+ App Review) | P2 |
| **Meta Ads** | nada | relatórios e ajustes | testar o **Meta Ads MCP oficial**; se o login recusar o zylos, spec YAML da Graph API (`ads_read` primeiro) | 1–3 | P1 |
| **Telegram bot** | canal por bot (texto, lista de permitidos) | mídia, edição, comandos ricos | manter o feito à mão; adotar `teloxide` só se precisar dessas funções | 1–2 | P2 |
| **Telegram conta pessoal** | nada | ler e responder conversas da sua conta | crate **`grammers`** em Rust; sessão cifrada; começar só com leitura; envio sempre com aprovação | 4–6 | P2 |

Total aproximado: **P0 ≈ 3 dias**, P1 ≈ 10–14 dias (mais o tempo das aprovações de Google e Meta),
P2 ≈ 8–11 dias.

---

## 4. O que depende do Victor (não é código)

1. **Google:** criar um projeto no Google Cloud e um cliente OAuth "para agente de IA" (modo pessoal).
   Em modo teste o login expira de tempos em tempos [VERIFICAR o prazo atual]; para não expirar é
   preciso publicar o app, e escopos como Gmail e Drive exigem verificação do Google.
2. **Google Ads:** pedir o developer token e o acesso Básico (formulário no Centro de API do Ads).
3. **Meta:** conta de desenvolvedor, app do tipo Business, verificação do negócio e App Review das
   permissões de Instagram, Messenger e anúncios.
4. **Telegram pessoal:** criar `api_id` em my.telegram.org.
5. **Decisão:** WhatsApp pessoal fica de fora? (recomendação: sim).

---

## 5. Proposta de fase nova — "Fase I: Integrações Google, Meta e Telegram"

Nada disto foi implementado.

**Bloco P0 — Google Workspace pela tomada MCP (sem código novo, ou quase)**
1. Testar o login OAuth do zylos (`zylos-cli mcp login`) contra o Gmail MCP oficial e registrar o
   resultado (passou / recusou e por quê).
2. Criar presets de configuração para Gmail, Agenda, Drive, Docs, Planilhas, Apresentações, Tarefas e
   Contatos, com a lista de escopos mínima de cada um.
3. Política: ferramentas que enviam, apagam ou compartilham sempre pedem aprovação (aproveitar a
   elicitação do próprio Google e a política de MCP do zylos).
4. Decidir o destino de `specs/gmail.yaml` (manter como plano B sem MCP ou aposentar).
5. Guia para o Victor: criar o projeto e o cliente OAuth no Google Cloud, passo a passo.
6. Teste de aceite real: ler um e-mail, criar um rascunho, ler um evento, ler uma planilha (dados
   anonimizados antes de entrar no repositório).

**Bloco P1 — Anúncios, Analytics e Meta oficial**
7. Ligar `google-analytics-mcp` (só leitura) e `google-ads-mcp` como processos ao lado, com
   "propor e confirmar" obrigatório em qualquer alteração de anúncio.
8. Testar o Meta Ads MCP oficial com o zylos; se recusar, escrever spec YAML da Graph API para
   `ads_read`.
9. WhatsApp Business: modelos de mensagem, mídia e status de entrega no canal nativo.
10. Instagram (conta Profissional): canal nativo de Direct e comentários reaproveitando o webhook da
    Meta (mesma checagem de assinatura do WhatsApp).
11. Teto de gasto: nenhuma ação que gaste dinheiro (anúncio) sem aprovação e sem limite configurado.

**Bloco P2 — Messenger e Telegram pessoal**
12. Messenger (Página do Facebook) pelo mesmo webhook.
13. Telegram pessoal com `grammers`: sessão cifrada, lista de conversas permitidas, só leitura no
    começo, envio com aprovação.
14. Telegram bot: avaliar `teloxide` só se faltar função no canal atual.

**Fora do escopo (decisão proposta):** WhatsApp pessoal (whatsmeow/WAHA) e Instagram não oficial
(instagrapi), pelo risco de banimento e por violarem os termos.

---

## 6. Como foi feita esta análise

- 16 repositórios clonados com `git clone --depth 1`; de cada um foram extraídos licença, árvore de
  arquivos, manifestos e trechos de código sobre login e ferramentas.
- Rascunho das fichas feito por um modelo e conferido no código: versões no crates.io, licenças,
  quantidade de ferramentas de escrita, arquivamento, mudança do grammers para o Codeberg. Três
  afirmações do rascunho foram corrigidas na conferência (o README do Pipeboard não fala de
  "clientes listados"; a biblioteca do `googleworkspace/cli` não traz os atalhos de Gmail etc.; o
  `grammers` não está parado, mudou de endereço).
- Páginas oficiais lidas em 11/12/2026: configuração dos MCP do Google Workspace, lista dos MCP do
  Google Cloud e página "Connect AI agents to Meta with MCP" (atualizada em 12 de novembro de 2026).

---

## 7. Decisões do Victor (11/12/2026, depois do relatório)

- **WhatsApp pessoal:** em vez de whatsmeow ou WAHA, a opção preferida é o zylos **conduzir o
  aplicativo oficial num celular Android físico** (número secundário), usando as ferramentas de
  celular que já existem (`crates/zylos-ferramentas/src/mobile.rs`), com as travas de comportamento:
  responder só a quem escreveu, limite por hora e por dia, "digitando…" natural, parar ao receber
  aviso de suspensão. Falta antes resolver a digitação com acentos (hoje o `input text` do Android
  só aceita ASCII).
- **Ordem:** esperar terminar a parte do celular e **só depois voltar à parte da Meta**
  (itens 8 a 12 da Fase I e o WhatsApp pessoal).
