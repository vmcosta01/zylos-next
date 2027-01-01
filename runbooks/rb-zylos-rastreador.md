# Runbook: raspagem, rastreio, pesquisa na web, pesquisa profunda (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-rastreador`, `crates/zylos-ferramentas`, `crates/zylos-browser`, `crates/zylos-evolucao`, `crates/zylos-rag`, `apps/zylos-gateway`

## 1. O que é

O zylos lê páginas da web de três jeitos. O primeiro é o rastreador: ele segue links a partir de uma URL, respeita o `robots.txt` e o `Crawl-delay`, e grava o conteúdo principal de cada página em Markdown limpo. O segundo é o navegador real: um Chrome, Edge ou Chromiumsem janela, aberto na primeira chamada e reaproveitado, para páginas que dependem de JavaScript, login ou formulário. O terceiro é a pesquisa: o bot busca na web com `web.buscar` e lê a página com `web.ler`; quando o zylos está ocioso, o pesquisador proativo pega um item vencido da pauta e pesquisa sozinho.

O rastreador também aprende. Ele pode extrair campos de uma página com seletores CSS ou XPath, sem usar modelo de linguagem. Pode filtrar o que importa com uma consulta, usando BM25 e embeddings. Pode abrir sites com login, usando um perfil de navegador em que o login já foi feito ou cookies importados. E pode aprender operações de leitura para sites sem API, comparando duas execuções e achando os parâmetros que mudam.

## 2. Nível Júnior: passo a passo

Para rastrear um site inteiro, use o comando `crawl` da CLI. Ele roda nesta máquina e grava as páginas em Markdown.

1. Abra o terminal e digite `zylos-cli crawl <URL>`, trocando `<URL>` pelo endereço do site. Se quiser limitar, acrescente `--profundidade <PROFUNDIDADE>` e `--max-paginas <MAX_PAGINAS>`.
2. Espere o comando terminar. Se ele terminar sem erro, as páginas foram gravadas em Markdown.
3. Se o comando não terminar ou mostrar erro, pare e peça ajuda. Não tente de novo sem ajuda.

Para ler uma página que depende de JavaScript, login ou formulário, use o navegador. Peça ao bot para abrir a página com `navegador.abrir` e depois ler com `navegador.ler`. O navegador abre sozinho na primeira chamada e é reaproveitado.

1. Peça ao bot para abrir a página.
2. Se o bot pedir aprovação para digitar algo, confira o que ele vai digitar e aprove só se estiver certo.
3. Se o bot não conseguir ler a página, pare e peça ajuda. Não digite senhas por conta própria no navegador.

Para pesquisar algo na web, pergunte ao bot. Ele usa `web.buscar` e `web.ler`. Se a resposta vier com fontes, confira as fontes antes de usar.

