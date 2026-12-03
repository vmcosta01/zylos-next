# Auditoria isolada da F21 (SOAR real de ponta a ponta), segunda rodada

**Juiz:** instância independente, que não escreveu este código · **Data:** 2026-12-01
**Escopo:** `git diff ec29323...HEAD`, só os arquivos do F21 (f2034ff implementação, 4324d9d docs, b52efb0 correções da auditoria 1)
**Critérios:** seção F21 de `docs/PLANO-100.md` (21.1 a 21.7 e aceite), regras do topo de `docs/TRACKRECORD.md`, `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.
**Auditoria anterior:** `evals/audits/f21-audit.md` (REJECTED, 14 achados).

## Veredito: REJECTED

Dos 14 achados da auditoria 1, 12 estão corrigidos de verdade (com teste) ou parcialmente; o 14 é pendência aceitável. A forja do JSON de aprovação (achado 1) foi fechada. Mesmo assim fica um achado **alto** aberto (N1): o bloco `humano` não separa quem escreve o fluxo de quem aprova, então um `operador` ainda apaga chaves do cofre do tenant, que a rota do cofre reserva a dono/admin. Há ainda 4 médios novos (N2 a N5), um deles reproduzido contra o gateway real (a deduplicação esconde um incidente legítimo). Nenhum crítico.

## O que foi rodado

Todos com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 --offline`.

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-gateway --test soar_api` | 6 passam (`soar_de_ponta_a_ponta`, `acoes_que_mexem_no_cofre_pedem_aprovacao_antes`, `saidas_passam_pelo_egress_e_telegram_e_da_instalacao`, `webhook_repetido_grande_e_limite`, `com_login_e_dois_tenants`, `incidente_com_login_e_validacao`) |
| `cargo test -p zylos-fluxos` | 11 passam |
| `cargo test -p zylos-gateway --lib soar` | 5 passam |
| `cargo test -p zylos-agente` | 32 + 3 + 35 + 1 + 3 passam (todas as suítes do crate), 0 falhas |
| `cargo test -p zylos-exemplos --test regras` | 2 passam (`sem_simulacao_escondida`, `tudo_em_rust`) |
| `cargo test -p zylos-soar -p zylos-egress` | 77 e 39 passam |
| `cargo fmt --all -- --check` | limpo |
| `cargo clippy -p zylos-gateway -p zylos-fluxos -p zylos-agente -p zylos-egress -p zylos-soar --all-targets -- -D warnings` | limpo |

Execução real contra o gateway em `http://127.0.0.1:3000` (modo local): criei a origem `auditv2` (`POST /soar/origens`), mandei dois `workflow_run` do GitHub assinados (ramos `main` e `feature-x`, mesmo repositório e workflow), testei `?tenant=` inventado (`zzz1`, `zzz2`: 404) e o webhook de origem reservada (`/soar/webhook/egress`: 404), e apaguei a origem (204). O segredo não foi impresso. **Resíduo no gateway vivo:** o incidente `inc-20261201T194849811-67c621` (origem `auditv2`) ficou gravado; não há rota para apagá-lo. Não derrubei nenhum processo. As capturas do cockpit citadas no handoff existem em `/mnt/project-files/f21-soar/` (`soar-incidentes.png`, `soar-execucoes.png`).

Não executei: o modo com login e papéis (o gateway vivo é local sem login; para o N1 e o N3 a prova é a leitura do código, com as linhas abaixo) e o cockpit no navegador.

## Os 14 achados da auditoria 1

