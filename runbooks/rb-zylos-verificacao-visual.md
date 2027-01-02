# Runbook: conferência visual de telas e do que foi entregue (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25

## 1. O que é

Este runbook reúne as conferências visuais do zylos: fotos de tela, comparação com a foto aprovada, gravação de fluxos no celular, visor quadro a quadro das execuções e conferência de diagramas. A ideia é simples: nada de tela nova entra sem prova de que ela ficou como deveria, e nada de clique entra sem prova de que a tela mudou.

As conferências rodam em dois lugares. No computador, o `cargo xtask capturas` tira as telas do cockpit pelo Chrome e compara cadauma com a foto aprovada. No celular, os fluxos YAML rodam num Android pelo `adb`, sem modelo, e podem gravar o fluxo a partir dos toques, comparar a tela com uma referência e gerar um relatório em HTML com vídeo. O visor de quadros mostra, depois, o que as ferramentas devolveram durante uma execução, quadro a quadro, com a linha do tempo dos passos.

## 2. Nível Júnior: passo a passo

Para conferir as telas do cockpit, rode o comando abaixo na pasta do projeto:

`cargo xtask capturas`

Se você passar `--comparar PASTA`, o comando tira cada tela nos temas claro e escuro e compara com a foto aprovada de mesmo nome na pasta. Ele grava `diff-<nome>.png` e `comparacao.md` na saída e falha se alguma tela mudou, sumiu ou não tem foto aprovada.

Para conferir um fluxo no celular, rode:

`zylos-cli mobile`

O que deve aparecer: o fluxo roda no Android pelo `adb`, sem modelo, e o comando sai com código 1 se algum fluxo falhar. Para gravar um fluxo novo a partir dos toques na tela, use `--gravar fluxo.yaml`. Para rodar vários aparelhos ao mesmo tempo, use `--dispositivo` repetido ou `--todos`. Para gravar vídeo de cada fluxo, use `--video`. O relatório `relatorio.html` fica na pasta de saída.

Para conferir a jornada de um PR, rode:

`zylos-cli prs jornada <n>`

O que deve aparecer: os passos do PR repetidos na sandbox e a prova gravada. Se um passo falhar, o comando sai com código 2. Use `--sem-comentar` para só gravar e mostrar, sem comentar no PR.

Quando parar e pedir ajuda: se o comando sair com código diferente de 0, se alguma tela falhar na comparação, ou se o celular não aparecer na lista de aparelhos.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | O que faz |
|---|---|
| `cargo xtask capturas` | Tira as telas do cockpit pelo Chrome e grava `capturas.json` |
| `cargo xtask capturas --comparar PASTA` | Compara cada tela, claro e escuro, com a foto aprovada da pasta |
| `cargo xtask capturas --aprovar` | Troca as fotos da pasta pelas capturas desta rodada |
| `zylos-cli mobile` | Roda fluxos YAML num Android pelo `adb`, sem modelo |
| `zylos-cli mobile --dispositivo <DISPOSITIVO>` | Roda em um aparelho específico; repita para vários |
| `zylos-cli mobile --todos` | Roda em todos os aparelhos ligados |
| `zylos-cli mobile --video` | Grava vídeo de cada fluxo |
| `zylos-cli mobile --gravar fluxo.yaml` | Grava um fluxo novo a partir dos toques na tela |
| `zylos-cli mobile --atualizar-referencias` | Atualiza as imagens de referência dos fluxos |
| `zylos-cli prs jornada <n>` | Repete na sandbox os passos da jornada do PR e grava a prova |
| `zylos-cli prs jornada <n> --sem-comentar` | Só grava e mostra, sem comentar no PR |
| `zylos-cli prs jornada <n> --tempo <TEMPO>` | Limita cada passo da jornada (padrão 600 s) |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_VLM_OCR_URL` | Endereço do `zylos-vlm-ocr` usado por `ver_na_imagem` |
| `ZYLOS_VLM_OCR_CHAVE` | Chave do `zylos-vlm-ocr` |
| `ZYLOS_ADB` | Caminho do `adb` usado nos fluxos do celular |
| `ZYLOS_ADB_SERIAL` | Serial do aparelho usado pelo `adb` |
| `ZYLOS_NAV_DIST` | Pasta do cockpit compilado (padrão `apps/zylos-cockpit/dist`) |
| `ZYLOS_NAV_GATEWAY` | Binário do gateway (padrão `target/debug/zylos-gateway`) |
| `ZYLOS_NAV_SAIDA` | Onde gravar capturas e relatório do teste de navegador |
| `ZYLOS_NAV_ABAS` | Só estas abas, separadas por vírgula |
| `ZYLOS_NAV_DALTONISMO` | `0` desliga as simulações de daltonismo |
| `ZYLOS_NAV_AXE` | Liga ou desliga o axe no teste de navegador |
| `ZYLOS_NAV_SEM_AXE` | Desliga o axe no teste de navegador |
| `ZYLOS_NAV_INTERATIVO_MS` | Tempo interativo no teste de navegador |

### Rotas

| Rota | O que devolve |
|---|---|
| `GET /execucoes/:id/quadros` | Capturas da execução em ordem, com passo, ferramenta e instante, e as métricas de cada passo |
| `GET /execucoes/:id/quadros/:arquivo` | A imagem do quadro pedido |
| `GET /api/v1/execucoes/:id/quadros` | A mesma lista, lida pelo visor do cockpit |

### Ferramentas

| Ferramenta | O que faz |
|---|---|
| `mobile.dispositivos` | Aparelhos ligados |
| `mobile.tela` | Árvore de acessibilidade do aparelho, em linhas curtas |
| `mobile.tocar` | Toca no alvo pelo texto, id, número ou coordenadas |
| `mobile.digitar` | Digita no alvo |
| `mobile.deslizar` | Desliza no aparelho |
| `mobile.tecla` | Pressiona uma tecla |
| `mobile.abrir` | Abre o alvo |
| `mobile.captura` | A tela em PNG, que o modelo vê |
| `mobile.fluxo` | Roda um fluxo YAML e devolve o relatório |
| `navegador.captura` | Captura da tela do navegador, usada no visor de quadros |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli mobile` sai com código 1 | Algum fluxo falhou | Rode de novo e veja o relatório `relatorio.html` |
| `zylos-cli prs jornada <n>` sai com código 2 | Um passo da jornada falhou | Confira o passo no corpo do PR e rode de novo |
| Tela falha na comparação | A tela mudou, sumiu ou não tem foto aprovada | Veja `comparacao.md` e `diff-<nome>.png`; se a mudança é certa, rode com `--aprovar` |
| `ver_na_imagem` não lê a tela | `ZYLOS_VLM_OCR_URL` não aponta para o `zylos-vlm-ocr` | Confira a variável e rode de novo |
| Aparelho não aparece | Aparelho não ligado ou `adb` não achado | Confira `ZYLOS_ADB` e `ZYLOS_ADB_SERIAL` |
| Print do desktop não sai | O recorte da janela em foco falhou | O código não oferece um comando para isso; confira a janela em foco |
| Clique não muda a tela | O clique não pegou | Confira se a tela mudou depois do clique; o código não oferece um comando para isso |

