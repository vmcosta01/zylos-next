# App do celular (Android)

O app do zylos no celular mostra o mesmo cockpit do computador, avisa quando um bot precisa de você e
deixa aprovar, recusar e mandar trabalho de onde você estiver na mesma rede. Se você permitir, os bots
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
| O certificado não confere | A identidade do computador foi trocada. Desparear no app e parear de novo. |
| "Aprovações travadas" | No computador, abra a lista de aparelhos e destrave. |
| O controle cai sozinho | Tire o zylos da economia de bateria do Android. |
| Perdi o celular | Siga o [POP de parada e revogação](../playbooks/pop-celular-parar-controle.md). |

## Desenvolver e testar

```bash
cargo test -p zylos-celular-nucleo                    # pareamento, PIN, travas, canal
cargo test -p zylos-gateway --test celular_canal      # o canal, do lado do computador
cargo run -p zylos-celular-e2e -- app.apk pasta/      # do pareamento à revogação, num emulador ligado
```

O último é o que a CI roda num Android 14 simulado; na falha, deixa em `pasta/` a tela, a árvore e o log.
