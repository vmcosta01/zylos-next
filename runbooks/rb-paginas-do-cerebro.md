# Runbook: páginas do segundo cérebro (F89.2 a F89.15)

Itens do plano: 89.2 e 89.3 (páginas, ligações e caderno), 89.4, 89.5, 89.6 (clientes separados e sigilo), 89.7, 89.8, 89.9, 89.10, 89.11 e 89.12.

Pacote: `crates/zylos-cerebro`. Guarda as páginas em Markdown, numa pasta que abre no Obsidian. Uma pasta por cliente; o que não é de cliente nenhum fica em `geral/`. A pasta manda: mover o arquivo muda o cliente dono.

## Onde fica cada coisa

- Os arquivos `.md` são a verdade. `.zylos/cerebro.db` guarda as versões antigas e o identificador de cada arquivo.
- Apagou o `cerebro.db`: na próxima leitura ele é refeito. Perdem-se as versões antigas e o identificador das notas sem cabeçalho; os textos ficam.

- No gateway, a pasta é `ZYLOS_CEREBRO_DIR` (padrão `~/.zylos/cerebro`), com uma subpasta por conta. As rotas ficam em `/api/v1/cerebro` (lista no topo de `apps/zylos-gateway/src/caderno_api.rs`) e a tela é a aba Caderno.
- Anexos ficam em `anexos/`, dentro da pasta do dono da nota.
- Texto que ainda não chegou ao gateway fica no navegador, em `localStorage`, na chave `zylos.caderno.<id>`, e some quando o gateway confirma.

## Busca única (F89.4)

- O bot usa `cerebro.buscar`; a pessoa, `GET /api/v1/cerebro/buscar?q=...&cliente=...&limite=5`. As duas olham o caderno, os documentos, as lembranças e a memória dos projetos. Só a da pessoa olha as conversas.
- Conversa achada vem com a troca em volta: a pergunta, a última resposta e o que a pessoa disse depois, cada uma cortada num limite. Se a mensagem, a pergunta ou a resposta cita outro cliente, a conversa não aparece; se só o que veio depois cita, some só essa parte.
- As conversas são procuradas pelas palavras e pelo sentido: "veículo" acha a conversa que só diz "carro". O sentido precisa do modelo de busca nesta máquina (`zylos modelos baixar`, e reiniciar o gateway); sem ele, ou com `ZYLOS_EMBEDDINGS=hash`, valem só as palavras. A conta de cada conversa nova corre em segundo plano, a partir da primeira busca, e leva cerca de meio segundo por pergunta e resposta; até lá, ela só é achada pelas palavras.
- O índice das conversas é `busca_conversas.db`, na pasta de dados, com o começo de cada pedido e resposta e os vetores deles. Conversa apagada sai dali na busca seguinte. Pode apagar o arquivo com o gateway parado: ele se refaz.
- "Mapa da conversa", num achado de conversa, mostra até 10 trechos bem diferentes, com o primeiro pedido e a última resposta; cada um abre a conversa naquele ponto. Não usa modelo. API: `GET /api/v1/conversas/mapa?de=<id do achado>`.
- Para medir essa busca com perguntas públicas: `cargo run --release -p zylos-exemplos --example busca_conversas -- <pasta fora do repositório>` (baixa 85 MB na primeira vez).
- Os trechos de todos os lugares são comparados pelas palavras da pergunta. No empate, vem antes a página fixada e depois a mais nova. As duas melhores páginas trazem junto as páginas que elas citam.
- Clientes não se misturam. Com `cliente`, ou quando a pergunta cita um, entram as páginas dele e as gerais. Fora do caderno vale o nome, ou o número de processo, CPF, CNPJ ou e-mail que está nas páginas dele ao lado do nome: um trecho que cita outro cliente do caderno fica de fora. Cliente que não tem nenhuma página no caderno não é reconhecido: crie uma página para ele.
- O índice das páginas é `.zylos/busca.db`, dentro da pasta da conta, sempre com o modelo de busca desta máquina. Pode apagar com o gateway parado: ele se refaz.
- Com `ZYLOS_EMBEDDINGS_URL`, os documentos entram nesta busca só pelas palavras, para a pergunta não sair da máquina.
- Num canal, como o Telegram, `cerebro.buscar` não responde. `ZYLOS_BARREIRA_MEMORIA=0` desliga essa trava junto com a das lembranças.

