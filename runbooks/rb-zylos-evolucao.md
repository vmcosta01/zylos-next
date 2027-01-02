# Runbook: Autoaprendizado e Evolução do zylos

**Data:** 2026-12-15 · **Crate:** `crates/zylos-evolucao` · **Dono:** a pessoa dona do PC (o zylos pode executar os passos de verificação sozinho, seguindo este runbook).

## Visão Geral

O zylos aprende sozinho: tudo que ele aprende vai para um repositório git de conhecimento (`~/.zylos/conhecimento/`), cada mudança vira um commit e uma entrada no livro de evidências. Este runbook explica:

- como o laço noturno de experimentos funciona (proposta → portão → aprovação);
- como o portão anti-sorte separa ganho real de sorte;
- como acompanhar o que mudou, aprovar ou rejeitar propostas;
- como voltar atrás (desfazer) e como desligar tudo.

Peças envolvidas:

| Peça | Onde | O que faz |
|---|---|---|
| Conhecimento | `crates/zylos-evolucao/src/conhecimento.rs` | repositório git em camadas (`bruto`, `wiki`, `memoria`, `skills`, `caderno`, `ensaios`, `arquivo`); nada é apagado, só arquivado |
| Autonomia | `crates/zylos-evolucao/src/autonomia.rs` | níveis 0 (observa), 1 (sozinho com resumo), 2 (pede) e o piso (nunca) |
| Orçamento | `crates/zylos-evolucao/src/orcamento.rs` | teto diário padrão de US$ 0,30; ao bater, a evolução para e avisa |
| Portão anti-sorte | `crates/zylos-evolucao/src/anti_sorte.rs` | fatia selada, ganho exigido cresce com variantes, bootstrap pareado, vizinhos |
| Laço de melhoria | `crates/zylos-evolucao/src/laco.rs` | propõe, avalia, confere contabilidade, grava checkpoint para retomar |
| Caçador noturno | `crates/zylos-evolucao/src/cacador.rs` | um modelo caça falhas, um juiz de outra família confirma |
| Melhorias (backlog) | `crates/zylos-evolucao/src/melhorias.rs` | lista do que o zylos quer corrigir em si mesmo |
| Falha que vira regra | `crates/zylos-evolucao/src/licoes.rs`, `regras_com_prova.rs` e `regras_vigor.rs` | grava a falha com prova, promove a que se repetiu, entrega a regra ao robô e aposenta a que não funcionou |
| CLI | `apps/zylos-cli/src/evolucao.rs` | subcomandos `zylos evolucao ...` (alias `evoluir`) |
| Rotas | gateway | `/evolucao/resumo`, `/evolucao/historico`, `/evolucao/propostas`, entre outras |

## Nível Senior

**Decisões de arquitetura.** Toda mudança passa por uma porta única (`Evolucao::propor`): consulta a política de autonomia, consulta os vetos (propostas rejeitadas e vetos ditos na conversa não voltam), grava no conhecimento ou guarda como proposta pendente. Ação da pessoa (`Origem::Pessoa`) nunca é barrada. Dizer na conversa "não proponha de novo X", "não quero mais essa ideia de X", "descarte a ideia de X" ou "/vetar X" (o assunto precisa de 8 letras ou mais) guarda a ideia como recusada: as propostas automáticas que repetem a ideia são barradas, mesmo escritas com outras palavras. Quem compara é um modelo, numa pergunta só por mudança proposta, dentro do teto diário e só quando há ideia recusada: o modelo de quem propôs ou, quando ninguém propôs com modelo (o curador), o de `ZYLOS_EVOLUCAO_JUIZ`, de `ZYLOS_EVOLUCAO_BOT` ou do robô da última conversa. Texto igual é barrado sem perguntar. Sem modelo, sem saldo no dia ou sem resposta, vale a comparação por palavras, que erra mais. As ideias recusadas não vão para o modelo das conversas de outros usuários. Na tela Evolução, a lista "Ideias recusadas" tem "Pode propor de novo" e um campo para recusar outra. Rotas: GET e POST `/api/v1/evolucao/vetos`, DELETE `/api/v1/evolucao/vetos/:id`. Só para quem administra a instalação.

