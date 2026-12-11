### 2026-12-11 — Aceite com modelo real, rodada 2 (a partir do TRACKRECORD corrigido no #246)

Base: `master` em `5417c3d1`. Gateway e CLI em debug, gateway local de teste com casa própria, modelo real `claude-sonnet-5-5` (e `claude-opus-5-5` no bot `g1`) pela GhostCLI, no Windows 11. Sem Docker neste PC: o `zylos doutor` mostra executor nativo (AppContainer) para Python e JavaScript, WSL fora da escada, e nenhum executor de Bash. Quem escreveu as correções: GPTAstra (GhostCLI); quem revisou: Opus 5.5 (GhostCLI). Cada correção tem teste novo e mordida provada por sha256 (antes, mutado, restaurado).

**Correções deste PR**

1. `fix(agente)`: a verificação antes de encerrar (`pre_parada`, `testar` ligado por padrão) contava `projeto.*`, `memoria.*`, `agentes.mensagem` e `mobile.*` como mudança de conteúdo e exigia `testes.rodar` até do coordenador de projeto. Negado o teste, o verificador reprovava a resposta duas vezes, a execução falhava com `sem_evidencia` e a pessoa ficava sem resposta no chat do projeto (com o 👀 pendurado). Esses grupos saíram da conta (`skills`, `sessao` e `documentos` ficaram, porque podem gravar na pasta). Depois da correção, o mesmo pedido ("guarde na memória... e me diga quantas conversas há") foi respondido numa execução só, sem pedir teste, e o 👀 saiu.
2. `fix(agente)`, F39.2: com `[espaco] pasta`, o gateway põe as ferramentas de escrita local em `aprovacao.sempre`, e isso barrava o atalho de comando só de leitura (`git status && git log --oneline` pedia aprovação). As entradas acrescentadas pelo gateway agora ficam também em `sempre_pasta_real`, que não barra o atalho e nunca é lido de fora (`skip_deserializing`): o `sempre` escrito pela pessoa continua vencendo. Teste `pasta_real_nao_barra_leitura_mas_sempre_da_pessoa_barra`; mordida: sha `92b9eacc` → `10d4c821` (falha) → `92b9eacc`.
3. `fix(pensar)`: no formato OpenAI (GhostCLI, OpenRouter e compatíveis), imagens em resultado de ferramenta viravam o texto `[imagem]` no papel `tool`; o modelo nunca via os quadros do vídeo e inventou "muda para verde aos 2,4 s". Agora as imagens saem numa mensagem `user` logo depois da última `tool` da sequência. Teste `openai_imagens_de_resultado_vao_depois_das_tools`; mordida: sha `5507042e` → `d9f79c9c` (falha) → `5507042e`. Refeito com modelo real: "começa vermelha, muda para azul aos 3 segundos (entre 2,75 e 3,25 s)", certo (conferido com ffmpeg).

**Itens**