## Resposta que diz de onde veio (F89.5)

- Vale para `cerebro.buscar`, `documentos.buscar` e as lembranças (`memoria.buscar`, `memoria.liberar`). A lembrança pode ser citada, sem obrigar a resposta a citar.
- Cada trecho chega ao bot com uma marca (`[c-1a2b3c]`), e o bot põe a marca no fim da frase que saiu dele. Antes de entregar, o zylos confere: a marca veio de uma busca desta execução, e os números da frase estão no trecho, na data dele ou na pergunta.
- Com problema, a resposta volta ao bot uma vez. Se voltar igual, sai sem a origem inventada e com um aviso.
- Registros que se contradizem: a busca põe lado a lado, no fim, as frases que respondem à pergunta. Se a resposta der um valor e outro registro trouxer outro (dinheiro, data, porcentagem ou contagem), ela volta uma vez ao bot; se continuar igual, sai com o aviso "outro registro traz outro valor". O aviso também aparece quando o valor antigo foi substituído. Contradição sem número só aparece se o bot a notar.
- A pessoa lê `[1]`, `[2]` e a lista "De onde veio" no fim, com título, lugar, data e o trecho. No chat, clicar no número ou no item abre o trecho.
- Bot que também usou outra fonte (web, arquivos) não é cobrado por frase sem origem, só por origem ou número errado.
- Número com dois dígitos ou mais numa frase sem marca (e nome, se a pergunta é "quem") precisa estar em algum trecho, na conversa ou numa frase que se diz conta ("pela minha conta", "somando"). Senão, a resposta volta uma vez; repetida, sai com "não achei de onde saiu".
- Pergunta de fato que os registros não respondem sai como "Não achei a resposta nos registros em que procurei". Se o bot insistiu num dado, o que ele disse vem embaixo, marcado como não confirmado.
- A frase que não é cópia do trecho passa por um segundo modelo, que diz se ela conta o mesmo que o trecho, exagera ou diz outra coisa. É o modelo de `[modelos] juiz` do bot; sem ele, o de `resumo`; sem os dois, o mesmo modelo, num pedido à parte. Reprovada, a resposta volta uma vez. Repetida, a frase que exagera sai com o aviso "confira no trecho citado", e a que o trecho não diz sai do texto e vai para o aviso "tirei da resposta". Se esse modelo não responde, a resposta sai sem essa conferência, e o passo `sentido` da execução guarda o motivo.
- O mesmo segundo modelo diz se outro registro achado dá outro valor para a mesma coisa, mesmo com outras palavras ("casa" num, "imóvel" no outro). Só é chamado quando a resposta traz dinheiro, data, porcentagem ou quantidade e outro registro traz outro valor desse tipo, no máximo 8 por resposta. Se é a mesma coisa e o valor não foi substituído, a resposta volta uma vez; repetida, sai com "outro registro traz outro valor". Se o modelo falha, fica só a comparação por palavras. O passo da execução mostra quantos foram perguntados e reprovados.
- Conversa longa encolhe os resultados antigos. Os trechos que já não estão nela voltam ao bot numa nota de até 4.000 letras, com a marca e as frases mais perto do pedido.
- O registro da execução guarda o que a conferência achou, no passo `origens`.

## Páginas que se escrevem (F89.7)

