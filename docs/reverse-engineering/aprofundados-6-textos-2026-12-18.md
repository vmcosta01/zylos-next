# F71 — seis textos analisados a fundo (2026-12-18)

Este relatório resume a leitura dos seis materiais da fase F71 e o que deles entra no plano do zylos. Todos os seis tiveram veredito **garimpar**: vale a ideia, não o pacote. Aqui vai o resumo público de cada análise; os itens completos estão na seção F71 do `docs/PLANO-100.md`.

## 1. beads — recuperação pós-compactação

- **Link público:** https://dev.to/jeremy_longshore/building-post-compaction-recovery-for-ai-agent-workflows-with-beads-207l
- **Licença:** o artigo não menciona licença; o repositório https://github.com/steveyegge/beads é MIT (arquivo `LICENSE`). O plano reimplementa as ideias em Rust e, se copiar algum trecho, mantém o aviso de copyright MIT.
- **O que é:** artigo sobre recuperação de contexto depois de compactar a conversa de um agente. Em vez de guardar tudo em git, o artigo descreve um comando único que detecta o estado do projeto e injeta um envelope de recuperação no arranque de uma sessão nova. Os números do artigo (245 tarefas, 207 concluídas, 5–10 min de recuperação caindo para menos de 30 s) são de uso pessoal, sem linha de base e sem medição independente.
- **O que o zylos aproveita:**
 - 71.1 Envelope de recuperação no arranque (P0)
 - 71.2 Mostrar a recuperação no gateway e no /estado (P1)
 - 71.3 Recuperação nunca derruba o host: envelope vazio em erro e três estados distintos — sem dados, memória indisponível, timeout (P0)
 - 71.4 Orçamento de injeção com banner do que foi elidido (P1)
 - 71.5 Timeout na leitura de memória, com mensagem própria (P1)
 - 71.6 Precedência fixa dos dados essenciais (P2)
 - 71.7 Compactação reversível: dry-run, abortar se não encolhe, snapshot antes de sobrescrever (P1)
 - 71.8 Higiene na chamada do modelo: retry só para 429/5xx/timeout (P2)
 - 71.9 Desfecho como enum e código estável, sem casar texto de mensagem (P1)
 - 71.10 Detector de travado versus ocupado (P2)
 - 71.11 Teste duro de recuperação pós-compactação (P1)
 - 71.12 Regra de licença antes de copiar (P2)
- **O que já existe no zylos:** compactação com modelo barato e corte só quando não dá para compactar; guardar o original e recuperar sem perda por marcador; arquivo de contexto com recuperação por faixa; fidelidade com teto e piso; estado compactado determinístico sem modelo (peça pronta, desligada por padrão); bateria adversarial de compactação; persistência com checkpoint por passo. O que não existe é o disparo automático: não há evidência de gancho de recuperação no arranque de execução.
- **Deixado de lado:** toda a infraestrutura em git descrita no artigo (ramal de sincronização, quatro ganchos, driver de merge) e o banco local como fonte de verdade — o runtime já persiste execução em SQLite com checkpoint por passo. Também deixamos de lado os números do artigo como evidência e o backend de banco versionado: o artigo é anterior à troca de backend que o próprio repositório já fez, e o endereçamento do repositório diverge entre artigo e README.

## 2. G-Eval — LLM como juiz com passos gerados

- **Link público:** https://arxiv.org/abs/2303.16634
- **Licença:** o texto do paper vem marcado como CC BY-NC-ND 4.0 (não comercial, sem derivados). O código em https://github.com/nlpyang/geval é MIT (arquivo `LICENSE`). Na prática: nada de copiar, nem os prompts do apêndice — só reimplementar a ideia em Rust.
- **O que é:** método de avaliação de texto gerado usando LLM como juiz, com três peças: prompt fixo de tarefa mais critérios com escala ancorada em rubrica publicada, geração automática dos passos de avaliação, e nota derivada da distribuição de probabilidade dos tokens de saída. O paper reporta SummEval bem acima de métricas base (0,514 de G-Eval-4 contra 0,205 de ROUGE-2 AVG no caso citado). O repositório oficial implementa média simples no lugar da fórmula do paper e diverge do paper em temperatura e em nomes de flag.
- **O que o zylos aproveita:**
 - 71.13 Passos de avaliação gerados antes da nota (P0)
 - 71.14 Nota contínua por amostragem, só no caminho offline (P1)
 - 71.15 Prompt de juiz em três blocos com escala explícita no tipo (P0)
 - 71.16 Harness de meta-avaliação do juiz, com correlação contra rótulo humano (P1)
 - 71.17 Medir viés do juiz a favor de texto de LLM (P1)
 - 71.43 Checklist anti-Geval no parse do juiz (P1)
