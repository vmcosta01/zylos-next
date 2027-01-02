# Runbook: HTTP, OpenAPI, Composio, Google Workspace, bancos, canais (Telegram, Discord, WhatsApp), adaptadores (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-pensar`, `crates/zylos-ferramentas`, `crates/zylos-integrations`, `apps/zylos-gateway`, `apps/zylos-cli`, `apps/zylos-cockpit`

## 1. O que é

Este runbook reúne as integrações do zylos: provedores de modelo, chamadas HTTP, APIs importadas por OpenAPI, o Composio, o Google Workspace, bancos e canais de conversa.

As integrações entram como ferramentas do agente. O agente pede uma ferramenta e o zylos faz a chamada. Chaves e segredos ficam no cofre do tenant e nunca aparecem no prompt do modelo.

## 2. Nível Júnior: passo a passo

### Descobrir um servidor de modelo local

1. Abra um terminal e rode `zylos-cli provedores descobrir`.
2. Veja a lista de servidores encontrados nesta máquina.
3. Para procurar também na rede local, rode `zylos-cli provedores descobrir --rede`.
4. Para gravar as fichas que ainda não existem, rode `zylos-cli provedores descobrir --adicionar`.
5. Se nada aparecer, pare e peça ajuda.

### Ver os provedores e os modelos

1. Rode `zylos-cli provedores listar` para ver os provedores e se a chave de cada um está pronta.
2. Para ver os modelos de um provedor, rode `zylos-cli provedores modelos <NOME>`.
3. Se o provedor não aparecer, rode a descoberta acima e tente de novo.

### Ligar um provedor sem chave

1. Provedores locais, como Ollama, LM Studio, vLLM, llama.cpp, Jan e LocalAI, não pedem chave.
2. A ficha fica sem `nome_chave` e o pedido vai sem `Authorization`.
3. Se o servidor estiver em outro computador da rede de casa, o endereço só é aceito com `rede_interna = true` explícito.
4. Se aparecer erro `422`, o endereço interno não foi liberado. Pare e peça ajuda.

### Importar uma API por OpenAPI

1. Na tela do cockpit, abra o painel de APIs OpenAPI.
2. Cole a especificação ou informe a URL dela.
3. Confira a prévia: título, endereço base, operações e autenticação sugerida.
4. Escolha as operações. Mais de 40 operações exige escolher quais.
5. Informe só o nome do segredo do cofre. Nunca digite o valor da chave na tela.
6. Confirme a importação. As ferramentas `api.<nome>.<operationId>` ficam prontas na hora.
7. Para testar, use o botão de testar da API. A primeira leitura sem parâmetro obrigatório é usada.
8. Se o teste falhar, pare e peça ajuda. Não tente de novo com outra chave digitada à mão.

### Usar o Composio

1. Guarde a chave do Composio no cofre do tenant, com o nome `COMPOSIO_API_KEY`.
2. Abra a tela de integrações do Composio no cockpit.
3. Escolha as contas e as ações que o bot pode usar.
4. As ações escolhidas viram ferramentas `composio.<slug>`.
5. Se a lista de contas vier vazia, confira se a chave foi guardada. Se continuar vazia, pare e peça ajuda.

### Testar uma integração

1. Use o teste da API importada, do HTTP ou do Composio.
2. O resultado mostra se deu certo, o código de resposta, o tempo em milissegundos e um detalhe.
3. Se o código for `401` ou `403`, a chave está errada ou sem permissão. Pare e peça ajuda.

### Canais e bancos