- Nasce desligada. Para ligar: `PUT /api/v1/cerebro/escrita` com `{"ligada": true, "bot": "<bot>", "teto_usd": 0.5}`. O texto das fontes vai para o modelo desse bot, com nomes e documentos mascarados se o modelo for de fora.
- A cada 15 minutos, o bot lê o que é novo ou mudou: as notas da pessoa, os documentos e as conversas paradas há meia hora. Da conversa, só o que a pessoa escreveu. `POST /api/v1/cerebro/escrita/rodar` lê na hora.
- Cada fato entra com data, origem e o trecho que o prova. Sem trecho igual na fonte, ou com número que não está nele, o fato é recusado. Também é recusado o que perdeu ou ganhou um "não", um "só" ou um "se" em relação à frase da fonte. Isso compara palavras, e um fato bom escrito de outro jeito pode ser recusado. O que passa e não é cópia da fonte ainda vai a um segundo modelo, que confere quem deve a quem, as condições e o que era só proposta: sem o "confirma" dele, o fato não entra. É o "Bot que confere" da tela (`conferente` no `PUT`); vazio, é o mesmo bot, num pedido à parte. O gasto dele entra no mesmo teto. Se ele não responde, o texto espera na fila e nada é escrito. `GET /api/v1/cerebro/paginas/<id>/provas` mostra os trechos.
- "Assinado no ano passado" entra como "assinado no ano passado (= 2025)": a conta, sem modelo, parte do dia em que a linha foi escrita. Na conversa é o dia da mensagem; na nota, o da primeira versão com aquela linha; no documento, só a data que ele traz ("Vitória, 15 de março de 2023", sozinha na linha). Sem esse dia, com outra data no trecho, ou com expressão vaga ("há um tempo"), nada é calculado. Prazo processual e dias úteis ficam como estão. Texto antigo colado numa nota conta do dia em que foi colado: confira.
- Fato que diz até quando vale ("vale até 30/06/2026") chega ao bot e à tela com "já não vale" depois desse dia. Conta vencida não entra nisso: ela continua devida. Frase com "prorrogado" ou "renovado" fica sem aviso.
- Fonte que cita dois clientes do caderno fica de fora. A que não cita nenhum vai para `geral/`. Sem o nome, vale o número de processo, CPF, CNPJ ou e-mail do cliente. Quando o número está na página dele mas pode ser de outra pessoa, a fonte espera em "De qual cliente é?", na aba Caderno (`GET` e `POST /api/v1/cerebro/donos`).
- O texto da pessoa nunca é reescrito: o zylos só acrescenta fatos, e não repõe o que ela apagou ou corrigiu.
- O teto é por dia, na hora da máquina. Modelo sem preço na tabela conta 5 centavos de dólar por leitura. O que não coube fica na fila para o dia seguinte.
- `GET /api/v1/cerebro/mudancas?dias=7` lista o que o zylos escreveu, e `POST /api/v1/cerebro/mudancas/<n>/desfazer` tira.
- Com mais de uma conta na instalação, só a conta local roda sozinha e tem as conversas lidas.
- A fila, os trechos e os gastos ficam em `.zylos/escritor.db`; o ajuste, em `.zylos/escrita.json`.

## A tela (F89.8)

- Na aba Caderno, quatro botões trocam a lista: "Notas", "Buscar em tudo" (a busca única), "O que o zylos escreveu" (a semana, com desfazer, e a chave das páginas automáticas) e "Mapa".
- O mapa mostra até 1.000 páginas do cliente escolhido, as mais ligadas primeiro. A lista embaixo tem as mesmas páginas, para quem usa teclado ou leitor de tela. "Ver no mapa", numa nota, mostra o que está a até duas ligações dela.
- "Fatos e de onde vieram" mostra o trecho que prova cada fato. Os fatos marcados podem ir para uma página nova, que fica na pasta do cliente.
- "Juntar com outra página" traz a outra para dentro da aberta. A outra vai para a lixeira, e o nome dela continua valendo nas ligações. Só junta páginas do mesmo cliente.
- Juntar e separar têm "Desfazer" no aviso. Se a página mudou depois, o desfazer é recusado; use "Textos anteriores".
- Rotas: `GET /api/v1/cerebro/mapa?cliente=&centro=&passos=2` e `POST /api/v1/cerebro/paginas/<id>/{juntar,desjuntar,separar}`.

## Revisão de saúde (F89.9)

