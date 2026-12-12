# context-mode por completo: o que ainda falta no zylos depois da F44

Data: 2026-12-12. Repositório: mksglu/context-mode @714a05e (v2.2.14, licença Elastic-2.0: só ideias, reescritas em Rust, nada de código copiado).

## O que mudou desde a primeira análise

A análise de 09/12 (F44, 12 itens aprovados) leu só o miolo do programa: busca, fatiamento, compactação, ganchos e sandbox. Desta vez li o resto do repositório, que é mais da metade:

- as 27 decisões de arquitetura (ADRs), a especificação técnica e os 19 documentos de módulo;
- o código de operação: doutor, cura do banco, escrita de configuração de outros programas, troca e remoção de versão;
- o processo: triagem automática de issues, fechamento por release, portão de CI, release, rollback;
- as medições: nota de economia, replay de sessões, A/B com modelo real, teste de compactação difícil, cache de prompt, custo dos ganchos;
- as 33 mudanças de código entre 09/12 e hoje.

Revisão: Opus 5.5 na GhostCLI (15 apontamentos; aplicados: 2 itens fundidos em itens existentes, 2 cortados, dias corrigidos, jargão trocado).

Método: 6 pacotes de código (de 220 a 470 KB), cada um lido pelo GLM-5.3 numa conversa nova da GhostCLI, com o relatório da F44 e o índice do plano junto, para separar o que é novo. Os achados (cerca de 100) foram conferidos por busca no código do context-mode e no master do zylos (0cea186). Pacotes de leitura guardados na pasta do projeto (fora do repositório).

## O que cortei porque o zylos já tem

| Ideia do context-mode | No zylos |
| --- | --- |
| Bloquear endereço interno e redirecionamento perigoso na rede | `zylos-ferramentas/src/http.rs` (resolve o IP uma vez, redirecionamento desligado) |
| Limpar o ambiente do processo filho (ex.: `NODE_OPTIONS`) | sandbox nativo usa `env_clear` (Linux, macOS, Windows) |
| Analisador de comando de shell sem expressão regular | `zylos-risco-comando` (34.1, porte do jcode) |
| Banco gravado por versão mais nova é recusado | `zylos-migracoes` (`MaisNovo`) |
| Matar a árvore de processos no Windows | `zylos-daemon/src/supervisor.rs` (`taskkill`) |
| Gancho que reescreve comando passa de novo pela segurança | ganchos rodam antes da governança (`zylos-agente/src/ganchos.rs`) |
| 0 testes rodados conta como falha | 54.13 (ZERO-RUN) |
| CI verde só do commit exato | 54.13 |
| Fatia de teste selada, várias variantes, anti-sorte | 44.12, 36.1-36.3 |
| Desinstalar sem apagar config do usuário | F39.55 (a parte de escrita segura vai no 57.1) |

## Achado importante: a compactação deles piorou a memória

O próprio context-mode registrou um teste em que o modelo lê um arquivo com valores únicos, o arquivo é apagado, a conversa é compactada e depois se pergunta o valor. Sem o context-mode o modelo acertou 26 de 36 (72%). Com ele, 2 de 36 (6%), porque o resumo pós-compactação saiu sem as fontes e a busca procurou no lugar errado (`e2e/live/compact-hard/PREREG.md`). Os itens 44.5 e 44.6 da F44 copiam essa parte. Por isso o 57.7 coloca esse teste como condição de aceite antes de ligar 44.5, 44.6 e 56.4.

## Proposta F57: 16 itens

Prioridade: P1 = importante, P2 = depois. Nenhum P0.

### Bloco A. Instalar e consertar sem estragar nada

