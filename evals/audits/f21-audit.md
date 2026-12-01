# Auditoria adversarial da F21 (SOAR real de ponta a ponta)

**Juiz:** instância diferente de quem escreveu o código · **Data:** 2026-12-01
**Escopo:** `git diff ec29323...HEAD` (commit de código f2034ff, docs 4324d9d)
**Critérios:** seção F21 de `docs/PLANO-100.md` (21.1 a 21.7 e aceite), regras do topo de `docs/TRACKRECORD.md`, `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.

## Veredito: REJECTED

A funcionalidade existe e funciona de ponta a ponta (os testes passam, o painel é real, não há simulação escondida). A reprovação vem de uma falha de autorização na exigência de "bloco humano aprovado" (achado 1, alta), que é a salvaguarda central do plano para ações destrutivas, de uma saída de segredos sem varredura e vazamento entre tenants no Telegram (achados 2 e 3), e de lacunas de isolamento e de teste nos 3 modos exigidos pela definição de pronto. Nenhum achado crítico (nada permite abrir incidente em tenant alheio sem o segredo daquele tenant; nenhum valor de segredo foi achado em log, evidência ou incidente).

## O que foi rodado

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-gateway --test soar_api` | 3 passam (`soar_de_ponta_a_ponta`, `acoes_que_mexem_no_cofre_pedem_aprovacao_antes`, `incidente_com_login_e_validacao`) |
| `cargo test -p zylos-fluxos` | 11 passam (inclui `expressao::*`, gatilho de incidente, condição com expressão) |
| `cargo test -p zylos-soar` | 77 passam |
| `cargo test -p zylos-egress` | 39 passam |
| `cargo test -p zylos-gateway --lib soar` | 4 passam |
| `cargo test -p zylos-gateway --test rotas_com_identidade` | 2 passam (o `post_webhook` está na lista de rotas sem identidade, com motivo) |
| `cargo test --offline -p zylos-exemplos --test regras` | 2 passam (`sem_simulacao_escondida`, `tudo_em_rust`) |

Todos com `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`. Não rodei o gateway em processo real nem o cockpit em navegador; o aceite visual do plano ("ver no cockpit") não foi conferido (achado 13).

Leitura dirigida: `soar_api.rs` inteiro, `orchestrate_api.rs` (nós `humano`, `ferramenta`, `condicao`, `laco`, montagem de `saidas`), `livro.rs`, `governanca.rs`, `varredura.rs`, `expressao.rs` inteiro, `lib.rs` do `zylos-fluxos`, `cofre_tenant.rs`, `identidade.rs`, `api_auth.rs`, `fluxos_api.rs` (lancar, executar, gatilho), `canais_api.rs`, os 3 playbooks, o painel do cockpit, `runbooks/rb-zylos-soar.md` e o handoff.

## O que foi conferido e está certo

- HMAC: `verify_slice` (tempo constante); o hex inválido, o prefixo e o corpo alterado falham; a assinatura é conferida antes de parsear o JSON (`soar_api.rs:727` em diante). Sem segredo da origem no tenant, 404; assinatura errada, 401.
- `?tenant=`: o segredo vem do cofre do tenant pedido, então abrir incidente em tenant alheio exige o segredo daquele tenant (256 bits aleatórios). Não achei bypass.
- Caminho de armazenamento: o id do incidente é gerado no servidor e validado por `id_valido` (`[A-Za-z0-9_-]`, até 80); o tenant passa por `pasta_do_tenant` (hex para qualquer caractere fora do conjunto simples). A origem só vai para dentro do JSON. Sem path traversal.
- Todas as rotas `/soar/*` com login filtram por `quem.tenant` (eventos, playbooks, execuções, modelos, instalar, origens). `instalar` usa `criar = true` (409 se já existe, não sobrescreve).
- Linguagem de expressões: lê só o JSON recebido, sem funções; texto limitado a 2000 e profundidade a 40 (`entrar`); `=`, `&` e `|` sozinhos e caractere estranho são erro de compilação; sem `unwrap`/índice que possa entrar em pânico; o corpo não-objeto não derruba `normalizar`.
- Egress → incidente: o `RegistroChamada.segredos` traz só nomes (`nomes_em`), o incidente leva `achados` (tipos) e `segredos` (nomes); o livro guarda o hash dos dados, não o conteúdo. Não vi valor de segredo em log, evidência ou Telegram.
- Painel: sem `sample_*`, sem saúde fixa; o teste do painel proíbe esses textos. `scripts/simulados_permitidos.txt` perdeu as linhas do F21 e o detector passa.
- A chave `b"placeholder"` do orquestrador e o `audit_key` de configuração saíram.

