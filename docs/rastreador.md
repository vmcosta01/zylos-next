# Rastreador de sites (F7)

Crate `zylos-rastreador`, usado de três jeitos:

- **Serviço**: `POST /api/v1/crawl` no gateway, com progresso por SSE.
- **Ferramenta do agente**: `web.rastrear`, que grava as páginas em `rastreio/<host>/` no espaço de trabalho.
- **CLI**: `zylos-cli crawl <url> --profundidade 2 --saida pasta/`, que roda na própria máquina, sem gateway.

## O que faz

- **Modos**:
  - `bfs` (padrão).
  - `dfs`.
  - `melhor`: os links mais parecidos com a `consulta` vão na frente.
- **Filtros e limites**:
  - `profundidade` (até 20) e `max_paginas` (até 5000).
  - `mesmo_dominio` (padrão: sim).
  - `incluir`/`excluir` por glob de URL: `*` dentro de um segmento, `**` qualquer coisa.
  - `regex`.
  - Links para arquivos que não são página (imagens, zip, css, js) ficam de fora. PDF e DOCX são lidos (F69.2).
- **Regras do site**:
  - Respeita `robots.txt`, inclusive o `Crawl-delay`.
  - `sitemap: true` lê `sitemap.xml` e os listados no `robots.txt`, incluindo índices de sitemap.
  - `por_segundo` limita as requisições por domínio, e `paralelo` limita as buscas ao mesmo tempo.
- **Saídas por página**:
  - Markdown limpo do conteúdo principal, com os links numerados.
  - Links internos e externos.
  - Imagens com texto alternativo.
  - Tabelas.
  - Metadados: OpenGraph, Twitter, `description`, `canonical`, `lang`.
  - JSON-LD.
  - Com `consulta`, o Markdown **ajustado**: só os parágrafos sobre o assunto, por BM25.
- **Extração estruturada**:
  - `{"tipo": "seletores", "base": "div.produto", "campos": {"nome": {"seletor": ".nome"}, "link": {"seletor": "a", "atributo": "href"}}}` usa CSS e nenhum LLM.
  - XPath no mesmo esquema (F25.1a): um seletor que começa com `/`, `./` ou `(` é XPath, ou use `"xpath"` no campo. Com `"base": "//div[@class='produto']"`, os campos relativos (`./a/@href`) são lidos em cada item. Vale atributo (`/@href`), texto e valores (`count(//li)`). Não misture CSS e XPath no mesmo esquema.
  - **Seletor que o site quebrou** (F69.4): enquanto o seletor acha, o zylos guarda uma impressão do elemento (tag, classes, texto, vizinhos) por URL e campo. Se numa próxima leitura da mesma URL ele não achar mais nada, o elemento mais parecido é usado e a troca sai em `trocas` e no aviso da ferramenta. Sem um parecido o bastante, o campo fica vazio, como antes. As impressões ficam em `impressoes.db`, separadas por dono, e somem depois de 90 dias. `"adaptativo": false` desliga. Só CSS, e nunca em página lida com sessão.
  - `"esquema"` (JSON Schema) junto dos seletores: textos viram número, inteiro ou booleano quando o esquema pede (`"R$ 1.234,50"` vira `1234.5`), e o resultado é validado. Se não passar, a página fica com `erro_extracao` dizendo o caminho e o motivo.
  - `{"tipo": "llm", "esquema": {...JSON Schema...}, "bot": "extrator"}` usa o modelo de um bot. A resposta é validada contra o esquema e, se falhar, volta ao modelo com os erros, até 3 tentativas. Sem `bot`, vale `ZYLOS_RASTREIO_BOT`.
- **Sessão com login** (F25.1a), em `"sessao"`:
  - `{"perfil": "loja"}`: um perfil criado em `POST /api/v1/crawl/perfis`. Se o login foi pelo navegador, as páginas abrem no perfil do Chrome logado; os cookies dele também vão nas buscas sem navegador.
  - `{"cofre": "COOKIES_LOJA"}`: cookies guardados no cofre do tenant (lista JSON exportada do navegador ou `a=1; b=2`), lidos na hora de rodar e nunca gravados no estado.
  - `{"cookies": [{"nome": "s", "valor": "...", "dominio": ".loja.com"}]}`: na hora (ficam no estado; para segredo, use o cofre).
  - Cookie sem domínio só vai para o host da URL pedida, inclusive depois de redirecionamentos. Com sessão, o cache em disco não é usado.