| Item | Resultado | Evidência |
|---|---|---|
| 35.1 | ✅ | Resposta com `r-deadbeef` e `web.buscar` que não rodou: `marcado: true`, marcas `citacao_inventada` e `ferramenta_que_nao_rodou`. Execução normal: 2 recibos válidos, `marcado: false` |
| F39.32 | ✅ | Livro exportado (`evidencias exportar`) conferido pelo exemplo em Python de `docs/formatos/evidencias-verificacao.md`: as 33 entradas `jcs1:` batem; as 242 anteriores são do formato antigo, como o guia diz. `evidencias verificar`: 275 íntegras |
| F39.33 | ✅ | `ZYLOS_MCP_POLITICA` com `arquivos.*` só leitura, `http.requisitar` negada e `agentes.listar` renomeada: `tools/list` sem `arquivos.escrever`/`editar` e sem `http.requisitar`, com `listar_agentes`; chamar as negadas devolve `isError`; o nome antigo dá -32602; política inválida dá -32603 "nada liberado" |
| F39.48 | ✅ | `ZYLOS_APROVACAO_ASSINADA=1` + chave da CLI: `api.petstore.delete_pet` (delete_resource) aprovado pela rota da execução deu 428 apontando a caixa; `zylos-cli aprovacoes assinar <id>` mostrou resumo e categoria e aprovou; a chamada rodou (HTTP 200) |
| F39.34 | 🟡 | Tabela de preços só com coringas (`ghostcli/*`, `claude-opus-*`): custo certo sem mudar código (552 tokens de entrada e 1 de saída = US$ 0,001671 no Sonnet e US$ 0,002785 no Opus, conferidos à mão), na execução e no `zylos custo`. **Falta:** o livro de evidências não tem custo por execução, só chamadas de ferramenta |
| F39.2 | ❌ → corrigido | ver correção 2. No Windows sem Docker não há executor de Bash, então o comando só de leitura não chega a rodar aqui |
| F39.57, F39.88 | 🟡 | Não dá para provar com modelo real: o Sonnet recusou sozinho `env FOO=1 /usr/bin/RM -rf build` antes de chamar a ferramenta. O portão é determinístico e coberto por `banco_200` e `disfarces_tests` |
| F39.93, F39.96 | ❌ → corrigido | ver correção 3 |
| 41.1 | ✅ | Mod de exemplo `guarda` (wasm de `tests/mods`): `validar` recusa sem chave confiável; `assinar` e `validar` dão "Assinatura: ok"; `aprovar --sim` mostra permissões e ganchos |
| 41.3 | ✅ | No gateway real, `inicio_turno` contou os eventos e `enviar_mensagem` reescreveu a resposta do Sonnet. **Achado no exemplo:** ele esconde a palavra "senha", não a senha ("[escondido]: hunter2") |
| 41.4 | ✅ | `mods modo-seguro ligar` com o gateway rodando: a categoria `guarda` some na hora para o modelo; desligar devolve |
| 41.6, 41.7 | ✅ (CLI) | `mods status` → "guarda: 1 eventos"; `mods comandos` lista `/oi`; `mods comando oi Victor` → "oi, Victor". As telas ficam para a rodada de navegador |
| 41.8 | ✅ | O Sonnet chamou `guarda.contar` numa conversa real: "devolveu 21 eventos" |
| 41.10 | ✅ | `mods desligar nativo:busca-web` tira a categoria `web` do modelo sem reiniciar; `ligar` devolve |
| 42.2 | ✅ | O coordenador respondeu com a evidência: "Arquivo r2/NOTAS.md criado ... (evidência: conversa #1 concluída)" |
| 42.4 | ✅ | A mensagem da pessoa ganha 👀 na hora e perde quando o coordenador responde |
| 42.10 | ✅ | `GET .../conversas/1/exportar` de um projeto e `POST .../conversas/importar` em outro: 201, aparece como conversa 2 "parada" |
| 42.13 | 🟡 | O pedido de memória gravou o assunto na hora; o resumo da rota mostra só a primeira linha |
| 42.16 | ❌ | "Que horas são no meu fuso?": o coordenador disse que não tinha ferramenta de hora (só a calculadora), embora exista a categoria `relogio` |
| 33.1 | ✅ | Conhecimento em git (83 commits), origem no corpo de cada commit; `evolucao historico`; `evolucao desfazer <commit>` desfez as 3 memórias com um commit "Desfaz: ..." |
| 33.2 | ✅ | Depois de conversa real: rastro bruto e "Revisor guarda 3 memórias" (fato do projeto, respostas curtas, fuso). **Achado:** também guardou como preferência da pessoa regras que vêm do prompt de design ("não usar roxo/índigo") |
| 33.5 | ✅ | `evolucao minerar`: 114 execuções, 31 grupos, 0 casos novos (nenhum grupo com 2 ou mais falhas do harness) |
| 33.7 | ✅ (CLI) | `evolucao resumo` com a data local (Brasília) e o que mudou sozinho; a aba do cockpit fica para a rodada de navegador |
| 33.8 | ✅ | "Gasto: US$ 0.0206 de US$ 0.30" |
| 27.10 | 🟡 | Pedido para usar `codigo.delegar_codex`: o modelo usou `agente.delegar` (subagente do zylos). Fica para a próxima rodada |

