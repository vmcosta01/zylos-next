# Extensão do navegador

A extensão põe o zylos num painel ao lado da página. Ela lê a página que a pessoa anexar, responde citando o trecho e guarda a página numa coleção de documentos.

Ela não preenche nem clica. Isso é a etapa 2, ainda não feita.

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

"Anexar esta página" e "Guardar esta página" também valem para um PDF aberto na aba, de até 5 MB. O zylos tira o texto com o `pdftotext` (poppler); PDF escaneado passa pelo `tesseract`. Sem esses programas no computador, o painel diz o que falta. Num PDF não dá para usar só o trecho selecionado.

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
| Os arquivos da extensão mudaram. Reinstale pelo zylos. | A impressão dos arquivos não bate. | Reinstale pelas Preferências. |

## Testes de ataque

São 30, mais uma conferência do PDF. Cinco ataques de cada tipo: ordem escondida na página, quadro de outro site, dado levado por link, página que muda durante a leitura, outra extensão no mesmo navegador e arquivo da extensão alterado. Rodam num Chrome de verdade, com o zylos e a ponte de verdade e um modelo de mentira:

```
cargo build -p zylos-gateway -p zylos-extensao-ponte
cargo xtask extensao
cargo run -p zylos-extensao-navegador
```

As páginas estão em `apps/zylos-extensao/ataques/`. Se um só passar, o programa termina com erro. `CHROME_BIN` aponta o navegador; use o Chromium ou o Chrome for Testing, porque o Chrome comum não aceita mais carregar extensão pela linha de comando.

## Para quem mexe no código

Peças:

- `apps/zylos-extensao`: painel em Rust/WASM; no máximo 150 linhas de JavaScript à mão em `estatico/`.
- `crates/zylos-extensao-leitor`: lê a página dentro da aba.
- `crates/zylos-extensao-nucleo`: regras de sites, campos, rotas e citação.
- `crates/zylos-extensao-ponte`: programa que o navegador abre; confere a impressão dos arquivos e repassa só as rotas da lista.
- `apps/zylos-gateway/src/extensao/`: porta própria em 127.0.0.1 com token novo a cada partida, gravado em `<dados>/extensao/ponte.json`; decisão e sites em `<dados>/extensao/estado.json`.

Para montar: `cargo xtask extensao` confere o manifesto e as 150 linhas e monta a extensão em `target/extensao/pasta`. Precisa de `wasm-bindgen` 0.2.130.

Rotas do aplicativo (nunca pela porta da extensão):

- GET `/api/v1/extensao/ligacao`
- POST `/api/v1/extensao/ligacao/decidir`
- POST `/api/v1/extensao/sites`
- POST `/api/v1/extensao/sites/remover`
- POST `/api/v1/extensao/desligar`
- POST `/api/v1/extensao/instalar`
- POST `/api/v1/extensao/desinstalar`

Só quem administra a instalação pode usar essas rotas.