- Uma vez por semana, sem modelo e mesmo com as páginas automáticas desligadas. `POST /api/v1/cerebro/saude/revisar` revisa na hora. Só a conta local roda sozinha.
- Procura: ligação quebrada, página solta (vazia ou sem ligação nenhuma), página ou fato repetido, fato cuja origem foi apagada ou mudou, e fato com prazo que já passou.
- Conserta sozinha só o que é certo, e nunca numa nota: ligação em que mudava só espaço, traço ou ponto; página vazia que só o zylos escreveu; linha de fato copiada; fato com a origem apagada quando outra origem ainda prova o mesmo; e fato com um número que a origem não tem mais. Se a origem mudou sem trocar os números, vira dúvida: ela pode dizer o mesmo com outras palavras.
- Fato com origem válida não muda nem some. Por isso a ligação quebrada dentro de um fato vira dúvida.
- O resto vai para a lista em "O que o zylos escreveu", até 5 de cada tipo por vez. Cada item tem o conserto sugerido, quando há um, e "Está certo assim", que tira da lista para sempre.
- Todo conserto aparece nas mudanças da semana e tem "Desfazer". O que foi desfeito não é consertado de novo.
- Com as páginas automáticas ligadas, o bot escolhido também compara os fatos de cada página e aponta os que se contradizem, dentro do mesmo teto por dia e no máximo uma vez por semana em cada página. São os 60 fatos mais novos. Ele só aponta: quem tira o antigo é a pessoa.
- Rotas: `GET /api/v1/cerebro/saude` e `POST /api/v1/cerebro/saude/<chave>/{resolver,certo}`. Os dados ficam em `.zylos/escritor.db`.

## Cliente que não sai deste computador (F110.4)

- Na aba Caderno, escolha o cliente e marque **Só neste computador**. A partir daí, texto que cite o nome, um apelido, CPF, CNPJ, e-mail ou processo das notas dele não vai a nenhuma IA de fora: nem na conversa, nem no resumo, no juiz, na busca ou num ajudante.
- Quem responde é um modelo que roda no computador. Se o bot tem um de reserva (`[modelos] reserva`), ele assume sozinho. Sem nenhum, a resposta é que não pode, e nada sai.
- A conversa que citou o cliente continua fechada até o fim, mesmo nas perguntas que não dizem o nome.
- **Não cobre:** busca na internet, mensagem ou e-mail que a pessoa pede para enviar, e imagem ou texto que não traga nenhum desses dados. Um nome comum fecha também conversas que não são do cliente.
- Rotas: `GET /api/v1/cerebro/clientes` (campo `reservados`) e `POST /api/v1/cerebro/clientes/reservar` `{"cliente": "...", "reservado": true}`. A lista fica em `.zylos/reservados.json`. Se ela não puder ser lida, nenhum bot começa até ser consertada.

## Resposta que usou um texto corrigido (F110.5)

- Ao abrir uma nota que mudou, aparecem no alto as respostas que usaram o texto de antes, com a frase da resposta, a de antes e a de agora. `GET /api/v1/cerebro/paginas/<id>/respostas-antigas` devolve o mesmo.
- Compara palavras e números, sem modelo. Só entram respostas dadas depois desta versão do zylos, e só o que veio do caderno.

## Pergunta que já teve resposta (F110.6)

- Quando um bot diz que não achou um dado e a pessoa depois escreve a resposta no caderno, o zylos refaz a pergunta toda noite, só na busca, sem modelo. Se o computador fica desligado à noite, faz na primeira folga do dia.
- Se a busca deixa de achar, a aba Caderno avisa no alto, com o motivo: a nota foi apagada, mudou ou ficou atrás de outros textos. **Não perguntar mais** tira da lista.
- A nota conta como resposta se foi escrita depois da pergunta e tem pelo menos dois terços das palavras dela. São até 200 perguntas.
- Rotas: `GET /api/v1/cerebro/perguntas`, `POST /api/v1/cerebro/perguntas/rodar` e `DELETE /api/v1/cerebro/perguntas/<id>`. Ficam em `.zylos/perguntas.json`; esquecer um nome tira as que o citam. Só a conta local roda sozinha.

