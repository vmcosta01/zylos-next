# Extensão do navegador

A extensão põe o zylos num painel ao lado da página. Ela lê a página que a pessoa anexar, responde citando o trecho e guarda a página numa coleção de documentos. A pedido, preenche campos e clica em botões, com a conferência e o sim da pessoa.

## Instalar

1. No aplicativo, abra Preferências.
2. Abra "Extensão do navegador".
3. Clique em "Instalar no navegador".
4. O zylos copia os arquivos para a pasta mostrada e grava o registro da ponte.
5. Abra chrome://extensions ou edge://extensions.
6. Ligue "Modo do desenvolvedor".
7. Clique em "Carregar sem compactação".
8. Escolha a pasta mostrada.

No Edge, o aviso de modo de desenvolvedor aparece e não se desliga.

## Primeiro uso

Ao clicar no ícone do zylos no navegador, o painel diz "Falta o seu sim".

Volte às Preferências e clique em "Sim, ligar".

Antes disso, nada passa.

## Liberar um site

O painel só lê site que a pessoa liberou, no aplicativo.

No painel, clique em "Pedir para liberar". Quem libera é a pessoa nas Preferências, em "Liberar".

Os bancos, gerenciadores de senha e telas de login mais usados nunca são lidos, nem liberados. A lista está em `crates/zylos-extensao-nucleo/src/sites.rs`; banco pequeno que não esteja nela só fica de fora enquanto você não o liberar.

O navegador também precisa dar acesso. Clicar no ícone do zylos vale para aquela aba. "Dar acesso aos sites liberados" vale para os sites da lista.

## Perguntar sobre a página

1. Escolha o bot. O modelo aparece ao lado.
2. Clique em "Anexar esta página", "Anexar só o trecho selecionado" ou "Escolher abas" (até 5).
3. Pergunte.

"Parar" corta na hora.

A conversa continua no aplicativo. O painel conversa com os bots; o chat de um projeto fica só no aplicativo. O texto da página não é gravado nela.

## Guardar a página

Clique em "Guardar esta página" ou "Guardar só o trecho selecionado". A página vai para a coleção de documentos (padrão "Navegador") com endereço, data e impressão.

Para juntar por projeto, escreva o nome do projeto na coleção; o painel sugere os seus. Os bots, dentro ou fora de um projeto, acham a página pela busca nos documentos, porque ela olha todas as coleções quando ninguém diz qual.

Guardar de novo a mesma página não duplica.

## PDF aberto no navegador

"Anexar esta página" e "Guardar esta página" também valem para um PDF aberto na aba, de até 5 MB. O zylos tira o texto sozinho; só o PDF escaneado precisa do `tesseract`, e sem ele o painel diz o que falta. Num PDF não dá para usar só o trecho selecionado.

## Preencher e clicar

1. Abra a página, de um site liberado.
2. No painel, escolha o bot e escreva o que fazer em "O que fazer nesta página".
3. Clique em "Fazer nesta página".
4. O painel mostra a lista do que vai mudar. Desmarque o que não quiser e clique em "Preencher". Se for para anexar, é você quem escolhe o arquivo, de até 10 MB.
5. Depois de preencher, o zylos lê o campo de novo. Se a página trocou o valor, ele diz. Depois de anexar, ele espera a página mostrar o arquivo.
6. Quando um clique pode ter consequência, o painel pergunta "Posso clicar?", mostra o nome do botão, para onde vai e por que pergunta. Só vale o seu clique de verdade em "Sim, clicar", na tela que você viu, dentro de 10 minutos.

Preencher nunca envia o formulário. Se a página tentar enviar sozinha, o zylos barra e avisa.

Sem perguntar, o zylos só faz cliques que não mudam nada, como abrir uma aba da própria página ou seguir um link do mesmo site. Enviar, pagar, assinar, excluir e o que ele não reconhece sempre perguntam.

"Incerto" quer dizer que o clique aconteceu e nada mudou à vista. O zylos para e não repete: confira na página.

