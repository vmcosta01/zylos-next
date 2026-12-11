# Ideias do gstack e do pstack para o zylos (proposta F54, 2026-12-11)

**Status:** aprovada pelo Victor em 2026-12-11 (os 17 itens); seção F54 no `PLANO-100.md`.
**Créditos:** gstack (Garry Tan, MIT), pstack (Lauren Tan / Cursor, MIT), mattpocock/skills (Matt Pocock, MIT). O zylos só aproveita ideias, reescritas em Rust. Nenhum código é copiado.

## Como foi feito

- **gstack:** `garrytan/gstack`, commit `433f67e` (2026-12-11), TypeScript/Bun, ~5.800 arquivos. Antes ele só tinha passado por uma triagem de 5 linhas (catálogo, lote 023). Desta vez o código foi lido inteiro, menos testes, fixtures e imagens: 36 pacotes (~13 MB), uma ficha por pacote feita pelo GLM-5.3 na GhostCLI.
- **pstack:** `cursor/plugins/pstack` v0.15.51 (2026-12-10), a versão oficial do Cursor. Em 02/12 analisamos a versão antiga (`backnotprop/pstack`, relatório `pacote-metodo-report.md`). Desta vez foram lidas as 3 partes do plugin, marcando só o que é novo.
- **mattpocock/skills:** foi analisado em 03/12 (F38). Desde então entraram 27 commits pequenos; as lições úteis estão no fim.
- **Karpathy:** nenhum repositório novo ou atualizado depois da análise de 09/12 (F43). As últimas mudanças são nanochat em 07/09, micrograd em 03/08 e autoresearch em 26/03. Os outros repositórios já foram triados no catálogo.
- **Rascunho:** GPTAstra. **Conferência no código do zylos:** grep no `master` 5417c3d. **Revisão e versão final:** Opus 5.5. **Auditoria:** Fable 5.2 (7 apontamentos, 5 aplicados). Fichas e pacotes ficam fora do repositório.

## O que são

- **gstack:** é a "fábrica" de PRs de agentes do presidente da Y Combinator. Tem guarda contra comandos destrutivos, revisão por vários leitores que só aceita achado com prova, fila de merge em trem, orçamento com reserva e planejamento que respeita as palavras do dono. Ele mede tudo em público: o guarda pegou 98,1% de 948 comandos destrutivos ao repassar 254 mil comandos reais, e o painel de revisão achou 78,9% dos bugs plantados, contra 42,2% de uma leitura simples (Opus 5.5). Também apaga o que perde nas medições (tirou `/investigate` e `/cso`).
- **pstack:** é um método de trabalho para agentes, em Markdown e scripts. As novidades sobre a versão antiga: `worker.md` obrigatório para subagentes; veredito dado só por quem não escreveu o código; "reproduzir 2 vezes antes e 2 depois"; automação Benny de triagem de bugs; ablação cega para testar skills; checklist antes de confiar num número; `/correct`.

## Resumo em uma página

São **17 itens, cerca de 49 dias**, em 4 temas. Os 3 urgentes (P0) atacam dores que o zylos já teve:

1. **54.1 Scanner de repositório hostil.** Os bots e o assimilador clonam repositórios de terceiros. Um repositório pode trazer armadilhas que rodam código só de ser aberto pelo git.
2. **54.2 Guarda antes do push contra vazamento.** O zylos-next é público e já vazou caminhos pessoais (PR #145).
3. **54.3 Recibo de saída gravado antes do envio.** Hoje o zylos confere o que sai, mas não deixa um rastro encadeado de cada envio.

O resto deixa a revisão automática à prova de chute, torna a fila de merge mais barata e mais honesta (a maior dor do projeto) e traz disciplina de execução.

---

## Tema A: segurança

### 54.1 Scanner de repositório hostil · P0 · 3 dias
- **O que é:** antes de abrir um repositório de fora, o zylos procura armadilhas nele. Um `.git/config` com `fsmonitor` ou `filter`, um alias do git que começa com `!`, hooks executáveis, um `.gitattributes` com filtro, um devcontainer com `privileged` ou `docker.sock`, ou configurações com `bypassPermissions` podem rodar código só de o git ou o editor abrirem o repositório.
- **Como no zylos:** um módulo de verificação usado pelo `zylos-assimilator` e pelo `zylos-agente/src/worktree.rs` (hoje ele só confere `fsmonitor` em alguns pontos). Os parsers são lineares e têm limite de profundidade. Achado grave bloqueia a abertura; achado leve abre o repositório sem rodar nada dele.
- **Por que vale:** o gstack trata todo repositório de terceiros como hostil (`lib/repo-trap/*`). No grader do eval-plan ele usa uma cópia limpa do `.git`, sem hooks, filtros nem fsmonitor.
- **Relação:** protege a F33 trilha B (assimilador), a 39.109 e os bots que clonam repositórios.
- **Pronto quando:** 6 repositórios-armadilha de teste (um por tipo) são barrados antes de qualquer comando git que rode código, e 6 repositórios normais passam.

### 54.2 Guarda antes do push contra vazamento de dados pessoais · P0 · 3 dias
- **O que é:** antes de cada push, o zylos varre só os commits que ainda não foram publicados. Procura caminhos de pasta pessoal (`C:\Users\<nome>`, `/home/<nome>`), ids internos e segredos. Num repositório público, achado = recusa. Num privado, achado = aviso. Uma exceção só vale se estiver gravada na branch base, com o SHA completo do commit.
- **Como no zylos:** um hook de pre-push em `zylos-prs` (`git.rs`, `seguranca.rs`) que reaproveita a varredura do gitleaks (PR #208) e o `zylos-egress/mascara.rs`. Recibos e relatórios públicos são varridos campo a campo.
- **Por que vale:** no gstack, o `sealed-guard` aplica a política "base ∪ push", que só pode apertar, e o `publicReceiptLeaks` varre os recibos procurando caminhos de casa.
- **Relação:** completa a PR #145 (limpeza de caminhos) e o gitleaks (#208). Reforça a 26.1.
- **Pronto quando:** um push com um caminho de pasta pessoal num arquivo rastreado é recusado no repositório público com a linha apontada, e passa (com aviso) num privado.

### 54.3 Recibo de saída gravado antes de cada envio · P0 · 3 dias
- **O que é:** antes de qualquer dado sair da máquina (provedor de IA, web, conector), o zylos grava um recibo com destino, tamanho, hash e consentimento real, encadeado ao recibo anterior. Destino sensível sem recibo gravado = não envia. Um teste de CI falha se alguém criar um destino novo de rede sem passar pelo recibo.
- **Como no zylos:** em `zylos-egress` (`checker.rs`), gravando no `zylos-evidence-ledger`. O teste de CI procura chamadas de rede fora do caminho com recibo.
- **Por que vale:** no gstack (`lib/egress-receipt.ts`), o recibo vem antes do envio, destinos sensíveis falham fechados e um teste de "fiação" barra destino novo sem recibo. Hoje o zylos tem a verificação (14.3) e o recibo HMAC de ferramenta (35.1), mas não esse rastro de cada envio.
- **Relação:** completa a 14.3 e a 35.1.
- **Pronto quando:** o teste de CI falha ao adicionar uma chamada de rede nova sem recibo, e um teste gera 3 envios seguidos e confere que o recibo de cada um aponta para o hash do anterior.

### 54.4 Truques de disfarce de comando e medição do guarda · P1 · 3 dias
- **O que é:** o classificador de risco já pega `eval`, `sudo` e `xargs` com script calculado. Faltam dois truques: `${IFS}` (separador escondido) e `base64 -d | sh` (decodificar e rodar). Além disso, o guarda passa a ser medido contra um arquivo grande de comandos reais anonimizados, como o gstack faz.
- **Como no zylos:** regras novas em `zylos-risco-comando`, mais uma bancada que repassa comandos gravados (sem dados pessoais) e publica quantos destrutivos foram pegos.
- **Por que vale:** gstack, `check-careful.sh`: o tripwire de ofuscação manda perguntar. O guarda deles pegou 98,1% (930 de 948) ao repassar 254 mil comandos. A regra `git clean -f` só pergunta se a árvore está suja, o que corta falso positivo.
- **Relação:** reforça a 34.1.
- **Pronto quando:** `${IFS}` e `base64 -d | sh` exigem aprovação, e a bancada publica a taxa de acerto do guarda.

### 54.5 Identidade de processo que não confunde PID reciclado · P1 · 2 dias
- **O que é:** o sistema operacional reaproveita números de processo. Antes de matar um processo "órfão", o zylos confere o número, a hora de início e o comando. Daemon ocupado não é daemon morto: o zylos nunca mata sozinho um processo que só está lento.
- **Como no zylos:** `apps/zylos-daemon/src/supervisor.rs` e `processo.rs` passam a guardar (id de boot, hora de início, pid).
- **Por que vale:** gstack, `crew-local-state.ts` e `cli.ts reapRecordedChromium`: o reaper só mata quando PID, hora de início e linha de comando batem.
- **Relação:** reforça a F20 (daemon como serviço) e a 37.15 (fluxos com muitos agentes).
- **Pronto quando:** num teste, um processo novo que herdou o PID de um agente encerrado não é morto.

### 54.6 Skill aprendida entra em quarentena · P1 · 3 dias
- **O que é:** uma skill ou regra que o zylos aprende sozinho começa em quarentena. Só passa a valer depois de 3 usos sem alerta e de uma nota positiva de um verificador. Isso evita que uma página ou um repositório "ensine" algo malicioso que fica para sempre.
- **Como no zylos:** um estado `quarentena` na `zylos-evolucao` (F33 trilha A) e nas skills geradas (34.8), com promoção só pelo critério acima.
- **Por que vale:** gstack, `browse/src/domain-skills.ts`: a nota maior que 0 é uma trava proposital ("dead-man switch") contra envenenamento de memória. O host vem sempre da aba ativa, nunca do argumento do agente.
- **Relação:** reforça a F33 trilha A e a 34.8. Conversa com a F52 (52.1, ciclo de vida dos fatos aprendidos).
- **Pronto quando:** uma skill aprendida a partir de uma página com instrução maliciosa nunca sai da quarentena no teste.

---

## Tema B: revisão de código que só aceita prova

### 54.7 Bloqueador só com evidência literal · P1 · 4 dias
- **O que é:** o revisor automático só pode barrar um PR se apontar `caminho:linha`, copiar o trecho exato (o zylos confere no arquivo) e dizer o gatilho. "E se acontecer...?", estilo e paranoia de nulo são recusados com motivo tipado.
- **Como no zylos:** `zylos-prs/src/revisor.rs` e `revisao.rs`, com o sintetizador da 50.2.
- **Por que vale:** gstack, `review-precision.ts evaluateBlockerGate`, com os motivos `speculative_what_if`, `style_or_nit`, `defensive_null_paranoia` e `low_confidence`. O painel com essas regras achou 78,9% dos bugs plantados, contra 42,2%.
- **Relação:** reforça a 50.1, a 50.2 e a 37.17. Depende da 50.2 (sintetizador) estar pronta.
- **Pronto quando:** um achado com âncora falsa ou citação que não existe no arquivo é descartado automaticamente.

### 54.8 Revisor prova que leu o código certo · P1 · 2 dias
- **O que é:** o revisor cola na primeira linha da resposta o identificador da árvore do código (`HEAD^{tree}`). Se não bater com a árvore pedida, a revisão não conta.
- **Como no zylos:** `zylos-prs/src/revisor.rs`.
- **Por que vale:** gstack, `review-brief.ts checkReviewedTree`. Mata o caso "revisou outro checkout".
- **Relação:** reforça a 37.17.
- **Pronto quando:** uma revisão com a árvore errada é marcada como inválida e refeita.

### 54.9 Decisão de gancho lida com rigor · P1 · 2 dias
- **O que é:** quando um gancho responde "permitir/perguntar/negar", o zylos lê a resposta com um leitor JSON estrito. Resposta ilegível = negar.
- **Como no zylos:** `zylos-ganchos/src/rodar.rs`.
- **Por que vale:** gstack, `hook-extract.sh` (bug #1060): o extrator antigo, por busca de texto, deixava passar `bash -c "rm -rf /"`.
- **Relação:** reforça a 37.3.
- **Pronto quando:** 10 respostas malformadas de teste resultam todas em "negar".

### 54.10 Cartão de valor de cada teste gerado · P1 · 2 dias
- **O que é:** cada teste que um agente escreve vem com um cartão de 4 campos: o que protege, que erro o quebraria, por que os testes atuais não bastam e o que um teste verde **não** prova. Teste sem cartão, ou que só repete outro, é podado.
- **Como no zylos:** na geração de testes (34.2, `zylos-regressao`) e no revisor.
- **Por que vale:** gstack, `ship/sections/test-coverage.md` e `plan-eng-review` (value cards, `no_claim`).
- **Relação:** reforça a 34.2.
- **Pronto quando:** um teste gerado sem o campo "não prova" é rejeitado.

---

## Tema C: fila de merge e CI (a maior dor do projeto)

### 54.11 Trem de merge com um gate só e a "regra da árvore" · P1 · 7 dias
- **O que é:** até 5 PRs prontos entram num trem e dividem uma única rodada de CI pesado no topo. Cada um entra só se o topo do branch não mudou. Se a diferença for só versão ou CHANGELOG ("carimbo"), o verde é reaproveitado. A versão é carimbada só na hora do merge, o que acaba com conflitos de versão entre PRs.
- **Como no zylos:** `zylos-prs/src/fila.rs` e `ci.rs`, com merge em memória (`git merge-tree`) e comparação por patch-id.
- **Por que vale:** gstack, `captain` + `ship-queue-train*.ts`: um gate pago para N PRs, `--match-head-commit`, carimbo na hora do merge. Hoje o zylos faz lotes com divisão ao meio, mas roda o CI inteiro de novo a cada mudança.
- **Relação:** estende a 37.1.
- **Pronto quando:** num trem de 4 PRs, o CI pesado roda uma vez, e um PR que só mudou o CHANGELOG não dispara CI novo.

### 54.12 Achar o culpado de um trem vermelho e limitar o rerun · P1 · 3 dias
- **O que é:** se o trem falha, o zylos roda só os testes que falharam em cada prefixo (T0, T0+T1, ...) e aponta o PR culpado, em vez de desmontar tudo. Teste instável ganha exatamente 1 nova tentativa. Se passar, vai para um registro de "instáveis". Se falhar de novo, é falha real. Uma rodada diária corrige a pior causa repetida.
- **Como no zylos:** `zylos-prs/src/ci.rs` (hoje já tem a `chave_rerun`) e um registro de instáveis.
- **Por que vale:** gstack, `classifyBisect` e `captain/templates/flaky-ledger.md`. A regra do rerun único evita retry infinito e força correção real.
- **Relação:** estende a 37.1 e complementa a 54.11.
- **Pronto quando:** num trem de teste em que o 3º PR quebra, o 3º é apontado e os outros seguem.

### 54.13 Verde de CI só do commit exato, e "zero testes" é falha · P1 · 2 dias
- **O que é:** um verde só vale para o commit exato. Se existe uma rodada mais nova vermelha no mesmo commit, o verde antigo é vetado. Rodada herdada de tentativa anterior não conta. E "sucesso" com 0 testes executados é falha (ZERO-RUN).
- **Como no zylos:** `zylos-prs/src/ci.rs`, com paginação completa e dedupe por check.
- **Por que vale:** gstack, `run-evidence.ts` (`newer_run_vetoes`, `ownAttempt`) e `ship-bin-common.ts` (ZERO-RUN). Também separa falha do ambiente (exit 127, disco cheio, 429) de falha do código (`pregate/environment.ts`).
- **Relação:** reforça a 37.1 (vigia de CI).
- **Pronto quando:** um job verde com contador de testes zerado bloqueia o merge com o aviso ZERO-RUN.

### 54.14 Fila congela quando o master fica vermelho · P2 · 1 dia
- **O que é:** se o master quebra, nada mais entra até consertar. O zylos congela a fila e avisa.
- **Como no zylos:** `zylos-prs/src/fila.rs`.
- **Por que vale:** gstack, "backstop + freeze" do captain.
- **Relação:** reforça a 37.1.
- **Pronto quando:** um master vermelho pausa a fila no teste.

---

## Tema D: método de trabalho

### 54.15 Palavras do Victor como fonte da direção · P1 · 3 dias
- **O que é:** se um agente quiser contrariar o que o Victor pediu ou cortar escopo, precisa citar a frase exata do Victor que permite isso. Sem a citação, a tarefa original continua. "Faça" só autoriza itens automáticos, nunca mudança de escopo, custo ou direção.
- **Como no zylos:** `zylos-agente/src/objetivo.rs` (37.8) e o coordenador de projetos (F31), conferindo a citação contra as mensagens gravadas.
- **Por que vale:** gstack, `autoplan-owner-text.ts` (`ruledByOwner`, casar pelo menos 60% dos termos com uma resposta real gravada) e `autoplan-carry.ts` (`isDoIt`).
- **Relação:** reforça a 37.8 e a F42 (jeito Claude de trabalhar).
- **Pronto quando:** um agente que corta escopo sem citar o Victor é barrado e segue com a tarefa inteira.

### 54.16 Reproduzir o erro 2 vezes antes e 2 depois do conserto · P1 · 3 dias
- **O que é:** para consertar um bug, o agente primeiro mostra o erro acontecendo 2 vezes pela interface real. Depois do conserto, mostra 2 vezes que sumiu. Sem reprodução, não há conserto.
- **Como no zylos:** um passo obrigatório no ciclo de correção (F33 trilha C, 33.15) e na skill de depuração, com o registro das 4 rodadas.
- **Por que vale:** pstack, `reproduce-and-fix-issues/SKILL.md` e `verify-existing-fix.md`.
- **Relação:** reforça a 33.15 e a 42.12.
- **Pronto quando:** um PR de conserto sem as 4 rodadas registradas é bloqueado.

### 54.17 Regras que chegam aos subagentes e lições do mattpocock · P2 · 3 dias
- **O que é:** todo subagente começa lendo o `worker.md` do projeto, porque regras que só carregam por comando não chegam ao filho. O veredito de um trabalho é sempre dado por quem não o escreveu. E 4 lições novas do mattpocock/skills:
  - a entrevista (grilling) só termina com todos os fatos conferidos;
  - não fazer perguntas enquanto subagentes ainda exploram;
  - a passagem de bastão começa com data e hora e manda conferir branches e PRs antes de agir;
  - o agente pai delega até a depuração, para o contexto dele durar.
- **Como no zylos:** `zylos-agente/src/subagentes.rs` (37.13) e as skills do pacote de método (34.9).
- **Por que vale:** pstack, `skills/poteto-mode/worker.md` e `playbooks/autopilot-full.md`. mattpocock, changesets entre os commits `fe3b143d` e `de544d8` (2026-12-10).
- **Relação:** reforça a 37.13 e a 34.9 (que hoje está 🟡 porque as skills do pacote ainda não existem).
- **Pronto quando:** um subagente obedece uma regra que existe só no `worker.md`.

---

## Já coberto pelo plano (não vira item novo)

- Juntar achados repetidos e o sintetizador de revisões: 50.2. Gravidade que não se rebaixa: 50.3.
- Contrato de PR pronto e lotes da fila: 37.1 (a 54.11 traz só o que falta).
- Política do portão lida da base: 32.8. Orçamento aprovado com reserva: 35.2. Recibo de ferramenta: 35.1.
- Roteamento de skills por nome: 34.21. Filtro de dados sensíveis antes do provedor: 35.7.
- Pedidos vindos do GitHub e triagem: 43.1 (o Benny do pstack é parecido; fica como ideia para a 43.x).
- Portão anti-sorte e laço noturno medido: 44.12 e 43.14 (cobrem a "ablação cega" e o "checklist antes de confiar num número" do pstack).

## O que não copiar e por quê

- O código em TypeScript/Bun: o zylos é todo em Rust.
- iOS, App Store, design e PDF do gstack: fora do foco atual.
- A simulação de trens com Mersenne Twister: o volume de PRs do zylos não justifica. O bisect real (54.12) resolve.
- O cache de build determinístico que compara artefatos byte a byte: caro, e o ganho aparece depois da 54.11.
- As provas formais em Lean e os statecharts do pstack: pesados demais agora. Os testes de propriedade já previstos bastam.