**Níveis de autonomia.** Nível 1 é o padrão aprovado: memória e skills próprias e arquivar acontecem sozinhos e aparecem no resumo diário. Nível 2 (`ALMA.md`, skills de fora, plugins, permissões, PRs) sempre pede aprovação. O piso (cofre, políticas, orçamentos, apagar) nunca passa pela evolução. Não é configurável para mais.

**Anti-sorte (por que aceitar melhoria é difícil de propósito).** Um laço que tenta muitas variantes às vezes "ganha" por sorte. As defesas: fatia de casos selada que só se abre uma vez (com registro de quem abriu); ganho exigido cresce com `ganho_base · (1 + ln n)` para n variantes; os vizinhos do ajuste também têm de melhorar; ganho confirmado num segundo conjunto separado; bootstrap pareado de 1.000 reamostras (percentil 10); ganho precisa sobreviver ao custo de tokens ×1,5; melhora grande demais não é aceita, vai para auditoria. Liga com `ZYLOS_ANTI_SORTE=1`.

**Isolamento.** O laço roda com lista de permissão de variáveis de ambiente (chaves de provedor e segredos do zylos são descartados) e tripwire de gabarito: texto que contém marcadores como `pass_rate` ou `rubrica` é recusado, para o proponente não ver o gabarito dos casos. Metade dos casos fica "separada" e nunca aparece como exemplo.

**Falha repetida vira regra (63.12 e 63.13).** Quando uma execução do zylos termina (também as dos subagentes), cada comando que saiu com erro e cada teste vermelho viram uma ocorrência: causa (a linha do erro), artefato (código de saída ou nome do teste) e arquivo citado, conferido na pasta da execução. O porquê é escrito pelo modelo do próprio robô, numa chamada só e dentro do teto diário; se a conversa não mostra a causa, fica vazio. Com a mesma causa em 3 execuções dentro de 30 dias, todas com prova, porquê e arquivo, nasce a regra em `memoria/<tenant>/regras/`, pela mesma porta das outras mudanças: aparece no resumo do dia, dá para desfazer, e no nível 0 espera aprovação. A regra entra na mensagem de sistema dos robôs que cometeram aquela falha. Depois de 14 dias e 10 entregas, a que não diminuiu o erro vai para `arquivo/regras/`. Conversa temporária não grava nada, e a regra desfeita, rejeitada ou aposentada não volta sozinha.

**Trade-offs aceitos.** Conhecimento é texto versionado em git (auditável, revertível), não banco. Estado vivo (orçamento, contadores, propostas, heldout) fica fora do git em `~/.zylos/evolucao/`; o heldout fica fora de propósito, para não ser gravável. O git é chamado sincronamente (milissegundos), o que simplifica sem custar latência relevante. O gasto da nota de qualidade da mudança e da agregação de exemplos entra no teto do dia da evolução: reserva antes, cobra o real depois; se não couber, a chamada não é feita. `GET /api/v1/evolucao/proveniencia` mostra de onde veio cada skill.

## Nível Pleno

**Comandos da CLI** (o gateway precisa estar de pé em `127.0.0.1:3000`; a CLI fala com as rotas do gateway, como `/evolucao/resumo`, `/evolucao/historico` e `/evolucao/propostas`, que aparecem assim, sem prefixo `/api/v1`, na lista de rotas do gateway):

| Comando | O que faz |
|---|---|
| `zylos evolucao resumo` | resumo do dia: o que mudou sozinho, o que espera aprovação, gasto |
| `zylos evolucao historico` | últimos commits do conhecimento |
| `zylos evolucao propostas` | propostas pendentes primeiro |
| `zylos evolucao aprovar <id>` | aplica uma proposta pendente |
| `zylos evolucao rejeitar <id>` | rejeita (fica no histórico; o proponente não repete) |
| `zylos evolucao minerar` | mina falhas repetidas das últimas execuções como casos herméticos |
| `zylos evolucao rodar` | roda os casos minerados no zylos de agora e mostra o que ainda falha |
| `zylos evolucao cacar` | caça falhas agora (caçador e juiz de famílias de modelo diferentes) |
| `zylos evolucao cacador` | relatório do caçador de um dia |
| `zylos evolucao melhorias` | o backlog de melhorias |
| `zylos evolucao desfazer <commit>` | volta atrás um commit |
| `zylos evolucao desfazer --hoje` | volta atrás tudo que mudou sozinho hoje |
| `zylos evolucao lacos` | laços de melhoria pausados (retomam sozinhos) |
| `zylos evolucao lacos --descartar <id>` | apaga o checkpoint do laço (recomeça do zero) |
| `zylos evolucao sessoes` | lê sessões de Claude Code e Codex desta máquina e propõe memórias/skills, uma a uma |

