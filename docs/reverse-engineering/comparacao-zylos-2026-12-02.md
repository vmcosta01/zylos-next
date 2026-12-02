# Comparação do zylos com a rodada de concorrentes de 2026-12-02

> **Status: aprovada.** O Victor aprovou os 12 itens F35 em 2026-12-02. Eles viraram a fase F35 no `docs/PLANO-100.md` e no `docs/TRACKRECORD.md`. Nada foi implementado ainda.
> Insumos: 11 relatórios do espectro (rascunho pela GhostCLI, conferência no código), o relatório do rerun-build lido na nuvem e as notas web dos fechados (`fechados-web-2026-12-02.md`). Fichas em `fichas-concorrentes-2026-12-02.md`.

## 1. Método e ressalvas

- **Repositórios abertos:** clone raso, sem rodar nada do alvo. A GhostCLI rascunhou cada relatório (gpt-6-astra; glm-5.3 em hermes-mobile, trustclaw e openhuman, porque o gpt-6-astra deu HTTP 502). Depois, o analisador-espectro corrigiu ou removeu de 7 a 17 afirmações por relatório. A maioria era fonte inventada, ou proteção descrita como ligada que na verdade vem desligada por padrão. Por amostragem, 2 ou 3 fatos de cada relatório foram reconferidos no código.
- **Não lido**, por bloqueio de permissão. Está marcado [NÃO-VERIFICADO] nos relatórios:
  - picoclaw `pkg/credential/`
  - zeroclaw `security/secrets.rs`
  - openclaw `src/secrets/`
  - `.env` de exemplo do OpenBot e do trustclaw
- **Lacunas:**
  - O OpenBot não traz o código do servidor, que chega como imagem externa.
  - O openhuman não traz os 21 submódulos `vendor/tiny*`. O que depende deles está marcado "(só doc)".
  - A ficha do openhuman diz "bloqueio obrigatório antes de pagamentos", mas o relatório só acha isso na descrição da ferramenta e num teste. Não achou o ponto do código que impõe o bloqueio.
- **rerun-build/rerun:** lido à mão na nuvem (commit `8a0b679`). Não é o rerun-io/rerun.
- **Produtos fechados** (Vellum, Perplexity Computer, Grok Bot, Instinct, Oasis): só páginas públicas, sem nada conferido em código. O Claude Cowork já tinha sido coberto em 01/12.
- **Sem auditoria isolada** (juiz diferente do gerador). Antes de implementar, cada item F35 tem que reconferir no relatório a linha que cita.

## 2. Quem é quem

| Concorrente | O que é | Mais perto do zylos em | Fonte |
|---|---|---|---|
| **ZeroClaw** | Runtime de agente pessoal **em Rust**, multicanal, com plugins WASM | É o mais parecido com o zylos: Rust, sandbox de SO, SOP com aprovação, relay mTLS | código |
| **OpenHuman** | Harness de agentes em Rust com app Tauri 2 e JSON-RPC local | Rust + Tauri, um único portão de aprovação, módulos nativos com digest fixado | código |
| **OpenClaw** | Gateway de IA local com 28 canais e apps nativos | Canais, A2A, MCP, nós de dispositivo | código |
| **NanoClaw** | Assistente pessoal com agente isolado em contêiner | Isolamento por contêiner, gateway de credenciais com aprovação | código |
| **PicoClaw** | Assistente ultraleve em Go para hardware de borda | Roteamento por classificador, hooks, autoevolução de skills | código |
| **TrustClaw** (Composio) | Assistente 24/7 em Next.js com cron e memória vetorial | Contexto em 3 camadas, cron com fencing | código |
| **CrewAI** | Framework Python de crews e flows | Memória com score composto, A2A, checkpoints, quarentena de dependências | código |
| **CopilotKit/OpenBot** | Espaço auto-hospedável de "colegas de IA" | AG-UI para 15 frameworks, piso de segurança assinado, gravador de navegador | código (servidor só por doc) |
| **rerun-build/rerun** | "Contrate colegas de IA", com Chief of Staff | Projetos com coordenador (F31), gasto aprovado em código, check-ins | código |
| **Dioxus** | Framework de UI em Rust (web, desktop, mobile) | Alternativa ao Leptos; hot-patch; ponte Kotlin/Swift | código |
| **Hermes Mobile** | App Android que controla o Hermes Agent | F29: assistente padrão do Android, alvo de compartilhamento, tile | código |
| **elephant-goldfish-model** (Google) | Plugin de prompts para desenvolvimento guiado por especificação | Revisão em contexto isolado, verificação por traces reais | código |
| **Vellum** | Construtor de agentes e assistente pessoal | Confiança aprendida por tipo de ação | web |
| **Perplexity Computer** | Agente geral com subagentes e sandbox na nuvem | Gatilhos condicionais, vários modelos por tarefa | web |
| **Grok Bot** | Equipe de agentes sempre ativos, cada um com seu computador | Rotina aprendida por demonstração, chefe de gabinete | web |
| **Instinct** | Agente pessoal por iMessage, WhatsApp e voz | Canal de mensagem e voz; mostra o que dá errado em confiança | web |
| **Oasis** | Salas com pessoas e agentes, memória compartilhada | Bloqueio de vazamento de memória entre canais | web |