O pacote não traz rotas nem comandos de terminal para Telegram, Discord, WhatsApp, Google Workspace ou bancos de dados. Os tokens de integração, como Slack, Notion e Linear, vêm do cofre do tenant. O vínculo de canal usa `zylos-cli canais vincular` e o código `/vincular CÓDIGO`, válido por 10 minutos.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli provedores descobrir` | Procura servidores de modelo locais |
| `zylos-cli provedores descobrir --rede` | Procura também na rede local |
| `zylos-cli provedores descobrir --adicionar` | Grava as fichas que ainda não existem |
| `zylos-cli provedores listar` | Lista provedores e se a chave está pronta |
| `zylos-cli provedores modelos <NOME>` | Lista os modelos de um provedor |
| `zylos-cli rotina gravar <NOME> <URL>` | Grava um fluxo no navegador e salva como skill |
| `zylos-cli rotina repetir <NOME>` | Repete uma rotina gravada |
| `zylos-cli rotina conector <ROTINA> <CONECTOR>` | Chama um conector gravado sem navegador |
| `zylos-cli rotina mod <ROTINA>` | Empacota os conectores aprovados como mod |
| `zylos-cli mcp listar` | Lista os servidores MCP do `mcp.toml` |
| `zylos-cli mcp login <NOME>` | Faz login OAuth num servidor MCP |
| `zylos-cli mcp preset <NOME>` | Acrescenta um conjunto pronto de servidores MCP |
| `zylos-cli canais vincular` | Gera um código para vincular um canal |
| `zylos-cli canais vinculos` | Lista as contas de canal vinculadas |
| `zylos-cli canais desvincular <CANAL> <USUARIO>` | Desfaz um vínculo |
| `zylos-cli canais link <APROVACAO>` | Link assinado para decidir uma aprovação |
| `zylos-cli status` | Mostra a saúde do gateway e dos subsistemas |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_ASSINATURA_COMO_CEREBRO` | Liga a assinatura como cérebro |
| `ZYLOS_WEB_PERMITIR_PRIVADOS` | Permite endereços privados na web |
| `ZYLOS_APIS_DIR` | Pasta das APIs importadas |
| `ZYLOS_COMPOSIO_API_URL` | Endereço da API do Composio |
| `ZYLOS_COMPOSIO_ARQUIVO` | Arquivo das ações escolhidas do Composio |
| `ZYLOS_COFRES_DIR` | Pasta dos cofres por tenant |
| `ZYLOS_COFRE_SENHA` | Senha da instalação para o cofre |
| `ZYLOS_PRECOS` | Liga ou desliga a tabela semanal de preços |
| `ZYLOS_PRECOS_FILE` | Arquivo JSON de preços do operador |
| `ZYLOS_PRECOS_URL` | Fonte alternativa da tabela de preços |
| `ZYLOS_BENCH_DETALHE` | Detalhe do benchmark de matemática |
| `ZYLOS_SEGREDO_<NOME>` | Segredo de rotina, em maiúsculas |
| `ZYLOS_CHROME` | Caminho do Chrome nos testes de navegador |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `GET /api/v1/provedores` | Lista provedores e sondagens |
| `GET /api/v1/provedores/descobrir` | Descobre servidores locais |
| `POST /api/v1/provedores` | Adiciona um provedor |
| `POST /api/v1/ferramentas/openapi/previa` | Prévia de uma especificação OpenAPI |
| `POST /api/v1/ferramentas/openapi` | Importa uma API OpenAPI |
| `GET /api/v1/ferramentas/openapi` | Lista as APIs importadas |
| `DELETE /api/v1/ferramentas/openapi/:nome` | Apaga uma API importada |
| `POST /api/v1/ferramentas/openapi/:nome/testar` | Testa uma API importada |
| `POST /api/v1/ferramentas/http/testar` | Testa uma chamada HTTP |
| `GET /api/v1/integracoes/composio` | Estado do Composio |
| `GET /api/v1/integracoes/composio/contas` | Contas conectadas do Composio |
| `GET /api/v1/integracoes/composio/ferramentas` | Ações de um toolkit do Composio |
| `POST /api/v1/integracoes/composio/acoes` | Escolhe ações do Composio |
| `DELETE /api/v1/integracoes/composio/acoes/:slug` | Tira uma ação do Composio |
| `POST /api/v1/integracoes/composio/testar` | Testa o Composio listando contas |
| `GET /api/v1/cofre` | Nomes guardados no cofre do tenant |
| `PUT /api/v1/cofre/:nome` | Guarda um valor no cofre |
| `DELETE /api/v1/cofre/:nome` | Apaga um valor do cofre |
| `GET /api/v1/modelos/precos` | Mostra a data da tabela de preços |
| `GET /api/v1/execucoes/:id/roteiro` | Roteiro de uma execução sem modelo |

### Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `http.ler` | GET ou HEAD, efeito `Rede`, sem aprovação por padrão |
| `http.requisitar` | Qualquer método, efeito `EscritaExterna`, pede aprovação |
| `api.<nome>.<operationId>` | Operação de uma API importada por OpenAPI |
| `composio.<slug>` | Ação escolhida do Composio |
| `mobile.fluxo` | Roda um roteiro de celular sem modelo |
| `mobile.explorar` | Percorre um app sem modelo |
| `planilha.criar` | Cria uma planilha |
| `planilha.ler` | Lê um intervalo de uma planilha |
| `planilha.escrever` | Escreve numa planilha |
| `planilha.desfazer` | Desfaz a última mudança |
| `planilha.grafico` | Desenha um gráfico de um intervalo |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Endereço interno recusado com `422` | Falta `rede_interna = true` | Coloque `rede_interna = true` na ficha |
| Nome interno resolve para fora | DNS aponta para IP público | Confira o nome e o endereço do servidor |
| Pedido sem `Authorization` | Provedor local sem `nome_chave` | Normal: não há chave para esse provedor |
| Chave recusada com `401` ou `403` | Chave errada ou sem permissão | Guarde a chave de novo no cofre e teste |
| Segredo aparece na resposta | Segredo fora de `[http] hosts` ou `[http] segredos` | Confira os hosts e os nomes permitidos |
| Teste de integração sem detalhe | Chamada sem parâmetro obrigatório | Dê a operação e os argumentos no teste |
| Composio sem ações | Nenhuma ação escolhida | Escolha as ações na tela de integrações |
| Preço mostra `—` | Sem preço na tabela ou sem divisão entrada e saída | Confira `ZYLOS_PRECOS_FILE` ou a tabela semanal |
| Roteiro devolve `422` | Passo por número de tela ou por referência que muda | Use alvo pelo nome ou pelo `resource-id` |

## 4. Nível Sênior: decisões, limites e riscos

### Provedores e chaves

A ficha de provedor tem nome, língua, endereço, nome da chave opcional, modelo padrão e capacidades. As línguas são `openai_chat` e `anthropic_messages`. A ficha da OpenAI chama `openai-api`, porque no Hermes `openai` sozinho é apelido do OpenRouter.

O valor da chave vive num `Segredo` e nunca se imprime. O arquivo de chaves do Hermes vence a variável de ambiente do processo; o ambiente só vale quando o arquivo não tem a chave. O arquivo é lido a cada chamada.

A sondagem de capacidades é guardada por endereço e modelo. A janela de contexto limita a compactação. Modelos sem chamada de ferramentas nativa usam ferramentas por texto: o modelo responde com um bloco JSON que é validado contra o mesmo esquema da ferramenta. O modo por texto é menos confiável que o nativo.

### Rede interna e SSRF

Um servidor em outro computador da rede de casa só é aceito com `rede_interna = true` explícito. O nome é conferido de novo na hora da conexão: um nome interno que resolve para fora é recusado. A descoberta não usa mDNS: nenhum desses servidores se anuncia por mDNS hoje, então a varredura das portas conhecidas acha o mesmo que o mDNS acharia e mais.

As chamadas HTTP têm proteção contra SSRF: endereço interno bloqueado, IP resolvido preso na conexão, sem seguir redirecionamento e resposta limitada. O `3xx` volta com o `Location`.

### Segredos e egress

Segredos vão por nome, no formato `{{cofre:NOME}}`, em URL, cabeçalhos, consulta e corpo. A troca pelo valor acontece dentro da ferramenta, depois da validação dos argumentos e do egress, que veem só o nome. O valor que volta na resposta é trocado de novo pelo nome. O modelo nunca vê o segredo.

Um segredo só sai para host listado em `[http] hosts` do bot, por HTTPS, e só os nomes de `[http] segredos`. A leitura e a escrita são duas ferramentas porque o efeito é fixo no perfil em todo o laço: `http.ler` é `Rede` e `http.requisitar` é `EscritaExterna`.

### OpenAPI

