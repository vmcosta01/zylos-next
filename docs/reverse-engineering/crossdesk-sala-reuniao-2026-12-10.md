# Sala de reunião própria no zylos (base de ideias: CrossDesk)

Relatório de 2026-12-10. Pergunta do dono: em vez de usar o Google Meet, o zylos pode ter a própria sala de reunião, onde marcamos reuniões com os nossos agentes, com clientes e com outras pessoas? A base sugerida foi o projeto CrossDesk.

Resposta curta: **sim, dá para construir, em Rust, dentro do gateway, do cockpit e do desktop Tauri.** O CrossDesk não serve como peça pronta (é outra coisa e tem licença incompatível), mas ensina várias ideias boas de segurança, convite e controle por agente. O ponto forte que nenhum concorrente tem: **agentes do zylos entram na sala como participantes**, ouvem, transcrevem, fazem a ata, criam as tarefas e podem pedir para operar a tela com permissão.

## (a) O que o CrossDesk é de verdade (e o que NÃO é)

O CrossDesk é um programa de **acesso e controle remoto de computador** (parecido com AnyDesk e RustDesk), em C++, com servidor de sinalização próprio e um servidor MCP para agentes de IA operarem a máquina remota. **Não é** uma plataforma de videoconferência.

| Pergunta | Resposta |
|----------|----------|
| Reunião com 3+ pessoas (tipo Google Meet)? | **Só em malha P2P.** O `minirtc` mantém um mapa de conexões, uma por par (`minirtc/src/pc/peer_connection.cpp:735-737`), e manda os quadros para cada uma. Em malha cada computador conversa direto com todos os outros, o que pesa na internet de quem participa quando o grupo cresce. Não existe servidor central de mídia (SFU). |
| Convidado entra pelo navegador sem instalar? | **Sim, para controle remoto.** Há uma camada que liga o navegador por canais de dados WebRTC (`minirtc/src/pc/datachannel_connection.cpp:593-620`, `minirtc/src/transport/web_input_router.h`). |
| Criptografia ponta a ponta de verdade? | **Não.** A criptografia é "salto a salto". No modo por ID existe um ramo de compatibilidade que aceita áudio e dados sem criptografia quando o outro lado é antigo. |
| Servidor de retransmissão (TURN) quando a conexão direta falha? | **Sim.** O servidor emite credenciais TURN de vida curta (`crossdesk-server/src/ice_server_config_issuer.cpp:119-159`) para um Coturn externo. |
| Gravação da sessão? | **Não.** Não há gravação contínua de vídeo, só registros e capturas. |

**Resumo:** serve para controle remoto e pequenas malhas P2P. Não serve como base direta para reunião em grupo com servidor central.

## (b) Licenças: por que só ideias, sem copiar código

- **CrossDesk:** GPL-3.0.
- **minirtc e crossdesk-server:** LGPL-3.0 (alguns cabeçalhos de arquivo ainda dizem "All Rights Reserved").
- **Partes do controle de banda do minirtc:** vieram do WebRTC do Google (licença BSD).
- **zylos:** MIT ou Apache-2.0.

GPL e LGPL obrigam quem copia a abrir o código derivado sob a mesma licença. O zylos é MIT/Apache, então **nenhuma linha** desses projetos pode entrar no zylos, e traduzir máquinas de estado linha a linha para Rust também conta como cópia.

**Como vamos fazer (sala limpa):** as fichas de análise (que leram o código) viram especificações em linguagem natural. Quem escreve o código Rust do zylos recebe só este relatório e as especificações, nunca o código C++. O processo fica registrado no PR de cada item.

## (c) Ideias que valem a pena (com âncoras)

São conceitos para reimplementar do zero, não código para transplantar.

