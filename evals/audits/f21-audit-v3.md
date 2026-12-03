# Auditoria F21 v3 (juiz isolado, sem ter escrito o código)

**Veredito: APPROVED** (0 críticos, 0 altos abertos; 0 médios novos; 3 baixos novos, todos aceitáveis como pendência registrada).

Escopo: conferir as correções do commit `81d3ca6` (achados N1, N2, N3, N4, N8, N9 da v2; N5 só se registra), tentar furar o N1 e procurar regressões. Não editei código e não li nem imprimi segredos.

## O que rodei

| Comando | Resultado |
|---|---|
| `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test -p zylos-gateway --test soar_api` | 6 passaram, 0 falharam (`acoes_que_mexem_no_cofre_pedem_aprovacao_antes`, `com_login_e_dois_tenants`, `incidente_com_login_e_validacao`, `saidas_passam_pelo_egress_e_telegram_e_da_instalacao`, `soar_de_ponta_a_ponta`, `webhook_repetido_grande_e_limite`) |
| `cargo test -p zylos-gateway --lib -- approvals soar` | 25 passaram, 0 falharam (inclui `humano_que_guarda_o_cofre_pede_papel_amplo`) |
| `cargo test -p zylos-fluxos` | 11 passaram, 0 falharam |
| `cargo test -p zylos-exemplos --test regras` | 2 passaram (`tudo_em_rust`, `sem_simulacao_escondida`) |

Não rodei o gateway vivo com login nem o cockpit no navegador; a prova do N1 e do N3 é a leitura do código somada aos testes acima.

## Tabela de conferência

| Achado v2 | Estado | Onde está o código | Teste que prova |
|---|---|---|---|
| N1 (alta): operador aprova a própria revogação | **Corrigido** | `orchestrate_api.rs:700` (constante), `:703-708` (`guarda_revogacao`: o `humano` é ancestral de alguma `ferramenta soar.revogar_segredo`), `:1159-1166` (o laço de execução sobrescreve `exige_papel_amplo` em todo nó `humano`, depois de `preencher`, então o `false` do autor é descartado), `:757-766` (`rodar_humano` grava a marca no `arguments_json`), `approvals_api.rs:489-502` (`aplicar_decisao` dá 403 se `!papel_amplo()` e o pedido é `fluxo.humano` marcado), `soar_api.rs:582-610` (`aprovado_antes(..., true)` só aceita pedido marcado, chamado em `:628`) | `approvals_api.rs` `humano_que_guarda_o_cofre_pede_papel_amplo` (operador 403 e pedido segue `pending`; humano comum o operador decide; admin decide o marcado); `tests/soar_api.rs:493` (o pedido real do playbook sai marcado e com tenant `local`); `acoes_que_mexem_no_cofre_pedem_aprovacao_antes` (`:530`) segue verde |
| N2 (média): dedupe escondia incidente legítimo | **Corrigido** | `soar_api.rs:111-125` (chave inclui `dados`, sem `execucao_id`, `passo`, `recebido_em`, `instante`) | `tests/soar_api.rs:710-740` (dois `workflow_run` de ramos diferentes dão `repetido: false` e ids diferentes); o replay idêntico segue `repetido: true` |
| N3 (média): pedido do `humano` sem tenant | **Corrigido** | `orchestrate_api.rs:754-772` (`store.do_tenant(tenant)`, `tenant` e `dono` de quem roda), `soar_api.rs:582-598` (`aprovado_antes` lê no store do tenant) | Só no modo local (`tests/soar_api.rs:494`, `tenant == "local"`). Não há teste com dois tenants e bloco `humano` (ver B2) |
| N4 (média): limite por minuto calava o egress | **Corrigido** | `soar_api.rs:145-149` (`origem_reservada` fica fora do limite) | `tests/soar_api.rs:772-780` (balde cheio, e o incidente do egress entra) |
| N5 (média): TRACKRECORD | **Só registrar**: ainda aberto, o ajuste vem depois desta auditoria. Hoje `docs/TRACKRECORD.md:74` mostra F21 com `7 | 0 | 🟡` e a seção `:283-295` segue sem fechar as tarefas | n/a |
| N8 (baixa): varredura | **Corrigido** | `soar_api.rs:665-675` (`barrar_saida` falha fechado se o cofre não abre), `:808-812` (os `rotulos` da issue são varridos) | `saidas_passam_pelo_egress_e_telegram_e_da_instalacao` verde. Não há teste específico do cofre indisponível nem dos rótulos (baixo) |
| N9 (baixa): filtro do site casava `down` em `markdown/download` | **Corrigido** | `playbooks/soar/site-fora-do-ar.json` (nenhuma ocorrência de `down` no filtro) | `modelos_validos` (lib) e `soar_de_ponta_a_ponta` verdes |

