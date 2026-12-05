# Testes de app móvel

O Zylos testa apps Android de dois jeitos, com o mesmo motor:

- **O agente explora**: um bot com as ferramentas `mobile.*` olha a tela, toca, digita e
  confere o resultado, como uma pessoa faria. Serve para achar bugs e para escrever o teste.
- **O fluxo repete**: um arquivo YAML com os passos (`tocar: Entrar`, `esperar: Bem-vindo`)
  roda sem modelo nenhum, rápido e igual toda vez. Serve para a CI.

Tudo passa pelo `adb`, então funciona com o emulador do Android Studio e com um celular
ligado no USB com a depuração ativada. iOS ainda não é suportado (o plano deixa o
`xcrun simctl` para depois, num Mac).

## Preparar

1. Instale o Android platform-tools (`adb`) e confira com `adb devices`.
2. Se o `adb` não estiver no `PATH`, aponte `ZYLOS_ADB=/caminho/adb`.
3. Com mais de um aparelho ligado, escolha um com `ZYLOS_ADB_SERIAL=emulator-5554`.

## Ferramentas

Ative a família `mobile.*` no `[ferramentas]` do bot. Há um exemplo pronto em
`docs/exemplos/bots/testador-mobile/`.

| Ferramenta | O que faz |
| --- | --- |
| `mobile.dispositivos` | Lista os aparelhos ligados. |
| `mobile.tela` | A tela como texto: `[3] Button "Entrar" id=entrar (540,1050) clicável`. `{contendo}` filtra. |
| `mobile.tocar` | Toca pelo `texto`, `id`, `elemento` (o número da tela) ou `x` e `y`. Espera até 3 s o elemento aparecer. |
| `mobile.digitar` | `{valor}` no campo em foco, ou toca antes no campo indicado. `enter: true` confirma. Só ASCII. |
| `mobile.deslizar` | `cima` (o dedo sobe e a lista desce), `baixo`, `esquerda`, `direita`. |
| `mobile.tecla` | `voltar`, `inicio`, `enter`, `apagar`, `tab`, `menu`, `recentes` ou `KEYCODE_*`. |
| `mobile.abrir` | `{app}` pelo pacote (com `reiniciar` ou `limpar`) ou `{url}` para um deep link. |
| `mobile.captura` | Foto da tela, que o modelo vê. |
| `mobile.fluxo` | Roda um fluxo YAML (`{fluxo}` ou `{caminho}` no espaço) e devolve o relatório. |

O texto é achado sem diferenciar maiúsculas: o igual ganha do que só contém, e entre
iguais ganha o que é clicável. O texto vale também para a descrição de acessibilidade
(`content-desc`), que é como os ícones costumam ser nomeados.

As ações (`tocar`, `digitar`, `abrir`...) agem só no aparelho e não pedem aprovação. Num
celular de verdade, onde um toque pode mandar uma mensagem, ponha-as em
`[aprovacao] sempre`.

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
| `digitar: texto` ou `{em: alvo, texto}` | Digita, tocando antes no campo quando há `em`. |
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

