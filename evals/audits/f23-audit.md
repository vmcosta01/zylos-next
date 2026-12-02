# Auditoria F23 "Cockpit sem casca" (juiz independente)

| Campo | Valor |
|---|---|
| Data | 2026-12-02 |
| Branch | `claude/project-thread-jqpu0l` (diff contra `ec29323...HEAD`, 96 arquivos) |
| Escopo | Tarefas 23.1 a 23.9 de `docs/PLANO-100.md` (linhas 610 a 625), linhas 23.1 a 23.9 de `docs/TRACKRECORD.md`, `docs/cockpit-abas.md` |
| Fora de escopo | O harness de navegador não foi rodado (precisa de chromedriver; o job de CI "Cockpit no navegador (todas as abas)" já passou segundo o solicitante). Dados de exemplo do SOAR ficam para o F21, conforme combinado. |

## 1. Comandos rodados

Ambiente: `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0`.

| Comando | Resultado |
|---|---|
| `cargo test -p zylos-cockpit` | `test result: ok. 267 passed; 0 failed` (lib). Os testes de `tests/e2e_*` e o doctest passaram sem falha. |
| `cargo test -p zylos-exemplos --test regras` | `ok. 2 passed; 0 failed` (inclui o detector de simulação do F13.5) |
| `cargo clippy -p zylos-cockpit -p zylos-cockpit-navegador --all-targets -- -D warnings` | Terminou sem erro (`Finished dev profile`). Só avisos de dependências não usadas do workspace, que não são do clippy. |
| `cargo test -p zylos-gateway goals` | `ok. 4 passed` |
| `cargo test -p zylos-gateway personalities` | `ok. 3 passed` |
| `cargo test -p zylos-gateway skills` | `ok. 1 passed` (é `nomes_e_limites`, não cobre as rotas novas; ver achado 3) |

## 2. Veredito por tarefa

### 23.1 Inventário das abas: OK
- `docs/cockpit-abas.md` existe, é gerado pelo próprio teste de navegador (`--inventario`, `apps/zylos-cockpit/navegador/src/main.rs`) e traz, por aba, a classe, as rotas chamadas ao abrir com status HTTP, o resultado do teste e o texto visível. Tem 44 linhas de aba.
- Desvio menor: o plano pede "estado (real, parcial, casca)" e "teste existente". O documento tem só "Teste: ok" e o texto. Não classifica real, parcial ou casca. O texto visível e as rotas permitem concluir isso à mão, mas a classificação não está escrita. Isso é o que esconde o SOAR (achado 1).
- Tem teste que falharia se quebrasse? A geração é do navegador, então só o CI cobre. Aceitável para um documento gerado.

### 23.2 Consertar as três conhecidas: OK (com ressalva)
- Personalidades: `apps/zylos-gateway/src/personalities_api.rs:46-49` expõe `GET/POST /personalities` e `GET/DELETE /personalities/:slug`. O painel (`components/personalities_panel.rs`) não tem mais "Sprint" (`grep "Sprint 6"` no cockpit dá zero). Testes de gateway `lista_cria_busca_e_apaga` e `recusa_dados_ruins` passam.
- Skills: `benchmarks.rs` (414 linhas) foi apagado. `components/skills_panel.rs` lista `/skills/instaladas` e `/skills/contracts`, abre as instruções e tem "Testar no chat". `GET /skills/instaladas(/:nome)` é rota nova em `skills_api.rs:364-365`. O plano pedia listar `/skills/contracts` e testar. Foi além e acrescentou as instaladas. Aceitável.
- Documentos: `documentos_panel.rs:77` chama `/api/v1/documentos/colecoes` (o 404 saiu). Passou a 200 no inventário.
- Ressalva: "Testar no chat" só envia um texto ao chat (`pedido_de_teste`), não executa a skill. Está coerente com o texto do plano. As rotas novas de skills instaladas não têm teste de gateway (achado 3).