## 3. Onde o zylos já está à frente ou empatado

- **Tudo em Rust, binário local.** Só ZeroClaw e OpenHuman jogam no mesmo terreno. O resto é TS, Go ou Python.
- **Marcador não confiável com nonce (32.1)**, **revisor automático com pisos fixos (32.2)** e **juiz por evidência (32.3)**: nenhum concorrente da rodada tem os três. O TrustClaw só tem defesas escritas no prompt.
- **Sandbox nativo do SO (32.5):** o ZeroClaw já tem Landlock, Firejail, Bubblewrap e Seatbelt. A 32.5 empata, e ganha no Windows (token restrito + Job Object), que o ZeroClaw não cobre.
- **Projetos com coordenador (F31)** equivalem ao Chief of Staff do rerun e do Grok Bot.
- **Acesso remoto P2P (32.12)** cobre o que o relay mTLS do ZeroClaw faz.
- **Integridade de plugins (32.9)** cobre o digest do OpenHuman. Falta a assinatura (35.4).
- **Contra o Instinct:** apagamento real dos dados, nenhum treino com dados do usuário e aprovação com piso fixo. É o argumento de confiança que o Instinct perde.

## 4. Itens novos propostos (F35)

Os itens abaixo não repetem nada da F32, da F33 (evolução contínua, proposta) nem da F34 (thread "Analisar repositórios urgentes", proposta). Dois achados viraram notas em itens que já existem:
- **Cron com claim atômico e fencing** (TrustClaw) entra na 32.4.
- **Verificação por traces reais do subagente** (elephant-goldfish) entra na 32.3.