- **O que já existe no zylos:** painel adversarial com deliberação de vários juízes e auditoria dupla; juiz no caminho do agente, incluindo condição de término; juiz por subagente que só pode negar; trait de avaliador com portão tipado e repetição pass ao quadrado; avaliador indisponível que não conta como reprovação. O painel do zylos é estritamente mais rico que o juiz único do paper. Ressalva registrada: o README de verificação marca o juiz multi-estratégia como parcial, sem integração real com modelo.
- **Deixado de lado:** amostragem de 20 chamadas no caminho quente do juiz de objetivo — multiplicaria latência e custo sem ganho, então fica só no caminho offline (avaliação, regressão, evolução). O repositório também não entra como base de código: média no lugar da fórmula, temperatura diferente da do paper, flag documentada que não existe no parser de argumentos e descarte de instância sem rastro identificável. Vale como desenho e como contra-exemplo.

## 3. RLM — modelo recursivo para contexto longo

- **Link público:** https://arxiv.org/abs/2512.24601
- **Licença:** o paper é CC BY 4.0 e o código em https://github.com/alexzhang13/rlm é MIT (arquivo `LICENSE`); o item 71.18 garante a atribuição ao portar qualquer trecho.
- **O que é:** padrão de inferência em que o contexto de trabalho não entra no histórico do modelo raiz. O contexto vive como variável num ambiente persistente; o raiz recebe só metadados (tamanho, prefixo, recorte) e interage escrevendo código que chama sub-chamadas recursivamente, até marcar uma variável de resposta final. O paper reporta ganho mediano de +26% sobre compactação, +130% sobre agente com sub-chamadas e +13% sobre agente de terminal comparável, escalando para além de 10M de tokens.
- **O que o zylos aproveita:**
 - 71.18 Atribuição ao reaproveitar o rlm (P2)
 - 71.19 Compactar histórico do subagente (P1)
 - 71.20 Delegar contexto grande por metadados, com leitura sob demanda (P2)
 - 71.21 Lote de chamadas de modelo dentro do agente (P2)
 - 71.44 Orçamento por subagente: custo em dinheiro, tokens acumulados, erros consecutivos (P1)
 - 71.45 Protocolo de finalização estruturado do subagente (P1)
- **O que já existe no zylos:** subagentes com delegação e profundidade limitada; isolamento por repositório git separado; verificação por subagente só com leitura; paralelismo configurável; recorte de documento no RAG; sandbox com contenção de execução. Não há evidência de orçamento de custo por subagente, de compactação de histórico em subagente nem de canal estruturado de resultado.
- **Deixado de lado:** o REPL recursivo completo, com ambiente de execução persistente, roteamento por socket e variável de resposta final. É grande e só se justifica se tarefa de contexto gigantesco virar prioridade de produto — o que vale trazer agora são os guard-rails e a finalização estruturada. Também ficou de fora o pipeline de treinamento do repositório, fora do escopo desta fase.

## 4. Combee — agregação de reflexões em lote grande

- **Link público:** https://arxiv.org/abs/2604.04247
- **Licença:** o artigo é CC BY 4.0, dá para reusar texto e ideias com atribuição. Não há código: o material só diz que o código seria liberado na publicação, sem endereço e sem licença. Tudo aqui é reimplementação partindo da ideia.
- **O que é:** camada opcional entre a reflexão e a atualização de contexto em laços de evoluir-aprender. Troca uma chamada única de agregação das reflexões por um pipeline de varredura em mini-lotes, embaralhamento com duplicação e controle dinâmico de tamanho de lote. O alvo é a perda por compressão quando o lote cresce: no caso medido, a queda vai de 87,0% para 72,5% ao passar de 1 para 100 itens no lote, e Combee com lote de 40 chega a 65,8 contra 58,1 do baseline, com doze vezes menos tempo.
- **O que o zylos aproveita:**
 - 71.22 Agregação em varredura no laço de evolução, em duas camadas (P1)
 - 71.23 Embaralhamento com duplicação dois, antes de fatiar (P0)
 - 71.24 Controlador de lote por plateau de latência (P2)
 - 71.25 Medir cobertura e especificidade das mudanças, não só acurácia (P1)
 - 71.26 Segunda passada para reflexões raras e contraditórias (P2)
