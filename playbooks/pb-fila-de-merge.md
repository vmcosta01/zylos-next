# Playbook: o que entra no lote, quando congelar
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbooks relacionados:** runbooks/rb-zylos-prs.md, runbooks/rb-zylos-checagens-ci.md

## 1. Quando usar
Use este playbook quando a fila de PRs vai juntar vários PRs num lote e você precisa decidir o que entra, o que fica defora e quando parar de aceitar PRs novos.
A fila testa o lote inteiro em cima do master. Se o lote ficar vermelho, ela divide ao meio até achar o PR culpado.
Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Isso vale para todos os itens cobertos neste playbook.

## 2. Árvore de decisão
| Situação | Faça | Por quê |
|---|---|---|
| PR que mexe em teste que já existia | Tire do lote e peça revisão à parte | Teste editado exige revisão isolada, nunca em lote |
| PR que mexe em arquivo de superfície | Deixe entrar só com o bloco "o que o Victor precisa olhar" | A pessoa revisa só a superfície declarada |
| PR com CI vermelho | Não entre no lote | O lote só entra com CI verde |
Espere o prazo; se passar, cancele e rode de novo uma vez. Se vencer outra vez, vira aviso e nada entra.
| Master vermelho | Congele a fila | Lote e merges esperam até o master voltar ao verde |
| Lote vermelho | Divida ao meio | A divisão acha o PR culpado sem perder os outros |
| Dois PRs que só quebram juntos | Revise os arquivos comuns antes do CI | A revisão conjunta pega o defeito antes do teste do lote |
| PR que mexe em workflow, cofre, permissões ou limites | Peça o sim | Esses nunca entram sozinhos |
| PR dentro de uma regra aprovada | Pode entrar pela regra | A regra confere o diff de verdade |

## 3. Passo a passo de cada caminho
### 3.1. Antes de montar o lote
1. Rode `zylos-cli prs triagem` para ver o que cada PR aberto precisa agora.
2. Tire os PRs de fork da lista.
4. Confira se cada PR que mexe em arquivo de superfície tem o bloco "o que o Victor precisa olhar" no topo do corpo.
5. Confira se não há achado Bloqueador ou Maior aberto. Se houver, o PR não entra.

### 3.2. Montar o lote
2. Para só mostrar o que aconteceria, use `zylos-cli prs rodar --simular`.
Se o master estiver vermelho, não rode a rodada: a fila congela e avisa uma vez por commit e outro na volta.

### 3.3. Quando o lote ficar vermelho
2. O PR culpado volta para o autor com o motivo; os outros seguem.

### 3.4. Quando dois PRs só quebram juntos
2. Se a revisão conjunta achar defeito, corrija antes de rodar o lote.

### 3.5. Dar o sim
2. Para dar o sim e vigiar até o merge, use `zylos-cli prs enviar <NUMERO>`.
3. Para só vigiar um PR já aberto, sem dar sim, use `zylos-cli prs vigiar <NUMERO>`.
4. Para tirar o sim, use `zylos-cli prs nao <NUMERO>`.

### 3.6. Conferir o estado

## 4. O que nunca fazer
- Nunca entre um PR de fork no lote.
- Nunca entre um PR que mexe em teste que já existia sem revisão à parte.
- Nunca entre um PR com achado Bloqueador ou Maior aberto.
- Nunca entre um PR com CI vermelho.
- Nunca entre um PR que mexe em workflow, cofre, permissões ou limites sem o sim.
- Nunca rode a fila na pasta de trabalho: o clone da fila é dedicado e a worktree é separada.

## 5. Como saber que deu certo
- O lote entrou no master e o master ficou verde.
- Nenhum PR de fork entrou.
- Nenhum PR que mexeu em teste que já existia entrou sem revisão à parte.
- Nenhum PR com achado Bloqueador ou Maior aberto entrou.
- `zylos-cli prs estado` mostra os merges conferidos.
- Se o lote ficou vermelho, a divisão ao meio isolou um único PR culpado e os outros entraram.

## 6. Itens cobertos
- 33.12: cartão de aprovação e promoção ao núcleo por PR.

## Ver também

- [Runbook — o zylos cuidando dos próprios PRs (fila de merge)](../runbooks/rb-zylos-prs.md)
