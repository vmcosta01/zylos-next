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
Para testes de interface no aparelho existe o subcomando `zylos mobile`.

## Nível Senior

Decisões de arquitetura que explicam o desenho:

| Decisão | O que é | Por quê |
|---|---|---|
| Porta separada (3918) | Segundo listener com o mesmo roteador e trava própria (`acesso::so_celular`) | O celular não precisa alcançar rotas de administração; a lista fechada evita vazar provedores, chaves, cofre e aprovação |
| Certificado próprio com pinning | O app fixa o SHA-256 do certificado que veio no QR (`tls.rs`) | Sem autoridade certificadora; um impostor com outro certificado é recusado |
| Pareamento só em rede privada | `origem_privada` aceita RFC 1918, Tailscale (100.64/10), link-local, ULA e loopback, com limite de 5 pedidos por minuto por origem (`PEDIDOS_POR_MINUTO`) | O código de pareamento é o segredo; só quem já está na rede da pessoa pode tentar |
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
| `ZYLOS_CELULAR_MAX_APARELHOS` | Limite de aparelhos pareados | ver código |

Rotas relevantes (porta do celular, TLS):

| Rota | Método | Uso |
|---|---|---|
| `/api/v1/celular/parear` | `POST` | Única rota sem token: consome o código do QR |
| `/api/v1/celular/eu` | `GET` | Estado do próprio aparelho (pendente ou ativo) |
| `/api/v1/celular/eu` | `DELETE` | O aparelho se desparea sozinho |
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

- Código: `apps/zylos-gateway/src/celular/` (`acesso.rs`, `porta.rs`, `tls.rs`, `visao.rs`),
`crates/zylos-mobile/src/mcp_server.rs`, `apps/zylos-cli/src/mobile.rs`.
- Desenho e ameaças: `docs/f29-celular/ARQUITETURA.md`, `docs/f29-celular/SEGURANCA.md`.
- Runbook pai (estratégia): `runbooks/README.md`. Playbook pai e workflow SOAR: não existe ainda.
- Documento de conceitos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`; índice: `docs/INDICE.md`
(rodar `cargo xtask indice` depois de criar este arquivo).
- O arquivo `.runbook.yaml` deste runbook segue o formato de `crates/zylos-documentos/src/runbook.rs`
(pares `.md` ↔ `.runbook.yaml` do índice de `crates/zylos-documentos/src/indice.rs`).
