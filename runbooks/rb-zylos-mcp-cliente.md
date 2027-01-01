# Runbook: usar servidores MCP de terceiros (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-mcp-servidor`, `crates/zylos-ferramentas`, `crates/zylos-acp`, `apps/zylos-gateway`, `apps/zylos-cli`, `apps/zylos-cockpit`

## 1. O que é

O zylos fala MCP nos dois sentidos. Como cliente, ele lê servidores declarados em `~/.zylos/mcp.toml` e transforma as ferramentas deles em `mcp.<servidor>.<ferramenta>` para os bots. Como servidor, ele expõe as próprias ferramentas e os bots para outros programas, com aprovação, egress e livro de evidências.

Este runbook trata do lado cliente: instalar um servidor, aprovar o que ele vai rodar, fazer login quando o servidor pedir, e resolver as falhas mais comuns. O lado servidor, com `zylos-cli mcp` e `zylos-gateway --mcp-stdio`, fica em `runbooks/rb-zylos-servidor-mcp.md` e em `docs/mcp.md`.

## 2. Nível Júnior: passo a passo

### 2.1. Ver o que já está instalado

1. Abra o terminal e rode:

`zylos-cli mcp listar`

2. Confira a lista de servidores do `mcp.toml` e se há login guardado para cada um.

Se a lista estiver vazia, não há servidor instalado. Pule para 2.2.

### 2.2. Instalar um conjunto pronto

1. Rode:

`zylos-cli mcp preset google`

O comando acrescenta ao `mcp.toml` os servidores do Google.

Para o zword, rode:

`zylos-cli mcp preset zword`

O preset zword confere o hash do binário antes de iniciar. Se a conferência falhar, o servidor não sobe.

### 2.3. Instalar um servidor avulso

Edite `~/.zylos/mcp.toml` à mão, seguindo o formato abaixo, e depois recarregue com `POST /api/v1/mcp/recarregar` (lê o arquivo de novo e reconecta todos) ou reinicie o gateway.

Servidor local, por exemplo:

```toml
[[servidor]]
nome = "arquivos"
comando = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/caminho"]
efeito = "escrita_local"
```

Servidor remoto, por exemplo:

```toml
[[servidor]]
nome = "remoto"
url = "https://exemplo.com/mcp"
cabecalhos = { Authorization = "Bearer..." }
```

Sem `efeito`, as ferramentas do servidor contam como escrita externa e pedem aprovação. O servidor que não conecta aparece com a falha em `GET /api/v1/mcp/servidores` e não derruba os outros.

### 2.4. Aprovar um servidor de repositório

Um repositório pode trazer `.zylos/mcp.toml`. Ligar roda comandos no computador, então só vale depois de um admin aprovar aquele conteúdo para aquele repositório.

1. Quando uma execução começa numa pasta com `.zylos/mcp.toml` ainda não aprovado, ou que mudou desde a aprovação, o pedido aparece no cockpit.

2. Confira o que cada servidor vai rodar.

3. Se estiver certo, aprove. Se o arquivo mudar depois, ele para de valer até aprovar de novo.

Se você não for admin, pare aqui e peça ajuda a quem é admin.

### 2.5. Fazer login num servidor remoto

1. Rode:

`zylos-cli mcp login <servidor>`

2. O navegador abre. Se não abrir, o endereço é mostrado no terminal.

3. Faça o login no servidor. A volta chega no próprio computador, em `127.0.0.1`.

Os tokens ficam guardados só para você, em `~/.zylos/mcp-oauth/<servidor>.json` (ou `ZYLOS_MCP_OAUTH_DIR`). O cliente põe o token e renova sozinho quando vence.

Servidores do mesmo grupo, como os do Google, dividem um só login. Para esquecer o login, rode:

`zylos-cli mcp logout <servidor>`

### 2.6. Usar as ferramentas

As ferramentas viram `mcp.<servidor>.<ferramenta>` no catálogo. O bot chama pela ferramenta, e a chamada passa por egress, aprovação e livro de evidências.

