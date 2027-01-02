# RB-zylos-juridico: rotinas jurídicas (F64, F66, F82 e F86)

**Versão:** 1.1
**Data:** 2026-12-23
**Fase:** F64 (porte das rotinas jurídicas do CÓRTEX), F66 (melhorias), F82 (prazos e peças certos), F83 (contratos em Word) e F86 (protocolo assistido no PJe)
**Componentes:** `crates/zylos-juridico`, `crates/zylos-juridico-ferramentas`, `crates/zylos-word`, `crates/zylos-minutas`, `crates/zylos-pje-simulado` (só testes), `apps/zylos-cli` (`citacoes.rs` e os subcomandos jurídicos), `apps/zylos-gateway` (`intencao.rs`)
**Status:** [TRACKRECORD](../docs/TRACKRECORD.md)

---

## 1. O que é

- **Pedido sem a barra (F64.0).** O gateway reconhece o comando que a pessoa pediu sem digitar `/`
  ("revisa o código do PR 12" vira `/revisao ...`). É conservador: exige que a mensagem cite o nome
  do comando, ignora texto longo e, em empate, não escolhe e deixa uma nota para o agente
  perguntar. `ZYLOS_INTENCAO=0` desliga.
- **Conferência de citações (F64.1).** `zylos citacoes <arquivo|->` confere artigo e súmula contra
  o acervo de normas local, sem rede e sem modelo. Sai com 1 quando alguma citação aponta artigo
  que não existe (🔴), para servir de portão antes de mandar uma peça.
- **Contratos em Word (F83).** `zylos contrato` e as ferramentas `contrato.*` dos bots leem,
  comparam, marcam e montam contratos em .docx. As marcas saem no nome de `--autor` ou
  `ZYLOS_AUTOR_MARCAS`. Sem `ZYLOS_CORPUS_LEIS`, o relatório avisa que nenhuma base foi conferida.

## 2. O acervo de normas

- Pasta só de leitura, passada por `--acervo` ou `ZYLOS_CORPUS_LEIS`:
  `jsonl/<categoria>/<norma>.jsonl` (ou o `.jsonl` solto em `jsonl/`), uma linha por dispositivo
  com `{"artigo": "...", "texto": "..."}`. O id da norma é o nome do arquivo.
- Opcional: `corpus-baseline.json` com `{"normas": {"<id>": <verbetes>}}`, a contagem de quando a
  coleção estava completa.
- O zylos nunca grava nem apaga nada no acervo.

## 3. Quando o veredito parece errado

1. **Tudo saiu ⚠️, nada 🔴.** O acervo está abaixo do piso (ausente, vazio ou pasta errada). Confira
   `--acervo` / `ZYLOS_CORPUS_LEIS` e se a pasta tem `jsonl/`.
2. **Uma norma inteira saiu ⚠️.** Ela está abaixo da linha de base do `corpus-baseline.json`, é
   edição datada (constituição estadual, lei orgânica) ou o artigo cai na faixa da norma que ela
   substituiu. É de propósito: 🔴 só vale com a norma completa. Atualize o acervo, não o código.
3. **Súmula sempre ⚠️.** As compilações de súmulas são parciais; a ausência não prova nada.
4. **Apelido de norma não reconhecido.** Vira ⚠️, nunca 🔴. Inclua o apelido na tabela de
   `crates/zylos-juridico/src/normas.rs` e um teste.

## 4. Pedido sem a barra que não foi reconhecido (ou foi demais)

1. Mensagem longa ou que não cita o nome do comando não é reconhecida: é o comportamento esperado.
2. Se uma conversa comum virou comando, desligue com `ZYLOS_INTENCAO=0` e abra item no
   TRACKRECORD com a frase (anonimizada). O conserto é subir o mínimo de pontos ou o exemplo do
   comando, sempre com teste que reproduza.

## 5. As ferramentas dos bots (F82.7)

O crate `zylos-juridico-ferramentas` dá aos bots as ferramentas abaixo, registradas pelo gateway:

- **Sem rede:** `juridico.lei`, `juridico.citacoes`, `juridico.prazo`, `juridico.prescricao`, `juridico.ficha`,
  `juridico.estrategia`, `juridico.autos`, `juridico.tabela_autos` (seção 7), `juridico.caso` e
  `juridico.protocolo` (seção 8).
- **Com consulta a tribunais:** `juridico.processo` (DataJud), `juridico.djen` e
  `juridico.jurisprudencia` (TJES).

Configuração: `ZYLOS_CORPUS_LEIS` (acervo), `ZYLOS_DATAJUD_CHAVE`, `ZYLOS_DJEN_OAB` e
`ZYLOS_DJEN_UF`. A chave do DataJud nunca é argumento da ferramenta.

**O texto da lei vem antes (F107.2).** Quando o pedido cita um artigo, o bot já recebe o texto dele
do acervo; `juridico.lei` traz os outros, e `juridico.ficha` traz os da peça. Sem o texto, o bot
recebe a ordem de não afirmar de memória e de avisar.

**A frase contra o artigo (F107.3).** `juridico.citacoes` manda cada frase, com o artigo que ela
cita, ao modelo de `[modelos] resumo` do bot, que precisa ser outro que não o que escreve. Só vale
o parecer com trecho literal da lei. 🟠 é frase a corrigir; "não comparada" não é aprovação. Na
linha de comando: `zylos citacoes peca.md --bot <conferente>`.

