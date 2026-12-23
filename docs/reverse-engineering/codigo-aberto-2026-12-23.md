# codigo-aberto (sensdiego): o que serve para o zylos (23/12/2026, virou a F82)

Data: 2026-12-23. Repositório: https://github.com/sensdiego/codigo-aberto, commit 4d712eb, licença Apache-2.0 (Copyright 2026 Diego Sens, crédito exigido). Comparado com o zylos-next no master cd427445.

## O que é

Um conjunto de 10 roteiros de trabalho (skills) para advocacia cível brasileira, em português: receber o caso, analisar documentos, analisar o direito, pesquisar jurisprudência, aprofundar, decidir a estratégia e redigir. São textos que um modelo segue; não há programa por trás deles. O que tem código em volta é a régua de testes (Python) e um gerador de processos fictícios. A pesquisa de jurisprudência depende do Silo, um serviço fechado do mesmo autor, em lista de espera.

O zylos já é mais forte na parte mecânica: confere citação contra o texto da lei, vigência, número CNJ, DJEN, DataJud, TJES, prescrição, sigilo, hash dos autos, juiz e adversário em modelos diferentes. O repositório é mais forte em três pontos: roteiro por tipo de peça, processos fictícios com gabarito e etapa de estratégia antes da redação.

## O que eles mediram

- 72 processos fictícios (24 assuntos, 3 versões cada), com 17 documentos por processo e gabarito separado. As 3 versões mudam só um ponto: caso normal, prova que falta, datas em conflito.
- Cumprimento de sentença: 36 de 36 cenários e 252 de 252 critérios, depois de uma regra nova: toda norma relevante do material é aplicada ou declarada não aplicável. Antes, o modelo tinha esquecido o art. 524 do CPC.
- Procedimento comum: a mesma pergunta, repetida 5 vezes com entradas iguais, passou 3 e falhou 2. Uma correção chegou a 36 de 36, mas foi retirada porque a outra bateria não terminou (parada em 8 de 36). A versão publicada é a anterior, com essa instabilidade.
- Estratégia antes da peça: em um único caso comparado, ir direto à minuta levou a executar logo; discutir antes levou a propor acordo com garantia, que era o que o cliente queria. É um caso só e quem respondeu pelo advogado foi um agente. É indício, não prova.

## Defeitos do zylos achados nesta comparação

Rodei o código do master (crate `zylos-juridico`) em exemplos curtos.

1. **O prazo escrito na intimação é ignorado** (`djen.rs::peca_sugerida` + `calendario.rs::prazo_tipico`). "Manifeste-se o autor no prazo de 15 (quinze) dias" sai com 5 dias. "Rejeito os embargos de declaração. Intimem-se." sai como prazo para embargos. Intimação para pagar (art. 523), sentença, tutela negada e impugnação ao cumprimento saem sem prazo, só com o aviso de verificar. No sentido contrário, um prazo do juiz menor que o típico seria mostrado maior que o real (pela leitura do código: se o juiz der 10 dias para réplica, o zylos mostra 15).
2. **A conferência antes de protocolar exige valor da causa de toda peça** (`protocolo.rs::portao`). Contestação, embargos de declaração e uma simples ciência são reprovadas por não ter valor da causa; a ciência também por não ter pedidos. E uma impugnação que alega excesso sem dizer o valor correto passa.
3. **As funções jurídicas só existem na linha de comando.** Nenhuma aparece como ferramenta dos bots em `docs/ferramentas.md`: o bot com quem se conversa não consegue conferir citação nem prazo por elas.

O calendário está certo: calculei 13 prazos de contestação dos processos fictícios deles e os 13 bateram.

## F82 (aprovada pelo Victor em 2026-12-23): "Peça certa, prazo certo, caso testado" (10 itens, ~34 dias)

