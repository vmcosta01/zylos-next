# Runbook: Extensão do zylos no Chrome e no Edge
**Data:** 2026-12-25 · **Escopo:** Extensão do zylos para Chrome e Edge (F87): painel ao lado da página, leitura da página anexada, resposta com citação, guarda na coleção de documentos, preenchimento e clique com o sim da pessoa.
**Público:** Quem instala, usa e conserta a extensão no dia a dia.

## Visão Geral

A extensão põe o zylos num painel ao lado da página. Ela lê a página que a pessoa anexar, responde citando o trecho, e guarda a página numa coleção de documentos.

Instalar: no aplicativo, Preferências, "Extensão do navegador", botão "Instalar no navegador". O zylos copia os arquivos para `<dados>/extensao/arquivos`, grava a impressão deles em `<dados>/extensao/instalada.json`, grava `<dados>/extensao/com.zylos.ponte.json` e registra a ponte `com.zylos.ponte` (no Windows, em `HKCU\Software\Google\Chrome\NativeMessagingHosts` e `HKCU\Software\Microsoft\Edge\NativeMessagingHosts`). `<dados>` é `ZYLOS_DADOS`, senão `~/.zylos`. Depois a pessoa abre chrome://extensions (ou edge://extensions), liga "Modo do desenvolvedor", clica em "Carregar sem compactação" e escolhe a pasta mostrada. O Edge mostra um aviso de modo de desenvolvedor que não se desliga.

Primeiro sim: ao clicar no ícone do zylos no navegador, o painel diz "Falta o seu sim"; a pessoa volta às Preferências e clica "Sim, ligar". Antes disso nada passa.

Liberar site: o painel só lê site que a pessoa liberou, no aplicativo. No painel, "Pedir para liberar" manda o pedido; quem libera é a pessoa nas Preferências ("Liberar"). Os bancos, gerenciadores de senha e telas de login mais usados nunca são lidos, nem liberados. A lista está em `crates/zylos-extensao-nucleo/src/sites.rs`; banco pequeno que não esteja nela só fica de fora enquanto você não o liberar. O navegador também precisa dar acesso: clicar no ícone do zylos vale para aquela aba; "Dar acesso aos sites liberados" vale para os sites da lista.

Usar: escolher o bot (o modelo aparece ao lado), "Anexar esta página", "Anexar só o trecho selecionado" ou "Escolher abas" (até 5), perguntar. "Parar" corta na hora. A conversa continua no aplicativo; o texto da página não é gravado nela. "Guardar esta página" põe a página na coleção (padrão "Navegador") com endereço, data e impressão; guardar de novo a mesma página não duplica.

Preencher e clicar: em "O que fazer nesta página" a pessoa escreve o pedido e clica em "Fazer nesta página". O painel mostra a lista do que vai mudar e só preenche depois de "Preencher"; relê cada campo e diz se a página trocou o valor. Clique que pode ter consequência pergunta "Posso clicar?". Cada passo é anotado em `<dados>/extensao/acoes.jsonl` antes de acontecer e depois (sem o que foi digitado); a tela está nas Preferências, "O que ela fez nas páginas". Com 5 MB o arquivo vira `acoes-antigas.jsonl`.

Segurança: senha, código e cartão saem dentro da própria aba, antes de o texto ir ao zylos. Texto que não aparece na tela não vai; só a quantidade é contada. Quadro de outro site fica de fora se o site dele não estiver liberado. Pergunta com página anexada roda sem ferramenta nenhuma, e a página vai cercada como dado, não como ordem. Resposta aparece como texto: link não é clicável, imagem não carrega. Citação que não está na página ganha aviso.

Limites conhecidos: texto por trás de outro elemento e texto sobre imagem de fundo contam como visíveis.

## Nível Senior

