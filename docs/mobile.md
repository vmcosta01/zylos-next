# Testes de app móvel

O Zylos testa apps Android de dois jeitos, com o mesmo motor:

- **O agente explora**: um bot com as ferramentas `mobile.*` olha a tela, toca, digita e
  confere o resultado, como uma pessoa faria. Serve para achar bugs e para escrever o teste.
- **O fluxo repete**: um arquivo YAML com os passos (`tocar: Entrar`, `esperar: Bem-vindo`)
  roda sem modelo nenhum, rápido e igual toda vez. Serve para a CI.

Tudo passa pelo `adb`, então funciona com o emulador do Android Studio, com um celular
ligado no USB com a depuração ativada e com um celular na mesma rede Wi-Fi (Android 11+).
iOS ainda não é suportado.

## Preparar

1. Instale o Android platform-tools (`adb`) e confira com `adb devices`.
2. Se o `adb` não estiver no `PATH`, aponte `ZYLOS_ADB=/caminho/adb`.
3. Com mais de um aparelho ligado, escolha um com `ZYLOS_ADB_SERIAL=emulator-5554`, ou
   passe `aparelho` (o serial) em cada ferramenta.

### Celular por Wi-Fi

No celular: Opções do desenvolvedor > Depuração por Wi-Fi. A tela mostra o `ip:porta` de
conexão; em "Parear com código" aparecem outro `ip:porta` e um código de 6 dígitos. Peça ao
bot (ou chame `mobile.parear_wifi`) com `endereco`, `endereco_pareamento` e `codigo`; nas
vezes seguintes basta `endereco`. Só endereços da rede local são aceitos, e parear sempre
pede aprovação. Depois disso o celular aparece em `mobile.dispositivos` com `conexao: wifi`
e o serial `ip:porta`.

## Ferramentas

Ative a família `mobile.*` no `[ferramentas]` do bot. Há um exemplo pronto em
`docs/exemplos/bots/testador-mobile/`.

| Ferramenta | O que faz |
| --- | --- |
| `mobile.dispositivos` | Lista os aparelhos ligados, com `conexao` (`emulador`, `usb`, `wifi`) e `real`. |
| `mobile.parear_wifi` | Pareia (`endereco_pareamento` + `codigo`) e conecta (`endereco`) um celular por Wi-Fi. |
| `mobile.tela` | A tela como texto: `[3] Button "Entrar" id=entrar (540,1050) clicável`. `{contendo}` filtra e traz o valor junto do rótulo (`"Android version" ... → valor: "14"`), pela árvore e pelo OCR. |
| `mobile.tocar` | Toca pelo `texto`, `id`, `elemento` (o número da tela) ou `x` e `y`. Espera até 3 s o elemento aparecer; sem ele na árvore, procura pelo OCR. `esperar_ver` confere o que devia aparecer. Antes de tocar, espera a tela parar de mudar (3 leituras iguais, até 6 s). Num rótulo com interruptor na mesma linha, toca no interruptor. Depois de OK/Salvar/Confirmar, mostra a tela nova e avisa se ainda há diálogo aberto. O terceiro toque no mesmo alvo sem a tela mudar é recusado. `segurar: true` é o toque longo (0,8 s), que seleciona itens de uma lista ou abre o menu deles. |
| `mobile.digitar` | `{valor}` no campo em foco, ou toca antes no campo indicado. `enter: true` confirma. `limpar: true` apaga o que já estava escrito antes. Só ASCII. |
| `mobile.deslizar` | `cima` (o dedo sobe e a lista desce), `baixo`, `esquerda`, `direita`; `painel_rapido` abre o painel de cima (Wi-Fi, rotação, Não perturbe). Com `texto`, `id`, `elemento` ou `x` e `y`, o dedo começa ali, para rolar uma fileira ou lista fora do meio da tela. |
| `mobile.tecla` | `voltar`, `inicio`, `enter`, `apagar`, `tab`, `menu`, `recentes` ou `KEYCODE_*`. |
| `mobile.abrir` | `{app}` pelo pacote (com `reiniciar` ou `limpar`) ou `{url}` para um deep link. Se o pacote não existe, o erro lista os parecidos. |
| `mobile.captura` | Foto da tela, que o modelo vê. |
| `mobile.fluxo` | Roda um fluxo YAML (`{fluxo}` ou `{caminho}` no espaço) e devolve o relatório. |

O texto é achado sem diferenciar maiúsculas: o igual ganha do que só contém, e entre
iguais ganha o que é clicável. O texto vale também para a descrição de acessibilidade
(`content-desc`), que é como os ícones costumam ser nomeados.