Quando algo parece errado:

1. **"A consulta falhou ou ficou incompleta."** Não quer dizer que não há intimação nem decisão.
   Repita; a jurisprudência por período continua de onde parou.
2. **"O processo tem nível de sigilo."** É de propósito: o relatório fica em
   `.zylos/juridico/processos`, no espaço de trabalho do bot, e não vai para o modelo.
3. **A mesma intimação aparece no bot e no comando.** O estado do bot é separado do de
   `zylos djen`, para a leitura do bot não marcar como lido o que a pessoa ainda não viu.

## 6. Pontos e processos de um caso (F82.9 e F82.10)

- `zylos caso frentes [arquivo.json]` grava e mostra os processos do caso; sai com 1 se houver algo
  a corrigir.
- `zylos caso pontos [arquivo.json]` grava os pontos analisados e mostra os que voltam para análise.
  Gravar um ponto de novo o tira dessa lista.
- `zylos caso impacto <documento>` mostra o pedido para o modelo; com `--resposta <arquivo>`, reabre
  só o que o documento muda. "Documento já analisado" quer dizer que o mesmo texto já passou por ali.

## 7. Honorários, horas e cobranças (85.9 e 91.6)

O livro fica em `honorarios.db`, na casa do zylos. Todo valor é guardado em centavos.

### Passo a passo

1. Crie o contrato: `zylos-cli honorarios contrato --titulo "Consultoria" --cliente "Cliente Exemplo" --fixo "R$ 1.500,00" --mensal --hora "R$ 300,00" --exito "20%"`. Use só as formas de cobrança que o contrato tem.
2. Anote as horas: `zylos-cli honorarios anotar 1 --tempo 1h30 --descricao "Reunião"`. O `1` é o número do contrato.
3. Veja o que falta cobrar: `zylos-cli honorarios previa 1 --de 2026-12-01 --ate 2026-12-31`.
4. Feche a fatura com `zylos-cli honorarios fechar`, os mesmos `--de` e `--ate`, e `--vencimento`. O comando mostra a conta e pede que você digite `FECHAR` e o valor.
5. Registre o que entrou: `zylos-cli honorarios pagar <FATURA> --valor "R$ 450,00"`.
6. Para a nota fiscal, `zylos-cli honorarios pedido-nota` grava o arquivo do pedido, sem emitir. A emissão continua no `zylos-cli nfse`, com a confirmação de sempre. Depois, guarde o número com `zylos-cli honorarios nota <FATURA> --anotar <NOTA>`.
7. Se a conta não bater, pare, rode `zylos-cli honorarios registro` e peça ajuda antes de fechar.

### Bloco, franquia, teto, custas e cronômetro (91.6)

1. As regras entram na criação do contrato e não mudam depois. Exemplo: `zylos-cli honorarios contrato --titulo "Assessoria" --cliente "Cliente Exemplo" --fixo "R$ 1.000,00" --mensal --hora "R$ 300,00" --bloco 30min --franquia 2h --teto-valor "R$ 800,00"`.
   - `--bloco`: cada lançamento sobe para o múltiplo seguinte; 2h50 em blocos de 30min viram 3h.
   - `--franquia`: horas já pagas pelo fixo. Só vale em contrato com fixo e valor de hora.
   - `--teto-horas` ou `--teto-valor`, um dos dois: o máximo de horas ou de dinheiro cobrado por hora.
   - `--regras-por mes` (o padrão) ou `--regras-por contrato`: onde a franquia e o teto contam.
2. A conta segue sempre a mesma ordem: bloco em cada lançamento, franquia sobre a soma, teto por último. A prévia mostra uma linha por etapa, com o valor que ficou depois dela.
3. Anote a custa que você pagou pelo cliente: `zylos-cli honorarios custa 1 --valor "R$ 50,00" --descricao "Diligência"`. Se já existe uma do mesmo dia e valor, o zylos pergunta; repita com `--repetida` se são duas de verdade. Veja com `custas` e tire uma errada com `apagar-custa`.
4. Conte o tempo com `zylos-cli honorarios cronometro iniciar 1 --descricao "Audiência"` e `cronometro parar`. Ele continua contando com o zylos fechado.
5. Cronômetro parado ainda não é hora. Confira e grave: `zylos-cli honorarios cronometro confirmar 1 --tempo 1h30`. Para jogar fora, `cronometro descartar`.

### Pelo bot

| Ferramenta | O que faz | Aprovação |
|---|---|---|
| `juridico.honorarios` | Mostra contratos, horas, custas, cronômetros, prévia, faturas e o registro | não pede |
| `juridico.horas` | Anota ou apaga horas e custas; inicia, para e descarta o cronômetro | conforme a regra do bot |
| `juridico.fatura` | Contrato, cronômetro que vira hora, fechamento, pagamento e cancelamento | sempre pede |

### Falhas e consertos