| # | Achado (resumo) | Situação | Prova |
|---|---|---|---|
| 1 | Aprovação forjável pelas entradas | **Corrigido** (a forja do JSON); sobra o N1 | `orchestrate_api.rs:699` (`humanos_ancestrais`, só blocos de `subsystem == "humano"` pelas arestas, com `vistos` contra ciclo), `:1128-1133` (o motor monta `humanos` a partir de `saidas_agora`, só para ações `soar.*`), `soar_api.rs:568-590` (`aprovado_antes` confere o pedido na caixa: `fluxo.humano` e decidido sem recusa). IDs repetidos são barrados em `diagnosticar` (`orchestrate_api.rs:292`). Teste: `acoes_que_mexem_no_cofre_pedem_aprovacao_antes` (`tests/soar_api.rs:526-607`: pedido inexistente, `saidas["entrada"]` forjada e fluxo sem `humano` com `entradas` forjadas não revogam). O caminho positivo está em `soar_de_ponta_a_ponta` (`:451-520`). Dentro de um `laco` as ações recebem `humanos = &[]` (`orchestrate_api.rs:~846`), então falham fechado |
| 2 | `avisar`/`abrir_issue` sem varredura completa | **Corrigido** | `soar_api.rs:642-660` (`barrar_saida`: segredos do operador mais cofre do tenant com nome, mais `CHAVES_API`), chamada em `:~687` (`avisar`) e `:~786` (`abrir_issue`, título e corpo). Teste: `saidas_passam_pelo_egress_e_telegram_e_da_instalacao` (`:610-675`: valor do cofre e formato `sk-ant-` barrados, nada chega ao Telegram nem ao GitHub falsos). Sobras baixas em N8 |
| 3 | Telegram atravessa tenants e aceita qualquer chat | **Corrigido** | `soar_api.rs:~672` (tenant diferente de `local` recusa), `:~679-690` (`chat` fora de `ZYLOS_TELEGRAM_CHATS` recusa). Mesmo teste do 2 (`chat: 999` e tenant `acme`). Efeito colateral documentado no runbook (`rb-zylos-soar.md:116`): os modelos que terminam em `soar.avisar` não completam fora do tenant `local` |
| 4 | Cache do cofre cresce com `?tenant=` inventado | **Corrigido** | `cofre_tenant.rs:124-130` (sem arquivo, não entra no cache; devolve mapa vazio), `soar_api.rs:~917` (`tenant.len() > 64` antes de consultar). O `recentes` do `admitir` também se poda (`:113-122`) e só recebe tenants cujo segredo foi verificado (a admissão vem depois do HMAC). Teste: `com_login_e_dois_tenants` cobre 404 para tenant inventado e enorme; **não há teste que meça o tamanho do cache** (campo privado). Ao vivo: `?tenant=zzz1` e `zzz2` deram 404 |
| 5 | Origem reservada forjável | **Corrigido em parte** | `soar_api.rs:846-862` (`ORIGENS_INTERNAS = [egress, sentinela]`, `origem_valida` recusa), `post_incidente` `:~1070` e `dispatch_soar` (`orchestrate_api.rs:~228`) recusam. Teste: `webhook_repetido_grande_e_limite` (`/soar/events` e `/soar/origens` com origens reservadas dão 400). Ao vivo: webhook `egress` dá 404. **Não feito:** gravar quem mandou (`dono`) no incidente, que a auditoria 1 pedia; `orquestrador` não é reservada. Um operador ainda abre incidente com `origem: "github"` e `categoria: "falha_ci"` e dispara o playbook de CI (ver N6) |
| 6 | Incidente do egress cai no tenant `local` | **Corrigido** | `governanca.rs:306` (`com_tenant`) e `:~417` (`tenant: self.tenant.clone()`), `execucoes_api.rs:915` (`montar` passa o tenant), `soar_api.rs:~495-506` (sem tenant conhecido, não abre incidente em vez de cair em `local`). Único construtor de produção é o de `execucoes_api.rs:914`. O `try_lock` de `tenant_da_execucao` ficou só como reserva. Teste: `soar_de_ponta_a_ponta` e `acoes_...` exercem o egress com tenant; não há teste do tenant B especificamente (ver N3) |
| 7 | Sem replay, dedupe, limite, corpo grande | **Corrigido em parte** | `soar_api.rs:83-143` (`admitir`: janela de 10 min, 30 por minuto), `:379-398` (`receber`), `:~858` (`DefaultBodyLimit` de 256 KB na rota). Teste: `webhook_repetido_grande_e_limite` (replay devolve `repetido: true` com o mesmo id, 413 acima do limite, 429 no 31º). **Sobras:** a deduplicação esconde incidentes legítimos (N2); o limite por minuto é por tenant, sem prioridade (N4); o replay depois de 10 minutos passa (não usa `X-GitHub-Delivery`); não há teto de playbooks simultâneos |
| 8 | `site-fora-do-ar` silenciável por substring | **Corrigido em parte** | `expressao.rs:604-609` (`comeca_com`, sem diferenciar maiúsculas e ignorando espaço à esquerda), `playbooks/soar/site-fora-do-ar.json` (`!(conferir.resposta comeca_com "NO AR")`, na dúvida avisa). Teste: tabela de `operadores_e_palavras` (`expressao.rs:648-650`) e o ponta a ponta com as duas respostas. **Sobras:** falha do agente continua sem aviso (nó falha, o `avisar` nem roda); uma página hostil ainda pode induzir o agente a começar por "NO AR" (N9) |
| 9 | `repo` sem validação, `sem_aprovacao` anula a salvaguarda | **Corrigido em parte / decisão pendente** | `soar_api.rs:757-771` (`repo_valido`: `dono/nome`, alfanumérico, `-_.`, sem `..`), teste `repo: "a/b?x=1"` recusado (`tests/soar_api.rs:~665`). `sem_aprovacao: true` segue no modelo `ci-falhou.json:25` e a pergunta continua aberta no handoff (seção 5). Ver N6 para o efeito |
| 10 | Colisão de nome de origem, segredo fraco | **Corrigido em parte** | `soar_api.rs:853-860` (só `a-z`, `0-9`, `_`), `get_origens` `:~1012` devolve o nome criado. **Não feito:** tamanho mínimo do segredo na verificação (`assinatura_confere`, `:874`, aceita qualquer chave, até vazia, para um `SOAR_ORIGEM_*` gravado à mão). Baixa (N8) |
| 11 | Filtro inválido silencioso | **Corrigido** | `soar_api.rs:407-420` (`tracing::warn!` por fluxo com filtro que não compila). Sem teste (só log); aceitável |
| 12 | Docs: `jq` errados, TRACKRECORD fora da PR | **Corrigido em parte** | `runbooks/rb-zylos-soar.md:103-104` agora usa `.playbooks[].id` e `.incidentes[0]` (corrigido). **`docs/TRACKRECORD.md` não foi tocado**: 21.1 a 21.7 e a linha da fase seguem ⬜ (`:74`, `:287-293`), contra as regras 1 e 3 do próprio arquivo. Ver N5 |
| 13 | Cobertura dos 3 modos e do aceite visual | **Corrigido em parte** | Testes novos: `com_login_e_dois_tenants` (401 sem token, leitor 403, webhook público assinado, isolamento de eventos/playbooks/origens/execuções entre tenants, inclusive id de outro tenant), `webhook_repetido_grande_e_limite` (corpo grande), `acoes_...` (forja). As capturas do cockpit existem. **Falta:** teste de multi-tenant com bloco `humano` (onde está o N3) e prova no TRACKRECORD |
| 14 | Crate `zylos-soar` órfão, `webhook.rs` sem autenticação | **Pendência aceita** | Ver abaixo |