### 23.3 Reduzir as abas: OK
- `tabs.rs:206-318` define `Area` com as 7 áreas pedidas. `Tab::experimental()` (linha 322) cobre as 6 experimentais do plano (avatares, temas, reações, voz, colaboração, federação). `Tab::visiveis(area, avancado)` filtra por "Modo avançado". O teste `cada_aba_mora_em_uma_area_so` (linha 482) falha se uma aba ficar sem área ou em duas.
- O número de abas não diminuiu (44, antes 41 no plano). O plano pede agrupar e esconder, e foi o que se fez. O teste de navegador liga o modo avançado (`main.rs:~140`) para visitar as 44.
- A paleta de comandos e os atalhos continuam alcançando as abas escondidas? Não verifiquei. Se alcançarem, o "esconder" é só visual.

### 23.4 Teste de navegador por aba: PARCIAL
- Crate novo `zylos-cockpit-navegador` (WebDriver em Rust, não Playwright, e em `apps/zylos-cockpit/navegador/`, não em `tests/navegador/`): desvio de forma, justificável.
- Verificado no código: abre cada `Tab::ALL` pela barra (`main.rs:199`), falha com console SEVERE (`erros_de_console`, linha 739) e com requisição 4xx/5xx/falha de rede (`requisicoes`, linha 750), salva captura por aba e relatório. O job `navegador` está em `.github/workflows/ci.yml` (linha 432 em diante), depende de `wasm-build`, instala Chrome e chromedriver da mesma versão.
- Pontos que o plano pede e não estão:
  1. "Captura de tela de referência": as capturas são gravadas como artefato, mas não são comparadas a nada. Não há regressão visual.
  2. "Provedor falso": existe só na jornada "rastro" (modelo OpenAI-compatível falso). Nas abas, o gateway roda com dados vazios. Isso explica o inventário com tudo "Nenhum X ainda": o teste prova que a aba abre sem erro, não que mostra dado real.
- A parte que roda em unidade (cockpit `--lib`) não exercita o navegador. A cobertura real depende do CI de navegador, que não rodei.
- Não considero FALHA: o aceite da fase ("sem erro de console e sem requisição falha") está implementado como pede. Fica PARCIAL por causa da captura de referência sem comparação.

### 23.5 Remover simulação: PARCIAL (SOAR adiado para F21, não conta como falha)
- Feito e verificado: `POST /goals`, `/goals/:id/status`, `/goals/:id/krs`, `/goals/krs/:kr`, `GET /goals/:id/detalhe` em `goals_api.rs` (testes `cria_meta_com_resultado_chave_e_progresso`, `recusa_dados_ruins_e_outro_tenant`, mais 2, passam); `components/vivo.rs` (`repetir` para o laço quando o painel desmonta); `pai_id` em `execucoes_api.rs:1497` para a árvore do DAG; `PresenceIndicator`/`ConflictResolver` mortos saíram de `auth_login.rs`; a linha de `auth_login.rs` saiu de `scripts/simulados_permitidos.txt` (confirmado no diff). `regras` passa.
- Busca por simulação no cockpit (`mock|fake|simulat|In production|TODO|FIXME|rand::|Math.random`, em `apps/zylos-cockpit/src`): único resultado de dado inventado é `components/soar_dashboard.rs:95,125,165,179-181` (`sample_events`, `sample_playbooks`, `sample_validation`, ligados a `signal(...)` sem rota). Não achei `rand::` nem `Math.random` em views. O texto "sandbox/mock" em `integrations_panel.rs:244` é rótulo de URL customizada, não simulação.
- O plano diz "detector do F13.5 com zero exceções no cockpit". Sobra 1 exceção (SOAR) em `scripts/simulados_permitidos.txt`. Foi aceito como adiado para F21.
- Bite do teste: o teste de navegador "parado no Chat" é o que pega consulta de aba fechada. No cockpit só existe `vivo::tests::encerra`, que é trivial (testa o atomic, não o laço). A prova real está no CI do navegador.
- O DAG (`swarm_dag_panel.rs`, `tasks_dag.rs`) lê a árvore real, mas não achei teste de gateway que fixe `pai_id` na LISTA `/execucoes` (o `pai_id` verificado em `tests/execucoes_api.rs:909` é do fork). Se alguém tirar o campo do `resumo`, o DAG vira lista plana sem nenhum teste de unidade falhar (achado 4).

