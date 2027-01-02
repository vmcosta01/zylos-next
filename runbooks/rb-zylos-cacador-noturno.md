# Runbook: caçador de falhas, laço noturno, zylos que melhora o próprio código (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-evolucao`, `crates/zylos-avaliacao`, `crates/zylos-sandbox`, `examples/14_coordenador_de_projeto.rs`

## 1. O que é

O zylos melhora o próprio código à noite, sem mexer em nada fora do que foi liberado. Um modelo propõe uma mudança pequena, o zylos mede se ficou melhor e só mantém o que melhorou de verdade. Cada tentativa vira um commit num ramo próprio, e nada é mexido fora dos arquivos liberados.

O caçador noturno lê um crate que tem testes e aponta falhas, cada uma com um teste que a mostra. Um modelo de outra família, o juiz, confere cada achado. O laço de experimentos propõe, aplica, mede e mantém só o que melhora a nota. O portão decide se a mudança entra, com zero regressão no conhecido e no separado.

## 2. Nível Júnior: passo a passo

Para quem não programa: o que fazer, o que deve aparecer, quando parar e pedir ajuda.

### 2.1. Ver o que o caçador achou hoje

1. Abra o terminal.
2. Rode: `zylos-cli evolucao cacador`
3. O que deve aparecer: o relatório do caçador de hoje, com os achados e o que não rodou.
4. Se aparecer `FALHA:` no resumo, a noite não teve caçada. Pare e peça ajuda.

### 2.2. Caçar falhas agora

1. Rode: `zylos-cli evolucao cacar`
2. O que deve aparecer: a caçada roda com caçador e juiz de famílias de modelo diferentes.
3. Se o juiz e o caçador forem da mesma família, a caçada nem começa. Pare e peça ajuda.

### 2.3. Ver as melhorias que estão esperando

1. Rode: `zylos-cli evolucao melhorias`
2. O que deve aparecer: o backlog de melhorias, em ordem de dor.
3. Se não aparecer nada, não há melhoria esperando. Não faça nada.

### 2.4. Rodar um experimento noturno

1. Rode: `zylos-cli evolucao experimento --alvo docs/experimentos/exemplo-rag-e5.toml --propositor <bot>`
2. O que deve aparecer: uma tabela no terminal com as tentativas.
3. Antes da primeira tentativa, o zylos mede o código sem mudança contra ele mesmo e diz qual é o menor ganho que dá para provar naquele computador.
4. Se algo foi mantido, o zylos mede tudo de novo no fim, contra o código do começo da noite. Só com o ganho confirmado e `--pr` ele abre um PR em rascunho.
5. Se a tabela não aparecer, pare e peça ajuda.

### 2.5. Quando parar e pedir ajuda

