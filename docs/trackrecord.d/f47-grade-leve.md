# F47.11: grade da planilha desenha rápido

Medido no app instalado (24/12): depois do PR #498, buscar as linhas levava ~0,05 s, mas a tela demorava 5 a 9 s para encher. O tempo ia em desenhar as células: cada uma das ~4.000 células criava três ligações à seleção e às colunas congeladas.

- Células comuns ficam estáticas. A seleção no corpo é uma caixa única por cima da grade (`caixa_da_selecao`). Só as células presas (linhas/colunas congeladas) e as da lista do filtro acompanham a seleção.
- O corpo usa `<For>` com chave (linha, versão). Na rolagem as linhas que continuam na tela são reaproveitadas. A versão sobe em toda recarga (abrir, aba, gravar, colar, desfazer, congelar), e aí todas as linhas são refeitas.
- O que o corpo desenha (`desenho`) muda uma vez por resposta, depois de `inicio`, `grade` e `congeladas` já estarem certos.
- Revisão: GPTAstra (GhostCLI). Apontou a caixa de seleção "fora da janela"; recusado após conferir: o corpo tem a altura da planilha inteira e a caixa fica no lugar exato da linha, que reaparece ali ao rolar.
