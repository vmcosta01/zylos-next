# Memória e medição (F39, grupo D)

## F39.61 Tipo e confiança de cada memória

Para quem usa o zylos-next, as memórias agora recebem um tipo e uma nota de confiança automaticamente, o que ajuda o sistema a lembrar o que realmente importa para você primeiro.

No código, o classificador por regras está em `crates/zylos-evolucao/src/tipo_memoria.rs`. Ele entende português do Brasil e inglês e separa as frases em seis tipos: preferência, decisão, correção, descoberta, problema e fato. O arquivo `memoria.rs` grava essas memórias no formato `- [tipo 0.NN] texto (data)`. Na hora de montar o prompt, preferências e decisões entram antes das outras. O formato antigo, sem a nota de confiança (`- [tipo]`), continua sendo lido normalmente.

Para testar, rode o conjunto de testes do crate `zylos-evolucao`. São 100 frases de teste e o classificador precisa acertar no mínimo 90% delas.

O limite honesto é que esse classificador usa apenas regras fixas, não um modelo de linguagem. Frases muito ambíguas ou fora do padrão podem ser classificadas de forma errada.

## F39.62 Grafo de fatos com tempo

Quem usa o sistema passa a ter um histórico confiável dos fatos, onde é possível perguntar "o que era verdade naquele momento?" e receber a resposta correta.

O código está na crate `zylos-fatos`, arquivo `grafo.rs`. O grafo usa SQLite com o modo WAL ativado. A função `afirmar` é idempotente, ou seja, repetir o mesmo fato não cria duplicatas, e só existe um valor ativo por combinação de sujeito e predicado. A consulta `em(as_of)` responde qual era o estado verdadeiro em um instante específico. A função `expirar_escopo` fecha fatos ligados a um arquivo quando o commit muda. O teste automatizado verifica o funcionamento com quatro conexões concorrentes ao mesmo tempo.

Para rodar os testes, execute `cargo test -p zylos-fatos`.

O limite honesto é que este grafo ainda não está ligado ao laço principal do agente. Ele funciona como a base de dados pronta para uso futuro.

## F39.16 Perfil do usuário com origem

Para quem usa, o zylos-next agora constrói um perfil do usuário sabendo exatamente de onde tirou cada informação, evitando inventar detalhes ou guardar coisas que não devia.

O código fica em `zylos-fatos/src/perfil.rs`, usando a tabela `perfil_fato`. Cada fato aponta para a execução e o passo exato que o gerou, conferidos contra o rastro do sistema. O curador tem permissão apenas para adicionar, atualizar ou descartar fatos, tudo validado num JSON verificado. Segredos e senhas são recusados automaticamente, e o histórico de mudanças é guardado.

A avaliação foi feita com 20 conversas sintéticas. O perfil acerta 19 delas, enquanto uma busca crua por palavras acerta zero. Para reproduzir, rode `cargo test -p zylos-fatos --test avaliacao_perfil -- --nocapture`.

O limite honesto é que a avaliação usa apenas conversas sintéticas. A ligação real com o curador (tarefa 32.6) e o rastro de produção (tarefas 14.5 e 14.6) ficará para a próxima etapa.

## F39.4 Ginásio de memória

Quem usa não percebe diretamente, mas o sistema treina suas políticas de memória num ambiente controlado para não apagar coisas importantes por engano nem gastar espaço à toa.

O código está na crate `zylos-memgym`. Os cenários são determinísticos, sem usar modelos de linguagem nem rede. Eles testam: um fato antigo que sobrevive à poda, uma preferência escondida no meio de ruído, uma descoberta que vira habilidade, a palavra "log" que não confunde com "login", um valor que mudou de estado e a paridade exata depois de salvar e carregar. Os guardrails rejeitam qualquer candidato que pode o que não devia, quebra a paridade ou gasta mais de 1,5 vezes os tokens do padrão. Em caso de empate, o padrão é mantido.

Para rodar, use `cargo run -p zylos-memgym -- sweep`. O resultado vai para `target/memgym/sweep-summary.json`. No primeiro resultado, a nota do padrão foi 0,90 e o melhor candidato alcançou 0,947 reduzindo o `limite_prompt`.

