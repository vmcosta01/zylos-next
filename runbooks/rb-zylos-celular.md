# Runbook: Celular Android pareado com o zylos

**Data:** 2026-12-15 · **Escopo:** pareamento, bots e controle do aparelho, saúde e despareamento.
**Público:** a pessoa dona do zylos (que não programa) e o próprio agente zylos executando o procedimento.

## Visão Geral

O acesso pelo celular (fase F29) é uma porta própria do gateway, desligada por padrão:
`ZYLOS_CELULAR=1` liga, e o endereço padrão é `0.0.0.0:3918` (`ZYLOS_CELULAR_ENDERECO` muda).
O PC gera um certificado próprio (TLS 1.3) guardado em `ZYLOS_CELULAR_DIR` (padrão `~/.zylos/celular`),
e o app Android só confia nele pela impressão digital SHA-256 que vem no QR de pareamento.
O QR tem o formato `zylos://parear?c=<código>&e=<ip:porta>&f=<sha256>&n=<nome do PC>`.
A porta serve o mesmo roteador do gateway, mas com uma trava por fora (`so_celular`):
só umas rotas listadas passam, e o resto dá 403; aparelho pendente só consulta `GET /api/v1/celular/eu`.
No PC há um serviço de "visão remota" que retransmite a tela do computador para o app; os módulos estão
em `apps/zylos-gateway/src/celular/` (mod `acesso`, `porta`, `tls`, `visao`) e o app falando MCP é o
crate `crates/zylos-mobile`. As mensagens que o PC e o app trocam pelo canal estão no crate
`crates/zylos-celular-canal`; quando o app e o PC têm versões diferentes do protocolo (`VERSAO`), atualize os dois.
O acesso de fora de casa usa o túnel do crate `crates/zylos-celular-tunel`, ligado pelo `fora.rs` (item 32.12 do plano).
Para testes de interface no aparelho existe o subcomando `zylos mobile`.

## Nível Senior

Decisões de arquitetura que explicam o desenho:

| Decisão | O que é | Por quê |
|---|---|---|
| Porta separada (3918) | Segundo listener com o mesmo roteador e trava própria (`acesso::so_celular`) | O celular não precisa alcançar rotas de administração; a lista fechada evita vazar provedores, chaves, cofre e aprovação |
| Certificado próprio com pinning | O app fixa o SHA-256 do certificado que veio no QR (`tls.rs`) | Sem autoridade certificadora; um impostor com outro certificado é recusado |
| Pareamento só em rede privada | `origem_privada` aceita RFC 1918, Tailscale (100.64/10), link-local, ULA e loopback, com limite de 5 pedidos por minuto por origem (`PEDIDOS_POR_MINUTO`) | O código de pareamento é o segredo; só quem já está na rede da pessoa pode tentar |
| Túnel para fora de casa (`fora.rs`) | `iroh` leva os mesmos bytes TLS; só entra chave registrada em casa por aparelho ativo | Sem porta aberta no roteador e sem servidor que leia o conteúdo |
| Visão remota fechada (`visao.rs`) | Cada rota tem a lista do que pode sair; o resto devolve `{}` | Campo novo do estado interno não vaza por acidente |
| Reconferência de token a cada 5 s em streams | `acesso::RECONFERIR_A_CADA` | Aparelho revogado perde a conexão viva em até 5 segundos |

Alternativa recusada: reusar a porta principal do gateway (127.0.0.1:3000) com o mesmo login da web.
Recusada porque o app não tem sessão local do PC e a superfície de ataque ficaria grande demais.

## Nível Pleno

Variáveis de ambiente (todas opcionais, exceto `ZYLOS_CELULAR` para ligar a porta):

| Variável | Para quê | Padrão |
|---|---|---|
| `ZYLOS_CELULAR` | Liga a porta (`1`, `true`, `sim`, `ligado`) | desligada |
| `ZYLOS_CELULAR_ENDERECO` | Endereço de escuta da porta do celular | `0.0.0.0:3918` |
| `ZYLOS_CELULAR_ENDERECOS` | Lista de endereços que entram no QR, separada por vírgula | IP da LAN e do Tailscale |
| `ZYLOS_CELULAR_DIR` | Pasta do certificado e da chave | `~/.zylos/celular` |
| `ZYLOS_ADB` / `ZYLOS_ADB_SERIAL` | Caminho do `adb` e serial do aparelho para os testes de fluxo | detectado |
| `ZYLOS_CELULAR_FORA` | Liga o acesso pela internet (`1`); só vale com `ZYLOS_CELULAR` | desligado |
| `ZYLOS_CELULAR_PONTES` | Pontes próprias do túnel, separadas por vírgula; lista errada desliga o túnel | pontes públicas do `iroh` |
| `ZYLOS_CELULAR_MAX_APARELHOS` | Limite de aparelhos pareados | ver código |

