# Runbook: controle do mouse, teclado e tela do PC (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-ferramentas`, `crates/zylos-agente`, `apps/zylos-desktop`

## 1. O que é
O controle do computador deixa o agente mexer no mouse, no teclado e na tela do PC Windows. Quem faz a ação é o app desktop, não o gateway. O gateway embutido recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN` e cada chamada vira um `POST <url>/acao` autenticado, só em `127.0.0.1`.

Sem as variáveis, as ferramentas `computador.*` nem aparecem. O desktop passa as duas só com o controle ligado. O desktop aplica as regras, mostra a barra de aviso e para tudo no `Esc`.

## 2. Nível Júnior: passo a passo
Para ligar o controle, abra as Preferências do app desktop e use a tela "Controle do computador".

O controle vem desligado por padrão. A chave é `controle_computador.ligado` no `desktop.json`.

Para usar, peça ao bot algo que mexa na tela. O bot pede aprovação antes de agir. Aprovada uma vez numa execução, a mesma ferramenta vale para as próximas chamadas dela na mesma execução.

Enquanto o agente age, aparece a barra no topo: "Zylos: o agente está controlando o computador". A barra some 20 s depois da última ação.

Para parar tudo na hora, aperte `Esc`. O `Esc` para todas as sessões, cancela a execução no gateway e avisa por notificação. As ações seguintes da execução parada são recusadas.

Se você mexer no mouse, o agente pausa por 3 s. Se o cursor andou mais de 4 px desde o último clique, a ação é recusada.

Se algo travar, aperte `Esc` e peça ajuda. Não há comando de terminal para ligar ou desligar o controle.

## 3. Nível Pleno: comandos, variáveis e falhas

### Ferramentas

| Ferramenta | O que faz |
|---|---|
| `computador.listar_janelas` | Lista as janelas abertas |
| `computador.focar_janela` | Foca uma janela |
| `computador.capturar_tela` | Captura a tela |
| `computador.clicar` | Clica no mouse |
| `computador.digitar` | Digita texto |
| `computador.tecla` | Aperta uma tecla |
| `computador.achar` | Acha um elemento da tela pela descrição |

As ferramentas são registradas só quando o gateway recebe `ZYLOS_COMPUTADOR_URL` e `ZYLOS_COMPUTADOR_TOKEN`.

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_COMPUTADOR_URL` | Endereço do servidor local do desktop |
| `ZYLOS_COMPUTADOR_TOKEN` | Token por processo do servidor local |
| `ZYLOS_VLM_OCR_URL` | Servidor compatível com o dots.mocr; a captura também traz o texto lido da tela |
| `ZYLOS_VLM_OCR_CHAVE` | Chave do servidor de leitura de texto |

### Rotas

| Rota | Onde |
|---|---|
| `/acao` | Servidor local do desktop, em `127.0.0.1` |

### Comandos

| Comando | O que faz |
|---|---|
| `zylos-cli doutor` | Diagnóstico desta máquina; lê `~/.zylos/computador.json` |
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot e acompanha a aprovação |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que uma execução está esperando |

### Arquivos

| Arquivo | O que guarda |
|---|---|
| `desktop.json` | `controle_computador.ligado` e `apps_por_bot` |
| `~/.zylos/computador.json` | Medidas de captura, clique e parada |
| `<dados>/computador/<execução>/` | Um print por ação, que vai para o rastro |

### Regras

Cada bot só age em janelas dos aplicativos liberados para ele, em `apps_por_bot`. Bot sem lista não usa o computador.

O casamento é por nome do processo ou por título da janela. As janelas do próprio Zylos nunca são alvo.

