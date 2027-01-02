### 2027-01-02 — F105: janelas, arquivos e texto da tela, com ideias do ToysRust

As sete tarefas têm código e teste automático; todas ficam 🟡 até a prova no Windows de verdade. Na nuvem o app foi só compilado para Windows, e os 290 testes dele passaram no Linux.

- 105.1 🟡 `computador.ler_texto` (`apps/zylos-desktop/src-tauri/src/computador/leitor.rs`): texto da janela pelo leitor do Windows, com token para clicar; janela bloqueada ou de outro programa não é lida. aceite: no PC, ler uma imagem com texto e clicar na linha certa.
- 105.2 🟡 `computador.arrumar_janelas` (`apps/zylos-desktop/src-tauri/src/computador/lugares.rs`), com "desfazer". aceite: no PC, duas janelas lado a lado sem fresta e de volta ao lugar.
- 105.3 🟡 `computador.quem_usa_arquivo` e o nome do programa na recusa de mover, renomear e apagar (`apps/zylos-desktop/src-tauri/src/computador/quem_usa.rs`), pelo Gerenciador de Reinicialização do Windows. aceite: arquivo aberto no Word recusado com o nome do Word.
- 105.4 🟡 `computador.renomear_arquivos` (`apps/zylos-desktop/src-tauri/src/computador/renomear.rs`): falha ou parada em cada passo devolve todos os nomes (testado passo a passo). aceite: no PC, dez arquivos com um sim; com um preso, nenhum muda.
- 105.5 🟡 Programa aberto como administrador e janela em outra área de trabalho são ditos na lista; clique, tecla e texto no primeiro são recusados com o motivo (`apps/zylos-desktop/src-tauri/src/computador/mod.rs`). aceite: os dois casos provocados no PC.
- 105.6 🟡 Texto escrito pelo zylos na área de transferência sai marcado para ficar fora do Win+V (`apps/zylos-desktop/src-tauri/src/computador/area.rs`). O que o Ctrl+C copia dentro de um programa é escrito por ele e ainda pode entrar. aceite: no PC, colar pelo bot não cria linha no Win+V.
- 105.7 🟡 Janela escondida pede o nível baixo de memória ao WebView2 (`apps/zylos-desktop/src-tauri/src/memoria_janela.rs`). O ganho ainda não foi medido. aceite: memória antes e depois no PC, com notificação chegando de janela escondida.

Revisão por `claude-gpt-6.3-astra` e `claude-fable-5.2`; três achados reais corrigidos (janela maximizada que demora a voltar, parada no meio do "desfazer", arquivo proibido dentro de pasta consultada). Mordida: quatro defeitos plantados juntos em `mod.rs` derrubaram três testes.
