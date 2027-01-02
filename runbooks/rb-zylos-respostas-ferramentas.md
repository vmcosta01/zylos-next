# Runbook: respostas que as ferramentas devolvem ao bot (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-26 · **Pacotes:** `crates/zylos-pensar`, `crates/zylos-agente`, `crates/zylos-ferramentas`, `crates/zylos-sandbox`, `apps/zylos-gateway`

## 1. O que é

Este documento explica o que o bot recebe de volta quando usa uma ferramenta. O objetivo é que o bot não perca o raciocínio anterior, veja o que mudou depois de uma edição, entenda nomes de argumento de outros agentes, suba um serviço que continua ligado, saiba como pedir mais tempo quando o tempo esgota, saiba que ninguém está olhando em execuções automáticas e receba imagens com o nome do arquivo.

Os itens 80.2, 80.3, 80.4, 80.5, 80.6, 80.7 e 80.10 estão 🟡: têm código pronto, mas ainda sem prova em uso real. O item 80.8 está ✅: mede antes e depois e já tem prova com modelo falso e com modelo real. O código não oferece um comando de terminal para ligar ou desligar cada um desses itens; a configuração fica no `provedores.toml`, quando o item depende dela.

## 2. Nível Júnior: passo a passo

Para quem não programa: não há um botão novo para apertar. O comportamento muda dentro do bot. Use o passo a passo abaixo para conferir se o zylos está respondendo bem.

1. Dê uma tarefa ao bot com `zylos-cli bot executar <NOME> <TAREFA>`. O bot usa as ferramentas e a CLI acompanha.
2. Se o bot pedir aprovação, decida com `zylos-cli bot decidir <EXECUCAO>`. Se ele fizer uma pergunta, responda com `zylos-cli bot responder <EXECUCAO> <RESPOSTA>`.
3. Se o bot editar um arquivo, ele deve ver o que mudou. Se ele subir um serviço, ele deve pedir aprovação antes.
4. Se o bot ler uma imagem, ele deve receber a imagem com o nome do arquivo. Se o modelo não enxergar, ele recebe um aviso no lugar da imagem.
5. Se o bot rodar um programa demorado, o aviso de tempo esgotado deve dizer como pedir mais tempo.
6. Se a execução for de agenda, evento, webhook, incidente ou pulso, o bot deve saber que ninguém está acompanhando.
7. Para medir antes e depois, rode `cargo run -p zylos-exemplos --example 25_respostas_ferramentas`. Sem `ZYLOS_BOT`, roda os 11 cenários com modelo falso; com `ZYLOS_BOT`, roda as tarefas com modelo real.