### Achado 14: a pendência é aceitável?

Sim, com a condição de registrar o prazo. Confirmei que nenhum binário monta o `webhook.rs` do crate (a dependência saiu de `apps/zylos-gateway/Cargo.toml`) e que o motor em uso é um só (`zylos-fluxos` mais `soar_api.rs`), o que cumpre o espírito do 21.4. O `POST /soar/events` do `apps/zylos-daemon` é anterior e já está registrado como N5 da F16 para F20/F26, sob o `local_guard`. O risco é só de código morto com rota sem autenticação, que ninguém serve. O handoff (seções 3 e 4) já diz que a decisão é apagar ou montar com HMAC junto com F20/F26. Falta só amarrar a F20 ou a F26 com esse item no TRACKRECORD para não ser esquecido.

## O que foi conferido e está certo

- HMAC: `verify_slice` em tempo constante, assinatura conferida antes de parsear o corpo; `x-zylos-assinatura` e `x-hub-signature-256` aceitos; assinatura errada dá 401, origem ou tenant desconhecido dá 404; `ping` do GitHub dá 200 sem abrir incidente.
- O `?tenant=` só vale com o segredo daquele tenant (o segredo vem do cofre do tenant pedido); `pasta_do_tenant` impede path traversal; o id do incidente é gerado no servidor e validado.
- `Incidentes::admitir`: o mapa `recentes` se poda a cada chamada (`retain` com expiração da janela), cada lista tem teto (30 por minuto por 10 min, no máximo 300 entradas por tenant) e só entram tenants cujo HMAC passou. Não cresce sem limite.
- `comeca_com`: só compara texto com texto (`(String, String)`), qualquer outro tipo dá falso; não casa em substring; erra para o lado de avisar no playbook do site.
- Telegram: o tenant da instalação é o único que fala por ele; o texto e o título/corpo da issue passam pela varredura.
- O livro guarda hash dos dados do incidente, não o conteúdo; os `segredos` do registro do egress são nomes, nunca valores (`nomes_em`). Não vi valor de segredo em log, evidência, incidente nem resposta.
- Painel do cockpit: sem `sample_*` nem saúde fixa; `sem_simulacao_escondida` e `tudo_em_rust` passam.

