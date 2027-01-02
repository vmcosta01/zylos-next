# Playbook: quanta liberdade dar ao agente
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbooks relacionados:** runbooks/rb-zylos-ganchos-modos.md, runbooks/rb-zylos-aprovacao-unica.md, runbooks/rb-zylos-risco-e-vazamento.md

## 1. Quando usar
Use este playbook quando a pessoa precisa decidir quanto o agente pode fazer sem parar para perguntar.
Use também quando uma execução parou esperando aprovação e a pessoa quer mudar o modo dela.
Use quando um gancho ou uma política precisa valer para todas as chamadas, e não só para uma execução.

## 2. Árvore de decisão
| Situação | Faça | Por quê |
|---|---|---|
| Só leitura e pesquisa | Use o modo plano | Nada que escreve roda até a pessoa aprovar o resumo |
| Trabalho normal no espaço de trabalho | Use o modo aceitar_edicoes | Grava no espaço de trabalho sem perguntar; o que mexe fora da máquina ou não tem volta pede aprovação |
| Trabalho normal, mas com revisor automático ligado | Use o modo automatico | Igual a aceitar_edicoes, pensado para o revisor resolver pedidos de risco baixo e médio |
| Cada mudança precisa da pessoa | Use o modo manual | Pergunta antes de qualquer mudança, inclusive gravar arquivo |
| O bot deve trabalhar até o fim sem perguntar | Desligue a supervisão em Preferências > Supervisão humana, no geral ou só naquele bot | Os passos graves ainda pedem o sim, até a pessoa liberar cada um |
| Testes automáticos e CI | Use o modo sem_perguntar | Nunca para esperando aprovação |
| Uma tarefa grande, sem resumo aprovado | Comece no modo plano | O resumo é apresentado antes de qualquer código |
| Uma execução já parada esperando aprovação | Troque o modo dela com `zylos-cli bot modo <EXECUCAO> <MODO>` | Só o dono ou um admin pode afrouxar o modo |
| Uma regra precisa valer para um bot, um projeto ou a instalação inteira | Use `politicas.toml` e confira com `zylos-cli politicas testar` | A regra mais restritiva vence, venha de qual camada vier |
| Uma regra precisa rodar sozinha antes e depois das ações | Use um arquivo `ganchos.toml` aprovado | O arquivo só vale depois da aprovação; a versão aprovada é a que vale |

## 3. Passo a passo de cada caminho

### Escolher o modo de uma execução
1. No chat do cockpit, use `/modo` para ver a lista e `/modo nome` para trocar o modo do seletor.
2. Para valer só naquela mensagem, use `/modo X faça tal coisa` ou `/plano tal coisa`.
3. Para voltar ao padrão do bot, use `/modo padrao`.
4. Na linha de comando, use `zylos-cli bot executar <NOME> <TAREFA>` com `--modo <MODO>`.
5. Para trocar o modo de uma execução já parada, use `zylos-cli bot modo <EXECUCAO> <MODO>`.

### Usar o modo plano
1. Comece a tarefa no modo plano.
2. O agente lê e pesquisa à vontade.
3. O agente escreve os passos e apresenta um resumo com `plano.apresentar`.
4. A execução para. A pessoa aprova ou recusa.
5. Se aprovar, o modo vira `aceitar_edicoes` e o agente executa.
6. Se recusar, o motivo volta para o agente, que continua no modo plano.

### Usar políticas em camadas
1. Escreva a regra em `politicas.toml` na camada certa: instalação, projeto ou bot.
2. Confira sem subir nada com `zylos-cli politicas testar`.
3. Use `--ferramenta` e `--argumentos` para ver qual regra vale para uma chamada.
4. Se um exemplo não bater, o carregamento é impedido. Corrija o arquivo e rode de novo.

### Usar ganchos
1. Veja os arquivos e a situação de cada um com `zylos-cli ganchos listar`.
2. Confira por que um gancho dispararia ou não com `zylos-cli ganchos diagnostico`.
3. Aprove a versão atual com `zylos-cli ganchos aprovar <ARQUIVO>`.
4. Para tirar a aprovação, use `zylos-cli ganchos remover <ARQUIVO>`.
5. Se o arquivo mudar depois da aprovação, continua valendo a versão aprovada até a pessoa aprovar a nova.

### Decidir uma aprovação
1. Veja as aprovações pendentes no cockpit.
2. Decida com `zylos-cli bot decidir <EXECUCAO>` quando a execução está esperando.
3. Se a pessoa quiser lembrar a decisão, use `lembrar` na decisão da rota de decisão.
4. Se a aprovação expirou, o gateway marca como expirada e o pedido volta para a pessoa.

## 4. O que nunca fazer
Nunca afrouxe o modo sem ser dono ou admin. O gateway responde 403 para os outros.
Nunca confie num arquivo `ganchos.toml` que ainda não foi aprovado.
Nunca suponha que o modo `sem_perguntar` serve para trabalho normal. Ele é para testes automáticos e CI.
Nunca use o modo `automatico` sem revisor esperando que ele resolva pedidos sozinho. Sem revisor, ele se comporta como `aceitar_edicoes`.
Nunca edite um `ganchos.toml` aprovado esperando que a nova versão valha na hora. A versão aprovada continua valendo até a nova aprovação.
Nunca deixe um gancho que barra quando falha ficar calado. Ele nunca é calado.

## 5. Como saber que deu certo
O modo escolhido aparece no seletor do chat e vale por bot, guardado neste navegador.
Uma execução no modo plano para no resumo, e só segue depois da aprovação.
`zylos-cli politicas testar` mostra a regra que vale sem subir nada.
`zylos-cli ganchos listar` mostra cada arquivo, a situação e o que cada regra faz.
Uma aprovação decidida some da lista de pendentes e a execução segue.

## 6. Itens cobertos
- 32.8: Política declarativa em arquivo com testes (`politicas.toml`) | ✅
- 37.3: P0: Ganchos do laço do agente (antes/depois de ferramenta, aprovação, fim de turno, compactação, sessão, arquivo mudou, subagente) que bloqueiam, reescrevem ou acrescentam contexto | 🟡
- 37.4: P0: Modos de permissão nomeados (manual, aceitar edições, plano, automático, sem perguntar) e regras com curinga por ferramenta e argumento | ✅
- 15.4: Uma rota | ✅
- 15.5: Regras lembradas | ✅
- 15.6: Expiração e escalonamento | ✅
- 32.2: Revisor automático de aprovações (modo inteligente) com pisos fixos | ✅
- 63.6: Gancho que falha fica quieto e o laço segue | 🟡

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [Runbook: Ganchos do laço do agente e modos de permissão](../runbooks/rb-zylos-ganchos-modos.md)