- O resumo mostra `FALHA:`.
- O PC não acordou para o laço noturno.
- O comando não aparece na lista de comandos da CLI.
- Qualquer número ou prazo que não esteja neste documento.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1. Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli evolucao cacador` | Relatório do caçador de um dia (padrão: hoje) |
| `zylos-cli evolucao cacar` | Caça falhas agora (caçador e juiz de famílias de modelo diferentes) |
| `zylos-cli evolucao melhorias` | O backlog de melhorias |
| `zylos-cli evolucao abrir-melhoria` | Abre agora o PR rascunho da próxima melhoria, se as travas deixarem |
| `zylos-cli evolucao resumo` | Resumo de um dia (padrão: hoje): o que mudou sozinho, o que espera aprovação, gasto |
| `zylos-cli evolucao rodar` | Roda os casos minerados no zylos de agora (sem gasto) e mostra o que ainda falha |
| `zylos-cli evolucao minerar` | Mina agora as falhas repetidas das últimas execuções e grava os casos herméticos |
| `zylos-cli evolucao propostas` | Propostas (pendentes primeiro) |
| `zylos-cli evolucao aprovar <ID>` | Aplica uma proposta pendente |
| `zylos-cli evolucao rejeitar <ID>` | Rejeita uma proposta pendente |
| `zylos-cli evolucao desfazer` | Desfaz um commit, tudo que mudou sozinho hoje ou desde um dia |
| `zylos-cli evolucao historico` | Últimos commits do conhecimento |
| `zylos-cli evolucao lacos` | Laços de melhoria pausados (retomam sozinhos na próxima volta, de onde pararam) |
| `zylos-cli evolucao revisao` | Diz se a mudança mexe em teste que já existia e por isso exige revisão à parte |
| `zylos-cli evolucao linha-base --testes <TESTES>` | Congela a linha de base (hash dos arquivos + resultado de cada teste) antes de uma reescrita grande |
| `zylos-cli evolucao candidato --testes <TESTES>` | Confere o candidato contra a linha de base: teste que passava e quebrou ou sumiu barra |
| `zylos-cli evolucao desvio <PLANO>` | Compara um plano (markdown) com o código Rust acompanhado pelo git |
| `zylos-cli evolucao pastas --bot <BOT>` | Escreve um `_visao.md` em cada pasta do projeto, resumida por um bot (só leitura) |
| `zylos-cli evolucao sessoes` | Lê as sessões do Claude Code e do Codex desta máquina e vira cada memória ou skill achada numa proposta |
| `zylos-cli evolucao experimento --alvo <ALVO> --propositor <PROPOSITOR>` | Roda agora um experimento de evolução, local, sem gateway |
| `cargo run -p zylos-exemplos --example 14_coordenador_de_projeto` | Avaliação do coordenador de projeto |
| `cargo test -p zylos-exemplos --test ensaio` | Ensaio noturno sem rede nem chave real |
| `cargo test -p zylos-avaliacao` | Portão tipado do noturno (`FalhaGate`) |

### 3.2. Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_BOT` | Sem ele, um modelo falso faz o papel do coordenador e da conversa. Com `ZYLOS_BOT=<nome>`, o coordenador e a conversa usam o modelo real desse bot. |
| `ZYLOS_NOTURNO_EXECUCOES` | Os exemplos 02, 09 e 11 gravam as execuções nele no noturno. |
| `ZYLOS_ANTI_SORTE` | Liga o portão anti-sorte para os laços de melhoria. |
| `ZYLOS_TESTE_GHOSTCLI_KEY` | Chave de teste usada no ensaio noturno. |

### 3.3. Rotas

| Rota | Para que serve |
|---|---|
| `/v1/chat/completions` | Usada pelo exemplo do coordenador de projeto. |
| `/presenca` | Quem estava fora recebe um resumo que junta os avisos. |
| `POST /api/v1/evolucao/faltou` | Registra um pedido de algo que faltou. |

### 3.4. Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `memoria.jsonl` | Memória das tentativas do laço noturno. |
| `ReplayHermetico` | Avaliador do portão do laço de melhoria do próprio harness. |
| `zylos-portao` | Passo final do noturno: avalia as execuções gravadas. |

### 3.5. Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O resumo mostra `FALHA:` | A noite não teve caçada. | Rode `zylos-cli evolucao cacador` e veja o motivo. |
| A caçada nem começa | Juiz e caçador da mesma família. | Use um juiz de outra família. |
| O mesmo erro se repete duas vezes | A mesma assinatura de erro se repetiu. | A caçada para; confira o relatório. |
| O PC dorme durante o laço | A execução não passou de 2 min ou o pedido de não dormir não foi feito. | Confira no PC real se o laço ficou acordado. |
| O ensaio recusa rodar | Encontrou uma chave de API real no ambiente. | Tire a chave do ambiente e rode de novo. |
| Nenhum PR foi aberto | Sem melhoria mantida. | Não é erro: sem melhoria, não abre PR nenhum. |
| A tentativa aparece como não provada | O ganho cabe na variação do computador, ou é menor que `ganho_minimo_pct`. | Não é erro: o código voltou ao que era. Se acontece sempre, meça com o PC parado. |
| A tentativa aparece como resultado mudou | Ficou diferente do original em `prefixo_resultado`, `arquivos_resultado` ou `bancos_resultado`. | Não é erro: mais rápido e errado é desfeito. |
| O alvo é recusado por falta de resultado a conferir | O arquivo do alvo não diz o que tem de continuar igual. | Preencha um dos três campos, ou escreva o motivo em `sem_conferencia`. |
| O PR não sai de rascunho | Faltam 3 revisões limpas de pelo menos 2 famílias de modelo. | Espere as revisões no commit atual. |