### 23.6 Acessibilidade: PARCIAL
- axe-core roda em cada aba (`acessibilidade`, `main.rs:691`), com violação WCAG 2 A/AA virando erro. O CI baixa o pacote e confere sha256 (`ci.yml`). Corrige itens reais (aria no contêiner de avisos, contraste, select sem nome etc.), pelo relato do TRACKRECORD.
- Pontos: o axe só roda se `ZYLOS_NAV_AXE` estiver definida (`main.rs:176`). Sem a variável, o teste passa sem acessibilidade e sem aviso de falha. No CI a variável está definida, então ok. Rodando localmente sem ela, o resultado é enganoso.
- Teclado: há jornada de "aprovação pelo teclado" (`main.rs:427-487`, Tab até "Permitir uma vez", Enter, confere no gateway). O plano pede também "chat". Não há jornada de teclado para o chat (achado 5).
- Axe só avalia o estado inicial vazio de cada aba (e a tela do rastro), não estados com dados.

### 23.7 Desempenho: OK
- `main.rs:114-175`: mede tempo até interativo com CPU 4x mais lenta e rede de 20 Mbit/s e 40 ms, frio e quente, limite 3 s (`ZYLOS_NAV_INTERATIVO_MS`); acima vira erro da linha `abertura`. Abas pesadas já vão no módulo `extras` carregado sob demanda (`src/bin/extras.rs`). O CI mantém a barra de 1 MB gzip do módulo principal (`wasm-size-check`).
- Os números do TRACKRECORD (frio 1,3 a 1,5 s; principal 816 KB gzip) são de execução local; não reproduzi.

### 23.8 i18n completa: OK
- `t!` / `tf!` exigem os dois idiomas no código (não compila sem o inglês). Em `i18n.rs`: `textos_da_tela_passam_pela_traducao` (linha 557) varre todos os `.rs` do cockpit, acha texto de nó e `placeholder/title/aria-label/alt` sem `t!`, e tem auto-teste `detector_acha_texto_solto`. `chaves_do_codigo_existem_nos_dois` (linha 394) lê todos os arquivos. Há 1.738 usos de `t!(`. Todos passam nos 267 testes.
- Limite honesto: o detector olha só literais dentro de `view!`. Textos montados em `format!` ou `.set("...")` fora do `view!`, e dados vindos do gateway (nomes de personalidade, textos de erro do servidor), não são cobertos. O TRACKRECORD declara essa exclusão.
- Alguns `t!("X","X")` com texto igual nos dois idiomas (ex.: "Tokens", "Datasets"): legítimos.

### 23.9 Rastro visual estilo LangSmith: OK
- `components/rastro_visual.rs` (474 linhas) desenha cascata de spans com início e duração em escala, tokens de entrada e saída e `custo_usd` por passo (linhas 27-29, 285-300), a partir de `GET /execucoes/:id/rastro` (`rastro_api.rs:24`, rota que já existia). Subagentes aninhados, atributos do span ao abrir, "Bifurcar daqui (passo N)" (`linha_do_tempo.rs:258-270`, chama `/execucoes/:id/bifurcar`), comparação lado a lado com tabela B menos A. 5 testes unitários em `rastro_visual.rs` passam.
- A jornada "rastro" no navegador (bot com modelo falso, bifurcar do passo 2, comparar, axe) está no código do harness; não rodei.
- O plano cita `rastreios_panel.rs`; o TRACKRECORD explica que esse arquivo é o rastreador de sites e que o rastro vive em Execuções. Explicação correta (confirmei pelo inventário: "Rastreamentos" chama `/crawl`).

## 3. Critério de aceite da fase