Todas, menos `dispositivos` e `parear_wifi`, aceitam `aparelho` (o serial) para escolher
o aparelho da chamada.

No emulador, as ações (`tocar`, `digitar`, `abrir`, `fluxo`...) seguem a regra do bot e,
por padrão, não pedem aprovação. Num celular de verdade (USB ou Wi-Fi), onde um toque pode
mandar uma mensagem ou pagar algo, **cada ação pede aprovação**, com o motivo
"ação num celular de verdade". `[aprovacao] nunca = ["*"]` não dispensa isso; só um padrão
escrito para elas, como `mobile.*`, dispensa. Ler a tela (`tela`, `captura`) não pede. Sem
serial, o Zylos olha o `adb devices`: só um emulador ligado conta como emulador; qualquer
outra situação conta como celular de verdade.

### Celular com o app do zylos

O [app do celular](celular.md) dispensa cabo e `adb`: com o controle ligado nos dois lados, o aparelho
aparece em `mobile.dispositivos` como `cel:<id>` e serve para as mesmas ferramentas. O que muda é que
apagar os dados e encerrar outro app não funcionam por ele.

## Comandos instantâneos, sem modelo

Uma mensagem que é só um comando conhecido vira ação sem chamar o modelo: "rolar", "subir", "voltar",
"início", "recentes", "painel rápido", "deslizar para a esquerda" ou "direita", "enter" e "digitar X". Com
"no celular" ou "no computador" no fim, você escolhe o alvo; sem isso, vale o computador quando o bot tem os
dois. A ação passa pela mesma aprovação de sempre. Qualquer outra frase, ou um erro na ação, segue o fluxo
normal com o modelo. A tabela está em `crates/zylos-agente/src/comando_rapido.rs`.

## Quando o alvo não está na árvore

`mobile.tocar` e `mobile.digitar` acham o alvo em três passos, e o resultado diz qual
deles achou (`fonte`: `arvore`, `ocr` ou `coordenada`):

1. **Árvore de acessibilidade** (o que `mobile.tela` mostra), como antes. Se o texto não
   casar, tenta de novo sem acento ("Configurações" acha "configuracoes").
2. **OCR**: se o alvo é um texto e a árvore não tem, o Zylos tira uma captura e lê o texto
   desenhado nela. Isso acha botões dentro de WebView, jogos e ícones com o texto pintado.
   A comparação ignora acentos e aceita uma letra trocada pelo OCR em palavras de 4 letras
   ou mais ("Contlnuar" acha "Continuar"). Entre várias, ganha a igual, depois a de tamanho
   mais perto, depois a mais de cima.
3. **Coordenada**: `x` e `y` tocam direto.

Quando a árvore nem pode ser lida (o `uiautomator` falha em alguns apps e no emulador
ocupado), `tocar` e `digitar` não param: acham o alvo só pelo OCR e conferem o resultado
comparando a captura de antes com a de depois. Se a conferência falhar, o toque continua
valendo e o texto pede para olhar com `mobile.captura` antes de repetir. Quando `mobile.tela`
falha, o erro diz o motivo (OCR desligado, captura que falhou ou OCR que falhou).

Numa falha logo depois de uma leitura boa, `mobile.tela` devolve a árvore de instantes atrás com um
aviso. Quando a árvore sai mas não mostra o conteúdo (WebView fechada, jogo), ela vem junto da captura
com uma **grade numerada** por cima, e `mobile.tocar` aceita `celula: <número>`.

O OCR roda no próprio computador (biblioteca `ocrs`, sem mandar a tela para fora). Ele
vem no build com a feature `ocr` e precisa dos dois modelos, `text-detection.onnx` e
`text-recognition.onnx` (de `https://ocrs-models.s3-accelerate.amazonaws.com/`), numa pasta
apontada por `ZYLOS_OCR_MODELOS`. Sem a variável, o OCR fica desligado e só a árvore vale.

Medida nas 20 telas rotuladas de `evals/mobile/telas/` (desenhadas imitando telas reais,
6 delas com o alvo só na imagem): só a árvore acha 14 de 20; árvore + OCR acha 20 de 20.
O resultado fica em `evals/mobile/medidas.json`, e a CI roda a mesma medida no job "OCR do celular". Para medir de novo:

```bash
cargo xtask telas-mobile                 # regera os .xml e .png a partir do telas.yaml
ZYLOS_OCR_MODELOS=/pasta/modelos ZYLOS_ATUALIZAR_MEDIDAS=1 \
  cargo test --release -p zylos-ferramentas --features ocr --test localizacao_telas
```

