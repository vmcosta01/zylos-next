# Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-juridico`, `crates/zylos-juridico-ferramentas`, `crates/zylos-egress`, `crates/zylos-agente`, `apps/zylos-cli`

## 1. O que é
Este runbook reúne as ferramentas de prazos de processos do zylos. Elas consultam o DJEN, acompanham um processo pelo DataJud, leem os autos, guardam o caso e calculam prazos de prescrição e de decadência.
Os prazos e as datas são sempre estimativas. O calendário forense não conhece suspensão do tribunal que não foi informada. O prazo escrito no teor da intimação vale mais que a regra geral.

## 2. Nível Júnior: passo a passo
### 2.1. Consultar o DJEN pela OAB
1. Abra o terminal e rode `zylos-cli djen`.
2. Se o comando pedir a OAB ou a UF, informe os dados pedidos.
3. Leia o relatório que aparece. Ele mostra as comunicações novas.
4. Se aparecer erro de consulta, não conclua que não há novidades. O erro não significa "sem novas".
5. Se uma conta trouxer "Começo desta conta", vale esse começo, e não o "Início do prazo" de cima. É o caso do réu preso, cujo prazo corre dentro do recesso.
6. Guarde o relatório. Ele fica na pasta de estado do DJEN.

### 2.2. Consultar o DJEN pelo nome de uma parte
1. Rode `zylos-cli djen-parte --finalidade <FINALIDADE> <NOME>`.
2. Informe a finalidade da busca quando o comando pedir.
3. Leia o resultado. Só conta se o alvo é destinatário da comunicação.
4. Se não aparecer nada, não conclua que não há nada. Confira se a busca foi feita com o nome certo.

### 2.3. Acompanhar um processo pelo DataJud
1. Rode `zylos-cli processo <NUMERO>`.
2. Se o comando pedir a chave, informe a chave do DataJud.
3. Leia as movimentações novas e os alertas.
4. Se o processo tiver sigilo, o relatório fica na máquina. Não envie o relatório para fora.
5. Se aparecer erro de consulta, não conclua que não há novidades.
6. Se aparecer "consulta-incompleta", rode de novo mais tarde. O DataJud respondeu pela metade, e o que faltou pode ser justamente o processo ou a movimentação nova.

### 2.4. Ler os autos de um PDF
1. Rode `zylos-cli autos <ARQUIVO>`.
2. Leia a separação em peças e as remissões que o comando mostra.
3. Se o comando pedir para achar um trecho, use `--achar <ACHAR>`.
4. Se o comando pedir para conferir os hashes, use `--hashes`.
5. Se o comando pedir para mostrar o índice, use `--indice`.

### 2.5. Ver as frentes de um caso
1. Rode `zylos-cli caso frentes`.
2. Leia a lista: cada processo com parte, fase, último evento e prazo.
3. O vencido aparece no topo. Comece por ele.
4. Se aparecer aviso de regime fora do CPC, confira o regime antes de usar o prazo.

### 2.6. Calcular prescrição e decadência
1. Prepare um arquivo de fatos com os dados do caso.
2. Rode `zylos-cli prescricao <FATOS>`.
3. Leia o resultado. Ele pode ser um prazo calculado, "falta prova" ou "depende do juiz".
4. Se faltar prova, junte o que falta e rode de novo.
5. Se depender do juiz, leia os cenários que o comando mostra.

### 2.7. Apagar dados vencidos do caso
1. Rode `zylos-cli caso guarda --pasta <PASTA>`.
2. Leia o que venceu e o que será apagado.
3. Confirme só quando tiver certeza. O comando pede `--sim` para apagar.
4. Se não tiver certeza, pare e peça ajuda.