Cada operação escolhida vira a ferramenta `api.<nome>.<operationId>`. O esquema de entrada vem dos parâmetros de caminho, consulta e cabeçalho e do corpo JSON ou de formulário. Referências `$ref` locais são resolvidas e ciclos são cortados. O efeito sai do método: `GET` e `HEAD` são `Rede`, `DELETE` é `Irreversivel` e o resto é `EscritaExterna`, e pode ser trocado por operação. A autenticação aponta para um segredo do cofre pelo nome; o valor só é posto na hora de mandar, e só para o host da API.

A importação grava `~/.zylos/apis/<nome>.json` e liga as ferramentas na hora. Mais de 40 operações exige escolher quais. A prévia não grava nada. Só administrador importa. O segredo da autenticação fica no cofre; a API guarda só o nome.

O conector declarativo de `zylos-integrations` transforma OpenAPI 3 em spec em YAML, igual aos de `specs/`. Cada operação vira uma ação, o esquema junta parâmetros de caminho e consulta com o corpo JSON, tudo que não é `GET` pede aprovação, e OAuth2 `authorizationCode` vira `auth_url`, `token_url` e `scopes`. As credenciais ficam como `${SLUG_CLIENT_ID}` para o cofre preencher.

### Composio

O Composio usa a API v3.1: contas conectadas, ferramentas de um toolkit, uma ferramenta e executar. A chave fica escondida dos erros. Com `COMPOSIO_API_KEY` no cofre do tenant, as ações escolhidas viram ferramentas `composio.<slug>` em cada execução, com o mesmo perfil de risco e aprovação das outras. O OAuth de cada app fica no Composio; o zylos guarda só a chave, no cofre. As ações escolhidas são gravadas em `~/.zylos/composio.json`.

### Cofre por tenant

Cada tenant guarda as próprias chaves de provedor e tokens de integração num cofre `zylos-vault` só dele, com AES-256-GCM. A senha de cada cofre é derivada da senha da instalação com HMAC-SHA256 e o nome do tenant, então um cofre não abre com a senha de outro. Antes de guardar, se algum provedor usa esta chave, ela é testada com uma chamada que não gasta: recusada com `401` ou `403` vira `422` e nada é guardado. O cabeçalho `x-zylos-chave` diz `aceita`, `nao-conferida` ou `sem-teste`. `?testar=nao` pula o teste.

### Preços

O gateway não sabe preços: eles mudam, variam por contrato e não vêm na resposta do provedor. Quem os conhece é o operador, que os põe num arquivo JSON apontado por `ZYLOS_PRECOS_FILE`. Por baixo da tabela do operador fica a tabela pública que o gateway baixa toda semana. O que o operador escreveu vence; o resto vem dela. Sem arquivo, sem entrada do modelo ou sem a divisão entrada e saída na resposta do provedor, não há custo: a Frota mostra `—`, nunca um zero inventado.

### Canais, Google Workspace e bancos

O pacote não traz rotas nem comandos de terminal para Telegram, Discord, WhatsApp, Google Workspace ou bancos de dados. Os tokens de integração, como Slack, Notion e Linear, vêm do cofre do tenant. O vínculo de canal usa `zylos-cli canais vincular` e o código `/vincular CÓDIGO`, válido por 10 minutos.

### Roteiros e exploração

Uma tarefa resolvida uma vez vira roteiro que roda sem modelo. Toque pelo número de `mobile.tela` não entra, porque o número muda a cada leitura. Toque por coordenada entra, mas com aviso: só serve na mesma tela e no mesmo tamanho. Texto digitado num campo de senha vira `TROQUE-PELA-SENHA`.

O robô explorador percorre o app tocando em cada elemento clicável ainda não tocado e volta quando a tela acaba. Ele não toca no que parece perigoso, nem em campos de texto. O modelo só entra onde o robô travou.

A extração de página conferida na fonte só fica se o valor estiver na página; valor que não está vira nulo e página de desafio vira `ERRO_DESAFIO`. A gravação de tela vira roteiro em Markdown a partir da transcrição.

### Limites