1. Faça a pergunta ao bot.
2. Se a resposta trouxer fontes, abra as fontes e confira se elas dizem o que o bot afirmou.
3. Se o bot disser que não sabe, ele anota a pergunta na pauta. O pesquisador pode pesquisar depois, quando o zylos estiver ocioso. Não é preciso fazer nada.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli crawl <URL>` | Rastreia um site e grava as páginas em Markdown (roda nesta máquina). |
| `zylos-cli status` | Check gateway and subsystem health. |
| `zylos-cli modelos estado` | Mostra se o modelo local está instalado e qual embedder o gateway vai usar. |
| `zylos-cli modelos baixar` | Baixa os modelos da busca (multilingual-e5-large e o reordenador, ~875 MB) para `~/.zylos/modelos` (ou `ZYLOS_MODELOS_DIR`), conferindo o SHA-256 de cada arquivo. |

### Ferramentas do navegador

| Ferramenta | Para que serve |
|---|---|
| `navegador.abrir` | Abre uma página no navegador sem janela. |
| `navegador.ler` | Lê o texto da página aberta. |
| `navegador.retrato` | Mostra a árvore de acessibilidade da página, com refs `@e1`, `@e2` e assim por diante. |
| `navegador.clicar` | Clica num elemento da página. |
| `navegador.digitar` | Digita num campo. É escrita externa e pede aprovação. |
| `navegador.tecla` | Pressiona uma tecla. |
| `navegador.captura` | Tira uma captura da página. |
| `navegador.fechar` | Fecha a aba. |
| `navegador.explorar` | Percorre um site pelos links e devolve o manual das telas. |
| `web.aprender` | Aprende, com dois exemplos, a consultar um site sem API. Pede aprovação. |
| `web.consultar` | Repete uma consulta aprendida com outros valores. |

O navegador abre um Chrome, Edge ou Chromium sem janela na primeira chamada e reaproveita a mesma instância. Cada execução tem a sua aba. Use quando `web.ler` não basta: página que depende de JavaScript, login ou formulário.

Endereços internos são bloqueados (proteção contra SSRF), como em `web.ler`, na URL pedida e na URL final depois de carregar. `digitar` é escrita externa e pede aprovação (equivalência pelo seletor). `clicar` e `tecla` contam como rede: podem enviar formulário já preenchido, mas o preenchimento já passou por aprovação.

### Variáveis de ambiente

| Variável | Para que serve |
|---|---|
| `ZYLOS_NAVEGADOR_PERFIL` | Perfil persistente (logins guardados). |
| `ZYLOS_CHROME` | Executável do Chrome, Edge ou Chromium. |
| `ZYLOS_NAVEGADOR_JANELA=1` | Abre o navegador com janela. |
| `ZYLOS_NAVEGADOR_LEVE` | Caminho do Obscura, ou `1` para achar no `PATH`: motor leve na leitura de páginas (desligado por padrão). |
| `ZYLOS_RASTREIOS_DIR` | Onde ficam os rastreamentos (padrão `~/.zylos/rastreios`). |
| `ZYLOS_RASTREIOS_POR_TENANT` | Rastreamentos separados por tenant. |
| `ZYLOS_RASTREIO_BOT` | Bot usado no rastreamento. |
| `ZYLOS_MODELOS_DIR` | Pasta dos modelos locais. |
| `ZYLOS_GRAVAR_LIMIARES=1` | Regrava os limiares do portão da busca no CI. |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `POST /api/v1/crawl` | Começa um rastreamento em segundo plano e devolve `202 {crawl_id}`. |
| `GET /api/v1/crawl` | Lista os rastreamentos, do mais novo ao mais velho. |
| `GET /api/v1/crawl/:id?desde=1&limite=50` | Progresso e as páginas de um rastreamento. |
| `GET /api/v1/crawl/:id/eventos` | Eventos em tempo real (SSE): `inicio`, `pagina`, `erro`, `fim`. |
| `POST /api/v1/crawl/:id/cancelar` | Cancela um rastreamento. |
| `POST /api/v1/crawl/perfis` | Cria um perfil de login do rastreador. |
| `GET /api/v1/crawl/perfis` | Lista os perfis do tenant (nome, quando, quantos cookies; nunca os valores). |
| `DELETE /api/v1/crawl/perfis/:nome` | Fecha o navegador do perfil e apaga a pasta. |

Para criar um perfil de login, envie `POST /api/v1/crawl/perfis` com `{nome, url, acoes, verificar}`: abre `url` num perfil de navegador próprio, faz as ações (digitar usuário e senha, clicar em entrar) e confere que `verificar` (um seletor que só aparece logado) apareceu. Um `texto` de `digitar` pode citar o cofre do tenant com `{{cofre:NOME}}`, então a senha não passa pelo pedido. Com `{nome, cookies}` (sem `url`) só guarda cookies exportados de outro navegador.

Depois, `POST /api/v1/crawl` com `"sessao": {"perfil": "nome"}`. As páginas abrem no perfil (quando o login foi pelo navegador) e os cookies dele vão também nas buscas sem navegador. Os perfis ficam no `zylos-browser-persistent`: metadados e cookies em `<rastreios>/perfis.db`, pastas do Chrome em `<rastreios>/perfis/`, um por perfil.

### Modos e limites do rastreador

Modos: `bfs` (padrão), `dfs` e `melhor` (os links mais parecidos com a `consulta` vão na frente).

Filtros e limites: `profundidade` (até 20) e `max_paginas` (até 5000). `mesmo_dominio` (padrão: sim). `incluir`/`excluir` por glob de URL: `*` dentro de um segmento, `**` qualquer coisa. `regex`. Links para arquivos que não são página (imagens, zip, css, js) ficam de fora; PDF e DOCX são lidos.

Regras do site: respeita `robots.txt`, inclusive o `Crawl-delay`. `sitemap: true` lê `sitemap.xml` e os listados no `robots.txt`, incluindo índices de sitemap. `por_segundo` limita as requisições por domínio, e `paralelo` limita as buscas ao mesmo tempo.

Saídas por página: Markdown limpo do conteúdo principal, com os links numerados. Links internos e externos. Imagens com texto alternativo. Tabelas. Metadados: OpenGraph, Twitter, `description`, `canonical`, `lang`. JSON-LD. Com `consulta`, o Markdown ajustado: só os parágrafos sobre o assunto, por BM25.

Extração estruturada: `{"tipo": "seletores", "base": "div.produto", "campos": {"nome": {"seletor": ".nome"}, "link": {"seletor": "a", "atributo": "href"}}}` usa CSS e nenhum LLM. XPath no mesmo esquema: um seletor que começa com `/`, `./` ou `(` é XPath, ou use `"xpath"` no campo. Com `"base": "//div[@class='produto']"`, os campos relativos (`./a/@href`) são lidos em cada item. Vale atributo (`/@href`), texto e valores.

### Pesquisa profunda e pesquisador proativo

O pesquisador proativo anota na pauta (`~/.zylos/evolucao/pauta.json`) até 2 perguntas que o bot não soube responder. Quando o zylos está ocioso, pesquisa um item vencido com `web.buscar`, pede ao modelo um resumo curto com as fontes e grava em `wiki/pesquisa/<tópico>.md` (camada 2; o executor não lê a wiki, quem propõe lê).

O texto que vem da web entra no prompt dentro de um marcador com nonce novo a cada chamada; um fechamento forjado na página não fecha o marcador. Cada item tem `proxima_em`; falha (busca ou modelo) volta para a pauta com recuo exponencial até 4 h, e desiste depois de `TENTATIVAS_MAXIMAS` (5). A pauta sobrevive a reiniciar. Tudo dentro do teto diário, pela autonomia (`Acao::Wiki`, nível 1).

Constantes do pesquisador: `TENTATIVAS_MAXIMAS: u32 = 5`, `RECUO_MAXIMO_HORAS: i64 = 4`, `PAUTA_MAXIMA: usize = 50`.

### Portão da busca no CI

`cargo test -p zylos-rag --test avaliacao` com `evals/rag/limiares.json`. A avaliação de 200 perguntas confere as fixtures antes de tudo e lista todos os problemas (id repetido, documento que não existe, trecho que não aparece exatamente uma vez); mede também o MRR por documento e o de uma linha de base por palavras inteiras (como `rg -nw`); e compara com os limiares gravados (tolerância 0,01). Para regravar depois de uma melhora: `ZYLOS_GRAVAR_LIMIARES=1 cargo test -p zylos-rag --test avaliacao`. Limite honesto: o portão que roda em todo CI mede o hashing local (sem modelo); o do modelo e5 + jina só roda no job `rag-modelo`.

### Ler qualquer página: JavaScript, PDF, modo furtivo e seletores

**JavaScript (69.1).** `web.ler` e `web.rastrear` baixam a página por HTTP. Se ela depende de JavaScript, abrem no navegador do computador. A resposta diz o caminho usado, em `caminho`. Sem Chrome, Edge ou Chromium, vale o que o HTTP trouxe. `ZYLOS_CHROME` aponta o executável.

**PDF e DOCX (69.2).** O zylos reconhece os dois pelo conteúdo, não pelo nome. PDF longo vem em partes de 100 páginas, e `pagina_inicial` continua de onde parou. PDF digitalizado não tem texto, e a mensagem diz isso. PDF com senha, ou que se expande demais, é recusado para não esgotar a memória.

**Modo furtivo (69.3).** Vem desligado. Quem administra liga por domínio, com motivo e prazo de 90 dias, na tela Rastreamentos ou com `zylos-cli furtivo ligar <domínio> --motivo "..."`. `zylos-cli furtivo listar` mostra o que está ligado e até quando. Cada uso fica em `furtivo-uso.jsonl`, na pasta de dados. Nunca vale para Meta e WhatsApp, nem com login ou cookies, respeita o `robots.txt` e não resolve captcha.

**Seletores que se reencontram (69.4).** Enquanto o seletor CSS acha o elemento, o zylos guarda uma impressão dele em `impressoes.db`, na pasta de dados, por 90 dias e separada por dono. Se o site muda e o seletor não acha mais nada, entra o elemento mais parecido, e a troca aparece em `trocas`. Sem um parecido o bastante, o campo fica vazio. `"adaptativo": false` desliga. Vale só para CSS, e nunca em página lida com login.

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Página com JavaScript vem quase vazia | Não há navegador no computador, ou `ZYLOS_CHROME` aponta para o lugar errado | Instale Chrome, Edge ou Chromium, ou corrija `ZYLOS_CHROME`. |
| PDF sem texto | O PDF é digitalizado | Siga o que a mensagem indica para ler o arquivo com reconhecimento de texto. |
| PDF recusado | Tem senha ou se expande demais | Peça uma versão sem senha ou menor. |
| PDF parou no meio | Só vêm 100 páginas por vez | Peça de novo com `pagina_inicial` na página seguinte. |
| "página de desafio anti-robô" ou HTTP 403 | O site barra robôs | Se a página é pública e há motivo, ligue o modo furtivo para o domínio. |
| O modo furtivo parou de valer | O prazo de 90 dias acabou | Ligue de novo, com o motivo. |
| Campo veio com aviso de troca | O site mudou de layout | Confira o valor e corrija o seletor. |

### Refazer o clone sem carregar o original de novo

`web.clonar` e `zylos-cli clonar` guardam por 2 dias a foto do original e os arquivos baixados (F39.103). Ficam em `cache-clone/`, na pasta de dados, até 500 MB, separados por dono. Clonar de novo só carrega a cópia, e a resposta diz há quanto tempo o original foi guardado. Página que ainda mudava ou veio vazia não tem a foto guardada.

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O clone mostra uma versão antiga do site | O original veio do que estava guardado | Peça para atualizar: `atualizar: true` na ferramenta ou `--atualizar` no comando. |
| O original é carregado toda vez | A página nunca para de mudar, ou a pasta de dados não aceita gravação | No segundo caso, o registro mostra "cache do clone desligado"; corrija a permissão da pasta. |
| Falta espaço em disco | Há cópias guardadas | Apague a pasta `cache-clone/`. Nada mais depende dela. |

### Uma busca por vez

Pedidos iguais que chegam juntos (a mesma página, o mesmo documento) esperam a busca que já está em andamento em vez de abrir outra. Quando a busca termina, a chave sai da tabela: o próximo pedido busca de novo, então resultado velho nunca é servido. Se quem buscava foi cancelado no meio, quem esperava tenta de novo (um deles vira o novo buscador). Ligado em `web.ler`, `documentos.importar` e `apps/zylos-gateway/src/modelos_api.rs`.

### Benchmark do rastreador

`cargo run --release -p zylos-e2e --example bench_rastreador -- evals/rastreador/paginas-50.txt <saida>` lê cada URL da lista (uma página, sem seguir links) com o rastreador do gateway: HTTP simples e, quando a página parece precisar de JavaScript, o navegador. Grava `<saida>/pNNN.md` (o Markdown do texto principal, sem a lista de links do fim, na ordem da lista) e `<saida>/resumo.json`, e imprime páginas e segundos. Até 8 páginas ao mesmo tempo. Quem compara com o crawl4AI é `docs/benchmarks/scripts/real_50.py`.

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| A página abre vazia ou sem o conteúdo | A página depende de JavaScript | Use `navegador.abrir` e `navegador.ler` em vez de `web.ler`. |
| O site pede login e a página vem vazia | Sem perfil de login | Crie um perfil com `POST /api/v1/crawl/perfis` e use `"sessao": {"perfil": "nome"}` no `POST /api/v1/crawl`. |
| O bot não sabe responder e a pergunta some | Item ainda não vencido na pauta | Espere o zylos ficar ocioso; o pesquisador pesquisa um item vencido. |
| A busca repete a mesma página várias vezes | Pedidos iguais chegando juntos | A busca por vez (`EmVoo`) faz os pedidos esperarem a busca em andamento. |
| O portão da busca falha no CI | Limiares desatualizados ou fixture com problema | Rode `cargo test -p zylos-rag --test avaliacao`; para regravar, `ZYLOS_GRAVAR_LIMIARES=1 cargo test -p zylos-rag --test avaliacao`. |
| O rastreamento parou no meio | O gateway caiu | Os rastreamentos que pararam no meio são retomados quando o gateway sobe de novo. |
| Endereço interno bloqueado | Proteção contra SSRF | Use um endereço público; endereços internos são bloqueados na URL pedida e na URL final. |

## 4. Nível Sênior: decisões, limites e riscos

O rastreador tem três modos: `bfs` (padrão), `dfs` e `melhor`. O modo `melhor` usa a `consulta` para pôr os links mais parecidos na frente. A profundidade vai até 20 e `max_paginas` até 5000. O filtro `mesmo_dominio` é sim por padrão. O `por_segundo` limita requisições por domínio e o `paralelo` limita buscas ao mesmo tempo.

O filtro de relevância usa BM25 e embeddings do F22. A extração estruturada usa CSS ou XPath e nenhum LLM. O XPath é reconhecido quando o seletor começa com `/`, `./` ou `(` ou quando o campo tem `"xpath"`. Com `"base": "//div[@class='produto']"`, os campos relativos são lidos em cada item.

As operações de leitura aprendidas (`crates/zylos-rastreador/src/operacoes.rs`) comparam duas execuções e extraem slots Param/Cookie/Nonce. A escada é HTTP → fetch na página → navegador. O reparo só vale com replay bom. `web.aprender` e `web.consultar` (`ferramenta_aprender.rs`) usam essa escada em sites reais. A injeção é por janelas sobrepostas, com classificador de injeção por pedaços sobrepostos.

A página como árvore de acessibilidade (`crates/zylos-browser/src/snapshot.rs`) usa refs `@eN` duráveis entre snapshots. O `navegador.retrato` e o `ref` em clicar/digitar usam essas refs. O `navegador.explorar` monta o manual de um site, e o motor leve é opcional (`ZYLOS_NAVEGADOR_LEVE`).

O pesquisador proativo grava em `wiki/pesquisa/<tópico>.md` (camada 2). O executor não lê a wiki; quem propõe lê. O marcador com nonce novo a cada chamada protege contra fechamento forjado na página. O recuo exponencial vai até 4 h e desiste depois de 5 tentativas. A pauta tem no máximo 50 itens.

O portão da busca no CI mede o hashing local (sem modelo) em todo CI. O portão do modelo e5 + jina só roda no job `rag-modelo`. A tolerância é 0,01. A linha de base por palavras inteiras é como `rg -nw`.

O navegador tem `MAX_ABAS: usize = 4`, `MAX_TEXTO: usize = 30_000` e `MAX_PERFIS: usize = 3`. O perfil persistente é `ZYLOS_NAVEGADOR_PERFIL`. O executável é `ZYLOS_CHROME`. Com janela: `ZYLOS_NAVEGADOR_JANELA=1`.

Os perfis de login ficam no `zylos-browser-persistent`: metadados e cookies em `<rastreios>/perfis.db`, pastas do Chrome em `<rastreios>/perfis/`, um por perfil. A senha pode vir do cofre do tenant com `{{cofre:NOME}}` e não passa pelo pedido.

Riscos: o texto da web pode conter instruções forjadas; o marcador com nonce novo a cada chamada reduz o risco, mas não elimina. O `digitar` é escrita externa e pede aprovação; `clicar` e `tecla` contam como rede e podem enviar formulário já preenchido. Endereços internos são bloqueados (SSRF) na URL pedida e na URL final.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.98 | Copia um site próprio, ou com permissão escrita do dono, para arquivos locais: `zylos-cli clonar <URL>` ou a ferramenta `web.clonar`, que sempre pede aprovação. Abre uma prévia no próprio PC, sem script. Como usar: `docs/rastreador.md` | `apps/zylos-cli/src/clonar.rs` e `crates/zylos-rastreador/src/ferramenta_clonar.rs` |
| F39.99 | Aviso legal antes da cópia; logos e fontes licenciadas viram marcadores | `crates/zylos-rastreador/src/clonar.rs` |
| F39.101 | Registro das marcas trocadas no `clone.json` | `crates/zylos-rastreador/src/clonar.rs` |
| F39.103 | Clonar de novo só carrega a cópia; o original vem do que está guardado | `crates/zylos-rastreador/src/clone_cache.rs` |
| 69.1 | Página com JavaScript abre no navegador do computador | `crates/zylos-ferramentas/src/renderizar.rs` |
| 69.2 | Lê PDF com texto e DOCX | `crates/zylos-ferramentas/src/documento_web.rs` |
| 69.3 | Modo furtivo por domínio, desligado de fábrica | `crates/zylos-ferramentas/src/furtivo.rs` |
| 69.4 | Seletores que se reencontram quando o site muda | `crates/zylos-rastreador/src/adaptativo.rs` |
| 25.1a | crawl4AI: login/sessões, XPath, rolagem/cliques, esquema JSON, filtro BM25+embedding, deep crawl; benchmark 50 páginas reais | `crates/zylos-rastreador` (XPath pelo `skyscraper`, `esquema` com conversão de tipos e validação, `sessao`, `acoes`, `filtro`, `orcamento`, `nota_minima_link`; traços `Credenciais` e `Embutidor`), `zylos-ferramentas::roteiro` + `navegador::Sessoes::{html_com_roteiro, entrar}` |
| 34.6 | (P1) Operações de leitura aprendidas para sites sem API, no `zylos-rastreador`, com classificador de injeção por pedaços sobrepostos | `zylos-rastreador/src/operacoes.rs` (diff de duas execuções → slots Param/Cookie/Nonce, escada HTTP → fetch na página → navegador, reparo só com replay bom, injeção por janelas sobrepostas) |
| 34.24 | (P1) Página como árvore de acessibilidade com refs (@e1), motor leve opcional e fase de exploração que gera o manual do app | `zylos-browser/src/snapshot.rs` (refs `@eN` duráveis) + `navegador.retrato` e `ref` em clicar/digitar |
| 33.6 | Pesquisador proativo (32.1, 32.7) | `zylos_evolucao::pesquisador`: anota na pauta até 2 perguntas que o bot não soube responder; com o zylos ocioso, pesquisa um item vencido com `web.buscar`; recuo exponencial até desistir |
| F39.44 | Portão da busca no CI (fixtures, MRR doc, linha de base, limiares) | `cargo test -p zylos-rag --test avaliacao` com `evals/rag/limiares.json` |
| 62.7 | Uma busca por vez para o mesmo pedido: pedidos iguais simultâneos (documento, página) | `crates/zylos-ferramentas/src/em_voo.rs` (`EmVoo`) ligado em `web.ler`, `documentos.importar` e `apps/zylos-gateway/src/modelos_api.rs`; 6 testes |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: 25.1a, 34.6, 34.24, 69.3, 69.4 e F39.103.

## Complemento de 2026-12-25: extrator por site e procedência do dado

Este complemento acrescenta só o que o documento ainda não diz: como a ferramenta
`web.extrair` escolhe o extrator de um site e como cada dado guarda a procedência.

### Como usar (passo a passo simples)
1. Peça ao bot para extrair um dado de uma página, por exemplo versão, downloads,
  preço ou URL. O bot usa a ferramenta `web.extrair`.
A ferramenta tenta primeiro a API oficial do site. Se a API oficial não existir
ou falhar, ela usa o extrator genérico.
3. Na busca, a ferramenta lê no máximo 2 páginas por site. Se o dado não aparecer
nessas páginas, o bot diz que não achou. Não tente de novo sem ajuda.
4. Confira a procedência que vem junto com o dado: de onde ele veio, se é local,
nuvem ou plano B, e se há aviso de prova fraca.
5. Se o caminho simples falhar, a ferramenta pode usar o render pago. O render
pago só roda nesse caso. Se o bot pedir aprovação, confira e aprove só se
estiver certo.

### Comandos, variáveis e falhas

| Ferramenta | Para que serve |
|---|---|
| `web.extrair` | Extrai dados de uma página com extrator por site. |
| `web.buscar` | Busca na web. |
| `web.ler` | Baixa uma página e devolve Markdown limpo. |

| Item | O que entrega |
|---|---|
| Extrator por site | API oficial primeiro; depois o extrator genérico. |
| Teto da busca | No máximo 2 páginas por site. |
| Campos entregues | Fonte, versão, downloads, preço, URL e JSON-LD. |
| Teto de tamanho | O resultado tem um teto de tamanho. |
| Procedência | Cada dado diz de onde veio: local, nuvem ou plano B. |
| Aviso de prova fraca | Avisa quando a prova do dado é fraca. |
| Render pago | Só roda se o caminho simples falhar. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O bot não achou o dado | O dado não estava nas 2 páginas lidas do site | Peça ao bot para ler a página certa com `web.ler` |
| O dado veio sem fonte | A extração não entregou a procedência | Peça ao bot para repetir a extração e conferir a fonte |
| O render pago rodou | O caminho simples falhou | Confira se o dado veio certo; não é erro |
| A prova veio marcada como fraca | O dado veio de fonte fraca | Confira a fonte antes de usar o dado |

O código não oferece um comando de terminal para `web.extrair`. Ela é usada pelo bot.

### Limites e riscos
- A busca lê no máximo 2 páginas por site. Um dado fora dessas páginas não aparece.
- O render pago só roda se o caminho simples falhar. Ele não roda sempre.
- O resultado tem um teto de tamanho. Um dado muito grande pode ser cortado.
- A procedência diz de onde o dado veio, mas não garante que o dado está certo.
 Confira a fonte antes de usar.
- Os itens 75.15 e 75.16 têm código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 75.15 | Catálogo de extratores por site: API oficial antes de HTML; extrator genérico depois; no máximo 2 páginas por site na busca. | `crates/zylos-ferramentas/src/web.rs` |
| 75.16 | Procedência de cada dado raspado e aviso de prova fraca; o render pago só roda se o caminho simples falhar. | `crates/zylos-ferramentas/src/web.rs` |

## Ver também

- [POP — Página não veio ou bloqueou (Procedimento Operacional Padrão)](../playbooks/pop-raspagem-bloqueada.md)
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](rb-zylos-memoria-semantica.md)
- [Runbook: risco de comandos, repositório hostil, segredos, recibos de saída, injeção (zylos)](rb-zylos-risco-e-vazamento.md)