Rotas relevantes (porta do celular, TLS):

| Rota | Método | Uso |
|---|---|---|
| `/api/v1/celular/parear` | `POST` | Única rota sem token: consome o código do QR |
| `/api/v1/celular/eu` | `GET` | Estado do próprio aparelho (pendente ou ativo) |
| `/api/v1/celular/eu` | `DELETE` | O aparelho se desparea sozinho |
| `/api/v1/celular/eu/fora` | `POST` | O aparelho registra a chave do túnel; só pela rede privada |
| `/api/v1/celular/canal` | `GET` (WebSocket) | Canal por onde o PC pede ações ao app; cada ação só sai com o controle permitido no PC |

Checklist de operação:

1. Gateway no ar (`GET /api/v1/health` responde).
2. Porta do celular ligada no desktop (chave "Permitir acesso do celular") ou `ZYLOS_CELULAR=1`.
3. Aparelho Android e PC na mesma rede privada (Wi-Fi de casa, Tailscale, ou USB via `adb reverse`).
4. QR lido pelo app; pareamento confirmado no PC.

Problemas comuns:

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| App não abre nada | Porta do celular desligada | Ligar "Permitir acesso do celular" no desktop |
| App recusa o certificado | PC trocou de identidade ou QR velho | Gerar QR novo no desktop |
| Pareamento recusado | Fora da rede privada ou passou do limite de 5 pedidos/minuto | Entrar na mesma rede e esperar um minuto |
| Porta do celular fechou para o aparelho | 10 erros de código acumulados | Reiniciar o gateway para reabrir |
| Fora de casa o app não acha o PC | "Usar fora de casa" desligado, app nunca aberto em casa depois de ligar, ponte fora do ar ou aparelho revogado | Ver `erro_fora` em `GET /hermes/desktop/relay/celular`; ligar a chave e abrir o app em casa |
| Pareou e não vê nada | Papel do aparelho só permite leitura | Pedir confirmação no PC ou usar papel com mais permissão |

## Nível Júnior — passo a passo

Cada passo diz o que fazer, o comando exato e o que se espera ver.

**Passo 1 — Conferir o gateway.**
Entrada: nada. Fazer: no navegador do PC, abrir `http://127.0.0.1:3000/api/v1/health`.
Saída esperada: uma resposta de saúde do gateway (algo como `{"status":"ok"}`).
Se não responder, rodar antes o runbook de saúde do daemon.

**Passo 2 — Ligar a porta do celular.**
Entrada: desktop aberto. Fazer: ligar a chave "Permitir acesso do celular" no desktop
(o equivalente a `ZYLOS_CELULAR=1`). A porta passa a escutar em `0.0.0.0:3918`
(ou o que estiver em `ZYLOS_CELULAR_ENDERECO`).
Saída esperada: o desktop mostra o botão de gerar o QR de pareamento.

**Passo 3 — Gerar o QR e parear.**
Entrada: PC e celular na mesma rede privada. Fazer: clicar em gerar QR no desktop e ler
o QR com o app do zylos no Android. O app consulta `POST /api/v1/celular/parear` com o código
do QR e depois consulta `GET /api/v1/celular/eu`.
Saída esperada: no PC aparece um aparelho pendente esperando confirmação; confirme.
Gate de decisão: se o pareamento for recusado, pare aqui e veja a tabela de problemas comuns.
Não repita o QR mais de 5 vezes em um minuto.

**Passo 4 — Ver o estado do aparelho.**
Entrada: aparelho pareado. Fazer: no app, abrir a tela inicial (o app é o mesmo cockpit do PC,
com menos campos, conforme a visão remota de `celular/visao.rs`).
Saída esperada: lista de execuções e aprovações pendentes, sem dados de configuração nem caminhos de disco.