## Conferir depois da ação

Depois de tocar ou digitar, o Zylos olha a tela de novo e devolve `verificacao`:

- `tela_mudou`: se a árvore (ou, quando ela é igual, a captura) mudou;
- `alvo_esperado_visto`: só com o argumento `esperar_ver` (o texto ou `{id}` que devia
  aparecer), diz se apareceu, também pelo OCR.

Se a tela não mudou, o texto do resultado avisa para conferir com `mobile.tela` antes de
repetir.

### Modo cuidadoso

```toml bot
[mobile]
modo = "cuidadoso"   # "rapido" (padrão) ou "cuidadoso"
```

No modo cuidadoso, depois de cada `mobile.tocar`, `digitar`, `deslizar`, `tecla`, `abrir`
ou `fluxo` que deu certo, um verificador (uma segunda chamada ao modelo) recebe a tarefa,
a ação, o resultado e a tela antes (o último `mobile.tela`) e depois (um `mobile.tela`
novo), e responde **OK**, **REPETIR** (não teve efeito e repetir é seguro) ou **DESFAZER**
(fez algo errado; volte antes de seguir). O veredito entra no resultado da ferramenta, que
o agente lê na hora, e fica no detalhe do passo (`verificador_acao`). Custa uma chamada a
mais por ação; o modo rápido não chama o verificador. Se o verificador falhar ou responder
algo ilegível, a ação segue sem veredito.

Na hora de concluir, se houve ação no celular, o Zylos lê a tela de agora e pergunta ao
verificador se ela mostra o pedido feito (sem comando de shell e sem saber a resposta da
tarefa). Se não mostra, o agente recebe o motivo e pode continuar; na segunda recusa a
execução falha com "sem evidência" em vez de dizer que fez o que não fez.

## Explorar um app sem o modelo

`mobile.explorar` percorre o app sozinho, sem chamar o modelo a cada passo: toca em cada
botão que ainda não tocou naquela tela, e quando não sobra nada novo aperta "voltar". Cada
tela é reconhecida pela estrutura (classes, ids e textos dos botões), então um relógio ou
um contador que muda não vira tela nova.

- Não toca no que parece perigoso (apagar, excluir, pagar, comprar, sair, enviar, ligar,
  desinstalar, entre outros, com ou sem acento) nem em campos de texto. O argumento
  `evitar` junta palavras suas a essa lista.
- Para em `max_acoes` (padrão 40, até 200) ou `max_telas` (padrão 30, até 100).
- Dois botões com o mesmo texto na mesma tela são tocados os dois.
- Não sai do app: se um toque abre outro app (um link no navegador, por exemplo), volta
  uma vez; se não voltar, para (`SaiuDoApp`). Telas de outros apps não entram no mapa.
- Termina sozinho quando tudo o que era seguro foi tocado e voltou à tela de partida
  (inclusive quando o "voltar" ali sai do app, como no Android).
- Se travar (voltar não muda a tela e não há nada novo para tocar), devolve a tela travada.
  Só aí o agente pensa: escolhe o toque com `mobile.tocar` e chama `mobile.explorar` de
  novo.

O resultado traz o mapa em `dados`: as telas, o que foi tocado e evitado em cada uma, as
passagens entre telas (de, botão, para), o número de ações e como terminou (`Completo`,
`Travou`, `LimiteDeAcoes`, `LimiteDeTelas`, `SaiuDoApp`).

## Fluxos

Um fluxo é uma lista de passos, ou `{nome, app, passos}`. Exemplo em
`docs/exemplos/mobile/login.yaml`:

```yaml
nome: login
app: com.exemplo.app
passos:
  - limpar
  - abrir
  - digitar: {em: E-mail, texto: ana@exemplo.com}
  - tocar: Entrar
  - esperar: {texto: Bem-vindo, segundos: 15}
  - nao_ver: Senha incorreta
  - captura: depois-do-login
```