## 4. Nível Sênior: decisões, limites e riscos

### 4.1. Decisões

- Um módulo por vez, teto de tokens e zero regressão no conhecido e no separado.
- O juiz é de outra família do caçador. Se forem da mesma família, a caçada nem começa.
- O veredito do juiz é uma linha só, presa ao hash do achado: `VEREDITO-ACHADO: CONFIRMA <hash>` ou `VEREDITO-ACHADO: REFUTA <hash>`.
- Achado mal formado cai sozinho, sem derrubar os outros.
- Só crates com testes entram na caçada.
- A mesma assinatura de erro duas vezes para a caçada. Dígitos viram `#`.
- O que o caçador afirma é conferido no disco e com `cargo check` antes de gastar o juiz.
- Arquivo existe, linha contém o trecho, nada sai da raiz nem por link simbólico.
- `cargo check` uma vez por crate.
- O backlog é por dor. Achados confirmados entram sozinhos.
- No máximo 3 PRs da trilha abertos, só 1 deles com função grande, US$ 2 por dia.
- Nunca cofre, permissões, aprovações ou tetos de gasto.
- Função grande começa como uma ideia de 3 linhas que a pessoa aprova antes de construir.
- PR que mexe em tela precisa das 8 capturas.
- Sai de rascunho só com 3 revisões limpas de pelo menos 2 famílias de modelo, todas no commit atual.
- O laço de experimentos roda local, sem passar pelo gateway.
- O alvo declara os arquivos que o laço pode mexer. O programa que mede é selado.
- A nota não é a única conta: cada linha que a tentativa soma custa um pouco de ganho.
- Ganho só conta com prova (98.1): em cada rodada o original roda duas vezes e a mudança uma, em ordem sorteada, e a mudança tem de vencer as duas. São 7 rodadas, com uma extensão até 21.
- O original fica numa cópia à parte, compilada na própria pasta. A cópia some no fim da noite.
- Nota que não depende da sorte, como contagem de bytes, usa `medicao = "exata"`: uma medida só, sem cópia.
- Comando que estoura o tempo morre com todos os processos que abriu (98.3).
- Tentativa que apaga código e deixa a nota igual fica, marcada como "simplificada".
- Tentativa que melhora pouco e soma muitas linhas sai, marcada como "não compensa".
- Nota pior sempre sai, mesmo apagando código.
- O laço percebe quando empaca: `empacou_apos` tentativas seguidas sem ganho (padrão 3) ou duas ideias repetidas.
- Ideia repetida é recusada sem medir.
- Ao empacar, o zylos pede ao mesmo bot uma direção nova, oferecendo também as perguntas em aberto da pauta do pesquisador.
- Cabem até `max_trocas` trocas (padrão 2; 0 desliga).
- Com `paciencia = N` no alvo, o laço para depois de N tentativas seguidas sem ganho.
- Cada tentativa guarda o problema que ataca, o porquê, a nota prevista e a medida, com o nome de quem propôs.
- O laço lê a memória antes da primeira ação e a mostra ao propositor.
- O relatório da manhã lista primeiro o que foi palpite (tentativa sem porquê ou sem previsão).
- Construir só depois de N pedidos: 3 pedidos viram melhoria em `EsperaIdeia`.
- O PC fica acordado enquanto uma execução longa roda. O daemon pede ao Windows para não dormir.
- No Windows o pedido é um `PowerCreateRequest` + `PowerSetRequest(SystemRequired)`, preso a um identificador do processo.
- A tela pode apagar; só o sono do sistema é barrado.
- Nos outros sistemas não há pedido; `segurar` devolve `Ok(None)`.
- O ensaio sem rede roda antes do passo pago do noturno.
- O portão tipado devolve falhas com nome: `CustoAlto`, `TrabalhoRepetido`, `SemProgresso`, `FerramentasFalhando`, `ExecucaoComErro`.
- O portão anti-sorte separa ganho real de sorte de quem tenta muitas variantes.
- A fatia selada só se abre uma vez, com registro de quem abriu.
- O ganho exigido cresce com o número de variantes já tentadas.
- Os vizinhos do ajuste também têm de melhorar.
- O ganho se confirma num segundo conjunto.
- Bootstrap pareado de 1.000 reamostras com semente decide o percentil 10.
- O ganho sobrevive ao custo extra de tokens multiplicado por 1,5.
- Melhora grande demais não é aceita: vai para auditoria.
- O teto diário é US$ 0,30, por reserva; ao bater o teto a evolução para e avisa.
- O curador só mexe nas skills que a evolução escreveu. Skills da pessoa e de fora nunca são tocadas.
- Skill madura (14 dias de vida) sem uso há 14 dias fica "parada".
- Sem uso e sem vista há 30 dias é arquivada: vai para `arquivo/skills/<nome>`, num commit. Nada é apagado.
- O curador roda quando o zylos está ocioso há 2 horas e no máximo uma vez a cada 7 dias.