### Segurança e convite
1. **Login de dispositivo por desafio assinado (Ed25519)** em vez de senha (`crossdesk-server/src/device_login.cpp:34-115`).
2. **Credenciais TURN de vida curta** emitidas pelo servidor (`crossdesk-server/src/ice_server_config_issuer.cpp:119-159`).
3. **Convites descartáveis**, de uso único ou com número limitado de usos (`crossdesk-server/src/signal_negotiation.cpp:1287-1384`).
4. **Limite de tentativas em duas dimensões** (por origem e por par), com espera crescente (`crossdesk-server/src/device_auth_limiter.cpp:132-200`).
5. **Identidades temporárias com prefixo** (`web-*`, `cli-*`) para separar convidado de navegador, linha de comando e dispositivo (`crossdesk-server/src/common/controller_identity.h:12-18`).
6. **Vigia de presença** que derruba participante sumido (`crossdesk-server/src/transmission_manager.cpp:542-552`).

### Agente operando com segurança
7. **Observar antes de agir:** o agente só age sobre um estado que acabou de ver; observação velha (mais de 30 s ou de outra sessão) é recusada (`crossdesk/apps/cli/agent.cpp:691-699`).
8. **Ação com identificador único:** se a resposta se perde, o agente sabe que "talvez tenha funcionado" e não repete às cegas (`crossdesk/apps/cli/agent.cpp:727-738`).
9. **Humano tem prioridade:** quando a pessoa mexe no mouse ou teclado, os comandos pendentes do agente são invalidados (`crossdesk/apps/cli/agent.cpp:1063-1133`).

### Mídia e rede
10. **Canais nomeados por tipo de tráfego** (vídeo, áudio, controle, arquivos) (`crossdesk/libs/wire/include/stream_names.h:14-26`).
11. **Reiniciar a estimativa de banda ao trocar de rota** (`minirtc/src/qos/congestion_control.cpp:116-149`).
12. **Pausar o vídeo de quem não está visível** em vez de mandar a 1 bps (`crossdesk/docs/deskhub.md:103-105`).

## (d) Como fica a sala de reunião do zylos

### Peças em Rust
- **Motor WebRTC:** a biblioteca **str0m** (MIT/Apache, Rust puro, sem threads próprias) é a recomendação para montar um **SFU** (servidor que recebe a mídia de cada um e repassa só para quem precisa) dentro do gateway axum. Alternativa: `webrtc-rs`. O LiveKit é bom, mas o servidor é em Go, o que fere a regra de "sistema todo em Rust"; fica só como referência de ideias. [EXTERNO: não vem das fichas]
- **Retransmissão (TURN):** servidor TURN em Rust embutido (crate `turn` do ecossistema webrtc-rs, MIT/Apache), com credenciais de vida curta (ideia 2). Coturn fica como alternativa externa. [EXTERNO]
- **Transcrição e voz:** modelo de fala local (Whisper via Rust) ou provedor configurável, pelo mesmo esquema de provedores que o zylos já usa (F28). [EXTERNO]

### O bloqueio que existe hoje
O gateway manda a todo navegador o cabeçalho `Permissions-Policy: camera=(), microphone=()` (`apps/zylos-gateway/src/security_headers.rs:40` e `crates/zylos-live-comm/src/security.rs:120`). Sem uma exceção só para a rota da sala, **o navegador nega câmera e microfone**. É o primeiro item.

### Convite por link e sala de espera
O dono marca a reunião na agenda; o zylos gera um link HTTPS de uso único (ou de usos limitados) com validade. O cliente abre no navegador, sem instalar nada, cai na sala de espera e o dono aprova a entrada pelo cockpit, pelo desktop, pelo celular ou pelo Telegram (cartão de decisão que já existe).

### Agentes como participantes
O agente entra na sala como um participante comum:
- **Ouvir:** recebe o áudio e transcreve ao vivo, com quem falou o quê.
- **Falar:** responde por voz quando chamado pelo nome, ou por texto no chat da sala.
- **Ver a tela:** lê a tela compartilhada com modelo de visão (já há `zylos-vlm-ocr` e `zylos-computer-view`).
- **Ata e tarefas:** ao fim, gera a ata e cria tarefas no projeto, com responsável e prazo.
- **Operar com permissão:** pede controle da tela compartilhada; só age depois de aprovado, com as regras das ideias 7 a 9.