**Passo 5 — Usar os bots pelo celular.**
Entrada: aparelho ativo. Fazer: pelo app, mandar uma pergunta a um bot
(equivalente a `POST /bots/:nome/perguntar` que o desktop usa) e aprovar ou negar
pedidos de aprovação que aparecerem.
Saída esperada: a execução aparece no cockpit do PC também; o gasto em tokens aparece no detalhe.
Gate: qualquer pedido de aprovação na tela precisa de uma decisão explícita
(aprovar ou negar); nada é aprovado sozinho pelo celular.

**Passo 6 — Controle do aparelho do PC (visão remota).**
Entrada: aparelho ativo com papel que permite mudanças. Fazer: abrir a sessão de visão remota
no app; o que sai pela porta do celular passa pelo filtro de campos (`38.4`), e streams são
reconferidos a cada 5 segundos.
Saída esperada: ver a tela do PC no celular e interagir; imagens em base64 e dados cifrados não passam.

**Passo 6b — Usar fora de casa.**
Entrada: aparelho ativo, PC e celular na rede de casa. Fazer: ligar "Usar fora de casa" na aba do celular
e abrir o app uma vez em casa, até ele mostrar "Pronto para usar fora de casa.".
Saída esperada: com o Wi-Fi do celular desligado, o app mostra "Ligado ao PC pela internet.".
Se não ligar, ler `erro_fora` em `GET /api/v1/hermes/desktop/relay/celular`. "Conexão recusada: chave não
autorizada" no log do gateway quer dizer aparelho revogado ou que ainda não abriu o app em casa.
Para parar só o acesso de fora, desligar a chave; a porta de casa continua.

**Passo 7 — Testar a interface no aparelho (opcional, para o agente).**
Entrada: `adb` instalado e `ZYLOS_ADB` apontando para ele. Fazer:
`zylos mobile --video` com os fluxos `.yaml` do projeto (use `--dispositivo <serial>` para escolher
o aparelho, `--todos` para usar todos os ligados, `--gravar fluxo.yaml` para gravar um fluxo novo
a partir dos toques; Ctrl+C termina).
Saída esperada: pasta de saída com `relatorio.html`, capturas e vídeos; código de saída 1 se algum fluxo falhar.

**Passo 8 — Saúde depois de usar.**
Entrada: nada. Fazer: conferir no PC que a lista de aparelhos mostra só o que você pareou,
e que `GET /api/v1/celular/eu` no app responde com o estado do próprio aparelho.
Saída esperada: um aparelho ativo (ou nenhum, se você despareou).

**Como desfazer o pareamento.**
Entrada: aparelho pareado. Duas maneiras:
1. Pelo próprio aparelho: o app chama `DELETE /api/v1/celular/eu` e o token dele morre.
2. Pelo PC: no desktop, revogar o aparelho na lista de aparelhos pareados
(ou o botão "Trocar identidade do PC", que invalida todos os aparelhos de uma vez).
Saída esperada: o app deixa de responder pela porta do celular (401) e o stream vivo cai em até 5 segundos.
Para desligar tudo, desligar "Permitir acesso do celular" no desktop (a porta para de escutar).

## Referências Cruzadas