- **O que já existe no zylos:** laço de aprendizado com revisão e curadoria e uma porta única de proposta; modo paralelo e sequencial já implementados; banco de medição determinístico sem rede e sem modelo; limite de chamadas paralelas com semáforo; otimizador de prompt por critério. O "playbook" do zylos é outra coisa: fluxo de resposta a incidente, não playbook de contexto.
- **Deixado de lado:** o controlador de tamanho de lote, até ter medição própria de latência por estágio, porque o risco dele está nos parâmetros de limiar e na grade, não no código. A defesa contra diluição e contradição fica como pesquisa própria: o próprio paper lista essas duas falhas e não as resolve, então não há linha de base. Também não tratamos nenhum framework de contexto citado no paper como dependência: ele valida só dois.

## 5. WikiSkill — destilar a execução em wiki e skills

- **Link público:** https://arxiv.org/abs/2608.27454
- **Licença:** o artigo é CC BY 4.0, o que permite reproduzir trechos e prompts com atribuição. Não há repositório nem código no material, então nada entra no manifesto de dependências. Se algum prompt for copiado literalmente, a origem fica marcada no comentário do módulo.
- **O que é:** agente que destila a própria execução em conhecimento persistente. Três camadas: traços brutos imutáveis, uma wiki de páginas de padrão (problema, causa raiz, correção) com índice e log de evolução, e skills versionadas com arquivo de propósito que volta aos padrões que as motivaram. Um portão só aceita proposta de skill se ela superar a melhor marcação anterior, e grava o diff, a nota e o veredito numa trilha de impacto que nunca é revertida.
- **O que o zylos aproveita:**
 - 71.27 Ler o portão e o laço da wiki antes de propor qualquer coisa (P0)
 - 71.28 Patch incremental na wiki: acrescentar, substituir, inserir depois, com alvo validado (P1)
 - 71.29 Índice de padrões na wiki, uma linha por padrão (P1)
 - 71.30 Proveniência da skill: quais padrões a motivaram (P1)
 - 71.31 Amostragem estratificada de traços: até 8 por iteração, no máximo 5 falhas e 3 acertos (P1)
 - 71.32 Propositor ReAct com leitura sob demanda (P2)
 - 71.33 Portão medido contra o conjunto vazio (P1)
 - 71.34 Atribuição de prompt copiado (P2)
- **O que já existe no zylos:** as mesmas camadas (bruto, wiki, memória, skills, arquivo) num repositório com commit por mudança; a wiki fora do prompt do executor, de propósito; a trilha de impacto já garimpada do próprio trabalho, com citação explícita ao paper no código do portão; a mesma convenção de pasta de skill com cabeçalho; pauta de falhas por skill com teto diário; avaliação por juiz para gating. Não há evidência, ainda, de índice de padrões, de arquivo de propósito nem de amostragem estratificada — e falta confirmar no código se o portão compara notas e se reverte a versão anterior.
- **Deixado de lado:** o proposer ReAct multi-turno com orçamento de ferramenta, porque é o item caro e só fecha depois do portão e do laço lidos. Ficou também fora a rigidez total do critério de aceite: o próprio paper reconhece que ele descarta propostas neutras que destravam ganho só depois — vale decidir se o runtime quer a mesma rigidez. E ficou de fora poda automática da wiki, que o paper não resolve: o curador do zylos arquiva em vez de apagar.

## 6. Execution lineage — DAG com identidade de execução