| Decisão | O que é | Por quê |
|---|---|---|
| Painel ao lado da página | O zylos abre num painel, não numa janela nova | A pessoa continua vendo a página enquanto pergunta |
| Anotar antes de agir | Se a anotação falha, o passo não acontece | Nada é feito sem deixar rastro |
| Clique incerto não se repete | Sem efeito à vista, o zylos para | Evita enviar ou pagar duas vezes |
| O sim vale para uma tela | Se a tela muda, o sim cai | A página não troca o botão depois da conferência |
| Bot não aprende com página | Pergunta com página não passa pelo aprendizado | Texto de site não vira "lembrança" da pessoa |
| Primeiro sim nas Preferências | O painel pede "Falta o seu sim" e nada passa antes | A pessoa decide ligar, não o navegador |
| Site liberado no aplicativo | O painel só lê site liberado nas Preferências | A leitura depende de uma escolha da pessoa |
| Bancos, gerenciadores de senha e telas de login fora | Esses sites nunca são lidos, nem liberados | Evita ler senha, código e cartão |
| Limpeza dentro da aba | Senha, código e cartão saem antes de o texto ir ao zylos | O dado sensível não sai da aba |
| Pergunta sem ferramenta | Com página anexada, roda sem ferramenta nenhuma | A resposta vem só da página anexada |
| Página cercada como dado | A página vai cercada como dado, não como ordem | O texto da página não manda no zylos |
| Resposta como texto | Link não é clicável e imagem não carrega | Nada da resposta abre por conta própria |
| Citação conferida | Citação que não está na página ganha aviso | A pessoa vê quando a citação não bate |
| Impressão dos arquivos | A ponte confere a impressão dos arquivos | Arquivo trocado faz o painel avisar para reinstalar |
| Porta própria com token novo | A porta fica em 127.0.0.1 com token novo a cada partida | Só o zylos local fala com a extensão |
| Só quem administra a instalação | As rotas do aplicativo são só de quem administra | A decisão e os sites ficam no aplicativo |

## Nível Pleno

Peças:

- `apps/zylos-extensao` (painel em Rust/WASM; no máximo 150 linhas de JavaScript à mão em `estatico/`)
- `crates/zylos-extensao-leitor` (lê a página, preenche, anexa e clica dentro da aba)
- `crates/zylos-extensao-nucleo` (regras: sites, campos, rotas, citação e o que pede o sim)
- `crates/zylos-extensao-ponte` (programa que o navegador abre; confere a impressão dos arquivos e repassa só as rotas da lista)
- `apps/zylos-gateway/src/extensao/` (porta própria em 127.0.0.1 com token novo a cada partida, gravado em `<dados>/extensao/ponte.json`; decisão e sites em `<dados>/extensao/estado.json`)

Rotas do aplicativo (nunca pela porta da extensão):

- GET `/api/v1/extensao/ligacao`
- POST `/api/v1/extensao/ligacao/decidir`
- POST `/api/v1/extensao/sites`
- POST `/api/v1/extensao/sites/remover`
- POST `/api/v1/extensao/desligar`
- POST `/api/v1/extensao/instalar`
- POST `/api/v1/extensao/desinstalar`
- GET `/api/v1/extensao/registro`

A cópia de login para um bot tem runbook próprio: `runbooks/rb-zylos-logins-dos-bots.md`.

Checklist de operação:

- Instalar pelas Preferências e carregar sem compactação a pasta mostrada.
- Dizer "Sim, ligar" nas Preferências antes de usar.
- Liberar o site nas Preferências e dar acesso no navegador.
- Conferir que bancos, gerenciadores de senha e telas de login não são lidos.
- Usar "Anexar esta página", "Anexar só o trecho selecionado" ou "Escolher abas" (até 5).
- Usar "Parar" para cortar na hora.
- Guardar a página com "Guardar esta página" e conferir que não duplica.
- Conferir a citação e o aviso quando ela não está na página.
- Desligar com "Desligar e parar tudo" e conferir que o painel larga o acesso aos sites.
- Montar com `cargo xtask extensao` (precisa de `wasm-bindgen` 0.2.130) e conferir o manifesto e as 150 linhas.

## Nível Junior

Instalar:

1. No aplicativo, abrir Preferências.
2. Abrir "Extensão do navegador".
3. Clicar em "Instalar no navegador".
4. Abrir chrome://extensions (ou edge://extensions).
5. Ligar "Modo do desenvolvedor".
6. Clicar em "Carregar sem compactação".
7. Escolher a pasta mostrada pelo zylos.

Dizer sim:

1. Clicar no ícone do zylos no navegador.
2. Se o painel disser "Falta o seu sim", voltar às Preferências.
3. Clicar em "Sim, ligar".

Liberar site:

1. No painel, clicar em "Pedir para liberar".
2. Nas Preferências, clicar em "Liberar".
3. No navegador, clicar no ícone do zylos para dar acesso à aba, ou usar "Dar acesso aos sites liberados" para os sites da lista.

Preencher:

1. Escrever o pedido em "O que fazer nesta página" e clicar em "Fazer nesta página".
2. Conferir a lista, desmarcar o que não quiser e clicar em "Preencher".
3. Em "Posso clicar?", ler o nome do botão e o motivo antes de "Sim, clicar".
4. Se aparecer "incerto", conferir na página antes de pedir de novo.

Desligar:

1. Nas Preferências, clicar em "Desligar e parar tudo".
2. Conferir que o que estava em andamento parou e o painel largou o acesso aos sites.

## Diagnóstico