**Outros achados (sem correção neste PR)**

- Um pedido no chat do projeto virou 4 execuções do coordenador, três paradas em aprovação, com a mensagem "O coordenador espera uma aprovação na caixa" repetida 3 vezes. Com a conversa #1 parada esperando aprovação, o coordenador refez a tarefa por conta própria (primeiro com `isolar: true`, que falhou por pasta inexistente), e o executor gravou em `r2/r2/NOTAS.md` (pasta repetida).
- Pedido trivial ("imprima 2+2 em Python") ainda termina pedindo `testes.rodar`, porque `codigo.executar` conta como escrita. Ficou assim de propósito (o código pode gravar arquivos); vale decidir se a regra deve olhar se o projeto tem testes.
- `mods listar` não mostra mod instalado e ainda não aprovado ("Nenhum mod instalado").
- `zylos-cli execucao descrever <id>` sem `--banco` não acha o banco de `ZYLOS_DADOS`; o custo aparece como "USD -0.000000".

**Não testados nesta parte da rodada:** economia de contexto (F39 do #171), F34, F40, F37, o resto do F39, os itens de tela (cockpit e desktop), celular, macOS/Linux e os noturnos.

### 2026-12-11 — Aceite com modelo real, rodada 2 (parte 2)

Mesma montagem da parte 1. Esta parte cobre economia de contexto, mais itens de F34, F35, F40 e F42, e as telas do cockpit: compilado com `trunk`, servido pelo gateway (`ZYLOS_COCKPIT_DIR`) e testado no Chrome sem janela com Playwright. Quem escreveu as correções: GPTAstra (GhostCLI); quem revisou: Opus 5.5 (GhostCLI). Cada correção tem teste novo, e a maioria tem mordida provada por sha256 (antes, mutado, restaurado).

**Correções desta parte**

4. `fix(agente)`, F39.17/18: depois de uma compactação, o marcador do resultado arquivado mandava usar `contexto.recuperar_faixa`, mas com as ferramentas preguiçosas a categoria `contexto` estava fechada, e o Sonnet respondeu que não havia como recuperar. Agora ela abre sozinha quando há texto arquivado. Refeito: o modelo chamou `contexto.recuperar_faixa(chave, termo "registro 137")` e respondeu o código certo (`06cb61d108`).
5. `fix(agente)`, 37.15: com o code mode sempre ligado, `programa.executar` conta como escrita, e toda tarefa (até delegar 4 subagentes) terminava pedindo aprovação de `testes.rodar` num espaço sem projeto. A regra agora só vale onde `programador::corredor` acha `Cargo.toml`, `package.json` etc. Refeito: concluída, `[9, 16, 25, 36]`. Mordida: sha `751ac728` → `8561c1c2` (falha) → `751ac728`.
6. `fix(cli)`: `zylos-cli execucao descrever <id>` procurava o banco em `~/.zylos` mesmo com `ZYLOS_DADOS` e dizia que a execução não existia; o custo zero saía "USD -0.000000". Conferido: descreveu a execução com custo 0.023829.
7. `fix(empresa)`: sem fuso no projeto, o pedido do coordenador não dizia a hora. Ele marcou `projeto.acordar_em` "daqui a 2 minutos" para 13 horas depois e respondeu que não tinha como saber a hora. Agora a hora vai em UTC. Refeito com o gateway reiniciado no meio: às 04:21:14 escreveu "VOLTEI. Agora são 04:21 UTC".
8. `fix(agente)`: o verificador do coordenador recebia só os primeiros 4.000 caracteres da tarefa, e o pedido mais novo (no fim do chat, que tinha 5.048) sumia. Ele reprovava a resposta certa, e a pessoa recebia "O coordenador não terminou". Agora vão o começo e o fim. Mordida: sha `14a1659c` → `e68ddf4b` (falha) → `14a1659c`.
9. `fix(gateway)`, 34.24: o monitor de hibernação (34.13) lia `ZYLOS_HIBERNAR_OCIOSO_S` com `unwrap_or_default`, e sem a variável a meta virava 0 segundo. A varredura de 10 segundos fechava toda aba do navegador, e o agente recebeu "nenhuma página aberta" 5 vezes seguidas entre `navegador.abrir` e `navegador.retrato`. Agora vale o padrão de 300 segundos.
10. `fix(acp)`: erro JSON-RPC de agente externo passa a mostrar o `data.details`. O Hermes deste PC dizia "Gateway starting: deadline", e o modelo só via "Internal error (código -32603)".
11. `fix(empresa)`, 42.8: o fim do chat no pedido do coordenador não tinha os números das mensagens. Pedido para corrigir a mensagem #20, ele editou a #12 e disse "edição confirmada". Refeito: "edite a 22" editou a #22, com a linha "Editado: ...".
12. `fix(agente)`, F40.5: o verificador do coordenador rodava com o juiz de objetivo, que recusava o veredito dele ("diz que fez uma ação, mas nenhuma ferramenta mudou algo"). A verificação era pulada em silêncio. Agora roda com `sem_juiz_objetivo`. Mordida: sha `67af5b98` → `717547b8` (falha) → `67af5b98`.
13. `fix(cockpit)`: todo carregamento do cockpit dava erro de CSP no console. O `onclick` inline do botão "Tentar novamente" é bloqueado pela CSP do 18.6, e o botão não funcionava. Conferido: 0 erro de console.
14. `fix(cockpit)`, 41.12: "Aplicar" num tema não mudava nada. Os temas (de mod e embutidos) usam nomes do shadcn (`--background`, `--card`), que o CSS não lê, e o de mod ainda chegava com `--` duplicado. O `apply()` traduz para `--paper`, `--surface`, `--ink`... Conferido: o fundo foi para `rgb(11, 16, 32)`.
15. `fix(cockpit)`: já no Chat, clicar num bot da lista lateral dava 5 pânicos no wasm ("reactive value that has already been disposed", no seletor de modelo), e o chat parava (o Enviar não ligava). A aba só é regravada quando muda. Conferido: 0 pânico, e a mensagem foi enviada e respondida.
16. `fix(cockpit)`: cada chat abria com os 26 cartões de aprovação de todos os bots, que empurravam a conversa para fora da tela; as datas saíam em ISO cru; e os seletores apareciam cortados ("Só plane"). Agora vão só as aprovações do bot (todas continuam na Caixa de entrada), "Criado: 08/12 10:04" no fuso do navegador, e o seletor tem a largura do texto.
17. `fix(agente)`: o contexto do gancho `inicio_turno` entrava depois do pedido como mensagem de usuário. Com o mod de exemplo ligado, o modelo respondeu "12" a "quanto é 3+3". Agora entra antes do pedido, marcado como contexto. Conferido: 6, 6 e 6 com o mod ligado. Mordida: sha `5337f94b` → `ceaa14f3` (falha) → `5337f94b`.

**Itens**

| Item | Resultado | Evidência |
|---|---|---|
| F39.5 | ✅ | Arquivo de 10,7 KB com linhas em branco e espaços: minificação Leve de 13.699 para 12.798 caracteres, 225 tokens poupados; a resposta (300 linhas) continuou certa |
| F39.17, F39.18 | ❌ → corrigido | ver correção 4 |
| F39.69 | ✅ | `ganchos diagnostico --bot nvg`: dispara para `arquivos.escrever`, não dispara para `arquivos.ler` (com o motivo) e avisa quando o arquivo mudou depois da aprovação |
| F39.72, F39.75 | ✅ | "Onde está `ajustar_para_pasta_real`?": `codigo.mapa` → `codigo.definicao` → `execucoes_api.rs`, linha 1618 (conferido com grep) |
| F39.73 | ✅ | `codigo.empacotar_contexto` com orçamento de 2000: o símbolo exato primeiro e o corte marcado "[+64 símbolos omitidos por orçamento]". **Achado:** o resto veio de símbolos chamados "pasta"/"para" (o nome foi quebrado em palavras) |
| F39.92 | ✅ | `video.quadros` com 32 momentos: 20 mantidos (o 1º e o último), 12 descartados, 20 reduzidos. **Achados:** o modelo disse "recebi 32" apesar do aviso; o relatório diz "0,0 MB → 0,1 MB" |
| F40.5 | ❌ → corrigido | ver correção 12 |
| F40.6 | ✅ | `projeto.registrar` gravou `{tipo: falha, ...}` em `registro.jsonl` (só acréscimo); `projeto.buscar_registro "isolar"` achou 1 |
| F40.7 | ✅ | `[aprovacao] juiz_risco = true`: o Sonnet declarou `api.petstore.delete_pet` arriscada, e o juiz limpo mandou para a pessoa ("irreversível; confirme"), sem liberar sozinho |
| 27.11, 27.26 | ⏸️ | O Hermes deste PC não abre sessão ("Gateway starting: deadline"; conferido com um cliente ACP mínimo direto no `hermes acp`) |
| 32.7 | ✅ | `projeto.acordar_em` para 1-2 minutos: o despertar sobreviveu a reiniciar o gateway e escreveu no chat na hora certa (com a correção 7) |
| 33.7 (tela) | ✅ | Aba Evolução: histórico com "Desfazer" em cada commit. **Achado:** `GET /evolucao/resumo` leva 5,5 s, e enquanto carrega o painel diz "Nada ainda" |
| 34.11 | 🟡 | "17×23" com 4 bots de 2 provedores: 391, quórum, evidência gravada. **Achado:** um conselho voltou 202 com 0 respondido e sem o erro de cada bot. Divergência real não deu para provocar |
| 34.12 | ✅ | `.zylos/gatilhos.toml` na pasta aprovada: gravar um arquivo disparou o bot em 3 s; o webhook deu 202 e a execução recebeu o corpo embrulhado em `<dado>` |
| 34.24 | ✅ | Depois da correção 9: abrir e retrato de primeira, "@e1 é Customer name, 3 tamanhos"; 5.657 tokens de entrada contra 32.252 antes |
| 35.6 | ✅ | A memória do projeto aceite2 não aparece no projeto aceite; perguntado lá, o coordenador respondeu "Não sei." |
| 35.7 | ✅ | CPF, cartão e chave `sk-proj` chegaram ao provedor (eco local) como `[[CPF_1]]`, `[[CARTAO_1]]`, `[[CHAVE_API_1]]`; "repita meu CPF" voltou com o número real, desmascarado só na máquina |
| 35.11 | 🟡 | O job "Quarentena de dependências novas" roda no CI deste PR e passa; falta um PR com dependência de menos de 72 h |
| 37.3 (tela) | ✅ | Preferências → ganchos: o arquivo aprovado, a regra explicada e "Tirar a aprovação" |
| 37.4 (seletor) | ✅ | "Só planejar" no chat: a execução rodou com `aprovacao.modo = plano`, e o bot não gravou o arquivo |
| 37.15 | ❌ → corrigido | ver correção 5 |
| 37.26 | ✅ | "Editar" + "Salvar e refazer" trocou o pedido e refez a resposta; "Refazer" criou a versão "‹ 2/2 ›", e "‹" voltou para 1/2 |
| 41.5, 41.6, 41.13 (tela) | ✅ | Painel do mod "Guarda, 64/100, Zerar"; status; estilo "Curto, cerca de 12 tokens por turno" |
| 41.12 | ❌ → corrigido | ver correção 14. **Achado:** o tema aplicado não fica gravado ao recarregar |
| 42.7 | ✅ | `projeto.anexar`: a mensagem mostra "📎 NOTAS.md" com o link da biblioteca, e a biblioteca lista o arquivo |
| 42.8 | ❌ → corrigido | ver correção 11 |
| 42.9 | ⬜ | não testado: precisa de duas conversas do projeto rodando ao mesmo tempo |
| 42.11 | ✅ | `agente.delegar` com `herdar=true`: o subagente respondeu uma senha dita só na conversa; com `herdar=false`, "NAO SEI" |
| 42.14 | 🟡 | `projeto.publicar_artefato` publicou "resumo-teste" (versão 1); responder a comentário no artefato não foi testado |
| 42.15, 31.7, 42.4 (tela) | ✅ | Aba Projetos: lista, "1 precisa(m) de você", chat com filtro de estado, concluídas escondidas, reações em cada mensagem, "editada" na mensagem corrigida |
| 42.16 | ❌ → corrigido | ver correção 7 |
| F39.30, F39.40, F39.100 | ⬜ | não há código no master (grep pelos números e pelo comportamento) |
| F39.80, F39.81 | ➖ | são regras de processo de teste, sem comportamento para provar com modelo real |
| 37.1 | ⏸️ | `zylos prs rodar` faz merge de verdade no master público; não foi rodado sem o sim do dono |

**Outros achados (sem correção)**

- `mods listar` não mostra mod instalado e ainda não aprovado; depois de "Desligar modo seguro", a seção de mods do cockpit não recarrega sozinha; o texto diz "~/.zylos/mods" mesmo com `ZYLOS_DADOS` em outra pasta.
- O chat do projeto no cockpit mostra as horas em UTC quando o projeto não tem fuso, em vez de usar o fuso do navegador.
- O revisor de memória gravou como preferência da pessoa regras que vêm do prompt de design.

**Ainda não testados:** 34.3 a 34.10, 34.13 (medição de RAM), 34.18, 34.19, 34.22, 34.23; F40.8 e F40.11; 35.2 a 35.5, 35.8 a 35.10; 32.2, 32.3, 32.5, 32.6, 32.10, 32.11; 33.3, 33.4, 33.6, 33.9 a 33.17; 25.1d/e/i/l (benchmarks); 41.9, 41.14, 41.15 (Telegram); 37.7 e 37.25 (precisam de chave nativa); celular, macOS/Linux, editores e os noturnos.

### 2026-12-11 — Aceite com modelo real, rodada 2 (parte 3)

Mesma montagem. Mais itens de F32, F34, F35 e F40, e os benchmarks do F25 com o modelo de verdade (`ghostcli/claude-sonnet-5-5`).

**Correções desta parte**

18. `fix(pensar)`, regressão da correção 2: `sempre_pasta_real` era gravado no checkpoint e recusado na leitura (`deny_unknown_fields`). Bifurcar uma execução de bot com pasta real dava 500 "não leu o checkpoint", e restaurar depois de reiniciar falharia igual. Agora o campo não vai ao JSON; restaurada, a execução volta a pedir aprovação. Mordida: sha `4952a061` → `aa52dab4` (falha) → `4952a061`. Refeito: bifurcar no passo 4 → nova execução com os 2 resultados copiados, resposta "BIFURCADO".
19. `fix(e2e)`, `bench_bugs`: os bugs com `_` no id viravam o bot `bug-soma_lista`, recusado com 422, e contavam como não corrigidos sem rodar (5 de 10). Agora o `_` vira `-`.

**Itens**

| Item | Resultado | Evidência |
|---|---|---|
| 32.2 | ✅ | `[aprovacao] revisor = "ghostcli/claude-sonnet-5-5"`: `navegador.digitar` (risco baixo) foi aprovado pelo revisor, com o motivo no passo; `api.petstore.delete_pet` (irreversível, piso fixo) ficou esperando a pessoa |
| 32.10 | ❌ → corrigido | ver correção 18 |
| 32.11 | ✅ | `POST /execucoes/:id/orientar` no meio de 4 leituras ("termine com ORIENTADO"): a execução não parou e a resposta terminou com ORIENTADO |
| 34.19 | ✅ | `.zylos/sessao/funcionalidades.json` com f1 e f2: `sessao.iniciar` → implementa → lê → `sessao.marcar_pronta(f1)` → `sessao.encerrar`. Só `passa` de f1 mudou, `progresso.md` ganhou "1 de 2 passam" e houve commit |
| 35.3 | ✅ | `humano.perguntar` (azul/verde) aparece tipado em `GET /pedidos`; sobrevive a matar o gateway (`taskkill /F`); `POST /responder "verde"` → "A COR É verde." |
| 35.5 | ❌ | `zylos-empresa/src/checkins.rs` tem a regra, mas nada a chama (o grep só acha `pub mod checkins`). Nenhum check-in saiu num projeto com menos de 3 dias e com falha nova |
| F40.8 | ✅ | `manual_do_zylos` gera o manual: 12 comportamentos, 0 âncora faltando. **Achado:** o README gerado difere do que está no repositório além dos números de linha (as tabelas de campos mudam); não foi regravado aqui |
| 25.1d | 🟡 | `bench_pesquisa medir`: 23 fontes lidas e citadas (mínimo 20), 7 execuções, 139.876 tokens, 242 s. A comparação com o deepagents não foi rodada |
| 25.1e | ✅ | `bench_otimizador` (formato-50): validação de 25,0 para 90,0, ganho de 65 pontos (meta: 10) |
| 25.1i | ✅ | `bench_regras`: 10 de 10 tarefas seguiram a regra do `AGENTS.md` |
| 25.1l | ✅ | `bench_bugs`: 10 de 10 bugs corrigidos (5 na primeira passada e os 5 restantes depois da correção 19); meta: 7 |
| 32.3 | ✅ | Visto em várias execuções: o juiz por evidência julgou cada conclusão ("comprovado: 5 chamadas bem-sucedidas sustentam a resposta") e recusou conclusões sem evidência, o que levou às correções 1 e 12 |
| 32.6 | ✅ | A volta noturna do curador rodou às 03:00 locais (`curador.json`) e acordou o coordenador de aceite2 para revisar a memória; ele respondeu "(sem resposta)" |
| 33.3 | 🟡 | Os contadores existem (`evolucao/contadores.json`) e `contar_usos` roda no fim de cada execução, mas nos dois testes o Sonnet respondeu só pela descrição da skill, sem chamar `skills.ler`, e os contadores não subiram |
| 34.8 | 🟡 | `POST /skills/from-cli {binary: ffprobe}` leu o `--help` real e gerou `cli-ffprobe` (538 opções). **Achado:** a skill manda usar a ferramenta de terminal, e neste Windows sem Docker não há executor de Bash |
| 35.2 | ❌ | Não está ligado: só é paga a ferramenta em que o código chama `Perfil::com_custo`, e nada fora dos testes chama; nenhuma configuração (`bot.toml`, OpenAPI, mod) marca custo por chamada. A regra de saldo aprovado nunca dispara |
| 35.4 | ✅ | Anti-replay: a cópia do mod assinada de novo com a mesma versão foi recusada ("versão 1 já foi aceita com outra assinatura"); com a versão 2, passou |
| 41.9 | ✅ | O mod `guarda` em `<projeto>/.zylos/mods` substitui o do usuário (aviso "o mod guarda do projeto substitui o do usuário"; carrega a v2 do projeto). **Achados:** com o do projeto recusado, o do usuário também some, sem aviso na CLI; `mods --projeto ... listar` não mostra os avisos que a API mostra |

**Ainda não testados:** 32.5; 33.4, 33.6, 33.9 a 33.17; 34.3 a 34.7, 34.9, 34.10, 34.13 (medição), 34.18, 34.22, 34.23; 35.8 a 35.10; F40.11 (noturno); 41.14, 41.15; 42.9; 37.7 e 37.25 (precisam de chave nativa); celular, macOS/Linux e editores.