### Agenda
A agenda do zylos (`crates/zylos-fluxos/src/agenda.rs` e os gatilhos em `crates/zylos-fluxos/src/gatilhos.rs`) hoje guarda horários sem fuso (`NaiveDateTime`, `gatilhos.rs:40`). Para marcar reunião com cliente em outro fuso isso precisa mudar. A agenda cria a sala, envia o convite, lembra os participantes e acorda os agentes alguns minutos antes, com a pauta e o histórico do projeto.

### Gravação, transcrição e LGPD
- **Consentimento:** antes de gravar, todos (pessoas e agentes) são avisados; sem aceite de todos, não grava.
- **Gravação:** uma trilha por pessoa, o que facilita saber quem falou.
- **Prazo de guarda:** gravações e atas são apagadas depois de um prazo escolhido (ex.: 30 dias), com registro da exclusão.

### Celular
O app Android do zylos (F29, Tauri) pode entrar nas salas. No iPhone o navegador corta o áudio quando o app vai para segundo plano [EXTERNO]; no começo o iPhone entra pelo navegador com a tela ligada, e um app próprio fica para depois.

### Custos
Transcrição e voz ao vivo custam GPU (ou crédito de provedor), e o servidor paga a banda de saída de cada participante. Uma estimativa por hora de reunião aparece antes de ligar a gravação e o agente.

## (e) Itens propostos para o plano (F49)

Numeração provisória. Prazos em dias de trabalho, já com as correções das revisões.

### Fase 1: primeira versão usável (sala pequena + convite por link + agente que ouve)

| Nº | O que é | Prioridade | Dias | Como saber que ficou pronto |
|----|---------|:----------:|:----:|-----------------------------|
| F49.1 | **Liberar câmera e microfone só na rota da sala** no gateway e no live-comm; resto continua bloqueado. | P0 | 2 | Na rota da sala o navegador pede o microfone; nas outras rotas o cabeçalho continua negando. |
| F49.2 | **Agenda com fuso horário**: horários passam a guardar o fuso (por projeto e por reunião). | P0 | 3 | Reunião marcada para 14:00 de Brasília dispara na hora certa com o servidor em UTC. |
| F49.3 | **Convites fortes e criptografia obrigatória**: link de convite com no mínimo 128 bits aleatórios, uso único ou limitado, validade, limite de tentativas (ideias 3 e 4); toda mídia com DTLS-SRTP, sem ramo sem criptografia. | P0 | 4 | Convite reutilizado ou vencido é recusado; conexão sem DTLS-SRTP falha com erro claro. |
| F49.4 | **Sinalização e entrada pelo navegador**: rotas no gateway, página da sala, sala de espera e aprovação pelo dono. | P0 | 10 | Cliente clica no link, entra pelo navegador, espera e só recebe mídia depois de aprovado. |
| F49.5 | **Consentimento de gravação (LGPD)**: aviso a todos e aceite antes de gravar. | P0 | 4 | Pedido de gravação sem aceite de um participante não grava e mostra o motivo. |
| F49.6 | **Sala em grupo com SFU (str0m) embutido**: poucos participantes, áudio, vídeo e tela compartilhada. | P0 | 45 | 2 navegadores + 1 agente trocam áudio e vídeo por 30 min sem cair. |
| F49.7 | **Agente participante que ouve e transcreve** ao vivo, com quem falou. | P0 | 15 | Transcrição aparece no cockpit até 2 s depois da fala, com erro de palavras ≤ 15% em português. |
| F49.8 | **Ata e tarefas automáticas** ao fim da reunião. | P1 | 7 | Ata pronta em até 2 min; tarefas criadas no projeto com responsável. |

### Fase 2: recursos completos