A descoberta varre no máximo 254 hosts e 128 conexões simultâneas. A especificação OpenAPI tem limite de 8 MB. O Composio aceita no máximo 100 ações e 30 mil caracteres. A planilha lê até 2000 células por chamada e escreve até 1000. O gráfico aceita no máximo 500 pontos e 8 séries.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 28.1 | Chave opcional: provedor local sem `nome_chave` e sem `Authorization` | `provedores.rs` (`nome_chave: Option`), `chaves.rs` (`Segredo::nenhum`), `linguas.rs` (`por_chave`); teste `ficha_sem_chave_vai_sem_authorization` |
| 28.2 | `http://` na rede interna só com `rede_interna = true` e DNS conferido | `conferir_endereco`, `ip_interno`, `cliente_para`; testes `rede_interna_so_com_opt_in`, `nome_interno_que_resolve_para_fora_e_recusado` |
| 28.3 | Capacidades do modelo e sondagem guardada por endereço e modelo | campos na ficha e `suporta_ferramentas` no `bot.toml`; sondagem `eco` em `cerebro.rs`; `janela_contexto` limita a compactação |
| 28.4 | Modo sem ferramentas nativas por texto, validado pelo esquema | `zylos-agente/src/ferramentas_texto.rs`; teste `modelo_sem_tool_calling_usa_matematica_por_texto` |
| 28.5 | Descoberta automática de servidores locais nas portas padrão | `descoberta.rs`, `GET /provedores/descobrir`, `POST /provedores`, `zylos-cli provedores descobrir --rede --adicionar`; teste `descoberta_acha_servidor_local_e_da_rede` |
| 28.6 | Mais línguas compatíveis com fichas de fábrica | fichas de fábrica vllm, llamacpp, jan, localai, groq, together, mistral, gemini, openrouter; `docs/provedores-locais.md`; teste `de_fabrica_com_enderecos_completos` |
| 28.7 | `http.requisitar` e `http.ler` com segredos trocados depois do egress | `crates/zylos-ferramentas/src/http.rs` |
| 28.8 | Importar OpenAPI 3.x em JSON ou YAML e virar ferramentas | `crates/zylos-ferramentas/src/openapi.rs`, `apps/zylos-gateway/src/apis_api.rs` |
| 28.9 | Ligar o Composio com contas, ferramentas e execução | `crates/zylos-integrations/src/composio.rs`, `apps/zylos-gateway/src/composio_api.rs` |
| 28.10 | Testar integração com formato `{ok, status, latencia_ms, detalhe}` | `POST /ferramentas/openapi/:nome/testar`, `POST /ferramentas/http/testar`, `POST /integracoes/composio/testar` |
| 33.13 | Conectores declarativos via `zylos-integrations`; CLIs via `--help` | `zylos_integrations::openapi::de_openapi`; crate `zylos-cli-skill-gen` lê o `--help` de 11 CLIs e gera `SKILL.md` |
| 55.3 | Política: enviar, apagar, compartilhar e mudar permissão sempre pedem aprovação | ver log 2026-12-14 (PR #270) |
| 55.4 | Decidir o destino da especificação do Gmail (gmail.yaml) | ver log 2026-12-14 (PR #270) |
| 55.5 | Guia em português simples para criar o projeto e o cliente OAuth no Google | ver log 2026-12-14 (PR #270) |
| 55.6 | Teste de aceite real no PC: ler um e-mail, criar um rascunho, ler e criar um evento | ver log 2026-12-14 (PR #270) |
| 56.1 | Site vira conector: gravar as chamadas do site e gerar conector | `apps/zylos-cli/src/rotina_mod.rs`; `zylos-cli rotina mod` |
| 56.14 | Testar a chave da integração com chamada grátis antes de salvar; tabela de preços semanal | `apps/zylos-gateway/src/cofre_tenant.rs`, `crates/zylos-pensar/src/precos.rs` |
| 61.9 | Gravar e repetir: tarefa resolvida uma vez vira roteiro sem modelo | `zylos-ferramentas/src/mobile/roteiro.rs`, `GET /api/v1/execucoes/:id/roteiro` |
| 61.10 | Robô explorador sem modelo percorre o app | `crates/zylos-ferramentas/src/mobile/explorar.rs` |
| 65.13 | Navegador acha o botão mesmo quando a página muda | `reproduzir_aprendendo` (navegador) |
| 65.14 | Pedir aprovação pelo campo, não pelo nome da ação | `aprovacao_pelo_alvo_na_execucao` (navegador) |
| 65.15 | Extração de página conferida na fonte | `crates/zylos-rastreador/src/ancoragem.rs` |
| 65.17 | Gravação de tela vira roteiro, e o roteiro vira skill | `crates/zylos-gravacao`, `zylos-cli ensinar`, ferramentas `gravacao.roteiro` e `gravacao.guia`, tela em Documentos no app |
| 47.11 | Planilha própria completa com motor IronCalc em Rust | `crates/zylos-planilha`, `crates/zylos-ferramentas/src/planilha.rs`, `apps/zylos-gateway/src/planilhas_api.rs` |

Itens 🟡 com código pronto, mas ainda sem prova em uso real: 55.6, 61.9, 61.10, 65.15 e 65.17.

## Complemento de 2026-12-26: ensinar uma tarefa gravando a tela (65.17)

### Como usar (passo a passo simples)

1. Instale o ffmpeg e o whisper.cpp e aponte o modelo de voz em `ZYLOS_WHISPER_MODELO`. Para um rascunho sem o whisper, rode `zylos-cli fala baixar` uma vez e use `ensinar roteiro --rascunho`.
2. Feche o que for particular: tudo o que aparecer na tela entra no vídeo.
3. Rode `zylos-cli ensinar gravar minha-tarefa`. Enter começa. Faça a tarefa explicando em voz alta. Enter termina.
4. Rode `zylos-cli ensinar roteiro minha-tarefa`. Sai `roteiro.md`, com o que você disse, onde clicou e fotos.
5. Leia o roteiro e olhe as fotos. Corrija os trechos com `«?revisar»`.
6. Copie a pasta para o espaço do bot e peça uma skill a partir dela. O bot usa `gravacao.roteiro`, pergunta só o que faltou e deixa a skill em rascunho até você aprovar.

A gravação, a transcrição e as fotos ficam nesta máquina. Quando o bot lê o roteiro, o texto vai para o modelo dele. O que é digitado não é anotado, mas aparece no vídeo se a tela mostrar. Nenhum bot consegue começar uma gravação: ela exige uma pessoa no terminal. Os cliques só são anotados no Windows.

### Fazer um guia com prints para outra pessoa

No app, em Documentos, use "Gravar uma tarefa e fazer o guia":

1. Dê um nome e aperte Gravar. O app pergunta antes de começar.
2. Antes de senha ou dado de cliente, pause com Ctrl+Shift+F9: na pausa nada é gravado. Termine com Ctrl+Shift+F10.
3. Escapou algo? Abra a gravação e use "Cortar um trecho". O vídeo perde o trecho de vez, e o texto, os prints e o guia são montados de novo.
4. Aperte "Montar o guia". Escreva os nomes que devem sumir dos prints e do texto.
5. Olhe cada print. CPF, CNPJ, cartão, senha, e-mail, telefone, número de processo e os nomes já vêm cobertos; o que faltou, cubra arrastando. O preto é pintado na imagem, não dá para tirar.
6. Corrija o texto ou peça a um bot que escreva. O que ele não souber vira pergunta: responda, e a resposta entra no guia.
7. Faça o Word ou o PDF.

Pelo terminal: `zylos-cli ensinar gravar`, `ensinar roteiro`, `ensinar cortar PASTA --de 1:05 --ate 1:20` e `ensinar guia PASTA --nome "Fulano" --pdf`. No `gravar`, `p` e Enter pausa e volta.

A leitura automática dos prints usa o tesseract e pode deixar passar algo: olhe antes de mandar. Sem o tesseract, o app pede que a pessoa olhe e confirme cada gravação. E-mail e telefone ficam no texto do guia, porque quem segue a tarefa precisa do contato.

### Comandos, variáveis e falhas

| Comando ou variável | Para que serve |
|---|---|
| `zylos-cli ensinar microfones` | Lista os microfones para `--microfone NOME` |
| `zylos-cli ensinar gravar PASTA` | Grava `gravacao.mkv` e `marcas.jsonl`; `--sem-microfone` grava só a tela |
| `zylos-cli ensinar roteiro ENTRADA` | Aceita a pasta, um vídeo ou um áudio; `--saida`, `--titulo`, `--modelo` |
| `zylos-cli ensinar cortar PASTA --de T --ate T` | Tira o trecho do vídeo; o roteiro, as fotos e o guia antigos são apagados |
| `zylos-cli ensinar guia PASTA` | Cobre os prints e faz `guia.docx`; `--nome`, `--pdf`, `--prints-conferidos` (só com uma pessoa) |
| `ZYLOS_TESSERACT` | Outro executável do tesseract, que lê os prints para a tarja |
| `ZYLOS_FFMPEG`, `ZYLOS_WHISPER` | Outro executável do ffmpeg e do `whisper-cli` |
| `ZYLOS_WHISPER_MODELO` | Modelo ggml do whisper.cpp |

| Sinal | O que fazer |
|---|---|
| "falta o modelo ggml do whisper.cpp" | Baixe um modelo ggml e aponte em `ZYLOS_WHISPER_MODELO` |
| "outro programa já usa Ctrl+Shift+F9 ou F10" | Feche o outro programa: sem o atalho não haveria como pausar antes de uma senha |
| "confira os prints antes" | Olhe os prints e aperte "Já olhei todos", ou procure os dados sigilosos de novo |
| "já existe" | O zylos não escreve por cima: use outra pasta |
| "nenhum microfone encontrado" | Ligue o microfone ou use `--sem-microfone` |
| "não gravou nenhum quadro" | Rode de novo e espere uns segundos antes de terminar |

## Complemento de 2026-12-25: código de verificação por e-mail com aprovação

### Como usar (passo a passo simples)

1. Deixe o servidor de e-mail no `mcp.toml` com `codigos = true`. Só esse servidor é usado.
2. Peça ao agente para preencher o código de um site. O zylos procura só mensagens dos últimos 10 minutos.
3. O zylos aceita só remetente do mesmo site da página. Site diferente do remetente é recusado.
4. Antes de preencher, você vê o site e o remetente e diz sim. Sem ninguém para perguntar, não preenche.
5. O código vai do e-mail ao campo da página sem passar pelo modelo. O modelo recebe só "preenchido" ou o motivo.
6. O código fica só na memória do processo, para ser escondido do que as outras ferramentas leem da página.

### Comandos, variáveis e falhas

| Comando ou variável | Para que serve |
|---|---|
| `navegador.preencher_codigo` | Preenche o código de verificação que um site mandou por e-mail |
| `mcp.toml` com `codigos = true` | Autoriza o servidor a ser procurado para o código |
| `ZYLOS_TENANT_INSTALACAO` | Variável do código em `crates/zylos-ferramentas/src/navegador/codigo.rs` |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Não preencheu | Ninguém para aprovar | Pergunte a você antes de preencher |
| Não preencheu | Servidor sem `codigos = true` | Marque `codigos = true` no `mcp.toml` |
| Não preencheu | E-mail com mais de 10 minutos | Peça um código novo ao site |
| Não preencheu | Remetente de site diferente | Confira o remetente e o site da página |
| Não preencheu | Prazo de 30 segundos passou | Tente de novo |

### Limites e riscos

- O item 79.14 tem código pronto, mas ainda sem prova em uso real com e-mail real.
- Nenhum modo de aprovação dispensa a pergunta. Sem aprovação, não preenche.
- O código não aparece em nenhuma saída. O modelo não vê o código.
- Só procura no servidor autorizado, em mensagem recente e de remetente do mesmo site.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 79.14 | Código de verificação com aprovação: procura o código só no e-mail autorizado e… | `crates/zylos-ferramentas/src/navegador/codigo.rs` |

## Ver também

- [POP-PLANILHA-001: Planilhas do zylos (criar, conferir, desfazer)](../playbooks/pop-planilha.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](rb-zylos-mapa-codigo.md)
- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](rb-zylos-skills.md)