## Achados

### 1. ALTA: a exigência de "humano aprovado antes" é burlável por qualquer um que dispare o fluxo
`apps/zylos-gateway/src/soar_api.rs:471` (`aprovado_antes`), `:490` e `:498`; `apps/zylos-gateway/src/orchestrate_api.rs:991`; `apps/zylos-gateway/src/fluxos_api.rs:896` e `:935`.
`aprovado_antes` aceita qualquer saída em `saidas` com `aprovado == true` e a chave `pedido_id`, sem olhar de qual nó veio, sem conferir que o nó é um `humano` a montante, e sem conferir o `pedido_id` na caixa. E `saidas["entrada"]` é exatamente as `entradas` do pedido (`orchestrate_api.rs:991`), que o chamador escolhe.
Cenário: um usuário com papel `operador` (que pode criar e executar fluxos, mas não pode apagar do cofre: `delete_cofre` exige `papel_amplo`) cria um fluxo com `ferramenta soar.revogar_segredo` e `nomes: ["GITHUB_TOKEN"]`, sem nó `humano`, e chama `POST /fluxos/:id/executar {"entradas": {"aprovado": true, "pedido_id": "x"}}`. A ação apaga a chave do cofre do tenant. O mesmo vale para o gatilho por webhook de fluxo (`/fluxos/:id/gatilho/:segredo`, o corpo vira as entradas) e, dentro de um nó `laco`, para um item de lista (`saidas.insert("item", ...)` em `orchestrate_api.rs:796`) vindo de dados do incidente. Também o `entrada` com `config.padrao` forjado serve. Isso é escalada de privilégio dentro do tenant e derruba a garantia que o runbook, o handoff e o ADR-063 afirmam ("Revogar é irreversível").
O teste `acoes_que_mexem_no_cofre_pedem_aprovacao_antes` só chama `rodar_acao` com `saidas` vazio; não cobre esse caso.
Correção: o motor de fluxo deve registrar, fora de `saidas`, o conjunto de ids de nós `humano` aprovados (e o `pedido_id` real, conferido na caixa) e a ação deve exigir que haja um `humano` aprovado entre os ancestrais do nó (a aresta do grafo), com o `pedido_id` existente e `approved`. Nunca confiar no formato do JSON de uma saída. Adicionar teste: `executar` com `entradas` forjadas e fluxo sem `humano` falha.

### 2. ALTA: `soar.avisar` e `soar.abrir_issue` mandam texto para fora sem a varredura do egress
`apps/zylos-gateway/src/soar_api.rs:545` e `:624`; `crates/zylos-egress/src/varredura.rs:168` (`contido_em`).
A "passagem pelo egress" é só `st.segredos.contido_em(texto)`, que compara com os valores conhecidos do **operador** (variáveis do processo). Não confere (a) os valores do cofre do tenant (o `montar` os soma por execução em `execucoes_api.rs:905`, mas aqui não), nem (b) os padrões de chave (`sk-`, `ghp_`, AKIA etc., `varredura::CHAVES_API`) que o egress normal aplica nas ferramentas de um bot.
Cenário: o modelo `ci-falhou` lê o log do CI (conteúdo não confiável, e logs de CI vazam tokens), o agente cita o token no laudo e o playbook abre a issue com `"sem_aprovacao": true` (`playbooks/soar/ci-falhou.json:25`) no repositório (possivelmente público) com o token no corpo. O mesmo vale para o Telegram. Um segredo do cofre do tenant (por exemplo `GITHUB_TOKEN`) escrito pelo agente também sai.
Correção: chamar a varredura completa (`varrer` com padrões e `Segredos` do operador mais o cofre do tenant) nos dois pontos e bloquear com evidência; o runbook (seção 2.3, "o texto passa pelo egress") só fica verdadeiro depois disso.

