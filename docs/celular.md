# App do celular (Android)

O app do zylos no celular mostra o mesmo cockpit do computador, avisa quando um bot precisa de você e
deixa aprovar, recusar e mandar trabalho, na mesma rede ou, se você ligar, [fora de casa](#usar-fora-de-casa). Se você permitir, os bots
também podem usar o próprio celular. iPhone só tem conversa e aprovação, sem controle, e ainda não tem app.

Quem mexe no código começa por [ARQUITETURA](f29-celular/ARQUITETURA.md),
[SEGURANCA](f29-celular/SEGURANCA.md) e [TAREFAS-EFG](f29-celular/TAREFAS-EFG.md). As ferramentas dos bots
estão em [Testes de app móvel](mobile.md).

## Instalar

- **Versão publicada:** o arquivo `.apk` fica na página do release quando o repositório tem a chave de
  assinatura (`ZYLOS_ANDROID_KEYSTORE`, o arquivo em base64, e `ZYLOS_ANDROID_KEYSTORE_SENHA`). Sem ela, o
  release sai sem o app e o job avisa.
- **Versão de teste:** o workflow "App do celular no emulador Android" guarda um `.apk` de depuração nos
  artefatos de cada execução.

O Android pede para permitir a instalação de fora da loja. Quem instalou a versão de teste precisa
desinstalar antes de pôr a publicada, porque a assinatura é outra.

## Parear

1. No computador, abra a aba do celular no cockpit e ligue **Permitir acesso do celular**.
2. Clique em **Parear um celular**. Aparecem o QR, um código e a impressão do computador. O código vale 5 minutos.
3. No app, toque em **Ler o QR do PC**. Sem câmera, toque em **Digitar o código** e informe o endereço e o código.
   Digitando, compare a impressão mostrada nos dois lados antes de seguir.
4. Os dois lados mostram o mesmo número. Se for igual, confirme no computador em até 2 minutos.
5. Crie o PIN de 6 dígitos no celular.

O computador e o celular precisam estar na mesma rede. A conexão é cifrada e o app só aceita o
certificado do computador que você pareou. São no máximo 5 celulares, e um aparelho sem uso por 30 dias
precisa parear de novo.

## Aprovar

Quando um bot para à espera de um sim, o celular avisa. A decisão pede o PIN ou a biometria, e cada
confirmação vale para uma decisão só, por 30 segundos. Cinco PINs errados travam as aprovações daquele
celular; quem destrava é o computador, na lista de aparelhos.

No computador você escolhe o papel de cada celular: ver, ver e aprovar, ou ver, aprovar e mandar trabalho.

## Usar fora de casa

Vem desligado. Para ligar:

1. No computador, na aba do celular, ligue **Usar fora de casa** (só aparece com o acesso do celular ligado).
2. Abra o app uma vez **em casa**. Ele guarda sozinho o caminho até o computador e mostra "Pronto para usar
   fora de casa."

Na rua, o app tenta primeiro a rede de casa e, sem resposta, liga pela internet e mostra "Ligado ao PC pela
internet." Nenhuma porta é aberta no roteador. Os dois lados saem para uma **ponte pública** gratuita do
projeto `iroh` e, quando as redes permitem, passam a falar direto, sem ela.

A ponte vê os endereços de internet dos dois lados e o volume de dados. O conteúdo vai cifrado de ponta a
ponta e ela não o guarda. Como é um serviço gratuito de terceiros, pode ficar lenta ou sair do ar; em casa
nada muda. Quem tiver a própria ponte põe o endereço em `ZYLOS_CELULAR_PONTES`.

- **Parear só em casa.** Pela internet o computador recusa celular novo.
- **Celular revogado** perde o acesso na hora. Longe de casa ele só vê que o computador não responde; o aviso
  de que foi revogado aparece quando voltar à rede de casa.
- **Trocar a identidade do computador** também troca o endereço do acesso pela internet.

## Mandar arquivos

Na conversa, o botão de clipe escolhe os arquivos; colar uma imagem também anexa. O mesmo botão existe no
computador. O arquivo vai em pedaços de 1 MB e a tela mostra a porcentagem (com vários de
uma vez, mostra quantos faltam).

- **Se a rede cair no meio**, o envio espera e continua do pedaço que faltou.
- **Se ficar 10 minutos sem avançar, ou se o app fechar**, o envio para. Escolha o mesmo arquivo de novo em
  até 24 horas e ele continua de onde estava. Depois disso, começa do zero.
- **Quem pode mandar:** só o celular com o papel de mandar trabalho.

O arquivo vai para a pasta de anexos da conversa, no computador, e não substitui outro com o mesmo nome.

## Ver e mexer no PC pelo celular

Vem desligado para todo celular. Para liberar, abra **Celular** no zylos do PC e, no aparelho,
escolha **só ver** ou **ver e mexer**.

No app, abra **Celular** e toque em **Ver a tela do PC** ou **Ver e mexer**. O app pede o PIN ou a
digital toda vez.

- **Um dedo** move o cursor, como num touchpad. Um toque clica; dois toques, segurando o segundo,
  arrastam; segurar parado clica com o botão direito.
- **Dois dedos** ampliam a imagem. Um toque com dois dedos clica com o botão direito.
- **Três dedos** rolam a página.
- **Toque direto** troca o touchpad por clicar onde o dedo está.
- **Teclado** e **Atalhos** ficam na barra de baixo.

A sessão dura 15 minutos. Enquanto ela está aberta, o PC mostra uma barra com o botão **Parar**. Se
alguém mexer no mouse do PC, o celular passa a só ver. Um celular por vez.

**Texto copiado:** em **Atalhos**, **Trazer texto copiado** traz para o celular o que está copiado no PC.
No sentido contrário, cole no campo do **Teclado**: um texto grande vai de uma vez, e passa a ser o texto
copiado do PC.

## Baixar arquivos do PC

1. No zylos do PC, abra **Celular** e, em **Arquivos para o celular**, escolha uma pasta.
2. No app, abra **Celular**, ache o arquivo em **Arquivos do PC** e toque em **Baixar**.
3. Confirme com o PIN ou a digital e escolha onde guardar.

Só aparecem as pastas e os arquivos de dentro da pasta escolhida, e só nos celulares com permissão para a
tela do PC. O celular não muda nem apaga nada. Se a rede cair no meio, o arquivo continua de onde parou.
Arquivos que começam com ponto e atalhos não aparecem. Uma pasta que contenha os dados do próprio zylos é
recusada.

## Deixar os bots usarem o celular

O controle precisa de duas permissões, e qualquer uma desligada basta para nada tocar na tela:

1. No computador, na lista de aparelhos, ligue **Bots podem usar este celular**.
2. No app, na aba **Celular**, ligue **Serviço do Android ligado** e **Teclado do zylos** nos ajustes do
   Android e depois toque em **Ligar o controle**.

Enquanto o controle está ligado, uma notificação fixa mostra o botão **Parar**. Ele corta a ligação na
hora, sem PIN.

O bot escolhe o aparelho com `aparelho: "cel:<id>"`; `mobile.dispositivos` lista os ligados. É um
celular de verdade, então as ações pedem aprovação como nos aparelhos ligados por Wi-Fi.

O que o app não deixa fazer, mesmo com o controle ligado:

- Tocar no próprio zylos, no instalador de apps e nas telas de permissão do Android. Essa parte da lista é fixa.
- Tocar em bancos, carteiras, cofres de senha e autenticadores. Essa parte você muda em **Apps em que os
  bots não tocam**.
- Apagar os dados ou encerrar outro app: o Android não permite isso a um app comum. Os passos `limpar` e
  `parar` dos fluxos só funcionam pelo cabo ou pelo Wi-Fi do `adb`.

## Chamar o zylos de outros apps

- **Compartilhar** um texto ou link com o zylos abre uma conversa com ele já escrito. Nada é enviado
  sozinho.
- O zylos pode ser o **assistente** do Android (segurar o botão de início) nos ajustes de apps padrão.
- O **botão do painel rápido** abre o app direto na conversa.

## Quando algo não funciona

| O que aparece | O que fazer |
| --- | --- |
| "O acesso do celular não ligou" | Outra porta 3918 em uso ou o firewall bloqueou. Libere a porta 3918 na rede privada. |
| O celular não acha o computador | Confira se os dois estão na mesma rede e se ela não é a de visitantes, que isola os aparelhos. |
| Em casa funciona e na rua não | Confira se **Usar fora de casa** está ligado e abra o app uma vez em casa. Se já estava pronto, a ponte pode estar fora do ar, ou o celular foi revogado. |
| O certificado não confere | A identidade do computador foi trocada. Desparear no app e parear de novo. |
| "Aprovações travadas" | No computador, abra a lista de aparelhos e destrave. |
| O controle cai sozinho | Tire o zylos da economia de bateria do Android. |
| Perdi o celular | Siga o [POP de parada e revogação](../playbooks/pop-celular-parar-controle.md). |

## Desenvolver e testar

```bash
cargo test -p zylos-celular-nucleo                    # pareamento, PIN, travas, canal
cargo test -p zylos-gateway --test celular_canal      # o canal, do lado do computador
cargo test -p zylos-gateway --test celular_fora       # aprovar por uma ponte local, com a porta fechada
cargo run -p zylos-celular-e2e -- app.apk pasta/      # do pareamento à revogação, num emulador ligado
```

O último é o que a CI roda num Android 14 simulado; na falha, deixa em `pasta/` a tela, a árvore e o log.