| Item | O que fazer | Por que | De onde | Prioridade | Dias |
| --- | --- | --- | --- | --- | --- |
| 57.1 | **Escrita segura em arquivos de outros programas** (config do Claude Code, Codex, Zed, VS Code). (a) Grava numa cópia temporária ao lado e troca de uma vez; no Windows, se o arquivo estiver preso por antivírus ou indexador, tenta de novo algumas vezes e, se não der, diz qual programa fechar. (b) Guarda o original antes e o devolve se algo falhar; se nem isso der, diz onde o original ficou. (c) Mantém os caracteres invisíveis que o Windows/PowerShell põe no arquivo (a marca de início de texto e o jeito de quebrar linha); hoje o leitor de JSON do Rust falha com eles. (d) Muda só a linha da configuração pedida: os comentários e as outras partes do arquivo do usuário não mudam em nada. (e) Relê o arquivo e confere que a mudança entrou | Hoje cada parte do zylos que se inscreve em outro programa (27.2, 27.27, 37.3, 39.55) escreve do seu jeito; um arquivo meio gravado ou sem os comentários do usuário é o motivo nº 1 de raiva com instaladores | `ops/atomic-file.ts`, `host-write.ts`, `host-text.ts`, `host-config.ts` | P1 | 5 |
| 57.2 | **O doutor confere e cura os bancos do zylos.** Roda `PRAGMA integrity_check` em cada banco. Se falhar e nenhum outro processo estiver usando: copia com `VACUUM INTO`, refaz os índices, confere a cópia, apaga `-wal`/`-shm` antigos antes de trocar (senão o SQLite reaplica lixo). Se não der, renomeia para `.<data>.bak` e recria. Banco sumido com `-wal` sobrando: move tudo para `orfao-<data>/` sem apagar nada. Só o doutor conserta; o programa em uso só avisa "rode zylos doutor" | O zylos tem muitos bancos SQLite e hoje nenhum tem conferência de integridade (busca no master: 0 usos de `integrity_check`); o 18.4 faz cópia, não cura | `ops/db-heal.ts`, `doctor-db.ts`, ADR-0010 | P1 | 3 |
| 57.3 | **Troca de versão que sobrevive a queda no meio (amplia o 20.6).** Ponteiro `atual` para a versão (link no Linux/macOS, junção no Windows) trocado em duas renomeações; se a troca anterior parou no meio, a próxima arruma antes de começar. Guarda a versão anterior; voltar é a mesma troca ao contrário. Confere os arquivos instalados contra a lista de hashes (contagem igual, link simbólico = falha). E o doutor avisa versão atrasada: compara com a última publicada no mesmo canal como número; sem internet, olha as tags do git; atrasado é aviso com o comando de atualizar, nunca erro | O 20.6 troca o binário com backup, mas não trata a queda entre os dois passos | `ops/plugin-swap.ts`, `verify-sums.ts`, `doctor-env.ts` | P2 | 3 |
| 57.4 | **Remoção limpa e versão antiga achada (amplia 18.7 e F39.55).** (a) Mais um jeito de desligar o daemon do 18.7: um marcador em disco; ele termina a resposta em curso e sai. (b) Só apaga pasta que provadamente é do zylos. (c) Uma varredura só de leitura lista restos de instalações antigas (ganchos, entradas MCP, pastas) com arquivo e motivo; resto que não atrapalha é aviso, não falha | Prepara a 2.0 (26.9) e os mods (F41) sem quebrar quem já usa | `ops/uninstall.ts`, `detect-v1.ts` | P2 | 2 |

### Bloco B. O doutor prova o que diz

| Item | O que fazer | Por que | De onde | Prioridade | Dias |
| --- | --- | --- | --- | --- | --- |
| 57.5 | **Prova de que cada gancho roda e quanto custa.** O doutor roda o gancho com um pedido de exemplo gravado, numa pasta pessoal temporária (nada toca os dados reais), confere o formato da resposta e mede o custo descontando o tempo de abrir um processo vazio (3 a 9 pares, limite = maior entre 40 ms e metade do tempo do processo vazio). Índice vazio aparece como vazio, nunca como "ok" | Doutor que diz "ok" com o sistema quebrado é pior que nenhum; e um gancho de 50 ms em toda chamada come a economia | `ops/doctor-hook.ts`, ADR-0010 | P2 | 2 |
| 57.6 | **Relatório de problema pronto e sem dados pessoais.** Quando o doutor acha falha, grava um relatório no formato de issue do repositório: lista fixa de campos com tipo (número, versão, data...); valor que não passa no tipo vira `<invalido>` inteiro; caminho de pasta vira só "tem espaço / tem acento / tamanho"; segredo mascarado; até 4 KB; um código curto tirado do erro, para saber se dois relatos são do mesmo defeito. Mostra o comando pronto; nada é enviado sem o Victor apertar | Quando o próprio zylos abrir issues sobre si (laço noturno, 43.1), o repositório é público: o relatório não pode levar caminho do PC, nome de usuário nem chave, por construção e não por cuidado | ADR-0014, `ops/doctor-issue.ts` | P2 | 2 |

### Bloco C. Contexto e memória (complementa a F44)