Títulos bloqueados por padrão: senhas, bancos e Pix. Com uma janela bloqueada em foco, não há captura. Texto nunca vai para campo de senha nem para janela com cara de login.

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| As ferramentas `computador.*` não aparecem | Controle desligado nas Preferências | Ligue o controle na tela "Controle do computador" |
| O agente não age numa janela | App não está em `apps_por_bot` do bot | Libere o app para o bot nas Preferências |
| A ação é recusada | A tela mudou desde o print | Peça ao bot para capturar a tela de novo |
| O agente para sozinho | Você mexeu no mouse | Espere a pausa de 3 s e continue |
| A mesma ação se repete | Quatro cliques ou teclas iguais seguidos | A 4ª ação igual é recusada; mude o pedido |
| A barra não some | Ação nos últimos 20 s | Espere 20 s sem ação |

## 4. Nível Sênior: decisões, limites e riscos

O desktop abre um servidor só em `127.0.0.1`, com um token novo a cada partida. O gateway expõe `computador.*` com aprovação por padrão.

Aprovada uma vez numa execução, a mesma ferramenta vale para as próximas chamadas dela na mesma execução. O `Esc` continua parando.

O `Esc` que cai logo depois de uma tecla do próprio agente é ignorado.

O rastro guarda só os campos declarados. O texto digitado não vai para o rastro.

Cada ação tem número de rodada. Clicar, digitar e tecla com print velho são recusados.

Antes de clicar ou digitar, o código compara um print novo com o último visto. Mais de 10 bits de diferença recusa a ação.

A barra usa `WDA_EXCLUDEFROMCAPTURE` e `content_protected(true)`. A barra fica fora do print.

O controle anota teclas e botões pressionados e, ao parar, solta tudo. `soltar_tudo` solta teclas e botões; `parar_tudo` roda em outra thread.

A medição guarda p50 e p95 de captura, clique e parada. O `zylos-cli doutor` lê `~/.zylos/computador.json`.

Comandos instantâneos sem modelo: "rolar", "voltar", "próxima aba" e "digitar X" viram `computador.tecla` ou `computador.digitar` sem chamar o modelo. O casamento é de frase inteira. Se a ferramenta der certo, a resposta final também sai sem modelo. Se der erro, o modelo assume.

`computador.achar` recorta a região pedida, pergunta o ponto ao modelo de visão do próprio bot e confere que caiu dentro da imagem. Sem achar, diz que não achou em vez de chutar. Não clica: devolve o ponto para `computador.clicar`.

A janela "alvo" transparente mostra círculo e rótulo no ponto do clique 250 ms antes.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 19.G1 | Ferramentas `computador.*` | `zylos-ferramentas/src/computador.rs` |
| 19.G2 | Modo assistido | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 19.G3 | Regras | `apps/zylos-desktop/src-tauri/src/computador/regras.rs` |
| 46.2 | Parada de emergência e concessão com prazo | `apps/zylos-desktop/src-tauri/src/computador/` |
| 65.12 | Comandos instantâneos sem modelo | `crates/zylos-agente/src/comando_rapido.rs` |
| 67.1 | O humano retoma na hora | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.2 | Nada fica apertado ao parar | `apps/zylos-desktop/src-tauri/src/computador/maquina.rs` |
| 67.3 | A barra do zylos fica fora do print | `apps/zylos-desktop/src-tauri/src/` |
| 67.4 | Ação aprovada só roda se a tela ainda for a mesma | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.5 | Trava de repetição | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.6 | Vários monitores e coordenadas de 0 a 1 | `apps/zylos-desktop/src-tauri/src/computador/maquina.rs` |
| 67.7 | Rastro sem o texto digitado | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.8 | Cada ação tem número de rodada | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.9 | Conferir o resultado, barato primeiro | `apps/zylos-desktop/src-tauri/src/computador/regras.rs` |
| 67.10 | Clique por descrição | `crates/zylos-agente/src/achar_na_tela.rs` |
| 67.11 | Medidor e diagnóstico do controle | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |
| 67.12 | Mostrar na tela o que o bot vai fazer | `apps/zylos-desktop/src-tauri/src/computador/mod.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 46.2, 65.12, 67.1, 67.3, 67.4, 67.6, 67.10 e 67.12.