## Levar e esquecer (F89.11)

- Na aba Caderno, o botão "Levar e esquecer". "Baixar tudo" entrega um `.zip` com as páginas em Markdown e os anexos, nas mesmas pastas. Os textos anteriores e a lixeira não vão: para levar tudo, use a cópia de segurança.
- "Trazer de volta" põe o que falta. Página que já existe com outro texto nunca é trocada: a que chega entra ao lado, com "(importada)" no nome.
- "Esquecer um cliente ou uma pessoa" mostra antes tudo o que sai, e cada item pode ser desmarcado. Vale o nome inteiro, sem olhar acento nem maiúscula. Para nome e sobrenome que aparecem separados, escreva os dois, com vírgula.
- Sai a página que é do nome (pasta, título ou arquivo). Das outras páginas saem só as frases que o citam; linha de fato, título e linha de tabela saem inteiros. Saem também os textos anteriores, a lixeira e os anexos que só essas páginas mostravam.
- Fora do caderno: o documento que o cita sai da busca (o arquivo original da pessoa não é tocado); a lembrança sai inteira; da memória dos projetos, das conversas e do histórico das execuções terminadas saem as frases.
- Não tem "Desfazer". Os bancos são reescritos no fim, para o texto não ficar nos bytes do arquivo.
- No fim, o zylos procura o nome na pasta de dados e diz onde ele ainda está. Não mexe em `auditoria.db` e `evidencias.db`, que são assinados, e não abre `backups/` nem `espacos/`.
- Só dono e admin esquecem. Rotas: `POST /api/v1/cerebro/esquecer/previa` `{nomes}`, `POST /api/v1/cerebro/esquecer` `{nomes, manter, confirmo: true}`, `GET /api/v1/cerebro/exportar` e `POST /api/v1/cerebro/importar`.

## Anota isso (F89.12)

- **No chat, por voz (ditado) e no Telegram**: "anota aí: o alvará saiu" ou "anota no caderno que...". "Anota isso" sozinho guarda a mensagem anterior; no Telegram, vale também responder a uma mensagem com "anota isso". Nenhum modelo é chamado.
- **Na tela Caderno**: a caixa "Anotação rápida".
- **Para onde vai**: para a página citada; se só o cliente for citado, para a página "Recados" dele. O texto entra no fim, com a data, e o que já estava escrito não muda.
- **Na dúvida**, fica na caixa de entrada, no alto da lista de notas, com o motivo e os lugares possíveis: escolha um, vire nota nova ou apague.
- **Sem conexão**: a anotação feita na tela Caderno fica no aparelho e vai sozinha quando o zylos responde (na abertura, quando a rede volta e a cada 20 segundos). Chega uma vez só, mesmo se a resposta se perder. O chat e o Telegram precisam de conexão.
- **No app do celular**: a tela Caderno só deixa anotar; as páginas e a caixa de entrada ficam no PC. A anotação feita sem conexão só vai para o PC com que o celular estava pareado. Se ele for pareado com outro, ela aparece como "Escrita para outro PC", com os botões para mandar ou apagar. O celular recém-pareado só lê: para anotar, escolha na tela Celular do PC "ver, aprovar e mandar trabalho"; até lá a anotação espera no aparelho.
- **Continua sendo tarefa do bot**: "anota os erros do relatório" ou "anota isso no arquivo X".
- Rotas: `POST /api/v1/cerebro/anotar`, `GET /api/v1/cerebro/caixa`, `POST /api/v1/cerebro/caixa/<chave>`.

## Ficha do processo e do cliente (F89.10)