## 4. Nível Sênior: decisões, limites e riscos

A comparação de telas usa limiar zero: qualquer pixel com cor diferente conta, exceto a suavização de borda de fonte e curvas, contada à parte, e o ruído de arredondamento de até 2 níveis por canal. Na nuvem, 3 rodadas seguidas iguais nas 94 telas e uma cor de fundo trocada acusou 72 telas. O relógio fica fixo nas capturas, e as 94 fotos aprovadas trazem `procedencia.json` com commit, imagem do runner, Chrome e sistema.

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Isso vale para a gravação de fluxo do maestro, o visor de quadros, a tela nova com capturas, a jornada do PR, a comparação de telas, a conferência de clique pela mudança na tela, as fotos com procedência, a comparação por zonas e o clique com resultado esperado. Não trate esses itens como medidos ou em produção.

A gravação de fluxo usa `adb shell getevent -lt` e junta os eventos em gestos. Cada toque vira `tocar:` pelo melhor alvo da tela de antes do toque: o texto, se só um elemento tem aquele texto; senão o `resource-id`; senão as coordenadas. Campo de senha vira `TROQUE-PELA-SENHA`, porque a tela só mostra pontinhos. Os toques no teclado na tela não viram passos.

A gravação de vídeo usa o `screenrecord` do Android, em pedaços de até 170 s, que vêm para a pasta do fluxo como `video-N.mp4`. O relatório em HTML traz cada fluxo, o aparelho, os passos com o tempo de cada um, os erros, as capturas e o vídeo.

As capturas das execuções ficam em `.capturas/<execução>/`, com o layout `<raiz>/<execução>/<passo com 5 dígitos>-<n>.<png|jpg|webp|gif>`. Só nomes gerados são lidos de volta. Os limites são de tamanho, tipo e quantidade: `MAX_IMAGEM` de 8 MB e `MAX_QUADROS` de 2.000.

Antes de mandar a captura ao modelo, tudo fora da janela em foco fica preto, sem mudar o tamanho da imagem, para as coordenadas de clique não mudarem. Se o recorte não der certo, nada é enviado.

A comparação por zonas, em `crates/zylos-visual-qa/src/zonas.rs`, compara foto e referência por grade de zonas com médias, percentis de luz e cor e tolerância. Ela ainda não está ligada ao fluxo de QA visual.