| Item | O que fazer | Por que | De onde | Prioridade | Dias |
| --- | --- | --- | --- | --- | --- |
| 57.7 | **Teste duro de compactação como condição para ligar 44.5, 44.6 e 56.4.** Arquivo gerado com semente fixa e valores que aparecem uma vez só; o modelo lê, o arquivo é apagado, a conversa é compactada, pergunta-se o valor; nota por igualdade exata. Duas pontas: zylos sem a mudança e com ela. A regra do teste é escrita e gravada antes de rodar. Só liga se a mudança não piorar | O context-mode caiu de 72% para 6% exatamente nisso; sem este teste o zylos pode repetir o erro achando que ganhou | `e2e/live/compact-hard/` | P1 | 2 |
| 57.8 | **Limpeza do índice de busca da 44.1.** Cada fonte guarda quando foi usada pela última vez (cada acerto de busca renova); fonte de execução ainda viva nunca é apagada; teto de 500 MB por projeto, apagando o menos usado; projeto inteiro só sai se ninguém usa e está parado há mais de 14 dias, conferindo isso dentro da mesma transação do apagar; banco com defeito é pulado, nunca apagado; id de execução desconhecido devolve vazio, nunca "a última execução" | Sem isso o índice da 44.1 cresce sem freio, e o atalho "última sessão" já vazou dados de uma sessão para outra no context-mode | `store/cleanup.ts`, `02-store.md` | P1 | 2 |
| 57.9 | **Ler de volta uma saída guardada, inteira e em ordem.** Quando o modelo pede uma saída guardada sem palavras de busca, recebe páginas em ordem com "bytes a-b de N" e "mais: a partir de b"; juntas, as páginas são exatamente o texto original (teste automático). Ler mais da metade marca a "aposta perdida" (44.8). Também um comando `zylos contexto ler <id> [a partir de]` para subagentes e agentes externos que só têm terminal | No context-mode isso levou um documento de 24,5 KB de 113 chamadas para 2 | `tools/search.ts`, ADR-0009 §8.1 | P1 | 2 |
| 57.10 | **Decisão reconhecida pela forma, não por palavras.** Só conta como decisão: a resposta a uma pergunta de múltipla escolha feita ao Victor, ou ele repetir no pedido seguinte uma das opções oferecidas (o texto da opção, "1.", "A)"). Nada de lista de palavras como "decidi" (só funciona num idioma). Cada decisão guarda de onde veio e entra no estado pós-compactação (44.5) e na memória | O zylos fala português; um detector por palavras em inglês erraria tudo | ADR-0009 §8.2 | P2 | 2 |
| 57.11 | **Cache de prompt que não quebra (travas para o 37.7 e o F39.19).** (a) Lista de ferramentas e instruções idênticas byte a byte entre inícios (teste: 5 inícios, mesmos bytes); (b) um portão de CI recusa data, caminho da máquina ou outro valor variável no texto fixo enviado ao modelo, conferindo o texto já montado, não o arquivo fonte; (c) o bloco de estado pós-compactação é calculado uma vez por turno; (d) medição: "prefixo reescrito" = (criação + leitura de cache da chamada anterior) − leitura de cache da atual, quebra se passar de 1.024 tokens, a primeira chamada depois de compactar não conta. A medição usa os registros de execuções que já acontecem, sem gastar modelo a mais. Aceite: acerto de cache ≥ o do master − 2 pontos e, entre duas conversas novas seguidas, ≥ 90% reaproveitado | Cache é dinheiro direto. No context-mode: 96,6% de acerto contra 90,6% sem ele, 0 quebras em 8.786 turnos. O 37.7 só manda medir a taxa | ADR-0021, `bench/cache/` | P1 | 3 |

### Bloco D. Medir economia sem se enganar

