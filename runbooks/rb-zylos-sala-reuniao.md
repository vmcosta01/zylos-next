# Runbook: sala de reunião própria, cifragem, visitantes (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-live-comm`, `crates/zylos-sala-cripto`, `apps/zylos-gateway`, `apps/zylos-cockpit`

## 1. O que é
A sala de reunião é uma chamada de áudio e vídeo dentro do zylos.
O dono cria a sala e manda convites. Quem entra por convite do dono já entra aprovado.
Quem entra por outro convite fica na sala de espera até o dono aprovar.
O gateway repassa a sinalização entre quem foi aprovado.

A mídia pode ir direto entre os navegadores, em malha P2P, até 8 pessoas.
Com `ZYLOS_SFU_PORTA` definida, cada pessoa abre uma conexão só com o gateway.
O SFU embutido repassa áudio e vídeo dentro da sala, até 16 pessoas por sala.
O servidor TURN embutido ajuda quando a rede não deixa passar direto.

A sala tem convites fortes, DTLS-SRTP obrigatório e, com a cifragem de ponta a ponta,
o servidor repassa quadros cifrados e não consegue ver nem ouvir.
O agente pode ouvir a reunião, transcrever com quem falou, responder por voz quando chamado
pelo nome e gerar ata e tarefas no fim.

## 2. Nível Júnior: passo a passo
Para entrar numa sala, abra o link da sala no navegador.
O link tem a forma `/sala/<id>#convite=<token>`.
O token fica depois do `#`. O navegador não manda esse token ao servidor.

Dê seu nome. Libere câmera e microfone quando o navegador pedir.
A câmera só pode ser pedida na rota da sala. O microfone também pode ser pedido no chat, para o ditado.
Em outras páginas do zylos, a permissão fica desligada.

Se aparecer a sala de espera, espere o dono aprovar.
Não feche a página. O dono aprova pela tela da sala.

Se a conexão cair, espere. A página mostra "A conexão caiu. Voltando para a reunião…".
Ela tenta voltar por 2 minutos, sem pedir nova aprovação.
Se passar dos 2 minutos, entre de novo pelo link.

Para gravar, só o dono pede. Cada pessoa na chamada aceita ou recusa.
Se alguém recusar, a gravação não começa e aparece quem recusou.
Se alguém entrar depois, a gravação pausa e essa pessoa precisa aceitar.

Para sair, feche a página ou use o botão de sair da sala.
Se o dono sair, a gravação e o agente que ouve param.
O dono precisa ligar de novo.

Se nada aparecer, pare e peça ajuda.
Diga o que você fez e o que apareceu na tela.
Não invente comando. O código não oferece um comando de terminal para entrar na sala.

## 3. Nível Pleno: comandos, variáveis e falhas
A sala é usada pela página do navegador e pelas rotas do gateway.
O código não oferece um comando de terminal para criar sala, convite ou agenda.

### Rotas
| Rota | Para que serve |
|---|---|
| `POST /api/v1/salas` | Cria a sala. Precisa de login. |
| `POST /api/v1/salas/:id/convites` | Cria convites. Precisa de login. |
| `GET /sala/:id/sinal` | WebSocket da sala. Sem login. O convite é a credencial. |
| `POST /api/v1/salas/agenda` | Marca uma reunião na agenda. |
| `GET /api/v1/salas/agenda` | Lista as reuniões marcadas. |
| `DELETE /api/v1/salas/agenda/:id` | Desmarca uma reunião. |
| `POST /api/v1/execucoes/:id/visitante` | Cria link só de leitura de uma execução. |
| `GET /api/v1/visitante/:token` | Abre o link de visitante. Sem login. |
| `DELETE /api/v1/visitantes/:id` | Revoga um link de visitante. |