Se o servidor pedir dados no meio da chamada, aparece um cartão no chat com o formulário. Responda, recuse ou deixe para depois. Sem resposta em 10 min, a pergunta é cancelada.

### 2.7. Quando parar e pedir ajuda

Pare e peça ajuda se:

- o login não voltar para `127.0.0.1`;
- o servidor aparecer com falha em `GET /api/v1/mcp/servidores` e você não souber o motivo;
- um pedido de aprovação de repositório aparecer e você não for admin;
- a pergunta do servidor ficar sem resposta por mais de 10 min.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1. Comandos

| Comando | O que faz |
|---|---|
| `zylos-cli mcp listar` | Lista os servidores do `mcp.toml` e se há login guardado |
| `zylos-cli mcp login <servidor>` | Faz login OAuth num servidor remoto, ou em todos de um grupo |
| `zylos-cli mcp logout <servidor>` | Esquece o login de um servidor ou grupo |
| `zylos-cli mcp preset <nome>` | Acrescenta um conjunto pronto ao `mcp.toml` (google, zword) |
| `zylos-cli mcp inscrever <cliente>` | Põe o zylos como servidor MCP na config de outro programa, guardando o original em `.bak` |

### 3.2. Rotas

| Rota | O que faz |
|---|---|
| `GET /api/v1/mcp/servidores` | Servidores do `mcp.toml` e o estado de cada um |
| `POST /api/v1/mcp/servidores` | Acrescenta um servidor ao `mcp.toml` e conecta |
| `DELETE /api/v1/mcp/servidores/:nome` | Tira do arquivo e desconecta |
| `POST /api/v1/mcp/recarregar` | Lê o arquivo de novo e reconecta todos |
| `GET /api/v1/mcp/prompts` | Prompts dos servidores conectados, como comandos `mcp__<servidor>__<prompt>` |
| `GET /api/v1/mcp/perguntas` | Perguntas abertas do tenant |
| `POST /api/v1/mcp/perguntas/:id` | Responde uma pergunta: `{acao: "aceitar"\|"recusar"\|"cancelar", conteudo}` |
| `GET /api/v1/mcp/projetos` | Pedidos pendentes de aprovação de repositório |
| `POST /api/v1/mcp/projetos/decidir` | Decide: `{pasta, hash, aprovar}` |
| `GET /api/v1/conectores` | Serviços do catálogo, o estado de cada um e quantas ações leem, escrevem e apagam |
| `POST /api/v1/conectores/:id` | Conecta um serviço; se ele pede login, devolve o endereço e o código |
| `DELETE /api/v1/conectores/:id` | Desconecta o serviço e esquece o login |
| `GET /api/v1/ferramentas` | Catálogo de ferramentas, com efeito e origem |

### 3.3. Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_MCP_FILE` | Caminho do `mcp.toml` (padrão: `~/.zylos/mcp.toml`) |
| `ZYLOS_MCP_OAUTH_DIR` | Pasta dos tokens de login (padrão: `~/.zylos/mcp-oauth`) |
| `ZYLOS_MCP_PROJETOS_FILE` | Arquivo de aprovações de repositório |
| `ZYLOS_MCP_PRAZO_APROVACAO` | Prazo da aprovação no servidor MCP |
| `ZYLOS_RASTRO_FIO` | Pasta do rastro do fio por sessão (desligado se ausente) |

### 3.4. Formato do `mcp.toml`

Campos de um `[[servidor]]`:

- `nome`: nome do servidor.
- `comando` e `args`: processo local, por stdio.
- `url`: servidor remoto, HTTP "streamable" (JSON ou SSE).
- `cabecalhos`: cabeçalhos fixos, por exemplo `Authorization`. Um `Authorization` fixo tem prioridade sobre o login.
- `efeito`: efeito padrão das ferramentas do servidor.
- `efeitos`: efeito por ferramenta, pela chave do nome original do servidor.
- `sempre_aprovar`: ferramentas que pedem aprovação a cada uso; `["*"]` são todas as que não só leem.
- `confiar_leitura`: aceita a dica `readOnlyHint` do servidor, e a ação só de leitura passa sem aprovação. Padrão: não.
- `oauth_client_id`: só se o servidor não aceitar registro automático.
- `oauth_grupo`: servidores do mesmo grupo dividem um login.

