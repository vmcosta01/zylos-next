# zylos-ferramentas

Ferramentas que o agente do zylos pode usar: contrato, perfil de efeito, registro com curingas e validação de argumentos.

## O que tem dentro

- `a2a`: Cliente A2A como ferramenta (F27 27.18 e 27.19).
- `acordar`: F61.15: acordar um computador pela rede (Wake-on-LAN).
- `agentes_externos`: Agentes de código externos como ferramentas (F27B, 27.8 a 27.12 e 27.14).
- `ambiente`
- `antigos`: Formatos que o zylos não lê direto: os antigos do Office (F94.5
- `anuncios`: `meta.anuncios`, `meta.criar_campanha` e `meta.mudar_campanha` (93.20): os anúncios da Meta.
- `apresentacao`: `documentos.criar_apresentacao` (F94.4): um .pptx a partir de uma lista de slides, sem o PowerPoint, com a imagem de cada slide para quem pediu conferir.
- `argumentos`: F80.4: traduz apelidos de outros agentes para os nomes em português.
- `armazem`: Armazém de arquivos: camada virtual sobre o espaço de trabalho.
- `arquivos`: `arquivos.*`: o espaço de trabalho da execução.
- `arte`: `arte.criar` (F93.16): post, story, banner, cartão, folheto e cartaz no tamanho exato, com a marca da pessoa.
- `auditoria_externa`
- `busca_sentido`: Busca de código pelo sentido da pergunta (F92.1).
- `codigo`: Execução de código pelo agente (F17 do `docs/PLANO-100.md`).
- `computador`: Controle do computador pelo agente (F19.G)
- `copiar`: `arquivos.copiar`: copia arquivo ou pasta sem nunca sobrescrever escondido.
- `corte`: Cortes de texto que não quebram caractere UTF-8 (saídas de ferramenta grandes demais).
- `corte_por_bot`: O corte por modelo de linguagem (F74.9), respondido por um bot do zylos.
- `criacao`: F93.3: peças no Blender e jogos no Godot.
- `dados`: Perguntar aos dados (F47.8)
- `design`: `design.conferir` (F25.1n): os sinais de "página feita por IA" e as falhas de acessibilidade que o Hallmark (nutlope/hallmark, MIT) chama de piso, conferidos em Rust no HTML e no CSS do espaço de trabalho, sem navegador.
- `diagnosticos`: Junta diagnósticos repetidos de compiladores e linters.
- `diff`: Diff unificado de texto (F25.1l): o que `arquivos.escrever` e `arquivos.editar` mudaram, no formato do `git diff`, para o cockpit mostrar e a pessoa revisar antes de aprovar.
- `editor`: Ponte do editor (27.23 e 27.24): o que o gateway e o `zylos-cli acp` dizem um ao outro quando a conversa vem de um editor de código.
- `em_voo`: Uma busca por vez para o mesmo pedido (F62.7).
- `embutidas`: Ferramentas que não dependem de nada externo.
- `estudos`: `estudo.*` (90.4): estudar o código de um repositório público dizendo quanto foi lido.
- `explicar`: `codigo.explicar` (F92.4): páginas que explicam o projeto em português comum, uma por parte, e a visita guiada que as liga.
- `fundo`: Processos em segundo plano (F37.14).
- `furtivo`: Modo furtivo (F69.3), desligado por padrão: os domínios que a pessoa ligou (com motivo e prazo), os cabeçalhos coerentes de um navegador e o rodízio de proxies.
- `gh`
- `grafo`: Mapa de ligações do código (F38, itens 38.5 e 38.6), sobre o `zylos-grafo-codigo`.
- `gravacao`: `gravacao.roteiro`: transforma uma gravação de tela já feita no roteiro que alimenta a entrevista de tarefa (F65.17).
- `http`: `http.ler` e `http.requisitar` (F28.7): chamar qualquer API HTTP.
- `idempotencia`: Chave de idempotência da chamada em andamento (F32.4).
- `lsp`: Inteligência de código (37.18): cliente LSP próprio que conversa por stdio com servidores de linguagem (rust-analyzer, pyright, typescript-language-server, gopls).
- `mapa_codigo`: O código do projeto como memória (F39.63): quem chama quem, quem depende de quem e que teste cobre o quê ficam guardados fora do repositório, presos ao commit em que valiam.
- `orcamento_imagem`: Orçamento de imagem (F39.92): imagens em base64 devolvidas por ferramentas entram inteiras no contexto do modelo.
- `orquestradores`: Orquestradores de agentes de código como ferramentas: herdr e Orca, pela CLI deles.
- `pastas_protegidas`: F72.8: prova de que uma pasta protegida não mudou.
- `photoshop_indesign`: `documentos.abrir_design` (F94.6): o que há num arquivo do Photoshop ou do InDesign, sem o programa: camadas, textos e a imagem do conjunto.
- `plugins_instalados`: `skills.plugin`: usa os plugins que o assimilador instalou (33.10, 33.12, 154).
- `plugins_promovidos`: Plugins promovidos ao núcleo: embutidos no programa, sem instalação.
- `plugins_wasm`: Plugins portados do Qwen-MM-Plugins (Apache-2.0, F39.109) expostos como ferramentas do agente.
- `procedencia`: Procedência de um dado raspado: de onde ele veio.
- `retomada`: Linha de retomada de sessão de agente externo.
- `video`
- `conectores`: Conectores (85.11): o catálogo de serviços prontos para ligar e o tipo de cada ação deles.
- `documento_inteiro`: 68.15: documento grande demais para a conversa, tratado como variável (arXiv 2512.24601).
- `documento_web`: PDF e DOCX baixados da web viram texto (F69.2), em Rust puro.
- `documentos`: `documentos.importar` e `documentos.buscar`: o agente indexa arquivos do espaço de trabalho (texto, PDF, Office novo e antigo, Photoshop, InDesign) e busca neles por palavras e significado.
- `interface`: Interface gerada pelo agente (F11): componentes que a tela desenha no chat.
- `marca`: A marca da pessoa (F93.15): cores, letras, logotipo e jeito de escrever num lugar só, que arte, página e documento usam.
- `mcp`: Cliente MCP: as ferramentas de qualquer servidor MCP viram `mcp.<servidor>.<ferramenta>`.
- `mcp_alvo`: O que a pessoa lê antes de aprovar uma ação num serviço MCP (93.12): a conta no lugar do código dela e a hora no horário deste computador.
- `mcp_lacre`: Lacre das ferramentas MCP (96.1): a descrição e o esquema que a pessoa já usa ficam guardados em `<casa>/mcp-ferramentas.json`.
- `mcp_lancamento`: F76.7: um servidor MCP por stdio só é aceito se for exatamente o processo que o zylos lançou.
- `mcp_laudo`: Inspeção só de leitura de um servidor MCP: lista as ferramentas, confere o anúncio e faz uma única chamada a um nome que não existe.
- `mcp_oauth`: Login OAuth 2.1 nos servidores MCP remotos (F37.16), pela especificação de autorização do MCP 2025-06-18: o servidor responde 401 com `WWW-Authenticate`, os metadados do recurso protegido (RFC 9728) apontam o servidor de autorização (RFC 8414), o zylos se registra sozinho quando dá (RFC 7591) e faz o código de autorização com PKCE S256 e `resource` (RFC 8707), recebendo a volta num endereço local (`127.0.0.1`).
- `mcp_pacote`: O pacote de um servidor MCP aberto por `npx`, `uvx` e parecidos (32.9).
- `mcp_projeto`: Servidores MCP declarados dentro do repositório (`.zylos/mcp.toml`, F37.16).
- `mcp_skills`: Skills que um servidor MCP oferece (F47.6, extensão `io.modelcontextprotocol/skills`, SEP-2640) e arquivo grande passado por referência a uma ferramenta MCP.
- `memoria`: Memória de longo prazo do bot
- `normaliza`: Normalização de texto sem dependência de feature: a memória grava etiquetas com ela e a barreira de memória do `zylos-agente` compara com ela, então as duas precisam ser a mesma.
- `politica_mcp`
- `edu_render`: Medição dos checks do edu-agent (QwenLM/Qwen-MM-Plugins, Apache-2.0) que rodam no Chrome: porte para Rust do driver Node/puppeteer dos scripts check_scene_fit, check_render_overlap, check_smooth_curve_render e check_circuit_closed (arquivo modificado, F39.109 lote 9) e de check_curves_rendered, com a extração de quadros do vídeo pelo ffmpeg (lote 9c).
- `guardados`: O que a pessoa manda guardar com um nome (sites aprendidos, roteiros de site).
- `meta`: `meta.*` (93.19)
- `microsoft`: `microsoft.*` (93.5): e-mail, agenda, tarefas e OneDrive da pessoa, pelo Microsoft Graph.
- `midia`: `midia.*` (93.1): criar imagem, vídeo, voz e música com preço antes e teto de gasto por dia.
- `mobile`: Testes de app móvel (F11): o agente usa um Android (emulador ou aparelho no USB) pelo `adb`, e um fluxo em YAML roda os mesmos passos sem modelo nenhum.
- `navegador`: Navegador real como ferramentas
- `openapi`: Importar uma API pela especificação OpenAPI 3.x (F28.8).
- `osv`: Consulta ao OSV (banco público de vulnerabilidades e pacotes maliciosos), 32.9.
- `patch`: `arquivos.aplicar_patch` (F46.4): muda vários arquivos de uma vez, tudo ou nada.
- `pedido_web`: Um pedido HTTP de leitura (GET, ou POST de busca) sem navegador (F34.6), com as proteções do `web.ler`: endereço interno recusado, IP conferido, recibo antes de sair e limite de tamanho.
- `planilha`: Ferramentas da planilha própria (F47.11)
- `pontos`: Checkpoints de arquivos (F37.5): antes de uma ferramenta escrever ou editar um arquivo, guarda o estado anterior para poder voltar atrás.
- `post`: `marca.conferir_post` (93.22): a legenda e o roteiro conferidos antes de publicar, e os mesmos avisos no pedido de aprovação.
- `previa`: Prévia do app com conferência automática (F37.22).
- `programa`: Code mode (F30)
- `programa_api`: API tipada do code mode (F30.5): as ferramentas viram declarações TypeScript (para o JavaScript) ou stubs Python, geradas dos esquemas JSON, por namespace.
- `programador`: Modo programador
- `tarefa`: A tarefa que o laço está fazendo: o que o plano aprovou e o que o PR pede.
- `tarja`: `documentos.tarjar_pdf` (F94.3): apaga nomes e números de um PDF, sem deixar cópia escondida.
- `banco`: `banco.ler` (93.6): contas e extrato pela Pluggy, só leitura.
- `casa`: `casa.*` (93.8): a casa pelo Home Assistant da pessoa.
- `loja`: `loja.*` (93.4): publicar um jogo no itch.io e na Steam pelos programas oficiais das lojas.
- `newsletter`: `newsletter.*` (93.13): newsletter pelo Brevo.
- `recorte_leitura`: Leitura de arquivo inteiro sem faixa de linhas: recorte (CÓRTEX C4).
- `renderizar`: Abrir uma página no navegador quando o HTML puro não basta: usado pelo `web.ler` e pelo rastreador (`zylos-rastreador`), que não dependem um do outro.
- `repositorio`: Agente de código (F11): entender o repositório, editar vários arquivos de uma vez, trabalhar num ramo, enviar e abrir o pull request.
- `resultados`: Os resultados da pessoa no Google (93.11)
- `roteiro`: O que fazer numa página antes de ler o HTML (rolar, clicar, digitar, esperar, rodar um script) e com que sessão abri-la (perfil persistente ou cookies).
- `servico`: `servico.iniciar` (F80.5): sobe um servidor (uma API, um banco) que continua de pé entre os passos da execução.
- `skills`: Skills como ferramentas
- `skills_importar`: Importar skills de fora (F51.3) com prévia antes de instalar (F51.5) e licença (F51.7).
- `skills_lock`: `skills.lock` (F51.4): a impressão digital de cada skill instalada, gravada numa pasta-raiz de skills.
- `skills_varredura`: Varredura anti-SkillJect (F51.2): olha o texto do `SKILL.md` e os scripts da pasta de uma skill e dá um veredito (Liberado, Revisar ou Bloqueado).
- `spotify`: `spotify.*` (93.9): buscar, tocar e montar lista na conta da pessoa.
- `trailer`: Trailer `Execucao: <id>` nos commits que o agente faz (CÓRTEX C22)
- `trava_navegador`: Trava de rede do navegador (F69.1): um proxy local por onde passa toda conexão do Chromium (página, imagem, script, redirecionamento, websocket).
- `web`: `web.ler` e `web.buscar`.
- `word_pdf`: `documentos.word_para_pdf` (F94.2)
- `wordpress`: `wordpress.*` (93.14): site e blog no WordPress, pela API REST oficial.

## Testar

```sh
cargo test -p zylos-ferramentas
```

## Documentos

- [Runbook: Celular Android pareado com o zylos](../../runbooks/rb-zylos-celular.md)
- [Runbook: mapa de código, LSP, revisão de código, modo programador, code mode (zylos)](../../runbooks/rb-zylos-mapa-codigo.md)
- [Runbook: usar servidores MCP de terceiros (zylos)](../../runbooks/rb-zylos-mcp-cliente.md)
- [Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)](../../runbooks/rb-zylos-agentes-externos.md)