### Variáveis
| Variável | Para que serve |
|---|---|
| `ZYLOS_SFU_PORTA` | Liga o SFU embutido. Sem ela, a sala segue em malha P2P. |
| `ZYLOS_SFU_IP` | IP anunciado para o SFU. |
| `ZYLOS_TURN_IP_PUBLICO` | IP público visto pelos clientes. Liga o TURN. |
| `ZYLOS_TURN_PORTA` | Porta do TURN. Padrão 3478. |
| `ZYLOS_TURN_PORTAS` | Faixa de retransmissão. Padrão `49160-49559`. |
| `ZYLOS_TURN_SO_RETRANSMISSAO` | Com `1`, toda a mídia passa pelo servidor. |
| `ZYLOS_TURN_TLS_DOMINIO` | Domínio do TURN por TLS. |
| `ZYLOS_TURN_TLS_CERT` | Certificado PEM do domínio. |
| `ZYLOS_TURN_TLS_CHAVE` | Chave PEM do domínio. |
| `ZYLOS_TURN_TLS_PORTA` | Porta do TURN por TLS. Padrão 443. |
| `ZYLOS_TRANSCRICAO_URL` | Endereço do provedor de transcrição. Sem ela, a fala é transcrita no próprio PC, depois de `zylos fala baixar`. |
| `ZYLOS_TRANSCRICAO_MODELO` | Modelo de transcrição. |
| `ZYLOS_TRANSCRICAO_IDIOMA` | Idioma da transcrição. |
| `ZYLOS_TRANSCRICAO_CHAVE` | Chave do provedor de transcrição. |
| `ZYLOS_SALA_ATA_BOT` | Bot que escreve a ata. |
| `ZYLOS_SALA_AGENTE_BOT` | Bot que responde por voz. |
| `ZYLOS_SALA_AGENTE_NOME` | Nome pelo qual o agente é chamado. Padrão `zylos`. |
| `ZYLOS_FALA_URL` | Endereço da API de voz. Sem ele, fala a voz escolhida para o bot nas Preferências (F49.21), se baixada ali ou com `zylos voz baixar`; se não, outra que já esteja baixada. O painel só usa este endereço se for desta máquina. |
| `ZYLOS_FALA_MODELO` | Modelo de voz. Padrão `tts-1`. |
| `ZYLOS_FALA_VOZ` | Voz pedida a `ZYLOS_FALA_URL`, a mesma para todos os bots. Padrão `alloy`. |
| `ZYLOS_FALA_CHAVE` | Chave da API de voz. |
| `ZYLOS_ESPEAK` | Programa `espeak-ng` que dá a pronúncia às vozes Faber, Grace e Thiago. Padrão: o instalado no Windows ou o do PATH. |
| `ZYLOS_SALA_CONTROLE` | Com `1`, liga o controle remoto. |
| `ZYLOS_SALA_GUARDA_DIAS` | Prazo de guarda em dias, de 1 a 3650. |
| `ZYLOS_SALA_PRECO_BANDA_GB` | Preço por GB de banda. |
| `ZYLOS_SALA_PRECO_GPU_HORA` | Preço por hora de GPU. |
| `ZYLOS_SALA_PRECO_ATA` | Preço da ata. |
| `ZYLOS_SALA_GRAVACAO_MAX_MB` | Tamanho máximo da gravação. |

### Falhas e consertos
| Falha | Causa | Conserto |
| A câmera não abre | A página não está na rota da sala | Abra `/sala/<id>` e libere de novo |
| Fica na sala de espera | O dono ainda não aprovou | Peça ao dono para aprovar |
| Ninguém vê o vídeo | A pessoa ainda não foi aprovada | Espere a aprovação do dono |
| A conexão cai e não volta | Passaram 2 minutos | Entre de novo pelo link |
| A gravação não começa | Alguém recusou ou ainda não aceitou | Peça aceite de todos |
| A gravação pausa | Alguém entrou depois | Quem entrou precisa aceitar |
| A mídia não passa direto | Rede bloqueia a conexão direta | Defina `ZYLOS_TURN_IP_PUBLICO` |
| O agente não ouve | O dono não ligou o agente | O dono liga pela tela da sala |
| A ata não aparece | O dono não pediu a ata | O dono pede com `{"tipo":"gerar_ata"}` |
| O controle remoto não funciona | `ZYLOS_SALA_CONTROLE` não está `1` | Defina `ZYLOS_SALA_CONTROLE=1` |

### Transcrição no próprio PC

O motor de fala é `crates/zylos-fala`, sobre a cópia do reconhecedor em `crates/tinyasr`. A sala, o ditado do chat e os rascunhos usam o mesmo modelo.

1. Rode `zylos-cli fala baixar` uma vez. São 34 MB, conferidos pelo SHA-256.
2. Rode `zylos-cli fala estado` para ver se o modelo está pronto e em que pasta.
3. Trecho em que o motor teve dúvida e todo valor em dinheiro saem com `«?revisar»`: confira no áudio.