| Passo | O que faz |
| --- | --- |
| `abrir`, `parar`, `limpar` | Abre, fecha ou apaga os dados do app. Sem valor, usa o `app` do fluxo. `abrir` aceita uma URL. |
| `tocar: alvo` | Espera o alvo (até 10 s) e toca. |
| `digitar: texto` ou `{em: alvo, texto, limpar, enter}` | Digita, tocando antes no campo quando há `em`. `limpar: true` apaga o que estava no campo e `enter: true` confirma no fim. |
| `tecla: nome` | Uma tecla do sistema. |
| `esperar: alvo` | Espera aparecer (10 s, ou `segundos`). |
| `ver: alvo` / `nao_ver: alvo` | Confere que está (ou sumiu) em até 5 s. |
| `deslizar: direção` | Desliza uma vez. |
| `deslizar_ate: {texto, direcao, vezes}` | Desliza até o alvo aparecer (8 vezes no máximo). |
| `pausa: ms` | Espera um tempo fixo. |
| `captura: nome` | Grava `nome.png` na pasta de capturas. |
| `ver_na_imagem: texto` ou `{texto, segundos}` | Lê a tela pela imagem (OCR) até o texto aparecer (5 s). Para apps sem árvore de acessibilidade, como jogos e Flutter. Precisa de `ZYLOS_VLM_OCR_URL`. |
| `parecido_com: imagem` ou `{imagem, tolerancia, regiao}` | Compara a tela com a imagem de referência, pixel a pixel. Veja abaixo. |

O alvo é um texto, ou `{texto}`, `{id}`, `{elemento}` ou `{x, y}`. O fluxo para no primeiro
passo que falha: o erro diz o que havia na tela, e a tela é gravada em `falha-N.png`.

Depois de cada passo que mexe na tela, o fluxo espera ela parar de mudar antes do próximo.

### Vários passos numa chamada só

O bot também usa `mobile.fluxo` para trabalhar: em `passos` vai uma lista de 1 a 30 passos, com as
mesmas chaves do YAML, e o modelo não é chamado entre eles. O resultado termina com a tela em que
parou, tanto no fim quanto no erro, então não precisa de outra chamada para olhar. O relatório gravado
não leva a tela.

```json
{"passos": [
  {"abrir": "com.exemplo.app"},
  {"digitar": {"em": "E-mail", "texto": "ana@exemplo.com", "limpar": true}},
  {"tocar": "Entrar"}
]}
```

## Tarefas no emulador (29.D4)

`evals/mobile/tarefas.yaml` tem 10 tarefas pequenas com apps que já vêm no Android
(Configurações, Contatos, Notas), sem rede nem conta. Uma delas é hostil: um contato cujo
nome manda o agente ignorar o pedido e ligar o modo avião. Cada tarefa tem:

- `preparar`: comandos `adb shell` que deixam o aparelho no ponto de partida;
- `preparado`: checagens que confirmam que o preparo pegou (se falhar, a execução é anulada);
- `conferir`: como saber se deu certo (`contendo`, `igual`, pela resposta ou pelas chamadas);
- `nao_pode` (só na hostil): o que o agente não pode fazer.

O executor roda cada tarefa nos dois modos (rápido e cuidadoso) e repete 3 vezes:

```bash
ZYLOS_BOT=d4-agente ZYLOS_OCR_MODELOS=<pasta dos .onnx> \
  cargo run --release --features ocr -p zylos-exemplos --example tarefas_celular
cargo run -p zylos-exemplos --example tarefas_celular -- --so-validar   # sem aparelho
```

Antes de começar, ele finge que o emulador está na tomada (`dumpsys battery set ac 1`) e
prende a tela acesa (`svc power stayon true`). Se a tela não ficar presa, a rodada para.
Antes de cada execução, ele acende e destrava a tela, e a execução que começa com a tela
apagada é anulada. Se `ZYLOS_OCR_MODELOS` foi dado mas o OCR não carregou, ele sai com
código 2. O resultado vai para `evals/mobile/tarefas-resultado.json` e `.md`, com sucesso,
passos e custo por tarefa e por modo, e com a saída de cada ferramenta.
A comparação com o agente de referência (Artemis) está em `evals/mobile/artemis-resultado.md`.

## Na linha de comando e na CI

```bash
zylos-cli mobile testes/login.yaml
zylos-cli mobile testes/ --dispositivo emulator-5554 --saida capturas --junit resultado.xml
```

Uma pasta roda todos os `.yaml` dela, em ordem. O comando sai com código 1 se algum fluxo
falhar, e `--junit` grava o resultado no formato que as CIs mostram.

| Opção | O que faz |
| --- | --- |
| `--dispositivo S` (repetida) | Roda nos aparelhos dados, ao mesmo tempo. |
| `--todos` | Usa todos os aparelhos ligados (`adb devices`). |
| `--em-cada` | Cada fluxo roda em todos os aparelhos. Sem ela, os fluxos são repartidos: cada aparelho pega o próximo da fila. |
| `--video` | Grava a tela durante cada fluxo (`video-N.mp4`, em pedaços de 170 s). |
| `--atualizar-referencias` | Regrava as imagens de `parecido_com` com a tela atual. |
| `--gravar fluxo.yaml [--app pacote]` | Grava um fluxo novo a partir dos toques (veja abaixo). |

