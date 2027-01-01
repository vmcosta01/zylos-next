# POP — Revisar contrato em Word (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-contratos-word.md / **Público:** a pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Revisar um contrato em Word, cláusula por cláusula, do ponto de vista de um lado declarado.
O procedimento lê o contrato como ele é, pede a revisão ao modelo, confere a revisão e devolve o contrato com as mudanças marcadas.

## 2. Pré-condições
- [ ] O contrato está em Word, no formato .docx.
- [ ] Você sabe de qual lado é a revisão: o lado declarado vai para o comando de pedido.
- [ ] O Word do PC está disponível para abrir o resultado no fim.

## 3. Procedimento
1. Leia o contrato como ele é.
Rode: `zylos-cli contrato ler <ARQUIVO>`
Deve aparecer o contrato com as alteraçõesmarcadas, os comentários e os números das cláusulas.
Se nada aparecer, confira se o arquivo é .docx e se o caminho está certo. O código não oferece um comando para isso além deste.
2. Escreva a instrução de revisão.
Rode: `zylos-cli contrato pedido <ARQUIVO> --lado <LADO>`
Deve aparecer a instrução para um modelo revisar o contrato, do ponto de vista do lado declarado.
Se não aparecer, confira o lado declarado e o caminho do arquivo.
3. Peça a revisão ao modelo.
Entregue a instrução do passo 2 ao modelo e guarde a resposta em JSON.
O código não oferece um comando para isso: a revisão é feita pelo modelo, fora da CLI.
4. Devolva o contrato com as marcas.
Rode: `zylos-cli contrato marcar <ARQUIVO> <REVISAO>`
Deve aparecer o contrato marcado, o contrato limpo e o relatório.
O marcado traz inclusões, exclusões e comentários do Word, em nome do advogado.
O limpo traz as nossas marcas aceitas.
As marcas dos outros não mudam.
Se não aparecer, confira se a revisão está em JSON e se o arquivo é .docx.
5. Confira a revisão antes de usar.
A conferência verifica se o trecho existe no contrato, se a base existe na lei e se a redação sugerida não usa regra vencida.
O que não passa vira aviso.
O relatório traz o parecer de cada cláusula e diz quais o modelo não mostrou ter lido: leia você essas.
O ponto "Falta no contrato" pede uma regra nova: a cláusula citada em "Onde entra" é só o lugar dela, e não está errada.
Se aparecer aviso, corrija a revisão e rode o passo 4 de novo.
6. Abra o resultado no Word do PC.
Abra o contrato marcado no Word.
 Aceite as mudanças uma a uma e confira se o texto final é o esperado.
Se o Word não abrir o arquivo, confira se o arquivo marcado foi gravado no passo 4.

## 4. Validação
- [ ] O comando `zylos-cli contrato ler <ARQUIVO>` mostrou alterações marcadas, comentários e números.
- [ ] O comando `zylos-cli contrato marcar <ARQUIVO> <REVISAO>` gravou o marcado, o limpo e o relatório.
- [ ] A conferência não deixou aviso sem tratar.
- [ ] No Word do PC, aceitar tudo deu o texto limpo e recusar tudo devolveu o original.

## 5. Como voltar atrás
- [ ] Guarde o contrato original antes de começar. O procedimento não apaga o original.
- [ ] Se algo sair errado, use o contrato limpo ou o original para recomeçar.
- [ ] Para desfazer uma mudança no Word, recuse a marca dela. Para desfazer tudo, recuse todas as marcas.

## 6. Quando parar e pedir ajuda
- [ ] Se o contrato não abrir no Word do PC.
- [ ] Se a conferência mostrar aviso que você não sabe corrigir.
- [ ] Se o lado declarado não estiver claro.
- [ ] Se aparecer uma cláusula sem número ou com número repetido.

## 7. Itens cobertos
- 83.1: Ler o contrato como ele é. O leitor de Word mostra o que foi incluído, excluído, comentado e numerado. 🟡 Código pronto, ainda sem prova em uso real.
- 83.2: Devolver o contrato com marcas de revisão. Cópia marcada e cópia limpa, com as mudanças no nome do advogado.
- 83.4: Revisar cláusula a cláusula, de um lado declarado. A conferência confere trecho, base na lei, regra vencida e se cada cláusula ganhou parecer. 🟡 Código pronto, ainda sem prova em uso real.

## Ver também

- [Runbook: contratos em Word, minutas, comparação (zylos)](../runbooks/rb-zylos-contratos-word.md)
