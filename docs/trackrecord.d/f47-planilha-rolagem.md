# F47.11: rolagem da planilha mais fluida

Achado no teste real do app: ao rolar, as próximas linhas demoravam a aparecer.

- A tela só pedia a próxima janela quando as linhas já faltavam na tela; agora pede quando falta menos de uma tela para a borda.
- Cada evento de rolagem mandava um pedido novo e jogava fora o anterior, então nada aparecia até a rolagem parar. Agora a rolagem manda um pedido por vez e, quando ele chega, busca a última posição pedida.
- Janela de 80 para 160 linhas, com 40 acima da primeira visível.
- Revisão: GPTAstra (GhostCLI). Os 4 apontamentos foram conferidos no código e recusados: o laço de busca não se repete logo após carregar (`precisa_buscar(82, 122)` é falso), e a tarefa antiga não deve zerar `em_voo` quando uma recarga mais nova já é a dona dele.