| # | O que fazer | Prioridade | Dias |
|---|---|---|---|
| 82.1 | **Ler o prazo que está na intimação.** O prazo escrito pelo juiz (dias, horas, por extenso) vale mais que o típico; se há dúvida, mostrar as duas contas e o que resolve. Ampliar os casos: pagar (523), impugnar cumprimento (525), apelar, agravar. Decisão que julga embargos não vira prazo de embargos. Sem artigo ou prazo claro, dizer que não sabe. Continua sempre estimativa. Onde: `djen.rs`, `calendario.rs`. Aceite: banco de intimações de exemplo com zero vencimento maior que o do gabarito. | P0 | 2 |
| 82.2 | **Conferência antes de protocolar conforme o tipo de peça.** Valor da causa só onde a lei pede (inicial, reconvenção); ciência sem pedidos não reprova; excesso de execução exige o valor correto (art. 525, § 4º). Onde: `protocolo.rs`, `exner.rs`. Aceite: os exemplos acima dão o resultado certo. | P0 | 1 |
| 82.3 | **Banca de processos fictícios.** Usar os 72 processos deles, presos ao commit e com crédito, para medir as rotinas do zylos: linha do tempo, alegado x provado, datas em conflito, prazo, número sem apoio. O gabarito nunca chega ao modelo avaliado. Cada caso crítico roda pelo menos 3 vezes e o resultado mostra quantas passaram. Juiz de outro modelo, usando a rubrica da 70.5 e 70.6. Hoje há 10 perguntas curtas (`comportamento.rs`). Aceite: relatório da versão atual como ponto de partida. | P1 | 6 |
| 82.4 | **Ficha para cada tipo de peça.** Adaptar os 37 roteiros deles (contestação, réplica, apelação, agravos, embargos, cumprimento, inventário, monitória etc.): quando usar, o que precisa ter em mãos, artigos do CPC, estrutura, conferência final e quando parar. Artigos conferidos pelo `zylos citacoes`. A ficha alimenta a redação e a 82.2. Aceite: as 37 passam na conferência de artigos e uma peça com item faltando aponta qual. | P1 | 5 |
| 82.5 | **Alegado, provado ou contradito.** Em `caso.rs`, cada fato ganha o estado (alegado, informado pelo usuário, documentado, reconhecido em decisão, contradito), e cada prova diz o que confirma e o que não confirma. Valores ganham natureza (pedido, reconhecido, depositado, pago, levantado). A peça que trata alegação como fato provado é apontada. Aceite: a banca 82.3 melhora nesse critério; se não melhorar, não entra. | P1 | 4 |
| 82.6 | **Nenhuma norma do caso esquecida.** Toda norma levantada na análise é usada na peça ou recebe um motivo para não se aplicar, como o `ato` já faz com as teses. Onde: `ato.rs`, `exner.rs`. Aceite: apagar uma norma de um ato de exemplo faz ele aparecer como não pronto. | P1 | 1 |
| 82.7 | **Rotinas jurídicas como ferramentas dos bots.** Citações, vigência, prazo, prescrição, processo, DJEN, jurisprudência, autos e caso disponíveis na conversa, com as mesmas travas de sigilo. Os bots jurídicos prontos continuam para o fim do projeto, como o Victor decidiu. Aceite: um bot confere uma citação falsa pela conversa e a recusa. | P1 | 6 |
| 82.8 | **Estratégia antes da peça.** Até 4 caminhos realmente diferentes (inclui negociar, aguardar e não agir), com risco, urgência e se dá para voltar atrás; a recomendação da IA, a melhor objeção contra ela e o que faria reabrir a decisão. A IA decide e segue; não há confirmação obrigatória. Se depende de algo que só o cliente sabe, ela escreve a suposição usada. Aceite: comparação com e sem a etapa em pelo menos 6 casos, às cegas. | P1 | 3 |
| 82.9 | **Documento novo sem refazer tudo.** Cada ponto afetado é marcado como confirma, complementa, contradiz, substitui ou não afeta, e só o que mudou volta para análise. Completa a 66.12, que já avisa quando a fonte mudou. Onde: `caso.rs`, `hashes.rs`. | P2 | 3 |
| 82.10 | **Caso com vários processos.** Recursos, incidentes, execuções e apensos em frentes separadas, cada uma com parte representada, fase, último evento e prazo. Regime fora do cível (trabalhista, fiscal, criminal) é avisado antes de aplicar ficha cível. Onde: `caso.rs`. | P2 | 3 |

P0: 3 dias. P1: 25 dias. P2: 6 dias.

Ordem: 82.1 e 82.2 (defeitos), 82.3 (medir antes de mudar), 82.6, 82.4, 82.5, 82.7, 82.8, e os P2 por último.

## O que não trazer

- **Confirmação humana obrigatória** antes de cada peça: contraria a regra do Victor de que a IA decide.
- **O Silo**: serviço fechado e em lista de espera. O TJES já entrou pela 78.1.
- **O recorte do CPC deles**: o zylos já lê o acervo ctresb/leis, com data e hash. O deles não tem hash do texto.
- **A régua em Python**: serve de referência; a nossa é em Rust e boa parte já está nas F70 e F71.
- **O gerador de processos**: usar os prontos basta. Eles mesmos concluíram que gastaram cerca de 15 milhões de tokens para uma melhoria aproveitada.

## Limites desta análise

Foram lidos na íntegra as skills, os roteiros, os scripts de avaliação e validação, a RFC, os testes de cenário e os estudos. Dos processos fictícios, foi lido um conjunto completo e amostras dos demais. Nada do zylos foi mudado. A correção jurídica das 37 fichas não foi conferida artigo por artigo; isso faz parte da 82.4.

A lista foi revisada por Fable 5.2 e GPT-6.3 Astra, pela GhostCLI. A revisão corrigiu o número de perguntas do teste atual (10) e aumentou o prazo de 82.3 e 82.7. Os outros apontamentos foram conferidos no código e não mudaram os achados.