## Achados novos

### N1. ALTA: o bloco `humano` não separa quem escreve o fluxo de quem aprova (operador revoga chave do cofre)
`apps/zylos-gateway/src/soar_api.rs:593-612` (`rodar_acao` não olha o papel de quem roda nem de quem aprovou), `apps/zylos-gateway/src/orchestrate_api.rs:721-757` (`rodar_humano`: pedido sem `dono`, qualquer decisão serve), `apps/zylos-gateway/src/identidade.rs:108` (`pode_aprovar` inclui `Operador`), `apps/zylos-gateway/src/approvals_api.rs:778-810` (`decidido_por` é texto livre do corpo, não a identidade de quem decidiu), `apps/zylos-gateway/src/cofre_tenant.rs:294-299` (`delete_cofre` exige `papel_amplo`).
Cenário (modo local com `ZYLOS_AUTH_SECRET`): um usuário com papel `operador` cria um fluxo `entrada → humano ("ok?") → ferramenta soar.revogar_segredo {nomes: ["GITHUB_TOKEN", "SOAR_ORIGEM_MONITOR", "<chave do provedor>"]}` (`fluxos_api.rs:632`: operador cria fluxos), executa e, na caixa (`POST /aprovacoes/:id/decidir`, `pode_aprovar` aceita operador), aprova o próprio pedido. O `aprovado_antes` passa (pedido real, `fluxo.humano`, decidido) e `revogar` apaga as chaves. Pela rota do cofre ele não poderia (`delete_cofre` pede dono ou admin). É a mesma escalada do achado 1 da auditoria 1; o conserto fechou a forja do JSON, não a separação de funções. O texto do pedido também é do autor do fluxo, então o aprovador não é obrigado a ver o que será revogado. Não executei (o gateway vivo não tem papéis); a prova é a cadeia de linhas acima.
Correção: (a) guardar no pedido quem decidiu e o papel dele (identidade do token, nunca o `decidido_por` do corpo) e exigir, para `soar.revogar_segredo`, que o aprovador tenha `papel_amplo` e seja diferente de quem lançou a execução; (b) ou recusar a ação quando quem lançou não tem `papel_amplo` e o aprovador também não; (c) o pedido do `humano` deve citar a ação e os nomes reais (montados pelo motor a partir de `args`, não pelo autor). Teste: operador cria e aprova o próprio fluxo e a ação é recusada.