### 4.2. Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- O limite de 600 s vale para o noturno com cada modelo real.
- O cérebro falso simula o comportamento, mas não substitui a integração real com o provedor pago.
- O ensaio se recusa a rodar se encontrar alguma chave de API real no ambiente.
- O laço de experimentos não começa do zero: trocar de modelo ou de teste não apaga a memória.
- O portão anti-sorte usa `ZYLOS_ANTI_SORTE`.
- O curador usa `USOS_PARA_SAIR_DA_QUARENTENA: u64 = 3`.
- O laço de melhoria usa `HOJE: (i32, u32, u32) = (2026, 12, 4)`.
- O caçador usa `PREFIXO: &str = "VEREDITO-ACHADO"`.
- O backlog usa `TETO_DIA_USD: f64 = 2.0`, `MAX_PRS_ABERTOS: usize = 3`, `MAX_GRANDES: usize = 1`, `REVISOES_LIMPAS: usize = 3`, `FAMILIAS_MINIMAS: usize = 2`, `PREFIXO: &str = "trilha D: "`.
- O experimento usa `TETO_ARQUIVOS: u64 = 60 * 1024`, `TETO_DESCRICAO: usize = 72`, `IDEIA_REPETIDA: &str = "ideia repetida"`.
- O faltou usa `N_PEDIDOS: usize = 3`.
- O acordado usa `LONGA: Duration = Duration::from_secs(120)` e `INTERVALO: Duration = Duration::from_secs(30)`.
- A memória usa `ARQUIVO: &str = "memoria.jsonl"` e `MAX_NA_PERGUNTA: usize = 20`.
- O ensaio usa `VALORES_FALSOS: &[&str] = &["falsa", "x", "teste"]`.
- O experimento usa `MEDIR_SH: &str = "#!/bin/sh\nv=$(cat valor.txt)\nif [ \"$v\" = \"dormir\" ]`.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 31.9 | Avaliação do coordenador no noturno: pergunta rápida sem conversa, pedido grande abre conversa, estado final certo, resumo de quem estava fora; roda no CI com modelo falso e no noturno com cada modelo real (limite 600 s) | `examples/14_coordenador_de_projeto.rs`: pergunta rápida sem conversa, pedido grande abre conversa, estado final certo, resumo de quem estava fora; roda no CI com modelo falso e no noturno com cada modelo real (limite 600 s) |
| 34.18 | (P0) Laço de melhoria do próprio harness com portão: um módulo por vez, teto de tokens, zero regressão (F33 trilha A) | `ReplayHermetico` como avaliador do portão |
| D.3 | Caçador noturno de falhas com juiz de outra família (O1) | `zylos_evolucao::cacador`: aponta falhas com teste; juiz de outra família, veredito `VEREDITO-ACHADO` preso ao hash; achado confirmado vira proposta |
| D.4 | Para quando a mesma assinatura de erro se repete duas vezes (O3) | `cacador`: dígitos viram `#`; repetição vai para `nao_rodou` |
| D.5 | O relatório diz o que não rodou (O4) | `estado/cacador/<dia>.json`; noite sem caçada aparece como `FALHA:` no resumo e vai para o Telegram |
| D.6 | Afirmações conferidas no disco e com `cargo check` antes do juiz (O7) | `cacador`: arquivo existe, linha contém o trecho, nada sai da raiz nem por link simbólico; `cargo check` uma vez por crate |
| D.7 | Backlog de melhorias e no máximo um PR rascunho por vez | `zylos_evolucao::melhorias`: backlog por dor; achados confirmados entram sozinhos (`alimentar_do_cacador`); o gateway abre um PR rascunho com o teste do achado |
| F39.8 | Portão tipado do noturno (`FalhaGate`) | `cargo test -p zylos-avaliacao` (5 casos semeados + texto); falta a 1ª noite real no PC |
| F39.84 | Menos noites pagas perdidas: erros de coordenação são pegos num ensaio sem internet, antes da rodada de verdade | Em `examples/tests/ensaio.rs`: 6 testes sem rede (falha do provedor, checkpoint e retomada, edição de plano, espera, trabalho pousado) e passo "Ensaio sem rede (F39.84)" no `noturno.yml` antes do passo pago |
| 43.14 | Laço noturno de experimentos sobre código com nota medida (generaliza o laço da… | `zylos-cli evolucao experimento` (`zylos-evolucao`, `tests/experimento.rs`); ver log 2026-12-15 (PR #302) |
| 43.15 | Arquivos que o laço pode mexer declarados (reaproveita 36.7) e comando de mediç… | medição selada em `zylos-evolucao` (`tests/experimento.rs`: recusa selado e fora da lista); ver log 2026-12-15 (PR #302) |
| 43.16 | Regra de simplicidade no portão: ganho pesado contra linhas adicionadas; mesma… | Em `crates/zylos-evolucao/src/experimento/laco.rs` (`decidir`, `custo_por_linha_pct`): testes `decidir_pesa_linhas` e `linhas_a_mais_conta_por_bloco` |
| 43.17 | Laço de fora que percebe quando o de dentro empacou (ideias repetidas, rodadas… | Em `crates/zylos-evolucao/src/experimento/laco.rs` (`empacou`, `Estrategista`, `max_trocas`, `paciencia`): teste `ideia_repetida_troca_estrategia_antes_da_paciencia` |
| 98.1 | Só fica o ganho provado em rodadas sorteadas contra o original | `crates/zylos-medicao/src/prova.rs`, `crates/zylos-evolucao/src/experimento/comparar.rs` |
| 98.2 | O resultado tem de continuar igual: linhas da saída, arquivos e bancos SQLite | `crates/zylos-medicao/src/resultado.rs`, `crates/zylos-evolucao/src/experimento/resultado.rs` |
| 98.3 | No estouro de tempo morrem todos os processos do comando; pico de memória medido | `crates/zylos-processos/src/arvore.rs`, `crates/zylos-evolucao/src/experimento/medir.rs` |
| 98.4 | O vencedor da noite é medido de novo antes de virar PR | `crates/zylos-evolucao/src/experimento/banca.rs` |
| 98.5 | Menor ganho que dá para provar, medido antes de gastar com modelo | `crates/zylos-evolucao/src/experimento/banca.rs` |
| 63.24 | Construir só depois de N pedidos | `zylos-evolucao::faltou` (3 pedidos viram melhoria em `EsperaIdeia`); `POST /api/v1/evolucao/faltou` |
| 65.3 | PC acordado enquanto o laço noturno roda. O daemon pede ao Windows para não dorm… | Em `crates/zylos-sandbox/src/acordado.rs`: `PowerCreateRequest` com SystemRequired enquanto uma execução passa de 2 min |
| 65.9 | Memória das tentativas do laço noturno. Cada tentativa guarda o problema que ata… | Em `experimento::memoria` (`memoria.jsonl`): lida antes da primeira ação, `manha.md` lista os palpites primeiro; teste `tests/experimento.rs` |

Nota: itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](rb-zylos-avaliacao-juizes.md)
- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