### 2.8. Usar o painel do dia
1. No cockpit, abra a área Trabalho e clique em "Painel do dia".
2. Na primeira vez, preencha o número da OAB e a UF em "OAB consultada no Diário" e clique em "Guardar". A primeira consulta traz também o prazo que venceu há até 30 dias, para você ver se o ato foi cumprido; o que venceu antes disso não aparece.
3. Clique em "Atualizar agora". A consulta roda sozinha e a tela se atualiza.
4. Leia de cima para baixo: prazos conferidos, prazos sugeridos, os que já chegaram vencidos há mais de 7 dias, o que chegou e os processos parados. Cada linha diz por que está naquela posição.
5. Prazo com o selo "Sugestão, confira" ainda não vale. Leia o ato, acerte a data em "Vence em" se for preciso e clique em "Conferi, gravar este prazo". Só então ele passa para os conferidos.
6. Olhe "Fontes consultadas". Se uma fonte aparece como "não consultada", a lista pode estar incompleta. "Nada a fazer" só aparece quando todas responderam no dia.
7. Para guardar a prova da publicação, clique em "Guardar a certidão". O PDF guardado nunca é trocado. O tribunal gera o PDF na hora do pedido: o SHA-256 prova que o arquivo guardado não mudou, não que outro PDF do mesmo ato sai igual.
8. Leia "achada por" em cada publicação. O zylos consulta o Diário pela OAB e também pelo número de cada processo que aparece no painel. Assim ele acha a publicação que saiu sem a sua OAB.
9. Se aparecer "Processos não consultados pelo número", o zylos não sabe se há novidade neles. Leia o motivo e clique em "Atualizar agora" mais tarde.
10. Se aparecer que o mesmo texto saiu em outro dia, leia as duas datas. O prazo pode ter sido reaberto, mas o zylos não decide isso. Na dúvida, cumpra a data mais cedo. Conferir ou concluir uma publicação não mexe na outra.
11. Se aparecer "Data mais segura", há um ponto facultativo no caminho. A data principal pula esse dia; a mais segura conta o dia como útil. Na dúvida, cumpra a mais segura.
12. Se aparecer aviso da lista de feriados municipais do TJES, confira na página do tribunal. Essa lista mistura feriado, bloqueio de pauta e férias, por isso não entra na conta.
13. Citação, audiência, decisão, sentença, acórdão, trânsito em julgado e baixa de até 15 dias têm "Escrever rascunho para o cliente". Escolha o bot, porque o modelo dele é que escreve, e clique.
14. Abra "Rascunho de aviso ao cliente", leia com o ato do lado, troque `[nome do cliente]` pelo nome e clique em "Copiar". O zylos não envia nada. O que você mudar na caixa não fica guardado.

## 3. Nível Pleno: comandos, variáveis e falhas
### 3.1. Comandos
| Comando | Para que serve |
|---|---|
| `zylos-cli djen` | Consulta o DJEN pela OAB e avisa as comunicações novas |
| `zylos-cli djen --certidoes` | O mesmo, e guarda a certidão em PDF de cada comunicação nova |
| `zylos-cli djen-parte --finalidade <FINALIDADE> <NOME>` | Busca no DJEN por nome de parte ou empresa |
| `zylos-cli processo <NUMERO>` | Acompanha um processo pelo DataJud |
| `zylos-cli autos <ARQUIVO>` | Separa o PDF em peças e lê os sinais de revisão |
| `zylos-cli caso frentes` | Mostra as frentes do caso |
| `zylos-cli caso guarda --pasta <PASTA>` | Prazo de guarda: mostra o que venceu e apaga |
| `zylos-cli prescricao <FATOS>` | Calcula prescrição e decadência do Código Civil |
| `zylos-cli jurisprudencia` | Busca decisões do TJES com o inteiro teor |

### 3.2. Variáveis
| Variável | Para que serve |
|---|---|
| `ZYLOS_DJEN_ESTADO` | Pasta de estado do DJEN |
| `ZYLOS_DJEN_FERIADOS` | Feriados usados na contagem do DJEN |
| `ZYLOS_DJEN_OAB` | Número da OAB para a consulta do DJEN |
| `ZYLOS_DJEN_SUFIXOS` | Finais da OAB a procurar no DJEN além de A, B, E, N, O e S, separados por vírgula; cada letra é procurada como "123456-A", "123456A" e "123456/A" |
| `ZYLOS_DJEN_UF` | UF usada na consulta do DJEN |
| `ZYLOS_DJEN_AMOSTRA` | Amostra usada na lógica do DJEN |
| `ZYLOS_DATAJUD_CHAVE` | Chave de acesso à API pública do DataJud |
| `ZYLOS_PROCESSOS_ESTADO` | Pasta de estado dos processos |
| `ZYLOS_SIGILO` | Define o modo do sigilo: `avisar` ou `bloquear` |
| `ZYLOS_SIGILO_NOMES` | Nomes a mascarar, separados por `;` |
| `ZYLOS_MASCARAR_PROVEDOR` | Liga a máscara antes do provedor |
| `ZYLOS_CORPUS_LEIS` | Acervo de leis usado nas conferências |