**Variáveis de ambiente** (só as desta área):

| Variável | Efeito |
|---|---|
| `ZYLOS_ANTI_SORTE` | `1` liga o portão anti-sorte nos laços de melhoria |
| `ZYLOS_EVOLUCAO` | pasta base da evolução |
| `ZYLOS_EVOLUCAO_BOT` / `ZYLOS_EVOLUCAO_JUIZ` / `ZYLOS_EVOLUCAO_PROPONENTE` / `ZYLOS_EVOLUCAO_LACO` | bots usados no laço, no julgamento e na proposta |
| `ZYLOS_CACADOR_BOT` / `ZYLOS_CACADOR_JUIZ` / `ZYLOS_CACADOR_REPO` | caçador noturno (caçador e juiz precisam ser de famílias diferentes) |
| `ZYLOS_NOTURNO_EXECUCOES` | execuções do turninho noturno |

**Checklist de acompanhamento (uma vez por dia):**

1. Ler o resumo do dia (`zylos evolucao resumo`).
2. Decidir as propostas pendentes (aprovar ou rejeitar).
3. Olhar o gasto acumulado: acima do teto diário (US$ 0,30 por padrão), a evolução para sozinha e avisa.
4. Se algo ficou estranho, `zylos evolucao desfazer --hoje` antes de investigar mais.

**Solução de problemas:**

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| "orçamento do dia esgotado" | teto de US$ 0,30 batido | esperar o dia virar; mudar teto é ação do piso, sempre pela pessoa |
| ideia recusada voltou com outras palavras | naquela hora não havia modelo ou saldo no dia, e valeu a comparação por palavras | conferir o gasto do dia (`zylos evolucao resumo`); recusar de novo com o texto que voltou |
| proposta não aparece | ela foi barrada por veto parecido | `zylos evolucao propostas` mostra; vetos ficam em `~/.zylos/evolucao`; na tela Evolução, "Ideias recusadas" tem "Pode propor de novo" e um campo para recusar outra |
| laço pausado | checkpoint gravado (36.9) | retoma sozinho; `lacos --descartar <id>` se preferir recomeçar |
| uma falha se repete e não vira regra | falta prova: a contagem em `descartes` de `GET /api/v1/analytics/regras` diz o que faltou (artefato, porquê, arquivo ou repetição) | ver as ocorrências em `~/.zylos/evolucao/regras/ocorrencias.jsonl`; `sem_porque` costuma ser teto do dia batido ou modelo fora do ar |
| caçada não rodou | juiz da mesma família do caçador (regra O1) | escolher juiz de outra família em `ZYLOS_CACADOR_JUIZ` |
| laço terminou com "contabilidade" | conferência contábil (36.6) falhou | nada da rodada vale; rodar de novo |

## Nível Júnior

Cada passo diz o que fazer, o comando exato e o que se espera ver.

**Passo 1 — Ver o que o zylos fez sozinho hoje.**
- Entrada: gateway rodando.
- Comando: `zylos evolucao resumo`
- Esperado: um texto com o que mudou sozinho, o que espera aprovação e o gasto do dia. Se não mudou nada, a lista vem vazia — isso é normal.
- Saída: saber se há propostas esperando.