| Sintoma | Causa | Conserto |
|---|---|---|
| "nada a cobrar no período" | Tudo do período já está em outra fatura, ou nada foi anotado | Confira com `zylos-cli honorarios horas <CONTRATO>` e `zylos-cli honorarios faturas` |
| O fechamento é recusado depois da prévia | Alguém anotou ou apagou algo entre a prévia e o fechamento | Rode a prévia de novo e confira a conta nova |
| O arquivo do pedido de nota não é gravado | Já existe um arquivo com esse nome | Escolha outro nome em `--saida`; o comando nunca escreve por cima |
| "já existe a custa ... neste dia" | Há outra do mesmo dia e valor | Veja `zylos-cli honorarios custas <CONTRATO>`; se são duas de verdade, repita com `--repetida` |
| "confira o tempo à mão" no cronômetro | Passou de 24 horas, ou o relógio do computador voltou | Diga o tempo certo em `--tempo` |
| "a fatura só tem custas a reembolsar" no pedido de nota | Custa é reembolso, não serviço | Não há nota a emitir por ela aqui; confira com o contador |
| "o banco de honorários está na versão 2" | Um zylos antigo abriu o livro já atualizado | Atualize o zylos |

### Limites

- Contrato criado antes da 91.6 não tem regra nenhuma e continua dando o mesmo valor.
- Custa e êxito ficam fora do teto. A custa entra no total da fatura, mas não no valor do pedido de nota.
- Só um cronômetro fica aberto por vez.
- A mesma hora nunca entra em duas faturas. Cancelar a fatura, com motivo, devolve as horas para cobrar; se ela já tem pagamento, estorne antes.
- Fatura fechada não muda: a correção é cancelar e fechar outra, e as duas ficam no registro.
- As respostas das ferramentas do bot não mostram o nome do cliente nem o número do processo; eles só aparecem no comando desta máquina.
- O zylos não envia a cobrança ao cliente nem confere o banco: o pagamento é anotado por você.

## Complemento de 2026-12-25: jurídico geral — citações, peça, ato, audiência e banca

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real. Os itens ✅ já têm aceite.

### Como usar (passo a passo simples)

1. Confira as citações de uma peça antes de mandar:
   `zylos-cli citacoes --acervo <ACERVO> <ARQUIVO>`