O clique com resultado esperado declara antes o que deve acontecer e confere nas janelas e na tela. Se aconteceu outra coisa, a sequência para até o agente olhar de novo. O resultado pode ser confirmado, contrariado ou incerto; contrariado para a sequência.

O diagrama SVG é conferido ao gravar: texto cortado, caixas sobrepostas, seta que não chega a lugar nenhum. A largura das letras é estimada, então as folgas são generosas.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.100 | Depois da cópia de um site, até três ajustes para ficar igual ao original; o ajuste que não melhora é desfeito. `--sem-comparar` desliga | `crates/zylos-rastreador/src/clone_igual.rs` |
| F39.102 | Relatório do que difere entre original e cópia, por faixa e por estilo, usado pela cópia de sites | `crates/zylos-visual-qa/src/lib.rs` |
| 25.1g | Maestro: gravação de fluxo, asserções visuais, paralelo, relatório com vídeo; iOS via simctl (por último) | `zylos_ferramentas::mobile::{visual, gravar, relatorio}`: passos `parecido_com` (referência na pasta do fluxo, gravada na 1ª vez, limiar por canal, barra de status fora, `regiao`, `diferenca-N.png` em vermelho) e `ver_na_imagem` (OCR do `zylos-vlm-ocr`, `ZYLOS_VLM_OCR_URL`); gravação pelos toques |
| 25.1m | Rerun: visualizador de capturas/séries por passo, linha do tempo navegável (20 capturas) | `zylos_agente::capturas` e `Agente::com_capturas` (toda imagem de resultado de ferramenta vira arquivo em `.capturas/<execução>/`, o passo ganha `capturas`; limites de tamanho, tipo e quantidade; só nomes gerados são lidos de volta); `apps/zylos-gateway/src/quadros_api.rs` (`GET /execucoes/:id/quadros`) |
| D.9 | Tela nova com capturas antes e depois (computador e celular, claro e escuro) | `melhorias`: mudança visual lista as capturas que faltam; testes de unidade em `melhorias.rs` |
| F39.81 | Os testes da tela do sistema param de falhar por sorte: eles esperam a confirmação real do sistema em vez de erro | PR merged no master; passada única de 2026-12-08 contra o master |
| 48.6 | Verificar a jornada do PR: subir o app do PR numa sandbox (32.5) e repetir os passos | `crates/zylos-prs/src/jornada.rs`: `zylos-cli prs jornada <n>` repete os passos do PR na sandbox e grava a prova |
| 59.3 | Telas comparadas com a foto aprovada: `cargo xtask capturas` compara cada aba | `xtask/src/capturas/comparacao.rs` + `xtask/src/imagem_diff.rs` + job "Telas iguais à foto aprovada" em `.github/workflows/ci.yml`; na nuvem 3 rodadas seguidas iguais nas 94 telas e uma cor de fundo trocada acusou 72 telas |
| 61.11 | Conferir clique pela mudança na tela (captura antes e depois) | `regras::mudanca_na_tela` em `computador.clicar`; testes `mudanca_na_tela_conta_os_pontos_que_mudaram`, `clique_diz_se_a_tela_mudou` |
| 61.12 | Teste de acessibilidade do cockpit: botões sem nome, alvos pequenos e simulação de daltonismo | `apps/zylos-cockpit/navegador/src/`: axe com regras WCAG 2.2 AA e três simulações de daltonismo por aba; 49 de 49 abas sem erro no CI |
| 62.9 | Fotos de tela com procedência: cada captura guarda commit e imagem da máquina | `xtask/src/capturas/procedencia.rs` (`procedencia.json` com commit, imagem do runner, Chrome e sistema; `--aprovar`/`--do-log` exigem `--execucao N`; teste `fotos_aprovadas_tem_procedencia`) |
| 65.11 | Foto de tela sem vazamento. Antes de mandar a captura ao modelo, apaga tudo fora da janela em foco | `apps/zylos-desktop/src-tauri/src/computador/recorte.rs`: tudo fora da janela em foco fica preto, sem mudar o tamanho; recorte impossível = nada enviado |
| 65.21 | Comparar telas por números. Médias por zona e percentis de luz e cor entre a foto e a referência | `crates/zylos-visual-qa/src/zonas.rs`: `comparar_png` por grade de zonas com tolerância |
| 78.6 | Clique com resultado esperado: o agente declara antes o que deve acontecer | `apps/zylos-desktop/src-tauri/src/computador/esperado.rs`: clique com resultado esperado (confirmado, contrariado, incerto); contrariado para a sequência |
| 78.14 | Conferir diagrama antes de entregar: checagens de SVG (texto cortado, caixas sobrepostas) | `crates/zylos-ferramentas/src/diagrama`: SVG conferido ao gravar; acha cada defeito plantado e devolve a nota ao bot |

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](rb-zylos-avaliacao-juizes.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