- **Link público:** https://arxiv.org/abs/2605.06365
- **Licença:** não dá para afirmar. O pacote traz só o texto do artigo, sem código, sem repositório e sem licença de conteúdo declarada; o cabeçalho do download traz licença de submissão, não de conteúdo. Consequência prática, e essa é a nossa leitura: extraímos conceito e mecanismo, código próprio escrito do zero, e não copiamos nem parafraseamos trechos para o repositório.
- **O que é:** proposta de trocar o estado implícito na conversa por workflow como grafo dirigido, em que cada nó declara a superfície de entrada e só consome artefatos explicitamente produzidos pelos predecessores. Cada nó tem identidade de execução por hash da especificação, das entradas resolvidas e dos predecessores, e estado local tipado em três classes. Na medição, o grafo isolou um ramo não relacionado com churn zero e usou cerca de 30 vezes menos entrada e 4 vezes menos tempo; mas, na edição de artefato intermediário, a implementação sequencial foi cerca de 1,9 a 2,4 vezes mais lenta que o laço (73,6 s vs 38,7 s/31,1 s).
- **O que o zylos aproveita:**
 - 71.35 Identidade de execução do nó (P0)
 - 71.36 Saída canônica por nó, marcando o artefato autoritativo (P0)
 - 71.37 Estado local do nó em três classes: contexto imutável, artefato de upstream imutável, artefato local mutável (P1)
 - 71.38 Invalidação por descendência e ramos em paralelo desde o primeiro dia (P1)
 - 71.39 Métricas de maintained-state no portão: preservação, churn, contaminação, consistência entre artefatos (P1)
 - 71.40 Dependência por entrada real, não por nome (P2)
 - 71.41 Regra de uso do material do paper (P2)
 - 71.42 Checar o diff do assimilator, que hoje reexecuta tudo no caminho de diff (P2)
- **O que já existe no zylos:** nós de grafo e prontidão vindos do grafo de fluxo; versãoável de fluxo convertido em DAG; aceite de DAG completo com dependências explícitas no despacho; recusa com erro claro quando o DAG não pode rodar; validação de dependências acíclicas; identidade determinística por hash de módulo e argumentos, com replay; replay por offset em persistência de eventos e requisição idempotente; harness hermético que roda casos com respostas gravadas, sem chave e sem rede, boa base para as métricas novas; artefatos tipados. Não há evidência de separação imutável e mutável de estado de nó, de invalidação por descendência nem de saída canônica autoritativa.
- **Deixado de lado:** dependência por entrada real em vez de nome, até aparecer aliasing real em produção — é o item de maior migração. Também deixamos de fora tratar o paper como implementação: a comparação é a nível de sistema e não tem prompt equivalente entre condições, com duas tarefas, um domínio, três repetições e uma família de modelo, tudo declarado como limitação pelo próprio trabalho. O contra-resultado entrou como requisito, não como surpresa: paralelizar ramos independentes desde o dia um.

## Método

- **Texto completo lido.** Os seis materiais foram lidos inteiros, artigo por artigo e pacote por pacote. Onde o pacote veio parcial (figuras ausentes), isso está registrado na análise em vez de suposto.
- **Código oficial lido por clone raso** nos três casos em que havia repositório: beads, geval e rlm. Clone raso serve para ler desenho e checar licença; nenhum desses repositórios virou base de código no zylos.
- **Comparação com o master 1d1a44d9** do branch principal. Toda afirmação do tipo "já existe no zylos" vem de arquivo e linha localizados nessa revisão. Onde a conclusão veio só de busca por termo, o relatório marca como evidência fraca: ausência de ocorrência não prova ausência de recurso.
- **Escrita e revisão cruzadas.** Cada análise foi escrita por um modelo e revisada por outro. No beads, a escrita foi do GPT-6 Astra e a revisão do Nemotron 3.5 Super VL com Claude Opus 5.5; no G-Eval e na WikiSkill, escrita do GPT-6 Astra e revisão do Claude Opus 5.5; no RLM, escrita do Qwen4 35B e revisão do Nemotron 3.5 Super VL com Claude Opus 5.5; no Combee, escrita do GPT-6 Astra e revisão do Nemotron 3.5 Super VL com Claude Opus 5.5; no execution lineage, escrita do GPT-6 Astra e revisão só do Claude Opus 5.5. As correções de revisão estão no corpo de cada análise, incluindo licença corrigida, números de tabela repostos e afirmações retiradas por falta de base.
- **Números:** todos os percentuais e durações citados aqui vêm das fontes analisadas, não de medição própria. Os itens do plano trazem prioridade e esforço estimados pela equipe, marcados como estimativa.