### 3.3. Rotas e arquivos
| Rota ou arquivo | Para que serve |
|---|---|
| `https://comunicaapi.pje.jus.br/api/v1/comunicacao` | API pública do DJEN |
| `https://api-publica.datajud.cnj.jus.br` | Base da API pública do DataJud |
| `https://datajud-wiki.cnj.jus.br/api-publica/acesso` | Onde achar a chave do DataJud |
| `~/.zylos/djen` | Pasta de estado padrão do DJEN |
| `~/.zylos/processos` | Pasta de estado padrão dos processos |
| `lidas.json` | Chaves já avisadas no DJEN |
| `ultima-ok.json` | Data da última consulta do DJEN que deu certo |
| `relatorio-djen-AAAA-MM-DD.md` | Relatório acumulativo do DJEN |
| `<número>.vistas.json` | Movimentações já vistas de um processo |
| `<número>.md` | Relatório acumulativo de um processo |
| `buscas-por-nome.jsonl` | Registro de cada consulta por nome no DJEN |
| `guarda.json` | Arquivo de prazo de guarda |
| `GET /api/v1/painel-dia` | O painel do dia, só para dono e admin |
| `POST /api/v1/painel-dia/atualizar` | Consulta o DJEN e relê o PJe já lido, em segundo plano |
| `POST /api/v1/painel-dia/itens/<id>/aviso` | Escreve o rascunho de aviso ao cliente com o modelo do bot dado em `{ "bot" }`; se já existe, devolve o mesmo |
| `~/.zylos/painel-dia/<cliente>` | Itens, processos, fontes, certidões, rascunhos de aviso (`avisos.json`) e o registro de quem conferiu (`acoes.log.jsonl`) |

### 3.4. Falhas e consertos
| Sintoma | Causa provável | Conserto |
|---|---|---|
| Erro de consulta no DJEN | A consulta não terminou | Não conclua "sem novas". Rode de novo. |
| Nada aparece no DJEN | A janela de busca ainda não cresceu | Rode de novo depois de alguns dias. |
| `consulta-incompleta` no processo | Parte dos servidores do DataJud falhou (`_shards.failed`) ou o tempo acabou (`timed_out`), mesmo com HTTP 200 | Rode de novo mais tarde. Nada foi marcado como visto. |
| Relatório do processo não aparece | A movimentação ainda não foi vista | Rode `zylos-cli processo <NUMERO>` de novo. |
| Processo com sigilo aparece fora da máquina | O relatório saiu sem checar o sigilo | Mantenha o relatório na máquina. |
| Prazo diferente do esperado | O juiz escreveu outro prazo no teor | Confira o prazo escrito no teor primeiro. |
| `zylos-cli prescricao` diz "falta prova" | Faltam dados no arquivo de fatos | Complete o arquivo e rode de novo. |
| `zylos-cli prescricao` diz "depende do juiz" | Há cenários diferentes | Leia os cenários e escolha com o advogado. |
| `zylos-cli autos` não separa as peças | O PDF não tem o padrão esperado | Confira se o PDF é do PJe ou do eproc. |
| "o dia ... tem mais publicações do que a API entrega" | Um único dia passou do teto da API; período maior já é dividido sozinho | Consulte por processo ou no site do DJEN. Nada foi dado como lido. |
| Certidão: "não confere com o registro" | O PDF guardado foi alterado depois | Não use o arquivo. Tire o PDF da pasta de certidões e guarde de novo. |
| Painel: "não consultada" | A fonte falhou, demorou ou ainda não foi consultada hoje | Clique em "Atualizar agora". A tela mostra a hora da última consulta boa. |
| Aviso: "o rascunho foi recusado duas vezes" | O modelo escreveu número, data, valor ou promessa que não está nos dados do processo | Leia o motivo. Tente com o bot de outro modelo ou escreva à mão. |
| Aviso: o botão não aparece | Andamento de rotina, cancelado ou com mais de 15 dias | É de propósito. Escreva à mão, se for o caso. |
| Aviso de sigilo antes de sair | O texto tem número CNJ ou menção a segredo | Confira o texto antes de enviar. |