O comando sai com 1 quando alguma citação aponta artigo que não existe (🔴).
Sem acervo, use `ZYLOS_CORPUS_LEIS` para apontar a pasta do acervo.
2. Confira se a decisão citada sustenta a tese:
`zylos-cli sustenta --bot <BOT> <PEDIDOS>`
Um segundo modelo lê a decisão e só aceita se citar um trecho que está mesmo nela.
3. Monte a peça a partir do grafo de argumentos:
`zylos-cli exner --saida <SAIDA> --acervo <ACERVO> <GRAFO>`
Sai com 1 quando o certificado é PARCIAL. Nada entra na peça fora do grafo.
4. Antes de protocolar, confira o tipo da peça:
`zylos-cli peca conferir <ARQUIVO>`
E veja a ficha do tipo de peça:
`zylos-cli peca ficha [NOME]`
5. Para um ato judicial, registre as decisões e confira o manifesto:
`zylos-cli ato fatos <ANO>` (o ano em que os fatos aconteceram)
`zylos-cli ato decidir --por <POR> <QUESTAO> <RESULTADO>`
`zylos-cli ato pronto --acervo <ACERVO> <DOCUMENTO>`
O manifesto diz se está pronto ou o que falta; sai com 1 se não estiver pronto.
6. Transcreva uma audiência, só nesta máquina:
`zylos-cli audiencia <ARQUIVO> --modelo <MODELO>`
Precisa do `ffmpeg` e do `whisper-cli`. O texto sai com o tempo de cada fala.
7. Rode a banca de processos fictícios:
`zylos-cli banca-juridica --casos <CASOS> --trabalho <TRABALHO> pedidos`
 Depois `juiz` e `relatorio`, na mesma ordem.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli citacoes --acervo <ACERVO> <ARQUIVO>` | Confere artigo e súmula contra o acervo local |
| `zylos-cli sustenta --bot <BOT> <PEDIDOS>` | Confere se a decisão citada sustenta a tese |
| `zylos-cli exner --saida <SAIDA> --acervo <ACERVO> <GRAFO>` | Gera a peça em .docx a partir do grafo |
| `zylos-cli peca ficha [NOME]` | Mostra a ficha de uma peça ou lista todas |
| `zylos-cli peca conferir <ARQUIVO>` | Confere se a peça tem o que a ficha pede |
| `zylos-cli peca estrategia [CASO]` | Gera o pedido de estratégia ou lê a resposta do modelo |
| `zylos-cli ato fatos <ANO>` | Guarda o ano dos fatos, para o `ato pronto` ver se a lei citada já valia |
| `zylos-cli ato pronto --acervo <ACERVO> <DOCUMENTO>` | Manifesto do documento: pronto ou o que falta |
| `zylos-cli audiencia <ARQUIVO> --modelo <MODELO>` | Transcreve a audiência com o whisper.cpp |
| `zylos-cli fala baixar` | Baixa o modelo do rascunho rápido (34 MB, uma vez) |
| `zylos-cli audiencia <ARQUIVO> --rascunho` | Rascunho rápido, sem o whisper, para achar trechos; não é a versão final |
| `zylos-cli banca-juridica --casos <CASOS> --trabalho <TRABALHO> pedidos` | Gera os pedidos para o modelo avaliado |
| `zylos-cli nfse --emitente <EMITENTE> emitir <PEDIDO>` | Emite a NFS-e nacional, com confirmação digitada |
| `zylos-cli provas-juridicas --listar` | Lista as provas de comportamento jurídico |

| Variável | Para que serve |
|---|---|
| `ZYLOS_CORPUS_LEIS` | Pasta do acervo de normas |
| `ZYLOS_INTENCAO` | `ZYLOS_INTENCAO=0` desliga o reconhecimento de pedido sem a barra |
| `ZYLOS_WHISPER` | Aponta outro executável `whisper-cli` |
| `ZYLOS_WHISPER_MODELO` | Modelo ggml do whisper.cpp |
| `ZYLOS_COFRE_DB` | Banco do cofre da NFS-e |
| `ZYLOS_COFRE_SENHA` | Senha do cofre da NFS-e |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Tudo saiu ⚠️, nada 🔴 | Acervo ausente, vazio ou pasta errada | Confira `--acervo` ou `ZYLOS_CORPUS_LEIS` e se a pasta tem `jsonl/` |
| Uma norma inteira saiu ⚠️ | Norma abaixo da linha de base, edição datada ou faixa substituída | Atualize o acervo, não o código |
| Súmula sempre ⚠️ | Compilações de súmulas são parciais | Não trate ausência como erro |
| `zylos-cli exner` saiu com 1 | Certificado PARCIAL | Confira o que falta no certificado antes de usar a peça |
| `zylos-cli ato pronto` saiu com 1 | Falta decisão, tese enfrentada, trecho ou conferência | Veja o que o manifesto aponta e complete |
| Citação com ⏳ | A redação citada, ou a própria lei, é posterior aos fatos; ou o texto só foi revogado depois deles | Leia a redação da época na fonte e cite essa; se a de hoje se aplica mesmo, registre a conferência |
| "falta o ano dos fatos" ou "vigência não conferida" | O ato, ou o grafo do `exner` (campo `ano_fatos`), não diz o ano | Rode `zylos-cli ato fatos <ANO>`, ou ponha `"ano_fatos": 2015` no grafo |
| Pedido sem a barra não foi reconhecido | Mensagem longa ou sem o nome do comando | Digite o comando com a barra |
| Conversa comum virou comando | Reconhecimento de pedido sem a barra | Desligue com `ZYLOS_INTENCAO=0` |
| Segmento marcado `«?revisar»` | Baixa confiança na transcrição | Ouça o trecho e corrija o texto |
| NFS-e não saiu | Confirmação não digitada ou certificado A1 ausente | Digite a confirmação no terminal e confira o cofre |

### Limites e riscos

- Os itens 🟡 têm código pronto, mas ainda sem prova em uso real: confira antes de confiar.
- 🔴 só vale com a norma completa no acervo. Fora disso, o veredito é ⚠️.
- A transcrição de audiência roda só no processador e só nesta máquina. Não há caminho para serviço de transcrição na nuvem.
- A NFS-e nacional pede aprovação digitada a cada emissão e a cada cancelamento.
- O ⏳ vem das notas do acervo ("Redação dada pela Lei nº 13.467, de 2017"). Texto sem nota não gera ⏳, então a falta do sinal não prova que a redação valia. Quem cita só o artigo ou o caput não recebe ⏳ por causa de inciso ou parágrafo incluído depois: cite a parte. As leis de processo ficam de fora: valem na data do ato processual, não na dos fatos.
- O `exner` nunca declara a peça pronta sozinho: o espelho e o contraditório ainda precisam confirmar.
- O código não oferece um comando para conferir a peça no Word do PC.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 63.4 | Todo número da afirmação tem de estar no trecho citado | `zylos-verification::citacao::conferir` (números normalizados, piso de sobreposição por origem); ligado em `recibos::verificar` (vai para `sem_apoio`) · aceite no PC 2026-12-23 (#508): número fora do trecho citado saiu marcado. |
| 64.0 | Pedido sem barra: o gateway reconhece o comando pedido | `apps/zylos-gateway/src/intencao.rs`: classificador determinístico e conservador, nota de dúvida em empate, `ZYLOS_INTENCAO=0` desliga |
| 64.1 | Conferência de citações de lei (`zylos-cli citacoes`) | Crate `zylos-juridico` (`verificar.rs`, `normas.rs`): artigo e súmula contra acervo JSONL local (✅/🔴/⚠️), travas contra falso vermelho |
| 64.6a | O arco do ato judicial (`zylos-cli ato`) | `zylos_juridico::ato` (portões do CPC, art. 489) e `voz` (marcas de texto de máquina) |
| 64.6b | Exner: do grafo de argumentos à peça em .docx (`zylos-cli exner`) | `zylos_juridico::exner`: nada entra na peça fora do grafo; portões mecânicos fail-closed |
| 64.7 | Transcrição de audiência (`zylos-cli audiencia`) | `zylos_juridico::audiencia`: em volta do whisper.cpp, só no processador e só nesta máquina |
| 66.8 | Datas e valores na prosa. O `exner` e o `ato` reprovam número, data ou valor da… | Em `crates/zylos-juridico/src/prosa.rs`: número, data ou valor sem apoio vira aviso no ato (`numeros_sem_apoio`) |
| 66.9 | Voz forense. Em `voz.rs`: isenções para fórmulas forenses, *in verbis* e interv… | Em `crates/zylos-juridico/src/voz.rs`: exceções forenses na voz |
| 66.10 | Contraditório adversarial. Papéis "juiz" e "adversário" com modelos diferentes… | Em `crates/zylos-juridico/src/contraditorio.rs` e `crates/zylos-juridico/src/protocolo.rs`: rodada e resposta no `zylos-cli ato` e portão do protocolo |
| 66.15 | Provas de comportamento jurídico. Casos exige/proíbe (não inventar alíquota, nã… | Em `crates/zylos-juridico/src/comportamento.rs` e `apps/zylos-cli/src/provas_juridicas.rs`: `zylos-cli provas-juridicas` com 10 casos embutidos |
| 66.16 | Nota fiscal de honorários (NFS-e nacional). DPS, assinatura XML-DSig e mTLS com… | Em `crates/zylos-juridico/src/nfse.rs` e `apps/zylos-cli/src/nfse.rs`: DPS e cancelamento assinados (RSA-SHA256), mTLS, credenciais no cofre, aprovação digitada a cada emissão |
| 78.4 | Citação que existe mas não serve: outro modelo lê a decisão citada e responde co… | Em `crates/zylos-juridico/src/apoio.rs`: `zylos-cli sustenta`, outro modelo diz se a decisão sustenta a tese, com trecho literal conferido · aceite no PC 2026-12-23 (#508): decisão que apoia separada da que contraria. |
| 82.2 | Conferência antes de protocolar conforme o tipo de peça. Valor da causa só onde… | Em `crates/zylos-juridico/src/protocolo.rs`: `protocolo::portao` reconhece o tipo da peça (valor da causa só em inicial, embargos à execução e reconvenção; excesso de execução exige o valor correto) |
| 82.3 | Banca de processos fictícios. Usar os 72 processos deles, presos ao commit e co… | `zylos-cli banca-juridica pedidos/juiz/relatorio`: 72 casos fictícios (sensdiego/codigo-aberto, Apache-2.0, 4d712eb; os casos não entram no repositório), gabarito nunca vai ao modelo, juiz de outro modelo; linha de base Sonnet 5.5 com juiz Fable 5.2: 133 de 214 respostas passaram |
| 82.4 | Ficha para cada tipo de peça. Adaptar os 37 roteiros deles (contestação, réplic… | 37 fichas em `fichas/*.md`, citações conferidas pelo `zylos-cli citacoes` (nenhuma inexistente), `zylos-cli peca ficha` e `zylos-cli peca conferir` |
| 82.6 | Nenhuma norma do caso esquecida. Toda norma levantada na análise é usada na peç… | Em `crates/zylos-juridico/src/normas_levantadas.rs`: norma levantada na análise é citada na peça ou recebe motivo; sem isso o ato não fica pronto |
| 82.7 | Rotinas jurídicas como ferramentas dos bots. Citações, vigência, prazo, prescri… | Em `crates/zylos-juridico-ferramentas`: dez rotinas como ferramentas dos bots; citação falsa reprovada; processo sigiloso não chega ao modelo |
| 82.8 | Estratégia antes da peça. Até 4 caminhos realmente diferentes (inclui negociar,… | `estrategia.rs`, `zylos-cli peca estrategia` e `juridico.estrategia`: 2 a 4 caminhos; às cegas em 16 casos, a peça com estratégia foi melhor em 21 de 32 julgamentos, com 9 erros graves contra 19 |
| 82.9 | Documento novo sem refazer tudo. Cada ponto afetado é marcado como confirma, co… | `impacto.rs`, `zylos-cli caso pontos` e `zylos-cli caso impacto`: efeito do documento novo em cada ponto, com trecho literal conferido; reabre só o que mudou e o que depende disso |
| 82.10 | Caso com vários processos. Recursos, incidentes, execuções e apensos em frentes… | `frentes.rs` e `zylos-cli caso frentes`: cada processo do caso com parte, fase, último evento e prazo; vencido no topo; avisa regime fora do CPC |
| 83.5 | Lista de regras vencidas. Frases que os modelos repetem e já não valem (quórum… | `zylos-cli citacoes` com a lista de regras vencidas (`crates/zylos-juridico/src/vencidas.rs`): 16 de 26 frases vencidas achadas e 1 alarme falso em 26 certas na primeira medição com frases novas; 52/52 e 50/50 depois do ajuste |
| 83.6 | Fichas de contratos, sociedades e família. No formato das fichas da F82: contra… | Oito fichas em `crates/zylos-juridico/src/fichas/` (prestação de serviços, confidencialidade, contrato social, acordo de sócios, divórcio, partilha, guarda e pensão), sem citação inexistente no acervo; usadas por `zylos-cli peca ficha` e `zylos-cli peca conferir` |
| 83.7 | Da proposta comercial ao contrato. Cada campo da proposta vai para a cláusula c… | Em `crates/zylos-minutas` (`contrato.montar`): proposta vira contrato; 15 respostas de modelo real, 12 lidas, nada inventado e lacunas visíveis |
| 85.9 e 91.6 | Honorários, horas e cobranças: contrato fixo, por hora e de êxito, bloco, franquia, teto, custas, cronômetro, fatura, pagamento e pedido da nota | Em `crates/zylos-juridico/src/honorarios/`, `crates/zylos-juridico-ferramentas/src/honorarios.rs` e `apps/zylos-cli/src/honorarios.rs`: contas em centavos, a mesma hora nunca em duas faturas, fatura fechada só muda por cancelamento registrado |

## 7. A tabela dos autos (85.3)

A pessoa escreve as perguntas e diz quais PDFs; o bot monta uma tabela com uma pergunta por coluna e
um documento por linha. Autos do PJe e do eproc viram uma linha por peça; qualquer outro PDF vira
uma linha só. Cada resposta traz a página e o trecho literal.

Como pedir: "monte uma tabela destes contratos com o valor, o prazo e se há multa por atraso". O bot
usa `juridico.tabela_autos` com as ações `criar`, `ler`, `preencher` e `ver`. No espaço de trabalho
ficam:

- `tabelas/<nome>.html`: a página para abrir no navegador. Clicar numa resposta leva à página do
  documento, com o trecho marcado.
- `planilhas/<nome>.xlsx`: a mesma tabela e a aba "Provas", com o trecho de cada resposta. Tudo é
  gravado como texto; para somar valores, converta a coluna.
- `tabelas/<nome>.json`: o estado da tabela. Não edite.

O que o programa garante, sem depender do modelo:

- resposta só entra se o trecho existe na página citada, sem diferença de acento, caixa e espaços;
- todo número da resposta tem de estar no trecho, escrito igual, e o trecho não pode cortar um número
  no meio ("500,00" não vale onde está escrito "1.500,00");
- as células são conferidas de novo cada vez que a página e a planilha são feitas;
- "não consta" só entra depois que todas as páginas com texto do documento foram entregues ao bot.

O que ele não garante: que o trecho responde mesmo à pergunta. Confira pelo link antes de usar numa
peça.

Quando algo parece errado:

1. **"Não consta (págs. 3 sem texto, não lidas)".** A página 3 é imagem e ninguém a leu. Passe o PDF
   por um OCR e crie outra tabela.
2. **"A conferir".** O bot ainda não respondeu, ou a resposta foi recusada. Peça para continuar.
3. **"O arquivo mudou desde que a tabela foi criada".** O PDF foi trocado, e as respostas valiam para
   o anterior. Crie outra tabela, com outro nome.
4. **"As págs. 1, 2 não são de nenhuma peça".** Em geral é o índice dos autos. Se for conteúdo que
   importa, separe essas páginas num PDF à parte.
5. **Erro que começa com "d1, pergunta 2: ...".** Alguém escreveu direto no `tabelas/<nome>.json`, e a
   célula não passa na conferência. Crie outra tabela.

## 8. Protocolo assistido no PJe (F86)

A aba **Protocolos** (rotas `/api/v1/peticoes`) prepara a petição e os anexos. A partir daí
há dois caminhos: a pessoa protocola seguindo o roteiro, ou usa "Protocolar nesta página" na
extensão do navegador (ver abaixo). Nos dois, quem entra no PJe e digita as senhas é a pessoa.

- **Onde fica:** `protocolos/<espaço>/<id>/` na pasta de dados do zylos, com `protocolo.json`,
  `originais/`, `prontos/` (o que sobe ao PJe) e `recibo.pdf`.
- **Quem mexe:** só dono ou administrador do espaço. O bot, com `juridico.protocolo`, junta e
  retira arquivos; não confere, não diz que enviou e não guarda recibo.

Quando algo parece errado:

1. **"Confira antes os limites de tamanho na tela do PJe."** Os valores de fábrica vêm de avisos
   antigos do TJES. Compare com o que o PJe mostra hoje e confirme na aba.
2. **Word não vira PDF.** O zylos usa o Word (no Windows) ou o LibreOffice. Sem nenhum dos dois,
   salve como PDF no Word e junte o PDF.
3. **"Um arquivo mudou depois da conferência."** Alguém mexeu em `prontos/`. Se o arquivo mudou
   fora do zylos, retire e junte de novo; depois confira outra vez.
4. **O PDF passou do limite mesmo dividido.** Uma página sozinha é maior que o limite: digitalize
   de novo com menos qualidade.
5. **O recibo não foi lido** (imagem, ou de outro processo). O protocolo continua "Não confirmado".
   Abra o processo no PJe: se a petição está lá, use "Está lá" e escreva o que viu; se não está,
   "Protocolar de novo". Nunca reenvie sem olhar, para não protocolar duas vezes.
   Até você escolher, um aviso com o processo e o prazo fica no alto de todas as abas.

### Preencher e assinar pela extensão (86.6 e 86.8)

1. Confira a petição na aba Protocolos. A extensão só mostra as conferidas e as
   "Não confirmado", estas para buscar o comprovante.
2. Entre no PJe, abra a tela de juntar documentos do processo e abra o painel da extensão.
3. Em "Petição pronta", escolha a petição e clique em "Protocolar nesta página". O painel mostra o
   que vai preencher; "Preencher" põe tipo, descrição e arquivos, e relê cada campo.
4. Com tudo no lugar, o painel mostra processo, parte, arquivos e prazo e pergunta "Posso clicar?".
   "Sim, clicar" vale uma vez, por 10 minutos, só para aquela petição e aquela tela.
5. Digite a senha do token quando o PJe pedir. O zylos baixa o comprovante e guarda na pasta.

O zylos para e não clica em mais nada quando:

- **"esta não é a tela de juntar documentos que o zylos conhece: há ..."** O PJe mostra um campo ou
  botão fora da lista de `crates/zylos-juridico/src/tela_pje.rs`, ou há um aviso por cima. Feche o
  aviso; se for mudança do PJe, protocole pelo roteiro e registre o nome do campo como defeito.
- **"o PJe não aceitou ..."** O arquivo não entrou. Veja a mensagem do PJe (tamanho, tipo). O painel
  lista o que já está lá e o que falta.
- **"o PJe não oferece o tipo ..."** Corrija o tipo do arquivo na aba Protocolos e confira de novo.
- **"a página saiu do lugar no meio do passo"** A sessão caiu. Entre de novo e recomece: o que já
  está no PJe não é posto outra vez.
- **"este sim não vale mais", "o sim venceu" ou "a tela do PJe mudou depois da conferência"** Nada
  foi clicado. Comece de novo para receber outra pergunta.
- **"Não dá para confirmar o envio."** O clique aconteceu e o PJe não mostrou o comprovante. O zylos
  não tenta outra vez: abra o processo, veja se a petição está lá e marque na aba Protocolos.

Limite conhecido: se o PJe trocar o botão de assinar por outro idêntico, o zylos só percebe depois
do clique e deixa a petição como "Não confirmado".

No PJe verdadeiro, use só com todas as situações do PJe simulado certas, na versão instalada.

### Itens da F86 cobertos aqui

| Item | O que é | Onde |
|---|---|---|
| 86.1 | Pasta do protocolo: mudar ou apagar um arquivo pronto derruba o "conferido" | aba Protocolos, `protocolo/guarda.rs` |
| 86.2 | Arquivos no formato do tribunal, divididos e comparados página a página | `protocolo/pdf_tribunal.rs`, `protocolo/word.rs` |
| 86.3 | Conferência final (outro cliente, procuração, guia, anexo que falta) | `conferencia_pje.rs` |
| 86.4 | Roteiro do protocolo, com botão de copiar por campo | `roteiro_pje.rs` |
| 86.5 | Recibo e prova: sem recibo legível, fica "Não confirmado" | `recibo_pje.rs`, aviso no alto das abas |
| 86.6 | Preenchimento pela extensão, na aba que a pessoa abriu | `tela_pje.rs`, `apps/zylos-gateway/src/protocolos_api/pje.rs` |
| 86.7 | PJe simulado, abaixo | `crates/zylos-pje-simulado` |
| 86.8 | O sim que vale uma vez, por 10 minutos, para uma petição | `apps/zylos-gateway/src/protocolos_api/pje.rs` |

### PJe simulado (86.7)

É um PJe de mentira, só no próprio computador, para provar o preenchimento, a assinatura e o envio
sem encostar no tribunal. Toda página traz a faixa "PJe SIMULADO, só para testes".

```
cargo run -p zylos-pje-simulado -- normal 4787
```

Abra o endereço que ele mostra, com `/pje/login.seam` no fim. O login aceita qualquer coisa e não
guarda o que foi digitado. No terminal, `senha` imita a pessoa digitando a senha do token,
`errada` imita a senha errada, `relatorio` mostra tudo que o simulado recebeu e `sair` encerra.

No lugar de `normal`, escolha a falha: `sessao-caida`, `anexo-recusado`, `rotulo-trocado`,
`botao-desconhecido`, `aviso-por-cima`, `lento`, `falta-tipo`, `descricao-nao-grava`,
`queda-antes` (cai antes de receber a petição), `queda-depois` (recebe a petição e cai),
`recibo-imagem`, `recibo-de-outro`, `sem-recibo`, `intimacao`, `muda-depois-de-pronta` (dois
segundos depois de pronta, o botão troca de texto e assina outro documento) e
`botao-igual-trocado` (troca sem mudar nada à vista).

As telas seguem os manuais públicos do TJRJ, do TJCE e do TRF1. Rótulos e códigos internos do TJES
podem ser outros: passar no simulado é condição para usar o PJe verdadeiro, não prova de que ele é
igual.

## 9. Nenhuma peça esquecida e a ordem de leitura (92.2 e 92.3)

Quando o bot analisa os autos com `juridico.autos`, a resposta termina com a **conferência das
peças**: quantas foram citadas, quais foram lidas sem nada a aproveitar e quais não foram lidas, com
o motivo. Quem faz a conta é o programa; o que o modelo diz ter lido não entra nela.

- **Citada:** a resposta traz entre aspas um trecho, de três palavras ou mais, que existe na peça.
  Trecho que está em mais de uma peça só conta para a que a resposta indica ao lado dele.
- **Lida, sem nada a aproveitar:** o texto inteiro foi entregue ao bot, e nada dele foi citado.
- **Não lida:** o resto. Entram aqui a peça em imagem, a que consta do índice e não está no PDF, a que
  o PJe lista e não foi baixada, a que não foi aberta e a lida só em parte.

Para pedir a ordem de leitura: "por onde começo a ler este processo?". O bot usa `juridico.autos` com
`roteiro`. A ordem vem do tipo e da data: a inicial, as peças principais pela data, as de apoio e, no
fim, as sem data. O modelo escreve o motivo e pode sugerir trocas; peça ou página que não existe, peça
sem data para a frente e mudança na ordem entre inicial, defesa e decisões são recusadas.

O que a conferência não garante: que a peça lida foi bem entendida, nem que o trecho citado prova o
que a resposta afirma.

Quando algo parece errado:

1. **"Não foi aberta" numa peça que o bot leu ontem.** A conta vale para cada resposta. Peça a análise
   de novo.
2. **"Só procurei trechos nos autos".** Foi uma pergunta pontual, respondida pela busca. Para a
   conferência completa, peça a análise do processo.
3. **"Páginas sem peça identificada".** O PDF tem páginas sem o rodapé do PJe. Confira o que são.
4. **"Arquivo inteiro: não reconheci PJe nem eproc".** O PDF não tem as marcas desses sistemas, e a
   conferência trata tudo como uma peça só.
5. **Resposta em formato pedido (JSON) ou leitura delegada a outro bot.** A conferência não é
   acrescentada à resposta final.

## Complemento de 2026-12-30: fato corrigido num caso (96.9)

### Como usar (passo a passo simples)

1. Corrija o valor, com o trecho que o prova: `zylos-cli caso corrigir <declaração> <valor> --trecho "..." --motivo "..."`.
2. O zylos lista as conclusões que se apoiavam no valor antigo e as marca como "a rever".
3. Veja todas com `zylos-cli caso conclusoes`.
4. Se uma delas continua valendo, tire a marca com `zylos-cli caso revisar <conclusão>`.

### Limites e riscos

- O valor novo precisa aparecer no trecho citado.
- Só é marcada a conclusão que foi gravada com os apoios dela.
- `zylos-cli ato pronto` avisa quando há conclusão a rever.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.9 | Fato corrigido marca as conclusões que o usaram | `crates/zylos-juridico/src/caso.rs` |

## Complemento de 2027-01-01: conflito de interesses e contrato já assinado (99.5 e 99.6)

### Como usar (passo a passo simples)

1. Antes de aceitar um cliente, peça ao bot: "confira se há conflito com Fulano de Tal, CPF tal, contra a empresa X". Ele usa `juridico.conflito`.
2. Leia a primeira linha: possível conflito, há o que conferir, ou nada encontrado. Leia também o que ficou de fora.
3. Para acompanhar um contrato, peça: "acompanhe este contrato" e diga o arquivo. O bot mostra o que leu e pede o seu sim para guardar.
4. Os avisos saem no Painel do dia, em "Contratos assinados". Depois de cuidar de um, toque em "Já resolvi".

### Quando avisa

- Fim, renovação e aviso prévio: 30 dias antes. Obrigação que se repete: 7 dias antes.
- Aviso prévio que cai no fim de semana: o zylos mostra também o último dia de semana antes dele.
- O prazo que passou continua no painel por 30 dias; o de avisar que não quer renovar, até o contrato renovar.

### Falhas e consertos

1. **"CPF ou CNPJ inválido".** Os dígitos verificadores não conferem: há um número trocado.
2. **"O trecho de … não está no contrato".** O bot resumiu em vez de copiar. Peça que copie palavra por palavra. Em PDF escaneado, confira se o texto foi lido.
3. **"Sem a OAB do escritório".** Sem ela, o zylos não sabe de que lado o escritório estava. Grave a OAB no Painel do dia.
4. **Fonte "Contratos" com erro no painel.** O arquivo dos contratos está ilegível. Os prazos do painel continuam valendo; restaure a cópia de segurança.

### Limites e riscos

- Só olha o que está nesta máquina: processos lidos no PJe, publicações guardadas e contratos de honorários. "Nada encontrado" não garante que não há conflito.
- Processo em segredo de justiça sem liberação fica de fora, e o relatório diz quantos são.
- Nome de uma palavra só não é procurado no texto das publicações.
- Feriado não entra na conta do aviso prévio, só sábado e domingo.
- O contrato não é lido de novo sozinho: se houver aditivo, peça para corrigir.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 99.5 | Conferência de conflito de interesses | `crates/zylos-juridico/src/conflito.rs`, `crates/zylos-juridico-ferramentas/src/conflito.rs` |
| 99.6 | Contrato assinado com avisos no painel | `crates/zylos-juridico/src/contrato_assinado.rs`, `crates/zylos-juridico-ferramentas/src/contratos.rs` |

## Ver também

- [Playbook: o que a IA pode fazer no jurídico, sigilo e conferência humana](../playbooks/pb-uso-juridico.md)
- [POP — Conferir peça e citações antes de protocolar (Procedimento Operacional Padrão)](../playbooks/pop-peca-conferir.md)
- [Runbook: contratos em Word, minutas, comparação (zylos)](rb-zylos-contratos-word.md)
- [RB-zylos-pje: ler processos do PJe pelo serviço oficial (85.1 e 85.2)](rb-zylos-pje.md)
- [Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)](rb-zylos-prazos-e-processos.md)