- **Ações antes de ler** (F25.1a), em `"acoes"`, na ordem: `rolar` (rolagem infinita, para quando a página para de crescer), `clicar` (com `vezes` para "carregar mais"; da segunda vez em diante, ou com `opcional`, a falta do botão encerra o passo), `digitar` (os dois pelo `seletor` ou, sem ele, pelo `texto_visivel` do botão, link ou rótulo), `tecla`, `esperar` (seletor ou milissegundos) e `js`. Com ações, toda página abre no navegador, numa aba isolada.
- **Filtro de relevância** (F25.1a), `"filtro": {"consulta"?, "minimo": 0.25, "peso_embedding": 0.5}`: a nota de 0 a 1 junta as palavras da consulta presentes na página (título conta mais) com a similaridade por embeddings do F22 (o limiar do modelo vira 0). Página abaixo do mínimo sai com `relevante: false` e os links dela não são seguidos. Com embeddings por hashing, vale só a parte das palavras.
- **Rastreamento fundo com orçamento** (F25.1a): `"orcamento": {"segundos"?, "bytes"?, "irrelevantes_seguidas"?}` para no que vier primeiro, somando as retomadas; `"nota_minima_link"` deixa fora da fila os links sem palavras da consulta.
- **Páginas que precisam de JavaScript**: a heurística olha para pouco texto, raiz vazia de framework, `<noscript>` e muitos scripts com o corpo vazio. Essas páginas são abertas no navegador quando há um Chrome disponível, com o mesmo navegador do `web.ler` (F69.1, abaixo).
- **Cache condicional**: guarda ETag e Last-Modified de cada URL. Na próxima vez manda `If-None-Match` e `If-Modified-Since`; um 304 reaproveita a cópia salva e conta em `do_cache`.
- **Retomada**: o estado (fila e URLs vistas) e cada página vão para o disco antes da próxima. Se o gateway cair no meio, o rastreamento continua sozinho quando ele sobe, sem buscar de novo o que já leu. Na CLI, use `--retomar <id>`.
- **Segurança**: os mesmos bloqueios de SSRF do `web.ler` valem aqui (endereços internos e metadados de nuvem), verificados a cada redirecionamento.

## Copiar um site seu (F39.98 a F39.103)

Copia **uma página** de um site da própria pessoa para uma pasta, abre a cópia no próprio
computador e compara com o original.

- **Na conversa**: a ferramenta `web.clonar`. Depois que você aprova, o zylos pergunta de quem
  é o site, com os botões "O site é meu", "O site é meu; copie também logo e fontes", "Tenho
  permissão escrita do dono" e "Nenhuma das duas: não copie". O bot não tem como responder por
  você, e sem a sua resposta nada é copiado.
- **No terminal**: `zylos-cli clonar <url> --sou-dono` (ou `--tenho-permissao`). Sem a
  declaração, o comando pergunta. `--saida pasta/` escolhe a pasta, que tem de ser nova, vazia
  ou de um clone anterior; `--sem-comparar` e `--sem-previa` pulam essas partes; Ctrl+C fecha a
  prévia.

O que acontece:

1. A página, os estilos, as imagens e as fontes do próprio site vão para a pasta (até 200
   arquivos). Os programas da página e os quadros de outros sites saem, e os formulários deixam
   de enviar dados.
2. Logo, ícone e fontes de serviços externos viram marcadores. `--manter-marcas` (ou o
   segundo botão) os mantém, só para quem declara ser o dono.
3. A prévia abre em `http://127.0.0.1:<porta>/`, visível só neste computador, sem rodar script.
4. O navegador fotografa o original e a cópia numa tela de 1280 pixels e dá uma nota de 0 a 100.
   Antes da foto do original ele espera a página terminar de se montar: olha por pelo
   menos 8 segundos e no máximo 15, até passar 2,5 segundos sem mudança nem busca de dados. Se ela
   ainda mudava no fim, a resposta avisa que a cópia pode estar incompleta; se apareceu vazia, diz
   que não deu para comparar, em vez de dar nota. O que só aparece depois desse tempo, ou depois
   de um clique, fica de fora.
   Há até três ajustes: refazer com a página já desenhada, quando o site é montado por
   JavaScript; copiar os estilos diferentes; copiar também os tamanhos. O que não melhora a nota
   é desfeito, a não ser que traga conteúdo que faltava. Sem Chrome no computador, a
   cópia fica pronta e a resposta diz que não comparou.