| Sintoma | Causa provável | Como conferir | O que fazer |
|---|---|---|---|
| "O zylos está fechado. Abra o aplicativo." | O aplicativo está fechado | Abrir o aplicativo e esperar | O painel religa sozinho em 3 s quando o zylos volta |
| "Falta o seu sim..." | O primeiro sim ainda não foi dado | Abrir as Preferências | Clicar em "Sim, ligar" |
| "A extensão está desligada no zylos." | A extensão foi desligada no aplicativo | Abrir as Preferências | Ligar a extensão nas Preferências |
| "Os arquivos da extensão mudaram. Reinstale pelo zylos." | A impressão não bate: arquivo trocado | Conferir os arquivos em `<dados>/extensao/arquivos` | Reinstalar pelas Preferências |
| O painel não lê o site | O site não foi liberado ou o navegador não deu acesso | Conferir a lista de sites liberados e o acesso no navegador | Liberar nas Preferências e dar acesso no navegador |
| "PDF sem texto (escaneado): instale o tesseract..." | O PDF é só imagem, e o `tesseract` não está no computador | Rodar `tesseract --version` num terminal | Instalar o tesseract com o português, ou copiar o texto do PDF |
| "o PDF passa de 5 MB" | Arquivo grande demais para o canal do navegador | Ver o tamanho do arquivo | Enviar o PDF pela tela de documentos do zylos |
| "a página mudou; olhe de novo" | A tela mudou depois da conferência | Ver se a página se atualiza sozinha | Pedir de novo com a tela parada |
| "não vi efeito; confira antes de repetir" | O clique aconteceu sem mudança à vista | Ver na página e em "O que ela fez nas páginas" | Só pedir de novo se tiver certeza de que não valeu |
| "sem resposta; confira na página" no registro | O zylos ou o navegador fechou no meio do passo | Ver na página se o passo valeu | Conferir à mão; o zylos não repete sozinho |
| "não consegui instalar: Acesso negado" | Outro programa mantém aberto um arquivo da extensão, por mais de 2 s | Ver se o navegador ou o antivírus está usando `<dados>/extensao/arquivos` | Fechar o navegador e reinstalar pelas Preferências |
| "Guardando..." demora | Na primeira vez o zylos carrega o modelo de busca | Esperar; o aviso troca sozinho | Nada, se virar "Guardada." |
| A página não aparece na coleção | "Guardar esta página" não foi usado | Conferir a coleção "Navegador" | Usar "Guardar esta página" |

## Atualizar e tirar

Atualizar: montar com `cargo xtask extensao` (precisa de `wasm-bindgen` 0.2.130) e reinstalar pelas Preferências. Se a impressão não bater, o painel avisa "Os arquivos da extensão mudaram. Reinstale pelo zylos." e a reinstalação pelas Preferências corrige.

Tirar: nas Preferências, "Tirar do computador" apaga os arquivos e o registro da ponte; a pessoa ainda remove a extensão em chrome://extensions (ou edge://extensions).

### Itens da F87 cobertos aqui

| Item | O que é | Onde |
|---|---|---|
| 87.1 | Ligação segura entre a extensão e o zylos, com identidade e impressão dos arquivos conferidas | `crates/zylos-extensao-ponte`, `apps/zylos-gateway/src/extensao/porta.rs` |
| 87.2 | Painel ao lado da página, com os mesmos bots e conversas do aplicativo | `apps/zylos-extensao/src/painel.rs` |
| 87.3 | Ler a aba só com permissão, sem campos sensíveis | `crates/zylos-extensao-leitor`, `crates/zylos-extensao-nucleo/src/pagina.rs` |
| 87.4 | Perguntar e comparar páginas, com citação igual à página | `crates/zylos-extensao-nucleo/src/citacao.rs` |
| 87.5 | Guardar página, trecho ou PDF na coleção, com origem e data | `apps/zylos-gateway/src/extensao/guardar.rs` |
| 87.6 | Ataques de leitura barrados e manual | `apps/zylos-extensao/navegador/src/ataques.rs`, `docs/extensao-navegador.md` |
| 87.7 | Preencher com conferência: lista do que muda, sim da pessoa e cada campo relido | `crates/zylos-extensao-leitor/src/campos.rs`, `anexo.rs`, `apps/zylos-extensao/src/fazer.rs` |
| 87.8 | Clicar passo a passo, com o sim por clique e a ação anotada antes | `apps/zylos-extensao/src/passos.rs`, `crates/zylos-extensao-leitor/src/agir.rs` |
| 87.9 | Ataques de ação barrados: aprovação forjada, página que muda depois do sim, botão disfarçado | `apps/zylos-extensao/navegador/src/ataques.rs` |

## Ver também

- [Playbook: extensão do navegador fez ou mostrou algo estranho](../playbooks/pb-extensao-comprometida.md)
- [Runbook: Logins dos bots no navegador](rb-zylos-logins-dos-bots.md)