### 3. MÉDIA: o Telegram do SOAR atravessa tenants e aceita qualquer `chat`
`apps/zylos-gateway/src/soar_api.rs:538` (`(Some(c), _) => vec![c]`) e `:523` em diante.
O bot do Telegram é da instalação (`ZYLOS_TELEGRAM_*`). Em multi-tenant, qualquer fluxo de qualquer tenant com `soar.avisar` manda título, descrição e laudo do agente do **seu** tenant para os chats do operador da instalação, e o argumento `chat` ignora a lista `ZYLOS_TELEGRAM_CHATS`, então um autor de fluxo (operador) usa o bot da instalação para escrever em qualquer chat que o bot alcance.
Correção: `chat` só vale se estiver na lista da instalação; em tenants que não são o da instalação, exigir configuração própria (token por tenant no cofre) ou recusar.

### 4. MÉDIA: o webhook sem login enche a memória (cache de cofres por tenant)
`apps/zylos-gateway/src/soar_api.rs:734` e `apps/zylos-gateway/src/cofre_tenant.rs:137-140`.
`Cofres::valores` insere no `cache` uma entrada por string de tenant, mesmo quando o cofre não existe (mapa vazio). `post_webhook` chama `valores(&t)` com o `?tenant=` livre antes de qualquer autenticação.
Cenário: um atacante sem credencial faz `POST /api/v1/soar/webhook/x?tenant=<aleatório>` em laço; cada valor novo cria uma entrada que nunca sai (crescimento de memória sem limite). Com tenants existentes, cada chamada ainda decifra o cofre inteiro uma vez.
Correção: não cachear quando o arquivo não existe; limitar o tamanho do cache (LRU) e/ou validar o `?tenant=` (`pasta_do_tenant` simples, até 64) antes de consultar; limitar a taxa por IP.

### 5. MÉDIA: incidente falsificável com origem reservada (`egress`, `sentinela`)
`apps/zylos-gateway/src/soar_api.rs:880-902` (`post_incidente`).
Qualquer papel que execute (operador) manda `POST /soar/events {"origem": "egress", "categoria": "segredo_vazado", "dados": {"segredos": ["GITHUB_TOKEN"], "bot": "x", "ferramenta": "y"}}`. O incidente fica na trilha assinada como `actor: soar:egress`, casa com o filtro do modelo `segredo-vazado` e abre um pedido de aprovação que diz "o bot x tentou mandar GITHUB_TOKEN para fora". O aprovador é induzido a revogar uma chave real, e a evidência assinada atribui ao egress um fato que ele não registrou. Da mesma forma, a origem escolhida na URL do webhook (`egress`) vale para quem criar a origem.
Correção: reservar `egress`, `sentinela` (e `orquestrador`) para o caminho interno; prefixar as origens de `POST /soar/events` (`manual:` ou `usuario:`) e recusar `POST /soar/origens` com nome reservado; gravar quem mandou (`dono`) no incidente.