Itens da F97: 97.1 (motor de fala, que baixa e confere o modelo e marca o que precisa de revisão), 97.2 (rascunho rápido em `zylos-cli audiencia --rascunho` e `zylos-cli ensinar roteiro --rascunho`; a versão final continua sendo a do whisper), 97.3 (sala de reunião sem serviço de fora quando `ZYLOS_TRANSCRICAO_URL` não está definida) e 97.4 (ditado no chat).

## 4. Nível Sênior: decisões, limites e riscos
Convites têm 256 bits. Só o sha256 do token fica guardado.
O convite do dono vale até 20 usos. Convite de convidado vale até 5 usos.
A validade máxima é 30 dias. Tentativas erradas por origem são limitadas.
O bloqueio é de 5 a 10 minutos.

Toda oferta e resposta SDP passa por `exigir_dtls_srtp`.
Mídia sem criptografia, fingerprint fraca ou chave SDES em texto são recusadas.
Fingerprints aceitas: `sha-256`, `sha-384` e `sha-512`.

A malha P2P aguenta até 8 participantes. O SFU aguenta até 16 por sala.
O SFU tem no máximo 256 conexões no total.
O TURN tem no máximo 32 portas de retransmissão por pessoa.
A credencial TURN dura 8 horas e é própria de cada pessoa aprovada.
O segredo do TURN é sorteado a cada subida do gateway.

O agente que ouve usa áudio de 16 kHz.
Falas são cortadas por energia: fim após 700 ms de silêncio, máximo de 15 s.
Só o dono liga e desliga o agente. Todos na chamada veem quando ele está ouvindo.

Com o agente ligado, o robô do bot que responde (`ZYLOS_SALA_AGENTE_BOT`) aparece ao lado dos vídeos, com o nome e o estado: ouvindo, pensando ou falando.
A forma e a cor dele se trocam em Preferências, "Robôs dos bots"; ficam em `robo.json`, na pasta do bot. Sem o arquivo, vale o robô automático do nome.
Cada navegador desenha o rosto e move a boca pelo volume da voz que está tocando.
O rosto não manda nem guarda nada.
Se o áudio não puder ser medido, a voz toca igual e a boca fica fechada.
Quem pede menos movimento no sistema vê o rosto parado.

A gravação só funciona no modo SFU. Na malha P2P a mídia não passa pelo servidor.
Cada pessoa vira uma trilha de áudio em Ogg Opus e uma de vídeo em IVF ou H.264.
O tamanho padrão máximo é 4 GB.

A cifragem de ponta a ponta usa SFrame, RFC 9605, AES-128-GCM.
O grupo de chaves usa MLS, RFC 9420.
Todos do grupo conhecem as chaves de todos.
Um membro poderia forjar quadros em nome de outro.
Contra troca do pacote de chaves, todos comparam o `codigo_de_seguranca` em voz alta.

O controle remoto é desligado por padrão.
Ele precisa de `ZYLOS_SALA_CONTROLE=1` e do gateway com a feature `input-injection`, que vem ligada.
O dono aprova por até 30 minutos. O padrão é 5 minutos.
Mexer no mouse devolve o controle ao dono na hora.

Por padrão nada é apagado. Atas e gravações ficam para sempre.
Só com `ZYLOS_SALA_GUARDA_DIAS` definido, a varredura apaga o que passou do prazo.
A varredura roda 1 minuto depois da subida e depois a cada 6 horas.
A agenda fica em `<casa do zylos>/salas/agenda.json` e não é apagada pela guarda.

O custo por hora conta banda que sai do servidor no SFU.
A conta é `n×(n−1)×1,24 Mbit/s`. A malha P2P não paga banda.
Também entram transcrição por minuto, GPU por hora, gravação por GB por mês e ata.