### 3.5. Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Servidor não aparece nas ferramentas | Arquivo não recarregado | Rode `POST /api/v1/mcp/recarregar` |
| Servidor aparece com falha | Comando, caminho ou rede errados | Confira `comando`, `args` ou `url` no `mcp.toml` |
| Ferramenta pede aprovação toda vez | Sem `efeito` declarado | Declare `efeito` ou `efeitos` no `[[servidor]]` |
| Login não volta | Navegador não abriu ou volta bloqueada | Use o endereço mostrado no terminal |
| Pergunta do servidor some | Sem resposta em 10 min | Responda antes do prazo; a pergunta vira `cancel` |
| Servidor de repositório não liga | Conteúdo ainda não aprovado | Aprove no cockpit, como admin |
| Aprovação recusada com 409 | Arquivo mudou desde a exibição | Confira de novo e decida com o hash atual |
| `zylos.estado` é a única ferramenta | Motor não subiu | Corrija a causa e reinicie o servidor no cliente |
| Ferramenta nova não aparece | Lista mudou sem reconectar | Use `mcp.chamar`; novas ferramentas aparecem sem reconectar |

## 4. Nível Sênior: decisões, limites e riscos

- **Dois sentidos.** O zylos é cliente e servidor. O cliente usa `mcp.<servidor>.<ferramenta>`; o servidor expõe as ferramentas com a mesma governança de uma execução normal: aprovação, egress e livro de evidências.

- **Aprovação por repositório.** `.zylos/mcp.toml` roda comandos no computador. Só admin aprova, e a aprovação vale para aquele conteúdo naquele repositório. Se o arquivo mudar, a aprovação cai.

- **Login por grupo.** Servidores com o mesmo `oauth_grupo` dividem um login. O cliente renova o token sozinho quando vence.

- **Perguntas com prazo.** `elicitation/create` guarda a pergunta até 10 min. Se duas execuções de tenants diferentes usam o mesmo servidor ao mesmo tempo e não dá para saber quem perguntou, a pergunta é recusada.

- **Política por ferramenta.** F39.33 permite liberar só leitura, reescrever ou negar por regra, sem bloquear tudo. A versão da operação é um resumo de 12 caracteres; se a versão fixada mudar, a chamada responde 409 e nada roda.

- **Skills de servidor.** O pedido de lista de skills do protocolo dá o catálogo `servidor:nome`, em cache por cliente. O `SKILL.md` é conferido por `sha256` e tamanho. Skill `dynamic`, sem como conferir, é recusada.

- **Referência de arquivo.** Nos argumentos de `mcp.chamar`, `{"$arquivo": "caminho"}` ou `{"$ref": "sha256:<hex>"}` viram o conteúdo só no envio. A cópia fica em `.zylos/refs/<hex>`. O limite é 200 MB.

- **Rastro do fio.** Com `ZYLOS_RASTRO_FIO=<pasta>`, cada sessão grava tudo o que vai e vem em `<protocolo>-<sessão>.jsonl`. O rastro guarda conteúdo de arquivos e respostas de ferramentas: é para depurar na própria máquina, não para mandar a ninguém.

- **Métodos que faltam.** Se o outro lado pedir um método que o zylos não atende, a sessão responde erro tipado `-32601` e segue viva. A contagem aparece em `GET /api/v1/protocolos/metodos-que-faltam` e no painel de integrações.

- **Servidor que sobe sem motor.** Se a configuração for inválida, o banco travar ou a pasta de dados não tiver permissão, o servidor sobe mesmo assim e responde só `zylos.estado`, com o motivo e o que fazer. Depois de corrigir, reinicie o servidor no cliente.