O limite honesto é que o ginásio simula a política da tarefa 34.20 com um modelo próprio de memória. Os números servem para orientar escolhas, não substituem a medição em uso real.

## F39.45 Tokens e custo reais de sessão completa

Para quem usa, isso garante que as medições de custo e consumo de tokens do sistema sejam reais e precisas, sem estimativas inventadas.

O código está na crate `zylos-medicao`, nos arquivos `sessao.rs` e `recall.rs`. O comando é `zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8]`. O sistema lê o campo `usage` devolvido pelo provedor e nunca estima valores. Ele compara o braço "puro" com o zylos por tarefa. O recall é medido por fronteira de palavra, então "log" não pontua dentro de "login". Se um modelo não tiver preço cadastrado, aparece como "sem preço". Tarefas que só têm um dos braços ficam de fora da comparação. Tarefa que algum lado errou (acerto abaixo do limiar) aparece na tabela e numa lista à parte, mas não entra nos totais.

Para testar, prepare um arquivo JSONL de entrada e rode o comando acima.

O limite honesto é que as rodadas reais precisam do noturno executando no PC para gerar os dados completos.

## F39.46 Portão de desempenho com estatística

Quem contribui com o código tem a garantia de que nenhuma mudança deixa o sistema mais lento sem que isso seja detectado e bloqueado automaticamente.

O código está na crate `zylos-medicao`, em `estatistica.rs` e `portao.rs`. O comando é `zylos-medicao portao julgar --atual A.json --baseline B.json`. O portão falha se não houver baseline ou se a baseline for de outra classe de máquina. Amostras instáveis são rejeitadas usando MAD ou IQR. Qualquer regressão acima de 5% causa falha. Benchmarks que somem ou que não têm baseline também falham. Se o benchmark for BM25, a frase sobre BM25 sem embeddings aparece no relatório.

Para testar, gere os arquivos de baseline e atual, e rode o comando de julgamento.

O limite honesto é que cada máquina precisa gerar sua própria baseline localmente para que a comparação faça sentido.

## F39.65 Cache dos modelos do RAG

Para quem usa ou instala, o download dos modelos locais agora não falha mais por causa de arquivos corrompidos ou incompletos deixados para trás.

O código está em `zylos-rag/src/cache_modelos.rs`. O sistema detecta o cache "esqueleto", que são arquivos vazios ou truncados. O processo de download apaga apenas esses arquivos ruins e os temporários, baixando tudo de novo. O CI falha se, após o download, a pasta não estiver completa. Isso é verificado no passo "Cache de modelos completo" dentro do job "RAG com modelo local".

Para testar, observe o comportamento do pipeline de CI no job mencionado ou force um download local interrompido.

O limite honesto é que essa rotina confere apenas o tamanho dos arquivos. A validação criptográfica via SHA-256 continua sendo feita somente no momento em que o modelo é carregado.

## F39.84 Ensaio antes da noite paga

Quem desenvolve ganha confiança de que o sistema sabe lidar com falhas de provedor e retomadas antes de gastar dinheiro real com APIs durante os testes noturnos.

O código está em `examples/tests/ensaio.rs` e no passo "Ensaio sem rede (F39.84)" dentro do arquivo `noturno.yml`, rodando antes do bot de teste. Um cérebro falso percorre cenários de falha do provedor, checkpoint e retomada, edição de plano, espera estruturada e bloqueio em trabalho pousado. O teste se recusa a rodar se encontrar alguma chave de API real no ambiente, mostrando apenas os nomes das variáveis por segurança.

Para rodar, use `cargo test -p zylos-exemplos --test ensaio`.

O limite honesto é que o cérebro falso simula o comportamento, mas não substitui a integração real com o provedor pago.

## Como foi feito

Cada item desta documentação foi escrito pelo GPTAstra numa conversa nova e isolada. Em seguida, o texto foi revisado pelo Opus 5.5, que é um modelo diferente, para evitar vieses repetidos. As correções apontadas foram aplicadas e o texto passou por uma segunda revisão antes de seguir para a próxima etapa.