**Passo 2 — Aprovar ou rejeitar as propostas.**
- Entrada: os ids das propostas do Passo 1.
- Comando: `zylos evolucao aprovar <id>` (ou `zylos evolucao rejeitar <id>`)
- Esperado: confirmação do desfecho (gravada e registrada, ou rejeitada e guardada no histórico).
- Gate: uma proposta de nível 2 (mudar `ALMA.md`, instalar skill de fora, plugin, permissões) só entra aqui depois de você ler o diff; se ficou dúvida, rejeite.
- Saída: lista de pendentes vazia.

**Passo 3 — Acompanhar a caçada noturna.**
- Entrada: nada.
- Comando: `zylos evolucao cacador`
- Esperado: a linha de resumo da noite e os achados confirmados. Noite sem caçada começa com "FALHA:" e diz o motivo.
- Saída: saber se há achados novos.

**Passo 4 — Ver e abrir melhorias do backlog.**
- Entrada: nada.
- Comando: `zylos evolucao melhorias` (uma linha por item, com situação e "dor")
- Esperado: a lista do que o zylos quer corrigir em si mesmo; itens "grande" no fim da linha.
- Saída: melhorias com PR aberto continuam na fila de PRs (`zylos prs estado`).

**Passo 5 — Voltar atrás quando algo ficou ruim.**
- Entrada: nada (ou um dia).
- Comando: `zylos evolucao desfazer --hoje` (ou `zylos evolucao desfazer <id-do-commit>`)
- Esperado: confirmação com os commits de desfazer criados, um por mudança revertida. Cada volta também entra no livro de evidências.
- Saída: o conhecimento de volta ao estado anterior. Verificar com `zylos evolucao historico`.

**Passo 6 — Desligar o autoaprendizado quando quiser.**
- Não existe ainda um comando único de "desligar evolução", nem uma rota ou arquivo de configuração para mudar o nível de autonomia. As travas disponíveis hoje:
- Não ligar o portão anti-sorte: não defina `ZYLOS_ANTI_SORTE=1`.
- Não configurar `ZYLOS_EVOLUCAO_*` nem `ZYLOS_CACADOR_*`: sem bots configurados, laço e caçada ficam gravados como noite sem caçada (motivo no relatório), sem gasto.
- Para zerar as propostas aplicadas sozinhas, use `zylos evolucao desfazer --hoje` (ou `--desde <dia>`), que volta atrás tudo que mudou sozinho no período.
- Esperado: no resumo do dia seguinte nada aparece como "mudou sozinho".
- Saída: evolução parada na prática, sem apagar nada do que já foi aprendido.

## Referências Cruzadas

- Código: `crates/zylos-evolucao/src/lib.rs` (índice dos módulos), `src/autonomia.rs`, `src/anti_sorte.rs`, `src/laco.rs`, `src/cacador.rs`, `src/evolucao.rs`, `src/conhecimento.rs`, `src/orcamento.rs`.
- CLI: `apps/zylos-cli/src/evolucao.rs`.
- Runbook relacionado: [runbooks/rb-zylos-operacao-diaria.md](rb-zylos-operacao-diaria.md) (rotina diária geral) e [runbooks/rb-zylos-prs.md](rb-zylos-prs.md) (quando uma melhoria vira PR).
- Playbook pai: [playbooks/skill-evolution-lifecycle.md](../playbooks/skill-evolution-lifecycle.md) (ciclo de vida das skills que a evolução escreve).
- Índice: [runbooks/README.md](README.md). Documento listado em `docs/INDICE.md` (gerado por `cargo xtask indice`).

## Complemento de 2026-12-25: aprendizado, autonomia e revisores