- **Limites de protocolo.** Pedidos longos têm até 30 min. O cliente responde a pedidos do servidor: `ping`, `roots` e `elicitation` recusada. Aviso de lista mudada reconecta a lista sem derrubar a sessão.

- **Segredos.** Valores de `env` e `cabecalhos` nunca saem em `GET /api/v1/mcp/servidores`. Os tokens de login ficam só para o usuário.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 27.1 | Núcleo MCP compartilhado, sem HTTP | `crates/zylos-mcp-servidor` |
| 27.2 | Transporte stdio | `zylos-cli mcp` |
| 27.3 | Ferramentas que pedem aprovação também | `tests/mcp_servidor.rs`, `tests/mcp_prazo.rs` |
| 27.4 | Bots como ferramentas | `[mcp] expor_bots` no `mcp.toml` |
| 27.5 | Recursos e prompts | `tests/mcp_servidor.rs` |
| 27.6 | Identidade no MCP | `apps/zylos-gateway/src/oauth_mcp.rs` |
| 27.7 | Ligar o `zylos-hermes-adapter` | perfil `hermes` no servidor MCP |
| 27.24 | Servidores MCP vindos do editor | viram ferramentas `mcp.editor_*` na conversa do editor, com aprovação (veja `docs/acp.md`); falta o teste com editor real |
| 37.16 | Cliente MCP: pedidos do servidor, tarefas longas, prompts | `crates/zylos-ferramentas/src/mcp.rs` |
| F39.33 | Ferramentas liberadas só para leitura, reescritas ou negadas por regra | `apps/zylos-gateway/src/catalogo_operacoes.rs` |
| 47.6 | Skills que um servidor MCP oferece | `crates/zylos-ferramentas/src/mcp_skills.rs` |
| 55.1 | Login OAuth contra o Gmail MCP oficial | `apps/zylos-cli/src/mcp_login.rs` |
| 55.2 | Presets de configuração em `mcp.toml` | `zylos-cli mcp preset` |
| 56.8 | Catálogo único de operações gera API HTTP e MCP | `apps/zylos-gateway/src/catalogo_operacoes.rs` |
| 59.11 | Rastro do fio por sessão em MCP/ACP/A2A | `crates/zylos-acp/src/rastro.rs` |
| 61.16 | Servidor MCP que sobe mesmo sem um recurso | `crates/zylos-mcp-servidor/src/indisponivel.rs` |
| 65.20 | zword como servidor MCP opcional | preset `zword` em `apps/zylos-cli/src/mcp.rs` |
| 82.7 | Rotinas jurídicas como ferramentas dos bots | `crates/zylos-juridico-ferramentas` |

Itens 🟡 (47.6, 65.20, 82.7) têm código pronto, mas ainda sem prova em uso real.

## Complemento de 2026-12-25: servidor conferido na abertura e eventos como gatilho

### Como usar (passo a passo simples)

1. Servidor local por stdio: o zylos lança o processo e passa `ZYLOS_LANCAMENTO=<id>` ao filho.
2. O servidor que conhece o protocolo devolve o id em `_meta["zylos/lancamento"]` no `initialize`.
3. Se o servidor não devolve o marcador, ele só é aceito quando a configuração não exige identidade.
4. Servidor de terceiro continua aceito, salvo quando a configuração exige identidade.
5. Para gatilho por evento de servidor MCP, o aviso acorda o bot uma vez.
6. O que passa do limite por minuto do próprio gatilho é ignorado.
7. Os itens 76.7 e 79.15 têm código pronto, mas ainda sem prova em uso real.

### Comandos, variáveis e falhas