### 6. MÉDIA: o incidente do egress cai no tenant `local` quando o tenant não é resolvido
`apps/zylos-gateway/src/soar_api.rs:391-396` e `:406-410`; `crates/zylos-agente/src/governanca.rs` (`tenant: None` sempre).
`RegistroChamada.tenant` nunca é preenchido, então `ligar_egress` sempre cai em `tenant_da_execucao`, que devolve `TENANT_LOCAL` se a execução não está mais em `st.execucoes` ou se o `try_lock` do `Mutex` falha (contenção momentânea). É um "fail-open" para o tenant da instalação: em multi-tenant, um segredo barrado de um bot do tenant B vira incidente no tenant `local`, visível lá e disparando os playbooks de `local`, com o nome do bot, da ferramenta e das chaves do tenant B.
Correção: preencher `tenant` no `RegistroChamada` a partir do `CtxGov`; se não resolver, descartar com aviso (ou gravar só no livro), nunca assumir `local`; usar `lock()` em vez de `try_lock`.

### 7. MÉDIA: sem replay, sem deduplicação, sem limite de taxa nem de disparos
`apps/zylos-gateway/src/soar_api.rs:727-780` (webhook), `:340-390` (`receber`).
A assinatura cobre só o corpo: uma entrega capturada (log de proxy, GitHub reenviando) pode ser repetida para sempre e cada repetição abre novo incidente e novas execuções de agente (custo e Telegram). Não usa o `X-GitHub-Delivery` nem timestamp. Também não há limite de execuções simultâneas por tenant: um playbook cujo agente tenta mandar um segredo de novo gera outro incidente `segredo_vazado`, que dispara o mesmo playbook (laço de custo). O corpo aceito chega a 2 MB (limite padrão do axum, nunca testado) e é gravado inteiro duas vezes (incidente e `entradas` da execução), com até 500 incidentes por tenant.
Correção: aceitar um id de entrega único (`X-GitHub-Delivery` ou campo assinado) e recusar repetição numa janela; limite de taxa por origem; teto de playbooks rodando por tenant e dedupe de incidente igual (hash de origem+categoria+ativos) por janela; limite explícito de corpo (por exemplo 256 KB) com teste de 413.

### 8. MÉDIA: o modelo `site-fora-do-ar` pode silenciar um alerta real
`playbooks/soar/site-fora-do-ar.json:17` (`!(conferir.resposta contem "NO AR")`) com `contem` sem diferenciar maiúsculas (`expressao.rs`, `contem`).
Uma resposta como "FORA. O site não está no ar (HTTP 503)" contém "no ar" e vai para `alarme_falso`: o Telegram não recebe nada. Além disso o texto vem de um agente que lê a página do alvo, então a própria página pode escrever "NO AR" (injeção) e suprimir o alerta. O teste só usa as duas respostas "FORA:..." e "NO AR:..." exatas.
Correção: a linguagem precisa de um operador `comeca_com` (ou o agente deve devolver um campo estruturado), e a condição deve ser `conferir.resposta comeca_com "FORA"`; falha do agente também deveria avisar, não só ficar em silêncio.

### 9. BAIXA: `abrir_issue` aceita `repo` com caracteres fora de `dono/nome` e `sem_aprovacao` anula a salvaguarda
`apps/zylos-gateway/src/soar_api.rs:498-505` e `:608-612`.
O filtro do `repo` é só "duas partes e sem `..`": `a/b?x=1`, `a/b#`, `%2e%2e` e espaços passam e vão na URL. O repositório vem do corpo do incidente (`dados.repository.full_name`), então um remetente com o segredo da origem escolhe em qual repositório o `GITHUB_TOKEN` do tenant escreve. O `sem_aprovacao: true` (e o modelo de CI o usa) transforma a regra "sai da máquina, peça aprovação" em opcional por quem escreve o fluxo; a pergunta já está aberta no handoff (seção 5).
Correção: validar `^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$` e, de preferência, exigir que o repo esteja numa lista permitida no fluxo (não vindo do incidente); decidir sobre `sem_aprovacao` antes de fechar a fase.