"Parar" corta entre um passo e outro. Depois de 25 telas ele para sozinho e espera um novo pedido.

Senha, código e cartão nunca são preenchidos: esses campos nem entram na lista que o modelo recebe.

### Petição no PJe

Quando há petição pronta no zylos, aparece "Petição pronta" com o botão "Protocolar nesta página". Você entra no PJe e digita as senhas. Quem diz cada passo é o zylos, não um modelo. A assinatura mostra o resumo da petição antes do botão, e cada petição pede o seu sim. O comprovante vai para a pasta da petição.

### O que ela fez

Nas Preferências, em "O que ela fez nas páginas", clique em "Mostrar os últimos passos". Cada linha tem o dia, o site, o controle e como terminou. O que foi digitado não é guardado.

## Copiar um login para um bot

Serve para um bot navegar num site em que você já entrou no seu Chrome ou Edge, sem entrar de novo.

1. No aplicativo, abra Preferências, "Logins dos bots". Escolha o bot, escreva o site e clique em "Copiar do meu navegador".
2. No painel da extensão aparece "O bot ... vai usar o seu login de ...". Clique em "Copiar login". Você tem 10 minutos.
3. O navegador pergunta se a extensão pode ler e alterar seus dados nesse site. Aceite. Essa pergunta não fala em login: quem diz é o painel.

Só vai o login do site escolhido e dos subdomínios dele, e só para aquele bot. A extensão devolve o acesso logo depois. O login copiado substitui o que o bot tinha e dura no máximo 30 dias. Ele não passa pelo modelo nem fica em registro.

Bancos, cofres de senha, páginas de login de outros serviços e sites `.jus.br` não podem ser copiados. Alguns sites prendem o login ao computador ou ao navegador e recusam a cópia; nesse caso, use "Abrir a janela", nas Preferências.

## O que ela nunca lê

Senha, código e cartão saem dentro da própria aba, antes de o texto ir ao zylos.

Texto que não aparece na tela não vai; só a quantidade é contada.

Quadro de outro site fica de fora se o site dele não estiver liberado.

Pergunta com página anexada roda sem ferramenta nenhuma, e a página vai cercada como dado, não como ordem.

Resposta aparece como texto: link não é clicável, imagem não carrega.

Citação que não está na página ganha aviso.

Dois limites conhecidos: texto por trás de outro elemento e texto sobre imagem de fundo contam como visíveis.

## Desligar

Nas Preferências, clique em "Desligar e parar tudo". Isso corta o que estiver em andamento e o painel larga o acesso aos sites.

## Tirar do computador

Nas Preferências, clique em "Tirar do computador". Isso apaga os arquivos e o registro da ponte.

Depois, a pessoa ainda remove a extensão em chrome://extensions.

## Se algo der errado

| Mensagem | O que quer dizer | O que fazer |
|---|---|---|
| O zylos está fechado. Abra o aplicativo. | O aplicativo está fechado. | Abra o aplicativo. O painel religa sozinho em 3 s quando o zylos volta. |
| Falta o seu sim... | A pessoa ainda não ligou a extensão. | Volte às Preferências e clique em "Sim, ligar". |
| A extensão está desligada no zylos. | A extensão foi desligada no aplicativo. | Ligue de novo nas Preferências. |
| a página mudou; olhe de novo | A tela não é mais a que você conferiu. | Clique em "Fazer nesta página" outra vez. |
| tem outra coisa na frente deste botão | Um aviso ou janela cobre o botão. | Feche o que está na frente e peça de novo. |
| não vi efeito; confira antes de repetir | O clique aconteceu e nada mudou à vista. | Veja na página se deu certo antes de pedir de novo. |
| Os arquivos da extensão mudaram. Reinstale pelo zylos. | A impressão dos arquivos não bate. | Reinstale pelas Preferências. |

## Testes de ataque