## 5. Itens cobertos
| Item | O que entrega | Onde está no código |
|---|---|---|
| 49.1 | Câmera só na rota da sala; microfone nela e na página do cockpit, para o ditado (97.4) | `apps/zylos-gateway/src/security_headers.rs`, `crates/zylos-live-comm/src/security.rs` |
| 49.3 | Convites fortes e DTLS-SRTP obrigatório | `crates/zylos-live-comm/src/sala.rs` |
| 49.4 | Sinalização, página da sala, sala de espera e aprovação do dono | `crates/zylos-live-comm/src/salas.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.5 | Consentimento para gravar, com registro de quem aceitou | `crates/zylos-live-comm/src/salas.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.6 | Sala em grupo com SFU `str0m` embutido | `apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.7 | Agente participante que ouve e transcreve ao vivo, com quem falou | `apps/zylos-gateway/src/sala_escuta.rs`, `apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs` |
| 49.8 | Ata e tarefas automáticas no fim | `crates/zylos-live-comm/src/ata.rs`, `apps/zylos-gateway/src/sala_ata.rs`, `apps/zylos-gateway/src/sala_api.rs` |
| 49.9 | Agenda de reuniões completa | `crates/zylos-live-comm/src/reunioes.rs`, `apps/zylos-gateway/src/sala_agenda.rs` |
| 49.10 | Servidor TURN em Rust embutido com credenciais de vida curta | `apps/zylos-gateway/src/sala_turn.rs`, `apps/zylos-gateway/src/sala_turn/tcp.rs`, `apps/zylos-gateway/src/sala_turn/cota.rs` |
| 49.11 | Agente participante: chamado pelo nome responde por voz e vê a tela mostrada a ele | `crates/zylos-live-comm/src/agente_sala.rs`, `apps/zylos-gateway/src/sala_voz.rs`, `apps/zylos-gateway/src/sala_tela.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.12 | Estimativa de custo por hora de reunião | `crates/zylos-contrato/src/lib.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.13 | Prazo de guarda LGPD | `apps/zylos-gateway/src/sala_guarda.rs` |
| 49.14 | Gravação com uma trilha por pessoa, sincronizada | `apps/zylos-gateway/src/sala_gravacao.rs`, `apps/zylos-gateway/src/sala_sfu.rs`, `apps/zylos-gateway/src/sala_api.rs` |
| 49.15 | Controle remoto durante a chamada, com aprovação e prazo | `crates/zylos-live-comm/src/controle.rs`, `apps/zylos-gateway/src/sala_controle.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.16 | Sala pelo celular: navegador do Android e do iPhone | `apps/zylos-cockpit/src/components/sala.rs` |
| 49.18 | Sala cifrada de ponta a ponta: o servidor repassa sem conseguir ver nem ouvir | `crates/zylos-sala-cripto/src/sframe.rs`, `crates/zylos-sala-cripto/src/grupo.rs`, `apps/zylos-gateway/src/sala_api.rs`, `apps/zylos-cockpit/src/components/sala_cifra.rs` |
| 49.19 | Rosto do agente, com a boca no ritmo da voz | `apps/zylos-cockpit/src/components/sala_rosto.rs`, `apps/zylos-cockpit/src/components/sala.rs` |
| 49.20 | Um robô para cada bot, com forma e cor que se troca | `crates/zylos-contrato/src/robo.rs`, `apps/zylos-gateway/src/robos.rs`, `apps/zylos-cockpit/src/components/robo.rs`, `apps/zylos-cockpit/src/components/robos_painel.rs` |
| 49.21 | Uma voz para cada bot, com amostra e download na tela | `crates/zylos-contrato/src/voz.rs`, `crates/zylos-rag/src/voz/locutor.rs`, `apps/zylos-gateway/src/vozes.rs`, `apps/zylos-gateway/src/voz_api.rs`, `apps/zylos-cockpit/src/components/voz_do_bot.rs` |
| 61.14 | Link de visitante: mostrar uma execução a alguém sem conta, só leitura, que expira | `apps/zylos-gateway/src/execucoes_api.rs` |
| 78.10 | Laboratório de internet ruim: sala de reunião e celular testados em redes simuladas | `crates/zylos-live-comm/src/salas.rs`, `apps/zylos-cockpit/src/components/sala.rs`, `tests/zylos-rede-ruim` |

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
Os itens 🟡 são 49.6, 49.7, 49.8, 49.9, 49.10, 49.11, 49.12, 49.13, 49.14, 49.15, 49.16, 49.18, 49.19, 49.20 e 49.21.
Os itens ✅ são 49.1, 49.3, 49.4, 49.5, 61.14 e 78.10.

## Ver também

- [POP — Abrir sala e convidar (Procedimento Operacional Padrão)](../playbooks/pop-sala-abrir.md)
- [Runbook: zylos-auth (rb-zylos-auth)](rb-zylos-auth.md)
- [Runbook: Celular Android pareado com o zylos](rb-zylos-celular.md)