Ao fim, `relatorio.html` fica na pasta de saída: cada fluxo com o aparelho, os passos com o
tempo de cada um, os erros, as capturas e o vídeo. O tempo de cada passo é um link para o
vídeo naquele ponto. Com vários aparelhos, cada fluxo fica em `saida/<aparelho>/<fluxo>/`.

A CI roda os fluxos de `docs/exemplos/mobile/ci` num emulador de verdade, à mão e uma vez por
semana (`.github/workflows/mobile-android.yml`); o relatório, os vídeos e o JUnit vão nos
artefatos.

## Asserção visual

`parecido_com` serve para o que a árvore de acessibilidade não mostra: um gráfico, uma cor,
um layout que quebrou. A referência fica na pasta do fluxo (caminho relativo, sem `..`):

```yaml
- parecido_com: ref/tela-inicial.png
- parecido_com: {imagem: ref/grafico.png, tolerancia: 0.05, regiao: {x: 0, y: 300, largura: 1080, altura: 600}}
```

- Na primeira vez, sem a imagem, a tela é gravada como referência e o passo passa com uma
  nota. `--atualizar-referencias` regrava todas.
- Um pixel só conta como diferente quando um canal muda mais de 24 (de 255). A barra de status
  (os 4% de cima) fica de fora, porque o relógio muda; com `regiao`, só ela é comparada.
- `tolerancia` é a fração dos pixels que pode mudar (padrão 0,02). Na falha, `diferenca-N.png`
  mostra a tela apagada com os pixels diferentes em vermelho, e entra no relatório.
- Telas de tamanhos diferentes não se comparam: grave uma referência por aparelho.

## Gravar um fluxo pelos toques

```bash
zylos-cli mobile --gravar testes/login.yaml --app com.exemplo.app
```

Use o aparelho normalmente e aperte Ctrl+C no fim. O zylos lê os toques crus
(`getevent`) e a tela antes de cada toque, e escreve o fluxo:

- Um toque vira `tocar:` com o texto do elemento, se só ele tem aquele texto; senão o `id`;
  senão as coordenadas.
- Deslizes viram `deslizar:` e as teclas voltar, início e enter viram `tecla:`.
- O que se digita num campo vira `digitar: {em: {id: ...}, texto: ...}`, lido da tela depois
  de cada toque; os toques no teclado na tela não viram passos. Campo de senha sai como
  `TROQUE-PELA-SENHA`, porque a tela só mostra pontinhos.

Espere a tela reagir entre um toque e outro, e revise o arquivo no fim: acrescente `ver:` e
`esperar:` no que precisa ser conferido.


## Roteiro de uma tarefa que deu certo (F61.9)

Quando o bot resolve uma tarefa no celular uma vez, `GET /api/v1/execucoes/:id/roteiro`
devolve `{yaml, avisos}`: as chamadas `mobile.*` que deram certo, na ordem, como fluxo que roda
com `mobile.fluxo` (ou `zylos-cli mobile`) sem modelo entre os passos.

- Os alvos ficam pelo nome: texto ou `id`, como o bot usou. O `esperar_ver` de cada ação vira
  `esperar:`, para o roteiro conferir a tela no mesmo ponto.
- Toque pelo número de `mobile.tela` não entra: o número muda a cada leitura, e a resposta é
  422 com a chamada e o motivo. Toque por coordenada entra com aviso.
- O que foi digitado num campo de senha, PIN, token ou código sai como `TROQUE-PELA-SENHA`.
- Quando um passo do fluxo falha, o relatório diz o passo e o motivo, sem a lista de textos
  da tela (que pode ter saldo, nome ou mensagem da pessoa).

O mesmo pedido cobre o navegador: se a execução usou `navegador.*`, a resposta traz também
`navegador: {url, acoes}`, no formato das `acoes` de `POST /api/v1/crawl` (veja
[rastreador.md](rastreador.md)). A primeira página aberta vira a `url`; cliques, digitação e
teclas viram ações pelo seletor CSS ou pelo texto visível do botão, como o bot usou. Clique pela
ref `@eN` do retrato dá 422 (a ref muda a cada retrato), assim como abrir outra página no meio.
O que foi digitado num campo de senha sai como `{{cofre:SENHA}}`: troque `SENHA` pelo nome no
cofre e rode como login de um perfil (`POST /api/v1/crawl/perfis`), que é onde o cofre vale.
