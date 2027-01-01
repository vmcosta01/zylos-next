# POP — Conferir peça e citações antes de protocolar (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-juridico.md / **Público:** a pessoa dona do sistema e o agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Conferir a peça e as citações dela antes de protocolar.
O procedimento usa a ficha do tipo de peça, a conferência de citações e a conferência de apoio.

## 2. Pré-condições
- [ ] A peça está pronta para conferência.
- [ ] A pasta do acervo de normas está pronta.
- [ ] O acervo tem pelo menos 100 normas.
- [ ] O comando `zylos-cli peca ficha` está disponível.
- [ ] O comando `zylos-cli citacoes` está disponível.
- [ ] O comando `zylos-cli peca conferir` está disponível.
- [ ] O comando `zylos-cli sustenta` está disponível.

## 3. Procedimento
1. Veja a ficha do tipo de peça.
Rode: `zylos-cli peca ficha`
Deve aparecer a ficha do tipo de peça.
 Se não aparecer, pare e peça ajuda.
2. Confira a peça contra a ficha.
Rode: `zylos-cli peca conferir <ARQUIVO>`
Deve aparecer o resultado da conferência.
Se aparecer falta ou problema, corrija a peça e volte ao passo 2.
3. Confira as citações de lei.
Rode: `zylos-cli citacoes --acervo <ACERVO> <ARQUIVO>`
Deve aparecer o veredito de cada citação.
Se aparecer 🔴, a norma está no acervo e o artigo não existe nela.
Se aparecer ⚠️, confira a citação na fonte.
Se aparecer 🔴 ou ⚠️ sem nota, não protocole ainda.
4. Confira se a decisão citada sustenta a tese.
Rode: `zylos-cli sustenta --bot <BOT> <PEDIDOS>`
Deve aparecer o parecer com trecho literal da decisão.
Se o parecer for recusado, a citação fica não verificada.
Se a citação ficar não verificada, não protocole ainda.
5. Confira os números da afirmação.
Todo número da afirmação tem de estar no trecho citado.
Se algum número não estiver no trecho, corrija a afirmação.
6. Confira as normas levantadas.
Toda norma levantada na análise tem de estar citada na peça ou ter motivo.
Se faltar norma ou motivo, corrija a peça e volte ao passo 2.

## 4. Validação
- A ficha do tipo de peça foi vista.
- A peça passou na conferência da ficha.
- Nenhuma citação ficou 🔴 sem explicação.
- Nenhuma citação ficou ⚠️ sem conferência na fonte.
- Cada decisão citada tem trecho literal que sustenta a tese.
- Todo número da afirmação está no trecho citado.
- Toda norma levantada está citada ou tem motivo.

## 5. Como voltar atrás
- O código não oferece um comando para desfazer a conferência.
- Corrija a peça e rode a conferência de novo.

## 6. Quando parar e pedir ajuda
- A ficha do tipo de peça não aparece.
- A conferência da peça não aparece.
- O acervo tem menos de 100 normas.
- Uma citação fica 🔴 e não há como explicar.
- Uma decisão citada não tem trecho literal.
- Um número da afirmação não está no trecho citado.

## 7. Itens cobertos
- 63.4: Todo número da afirmação tem de estar no trecho citado | ✅
- 64.1: Conferência de citações de lei (`zylos-cli citacoes`) | 🟡
- 78.4: Citação que existe mas não serve: outro modelo lê a decisão citada e responde com trecho literal | ✅
- 82.2: Conferência antes de protocolar conforme o tipo de peça | ✅
- 82.4: Ficha para cada tipo de peça | ✅
- 82.6: Nenhuma norma do caso esquecida | ✅

## Ver também

- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](../runbooks/rb-zylos-juridico.md)