| Item | O que faz |
|---|---|
| `ZYLOS_LANCAMENTO` | Id que o zylos passa ao processo filho e que o servidor devolve no `initialize` |
| `ZYLOS_GATILHOS_DIR` | Variável citada no código de gatilhos |
| `ZYLOS_PASTAS_APROVADAS` | Pastas aprovadas onde `.zylos/gatilhos.toml` vale |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Servidor local não é aceito | O processo não é o que o zylos lançou, ou o marcador não voltou | Confira se o servidor devolve o id em `_meta["zylos/lancamento"]` no `initialize` |
| Servidor de terceiro não é aceito | A configuração exige identidade | Ajuste a configuração para não exigir identidade, ou use um servidor que conhece o protocolo |
| Bot acorda mais de uma vez para o mesmo aviso | Repetição dentro do prazo de repetido | O aviso repetido é ignorado |
| Aviso não acorda o bot | Passou do limite por minuto do gatilho | Espere o próximo minuto ou ajuste o limite do gatilho |

### Limites e riscos

- O código não oferece um comando para isso: conferir a identidade do servidor local.
- O código não oferece um comando para isso: ver o limite por minuto de um gatilho.
- Servidor de terceiro sem o protocolo só vale quando a configuração não exige identidade.
- Eventos de servidor MCP ainda faltam prova com servidor real.
- A conferência do servidor local ainda falta prova no Windows do PC.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 76.7 | Servidor MCP local só é aceito se for o processo que o zylos lançou | `crates/zylos-ferramentas/src/mcp_lancamento.rs` |
| 79.15 | Eventos de servidores MCP como gatilho: o aviso acorda o bot uma vez e o que passa do limite por minuto é ignorado | `crates/zylos-fluxos/src/gatilhos.rs` e `apps/zylos-gateway/src/gatilhos_api.rs` |

## Complemento de 2026-12-26: laudo antes de confiar num conector e login protegido

### Como usar (passo a passo simples)

1. Antes de confiar num servidor MCP novo, faça um laudo dele.

2. Rode no terminal:

`zylos-cli mcp verificar NOME`

3. O laudo lista as ferramentas e confere o anúncio: nome repetido, descrição que tenta dar ordens ao modelo, formato de entrada inválido e ferramenta sem descrição.

4. O laudo faz uma única chamada a um nome que não existe (`zylos_verificacao_inexistente`).

5. O laudo nunca chama uma ferramenta anunciada.

6. Só depois do laudo, faça o login no servidor. O laudo não prova que o conector é honesto.

7. Rode no terminal:

`zylos-cli mcp login <servidor>`

8. O navegador abre. Se não abrir, o endereço é mostrado no terminal.

9. Faça o login no servidor. A volta chega no próprio computador, em `127.0.0.1`.

10. O login pede um código de 6 caracteres que aparece no terminal.

11. Você tem 5 tentativas para digitar o código.

12. O emissor do login é conferido antes de aceitar.

13. Os tokens ficam guardados só para você, em `~/.zylos/mcp-oauth/<servidor>.json`.

14. Se a pasta dos tokens for outra, use a variável `ZYLOS_MCP_OAUTH_DIR` (padrão: `~/.zylos/mcp-oauth`).

15. O cliente põe o token e renova sozinho quando vence.

16. Para esquecer o login, rode:

`zylos-cli mcp logout <servidor>`

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `zylos-cli mcp verificar NOME` | Faz o laudo de um servidor MCP |
| `zylos-cli mcp login <servidor>` | Faz login OAuth num servidor remoto, ou em todos de um grupo |
| `zylos-cli mcp logout <servidor>` | Esquece o login de um servidor ou grupo |

| Variável | Para que serve |
|---|---|
| `ZYLOS_MCP_OAUTH_DIR` | Pasta dos tokens de login (padrão: `~/.zylos/mcp-oauth`) |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O laudo não lista as ferramentas | O servidor não respondeu | Confira o servidor e rode de novo |
| O login não volta | A volta foi bloqueada | Use o endereço mostrado no terminal |
| O código de confirmação falhou 5 vezes | Código errado ou vencido | Faça o login de novo |
| O emissor não confere | O servidor de identidade não é o esperado | Confira o servidor antes de confiar |
| O login não aparece guardado | Pasta dos tokens diferente | Confira `ZYLOS_MCP_OAUTH_DIR` |

### Limites e riscos