- **Onde abre**: na tela Caderno, em cima da nota que tem o número do processo no título, e na página do cliente. O botão "Processos" lista todos os que o zylos conhece, mesmo sem página.
- **O que mostra**: o que falta fazer, os prazos (sugerido ou conferido), as publicações novas, a fase, as partes, as peças e as conversas que citam o processo. Só lê: prazo se confere no Painel do dia.
- **De onde vem**: do que já foi lido no PJe, do Painel do dia e dos bancos de caso (`.db`) nas pastas de trabalho dos bots, direto nelas ou uma pasta abaixo. A pasta própria de um bot (`[espaco] pasta`) também entra, se estiver em `ZYLOS_PASTAS_APROVADAS`. Nada é buscado no tribunal na hora.
- **A fase** é a que o movimento mais novo prova; o movimento e a data aparecem ao lado. Confira no PJe antes de usar.
- **Segredo de justiça**: sem a liberação na aba Tokens e cofre, a ficha não mostra partes, fase nem peças.
- **Na página do cliente** entram os processos das páginas dele e os que têm parte com o mesmo nome. Estes levam o aviso "Achado pelo nome da parte", porque pode ser outra pessoa. São no máximo 20 fichas; o resto vem só com o número.
- **Mapa dos autos** (92.6): o botão no fim da ficha liga peças, pessoas e fatos do caso. Tocar num ponto abre a página de onde ele saiu, conferida pelo programa: é a página em que o trecho citado está, e não a que o bot anotou. Fato sem trecho nos autos fica fora do desenho, na lista "Fora do mapa". Ao aumentar, aparecem mais nomes. Nenhum modelo participa. Processo em segredo de justiça só abre com a liberação.
- Rotas: `GET /api/v1/cerebro/processos`, `GET /api/v1/cerebro/ficha`, `GET /api/v1/cerebro/ficha/mapa` e `GET /api/v1/cerebro/ficha/peca`, só para o dono e administradores.

## Problemas

- **A ficha diz "Ler o processo no PJe"**: ele só é conhecido pelo Diário. Peça a leitura a um bot.
- **O mapa só tem peças**: nenhum bot montou o caso deste processo com `juridico.caso`, o caso não cita o número dele, ou ficou na cópia git de uma conversa de projeto, onde o mapa não procura.
- **A ficha está atrasada**: ela mostra a data da última leitura no PJe e avisa quando chegou movimentação depois.

- **Uma anotação diz "Só neste aparelho"**: o zylos ainda não respondeu. Não limpe os dados do navegador antes disso. Ela só vai pela mesma conta que a escreveu.

- **Depois de esquecer, o nome ainda aparece num arquivo**: a tela diz qual. Conversa de projeto se apaga no projeto; execução parada à espera de resposta só é limpa depois de terminar. Termine ou cancele e esqueça de novo.
- **Voltou um nome esquecido**: ao restaurar uma cópia antiga, o zylos esquece de novo sozinho na partida seguinte. Num computador novo ele só conhece os pedidos que já estavam na cópia; o que foi pedido depois dela precisa ser pedido de novo. O mesmo vale para um `.zip` de notas trazido de volta.

- **A revisão diz que muitos originais foram apagados**: confira se a pasta dos documentos ou o banco das conversas mudou de lugar. Nada é retirado sozinho nesse caso, a não ser o fato que outra origem prova.

- **Uma nota não virou página**: veja `situacao` em `GET /api/v1/cerebro/escrita` (na fila, desistidas depois de 3 falhas, gasto de hoje). Texto com menos de 40 letras não é lido.

- **"Aviso: a resposta não diz de qual registro saiu"**: o modelo não pôs as marcas nem na segunda vez. Confira na busca da pessoa; se for sempre com o mesmo modelo, troque o modelo do bot.
- **"Aviso: confira 15: não aparece no trecho citado"**: o número pode ser conta do bot ou estar por extenso no original ("quinze"). Abra o trecho.