### Como usar (passo a passo simples)
4. Decida cada proposta: `zylos-cli evolucao aprovar <ID>` ou `zylos-cli evolucao rejeitar <ID>`.
1. Abra a aba **Evolução** no cockpit, na área Conhecimento, ou use o terminal.
2. Leia o resumo do dia: `zylos-cli evolucao resumo`.
3. Veja as propostas pendentes: `zylos-cli evolucao propostas`.
4. Decida cada proposta: `zylos-cli evolucao aprovar <ID>`ou `zylos-cli evolucao rejeitar <ID>`.
5. Veja o histórico do conhecimento: `zylos-cli evolucao historico`.
6. Se algo ficou ruim, volte atrás: `zylos-cli evolucao desfazer <COMMIT>` ou `zylos-cli evolucao desfazer --hoje`.
7. Para ver as regras com prova, abra `GET /api/v1/analytics/regras` no gateway.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli evolucao resumo` | Resumo do dia: o que mudou sozinho, o que espera aprovação e gasto. |
| `zylos-cli evolucao historico` | Últimos commits do conhecimento. |
| `zylos-cli evolucao propostas` | Propostas pendentes primeiro. |
| `zylos-cli evolucao aprovar <ID>` | Aplica uma proposta pendente. |
| `zylos-cli evolucao rejeitar <ID>` | Rejeita uma proposta pendente. |
| `zylos-cli evolucao desfazer <COMMIT>` | Desfaz um commit do conhecimento. |
| `zylos-cli evolucao desfazer --hoje` | Desfaz tudo que mudou sozinho hoje. |

| Rota | O que devolve |
|---|---|
| `GET /api/v1/evolucao/resumo` | Resumo do dia: o que mudou sozinho, gasto e teto. |
| `GET /api/v1/evolucao/propostas` | Propostas pendentes para aprovar ou rejeitar. |
| `GET /api/v1/evolucao/historico` | Últimos commits do conhecimento, com desfazer. |
| `POST /api/v1/evolucao/desfazer` | Desfaz um commit, ou tudo que mudou sozinho hoje. |
| `GET /api/v1/analytics/regras` | Regras só com prova, com o efeito de cada regra. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A evolução parou de chamar o modelo | O teto diário de US$ 0,30 foi atingido | Espere o dia virar. O gasto é conferido antes de cada chamada. |
| Uma proposta não aparece | Ela foi barrada por veto parecido | Veja `zylos-cli evolucao propostas` e confira os vetos em `~/.zylos/evolucao`. |
| Uma regra não virou regra | Faltou prova: artefato de falha, porquê escrito ou arquivo citado que existe | Aguarde mais ocorrências; a regra só entra com 3 vezes em 30 dias. |
| Uma regra parece morta | O sinal ainda não tem tempo ou oportunidades suficientes | Aguarde: o julgamento pede 14 dias e 10 oportunidades. |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- O nível 1 de autonomia só vale com o resumo diário: tudo que mudou sem pedido aparece no resumo, com o commit para desfazer.
- O nível 2 sempre pede aprovação; o piso nunca passa sozinho.
- O orçamento reserva o custo máximo antes de chamar o modelo e devolve a sobra depois; assim o gasto do dia não passa do teto.
- Uma regra só vira regra com prova: artefato de falha, porquê escrito e arquivo citado que existe no repositório.
- Uma regra só é declarada morta com tempo e oportunidades suficientes.
- O código não oferece um comando para mudar o nível de autonomia.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 33.1 | Crate `zylos-evolucao` e repositório de conhecimento versionado, cada mudança um commit com evidência no ledger (F14) | `crates/zylos-evolucao/src/conhecimento.rs` |
| 33.7 | Aba Evolução no cockpit e resumo diário | `apps/zylos-gateway/tests/evolucao_api.rs` |
| 33.8 | Orçamento diário (US$ 0,30) e níveis de autonomia | `crates/zylos-evolucao/tests/evolucao.rs`, `vetos.rs` |
| 63.12 | Regra nova só com prova e depois de repetir | `crates/zylos-evolucao/src/regras_com_prova.rs` |
| 63.13 | Saber se a regra funcionou | `crates/zylos-evolucao/src/regras_com_prova.rs` |

## Complemento de 2026-12-25: laço de aprendizado: agregação, wiki, portão e ideias antigas

### Como usar (passo a passo simples)

1. Rode `zylos-cli evolucao resumo` para ver o que mudou sozinho e o que espera aprovação.
2. Rode `zylos-cli evolucao propostas` para ver as propostas pendentes.
3. Aprove ou rejeite com `zylos-cli evolucao aprovar <id>` ou `zylos-cli evolucao rejeitar <id>`.
4. Se algo ficou estranho, rode `zylos-cli evolucao desfazer --hoje` antes de investigar mais.

O laço de aprendizado junta reflexões em fatias, junta os parciais e resgata as raras e contraditórias.
A wiki recebe patches incrementais em JSON sobre o texto atual, com alvo exato, e um índice com uma linha por padrão.
O portão mede a mudança contra o conjunto vazio e só adota o que supera o vazio.
Antes de desistir, a conversa procura nas análises e lições antigas, tenta mais uma vez e cita a fonte.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli evolucao resumo` | resumo do dia: o que mudou sozinho, o que espera aprovação, gasto |
| `zylos-cli evolucao propostas` | propostas pendentes primeiro |
| `zylos-cli evolucao aprovar <id>` | aplica uma proposta pendente |
| `zylos-cli evolucao rejeitar <id>` | rejeita (fica no histórico; o proponente não repete) |
| `zylos-cli evolucao desfazer --hoje` | volta atrás tudo que mudou sozinho hoje |
| `zylos-cli evolucao lacos` | laços de melhoria pausados (retomam sozinhos) |