### N2. MÉDIA: a deduplicação esconde incidentes legítimos (reproduzido ao vivo)
`apps/zylos-gateway/src/soar_api.rs:107-143` (`admitir`: chave = origem, categoria, título, ativos).
Cenário: o GitHub manda `workflow_run` com falha do workflow `build` de `a/b` no ramo `main` e, 3 minutos depois, no ramo `feature-x`. O título é `GitHub Actions: build terminou com failure` e o ativo é `a/b` nos dois. No gateway real (origem `auditv2`) o segundo POST devolveu `repetido: true` com o mesmo `incidente_id`: nenhum incidente novo, nenhuma execução do playbook, nenhuma evidência. Vale também para o egress: um segundo bot (ou o mesmo, em outra execução) que tenta mandar o mesmo segredo pela mesma ferramenta em 10 minutos vira "repetido" e o `execucao_id` novo se perde; e para um alerta de monitor com o mesmo título para sites diferentes sem `ativos`. O replay do mesmo corpo (que o achado 7 queria barrar) e dois eventos distintos parecidos são tratados igual.
Correção: para replay, usar a identidade do evento (`X-GitHub-Delivery`, ou o hash do corpo bruto assinado) na chave; manter o dedupe por título só para origens internas e, nele, incluir `dados.execucao_id` ou `bot+ferramenta+passo`; quando for repetido de verdade, contar a ocorrência (`ocorrencias += 1` no incidente) e gravar uma evidência, em vez de calar. Teste: dois `workflow_run` com `head_branch` diferentes geram dois incidentes.

### N3. MÉDIA: o pedido do bloco `humano` nasce sem tenant (multi-tenant quebrado e cruzando tenants)
`apps/zylos-gateway/src/orchestrate_api.rs:721-757` (`rodar_humano` cria o pedido com `ponte.store.create(...)` no store sem escopo, sem `tenant`, e a função nem recebe o tenant); `crates/zylos-approval/src/store.rs:15` (pedido sem tenant conta como `local`); `apps/zylos-gateway/src/approvals_api.rs:~784` (`do_tenant(&identidade.tenant)`).
Cenário (multi-tenant): o playbook `segredo-vazado` de `acme` pede "Revogar?". O pedido vai para o tenant `local`: as pessoas de `acme` não o veem nem decidem (404); quem decide é um aprovador do tenant `local`, que enxerga o texto do pedido (nome do bot, nomes dos segredos, ferramenta de `acme`) e libera a revogação no cofre de `acme`. Sem ninguém no `local`, a execução espera 1 hora (`espera_segundos`) e falha. É código herdado do F18, mas o F21 depende dele para a salvaguarda e a definição de pronto pede os 3 modos; `com_login_e_dois_tenants` não cobre nenhum bloco `humano`.
Correção: passar `ctx.quem` a `rodar_humano` e criar o pedido com `tenant` e `dono` (como `caixa_aprovacoes.rs:134` já faz para execuções de agente), e ler com `do_tenant` em `aprovado_antes`. Teste: playbook de `acme` com `humano` pede aprovação visível só em `acme`.

### N4. MÉDIA: o limite por minuto é um balde único por tenant e o egress descarta calado
`apps/zylos-gateway/src/soar_api.rs:107-143` (`MAX_POR_MINUTO = 30` por tenant, sem separar origem nem severidade); `:521` e `:546` (`let _ = receber(...)`, a falha vira nada).
Cenário: um monitor que dispara 30 alertas de títulos diferentes por minuto (ou um operador em laço) ocupa o balde do tenant. O incidente crítico `segredo_vazado` do egress, ou a remediação da Sentinela, recebe `Limite` e é descartado sem rastro (o `warn` do `receber` é o único registro, e o livro não ganha evidência), ou seja, justo o evento que pede revogação some.
Correção: balde por origem (ou isentar origens internas e severidade crítica); quando descartar, gravar evidência `soar_incidente_descartado` com origem e motivo; e logar o erro do `receber` do egress e da Sentinela em vez de `let _`.