- **A busca diz "sem resposta de caderno"**: passou de 20 segundos. Acontece na primeira vez de um caderno grande, enquanto o índice é feito em segundo plano. Repita depois; o que já foi feito não se perde.
- **"A pergunta cita mais de um cliente"**: busque um de cada vez.
- **Um documento de cliente não aparece**: ele cita outro cliente do caderno, no texto ou no nome.
- **"A página mudou: você leu a versão X e a atual é a Y"**: outra pessoa, o zylos ou o Obsidian gravou no meio. Nada foi escrito. Leia de novo e grave.
- **Um texto foi trocado por engano**: `Cerebro::versoes` lista tudo o que a página já disse, com data e autor, e `Cerebro::voltar` traz uma versão de volta como versão nova.
- **Apareceu uma nota "(outra versão)"**: a nota foi mudada em dois lugares ao mesmo tempo. As duas ficam; junte à mão e apague a que sobrar.
- **A tela diz "Sem conexão com o zylos"**: o texto está no navegador e vai sozinho a cada 5 segundos. Não limpe os dados do navegador antes disso.
- **Uma nota foi apagada por engano**: o aviso da tela tem "Desfazer". Depois dele, `POST /api/v1/cerebro/paginas/<id>/restaurar`.
- **A página não aparece**: arquivo que não é UTF-8, nome começado por ponto e atalho são ignorados.
- **Um nome leva a duas páginas**: é de propósito. `Cerebro::resolver` devolve todas, para o zylos perguntar qual é.

## Conferir

- `cargo test -p zylos-gateway --test ficha_api` e `cargo test -p zylos-juridico-ferramentas --lib ficha`: a ficha de 3 casos fictícios bate com a base, e cada linha abre a peça.
- `cargo test -p zylos-cerebro --test caixa` e `cargo test -p zylos-gateway --lib cerebro_anotar`: os 20 recados, a queda no meio e o que conta como "anota isso".
- `cargo test -p zylos-cerebro --test esquecer` e `cargo test -p zylos-gateway --lib cerebro_esquecer`: o nome plantado em cada lugar não fica em byte nenhum.
- `cargo test -p zylos-gateway --lib cerebro_levar`: exportar e importar devolvem páginas iguais.
- `cargo test -p zylos-cerebro`: sem rede. O aceite está em `tests/aceite.rs`.
- `cargo test -p zylos-gateway --test caderno_api`: as rotas.
- `cargo test -p zylos-regua-cerebro --test escritor`: as páginas automáticas nos 42 textos da prova.
- `cargo test -p zylos-cerebro --test saude`: o aceite da revisão, com os 20 defeitos plantados.
- `cargo test -p zylos-gateway --lib cerebro_escrita`: de onde as páginas automáticas leem, e as rotas.
- `cargo test -p zylos-regua-cerebro --test busca_unica -- --nocapture`: a nota da busca única nas 120 perguntas, e a conferência das origens nelas.
- `cargo test -p zylos-agente origens`: a conferência das origens.
- `cargo run -p zylos-verification --example sentido -- pedidos <pasta>`: os pedidos da prova do segundo modelo, com 60 frases certas e 60 erradas. Com as respostas na pasta, `-- contas <pasta>` dá a nota.
- `cargo run -p zylos-verification --example valor -- pedidos <pasta>`: o mesmo para o valor que não bate, com 40 casos.
- `ZYLOS_CEREBRO_BUSCA=unica ZYLOS_BOT=<bot> ZYLOS_CEREBRO_RESPOSTAS=<arquivo> cargo run -p zylos-exemplos --example segundo_cerebro`: as 120 perguntas com modelo de verdade.
- `cargo test -p zylos-gateway --lib cerebro_busca`: todos os lugares ligados, um cliente por vez.
- `zylos-cockpit-navegador`: a jornada "caderno" escreve uma nota ligada a outra pelo teclado e abre a busca, o mapa e o que mudou.

Itens do plano cobertos aqui também: 89.13 (segundo modelo confere o sentido da frase), 89.14 (data do acontecimento e validade do fato) e 89.15 (cliente pelo número de processo, e-mail ou CPF).

## Ver também

- [Runbook: prova do segundo cérebro (F89.1)](rb-segundo-cerebro.md)
- [Runbook: memória semântica e citações (F22)](rb-zylos-memoria-semantica.md)
- [Runbook: juízes, portão de regressão, bateria, experimentos, medição de harness (zylos)](rb-zylos-avaliacao-juizes.md)