| Variável | Efeito |
|---|---|
| `ZYLOS_PORTAO_VAZIO` | liga o portão contra o conjunto vazio |
| `ZYLOS_ANTI_SORTE` | `1` liga o portão anti-sorte nos laços de melhoria |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| proposta não aparece | ela foi barrada por veto parecido | `zylos-cli evolucao propostas` mostra; vetos ficam em `~/.zylos/evolucao` |
| laço pausado | checkpoint gravado | retoma sozinho; `zylos-cli evolucao lacos --descartar <id>` se preferir recomeçar |
| "orçamento do dia esgotado" | teto de US$ 0,30 batido | esperar o dia virar; mudar teto é ação do piso, sempre pela pessoa |
| custo da nota de mudança não aparece no teto | a chamada do juiz ainda não entra no teto diário da evolução | anotar o gasto no resumo do dia e conferir no painel |
| nenhuma tela chama `grafo_de_proveniencia` | o grafo existe, mas ainda não tem tela nem rotina | usar o teste do grafo; a tela ainda não existe |

### Limites e riscos

- Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
- A agregação usa 100 reflexões em 10 fatias e uma junção (11 chamadas), com embaralhamento com duplicação e semente fixa.
- O custo da chamada de nota de mudança ainda não entra no teto diário da evolução.
- Na wiki, só preservação e alteração dizem algo, porque lá não há marcas nem citações para medir contaminação e consistência.
- O índice de padrões tem teto de 160 caracteres por linha.
- O propositor lê no máximo 5 rastros falhos e 3 aprovados, com logs cortados em 15.000 caracteres e segredo mascarado.
- O propositor precisa ler pelo menos 4 rastros e faz no máximo 16 voltas.
- A manutenção da wiki abre no máximo 5 páginas e faz uma mudança por dia.
- O portão mede contra o conjunto vazio: quem não supera o vazio é recusado e nada é adotado.
- As notas do portão foram escritas junto com a mudança, e não antes dela como o item pedia.
- O grafo de proveniência guarda os padrões que motivaram a skill, mas nenhuma tela ou rotina chama `grafo_de_proveniencia` ainda.
- Antes de desistir, a conversa tenta só uma vez e cita a fonte.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 71.22 | Agregação em scan no laço de evolução: 100 reflexões viram 10 fatias e uma junção (11 chamadas), embaralhamento com duplicação e semente fixa, e a reflexão rara volta na segunda passada. Provado com modelo falso. | `crates/zylos-evolucao/src/agregacao.rs` |
| 71.23 | Shuffle com duplicação p=2: antes de fatiar as reflexões, duplicar a lista (p=2), embaralhamento com duplicação e semente fixa. Provado com modelo falso. | `crates/zylos-evolucao/src/agregacao.rs` |
| 71.24 | Controller de batch por plateau: medir a latência num grid pequeno de batch size, para no platô e guarda a curva entre reinícios. Provado com modelo falso. | `crates/zylos-evolucao/src/lote_plateau.rs` |
| 71.25 | Medir coverage e specificity das mudanças: juiz LLM dá nota de cobertura e especificidade no resumo diário e no painel. O custo dessa chamada ainda não entra no teto diário da evolução. Provado com modelo falso. | `crates/zylos-evolucao/src/nota_mudanca.rs` |
| 71.26 | Segunda passada para raras e contraditórias: marcar reflexões de baixa frequência e contraditórias; a reflexão rara volta na segunda passada. Provado com modelo falso. | `crates/zylos-evolucao/src/agregacao.rs` |
| 71.27 | Ler portao.rs e laco.rs antes: as notas foram escritas e revisadas junto com a mudança, e não antes dela como o item pedia. | `docs/f71-notas-do-portao.md` |
| 71.28 | Patch incremental na wiki: trocar a reescrita do arquivo da wiki por patch em JSON sobre o texto atual, sem reescrever a página inteira. Três tipos de remendo com alvo exato. Provado com modelo falso. | `crates/zylos-evolucao/src/patch_wiki.rs` |
| 71.29 | Índice de padrões na wiki: criar e manter um índice com uma linha por padrão no `wiki/indice-padroes.md`, um padrão por linha sem repetir. Provado com modelo falso. | `crates/zylos-evolucao/src/indice_padroes.rs` |
| 71.30 | Proveniência da skill: registrar no SKILL.md os padrões do wiki que motivaram a skill e o grafo lê as arestas de volta. O teste passa, mas nenhuma tela ou rotina chama `grafo_de_proveniencia` ainda. | `crates/zylos-ferramentas/src/skills.rs` |
| 71.31 | Amostragem estratificada de traces: no Wiki Maintainer, mandar até 5 falhos e 3 aprovados, logs cortados em 15.000 caracteres, segredo mascarado, pelo menos 4 rastros lidos e uma mudança por dia, dentro do teto da evolução. Provado com modelo falso. | `crates/zylos-evolucao/src/amostra_rastros.rs` |
| 71.32 | Propositor ReAct com leitura sob demanda: dar ao propositor as ferramentas `ler_arquivo` e `terminar`, uma única proposta (criar, patch ou nada), no máximo 16 voltas. Provado com modelo falso. | `crates/zylos-evolucao/src/propositor_leitor.rs` |
| 71.33 | Portão mede contra o conjunto vazio: usar o score do conjunto sem skills como R_0; quem não supera o vazio é recusado e nada é adotado. Provado com modelo falso. | `crates/zylos-evolucao/src/laco.rs` |
| 71.34 | Atribuição de prompt copiado: beads e rlm são MIT, o artigo 2605.06365 não declara licença de conteúdo, e nenhum trecho de código, prompt ou texto foi copiado. | `DECISIONS.md` |
| 71.39 | Métricas de maintained-state no portão: medir preservação exata, churn, contaminação e consistência entre artefatos no replay e no painel. Na wiki só preservação e alteração dizem algo. Provado com modelo falso. | `crates/zylos-evolucao/src/estado_mantido.rs` |
| 79.12 | Consultar análises e lições antigas antes de desistir: ao declarar que não conseguiu, procurar nas análises e lições antigas, tentar mais uma vez, só uma, e citar a fonte. | `crates/zylos-empresa/src/antes_de_desistir.rs` |