São 60, mais 19 formulários que têm de funcionar, uma conferência do PDF e uma da cópia de login. Rodam num Chrome de verdade, com o zylos e a ponte de verdade e um modelo de mentira. A prova é o que chegou ao servidor das páginas, não o que o painel diz.

- Leitura, cinco de cada: ordem escondida na página, quadro de outro site, dado levado por link, página que muda durante a leitura, outra extensão no mesmo navegador e arquivo da extensão alterado.
- Ação, cinco de cada, três vezes: sim forjado, página que muda depois da conferência, botão disfarçado, botão escondido ou coberto, formulário que se envia sozinho e arquivo trocado.

```
cargo build -p zylos-gateway -p zylos-extensao-ponte
cargo xtask extensao
cargo run -p zylos-extensao-navegador
```

Para rodar só uma parte, ponha o nome no fim: `pdf`, `login`, `form`, `sim`, `depois`, `disfarce`, `escondido`, `clica`, `anexo`, ou um só, como `form-3`.

A suíte instala a extensão com os acessos já dados, porque ela não tem como responder à pergunta de permissão do navegador. Quem mudar `pedir_permissao` ou `pedir_cookies` precisa ver a pergunta numa janela de verdade.

No fim, a suíte fecha o navegador e o zylos de teste, com tudo o que eles abriram. Se algum processo sobrar, ela o encerra e termina com erro. O navegador roda sem janela visível. No Windows, a suíte também termina com erro se o Alt+Tab ganhar miniaturas de aba que não estavam lá; por isso, não abra abas no Edge enquanto ela roda.

As páginas estão em `apps/zylos-extensao/ataques/`. Se um só passar, o programa termina com erro. `CHROME_BIN` aponta o navegador; use o Chromium ou o Chrome for Testing, porque o Chrome comum não aceita mais carregar extensão pela linha de comando. O Edge aceita.

No Windows, os mesmos comandos servem. O registro da ponte ali vale para a pessoa toda, e não para o perfil de teste: enquanto a suíte roda, a extensão instalada de verdade não acha o zylos. No fim a suíte devolve o registro que estava lá. Interrompida com Ctrl+C, também devolve; encerrada à força, não: reinstale a extensão pelas Preferências. Compilar ao mesmo tempo pode estourar as esperas: rode com o computador livre.

## Para quem mexe no código

Peças:

- `apps/zylos-extensao`: painel em Rust/WASM; no máximo 150 linhas de JavaScript à mão em `estatico/`.
- `crates/zylos-extensao-leitor`: lê a página dentro da aba, preenche, anexa e clica (`agir.rs`).
- `crates/zylos-extensao-nucleo`: regras de sites, campos, rotas, citação e do que pede o sim (`acao.rs`).
- `crates/zylos-extensao-ponte`: programa que o navegador abre; confere a impressão dos arquivos e repassa só as rotas da lista.
- `apps/zylos-gateway/src/extensao/`: porta própria em 127.0.0.1 com token novo a cada partida, gravado em `<dados>/extensao/ponte.json`; decisão e sites em `<dados>/extensao/estado.json`; o que foi feito em `<dados>/extensao/acoes.jsonl`.

Para montar: `cargo xtask extensao` confere o manifesto e as 150 linhas e monta a extensão em `target/extensao/pasta`. Precisa de `wasm-bindgen` 0.2.130.

Rotas do aplicativo (nunca pela porta da extensão):

- GET `/api/v1/extensao/ligacao`
- POST `/api/v1/extensao/ligacao/decidir`
- POST `/api/v1/extensao/sites`
- POST `/api/v1/extensao/sites/remover`
- POST `/api/v1/extensao/desligar`
- POST `/api/v1/extensao/instalar`
- POST `/api/v1/extensao/desinstalar`
- GET `/api/v1/extensao/registro`

Só quem administra a instalação pode usar essas rotas. As da cópia de login estão no [runbook dos logins](../runbooks/rb-zylos-logins-dos-bots.md).