**Clonar de novo é mais barato** (F39.103): a foto do original e os arquivos baixados ficam
guardados por 2 dias em `cache-clone/`, na pasta de dados (até 500 MB, separados por pessoa).
Uma nova cópia da mesma página só carrega o clone, e a resposta diz há quanto tempo o original
foi guardado. Se o site mudou, peça para atualizar (`atualizar: true` na ferramenta,
`--atualizar` no comando). Página fotografada enquanto ainda mudava não fica guardada.

Na pasta ficam `index.html`, `recursos/` (com `ajustes.css`), `marcas/`, `clone.json` (o que foi
copiado, trocado e o que faltou) e `igualdade.json` (notas, ajustes e diferenças que sobraram). Na
conversa, o livro de evidências também guarda o endereço, o que você declarou, a impressão digital
do arquivo baixado e a lista de marcas trocadas. Pelo comando, isso fica só no `clone.json`.

Limites: uma página por vez; compara só a largura de computador e os primeiros 8000 pixels de
altura; menus e outras partes que dependem de script ficam parados; vídeo continua apontando para
o site original.

## API

| Rota | O que faz |
|---|---|
| `POST /api/v1/crawl` | Corpo `{url, modo?, profundidade?, max_paginas?, consulta?, incluir?, excluir?, regex?, sitemap?, por_segundo?, paralelo?, extracao?}`. Responde `202 {crawl_id}`. |
| `GET /api/v1/crawl` | Lista os rastreamentos. |
| `GET /api/v1/crawl/:id?desde=1&limite=50` | Progresso e as páginas. |
| `GET /api/v1/crawl/:id/eventos` | SSE com `estado`, `inicio`, `sitemap`, `pagina`, `erro` e `fim`. |
| `POST /api/v1/crawl/:id/cancelar` | Cancela o rastreamento. |
| `POST /api/v1/crawl/perfis` | `{nome, url, acoes, verificar}` faz login num perfil do Chrome e confere que o seletor `verificar` apareceu; `texto` de `digitar` aceita `{{cofre:NOME}}`. `{nome, cookies}` só guarda cookies. Login que falha não deixa perfil. |
| `GET /api/v1/crawl/perfis` | Os perfis do tenant (nome, datas, se tem navegador, quantos cookies; nunca os valores). |
| `DELETE /api/v1/crawl/perfis/:nome` | Fecha o navegador do perfil e apaga a pasta. |

Perfis ficam no `zylos-browser-persistent` dentro da pasta de rastreamentos (`perfis.db` e `perfis/`), um por `(tenant, nome)`.

Exemplo de login com senha do cofre e rastreamento da área logada:

```json
POST /api/v1/crawl/perfis
{"nome": "loja", "url": "https://loja.exemplo/entrar", "verificar": "#minha-conta",
 "acoes": [{"tipo": "digitar", "seletor": "#email", "texto": "ana@exemplo.com"},
           {"tipo": "digitar", "seletor": "#senha", "texto": "{{cofre:SENHA_LOJA}}"},
           {"tipo": "clicar", "seletor": "button[type=submit]"}]}

POST /api/v1/crawl
{"url": "https://loja.exemplo/pedidos", "sessao": {"perfil": "loja"},
 "acoes": [{"tipo": "rolar", "vezes": 5}], "profundidade": 1}
```

Os rastreamentos ficam em `ZYLOS_RASTREIOS_DIR` (padrão `~/.zylos/rastreios`). No cockpit, a aba **Rastreamentos** começa um rastreamento, acompanha o progresso e mostra cada página.

## Página com JavaScript, PDF e DOCX (F69.1 e F69.2)

`web.ler` e o rastreador usam o mesmo caminho:

1. Baixa por HTTP.
2. PDF ou DOCX (pelo conteúdo, não pelo nome): extrai o texto. PDF longo vem em partes de 100 páginas; `pagina_inicial` continua de onde parou. PDF digitalizado, protegido ou estragado gera aviso ou erro, nunca um texto vazio calado. Limites: 25 MB por arquivo, 40 s por leitura e proteção contra arquivo que se expande demais.
3. Página que depende de JavaScript: abre no navegador do zylos, sem o perfil da pessoa, e espera até 10 s o texto parar de chegar.

