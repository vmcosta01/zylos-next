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