- Código: `apps/zylos-gateway/src/celular/` (`acesso.rs`, `porta.rs`, `fora.rs`, `tls.rs`, `visao.rs`),
`crates/zylos-mobile/src/mcp_server.rs`, `apps/zylos-cli/src/mobile.rs`.
- Desenho e ameaças: `docs/f29-celular/ARQUITETURA.md`, `docs/f29-celular/SEGURANCA.md`.
- Runbook pai (estratégia): `runbooks/README.md`. Playbook pai e workflow SOAR: não existe ainda.
- Documento de conceitos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`; índice: `docs/INDICE.md`
(rodar `cargo xtask indice` depois de criar este arquivo).
- O arquivo `.runbook.yaml` deste runbook segue o formato de `crates/zylos-documentos/src/runbook.rs`
(pares `.md` ↔ `.runbook.yaml` do índice de `crates/zylos-documentos/src/indice.rs`).

## Complemento de 2026-12-25: celular pareado, leitura e controle

### Como usar (passo a passo simples)

1. Ligue a porta do celular no desktop, na chave "Permitir acesso do celular".
   Isso liga `ZYLOS_CELULAR=1` e a porta passa a escutar em `0.0.0.0:3918`.
   Se a porta estiver ocupada, ogateway continua de pé.
2. No desktop, gere o QR de pareamento. O QR traz o código, os endereços da rede,
a impressão digital do certificado do PC e o nome do PC.
3. Leia o QR com o app do celular. O celular e o PC precisam estar na mesma rede privada.
O código vale 5 minutos e o pedido pendente vale 2 minutos.
4. No PC, confira o número de 4 dígitos que aparece no celular e confirme o aparelho.
Se recusar, o pedido some e o celular precisa gerar um código novo.
5. Depois da confirmação, o aparelho fica ativo. Por padrão, ele só lê.
Para aprovar pedidos, o papel precisa ser aprovador.
6. Para desligar o acesso, desligue a chave no desktop ou revogue o aparelho no PC.
O aparelho revogado perde as conexões abertas em até 5 segundos.

### Comandos, variáveis e falhas

| Variável | Para quê | Padrão |
|---|---|---|
| `ZYLOS_CELULAR` | Liga a porta do celular | desligada |
| `ZYLOS_CELULAR_ENDERECO` | Endereço de escuta da porta do celular | `0.0.0.0:3918` |
| `ZYLOS_CELULAR_ENDERECOS` | Endereços que entram no QR, separados por vírgula | IP da LAN e do Tailscale |
| `ZYLOS_CELULAR_DIR` | Pasta do certificado e da chave | `~/.zylos/celular` |
| `ZYLOS_CELULAR_MAX_APARELHOS` | Teto de aparelhos pareados | 5 |
| `ZYLOS_RELAY_DB` | Banco do pareamento | ver código |
| `ZYLOS_ADB` | Caminho do `adb` para os testes de celular | `adb` |
| `ZYLOS_ADB_SERIAL` | Serial do emulador ou do aparelho | detectado |
| `ZYLOS_OCR_MODELOS` | Pasta dos modelos de OCR | ver código |

| Rota | Método | Uso |
|---|---|---|
| `/api/v1/celular/parear` | `POST` | Consome o código do QR |
| `/api/v1/celular/eu` | `GET` | Estado do próprio aparelho |
| `/api/v1/celular/eu` | `DELETE` | O aparelho se desparea sozinho |
| `/api/v1/hermes/desktop/relay/pair-code` | `POST` | Gera código e QR |
| `/api/v1/hermes/desktop/relay/pair` | `POST` | O aparelho consome o código |
| `/api/v1/hermes/desktop/relay/devices` | `GET` | Lista os aparelhos |
| `/api/v1/hermes/desktop/relay/devices/:id/confirmar` | `POST` | Ativa o aparelho pendente |
| `/api/v1/hermes/desktop/relay/devices/:id/recusar` | `POST` | Apaga o aparelho pendente |
| `/api/v1/hermes/desktop/relay/devices/:id/papel` | `POST` | Troca o papel do aparelho |
| `/api/v1/hermes/desktop/relay/tokens/revoke` | `DELETE` | Revoga o aparelho |
| `/api/v1/hermes/desktop/relay/celular` | `GET` | Diz se a porta está ligada |
| `/api/v1/hermes/desktop/relay/trocar-identidade` | `POST` | Certificado novo e aparelhos zerados |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O app não abre nada | A porta do celular está desligada | Ligar a chave no desktop |
| O app recusa o certificado | O PC trocou de identidade ou o QR é velho | Gerar um QR novo |
| O pareamento é recusado | Origem fora da rede privada ou mais de 5 pedidos por minuto | Entrar na mesma rede e esperar um minuto |
| O pareamento fecha por 5 minutos | 10 códigos errados seguidos | Esperar e gerar um código novo |
| O aparelho não aparece no PC | O pedido pendente venceu em 2 minutos | Gerar um QR novo |
| O celular só lê e não aprova | O papel do aparelho é Leitor | Trocar o papel para aprovador no PC |
| O celular perdeu a conexão | O aparelho foi revogado | Parear de novo |

### Limites e riscos

- O código de pareamento vale 5 minutos. O pedido pendente vale 2 minutos.
- O token do aparelho vence depois de 30 dias sem uso.
- O teto é de 5 aparelhos pareados.
- O pareamento só aceita origem de rede privada e no máximo 5 pedidos por minuto por origem.
- O aparelho pendente só consulta `/api/v1/celular/eu`.
- O que sai para o celular é uma lista fechada de campos. Campo novo não sai até entrar na lista.
- O certificado é próprio do PC, com TLS 1.3. O app fixa a impressão digital que veio no QR.
- Trocar a identidade do PC gera um certificado novo e zera os aparelhos.
- O código não oferece um comando para isso: o pareamento é feito pelo QR e pela tela do PC.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 25.3 | Pareamento por QR, papéis de leitor e aprovador e service worker do cockpit | `relay_api.rs`, `qr_svg`, `celular/acesso.rs`, `sw.js` |
| 38.2 | Token conferido em toda rota, validade do aparelho, teto de aparelhos e queda das conexões ao revogar | `relay_api.rs`, `celular/acesso.rs` |
| 38.3 | Celular só lê por padrão, com papel por aparelho | `celular/acesso.rs` |
| 38.4 | Saída para o celular em lista fechada de campos | `celular/visao.rs` |
| 29.A1 | Pacote de documentos F29 com revisão de juiz diferente do autor | `docs/f29-celular/` |
| 29.B1 | Pareamento guarda a identidade de quem gerou e usa token `zyl_cel_` | `relay_api.rs` |
| 29.B2 | Limite de tentativas do pareamento | `celular/acesso.rs`, `relay_api.rs` |
| 29.B3 | Certificado próprio e QR com endereços e impressão digital | `celular/tls.rs` |
| 29.B4 | Porta do celular, `so_celular`, `/celular/parear` e `/celular/eu` | `celular/porta.rs`, `celular/acesso.rs` |
| 29.B6 | Desktop e cockpit com preferência Celular, QR e aparelhos online | `apps/zylos-desktop/e2e/src/celular.rs`, `apps/zylos-cockpit/src/components/phone_relay_panel.rs` |
| 29.C1 | Trait `Aparelho` com `AparelhoAdb` | `mobile.rs` |
| 29.C2 | `mobile.parear_wifi` e aparelhos por Wi-Fi | `mobile.rs` |
| 29.C3 | Aprovação por alvo, com aparelho real pedindo aprovação | `mobile.rs` |
| 29.D1 | 20 telas rotuladas e linha de base | `evals/mobile/telas/`, `xtask/src/telas_mobile.rs` |
| 29.D2 | Localização por árvore, OCR e coordenada | `crates/zylos-ferramentas/src/mobile/localizar.rs`, `crates/zylos-ferramentas/src/mobile/ocr.rs` |
| 29.D3 | Verificação depois da ação e modo cuidadoso | `crates/zylos-ferramentas/src/mobile.rs` |
| 29.D4 | 10 tarefas no emulador, relatório e Artemis | `examples/src/tarefas_celular.rs`, `examples/tarefas_celular.rs` |
| 53.2 | Dump repetido com XML validado, até 3 tentativas | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.5 | Modo cuidadoso só aceita "concluído" com prova lida na tela | `crates/zylos-agente/src/lib.rs` |
| 53.6 | Esperar a tela assentar antes de ler | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.7 | Responder pergunta pelo par rótulo-valor | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.10 | Gesto pronto para abrir o painel rápido | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.11 | Tocar interruptores pela borda direita | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.12 | Reler a tela depois de tocar OK, Salvar ou Confirmar | `crates/zylos-ferramentas/src/mobile.rs` |
| 53.13 | Bloquear a mesma ação repetida | `crates/zylos-ferramentas/src/mobile.rs` |
| 61.15 | Acordar o PC pela rede pelo celular | `crates/zylos-ferramentas/src/acordar.rs`, `apps/zylos-gateway/src/acordar_api.rs` |
| 78.10 | Laboratório de internet ruim com sala e celular | `crates/zylos-live-comm/src/salas.rs`, `apps/zylos-cockpit/src/components/sala.rs`, `tests/zylos-rede-ruim` |

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Complemento de 2026-12-26: app do celular Android e telas que os bots enxergam mal

### Como usar (passo a passo simples)

1. Ligar a porta do celular no PC: a chave "Permitir acesso do celular" no desktop (equivalente a `ZYLOS_CELULAR=1`).
O app só fala com o PC quando a porta está ligada.

2. Parear o celular. No PC, gerar o QR e ler com o app do zylos ou digitar o código.
Conferir o número de conferência com o PC. Criar o PIN de 6 dígitos no app.
O token fica guardado no cofre do Android.

3. Abrir a aba Celular no app. Ela mostra o que falta para os bots usarem
o aparelho, parar e retomar, o teclado do zylos, os apps proibidos
e desparear.

4. Deixar o controle desligado até aprovar. O controle começa desligado.
Ligar só quando quiser que os bots usem o celular: ligar "Bots podem usar este celular" no PC
e, no app, ligar o serviço e o teclado do zylos e tocar em "Ligar o controle".

5. Usar o celular como assistente padrão, alvo de compartilhamento e
botão do painel rápido. Isso é o que o item 35.12 entrega.

6. Quando um bot pedir aprovação, abrir o app. O aviso de aprovação
chega no celular. Confirmar com PIN ou biometria.

7. Se a tela for difícil de ler, o bot usa a grade numerada sobre a
captura. O bot toca pelo número da célula, não por chute de pixel.

8. Para parar tudo, tocar em Parar. O Parar não pede PIN.
Cinco PINs errados travam as aprovações.

### Comandos, variáveis e falhas

O código não oferece um comando de terminal para parear, aprovar ou parar.
O uso é pela tela do app e pela aba Celular.

| Item | O que faz |
|---|---|
| Pareamento por QR ou digitando | Liga o celular ao PC |
| Número de conferência | Confere se é o PC certo |
| PIN | Libera a confirmação de aprovação |
| Biometria | Libera a confirmação de aprovação |
| Parar | Para o controle sem pedir PIN |
| Desparear | Tira o vínculo do celular |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| App não abre nada | Porta do celular desligada | Ligar a porta no PC |
| App recusa o certificado | PC trocou de identidade ou QR velho | Gerar QR novo no PC |
| Pareamento recusado | Fora da rede privada ou limite de pedidos | Entrar na mesma rede e esperar |
| Aviso de aprovação não chega | Serviço em primeiro plano desligado | Ligar o serviço em primeiro plano |
| Bot não vê a tela | Árvore de acessibilidade cega | Usar a grade numerada sobre a captura |
| Bot digita errado | Teclado comum do celular | Usar o teclado próprio do zylos |
| Aprovações travadas | Cinco PINs errados | Desbloquear pelo PC |
| Bot diz que fez sem ter feito | Falha de leitura da tela | Conferir a tela final antes de aceitar |

### Limites e riscos

- Os itens deste complemento têm código pronto, mas ainda sem prova em uso real.
O teste guardado para o fim do projeto é um celular de verdade, do pareamento
à revogação.
- O proxy local só escuta em `127.0.0.1` e só repassa `/api/v1/`.
O token do aparelho nunca chega à WebView.
- O aviso de aprovação mostra só o nome do bot e o id da execução.
Nunca mostra resumo nem pergunta.
- O controle do celular começa desligado. Apps proibidos ficam fora do alcance.
- A última árvore válida vale por menos de 750 ms, no mesmo app e na mesma tela.
Ela é marcada como de antes, não como atual.
- A árvore cega vira captura com grade numerada. O bot toca pelo número.
- O fluxo YAML pelo app foi testado num Android 14 simulado.
- O APK só sai no release com a chave de assinatura nos segredos.
- A ponte com as 116 tarefas do android_world espera baixar o emulador deles
no PC, com autorização.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 29.E1 | App Tauri v2 Android com proxy local e TLS fixado | `apps/zylos-celular` |
| 29.E2 | Pareamento no app, token no keystore | `apps/zylos-celular/nucleo/src/pareamento.rs` e `apps/zylos-celular/nucleo/src/cofre.rs` |
| 29.E3 | Cockpit com layout de celular | `apps/zylos-cockpit/src/components/celular_*.rs` |
| 29.E4 | Notificação de aprovação + serviço em primeiro plano | `apps/zylos-celular/nucleo/src/notificar.rs` e `ServicoPrimeiroPlano.kt` |
| 29.F1 | Canal WS de ações e `AparelhoRemoto` | `crates/zylos-celular-canal` e `apps/zylos-gateway/src/celular/` |
| 29.F2 | Plugin Kotlin de acessibilidade + ponte Rust | `apps/zylos-celular/plugin-acessibilidade/` |
| 29.F3 | Travas no celular: chave local, apps proibidos, Parar | `apps/zylos-celular` |
| 29.F4 | Fluxo YAML de exemplo pelo app | `apps/zylos-celular/e2e` e `.github/workflows/celular.yml` |
| 29.G1 | E2E completo no emulador (aprovar pelo celular) | `apps/zylos-celular/e2e` e `.github/workflows/celular.yml` |
| 29.G2 | APK no release | `.github/workflows/release.yml` |
| 29.G4 | Docs do usuário, runbook, POPs, handoff | `docs/celular.md` e `docs/mobile.md` |
| 35.12 | Integração Android: assistente padrão, alvo de compartilhamento e tile | `apps/zylos-celular` |
| 53.1 | Serviço de acessibilidade mínimo (Kotlin) que entrega a árvore sem `uiautomator` | `apps/zylos-celular/plugin-acessibilidade/` |
| 53.3 | Cache da última árvore válida (menos de 750 ms, mesmo app e tela), marcado como de antes | `crates/zylos-ferramentas/src/mobile/retrato.rs` |
| 53.4 | Teclado próprio (IME, Kotlin mínimo) que limpa e digita (com acentos) e confere | `apps/zylos-celular/plugin-acessibilidade` |
| 53.8 | Grade numerada sobre a captura quando não há árvore nem OCR útil | `crates/zylos-ferramentas/src/mobile/grade.rs` |
| 53.9 | Detectar árvore "cega" (só contêineres sem texto) e mandar captura anotada | `crates/zylos-ferramentas/src/mobile/grade.rs` |
| 53.14 | Rodar as 116 tarefas do android_world contra o zylos, pontuadas pelos avaliadores | `crates/zylos-ferramentas/examples/android_world.rs` |
| 53.15 | Ações em lote com espera interna (no `mobile.fluxo`), sem o modelo entre passos | `crates/zylos-ferramentas/src/mobile` |

## Complemento de 2026-12-30: tela do PC no celular (F95)

Itens: 95.1 (ver a tela do PC, com PIN, prazo e Parar na barra), 95.2 (mexer: clique, rolagem,
teclas e texto), 95.3 (vídeo H.264 pela placa de vídeo, com volta para JPEG) e 95.4 (baixar
arquivos de uma pasta escolhida pelo dono e copiar texto do PC).

### Comandos, variáveis e falhas

| O que aparece | Causa | O que fazer |
|---|---|---|
| O app diz que o dono precisa liberar | a permissão do aparelho é `nenhuma` | no PC, em Celular, escolher "só ver" ou "ver e mexer" |
| "Outro celular está com a tela" | há uma sessão aberta (409 `ocupada`) | tocar em Parar na barra do PC, ou esperar o prazo |
| "O PC está sem imagem agora" | tela bloqueada, tela de senha do Windows ou monitor desligado | desbloquear o PC; o zylos não entra na tela de bloqueio |
| Passou a só ver | alguém mexeu no mouse do PC | fechar e abrir de novo em "Ver e mexer" |
| Não deixa mexer (503 `maos`) | o sistema não deu o mouse ao gateway (Linux com Wayland, por exemplo) | usar "só ver" |
| Janela de administrador não obedece | o Windows não aceita cliques de um programa comum nela | é um limite do Windows; não rode o zylos como administrador por causa disso |

Rotas, stream e ritmo: `docs/f95-pc-no-celular/CONTRATOS.md`. O log do gateway diz aparelho, modo,
começo, fim e motivo. A auditoria não guarda o que foi digitado.

## Ver também

- [POP — Parar bot que controla o celular e revogar o pareamento (Procedimento Operacional Padrão)](../playbooks/pop-celular-parar-controle.md)
- [POT: acerto no celular](../playbooks/pot-celular-acerto.md)
- [Runbook: Fase 3 — LIVE_COMM_SYSTEM (AG-UI Streaming + Event Bus + Mobile MCP)](fase3-live-comm.md)
- [Runbook: sala de reunião própria, cifragem, visitantes (zylos)](rb-zylos-sala-reuniao.md)
- [Runbook — zylos-mobile (Mobile MCP Server)](zylos-mobile.md)
- [POP: trazer o zylos para um computador novo](../playbooks/pop-computador-novo.md)