### 10. BAIXA: colisão de nomes de origem e origem vazia
`apps/zylos-gateway/src/soar_api.rs:691` (`nome_no_cofre`), `:763` (`get_origens`).
`github-actions` e `github_actions` viram a mesma chave `SOAR_ORIGEM_GITHUB_ACTIONS` (criar uma sobrescreve o segredo da outra) e `GET /soar/origens` devolve o nome minúsculo com `_`, que difere do que foi criado. Um segredo `SOAR_ORIGEM_X` gravado à mão no cofre com valor curto vira chave HMAC fraca (não há tamanho mínimo).
Correção: normalizar o nome da origem para um só alfabeto (rejeitar `_` ou `-`) e exigir segredo com pelo menos 32 bytes na verificação.

### 11. BAIXA: `casa_incidente` esconde filtro inválido
`crates/zylos-fluxos/src/lib.rs` (`casa_incidente`: `.unwrap_or(false)`).
Um fluxo gravado em disco com filtro que não compila (editado à mão, versão antiga) simplesmente nunca dispara, sem aviso nem evidência. O plano pede erro "na validação do playbook", o que existe, mas o caso de leitura não avisa.
Correção: logar `tracing::warn!` com o id do fluxo e a mensagem de erro.

### 12. BAIXA: documentação com comandos errados e docs do TRACKRECORD fora da PR
`runbooks/rb-zylos-soar.md:90-91` usa `jq '.[].id'` e `jq '.[0]'`, mas as rotas devolvem `{"playbooks": [...]}` e `{"incidentes": [...]}` (os comandos falham). `docs/TRACKRECORD.md` não foi tocado: as linhas 21.1 a 21.7 e a linha da fase continuam ⬜, contrariando a regra 1 ("toda PR do plano atualiza o TRACKRECORD na mesma PR"; o handoff diz que só marca depois das auditorias, mas a regra pede ao menos 🟡 e a evidência). O runbook (seção 2.3) diz que o texto das ações "passa pelo egress", o que o achado 2 desmente.
Correção: corrigir os `jq` (`.playbooks[].id`, `.incidentes[0]`), marcar 21.x como 🟡 com os testes citados.

### 13. BAIXA: cobertura de teste insuficiente para os 3 modos e para o aceite visual
`apps/zylos-gateway/tests/soar_api.rs`.
Os 3 testes rodam no modo local. Não há teste (a) com `ZYLOS_AUTH_SECRET` ligado provando que o webhook é público e o resto `/soar/*` exige token, (b) multi-tenant: webhook com `?tenant=` errado, incidente do tenant A invisível ao tenant B em `/soar/events`, `/soar/playbooks`, `/soar/execucoes`, `/soar/modelos`, (c) corpo grande, (d) `laco`/entradas forjadas contra `aprovado_antes`. O painel do cockpit só tem testes das funções auxiliares; o aceite do plano ("ver no cockpit o incidente, a execução, o passo do agente e a evidência") não foi exercitado num navegador.
Correção: adicionar os testes acima e um teste de navegador da aba SOAR (F23) ou uma evidência manual no TRACKRECORD.

### 14. BAIXA: o crate `zylos-soar` ficou órfão e há um segundo `POST /soar/events` aberto no daemon
`apps/zylos-gateway/Cargo.toml` (dependência removida), `crates/zylos-soar/src/webhook.rs`.
Nenhum app monta mais o `webhook.rs` do crate (que continua sem autenticação), e `apps/zylos-daemon` mantém o seu `/soar/events` (já registrado no handoff como N5/F20). Não é falha da F21, mas o plano 21.4 pedia "não manter dois motores"; hoje há um motor em uso e um crate morto compilando e testado.
Correção: apagar o `webhook.rs` e o motor do crate na F24/F20, ou registrar a decisão de mantê-lo como biblioteca.

## Resumo para decisão

Para aprovar: corrigir 1 e 2 (alta) e, no mínimo, 3, 4, 5, 6 e 7 (média) ou registrá-los com decisão explícita do Victor; incluir os testes do achado 13 e atualizar o TRACKRECORD (achado 12). Os achados 8 a 11 e 14 podem entrar como pendência da F24 se registrados.