| Nº | O que é | Prioridade | Dias | Como saber que ficou pronto |
|----|---------|:----------:|:----:|-----------------------------|
| F49.9 | **Agenda de reuniões completa**: cria a sala, manda convites, lembra e acorda os agentes com a pauta. | P1 | 8 | Reunião das 14:00 tem sala pronta e agentes acordados 5 min antes. |
| F49.10 | **Servidor TURN em Rust embutido** com credenciais de vida curta. | P1 | 5 | Cliente atrás de rede corporativa restrita entra pela retransmissão. |
| F49.11 | **Agente que fala e vê**: responde por voz quando chamado e lê a tela compartilhada. | P1 | 15 | Chamado pelo nome, o agente responde por voz em até 3 s; descreve corretamente a tela compartilhada. |
| F49.12 | **Estimativa de custo** por hora de reunião (GPU/provedor e banda), com preços configuráveis. | P1 | 3 | O cockpit mostra a estimativa antes de ligar gravação e agente. |
| F49.13 | **Prazo de guarda (LGPD)**: apaga gravações e atas vencidas e registra a exclusão. | P1 | 5 | Gravação com mais de 30 dias some, e a exclusão aparece na auditoria. |
| F49.14 | **Gravação com uma trilha por pessoa**, sincronizada. | P1 | 60 | Reunião de 30 min gravada; cada trilha toca alinhada com as outras. |
| F49.15 | **Controle remoto durante a chamada** com aprovação e prazo, usando as ideias 7 a 9 (vale para pessoa e agente). | P2 | 10 | B pede controle, A aprova, B controla por 5 min e o controle expira; mexer no mouse devolve o controle a A. |
| F49.16 | **Celular**: app Android do zylos (F29) entra nas salas; iPhone pelo navegador com tela ligada. | P2 | 20 | Reunião pelo Android com áudio em segundo plano; iPhone participa pelo navegador. |

### Fase 3: o que fica para depois (prazo honesto)

| Nº | O que é | Prioridade | Dias | Como saber que ficou pronto |
|----|---------|:----------:|:----:|-----------------------------|
| F49.17 | **App próprio para iPhone** com áudio em segundo plano. | P2 | 120 | No iPhone, minimizar o app não corta o áudio. |
| F49.18 | **Criptografia ponta a ponta em grupo (MLS)**: nem o servidor do zylos consegue ver a mídia. | P2 | 240 | Revisão criptográfica independente confirma que o servidor não obtém as chaves. Agentes só participam se forem convidados como membros. |

**Total da Fase 1:** cerca de 90 dias de trabalho (a sala em grupo é a maior parte). As fases 2 e 3 dependem do uso real da Fase 1.

## Como foi feito

- Código analisado (clone raso): kunkundi/crossdesk @ 3916da0c, kunkundi/minirtc @ 8ab79fdb, kunkundi/crossdesk-server @ 26cf02cd; zylos-next @ 1de4be53.
- 54 pacotes de código (40 do CrossDesk, minirtc e servidor; 14 do zylos), cada um lido numa conversa nova por z-ai/glm-5.3, que escreveu uma ficha com âncoras arquivo:linha.
- Rascunho: gpt-6-astra. Revisão: claude-opus-5-5. Versão 2: gpt-6-astra. Revisão da v2: claude-fable-5.2. Revisões finais: claude-opus-5-5 (duas conversas independentes). Erros das revisões foram conferidos no código antes de aceitar ou recusar.
- Âncoras conferidas por script e na mão (arquivo e linha existem).
- Ajustes finais na nuvem: caminhos das âncoras corrigidos, LiveKit marcado como Go, TURN em Rust, prazos de gravação, iPhone e MLS aumentados conforme as revisões, celular reaproveitando o app Android da F29.
- Itens [EXTERNO] vêm de conhecimento geral, não do código analisado.
- Nenhum código do CrossDesk, minirtc ou crossdesk-server foi copiado.
