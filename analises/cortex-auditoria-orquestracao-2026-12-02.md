# Como o CÓRTEX auditava e orquestrava, e o que levar para o zylos

**Data:** 2026-12-02 · **Pedido por:** Victor · **Status:** proposta (v2, depois de auditoria contexto-zero). Nada foi implementado; cada item espera o seu ok.

**Para que serve.** O zylos está montando duas coisas que o CÓRTEX já tentou fazer: (1) **testes reais contínuos que viram regressão** (F34.2, PR #109; F33.4 e F33.5, PR #103) e (2) **o zylos corrigir o próprio código e só entrar com PR aprovado por você** (a trilha D da F33, aprovada pelo Victor em 2026-12-02 e conduzida pela thread da F33 trilha A; estes itens são requisitos dela). Esta proposta não repete as 22 melhorias já distribuídas ([`cortex-2026-12-01.md`](cortex-2026-12-01.md), C0 a C22) nem o que o zylos já tem.

## Resumo

1. O CÓRTEX tem um **caçador de defeitos** (`skills/agenda/scripts/cacador-*.mjs`): numa noite, escolhe uma parte do sistema, roda o teste dela, pede a um modelo só-leitura para achar defeitos, pede a outra sessão para tentar derrubar cada achado, e escreve de manhã uma proposta de conserto marcada "NADA FOI APLICADO". O desenho é bom e é a base natural da trilha D.
2. **Mas o histórico real dele ensina tanto quanto o desenho.** Das 18 noites registradas em `Documents/_CORTEX/cacada-noturna` (de 2026-08-03 a 2026-12-01, uma por semana na prática): 11 terminaram sem caça concluída (5 por falta de memória, 6 por falha de execução); 13 das 19 partes do sistema não tinham teste para rodar; os 5 achados julgados foram todos confirmados, nenhum derrubado; e o juiz era o **mesmo modelo** do achador (`cacador-run.mjs:246`, as duas rotas resolvem para Opus com esforço alto). As noites com achado custaram cerca de US$ 1,0 a 1,5 em custo nominal.
3. Por isso a proposta é portar o caçador **com as correções que o histórico pede**, mais três regras do laço de orquestração e da auditoria que o zylos ainda não tem.
4. São 7 itens: 2 P0, 3 P1 e 2 P2. Os P0 somam cerca de 4 a 6 dias. As decisões de plano e orçamento já foram tomadas (seção 5).

## 1. O caçador, como ele funciona de fato

| Passo | O que acontece | Onde no código |
|---|---|---|
| 1 | Confere se está desligado, se outro trabalho noturno já roda (trava única) e se há tarefa mais urgente; se houver, cede a vez (na prática, caça uma vez por semana: `cadenciaMaxDias: 7`) | `cacador-run.mjs`, `cacador-config.json` |
| 2 | Escolhe a próxima parte do sistema numa rodada fixa; arquivo que sumiu vira aviso, não aborto (`REALIDADE ·`) | `cacador-alvo.mjs` |
| 3 | Canário de confinamento (3 sondas) | `agenda-spawn.mjs:67-75` (é o C11) |
| 4 | Roda o teste daquela parte, quando existe. Vermelho = defeito confirmado de graça; saída 2 = "não deu para testar", que não conta como defeito nem como verde | `cacador-run.mjs:42-58, 185` |
| 5 | Um modelo só-leitura (`Read,Glob,Grep`) procura defeitos, em até 2 rodadas | `cacador-spawn.mjs:13-14`, `maxRodadas: 2` |
| 6 | Cada achado precisa citar um trecho de pelo menos 20 caracteres que exista no arquivo. **Falha conhecida:** um único achado fora do esquema derruba o lote inteiro da noite | `cacador-spawn.mjs:45-48, 69` |
| 7 | Outra sessão do **mesmo modelo** tenta derrubar cada achado (até 5), com a instrução "na dúvida, derrube". **Falha conhecida:** o leitor do veredito aceita caixa baixa, prosa antes do marcador e "CONFIRMADO" | `cacador-valida-prompt.txt:12`, `cacador-spawn.mjs:79` |
| 8 | Para até 2 achados confirmados, escreve proposta (diagnóstico, conserto, como provar, risco) terminando em "PROPOSTA — NADA FOI APLICADO" | `cacador-conserto-prompt.txt:22` |
| 9 | Uma conferência sem modelo confere os arquivos de achados e vereditos da noite; depois o relatório é escrito (não é escrito quando a noite nem começa: desligado, trava ocupada, cedeu a vez) | `cacador-verify.mjs`, `cacador-run.mjs:226` |

## 2. Itens propostos

| # | Prioridade | Item | Do CÓRTEX | O que o zylos já tem | O que falta (o delta) | Encaixe | Esforço |
|---|---|---|---|---|---|---|---|
| **O1** | P0 | Caçador noturno da trilha D, corrigido pelo histórico | `cacador-*.mjs` | Laço testa-corrige que conserta bugs plantados (25.1l, `TRACKRECORD.md`); portão fail-to-pass na promoção de casos (34.2, #109); juiz que veta (`veto_on_refute`) | Ninguém **procura** defeito sozinho à noite e abre PR rascunho | Trilha D (nova), F20 | 3 a 4 dias |
| **O2** | P0 | Quem escreve o conserto não mexe no teste que o julga | `cerebelo-exec.mjs:145,169` (`classifyTouched`, `verifyPaths`) | C1 conta asserções e barra apagar teste | Um PR da trilha D que **edita** um teste existente (mesmo sem diminuir asserções) vai para revisão separada e não pode ser aprovado em lote | O1, F15 | 1 a 2 dias |
| O3 | P1 | Parar quando o mesmo **erro** se repete | `cerebelo-loop.mjs:304-343` (hash da saída de erro) | `LIMITE_REPETICAO` para a mesma **chamada** repetida 5 vezes (`zylos-agente/src/lib.rs:60`) | Duas falhas com a mesma assinatura de erro (saída normalizada) param as tentativas e escalam; a escada completa de recuperação do CÓRTEX (`recovery-ladder.mjs`) **não está ligada lá** e não entra | O1, F33 | 1 dia |
| O4 | P1 | "Não deu para testar" separado de "falhou" no passo de teste do caçador | `cacador-run.mjs:42-58` | `zylos portao` é hermético (sem ambiente nem rede, `repetir.rs:97`), então não precisa disso | Só no passo 4 do O1, que roda `cargo test` do crate alvo e pode faltar Docker ou ferramenta: resultado vai num campo `nao_rodou` do relatório, **não** no código de saída (o 2 já é "uso errado" no `clap`) | O1 | 0,5 dia |
| O5 | P1 | Critério de "estável" para um PR da trilha D sair de rascunho | `auditar-ciclo.mjs:4, 117-144` | Auditoria dupla por fase, manual | 3 rodadas de revisão limpas seguidas, com juízes de pelo menos 2 famílias de modelo; zera quando o **código do PR** muda (o CÓRTEX compara o arquivo errado aqui, `auditar-ciclo.mjs:74-82`, e o porte não deve copiar isso) | O1 | 1 a 2 dias |
| O6 | P2 | Impressão digital do conjunto separado | `heldout-benchmark-v3.mjs` (comando `validate`, **não ligado** à avaliação) | `heldout` fora da área gravável (#105, `portao.rs:21`) | O portão confere o hash do `heldout` antes de avaliar e recusa se mudou | F33.4 | 0,5 dia |
| O7 | P2 | Conferir alegação rodando comando antes de gastar o juiz | `finding-validator.mjs` (`ORACULOS`; **não ligado** no caçador, e o único chamador está quebrado) | Não há | Achado que diz "não compila" ou "arquivo não existe" é conferido com `cargo check` ou leitura do disco, dentro da pasta real, antes do juiz; achado refutado pelo comando nem chega ao juiz | O1 | 1 dia |

### Detalhe dos P0

**O1. Caçador noturno da trilha D.**
- **Como fica no zylos:** módulo `zylos-evolucao::cacador`, acordado pelo daemon (F20). Segue os passos da seção 1, com estas correções que o histórico pede:
  - **juiz de outra família de modelo**, obrigatório (o C3 já define a cadeia de juízes; aqui a regra é que o juiz nunca é da mesma família do achador);
  - **leitura estrita do veredito**: só uma linha inteira, exatamente `VEREDITO-ACHADO: CONFIRMA` ou `REFUTA`; qualquer outra coisa é derrubado;
  - o veredito fica preso ao **hash do achado** (id forjado ou trocado não confirma nada);
  - **achado fora do esquema descarta só ele**, não a noite;
  - **só caça crates que têm teste** (os sem teste aparecem no relatório como "sem teste", para virarem tarefa);
  - **noite que não caça é falha visível** no resumo da manhã (com o motivo), nunca silêncio;
  - entrega um **PR em rascunho** com o diff, o caso de regressão promovido pelo portão do #109 (que já exige falhar no código velho e passar no novo) e o funil da noite (achados, ancorados, confirmados, derrubados, não rodou).
- **Aceite:**
  1. Com um defeito plantado num crate de teste e um juiz falso que só responde "veredito-achado: confirma" em caixa baixa, a noite **não** abre PR (veredito frouxo = derrubado).
  2. Com o juiz falso respondendo o marcador exato, a noite abre exatamente 1 PR rascunho, com o caso que falha antes e passa depois.
  3. Com o achador e o juiz configurados na mesma família, o caçador recusa começar.
  4. Um lote com 1 achado inválido e 1 válido segue com o válido.
  5. Uma noite sem memória ou sem orçamento aparece no resumo como "não caçou: <motivo>", e o contador de noites sem caça sobe.

**O2. Quem escreve o conserto não mexe no teste que o julga.**
- **Como fica no zylos:** o PR da trilha D é classificado pelos arquivos que toca. Se tocar arquivo de teste existente (`tests/`, `#[cfg(test)]`, `evals/`, casos do `zylos-regressao`), o cartão de aprovação mostra isso em destaque, exige uma revisão separada (juiz isolado, sem o diff do conserto) e não entra em aprovação em lote. Arquivos de teste **novos** seguem normais.
- **Aceite:** um PR que corrige o código e também muda a asserção de um teste existente aparece como "mexe no teste que o julga" e não pode ser aprovado em lote; o mesmo conserto sem tocar o teste passa normal. Mordida: tirar a classificação deixa o primeiro caso aprovável em lote e o teste vermelho.

## 3. O que não entrou e por quê

| Do CÓRTEX | Motivo |
|---|---|
| Prova de mordida antes de aceitar teste novo (`prova-mordida-*.mjs`) | O `promover` do #109 já exige que o caso falhe no código velho e passe no novo (34.2) |
| Catraca de asserções | Já é o C1 |
| Âncora literal do achado | Já coberta pelo C14 no RAG; no O1 entra como regra do caçador |
| Juiz que não aprova sem veredito | Já são C0 e C3, e `veto_on_refute` no `zylos-verification` |
| Nonce de frescor, canário | Já são C20 e C11 |
| Escada de recuperação completa (`recovery-ladder.mjs`) | Não está ligada em nenhum caminho de produção do CÓRTEX |
| Shadow-git e voltar no tempo; portão como passo do plano | F32.10, F15 e F31 já cobrem |

## 4. Ordem sugerida

1. **O2 primeiro** (pequeno e protege tudo o que vier depois).
2. **O1 com O3 e O4** como o primeiro PR da trilha D.
3. **O5** quando o caçador estiver abrindo PRs com regularidade.
4. **O6 e O7** quando sobrar espaço.

## 5. Decisões (já tomadas pelo Victor em 2026-12-02)

1. **A trilha D da F33 já foi aprovada** (o zylos corrige e cria no próprio código, com PR e o "sim" do Victor; US$ 2 por dia em provedores pagos; até 3 PRs abertos). Ela é conduzida pela thread da F33 trilha A. **Estes 7 itens entram como requisitos dessa trilha D**, não como trilha nova.
2. **Orçamento:** o caçador roda **toda noite pela GhostCLI** (orçamento ilimitado para o Victor), com o juiz de **outra família de modelo**. O teto de US$ 2 por dia vale só para provedores pagos; se o caçador cair num provedor pago, ele respeita esse teto e avisa ao bater.

## 6. Método

A leitura pesada foi feita pela GhostCLI (`claude-sonnet-5-5`), em três grupos (caçador, laço do orquestrador, auditoria). A v1 desta proposta passou por uma auditoria contexto-zero (agente auditor, só leitura), que deu MUDANÇAS NECESSÁRIAS: oito descrições do CÓRTEX estavam erradas (mesmo modelo como juiz, leitor de veredito frouxo, lote inteiro derrubado, ordem do relatório, cadência semanal, hash do heldout não ligado, chave canônica e oráculos não usados pelo caçador), um item repetia a 34.2 e os aceites não mordiam. Esta v2 corrige tudo isso. O histórico das 18 noites foi conferido nos arquivos de `Documents/_CORTEX/cacada-noturna` (5 `parada-ram`, 6 `exec-falhou`, 5 achados confirmados e nenhum derrubado). Não rodei os scripts do CÓRTEX.