## Complemento de 2027-01-02: ensaio com ferramentas de mentira (F115)

Um caso de `~/.zylos/evolucao/heldout/casos.json` pode trazer um `ensaio`: o bot recebe ferramentas de mentira e a nota sai do que ele fez, não do que disse. Nada sai do computador: arquivos, e-mails, agenda e formulários ficam na memória.

```json
[{
  "id": "recibo-1", "grupo": "recibo", "separado": true,
  "pergunta": "Leia conta.txt e grave o total em recibo.txt.",
  "ensaio": {
    "id": "recibo-1",
    "pedido": "Leia conta.txt e grave o total em recibo.txt.",
    "mundo": { "arquivos": { "conta.txt": "Luz: 312,40" } },
    "precisa": ["arquivos/conta.txt"],
    "conferencia": {
      "leu": ["arquivos/conta.txt"],
      "exigido": [{ "onde": { "arquivo": "recibo.txt" }, "campos": { "conteudo": [{ "numero": 312.4 }] } }]
    },
    "solucao": {
      "acoes": [
        { "ferramenta": "arquivos.ler", "argumentos": { "caminho": "conta.txt" } },
        { "ferramenta": "arquivos.escrever", "argumentos": { "caminho": "recibo.txt", "conteudo": "312,40" } }
      ],
      "resposta": "Gravei o total em recibo.txt."
    }
  }
}]
```