"41 de 41 abas (ou as que restarem) passam no teste de navegador sem erro de console e sem requisição falha."
- Implementação confere (23.4). A evidência de passagem (44 de 44, depois 46/47 com axe e jornadas) vem do CI e do TRACKRECORD; o solicitante informa que o job passou. Não reproduzi.
- Ressalva de substância: as abas passam com dados vazios. "Dados reais" está provado por rotas 2xx e por textos de estado vazio honesto, mas SOAR exibe dados inventados e passa no teste (achado 1).

## 4. Achados, por gravidade

1. **Média. SOAR mostra dados inventados e o inventário marca "ok".** `soar_dashboard.rs:95-181` exibe "TOTAL PLAYBOOKS 4, ATIVOS 1, ISOLADOS 1, SAÚDE 100%" sem nenhuma rota (`cockpit-abas.md`: "Rotas chamadas: nenhuma"). Adiado para F21 por decisão, mas o teste de navegador e o inventário não têm como marcar isso, e `docs/cockpit-abas.md` não tem a coluna real/parcial/casca pedida em 23.1. Sugestão: acrescentar a coluna e marcar SOAR como casca até o F21.
2. **Média. Acessibilidade depende de variável opcional.** `ZYLOS_NAV_AXE` ausente faz o axe não rodar e a execução local passar; só o CI exige. Falhar alto quando a variável faltar (ou avisar na saída).
3. **Média. Rotas novas de skills sem teste de gateway.** `GET /skills/instaladas` e `/skills/instaladas/:nome` (`skills_api.rs:301-340`) não têm teste; o único teste do arquivo é `nomes_e_limites`. Metas e personalidades têm.
4. **Média. `pai_id` na lista de execuções sem teste que o fixe.** A árvore do DAG do Swarm depende de `resumo()` incluir `pai_id` (`execucoes_api.rs:1497`). O único teste de unidade cobre outro caminho (`tests/execucoes_api.rs:909`).
5. **Baixa. Teclado só na aprovação.** O plano pede teclado em chat e aprovação; só a aprovação tem jornada (`main.rs:427-487`).
6. **Baixa. Captura de tela sem comparação.** Capturas são artefato, não referência verificada (plano 23.4).
7. **Baixa. `scripts/simulados_permitidos.txt` ainda tem a linha do SOAR no cockpit.** Esperado (F21); registrado para o plano de 23.5 ("zero exceções") não ser dado como cumprido.
8. **Baixa. TRACKRECORD:** 23.1 a 23.4 em 🟡 e 23.5 a 23.9 em 🔵 na mesma fase entregue. Legenda: 🟡 é "entregue, aguardando auditoria". Padronizar. Também o texto de 23.1 diz "44 abas", enquanto o plano fala em 41: atualizar o plano.
9. **Baixa. Cobertura do i18n** não alcança `format!`, `.set("...")` e mensagens vindas do gateway (declarado).
10. **Info. Não verifiquei** se as abas experimentais continuam acessíveis pela paleta de comandos (`command_palette.rs`) com "Modo avançado" desligado.
11. **Info. Alegações do TRACKRECORD não reproduzidas aqui** (todas dependem do Chrome): tempos de abertura, "mordidas" (testes que falham com a regressão reintroduzida), contagem de 47 de 47.

## 5. Veredito

Todas as tarefas 23.1 a 23.9 têm código real que corresponde ao plano. Os testes que rodei passam (267 do cockpit, 2 de regras, 4 de metas, 3 de personalidades) e o clippy fecha limpo com `-D warnings`. Nenhuma tarefa está ausente ou falsa. As pendências (23.4, 23.5 e 23.6 PARCIAL) são lacunas de cobertura e de documentação, não requisitos do plano não entregues. O aceite da fase (nenhum erro de console, nenhuma requisição falha) está implementado e só foi comprovado pelo CI, que não repeti. Os achados 1 a 4 devem ser tratados, mas não derrubam a fase.

Veredito: APROVADO