| Item | O que fazer | Por que | De onde | Prioridade | Dias |
| --- | --- | --- | --- | --- | --- |
| 57.12 | **Uma nota de economia com travas.** (M1) Reprocessar execuções já gravadas do zylos, sem gastar modelo, com a regra nova: só saídas acima de 4 KB, em faixas (4-16 KB, 16-64 KB, >64 KB), e uma coluna "custo de reler" quando cortar obriga o modelo a pedir de novo. (M2) Com modelo real, zylos com e sem a mudança. Travas: nenhuma tarefa pode passar a falhar; saídas pequenas não podem piorar mais de 1%; tokens das tarefas pequenas ≤ 102% do antes; tarefa que falha conta economia zero ou negativa. Os scripts da nota ficam travados por hash; linhas negativas continuam na tabela | É a régua da F44, F52 e 56.4. Sem travas, "economia" pode vir de jogar fora informação. No context-mode: M1 94,2%, M2 84,0% | `bench/saving-score.mjs`, `bench/replay.mjs`, `bench/m2/` | P1 | 4 |
| 57.13 | **Receita fixa para A/B com modelo real.** As duas pontas intercaladas em ordem sorteada com semente; pasta pessoal nova por sessão (só a credencial copiada); tokens e custo lidos da própria resposta do provedor; qual ponta rodou é conferido pelo registro de início, nunca pelo que o modelo diz; cada tarefa com gabarito; um conjunto separado que nunca é usado para ajustar; plano escrito antes de rodar | Dá a mesma forma a todos os aceites com modelo real no PC (rodada 2 e as próximas) | `bench/live/run.mjs`, `bench/m2/eval.mjs`, `PREREG.md` | P2 | 2 |
| 57.14 | **Busca medida de verdade (aceite da 44.1).** Acerto nos 5 primeiros e posição média do primeiro acerto, com respostas esperadas tiradas da fonte, não da saída do motor; um segundo conjunto de perguntas escrito por outro modelo que não viu os resultados; 37 entradas hostis (aspas soltas, `NEAR(`, SQL) que não podem dar erro; 95 de cada 100 buscas respondem dentro do tempo combinado mesmo com 1 MB de texto a mais no índice. E "usou a busca quando devia": em tarefa grande, mais de 2 KB de saída bruta = deixou de usar; em tarefa pequena, usar a busca = exagero; no máximo 2 em 20 por modelo | O aceite atual da 44.1 ("18 de 20") não pega busca que quebra com aspas nem o modelo que ignora a ferramenta | `bench/search/`, `bench/routing-results.md` | P2 | 2 |

### Bloco E. Issues e testes que se cuidam

| Item | O que fazer | Por que | De onde | Prioridade | Dias |
| --- | --- | --- | --- | --- | --- |
| 57.15 | **O zylos comenta pouco e só fecha issue quando a correção chegou (amplia 37.1 e 43.1).** (a) Um só comentário do zylos por issue ou PR, editado no lugar; fica quieto se o Victor já comentou. (b) Issue repetida (mesmo código do 57.6) aponta para a mais antiga. (c) Commit `fix: ... #N` marca "corrigido no master"; revert desmarca. (d) A issue só fecha quando todas as correções estão numa versão que o Victor já pode instalar | Com o laço noturno e a trilha D abrindo e comentando sozinhos, sem isso o histórico enche de comentários repetidos e issues fecham antes da correção chegar ao PC | `.github/scripts/issue-intake-act.mjs`, `fixed-on-main.mjs` | P2 | 2 |
| 57.16 | **Teste escolhido pelo que mudou.** Cada teste ao vivo declara `cobre: [arquivos]`; o noturno e o portão do laço (43.14) rodam só os casos tocados pelo diff; nenhum passo de implementação fecha sem um caso; testes de saída fixa trocam data, PID, caminho e id de sessão por marcas (`<sid:1>` pela ordem em que aparecem) e só mudam com revisão | Testes com modelo real custam; rodar só os afetados corta tempo e dinheiro sem perder cobertura | ADR-0017, ADR-0003, `e2e/live/cases/*.json` | P2 | 2 |

Total: 16 itens, cerca de 40 dias.

Ficaram de fora de propósito: as regras de publicar release no npm (publicar duas vezes, ordem dos passos, conferir proteção do master toda semana), porque o zylos é de um usuário só e não publica pacote; a triagem automática de issues de estranhos, pelo mesmo motivo; o desligamento do servidor sem esperar o banco (ganho pequeno, só vale se o 18.7 medir lentidão no Windows).

## Ordem sugerida

1. 57.7 e 57.12 antes de qualquer item da F44 entrar em uso (são a régua; ~6 dias).
2. 57.1 e 57.2 (consertos que evitam perder dado do Victor; ~8 dias).
3. 57.8, 57.9 e 57.11 junto com a 44.1 (~7 dias).
4. O resto: bloco B, depois 57.15 e 57.16, depois 57.13 e 57.14.

## Aceite

- 57.1: arquivo de config com as marcas invisíveis do Windows e comentários, editado 100 vezes com outro processo segurando o arquivo de vez em quando: nenhuma vez fica meio gravado, comentários iguais byte a byte.
- 57.2: banco corrompido de propósito (página zerada) é curado sem perder linha; banco sumido com `-wal` não perde o `-wal`.
- 57.7: as duas pontas rodam no PC com o mesmo arquivo; a mudança só liga se acertar ≥ a ponta sem ela.
- 57.11: 5 inícios seguidos geram o mesmo texto byte a byte; acerto de cache não cai.
- 57.12: o reprocessamento roda sobre 30 execuções gravadas e dá o mesmo número em duas rodadas.

## Licença

context-mode é Elastic-2.0: dá para estudar e reimplementar ideias; não se copia código nem se oferece o produto como serviço. Tudo acima é reescrita própria em Rust, com crédito em `docs/creditos`.