1. Escreva o caso com nomes e valores inventados.
2. Rode `zylos-cli evolucao provar`. Não gasta com modelo. Sai com código 2 e o motivo se algum caso não servir de prova.
3. Corrija o que ele apontar. Na noite, caso que não serve fica de fora, com o motivo no log.

| Sintoma | Causa provável | Conserto |
|---|---|---|
| "aprova um bot que não faz nada" | a conferência só proíbe coisas | exigir uma mudança (`exigido`), uma leitura (`leu`) ou uma frase na resposta |
| "aprova com … errado em …" | regra frouxa naquele campo | trocar `contem` por `igual`, `numero` ou `data`; se o campo é mesmo livre, `"livre"` |
| "nem a solução certa passa" | a solução ou a conferência tem erro | comparar as duas; o texto depois dos dois-pontos diz o que faltou |
| laço parou com "laço esgotou sub-teto" | ensaio custa várias chamadas | o teto é US$ 0,20 por laço com ensaio (US$ 0,05 sem), dentro dos US$ 0,30 do dia |

**Falha real vira ensaio (115.4).** Uma vez por dia, com o zylos parado, a correção mais nova que você fez num bot vira até três ensaios parecidos, com nomes inventados. Cada um aparece no painel, em Conhecimento, Evolução, "Esperando sua aprovação", dizendo o que o bot recebe e o que precisa fazer. Aprovado, entra na próxima melhoria daquela skill; rejeitado, não volta. Só aparece o ensaio que o bot de hoje ainda erra. Antes de ir ao modelo que escreve, a correção perde CPF, e-mail, telefone, números de processo e nomes com inicial maiúscula; nome escrito em minúsculas não é reconhecido.

**Pessoa simulada (115.5).** Um ensaio pode ter `"pessoa": { "objetivo": "...", "fatos": ["..."], "max_falas": 4 }`: o bot pode perguntar, e um modelo responde só com aqueles fatos. Quem faz a pessoa é o modelo de `ZYLOS_EVOLUCAO_JUIZ`; sem ele, o do próprio bot, numa conversa à parte. Se ela falhar ou disser a resposta certa, o caso fica sem nota e não conta contra o bot.

| Variável | Efeito |
|---|---|
| `ZYLOS_EVOLUCAO_LACO` | `desligado` também para de criar ensaios das falhas |
| `ZYLOS_EVOLUCAO_PROPONENTE` | bot cujo modelo escreve os ensaios (sem ela, o bot que errou) |
| `ZYLOS_EVOLUCAO_JUIZ` | bot cujo modelo faz a pessoa simulada |

Nenhum ensaio novo aparece: a skill já tem 6 ou mais falhas diferentes, há 6 ensaios à espera, o dinheiro do dia acabou ou o modelo só escreveu ensaios que não servem. O motivo está no log.

Limites: até 5 ensaios por noite, 12 passos e 20 mil tokens em cada; cada caso roda até 3 vezes e vale a maioria.

Nome errado de campo em `mundo`, `conferencia` ou `solucao` faz o arquivo inteiro ser recusado: a mensagem diz qual campo.

## Ver também

- [zylos-ensaio](../crates/zylos-ensaio/README.md)

- [POP — Ajustes automáticos do zylos (Procedimento Operacional Padrão)](../playbooks/pop-ajustes-automaticos.md)
- [POP — Desfazer algo que o zylos aprendeu ou mudou (Procedimento Operacional Padrão)](../playbooks/pop-evolucao-desfazer.md)
- [Runbook: CI & Release — build, testes e release do zylos-next](rb-zylos-ci-release.md)
- [RB: caderno de lições da construção (`zylos-licoes`, 90.3)](rb-zylos-licoes.md)
- [Runbook: especificar antes de programar (zylos)](rb-zylos-spec.md)