Quando parar e pedir ajuda: se o bot não pedir aprovação para subir um serviço, se ele não ver o que mudou depois de editar, se ele não receber a imagem, ou se o aviso de tempo esgotado não disser como pedir mais tempo. Anote o que aconteceu e mostre para quem cuida do sistema.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli bot executar <NOME> <TAREFA>` | Dá uma tarefa ao bot: ele usa as ferramentas, e a CLI acompanha e pergunta quando ele pedir aprovação ou fizer uma pergunta |
| `zylos-cli bot decidir <EXECUCAO>` | Aprova ou recusa o que uma execução está esperando |
| `zylos-cli bot responder <EXECUCAO> <RESPOSTA>` | Responde a pergunta que uma execução fez |
| `zylos-cli bot perguntar <NOME> <PERGUNTA>` | Faz uma pergunta ao bot e imprime a resposta (sem ferramentas) |
| `zylos-cli status` | Confere o estado do gateway e dos subsistemas |

### Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `arquivos.ler` | Lê um arquivo; entrega imagens com o nome do arquivo |
| `arquivos.editar` | Edita um arquivo e mostra o diff ao modelo |
| `arquivos.editar_varios` | Edita vários arquivos |
| `arquivos.escrever` | Escreve um arquivo e mostra o diff ao modelo |
| `arquivos.aplicar` | Aplica mudanças e mostra o diff ao modelo |
| `arquivos.listar` | Lista arquivos; com `nome`, acha pelo nome em todas as pastas (34.16) |
| `arquivos.procurar` | Procura em arquivos |
| `servico.iniciar` | Sobe um servidor que continua de pé entre os passos da execução |
| `processo.listar` | Mostra processos em segundo plano, incluindo o serviço |
| `servico.iniciar` | Sobe um servidor que continua de pé entre os passos da execução; pede aprovação, escuta só em 127.0.0.1 e morre no fim da execução, salvo `manter` |
| `web.ler` | Lê uma página da web |

### Variáveis e campos

| Nome | Para que serve |
|---|---|
| `devolve_raciocinio` | Em `provedores.toml`: `true` liga o retorno do raciocínio anterior ao modelo; sem o campo, não volta. É lido ao iniciar |
| `suporta_visao` | Em `provedores.toml`: `true`/`false`; `false` = no lugar da imagem vai o aviso de que o modelo não enxerga; sem o campo, o zylos manda a imagem e, se o modelo recusar, refaz o pedido sem ela e lembra |
| `ZYLOS_BOT` | No exemplo de medição: com ele, roda tarefas com modelo real; sem ele, roda os 11 cenários com modelo falso |
| `ZYLOS_F80_SAIDA` | Arquivo de saída das linhas de medição; padrão `target/f80.jsonl` |
| `ZYLOS_F80_ROTULO` | Rótulo da medição, como `antes` ou `depois` |
| `ZYLOS_F80_EXIGIR` | Com `=1`, qualquer erro faz o programa sair com código 1 |
| `ZYLOS_F80_SO` | Roda uma tarefa real só, pelo id |
| `ZYLOS_F80_VEZES` | Muda as repetições das tarefas reais |

### Rotas

| Rota | Para que serve |
|---|---|
| `/v1/chat/completions` | Formato da OpenAI para conversar com o provedor |
| `/v1/messages` | Formato da Anthropic para conversar com o provedor |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O bot não vê o que mudou depois de editar | O diff não foi mostrado ao modelo | Confira se a edição foi feita com `arquivos.editar`, `arquivos.aplicar` ou mexendo no repositório |
| O bot recebe erro de nome de argumento | O nome veio de outro agente e não foi traduzido | Confira se a chamada chegou antes das regras e da aprovação; dois valores diferentes para o mesmo campo são recusados |
| O serviço sobe sem pedir aprovação | A aprovação não foi exigida | `servico.iniciar` sempre pede aprovação; confira a execução |
| O serviço escuta na rede toda | O serviço não ficou só em 127.0.0.1 | O serviço deve escutar só em 127.0.0.1 na porta pedida, sem internet |
| O aviso de tempo esgotado não diz como pedir mais | O corte por tempo não trouxe a orientação | Confira se o programa demorado foi rodado com `codigo.executar` e se o aviso veio do corte por tempo; se não vier, anote o aviso e mostre para quem cuida do sistema |
| O bot não sabe que ninguém acompanha | A execução não avisou o bot | Confira se a execução é de agenda, evento, webhook, incidente ou pulso |
| O bot não recebe a imagem | O modelo não enxerga ou a imagem não foi entregue | Se o modelo não enxerga, ele recebe um aviso no lugar da imagem |
| A busca por nome diz `[INCOMPLETO]` | A pasta é enorme e o índice dos nomes ainda está sendo montado, ou o disco não é NTFS | Repita daqui a pouco, ou diga em `caminho` uma pasta mais funda |
| O raciocínio anterior não volta | O item está desligado de fábrica | Ligue com `devolve_raciocinio = true` no `provedores.toml` e reinicie o zylos, pois o campo é lido ao iniciar |

## 4. Nível Sênior: decisões, limites e riscos

O raciocínio anterior volta só ao mesmo provedor e modelo que o escreveu, no formato da OpenAI. Se o serviço recusar, o pedido é refeito sem ele e isso fica lembrado. O item vem desligado de fábrica porque a medição da 80.8 apontou este item como culpado de uma piora. Para ligar, use `devolve_raciocinio = true` no `provedores.toml`; o campo é lido ao iniciar, e sem o campo o raciocínio não volta.

A busca por nome (34.16) anda pela pasta; no Windows, se passar de 400 ms, monta um índice só de nomes na memória, que some depois de 10 minutos sem uso. Com direito de administrador ele vem da tabela de arquivos do NTFS; sem, de uma passada pela pasta. O zylos não pede elevação, e a resposta só traz o que está na pasta de trabalho do bot. A medida é o teste `medir_numa_pasta_de_verdade`, que só mostra contagens e tempos.

Editar, aplicar mudanças e mexer no repositório mostram o diff ao modelo, com limite de tamanho. Arquivo novo não repete o conteúdo.

Nomes de argumento de outros agentes, como `file_path` e `old_string`, são traduzidos quando a chamada chega, antes das regras e da aprovação. Dois valores diferentes para o mesmo campo são recusados; o erro sai em português e lista os campos aceitos.

`servico.iniciar` sempre pede aprovação, escuta só em 127.0.0.1 na porta pedida, sem internet, com limite de tempo, memória e processos. Ele morre no fim da execução, salvo `manter`. No Linux foi testado de verdade, com 5 testes, incluindo o serviço que tenta abrir para a rede e é derrubado. No Windows o serviço subiu e respondeu num PC de verdade; faltam lá os testes de unidade. No macOS nem a compilação foi conferida aqui.

O corte por tempo diz como pedir mais e o que fazer no máximo. Barras de progresso viram só o último quadro.

Execução de agenda, evento, webhook, incidente ou pulso avisa o bot de que ninguém acompanha. Nenhuma aprovação foi afrouxada.

`arquivos.ler` entrega png, jpg, gif e webp com o nome do arquivo. Modelo que não enxerga recebe o aviso no lugar da imagem. Os prints do controle do computador seguem o mesmo caminho nos modelos do formato da OpenAI: vão numa mensagem logo depois do resultado.

A medição da 80.8 refez os 11 cenários do oppi em Rust com o modelo falso: 11 de 11 no Linux e no Windows. As rodadas com modelo real, gpt-6.3-astra, não mostraram piora pelas regras escritas antes. A repetição da 6ª rodada com modelo real foi 48 x 48, nenhuma regra acusa piora. A 3ª rodada, só o programa demorado (três rodadas somadas, 24 por lado), foi 22 x 19, piora confirmada; a regra apontou a 80.2, agora desligada. As 9 falhas deixaram o programa em segundo plano dentro de `codigo.executar`, onde ele morre com a chamada; a descrição e o aviso de tempo agora dizem isso.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 80.2 | 🟡 Devolver o raciocínio ao modelo. O raciocínio anterior volta só ao mesmo provedor e modelo, refeito sem ele se recusado; desligado de fábrica (`devolve_raciocinio = true` liga). Aceite: medir com modelo real antes de ligar de fábrica (a 80.8 apontou piora com ele ligado). | `crates/zylos-pensar/src/conversa.rs` e `crates/zylos-agente/src/cerebro.rs`; testes em `crates/zylos-agente/tests/provedor_http.rs` |
| 80.3 | 🟡 Mostrar o que mudou depois de editar. Editar, aplicar mudanças e mexer no repositório mostram o diff ao modelo, com limite de tamanho. Aceite: medir o item sozinho com modelo real (a 80.8 cobre a lista toda). | `crates/zylos-ferramentas/src/diff.rs` |
| 80.4 | 🟡 Aceitar nomes de argumento comuns e explicar o erro. Nomes de argumento de outros agentes traduzidos antes das regras e da aprovação. Aceite: medir o item sozinho com modelo real (a 80.8 cobre a lista toda). | `crates/zylos-ferramentas/src/argumentos.rs`; teste `argumentos_traduzidos_antes_da_regra` |
| 80.5 | 🟡 Serviço que continua ligado. Ferramenta para subir um servidor que continua de pé entre os passos. Aceite: testes de unidade no Windows e compilação no macOS. | `crates/zylos-ferramentas/src/servico.rs`; `crates/zylos-sandbox/src/servico.rs` |
| 80.6 | 🟡 Aviso de tempo esgotado e barra de progresso. O corte por tempo diz como pedir mais; barras de progresso viram só o último quadro. Aceite: medir o item sozinho com modelo real (a 80.8 cobre a lista toda). | `crates/zylos-sandbox/src/saida.rs` |
| 80.7 | 🟡 Instrução para trabalho sem ninguém olhando. Em execução agendada, avisar o bot de que ninguém acompanha. Aceite: medir o item sozinho com modelo real (a 80.8 cobre a lista toda). | `apps/zylos-gateway/tests/planos_gatilhos.rs` |
| 80.8 | ✅ Medir antes e depois. Os 11 cenários de teste do oppi refeitos em Rust com o modelo falso. Aceite: repetição da 6ª rodada com modelo real: 48 x 48, nenhuma regra acusa piora. | `examples/25_respostas_ferramentas.rs` |
| 80.10 | 🟡 Imagem com nome. `arquivos.ler` entrega imagens com o nome do arquivo; modelo sem visão recebe aviso. Aceite: medir o item sozinho com modelo real (a 80.8 cobre a lista toda). | `crates/zylos-ferramentas/src/arquivos.rs` e `crates/zylos-pensar/src/conversa.rs` |

## Ver também

- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](rb-zylos-mapa-codigo.md)
- [Runbook: a porta do GitHub (rb-zylos-porta-github)](rb-zylos-porta-github.md)