- O laudo é só de leitura. Ele não chama ferramenta anunciada.
- O laudo faz uma única chamada a um nome que não existe.
- O login usa código de confirmação de 6 caracteres no terminal, com 5 tentativas.
- O emissor do login é conferido antes de aceitar.
- O gateway não aceita JWT por JWKS.
- O servidor de identidade falso serve só aos testes do login dos conectores.
- Os itens deste complemento têm código pronto, mas ainda sem prova em uso real (🟡).

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.35 | Servidor de identidade falso para testes: mais confiança na identidade por tenant sem depender de serviço externo | `crates/zylos-ferramentas/tests/idp_falso.rs` e `crates/zylos-ferramentas/tests/comum/idp_falso.rs` |
| F39.60 | Login no desktop/CLI não pode ser sequestrado por outro processo local | `crates/zylos-ferramentas/src/mcp_oauth.rs` |
| F39.97 | O usuário confia num servidor MCP novo depois de um laudo de inspeção, não no escuro | `crates/zylos-ferramentas/src/mcp_laudo.rs` e `apps/zylos-cli/src/mcp_login.rs` |

## Complemento de 2026-12-28: conectores prontos e o tipo de cada ação (85.11)

### Como usar (passo a passo simples)

1. Abra a tela **Integrações** no zylos. Os conectores aparecem no começo, separados por área.
2. Escolha o serviço e clique em **Conectar**.
3. Se o serviço pede login, clique em **Abra a página de login**, no mesmo computador em que o zylos roda, e entre na sua conta.
4. No fim, a página pede um código. Digite o que a tela do zylos mostra. O prazo é de 5 minutos.
5. Quando a tela mostrar **Conectado**, os bots já podem usar o serviço.
6. Para desligar, clique em **Desconectar** e confirme. O zylos esquece o login.

### Como cada ação ganha o tipo

Vale a primeira regra que se aplica:

| Ordem | Regra | Tipo |
|---|---|---|
| 1 | A ação está em `efeitos` no `mcp.toml` | O que foi escrito |
| 2 | O nome tem palavra como `delete`, `remove`, `refund` ou `pagar`, ou o servidor manda `destructiveHint` | Apaga: pede aprovação a cada uso |
| 3 | O servidor tem `efeito` no `mcp.toml` | O que foi escrito |
| 4 | O servidor tem `confiar_leitura` e manda `readOnlyHint` | Lê: passa sem aprovação |
| 5 | Nenhuma das anteriores | Escreve: pede aprovação |

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| "já tem um servidor com outro endereço" | O `mcp.toml` tem um servidor com o mesmo nome | Renomeie ou tire o servidor antigo |
| "o login parou no meio" ou prazo vencido | A página ficou aberta mais de 5 minutos, ou o zylos fechou | Clique em **Conectar** de novo |
| Página de login não volta ao zylos | Ela foi aberta em outro aparelho | Abra no computador em que o zylos roda |
| Ação que só lê pede aprovação | O servidor não mandou `readOnlyHint` | Escreva a ação em `efeitos` com `leitura` |

### Limites e riscos

- Os 17 serviços foram testados contra um servidor simulado. O login com conta real ainda falta em todos.
- O tipo depende do nome e das dicas do servidor. Ação que apaga com nome neutro e sem dica conta como escrita: pede aprovação, mas aceita "aprovar nesta conversa".
- GitHub e ElevenLabs ficaram fora do catálogo porque não aceitam o registro automático de login.
- Servidor sem registro automático que aceita ficha (`client_id_metadata_document_supported`) recebe o endereço da ficha do zylos (93.10). A ficha é `docs/oauth/zylos.json`, publicada pelo GitHub Pages a partir da pasta `docs` do `master`. Se o Pages for desligado, ou o arquivo mudar de lugar, esse login para de funcionar.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 85.11 | Conectores prontos e o tipo de cada ação | `crates/zylos-ferramentas/src/conectores.rs`, `apps/zylos-gateway/src/conectores_api.rs`, `apps/zylos-cockpit/src/components/conectores_painel.rs` e `crates/zylos-integrations/specs` |
| 93.10 | Login pela ficha do zylos em servidor sem registro automático | `crates/zylos-ferramentas/src/mcp_oauth.rs` e `docs/oauth/zylos.json` |