| # | Item | De onde vem | Estado no zylos hoje | Fase | Aceite mensurável | Prior. |
|---|---|---|---|---|---|---|
| 35.1 | **Recibos de execução de ferramenta:** cada resultado de ferramenta sai assinado com HMAC por execução, e uma resposta do modelo que cita resultado sem recibo é marcada | ZeroClaw (opt-in) | Não há recibo. O `rastro` guarda as chamadas, mas não prova que um resultado veio de uma ferramenta | F14 / 32.3 | Teste com o modelo inventando um resultado: o juiz da 32.3 marca "sem recibo" em 100% dos casos e em 0% dos reais | P0 |
| 35.2 | **Gasto aprovado e contabilizado em código:** ferramenta paga ou API com custo só roda com uma estimativa aprovada. O runtime soma o gasto e recusa ao passar do valor | rerun (`spend-consent.ts`), Instinct | `MotivoFim::Orcamento` só encerra o run por teto de custo. Não há aprovação de gasto por tarefa | F21 / F25 (estende 32.15) | Ferramenta paga sem aprovação: 0 chamadas. Com aprovação de X: para em X e pede de novo dizendo o que já obteve | P0 |
| 35.3 | **Catálogo tipado de pedidos ao humano** (perguntar, aprovar, pedir segredo, login MCP, tomar o controle, gasto, acesso ao computador) e o estado "aguardando humano" na execução | rerun (`hitl.ts`) | Aprovação existe (F15), mas cada pedido é ad hoc | F15 | Os 7 tipos com cartão no cockpit. Execução parada nesse estado sobrevive a `kill -9` (teste de caos 13.8) | P0 |
| 35.4 | **Assinatura Ed25519 de plugins, skills e do piso de segurança**, com proteção contra replay | ZeroClaw (plugins WASM), OpenBot (piso assinado), OpenHuman (digest) | 32.9 prevê SHA-256 + OSV, sem assinatura | F27A / F25 (estende 32.9) | Plugin com assinatura inválida ou repetida é recusado. Trocar o piso sem a chave falha | P1 |
| 35.5 | **Check-ins proativos do coordenador por regra:** diário nos primeiros dias, semanal, imediato se houver falhas ou pendências, e silêncio quando o projeto está dormente | rerun (`checkins/rules.ts`) | O coordenador (F31) só age quando chamado ou agendado | F31 / F20 | Tabela de decisão testada (6 casos). Nunca 2 check-ins em menos de 20 h | P1 |
| 35.6 | **Barreira de vazamento de memória entre projetos e canais:** memória do escopo A usada numa conversa com quem não tem acesso a A fica retida até aprovação | Oasis | F16 isola tenants, mas não projetos e canais do mesmo dono | F16 / F22 | Teste: fato do projeto A citado num canal do projeto B fica retido e gera um pedido de aprovação | P1 |
| 35.7 | **Filtro de dados sensíveis antes do provedor:** mascarar segredos e documentos pessoais na mensagem que vai ao LLM, e desmascarar na volta, só localmente | PicoClaw | `zylos-egress` e o `output_sanitizer` cuidam da saída, não do que vai ao provedor | F14 / F28 | Conjunto de 50 casos (chaves, CPF, cartão): 0 vazam ao provedor falso. A tarefa continua funcionando | P1 |
| 35.8 | **Contexto em 3 camadas:** podar resultados velhos de ferramenta, gravar na memória antes de compactar, e então compactar | TrustClaw | Só há `compactar_se_preciso` | F14 / F22 | Run longo de referência: −30% tokens, mesma taxa de acerto, e nenhum fato perdido que estava na memória | P1 |
| 35.9 | **Rotina por demonstração:** gravar o fluxo uma vez no navegador (com segredos mascarados) e virar skill reutilizável | Grok Bot, OpenBot (gravador CDP) | F19.G controla o navegador, mas não grava | F19.G / F33 | Gravar 3 fluxos reais. Cada skill gerada repete sem humano e sem segredo no arquivo | P1 |
| 35.10 | **Preempção nos canais:** mensagem nova do usuário cancela a geração em andamento e retoma com o contexto novo | TrustClaw (Telegram) | Mensagem nova entra na fila | F20 (canais) | Teste: segunda mensagem em menos de 2 s cancela a primeira, e só sai uma resposta | P2 |
| 35.11 | **Quarentena de dependências novas:** versão publicada há menos de 3 dias não entra no `Cargo.lock` | CrewAI | O `cargo deny` checa licença e vulnerabilidade, mas não idade | F13.9 | CI falha com dependência de menos de 72 h; exceção só com motivo | P2 |
| 35.12 | **Integração Android:** assistente padrão, alvo de compartilhamento e tile de Configurações Rápidas | Hermes Mobile | F29 planeja o app pareado, sem essas três entradas | F29 | As 3 entradas abrem o zylos no celular real | P2 |

**Ordem sugerida:** 35.3 → 35.2 → 35.1 (as três fecham o ciclo "pedir, gastar, provar" junto com 32.2 e 32.3). Depois 35.4 junto da 32.9, 35.6 e 35.7 junto da F16 e da F14, 35.5 e 35.8, e 35.9 junto da F33 se ela for aprovada. Os P2 ficam por último.

## 5. Referências que não viraram item

- **Dioxus:** hot-patch de Rust em tempo de execução e ponte Kotlin/Swift por macro são interessantes para o F29, mas trocar o Leptos não compensa agora. Fica como referência se o cockpit mobile travar no Tauri Android.
- **Perplexity Computer:** gatilhos por e-mail, calendário e arquivo. O zylos já tem gatilhos (zylos-soar) e conectores; falta só a receita, que cabe na F20 sem item novo.
- **OpenClaw:** 28 canais como plugins. O zylos segue com os canais da F20; os canais extras (Signal, Matrix) ficam para quando houver pedido.
- **CrewAI:** a memória com score composto (semântica + recência + importância) vale como experimento na avaliação da F22 (meta de 85% top-5), sem item próprio.