### N5. MÉDIA: aceite e regras do TRACKRECORD não cumpridos
`docs/TRACKRECORD.md:74`, `:287-293`, `:296`; handoff `docs/handoffs/HANDOFF_F21.md` (cabeçalho: "só marca depois das auditorias").
A regra 1 pede atualizar o arquivo na mesma PR e a regra 3 define 🟡 para "entregue, aguardando auditoria". As 7 tarefas e a linha da fase seguem ⬜ sem evidência, apesar de haver implementação, testes e capturas. A auditoria 1 já tinha apontado (achado 12) e só os `jq` foram corrigidos.
Correção: marcar 21.1 a 21.7 como 🟡, citar os testes e as capturas em `/mnt/project-files/f21-soar/` na coluna Evidência, deixar o aceite da fase desmarcado até a próxima auditoria, e registrar o achado 14 como pendência da F20/F26.

### N6. BAIXA: `sem_aprovacao` permite a qualquer operador usar o `GITHUB_TOKEN` do tenant em qualquer repositório
`apps/zylos-gateway/src/soar_api.rs:613-619` e `:774-810`; `playbooks/soar/ci-falhou.json:25`.
Quem cria fluxos (operador) escreve `soar.abrir_issue` com `"sem_aprovacao": true` e `repo` à vontade, ou abre um incidente com `origem: "github"` pela API para disparar o playbook do modelo, e a issue sai com o token do cofre sem humano e sem nunca ler o cofre. O texto passa pelo egress e o `repo` é validado, então o dano é escrever issues, não vazar o token. A decisão do handoff (seção 5) continua pendente e agora ela também é uma questão de papel.
Correção: decidir antes de fechar a fase; sugestão: `sem_aprovacao` só vale se o autor do fluxo tem `papel_amplo`, e o `repo` deve vir de uma lista fixa no fluxo, não do incidente.

### N7. BAIXA: o webhook revela quais origens e tenants existem
`apps/zylos-gateway/src/soar_api.rs:~917-950`.
Origem inexistente ou tenant sem cofre dá 404; origem existente com assinatura errada dá 401. Quem não tem credencial descobre, por tenta e erro, quais tenants têm uma origem `monitor`. O comentário do handler diz o contrário ("não dizem qual dos dois falhou além do status").
Correção: devolver o mesmo status (401) nos dois casos, depois de gastar o mesmo tempo (HMAC com chave dummy).

### N8. BAIXA: sobras de varredura e de chave fraca
`apps/zylos-gateway/src/soar_api.rs:642-650` (`barrar_saida` cai em "só segredos do operador" se o cofre não abre, por `.unwrap_or_default()`); `:~786` (`rotulos` e `chat` de `abrir_issue`/`avisar` saem sem varredura); `:874` (`assinatura_confere` aceita segredo curto ou vazio gravado à mão como `SOAR_ORIGEM_*`).
Correção: falhar fechado se o cofre não abre; varrer `rotulos`; exigir segredo de pelo menos 32 bytes.

### N9. BAIXA: o modelo do site e o filtro ainda enganam em casos de borda
`playbooks/soar/site-fora-do-ar.json:9` (`titulo contem "down"` casa "markdown" e "download"), `:17` (agente que falha não avisa; página hostil pode induzir a resposta "NO AR").
Correção: filtro por `categoria == "site_fora"` ou palavra inteira; ramo de falha do agente que avisa que não conseguiu conferir.

## Resumo para decisão

Para aprovar: corrigir o N1 (alta) e levar em conta o N3 e o N2 (médios que atingem justamente a aprovação e a deduplicação); N4 e N5 são rápidos. N6 a N9 e o achado 14 podem entrar como pendência da F24/F26 se forem registrados. Os 12 achados anteriores que estão corrigidos têm teste que prova; o que sobra deles (replay depois de 10 min, `dono` no incidente, segredo mínimo, falha do agente do site) está coberto por N2, N4, N8 e N9 acima.