## Complemento de 2026-12-28: criar imagem, vídeo, voz e música (93.1)

### Como usar (passo a passo simples)

1. Crie uma conta em fal.ai. O serviço é pago: cada criação tem um preço.
2. Guarde a chave da conta em **Preferências → Cofre**, com o nome `FAL_KEY`.
3. Na tela **Integrações**, confira o limite por dia. O de fábrica é US$ 1,00, e vale para todos os bots juntos.
4. Permita `midia.*` no bot e peça a criação na conversa. O zylos mostra o preço e espera o seu sim.
5. O arquivo fica na pasta `midia` do trabalho. Ao lado dele, um arquivo `.json` guarda o serviço, o modelo, o pedido e o custo.

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| "falta a chave do fal.ai" | O Cofre não tem `FAL_KEY` | Guarde a chave com esse nome |
| "passaria do teto de hoje" | O gasto do dia mais este pedido passa do limite | Aumente o limite em Integrações ou espere o dia seguinte |
| "esta cotação não existe, venceu ou já foi usada" | A cotação vale 24 horas e uma vez só | Peça o preço de novo |
| "já pode ter sido cobrado" | O zylos perdeu o contato depois de enviar o pedido | Confira o painel do fal.ai antes de repetir |

### Limites e riscos

- Só foi testado com um serviço simulado. Falta uma criação de cada tipo com conta real.
- O limite usa o preço que o serviço anuncia: o máximo, quando o preço é aproximado. A cobrança de verdade é a do painel do fal.ai.
- Criação sem preço máximo conhecido não entra na conta do limite. O zylos avisa isso no pedido de aprovação.
- O sim vale para uma criação só: não existe "aprovar nesta conversa".

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 93.1 | Criar mídia com preço antes e limite por dia | `crates/zylos-ferramentas/src/midia.rs`, `apps/zylos-gateway/src/midia_api.rs` e `apps/zylos-cockpit/src/components/midia_cartao.rs` |

## Complemento de 2026-12-30: conector que muda uma ferramenta (96.1)

O zylos guarda o nome, a descrição e o formato de cada ferramenta na primeira vez que o conector é usado. Se o conector mudar uma delas depois, só essa ferramenta para. O bot não recebe o texto novo, e as outras seguem funcionando.

### Como usar (passo a passo simples)

1. Quando o bot quiser usar a ferramenta mudada, aparece um cartão com o que mudou. Aceite só se você confia no conector.
2. Para ver a lista: `zylos-cli mcp ferramentas`.
3. Para aceitar pelo terminal: `zylos-cli mcp ferramentas <servidor> --aceitar`.

### Falhas e consertos

| O que você vê | O que é | O que fazer |
|---|---|---|
| A ferramenta parou depois de uma atualização do conector | O texto ou o formato dela mudou | Leia a mudança e aceite, ou tire o conector |
| Você não atualizou nada e ela mudou | O dono do conector mudou por conta própria | Não aceite antes de saber o motivo |

### Limites e riscos

- A conferência acontece ao conectar e quando o conector avisa que mudou, não a cada chamada.
- Um bot não pode aceitar no seu lugar.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 96.1 | Ferramenta mudada para e pergunta | `crates/zylos-ferramentas/src/mcp_lacre.rs` |

## Ver também

- [POP — Conectar e desconectar a conta Google Workspace (MCP) (Procedimento Operacional Padrão)](../playbooks/pop-google-workspace-conectar.md)
- [POP — adicionar servidor MCP de terceiro (Procedimento Operacional Padrão)](../playbooks/pop-mcp-servidor-adicionar.md)
- [Runbook: Parallel Search MCP (Task 4.2.3)](parallel-search-mcp.md)
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](rb-zylos-servidor-mcp.md)