## 4. Nível Sênior: decisões, limites e riscos
O calendário forense conta só dias úteis. Ele exclui o dia do começo e inclui o do vencimento. O vencimento que cai em dia sem expediente passa para o próximo dia útil.
O calendário não decide prazos em dobro nem regras próprias de juizados. Ele nunca devolve um prazo fatal confirmado.
O prazo escrito no teor da intimação vale mais que a regra geral. Quando os dois diferem, saem as duas contas, a mais cedo primeiro.
O erro de consulta nunca é "sem novas". "Não verifiquei" e "verifiquei e deu zero" são estados diferentes.
A comunicação só vira lida depois que o relatório foi gravado. Se algo cair no meio, ela reaparece na próxima vez.
O teor é texto de terceiros. Ele entra no relatório cercado, como citação, nunca como instrução.
O sigilo dispara por número CNJ ou por menção a segredo de justiça. O aviso não traz o trecho que casou.
Com `ZYLOS_SIGILO=bloquear`, a saída para antes de qualquer envio. Sem isso, o padrão é avisar e seguir.
A anonimização troca número, nomes das partes e OAB do advogado por marcas antes do provedor. A barreira final recusa o envio se algum valor original reaparecer.
A prova da leitura exige duas leituras iguais depois de normalizadas. Igualdade, não semelhança.
A contradição no caso é mecânica: mesma chave, sobre a mesma coisa, valores diferentes. Na dúvida, o aviso aparece.
O número CNJ tem dígito verificador módulo 97. O tribunal vem do segmento e do código do tribunal.
O DataJud marca processo com sigilo quando `nivelSigilo` é maior que zero. O relatório fica na máquina.
O aviso ao cliente não existe para processo sigiloso: nível de sigilo no PJe, as palavras "segredo de justiça" ou "sigilo", e classe ou vara de família. Liberar a leitura do processo para o bot não libera o aviso.
O modelo recebe os dados do ato sem nome, OAB e número de processo. O que volta é comparado com esses dados: todo número, data, hora e valor tem de estar lá, e promessa de resultado reprova. A conferência não entende o sentido: um rascunho pode trocar quem ganhou sem errar número. Por isso a leitura da pessoa é obrigatória.
O mesmo ato no Diário e no PJe, ou republicado, mostra o mesmo rascunho. O PJe não traz o texto, então duas decisões do mesmo processo em menos de 5 dias podem ser tomadas pela mesma: a tela diz de que dia é o andamento contado. Se não for o certo, escreva à mão.
A prescrição é conta do programa, nunca de um modelo. Ela é estimativa para o advogado conferir.
A guarda apaga só com `--sim` e deixa um registro mínimo que prova a exclusão.