A resposta diz o caminho em `caminho`: `http`, `navegador` ou `navegador furtivo`.

O navegador é um só por processo, com até 3 páginas ao mesmo tempo (`ZYLOS_NAVEGADOR_PARALELO`, de 1 a 16), e fecha depois de 2 minutos parado. Toda conexão dele passa por uma trava local que resolve o nome, recusa endereço interno e liga no IP conferido; isso vale para imagens, scripts e redirecionamentos.

## Modo furtivo (F69.3)

Desligado por padrão. Alguns sites públicos recusam qualquer leitor automático. Nos domínios que a pessoa ligar, o zylos se apresenta como um navegador comum.

```bash
zylos-cli furtivo ligar exemplo.com.br --motivo "consultar a tabela pública de preços"
zylos-cli furtivo listar
zylos-cli furtivo desligar exemplo.com.br
```

Na tela **Rastreamentos**, o bloco "Sites que bloqueiam robôs" faz o mesmo (`GET` e `POST /api/v1/crawl/furtivo`, `DELETE /api/v1/crawl/furtivo/:dominio`; só para quem administra a instalação).

- **Como age**: a busca HTTP manda os cabeçalhos de um Chrome. Se vier um desafio anti-robô, a página abre num navegador novo, sem dados da pessoa, que espera o desafio sair sozinho, até 3 vezes. Não clica em desafio, não resolve captcha e não usa serviço pago.
- **Prazo e motivo**: ligar exige um motivo e vale 90 dias; depois disso, para de valer até a pessoa rever.
- **Registro**: cada uso vai para `~/.zylos/furtivo-uso.jsonl`, com domínio, motivo e forma, sem o caminho da página.
- **Nunca**: em Meta e WhatsApp, em página lida com sessão ou cookies, nem para passar por cima de site pago. O `robots.txt` continua valendo.
- **Só a pessoa liga**: os bots não alteram `furtivo.json` nem chamam a rota.
- **Proxies** (opcional): `--proxy NOME` indica a variável de ambiente que guarda `http://usuario:senha@host:porta`. O zylos reveza entre eles e deixa de lado por um tempo o que falha. Se a variável não existe, a leitura dá erro em vez de sair pelo IP da casa. Na busca HTTP, é o proxy que resolve o nome do site; no navegador, ele recebe o IP já conferido.

**Decisão sobre imitar a assinatura de rede do Chrome (`wreq`)**: ficou o plano B, `reqwest` com cabeçalhos coerentes. O `wreq` atual exige Rust 1.98, acima da versão mínima do projeto (1.95), e traz o BoringSSL em C. Site que olha a assinatura TLS ainda recusa a busca HTTP; aí entra o navegador.

## Aprender a consultar um site sem API (F34.6)

O bot ensina a consulta uma vez, com dois exemplos, e depois a repete do jeito mais barato que funcionar.

1. `web.aprender` recebe o endereço (e, se preciso, o que digitar e clicar) com `{{parametro}}` no lugar do que muda, e dois exemplos com valores diferentes. Pede aprovação.
2. O zylos faz a consulta duas vezes no navegador, olha o que a página pediu à rede e descobre a chamada que traz os dados e onde entra cada parâmetro.
3. Antes de guardar, repete a chamada sozinho e compara com o que o navegador mostrou. Tenta sem navegador, depois de dentro da página; se nada repete direito, guarda só os passos no navegador.
4. `web.consultar` usa o que foi aprendido com outros valores. Sem `nome`, lista o que já sabe. `caminho` (por exemplo `/itens/0/preco`) traz só uma parte.

```json
{"nome": "loja_busca", "descricao": "preços na loja", "url": "https://loja.exemplo/busca?q={{termo}}",
 "exemplos": [{"termo": "caneta"}, {"termo": "caderno"}]}
```

- **Só leitura**: ação que paga, apaga ou mexe com senha é recusada, e um site que grava alguma coisa com o que foi digitado não é aprendido.
- **Sem login**: a consulta não usa o perfil da pessoa e os cookies não são guardados. O `robots.txt` do site vale.
- **Se o site mudar**: a consulta sai pelo navegador e o zylos tenta aprender de novo; a versão antiga só é trocada por outra que repetiu direito.
- **Texto do site é dado**: um trecho que tenta dar ordens ao bot vem com aviso.