## Tentativas de furar o N1

| Tentativa | Resultado |
|---|---|
| O autor põe `exige_papel_amplo: false` no payload do `humano` | Barrado: o motor sobrescreve a chave em `orchestrate_api.rs:1164` para todo nó `humano`, e `rodar_humano` lê o valor já sobrescrito. O autor também não consegue escrever o campo dentro de `dados`, porque a chave fica fora de `dados` no JSON do pedido |
| O autor põe `true` | Inócuo (só endurece) |
| Criar o pedido por `POST /approvals` (`create_approval`) com `tool_name: fluxo.humano` e marca `false` | Não adianta: o `pedido_id` que a revogação aceita vem só da saída do nó `humano` ancestral montada pelo motor (`orchestrate_api.rs:1176-1181`), não do chamador |
| `humano` dentro de `laco` | Recusado em `rodar_laco` (`:835`) |
| `soar.revogar_segredo` dentro de `laco` | Falha fechado: o laço chama `rodar_no` com `humanos = &[]` (`:872`), então `aprovado_antes` é falso. `saidas["entrada"]` forjadas não contam (v1) |
| Revogar com `humano` ancestral não marcado | Impossível: `guarda_revogacao` e `humanos_ancestrais` usam a mesma travessia, então todo ancestral `humano` de uma revogação é marcado |
| `humano` pulado (ramo da condição) | A revogação depende dele e também é pulada |
| Outras rotas de decisão | As 4 rotas (`/approvals/resolve`, `/approval/resolve`, `/aprovacoes/:id/decidir`, `/aprovacoes/grupos/:hash/decidir`) chamam `aplicar_decisao` com a identidade (`approvals_api.rs:584, 643, 817, 877`); é o único chamador de `decidir_com_regra`. Na decisão em grupo, o 403 vira `falhas` e os demais seguem |
| Regra "lembrar sempre" | `rodar_humano` não consulta regra: `regra_que_cobre`/`auto_resolve` só são usados na criação por `POST /approvals` e na caixa dos agentes, e o motor não lê `/approvals`. Marcado só sai de `AllowAlways` por dono/admin |
| Telegram/canais (`canais_api.rs`) | Decidem a execução do agente (`execucao_id`), que nunca é pedido `fluxo.humano` |
| Sentinela (`sentinel_runtime.rs:738`) | Decide só o pedido da própria remediação (mapa interno), não um `fluxo.humano` |
| Desktop | Sem rota de decisão própria (só `auditoria.rs` nomeia as mesmas rotas) |
| Modo local sem login | `Identidade::local()` é `DonoTenant`, então decide; correto |
| Papel `aprovador` | `pode_aprovar` mas não `papel_amplo`: recebe 403 nos marcados. Coerente com a regra do cofre |

Conclusão: não consegui forjar nem decidir como não-dono/admin um `humano` que guarda a revogação.

## Pendências registradas como baixas no handoff

Aceitáveis como pendência, com o registro que já existe no handoff:

- N6 (`sem_aprovacao` usa o `GITHUB_TOKEN` do tenant): decisão de produto aberta (seção 5 do handoff), sem vazamento de valor porque o `barrar_saida` varre título, corpo e rótulos. Aceitável.
- N7 (404 vs 401 revela origem existente): exige conhecer o tenant e a origem; informação de baixa utilidade. Aceitável.
- `decidido_por` vindo do corpo da decisão: é do F15; o papel de quem decide agora é conferido, mas a trilha continua com nome declarado. Aceitável, mas amarrar à F20/F26 (ver B3).
- Replay depois de 10 min e falta de teto de playbooks simultâneos: o limite por minuto segura as origens externas. Aceitável, ver B1 para a origem interna.
- Achado 14 (`webhook.rs` do crate sem HMAC, não montado) e `POST /soar/events` do daemon: código morto sem binário que o sirva e já amarrado à F20/F26 no TRACKRECORD (`:654`). Aceitável.

## Achados novos

Nenhum crítico, alto ou médio.

### B1. BAIXA: origens internas fora do limite dependem só da repetição
`soar_api.rs:145-149`. Com `egress` e `sentinela` isentas do limite por minuto, o único freio delas é a chave de repetição. O egress usa `dados` estáveis (`bot`, `ferramenta`, `achados`, `segredos`), então o laço é cortado. O Sentinela manda `raw_payload` inteiro da remediação (`sentinel_runtime.rs:258`), que traz id e instantes próprios; cada proposta nova vira incidente novo e dispara playbooks sem teto. Cenário: um monitor barulhento gera muitas propostas por minuto e cada uma lança agente e avisos. A produção de propostas já é limitada pelo tick do Sentinela, por isso é baixo. Sugestão: teto alto separado (por exemplo 300 por minuto) para as origens internas, em vez de infinito.

### B2. BAIXA: sem teste do N3 com dois tenants e bloco `humano`
`tests/soar_api.rs:494` só confere `tenant == "local"`. O isolamento (pedido de acme não decidido nem visto por beta) se apoia em `do_tenant` e no teste genérico `outro_tenant_nao_ve_nem_decide_aprovacoes`, não num fluxo real com login. Também só a rota `/aprovacoes/:id/decidir` tem teste do 403; as outras três dependem de `aplicar_decisao` compartilhada (leitura do código confere). Sugestão: um caso em `com_login_e_dois_tenants`.

### B3. BAIXA: o admin aprova o texto que o operador escreveu
`orchestrate_api.rs:748-767`. O `summary` do pedido é a `mensagem` do payload, escrita por quem escreveu o fluxo, e não diz qual segredo a revogação apaga. Um operador mal-intencionado pode pedir "Confirmar rotina de limpeza" e o admin aprova sem saber que está revogando uma chave. Isso não fura o controle de papel (quem decide é dono/admin), mas enfraquece a decisão informada. Sugestão para a F20/F26: o motor acrescentar ao resumo o nome do segredo e o alvo da revogação (nunca o valor), e gravar `decidido_por` a partir da identidade, não do corpo.

## Regressões

Nenhuma encontrada. Conferi: o `exige_papel_amplo: true` num pedido não afeta a abertura de issue (`aprovado_antes(..., false)` aceita marcado e não marcado); o pedido agora nasce no tenant do fluxo, e a leitura em `aprovado_antes` e em `rodar_humano` usa o mesmo store, então o fluxo não fica esperando um pedido invisível; a chave de repetição mais estrita só cria mais incidentes, nunca menos, e o replay idêntico continua `repetido`; `barrar_saida` agora falha fechado e, por isso, uma avaria do cofre bloqueia o aviso e a issue (comportamento desejado, e visível no erro do nó). A suíte de aprovações (25 testes) e a do SOAR seguem verdes.

## Veredito

**APPROVED.** O N1 (alto) está fechado com defesa em duas camadas (marca do motor mais recusa na decisão e na ação) e as demais correções têm teste. Fica registrar o N5 no TRACKRECORD (já planejado para depois desta auditoria) e, se possível, os baixos B1 a B3 junto com as pendências de F20/F26.