## 5. Itens cobertos
| Item | O que entrega | Onde está no código |
|---|---|---|
| 64.2 | Monitor do DJEN (`zylos-cli djen`): consulta pela OAB, dedup, relatório acumulativo; erro de consulta nunca vira "sem novas" | `zylos_juridico::djen` |
| 64.3 | Sinal de sigilo processual antes de a tarefa sair da máquina: número CNJ em todas as formas e menção a segredo de justiça; o aviso não traz o trecho | `zylos_egress::sigilo` |
| 64.4 | Estrutura dos autos e prova da leitura (`zylos-cli autos`): peças e remissões, duas leituras iguais, cruzamento com o texto do PDF | `zylos_juridico::autos` e `prova` |
| 64.5 | O caso como grafo (`zylos-cli caso`): SQLite por caso, declarações com trecho citado, contradições | `zylos_juridico::caso` |
| 66.1 | Calendário forense: dias úteis do CPC com feriados fixos e móveis, recesso e feriados locais | `crates/zylos-juridico/src/calendario.rs` |
| 66.2 | Número CNJ completo: dígito verificador (módulo 97) e tribunal pelo J.TR | `crates/zylos-juridico/src/cnj.rs` |
| 66.3 | `zylos-cli processo <CNJ>` pelo DataJud: capa e movimentações pela API pública do CNJ | `crates/zylos-juridico-ferramentas/src/processo.rs` e `crates/zylos-juridico/src/datajud.rs` |
| 66.4 | DJEN por nome de parte ou empresa: pela API oficial (`nomeParte`, sem captcha) | `crates/zylos-juridico/src/djen_parte.rs` e `apps/zylos-cli/src/djen_parte.rs` |
| 66.7 | Vigência no tempo: quarto veredito ⏳ quando a redação citada, ou a própria norma, não valia na data dos fatos (`zylos-cli ato fatos <ANO>`, `ano_fatos` no grafo do `exner`, `--ano-fatos` no `citacoes`) | `crates/zylos-juridico/src/vigencia.rs` |
| 66.11 | Anonimizar na origem em processo sigiloso: a máscara da 35.7 passa a cobrir número, nomes e OAB | `crates/zylos-egress/src/anonimizar.rs` e `crates/zylos-agente/src/mascara_provedor.rs` |
| 66.12 | Hash de prova e fonte que mudou: SHA-256 dos autos e de cada peça no `zylos-cli autos` | `crates/zylos-juridico/src/hashes.rs` |
| 66.13 | Índice dos autos com página e linha para o agente navegar | `crates/zylos-juridico/src/indice_autos.rs` |
| 66.14 | Prazo de guarda dos dados de caso e rascunhos, com "apagar agora" | `crates/zylos-juridico/src/guarda.rs` |
| 78.1 | Jurisprudência do TJES com texto integral: busca por palavra ou número CNJ nas cinco bases do TJES | `crates/zylos-juridico/src/tjes.rs` e `crates/zylos-juridico-ferramentas/src/jurisprudencia.rs` |
| 78.2 | Pesquisa grande em tribunal sem perder resultado: quando o portal corta a lista, divide por data | `crates/zylos-juridico/src/divisao.rs` |
| 78.3 | Calculadora de prescrição e decadência: prazos do Código Civil e da Lei 15.040/2024 | `crates/zylos-juridico/src/prescricao.rs` e `prescricao_regras.rs` |
| 82.1 | Ler o prazo que está na intimação: o prazo escrito pelo juiz vale mais que a regra geral | `crates/zylos-juridico/src/prazo_escrito.rs`, `prazo_teor.rs`, `djen.rs` e `calendario.rs` |
| 82.10 | Caso com vários processos: recursos, incidentes, execuções e apensos em frentes | `frentes.rs` e `zylos-cli caso frentes` |
| 85.4 | Certidão do DJEN em PDF com SHA-256, nunca trocada; período acima do teto dividido em partes | `consulta_djen.rs` e `certidao_djen.rs` em `zylos-juridico-ferramentas` |
| 85.5 | Tipo e prazo sugerido de cada movimentação, com artigo, calendário e aviso de conferir | `zylos_juridico::movimentacoes` |
| 85.6 | Painel do dia: conferidos, sugeridos, chegou e parados, com o motivo de cada posição | `zylos_juridico::painel_dia`, `dia/` em `zylos-juridico-ferramentas` e `painel_dia_api.rs` no gateway |
| 91.1 | Resposta incompleta do DataJud vira "consulta-incompleta", nunca "não encontrado" nem "sem novidades" | `crates/zylos-juridico/src/datajud.rs` e `crates/zylos-juridico-ferramentas/src/processo.rs` |
| 91.3 | Diário consultado também pelo número de cada processo do painel, com pausa e espera no HTTP 429 | `dia/processos.rs` e `consulta_djen.rs` em `zylos-juridico-ferramentas` |
| 91.4 | Aviso de republicação: o mesmo texto em outro dia, com as duas contas | `dia/republicacao.rs` em `zylos-juridico-ferramentas` |
| 91.5 | Data mais segura no ponto facultativo e aviso dos feriados municipais do TJES | `prazo_teor.rs` e `feriados_municipais.rs` em `zylos-juridico`, `calendario_tjes.rs` em `zylos-juridico-ferramentas` |
| 91.7 | Rascunho de aviso ao cliente em linguagem simples, conferido com os dados do ato e sem envio | `aviso_cliente.rs` em `zylos-juridico`, `dia/aviso.rs` em `zylos-juridico-ferramentas` e `painel_dia_api.rs` no gateway |

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [POP — conferir prazo processual (Procedimento Operacional Padrão)](../playbooks/pop-prazo-conferir.md)
- [RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)](rb-zylos-juridico.md)
- [RB-zylos-pje: ler processos do PJe pelo serviço oficial (85.1 e 85.2)](rb-zylos-pje.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