Fica em `~/.zylos/sites-aprendidos`, separado por pessoa. Na tela **Rastreamentos**, o bloco "Sites que o zylos aprendeu a consultar" mostra a lista e o botão **Esquecer** (`GET /api/v1/crawl/aprendidos` e `DELETE /api/v1/crawl/aprendidos/:nome`). O bloco só aparece quando há algum.

Medição em 20 sites: `cargo run --release -p zylos-rastreador --example medir_aprender -- evals/rastreador/sites-aprender-20.json saida.json`.

## Manual de um site ou sistema web (F34.24)

`navegador.explorar` abre até 20 telas do mesmo site (8 por padrão) e devolve um manual: as partes, os campos e os botões de cada tela e para onde ela leva. Só abre links, e pula os que parecem sair, apagar, comprar ou baixar.

## Motor leve, opcional (F34.24)

Para ler página com JavaScript sem abrir o Chrome, o zylos pode usar o [Obscura](https://github.com/h4ckf0r0day/obscura) (Apache-2.0). Ele não vem junto: instale o programa e defina `ZYLOS_NAVEGADOR_LEVE` com o caminho dele, ou `1` se ele está no `PATH`.

- Só entra na leitura sem login e sem ações. Página vazia, desafio anti-robô ou erro: o Chrome abre, como antes.
- Provado com o Obscura 0.2.9 no Windows: 20 de 20 páginas públicas lidas, com pico de 221 MB de memória, contra 860 MB do Chrome.
- A rede dele passa pela mesma trava que barra endereço interno, e a porta de controle tem senha nova a cada vez.

Medição das 20 tarefas: `cargo run --release -p zylos-ferramentas --features navegador --example medir_navegador -- evals/rastreador/tarefas-navegador-20.txt saida.json`.

## Quando algo dá errado

| Sinal | O que fazer |
|---|---|
| "página de desafio anti-robô" | O site barra robôs. Se a página é pública e há motivo, ligue o modo furtivo para o domínio. |
| "a página respondeu HTTP 403" ou "falha ao baixar", com a dica do modo furtivo | O site pode recusar leitor automático sem mostrar desafio (Planalto e STF fazem isso). Se há motivo, ligue o modo furtivo para o domínio. |
| "o modo furtivo tentou 3 vezes" | O desafio não saiu sozinho. Abra a página no seu navegador; o zylos não resolve captcha. |
| "sem navegador nesta instalação" ou Chrome não encontrado | Instale o Chrome ou aponte `ZYLOS_CHROME` para o executável. |
| Aviso de PDF sem texto | É imagem digitalizada: baixe o arquivo e use a leitura com OCR do acervo. |
| "a variável X, do proxy deste domínio, não existe" | Crie a variável de ambiente ou ligue o domínio de novo sem `--proxy`. |
| "só leitura é aprendida" | O site grava algo com o que foi digitado. Use `navegador.*`, com a pessoa acompanhando. |
| "os dois exemplos deram a mesma resposta" | Dê dois exemplos que mudem o que a página mostra. |
| `web.consultar` diz "abrindo o navegador" toda vez | O site não aceita a chamada repetida fora da página. Funciona, só é mais lento. |
| Aviso de seletor trocado | O site mudou. Confira o valor e atualize o seletor. |

## Benchmark com páginas reais

`evals/rastreador/paginas-50.txt` tem 50 páginas reais (documentação, enciclopédia, notícias e
blogs, lojas e SPAs). `docs/benchmarks/scripts/real_50.py` usa o trafilatura como referência
do texto principal (um terceiro, que não é nenhum dos dois) e mede F1 por palavras, páginas
por minuto e pico de memória da árvore de processos (com o Chromium) do Zylos
(`bench_rastreador`) e do crawl4AI. Roda no PC pelo workflow "Benchmark do rastreador";
página que o trafilatura não lê sai da conta. O Zylos respeita o `robots.txt` e o crawl4AI,
por padrão, não: página bloqueada conta 0 para o Zylos.

## Ainda não

- A medida das 50 páginas reais roda no runner do PC (a nuvem do CI não acessa sites
  quaisquer); o resultado entra no `docs/TRACKRECORD.md`.
- Ações com segredo (`{{cofre:...}}`) só no login do perfil, não nas `acoes` do rastreamento.
