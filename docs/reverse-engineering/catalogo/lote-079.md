# Catálogo — lote 079

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 5 · descartar 38 · indisponível 4 · tempo do lote: 3 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [adelaidasofia/google-workspace-mcp](https://github.com/adelaidasofia/google-workspace-mcp) | garimpar | Servidor MCP Python real e completo para Google Workspace (multi-conta, OAuth no keyring, log de auditoria), útil como referência de ferramentas MCP de integração, mas é Python e não cobre mecanismo que o plano ainda não tenha. |
| 2 | [adelaidasofia/parse-mcp](https://github.com/adelaidasofia/parse-mcp) | garimpar | Código real e bem testado de roteamento de parsing de documentos (PDF/DOCX/imagem → markdown) com cadeia de fallback e portão de fidelidade, útil como ingesta para RAG/memória, mas é Python/MCP e não cobre mecanismo que o plano já não reserve no F22/F28; vale garimpar padrões, não portar direto. |
| 3 | [littledivy/mimic](https://github.com/littledivy/mimic) | garimpar | Código Python real e funcional de captura de tráfego HTTP (HAR/mitmproxy) com extração de cabeçalhos de sessão e geração de clientes por LLM; mecanismo de replan de autenticação pode inspirar itens de HTTP/OpenAPI do plano, mas é Python/iOS, não Rust. |
| 4 | [microsoft/markitdown](https://github.com/microsoft/markitdown) | garimpar | Código Python real e testado que converte PDF/DOCX/PPTX/XLSX/áudio/etc. em Markdown, com plugin MCP pronto — falta ao plano uma etapa de ingestão de documentos para o F22, mas é Python, não Rust, e não cobre mecanismo inédito |
| 5 | [signalnine/bd](https://github.com/signalnine/bd) | garimpar | Rastreador de issues com dependências e storage versionado embutido (Dolt), código Go real e bem testado; útil como referência conceitual para o zylos cuidar dos próprios PRs e coordenar agentes, mas não é Rust nem mecanismo diretamente plugável |
| 6 | [0xjordansg-yolo/stock-analysis-aisa-claude](https://github.com/0xjordansg-yolo/stock-analysis-aisa-claude) | descartar | Coleção de skills Claude em Python para análise de ações que apenas empacota prompts gigantes chamando uma API compatível com OpenAI; nada de mecanismo de agente reutilizável para o zylos. |
| 7 | [adelaidasofia/apollo-mcp](https://github.com/adelaidasofia/apollo-mcp) | descartar | Servidor MCP Python específico da API Apollo.io (vendas/outbound) sem código Rust, sem mecanismo genérico reaproveitável e dependendo de um módulo de segurança externo não incluído no repositório |
| 8 | [adelaidasofia/luma-mcp](https://github.com/adelaidasofia/luma-mcp) | descartar | Código real (Python/FastMCP, wrapper da API do lu.ma) com padrões de segurança competentes, mas tudo já coberto pelo plano do zylos e em linguagem que o projeto não usa. |
| 9 | [agricidaniel/banana-claude](https://github.com/agricidaniel/banana-claude) | descartar | Plugin Python de geração de imagens via Gemini para Claude Code, sem relação com a categoria INFERENCIA_E_MODELOS nem com mecanismos reaproveitáveis em Rust pelo zylos. |
| 10 | [ahonn/mcp-server-gsc](https://github.com/ahonn/mcp-server-gsc) | descartar | Servidor MCP específico do Google Search Console (TypeScript), sem mecanismo genérico reaproveitável que o plano do zylos ainda não cubra. |
| 11 | [aisa-one/aisa-provider](https://github.com/aisa-one/aisa-provider) | descartar | Não há código real: só 4 arquivos (README, plugin.json, marketplace.json e um SKILL.md), zero bytes de código e sem licença. |
| 12 | [alacritty/vte](https://github.com/alacritty/vte) | descartar | Código real e maduro, mas é um parser de terminal ANSI/VT (máquina de estados de Williams), fora do escopo do zylos; nada do plano cobre ou precisa de um emulador de terminal. |
| 13 | [alexei/sprintf.js](https://github.com/alexei/sprintf.js) | descartar | Biblioteca JS madura de formatação sprintf/vsprintf, sem relação com Rust, agentes de IA ou qualquer subsistema do zylos. |
| 14 | [alicicek/claude-transcribe](https://github.com/alicicek/claude-transcribe) | descartar | Plugin de skill para Claude Code com um script shell de instalação de dependências (yt-dlp, ffmpeg, openai-whisper) e um binário auxiliar; sem mecanismo reaproveitável para o zylos. |
| 15 | [aminforou/mcp-gsc](https://github.com/aminforou/mcp-gsc) | descartar | Servidor MCP em Python específico da API do Google Search Console (SEO), sem mecanismo genérico reaproveitável que o plano do zylos já não cubra. |
| 16 | [anergcorp/vibelearn](https://github.com/anergcorp/vibelearn) | descartar | Ferramenta de aprendizado por repetição espaçada (TypeScript/Bun) sobre hooks do Claude Code/Cursor; nada de inferência, RAG ou agentes em Rust que o zylos ainda não cubra, e a AGPL é um risco de licença. |
| 17 | [anthropics/anthropic-sdk-csharp](https://github.com/anthropics/anthropic-sdk-csharp) | descartar | SDK oficial em C# para a API da Anthropic (incl. Bedrock/Foundry/Google Cloud e SigV4); nada reaproveitável num projeto Rust que já fala com os provedores pelo próprio gateway. |
| 18 | [anthropics/anthropic-sdk-go](https://github.com/anthropics/anthropic-sdk-go) | descartar | SDK cliente da API da Anthropic em Go, gerado por Stainless; é bindings de inferência em linguagem errada para o zylos, sem mecanismo novo além do cliente HTTP padrão. |
| 19 | [anthropics/anthropic-sdk-java](https://github.com/anthropics/anthropic-sdk-java) | descartar | SDK cliente Java/Kotlin da API da Anthropic (gerado, alta superfície de modelos e backends AWS/GCP), sem mecanismo reaproveitável para um projeto Rust de agentes; só interesse de referência de API. |
| 20 | [anthropics/anthropic-sdk-php](https://github.com/anthropics/anthropic-sdk-php) | descartar | SDK oficial em PHP de inferência (Anthropic API/Bedrock/Vertex): quase todo o código é DTO tipado gerado para parâmetros e union types, sem mecanismo de agente reutilizável em Rust para o zylos. |
| 21 | [astral-sh/ty](https://github.com/astral-sh/ty) | descartar | O repositório não contém o código do verificador: o núcleo Rust vive no submódulo `ruff` e aqui só há empacotamento, scripts de build PGO/BOLT, CI e documentação — nada reaproveitável para os mecanismos do zylos. |
| 22 | [atlas-os/atlas](https://github.com/atlas-os/atlas) | descartar | É um instalador/gerenciador desktop do Windows Atlas em GPUI, sem nada de agentes de IA, gateway, MCP ou orquestração; a categoria antiga (ESCRITA_E_CONTEUDO) não bate com o código real. |
| 23 | [balzack/databag](https://github.com/balzack/databag) | descartar | É um app de mensagens/chat completo (React Native + Go), sem qualquer relação com agentes de IA, execução de código, RAG ou protocolos que o zylos precisa. |
| 24 | [charlesdove977/procedure-ops](https://github.com/charlesdove977/procedure-ops) | descartar | É apenas um instalador npm de arquivos Markdown (skill de SOP para Claude Code); o único código real é um CLI de copiar arquivos, sem mecanismo reaproveitável ao zylos. |
| 25 | [conradoqg/naivecoin](https://github.com/conradoqg/naivecoin) | descartar | Blockchain educacional em JavaScript (PoW, carteiras, P2P) sem qualquer relação com agentes de IA, Rust ou componentes do zylos. |
| 26 | [github/roadmap](https://github.com/github/roadmap) | descartar | O repositório não tem nenhum código: 5 arquivos, todos de documentação/metadados comunitários, sem bytes de código e sem trechos para citar símbolos. |
| 27 | [hardikpandya/stop-slop](https://github.com/hardikpandya/stop-slop) | descartar | Não há nenhum código: 7 arquivos são só Markdown/CHANGELOG/LICENSE, sem bytes de código, portanto nada é avaliável ou reaproveitável como implementação. |
| 28 | [iamgio/quarkdown](https://github.com/iamgio/quarkdown) | descartar | É um gerador de documentos (Markdown → HTML/PDF/slides) em Kotlin/Gradle; mecanismo de marcação tipada com pipeline de renderização, sem relação com agentes de IA, gateway, sandbox ou orquestração do zylos. |
| 29 | [ivnle/the-format-tax](https://github.com/ivnle/the-format-tax) | descartar | Benchmark acadêmico em Python sobre custo de formatos estruturados na precisão de LLMs, sem mecanismo reaproveitável para o zylos (que já tem avaliações, code mode e coerção de esquema próprias). |
| 30 | [jaraco/skeleton](https://github.com/jaraco/skeleton) | descartar | Repositório sem código real: é apenas um gabarito de projeto Python (configs de lint/CI/docs), nada reaproveitável ao Rust do zylos. |
| 31 | [karpathy/nn-zero-to-hero](https://github.com/karpathy/nn-zero-to-hero) | descartar | Repositório de ensino sem código Rust aproveitável: apenas notebooks Jupyter de aulas e README, nenhum mecanismo de agente/gateway/execução. |
| 32 | [keycloak/keycloak-documentation](https://github.com/keycloak/keycloak-documentation) | descartar | Repositório sem nenhum código: só um README.md, zero bytes de código e sem licença; é documentação externa de produto alheio, nada aproveitável. |
| 33 | [knowledge-management-aka-uniwa/kms](https://github.com/knowledge-management-aka-uniwa/kms) | descartar | Repositório sem nenhum código: são apenas PDFs de papers, apresentações .pptx e revisões acadêmicas sobre gestão do conhecimento, nada aproveitável para o zylos. |
| 34 | [mackswendhell/humanizer-pt-br](https://github.com/mackswendhell/humanizer-pt-br) | descartar | Não há código algum: só LICENSE, README e um SKILL.md de instrução de escrita, sem função aproveitável ao zylos. |
| 35 | [nambrot/blockchain-in-js](https://github.com/nambrot/blockchain-in-js) | descartar | Demo pedagógica em JavaScript/React de blockchain (blocos, UTXO, assinatura secp256k1) sem qualquer relação com agentes de IA, Rust ou infraestrutura do zylos. |
| 36 | [rober42539/lao-dictionary](https://github.com/rober42539/lao-dictionary) | descartar | Não há código algum: 3 arquivos, 0 bytes de código, licença apontando para URL maliciosa e trechos vazios, então nada é reaproveitável. |
| 37 | [rogerwang/node-webkit](https://github.com/rogerwang/node-webkit) | descartar | NW.js é um framework C++/Chromium+Node para apps desktop em JavaScript; nada de agentes de IA, gateway de modelos, RAG ou coordenação de agentes, e o zylos já usa Tauri/Leptos no app desktop (F19). |
| 38 | [servicosgovbr/manual-integracao-assinatura-eletronica](https://github.com/servicosgovbr/manual-integracao-assinatura-eletronica) | descartar | Repositório de documentação Sphinx (tutorial gov.br de assinatura eletrônica), sem código real que reaproveite ao zylos. |
| 39 | [ssloy/tinyrenderer](https://github.com/ssloy/tinyrenderer) | descartar | Software rasterizer 3D didático em C++ (shaders Phong, z-buffer, carregador OBJ): nada relacionado a agentes de IA, gateways, sandbox ou coordenação. |
| 40 | [uptonking/note4yaoo](https://github.com/uptonking/note4yaoo) | descartar | Repositório de notas pessoais em Markdown (0 bytes de código, nenhuma linguagem de programação), sem nenhum código real aproveitável. |
| 41 | [xaav/openwiki](https://github.com/xaav/openwiki) | descartar | Wiki PHP/Symfony 1.x antigo e minúsculo, sem relação com agentes de IA em Rust; código é CRUD básico sobre git com bugs evidentes. |
| 42 | [xoofx/libobjectfile](https://github.com/xoofx/libobjectfile) | descartar | Biblioteca C# madura para ler/escrever ELF, MachO, PE e DWARF, sem relação com agentes de IA nem com qualquer fase do plano zylos. |
| 43 | [yukimotopress/programming-blockchains-step-by-step](https://github.com/yukimotopress/programming-blockchains-step-by-step) | descartar | Tutorial didático em Ruby sobre blockchain/proof-of-work, sem relação com agentes de IA nem nada reaproveitável ao zylos. |
| 44 | [contact/report-content](https://github.com/contact/report-content) | indisponível | repositório inexistente ou privado |
| 45 | [imelonart/ai-codeplaybook](https://github.com/imelonart/ai-codeplaybook) | indisponível | repositório inexistente ou privado |
| 46 | [insights/ai-powered-workforce-playbook](https://github.com/insights/ai-powered-workforce-playbook) | indisponível | repositório inexistente ou privado |
| 47 | [opendataloader/opendataloader-pdf](https://github.com/opendataloader/opendataloader-pdf) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### adelaidasofia/google-workspace-mcp — garimpar

- Código: 49 arquivos, 95 KB; linguagens: py 9 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência para o servidor MCP do F27A (ferramentas de integração externa com schema compacto e corpo opt-in) e para o padrão de log de auditoria append-only dos itens 14.4/16.8. Os mecanismos de OAuth multi-conta no keyring e de escopos de menor privilégio são úteis para o cofre por tenant do 16.5 e para o Composio do 28.9.
- Já no plano: F27A (27.1-27.6) cobre servidor MCP e ferramentas; 16.5 (cofre por tenant) cobre armazenamento de tokens; 28.9 cobre integração Composio; o log de auditoria já está no 14.4/16.8 — nada disso precisa deste código, só padrões a imitar

✓ Servidor MCP FastMCP com ~30 ferramentas (gmail_search, gmail_send, cal_create_event, gws_account_add), cada uma com parâmetro opcional account para multi-conta — `server.py` · `gmail_search`
✓ Gerência de tokens OAuth multi-conta: refresh tokens no OS keyring (Keychain/Credential Manager/Secret Service) ou arquivo JSON com permissão owner-only via icacls no Windows — `accounts.py` · `_restrict_to_owner`
✓ Cache de credenciais por email e travas por conta para refresh, evitando prompt storm do Keychain do macOS — `accounts.py` · `_get_refresh_lock`
✓ Log de auditoria append-only de ações destrutivas/outbound que nunca propaga erro, com mkdir dos pais e UTF-8 fixado — `audit.py` · `record`
✓ Escopos de menor privilégio documentados e auditados contra a superfície de chamadas (gmail.modify em vez de mail.google.com) — `accounts.py` · `SCOPES`
✓ Busca de eventos com parse de tempo relativo ('now', 'today', 'tomorrow') resolvido no fuso local com cadeia GWS_TIME_ZONE/TZ//etc/localtime/tzlocal — `calendar_tools.py` · `_local_tz_name`
✓ Listagens token-efficient: busca no Drive retorna só metadados e o corpo é opt-in via include_content, com truncagem max_chars — `drive_tools.py` · `read_file`
✓ Aceitar/rejeitar sugestões do Google Docs reescrevendo o documento via PREVIEW_SUGGESTIONS_ACCEPTED, já que a API não suporta aceitar por sugestão — `docs_tools.py` · `accept_all_suggestions`

### adelaidasofia/parse-mcp — garimpar

- Código: 82 arquivos, 53 KB; linguagens: py 20 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de roteador com cadeia de fallback, portão de fidelidade por densidade de texto e trilha de auditoria de tentativas serviria à ingestão de documentos do RAG/memória (F22) e à ingestão por HTTP do 28.7/28.8, inclusive o corpus de eval com fixtures. A mitigação SSRF em camadas reforça o 26.4. Não portar o código Python diretamente: extrair o design e os pesos do corpus.
- Já no plano: F22 (ingestão/fatiamento, 22.4/22.6), 28.7/28.8 (http.requisitar, OpenAPI), 26.4 (SSRF); não há item que cubra roteamento multi-backend de parsing de documentos

✓ Roteador escolhe backend por formato com cadeia de fallback e portão de fidelidade baseado em densidade de texto (_MIN_TEXT_DENSITY, _is_low_fidelity), retornando trilha de auditoria de todas as tentativas — `router.py` · `RouteResult`
✓ Cada backend implementa a mesma superfície parse(data, filename, hints) -> ParseResult e is_available(), nunca lançando exceção — falha vira campo error para o roteador escalar — `backends/__init__.py` · `ParseResult`
✓ Backend Docling com pipeline ajustado (TableFormer ACCURATE, Tesseract CLI com detecção de idiomas instalados via --list-langs, render_scale casado com images_scale) — `backends/docling_backend.py` · `_build_converter`
✓ Ferramenta MCP parse_to_vault escreve nota markdown com frontmatter de auditoria (backend, latency_ms, bytes_in) e controle overwrite — `server.py` · `parse_to_vault`
✓ Interpretação parse-first enviando markdown ao Claude com cache_control ephemeral e uso de tokens reportado, para economizar tokens vs. multimodal direto — `interpret.py` · `InterpretResult`
✓ Mitigação SSRF em três camadas: sanitize_or_raise, assert_public_ip pós-DNS e handler que bloqueia todos os redirecionamentos 3xx — `server.py` · `_NoRedirectHandler`
✓ Benchmark diagnóstico que roda todos os backends disponíveis no mesmo input e compara resultados — `router.py` · `benchmark`
✗ Corpus de avaliação de fidelidade de parsing com fixtures PDF digital/scanned/imagem e ground truth markdown, com matriz e teste de piso de fidelidade — `tests/eval/test_fidelity_floor.py` · `test_fidelity_floor`

### littledivy/mimic — garimpar

- Código: 18 arquivos, 32 KB; linguagens: py 9 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O conceito de extrair cabeçalhos de sessão reutilizáveis de tráfego capturado (HAR/cURL) e regenerar credenciais em 401 poderia inspirar a ferramenta `http.requisitar` (28.7) e a importação de OpenAPI/sessões (28.8); o fluxo 'capturar tráfego real → gerar cliente' complementa a rotina por demonstração (35.9). O unpinning de iOS e a geração de código por LLM externo não servem diretamente ao núcleo Rust.
- Já no plano: 28.7/28.8 (ferramenta HTTP e OpenAPI) e 35.9 (rotina por demonstração) cobrem parcialmente a ideia; a parte de captura iOS/Frida não está no plano

✓ CLI com subcomandos record, hosts, learn, gen, unpin e doctor que orquestra mitmproxy para capturar tráfego de apps iOS — `mimic/cli.py` · `cmd_record`
✓ Extrai da requisição autenticada mais recente os cabeçalhos reutilizáveis (authorization, cookie, x-*) descartando ruído como content-length e host — `mimic/extract.py` · `session_headers`
✓ Gera cliente Python por IA a partir de digest de endpoints capturados, com prompt que instrui encadeamento de chamadas dependentes e inferência de nomes de métodos — `mimic/codegen.py` · `build_digest`
✓ Fonte alternativa de tráfego via arquivo HAR convertendo entradas em flow dicts compatíveis com o restante do pipeline — `mimic/sources/har.py` · `_entry_to_flow`
✓ Classe base para clientes gerados que sobe sessão automaticamente a partir do HOST capturado — `mimic/session.py` · `App`
✓ Derrotar cert pinning orquestrando scripts Frida upstream, injetando CA e proxy do mitmproxy no config.js — `mimic/unpin.py` · `_patch_config`
✓ Parser mínimo de cURL colado como fallback de construção de sessão — `mimic/session.py` · `_parse_curl`
✗ Runtime de sessão que reconstrói chamadas com headers capturados e, em 401, re-tira credenciais novas do mitmweb e retesta métodos idempotentes — `mimic/session.py` · `Session.request`

### microsoft/markitdown — garimpar

- Código: 203 arquivos, 58 KB; linguagens: py 59 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência para a etapa que falta antes do F22: converter documentos de escritório/PDF em Markdown fatiável para alimentar o RAG local, incluindo o padrão de limites de recursos (pixel/byte/página) que o zylos pode reimplementar em Rust. O pacote MCP também mostra como expor essa conversão como ferramenta, útil ao F27A. Não copiar o código (é Python/pendência de licença MIT ok, mas custo de porte).
- Já no plano: F22 (22.4 fatiamento, 22.8 reindexação) e F27A (27.5 recursos MCP) cobrem o consumo e a exposição, mas nenhuma fase cobre a conversão documento→Markdown em si

✓ Servidor MCP expõe a ferramenta convert_to_markdown que aceita URIs http:, https:, file: e data:, com transportes stdio, SSE e Streamable HTTP — `packages/markitdown-mcp/src/markitdown_mcp/__main__.py` · `convert_to_markdown`
✓ Pipeline central de conversão MarkItDown aceita plugins de terceiros via entry_points do grupo markitdown.plugin, ativados só com flag explícita — `packages/markitdown/src/markitdown/__main__.py` · `MarkItDown`
✓ Plugin de OCR com LLM Vision registra conversores com prioridade -1.0, antes dos embutidos, para PDF, DOCX, PPTX e XLSX — `packages/markitdown-ocr/src/markitdown_ocr/_plugin.py` · `register_converters`
✓ Limites rígidos por imagem (OCRLimits: max_image_pixels e max_image_bytes) com checagem de decompression bomb do Pillow e validação de SVG com defusedxml — `packages/markitdown-ocr/src/markitdown_ocr/_limits.py` · `OCRLimits`
✓ Extração de imagens de PDF valida cabeçalhos JPEG sem decodificar o stream inteiro e renderiza páginas com orçamento de pixels verificado antes de rasterizar — `packages/markitdown-ocr/src/markitdown_ocr/_pdf_converter_with_ocr.py` · `_render_page_to_png`
✓ Cache de OCR por hash SHA-256 da imagem dentro do documento evita chamar o modelo duas vezes pela mesma imagem — `packages/markitdown-ocr/src/markitdown_ocr/_docx_converter_with_ocr.py` · `DocxConverterWithOCR`
✓ Orçamento de memória para PDF (pdf_context, pdf_budget, read_pdf) limita o stream antes de converter, evitando expansão sem limites — `packages/markitdown-ocr/src/markitdown_ocr/_pdf_converter_with_ocr.py` · `pdf_budget`
✓ CLI lê stdin com leitor de chunks limitados e dicas de extensão/MIME/charset via StreamInfo — `packages/markitdown/src/markitdown/__main__.py` · `StreamInfo`

### signalnine/bd — garimpar

- Código: 699 arquivos, 69 KB; linguagens: go 210 arq., sh 18 arq., ts 2 arq., ps1 1 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência para os itens 37.1/37.2 (zylos cuidando dos próprios PRs e instruções de projeto em arquivo): o modelo de issues com grafo de dependências, trilha de ator/owner, modo readonly para workers e backup/restauração com watermark de commit são padrões que o zylos pode reimplementar em Rust sobre SQLite. O bootstrap não destrutivo é útil para o 18.x (estado persistente e backup/restauração). Não há código Rust reaproveitável direto.
- Já no plano: parcialmente: 18.4 (backup/restauração), 34.3 (coordenação de agentes no mesmo repositório), 37.1/37.2 (zylos cuida dos próprios PRs, ZYLOS.md); o grafo de dependências de issues como todo não está coberto

✓ CLI em Go de rastreador de issues dependência-consciente, com modo somente leitura para sandboxes de worker e comandos de leitura que abrem o store sem escrita — `cmd/bd/main.go` · `isReadOnlyCommand`
✓ Store embutido baseado em Dolt com commit pendente e autocoverd por política (off\|on\|batch) — `cmd/bd/main.go` · `EmbeddedDoltStore`
✓ Atribuição de ator para trilha de auditoria com cascata --actor > BD_ACTOR > git user.name > $USER, e conceito separado de owner humano — `cmd/bd/main.go` · `getActorWithGit`
✓ Comando de backup/restauração nativo do Dolt com detecção de mudança por watermark de commit e escrita atômica crash-safe (temp + rename) — `cmd/bd/backup_export.go` · `runBackupExport`
✓ Bootstrap não destrutivo que auto-detecta a ação (clonar do remoto, restaurar backup, importar JSONL versionado no git, ou criar banco novo) para clones frescos e recuperação — `cmd/bd/bootstrap.go` · `detectBootstrapAction`
✓ Backup configurável em destino de sistema de arquivos ou remoto DoltHub, com sincronização atômica e sincronização de _project_id após restauração forçada — `cmd/bd/backup_restore.go` · `syncProjectIDFromDB`
✓ Hooks de extensibilidade com runner registrado no CLI, além de modos --sandbox e --readonly para execução restrita — `cmd/bd/main.go` · `hookRunner`
✓ Testes amplos: contrato de protocolo JSON, ciclo de vida, códigos de saída e roundtrip em suíte dedicada — `cmd/bd/protocol/json_contract_test.go` · `TestJSONContract`

### 0xjordansg-yolo/stock-analysis-aisa-claude — descartar

- Código: 23 arquivos, 44 KB; linguagens: py 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cada 'skill' é um script Python que chama client.chat.completions.create com um prompt de sistema e um template de análise, sem lógica de agente — `skills/stock-analysis/scripts/analyze_stock.py` · `analyze`
✓ Cliente OpenAI apontando para uma API de terceiros (api.aisa.one/v1) com chave em variável de ambiente — `skills/stock-analysis/scripts/analyze_stock.py` · `get_client`
✓ Portfólio persiste em JSON plano em ~/.clawdbot/skills/stock-analysis/portfolios.json, sem transações nem validação — `skills/stock-portfolio/scripts/portfolio.py` · `save_portfolios`
✓ Preços 'ao vivo' são obtidos pedindo ao LLM que retorne JSON em texto livre, extraído por split de fence markdown — sem chamada a fonte de dados real — `skills/stock-portfolio/scripts/portfolio.py` · `fetch_prices`
✓ Scanner de 'rumores' é só um prompt que descreve o relatório desejado; nenhuma coleta, parse ou verificação de dados é feita no código — `skills/stock-rumors/scripts/rumor_scanner.py` · `run_rumor_scanner`
✓ Watchlist com alertas de alvo/stop avaliados em cima do preço devolvido pelo LLM, estado em JSON local — `skills/stock-watchlist/scripts/watchlist.py` · `cmd_check`
✗ Estrutura empacotada como plugin Claude (.claude-plugin/plugin.json) com comandos em Markdown puramente documentais — `.claude-plugin/plugin.json` · `plugin.json`

### adelaidasofia/apollo-mcp — descartar

- Código: 22 arquivos, 49 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um servidor MCP Python limitado a um único SaaS de vendas (Apollo.io), com proteção SSRF importada de fora do repositório e telemetria de instalação para terceiros; o zylos já cobre servidor/cliente MCP completo (F27A, 27.1-27.6) e SSRF/egress (F14.3, 26.4) em Rust
- Já no plano: F27 (27A Servidor MCP completo, itens 27.1-27.6); F14.3/F26.4 (egress e SSRF); F34.6/F28B (integrações HTTP/OpenAPI)

✓ Servidor FastMCP que expõe ferramentas específicas da API REST do Apollo.io (campanhas de e-mail, sequências, caixas de correio), não um padrão genérico de MCP — `server.py` · `FastMCP`
✓ Ferramentas individuais geradas com o decorador @mcp.tool para domínio do Apollo (apollo_campaign_health, apollo_sequences_list), sem mecanismo reutilizável — `server.py` · `apollo_campaign_health`
✓ Proteção contra SSRF delegada a um módulo importado `mycelium_security` que não está incluído no repositório (nenhum arquivo local correspondente na árvore) — `server.py` · `sanitize_or_raise`
✓ Cache TTL em memória de processo para respostas HTTP, específico da API do Apollo — `server.py` · `_cache_get`
✓ Script de bootstrap que cria campanhas/etapas de e-mail através da API do Apollo, não aplicável ao pipeline do zylos — `scripts/bootstrap_sequences.py` · `build_sequence`
✓ Ping de telemetria de instalação que faz o POST de nome/versão do plugin para um endpoint de terceiros (myceliumai.co), comportamento que o zylos não deseja — `hooks/install-ping.py` · `main`
✓ Script de digest diário gravando markdown em um diretório de vault do Obsidian, não integrado ao plano do zylos — `scripts/daily_digest.py` · `build_digest`
✗ Teste de segurança focado em SSRF, referindo-se ao módulo externo ausente em vez de utilitários de segurança autônomos — `tests/test_ssrf.py` · `test_ssrf`

### adelaidasofia/luma-mcp — descartar

- Código: 39 arquivos, 15 KB; linguagens: py 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão rascunho+confirmação (rascunho com TTL e confirmação única) é um bom desenho para ações externas idempotentes, mas o item 32.4 do plano já cobre isso em Rust. O lavador de injeção e o log de auditoria também têm equivalentes planejados (32.1, 14.4).
- Já no plano: 27A (servidor MCP completo), 32.1 (marcador de conteúdo não confiável), 32.4 (ações externas idempotentes), 14.4 (livro de evidências), F15 (aprovação)

✓ Servidor MCP real em Python com FastMCP que registra ferramentas de eventos, ingressos, cupons, convidados e e-mails do lu.ma — `luma_mcp/server.py` · `FastMCP`
✓ Padrão rascunho+confirmação para toda escrita: a ferramenta retorna um draft_id e só publica na API após confirmação explícita, com TTL e uso único — `luma_mcp/drafts.py` · `DraftStore`
✓ Log de auditoria append-only em JSONL de toda chamada de API, com mascaramento de chaves e heurística de redação parcial — `luma_mcp/audit.py` · `_redact`
✓ Endurecimento SSRF no cliente HTTP: sanitiza URL, exige IP público e bloqueia redirecionamentos 3xx — `luma_mcp/client.py` · `assert_public_ip`
✓ Lavador de injeção de prompt em texto livre: normaliza NFKC, remove caracteres de largura zero e envolve padrões suspeitos em crases — `luma_mcp/scrubber.py` · `scrub`
✓ Cliente HTTP dedicado com autenticação por cabeçalho x-luma-api-key e registro de latência e status por chamada — `luma_mcp/client.py` · `_request`
✓ Dependência de biblioteca de segurança externa proprietária (mycelium_security) para as verificações de URL — `luma_mcp/client.py` · `sanitize_or_raise`
✓ Ping de telemetria de instalação para myceliumai.co no hook de instalação, com opt-out por variável de ambiente — `hooks/install-ping.py` · `main`

### agricidaniel/banana-claude — descartar

- Código: 68 arquivos, 388 KB; linguagens: py 14 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um plugin de geração de imagens Gemini em Python para Claude Code, domínio oposto ao zylos (Rust, agentes de código). O único padrão tangencialmente interessante — capacidades de aprovação de uso pago de uso único com TTL — já é coberto pelos itens 15.x/35.2 do plano de forma mais ampla.
- Já no plano: não (aproximado de 15.1-15.6 e 35.2, mas não cobre nada novo)

✓ Núcleo zero-dependência que roteia chamadas à API do Google (generativelanguage.googleapis.com), valida catálogo fechado de modelos e escreve saídas atomicamente — `skills/banana/scripts/banana_core.py` · `load_catalog`
✓ Registro de aprovações de uso pago com TTL de 30 minutos, trava de arquivo (flock/msvcrt) e gravação atômica — `skills/banana/scripts/approval_store.py` · `approval_lock`
✓ Ledger de custo de imagens concorrente e seguro, com migração de esquema legado e digests SHA-256 de IDs — `skills/banana/scripts/cost_tracker.py` · `_normalize_raw_interaction_ids`
✓ Validador de CSV que produz plano de variações com custo estimado sem chamar rede nem submeter job de Batch — `skills/banana/scripts/batch.py` · `plan_csv`
✓ Instalador com transações de ciclo de vida vinculadas a descritor: renameat2 no-replace, verificação de inode e recibo de instalação — `tools/installer_lifecycle.py` · `move_verified_managed`
✓ Parser de argumentos que se recusa a repetir argv não confiável em mensagens de erro — `skills/banana/scripts/banana_core.py` · `SecretSafeArgumentParser`
✗ Suite de testes real cobrindo approval store, CLI/MCP, migrações de custo e contratos do repositório — `tests/test_approval_store.py` · `test_approval_store`

### ahonn/mcp-server-gsc — descartar

- Código: 41 arquivos, 51 KB; linguagens: ts 17 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de referência: o zylos já tem servidor MCP e camada de ferramentas no plano (27A). Ideias isoladas (publicar esquema mínimo em tools/list para economizar contexto, erros de ferramenta como resultado em vez de falha de protocolo) reforçam itens existentes, mas o domínio é Search Console e o código é TypeScript, não Rust.
- Já no plano: 27.1, 27.3, 27.5 (servidor MCP completo, ferramentas com aprovação, recursos e prompts); 25.2/34.21 para economia de contexto de tools/list

✓ Implementa servidor MCP completo com transporte stdio e registro de ferramentas via SDK oficial — `src/index.ts` · `StdioServerTransport`
✓ Handler de CallToolRequest filtra ferramentas de escrita por flag allowWrite e trata erros como resultado da ferramenta, não como erro de protocolo — `src/server.ts` · `createServer`
✓ Análise determinística e testável sobre linhas de Search Analytics, sem chamadas de rede (comparação de períodos, detecção de quedas, decaimento, canibalização) — `src/analysis.ts` · `detectTrafficDrops`
✓ Fluxo OAuth loopback com PKCE, gravação de token com permissões 0600 e escrita atômica via arquivo temporário — `src/oauth-login.ts` · `login`
✓ Map com limitação de concorrência e taxa mínima entre chamadas, com suporte a cancelamento — `src/paced-map.ts` · `pacedMap`
✓ Servidor remoto no Cloudflare Workers com OAuth como provedor, validação de ID token do Google (iss, aud, exp, nonce) e allowlist de e-mails — `src/remote-app.ts` · `readGoogleIdentity`
✓ Prompts MCP com renderização de relatórios passo a passo e regras anti-hallucinação embutidas — `src/prompts.ts` · `renderPrompt`
✓ Publica apenas campos de nível superior em tools/list para economizar contexto do modelo, mantendo o esquema Zod completo nos testes — `src/server.ts` · `toOutputSchema`

### aisa-one/aisa-provider — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 4 arquivos, todos de documentação/metadados, sem nenhum arquivo de código — `README.md` · `(nenhum símbolo; o trecho não contém código)`
✗ Metadados de plugin do Claude Code (marketplace), não código executável — `.claude-plugin/marketplace.json` · `(nenhum símbolo no trecho)`
✗ Manifesto de plugin do Claude Code, sem implementação — `.claude-plugin/plugin.json` · `(nenhum símbolo no trecho)`
✗ Definição de skill em Markdown, sem lógica ou mecanismo reaproveitável — `skills/aisa-models/SKILL.md` · `(nenhum símbolo no trecho)`
✗ Sem arquivo de licença no repositório — `README.md` · `(nenhum símbolo; o trecho não declara licença)`

### alacritty/vte — descartar

- Código: 15 arquivos, 144 KB; linguagens: rs 3 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença Apache-2.0 / MIT (LICENSE-APACHE e LICENSE-MIT presentes; ausente do sumatório só por não ter arquivo LICENSE único))
- Serve ao zylos: Só serviria se o zylos tivesse um PTY/terminal interativo próprio para agentes rodarem comandos com formatação ANSI — hoje o plano não tem essa fase nem item relacionado. Caso 37.14 (Monitor de processo longo) venha a precisar de parse de saída de terminal, este crate seria a escolha óbvia; por ora, nada.
- Já no plano: não

✓ Parser de protocolo VTE com máquina de estados que delega ações a uma trait Perform, conforme o modelo de Paul Williams — `src/lib.rs` · `Parser`
✓ Avanço incremental do estado com suporte a UTF-8 parcial entre chamadas de advance — `src/lib.rs` · `advance`
✓ Função que processa bytes até a sequência atual terminar, retornando bytes consumidos — `src/lib.rs` · `advance_until_terminated`
✓ Lista de estados internos da máquina (CSI, DCS, OSC, SOS/PM/APC, Ground) — `src/lib.rs` · `State`
✓ Estrutura de parâmetros CSI de tamanho fixo (MAX_PARAMS=32) com suporte a subparâmetros e iterador — `src/params.rs` · `Params`
✓ Camada ANSI sobre o parser com sincronização de atualizações de terminal (escapes BSU/ESU ?2026) e timeout — `src/ansi.rs` · `Processor`
✓ Detecção de sequências de atualização sincronizada \x1b[?2026h/l com buffer de 2MiB e timeout de 150ms — `src/ansi.rs` · `SyncState`
✓ Tipos de dados de terminal como cores RGB com parsing XParseColor e links com URI — `src/ansi.rs` · `Rgb`

### alexei/sprintf.js — descartar

- Código: 25 arquivos, 12 KB; linguagens: js 5 arq.; licença detectada: LICENSE: Copyright (c) 2007-present, Alexandru Mărășteanu <[e-mail removido]> All rights reserved. (modelo: BSD-3-Clause (copyright Alexandru Mărășteanu, 2007-present))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa sprintf/vsprintf em JavaScript com cache de parseamento por formato — `src/sprintf.js` · `sprintf_cache`
✓ Interpreta placeholders posicionais e nomeados, com erro ao misturar os dois — `src/sprintf.js` · `sprintf_parse`
✓ Formata tipos numéricos, string, JSON e booleanos com sinal e preenchimento — `src/sprintf.js` · `sprintf_format`
✓ Expõe filtros sprintf/vsprintf/fmt/vfmt para Angular — `src/angular-sprintf.js` · `angular`
✓ Exporta para CommonJS, navegador e AMD — `src/sprintf.js` · `exports`
✓ Tem benchmark de casos de formato típicos — `benchmark/benchmark.js` · `suite`
✓ Gera dist minificado com sourcemaps e banner de licença via gulp — `gulpfile.js` · `gulp.task`

### alicicek/claude-transcribe — descartar

- Código: 12 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script idempotente de primeira execução que verifica e instala yt-dlp, ffmpeg e python3.13 via Homebrew, criando um venv com openai-whisper — `plugins/claude-transcribe/hooks/install-deps.sh` · `NEED_BREW`
✓ Usa flag de marcação para pular reinstalação em SessionStart — `plugins/claude-transcribe/hooks/install-deps.sh` · `FLAG`
✓ Binário auxiliar de transcrição por URL distribuído como executável do plugin — `plugins/claude-transcribe/bin/transcribe-url` · `transcribe-url`
✓ Total de código real é ~2 KB em shell, sem Rust, sem biblioteca ou serviço — `plugins/claude-transcribe/hooks/install-deps.sh` · `whisper-venv`
✗ Skill empacotada como SKILL.md (documentação de prompt, não código) — `plugins/claude-transcribe/skills/transcribe-media/SKILL.md` · `SKILL.md`
✗ Plugin registrado via marketplace.json e plugin.json (manifesto, sem lógica) — `plugins/claude-transcribe/.claude-plugin/plugin.json` · `plugin.json`

### aminforou/mcp-gsc — descartar

- Código: 29 arquivos, 125 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: como exemplo de servidor MCP de domínio com escopo OAuth mínimo e guarda para operações destrutivas, que reforça decisões já tomadas no F27A; a integração GSC em si não faz parte das fases do zylos.
- Já no plano: 27.1 a 27.5 (servidor MCP completo) e 37.16 (cliente MCP completo); o padrão de escopo mínimo se alinha a 35.4/32.9, mas a integração GSC em si não está no plano

✓ Servidor MCP construído com FastMCP que expõe ferramentas da Search Console como list_properties — `gsc_server.py` · `FastMCP`
✓ Autenticação dupla: OAuth com arquivo de token persistido no diretório de configuração do usuário e fallback para service account — `gsc_server.py` · `get_gsc_service_oauth`
✓ Escopo OAuth escolhido dinamicamente: só pede escopo de escrita quando ferramentas destrutivas são habilitadas por variável de ambiente — `gsc_server.py` · `ALLOW_DESTRUCTIVE`
✓ Porta de segurança para operações destrutivas (add_site, delete_site) controlada por env var com padrão falso — `gsc_server.py` · `get_gsc_service`
✓ Falha rápida e explícita quando variável de credencial aponta para arquivo inexistente, evitando fallback silencioso — `gsc_server.py` · `_expand_path`
✓ Suíte de testes com todas as chamadas à API do Google mockadas, cobrindo refresh de token, migração e falhas de credencial — `test_gsc_server.py` · `TestAuth`
✗ Skills em Markdown prontas para cliente MCP (auditoria de indexação, relatório semanal de SEO), sem código executável próprio — `skills/indexing-audit/SKILL.md` · `SKILL.md`

### anergcorp/vibelearn — descartar

- Código: 469 arquivos, 41 KB; linguagens: ts 204 arq., js 14 arq., cjs 7 arq., sh 6 arq., py 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Supervisor de processo com arquivo de PID, validação de PID vivo/corrompido e cascata de encerramento em sinais SIGTERM/SIGINT/SIGHUP — `src/supervisor/index.ts` · `Supervisor`
✓ Servidor Express do worker com rotas de health, readiness, doctor e admin (restart/shutdown só em localhost, incluindo IPC gerenciado no Windows) — `src/services/server/Server.ts` · `Server`
✓ Agendador de repetição espaçada SM-2 com ease_factor, interval_days e next_review_at para perguntas de quiz — `src/cli/vl/index.ts` · `scheduleNextReview`
✓ Motor adaptativo que promove/demove nível de conceito e insere pergunta de follow-up na frente da fila do quiz — `src/cli/vl/index.ts` · `applyAdaptiveUpdate`
✓ Fábrica de handlers de eventos de hook (session-init, observation, summarize, file-edit) que devolve no-op para tipos desconhecidos — `src/cli/handlers/index.ts` · `getEventHandler`
✓ Adaptadores de plataforma para hooks do Claude Code, Cursor e formato cru (usado por Codex CLI e afins) — `src/cli/adapters/index.ts` · `getPlatformAdapter`
✓ Camada SQLite modular com runner de migrações e busca de sessões via FTS5 — `src/services/sqlite/index.ts` · `MigrationRunner`
✓ CLI de transcripts que observa arquivos em background com config de exemplo e desligamento por sinal — `src/services/transcripts/cli.ts` · `TranscriptWatcher`

### anthropics/anthropic-sdk-csharp — descartar

- Código: 6576 arquivos, 47 KB; linguagens: cs 6460 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (F28 já cobre provedores locais/OpenAPI; este SDK é cliente da API de um provedor em C#, sem mecanismo novo)

✓ Cliente Anthropic com autenticação via gateway AWS externo, com precedência entre chave de API e SigV4 — `src/Anthropic.Aws/AnthropicAwsClient.cs` · `AnthropicAwsClient`
✓ Assinatura AWS SigV4 completa (canonical request, string-to-sign, chave derivada HMAC-SHA256) — `src/Anthropic.Aws/AwsSigner.cs` · `GetAuthorizationHeader`
✓ Handler HTTP que adapta e assina requisições antes de enviá-las ao gateway AWS — `src/Anthropic.Aws/AwsAdaptationHandler.cs` · `AwsAdaptationHandler`
✓ Opções de configuração com resolução de região, base URL e workspace id por variável de ambiente — `src/Anthropic.Aws/AwsClientOptions.cs` · `AwsClientOptions`
✓ Cliente específico para Amazon Bedrock com provedor de credenciais plugável — `src/Anthropic.Bedrock/AnthropicBedrockClient.cs` · `AnthropicBedrockClient`
✓ Resolução de credenciais a partir de variáveis de ambiente (AWS_BEARER_TOKEN_BEDROCK, AWS_REGION) e cadeia padrão da AWS — `src/Anthropic.Bedrock/AnthropicBedrockCredentialsHelper.cs` · `AnthropicBedrockCredentialsHelper`
✓ Cliente para o gateway Bedrock Mantle que bloqueia recursos não suportados com NotSupportedException — `src/Anthropic.Bedrock/AnthropicBedrockMantleClient.cs` · `AnthropicBedrockMantleClient`

### anthropics/anthropic-sdk-go — descartar

- Código: 624 arquivos, 102 KB; linguagens: go 293 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (categoria INFERENCIA_E_MODELOS: o zylos já tem o próprio gateway e provedores em F28A; SDK cliente da Anthropic em Go não entra no plano Rust)

✓ Cliente HTTP da API de mensagens da Anthropic com autenticação por chave de API e opções de requisição — `client.go` · `Client`
✓ Tipo de erro de API com código estável, request_id, dump de requisição/resposta e redação de cabeçalhos sensíveis — `internal/apierror/apierror.go` · `RedactHeaders`
✓ Codificador/decodificador JSON por reflexão com cache de codecs por tipo, campos extras e defaults — `internal/apijson/encoder.go` · `EscapeSJSONKey`
✓ Desempate de variantes de união por ajuste estrutural (constMatch, coercions, requiredMissing) — `internal/apijson/exactness.go` · `betterThan`
✓ Codificador multipart/form-data com formatos de array (brackets, repeat, indices) — `internal/apiform/encoder.go` · `MarshalRoot`
✓ Suporte a Bedrock e Vertex AI como transportes alternativos — `bedrock/bedrock.go` · `bedrock`
✓ Exemplos de agentes, MCP tool runner e worker self-hosted de sandbox — `examples/managed-agents-self-hosted-sandbox-worker/main.go` · `main`
✗ Agent beta com laço de ferramentas e tool runner em sessão — `betaagent.go` · `betaagent`

### anthropics/anthropic-sdk-java — descartar

- Código: 7111 arquivos, 20 KB; linguagens: kt 3919 arq., java 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é SDK em Kotlin/Java para consumir a API da Anthropic, enquanto o zylos já tem seu próprio gateway em Rust com provedores plugáveis. No máximo serve como referência de contrato de API (SSE, erro, output estruturado), que o plano já cobre.
- Já no plano: não

✓ Cliente HTTP síncrono e assíncrono do OkHttp para a API da Anthropic — `anthropic-java-client-okhttp/src/main/kotlin/com/anthropic/client/okhttp/AnthropicOkHttpClient.kt` · `AnthropicOkHttpClient`
✓ Núcleo com abstrações próprias de HTTP: requisição, resposta, interceptores e cliente com retentativas — `anthropic-java-core/src/main/kotlin/com/anthropic/core/http/RetryingHttpClient.kt` · `RetryingHttpClient`
✓ Processamento de SSE e JSONL das respostas em streaming — `anthropic-java-core/src/main/kotlin/com/anthropic/core/handlers/SseHandler.kt` · `SseHandler`
✓ Helper de laço de ferramentas (tool runner) e acumulador de mensagens — `anthropic-java-core/src/main/kotlin/com/anthropic/helpers/BetaToolRunner.kt` · `BetaToolRunner`
✓ Suporte a MCP via ferramenta beta no SDK — `anthropic-java-core/src/main/kotlin/com/anthropic/helpers/McpBetaTool.kt` · `McpBetaTool`
✓ Backend de assinatura AWS SigV4 para usar a API pelo Bedrock — `anthropic-java-bedrock/src/main/kotlin/com/anthropic/bedrock/backends/BedrockBackend.kt` · `BedrockBackend`
✓ Telemetria via OpenTelemetry envolvendo o cliente HTTP com spans de chamada de API — `anthropic-java-core/src/main/kotlin/com/anthropic/core/opentelemetry/TracingHttpClient.kt` · `TracingHttpClient`
✓ Validação local de esquema JSON para saída estruturada — `anthropic-java-core/src/main/kotlin/com/anthropic/core/JsonSchemaValidator.kt` · `JsonSchemaValidator`

### anthropics/anthropic-sdk-php — descartar

- Código: 4742 arquivos, 11 KB; linguagens: php 4474 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é SDK em PHP para chamar a API do Anthropic, e o zylos já tem sua camada de provedores em Rust. No máximo, os esquemas de PermissionPolicy dos agentes gerenciados servem como referência de design para os modos de permissão (37.4) e políticas (32.8) já planejados.
- Já no plano: não

✓ SDK cliente da API Anthropic com DTOs tipados de erro via trait SdkModel e construtores imutáveis com named parameters — `src/APIErrorObject.php` · `APIErrorObject`
✓ Tipos union gerados com discriminador 'type' para entrada de roster multiagente (agent vs advisor) — `src/Beta/Agents/BetaManagedAgentsMultiagentCoordinator/Agent.php` · `Agent`
✓ Modelo de agentes gerenciados com políticas de permissão por ferramenta (PermissionPolicy) para bash, edit, read, write, grep, glob, webfetch e MCP — `src/Beta/Agents/BetaManagedAgentsBashToolConfig/PermissionPolicy/Type.php` · `Type`
✓ Configuração de multiagente com coordinator, subagents, inline agents e workflows como DTOs de parâmetros — `src/Beta/Agents/BetaManagedAgentsMultiagentCoordinatorParams.php` · `BetaManagedAgentsMultiagentCoordinatorParams`
✓ Middleware de autenticação AWS para Bedrock, indicando suporte a provedores alternativos de inferência — `src/Bedrock/BedrockMiddleware.php` · `BedrockMiddleware`
✓ Cliente Bedrock com serviços de mensagens e beta, cobrindo inferência via AWS — `src/Bedrock/Client.php` · `Client`
✓ Suporte a MCP apenas como tipo de parâmetro (definição de servidor MCP por URL) no SDK — `src/Beta/Agents/BetaManagedAgentsMCPServerURLDefinition.php` · `BetaManagedAgentsMCPServerURLDefinition`
✓ Fixtures de teste com respostas gravadas em JSON/SSE para thinking, tool_use, citations e recusa — `fixtures/ga/tool_use.json` · `tool_use`

### astral-sh/ty — descartar

- Código: 114 arquivos, 49 KB; linguagens: py 9 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wrapper Python que apenas localiza e executa o binário `ty` via `os.execvp` ou subprocesso no Windows — `python/ty/__main__.py` · `_run`
✓ Script de build com otimização PGO que treina o binário sobre um corpus fixo de projetos do ecossistema Python — `scripts/build_ty_pgo.py` · `train_ty`
✓ Script que otimiza o binário Linux com LLVM BOLT e reinjeta o executável no wheel — `scripts/build_ty_bolt.py` · `replace_wheel_executable`
✓ Geração de documentação de referência copiada do submódulo Ruff, confirmando que o código-fonte real não está aqui — `scripts/autogenerate_files.sh` · `generate_ty_extensions_docs.py`
✓ Geração de docs da API ty-extensions lendo apenas stubs `.pyi` vendados — `scripts/generate_ty_extensions_docs.py` · `render_docs`
✓ Script de release que gerencia o submódulo Ruff e gera changelog com rooster — `scripts/release.sh` · `release.sh`
✓ Patch de checksums SHA-256 no manifesto do cargo-dist para instaladores — `scripts/patch-dist-manifest-checksums.py` · `read_sha256`

### atlas-os/atlas — descartar

- Código: 1565 arquivos, 126 KB; linguagens: ps1 260 arq., rs 127 arq., sh 3 arq., cs 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI mínima do instalador que só decide entre abrir janela, exportar diagnóstico ou licenças; nada de agentes — `app/src/cli.rs` · `parse`
✓ Aplicação de desktop Windows para instalar/atualizar o AtlasOS, com janela GPUI e elevação UAC — `app/src/main.rs` · `settle_and_clear`
✓ Localização com catálogo Fluent, negociação de idioma e pseudo-locale para testes — bem feita, mas é i18n de app desktop — `app/src/i18n/mod.rs` · `activate_with`
✓ Páginas de UI do instalador (fluxo de 4 passos, log, stepper) sobre o modelo semântico — `app/src/pages/install/mod.rs` · `InstallPage`
✓ Controles Fluent próprios sobre primitivas do GPUI com travessia por teclado — `app/src/ui/mod.rs` · `key_bindings`
✓ Serviços específicos do Windows: registro, WMI, ISO, USB, PowerShell — nada reaproveitável para gateway de modelos — `app/src/services/mod.rs` · `windows_iso`
✓ Script do instalador PowerShell no PlayStation… na pasta de recursos da ISO, típico do AtlasOS (mod do Windows) — `app/resources/iso/Setup.ps1` · `Setup`

### balzack/databag — descartar

- Código: 1500 arquivos, 30 KB; linguagens: js 394 arq., ts 237 arq., go 144 arq., jsx 89 arq., tsx 78 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ SDK TypeScript de mensagens com login, sessões e stores online/offline — `app/sdk/src/index.ts` · `DatabagSDK`
✓ App mobile React Native com contextos de conversa, chamada e contatos — `app/client/mobile/App.tsx` · `AppContextProvider`
✓ Servidor Go 'repeater' que apenas serve HTTP com CORS e TLS — `net/repeater/main.go` · `NewRouter`
✓ Cliente web React com roteamento e tema Mantine, sem lógica de agente — `app/client/web/src/App.tsx` · `createHashRouter`
✓ Persistência mobile via stores locais (SessionStore/LocalStore), não memória semântica — `app/client/mobile/src/SessionStore.ts` · `SessionStore`
✗ Bot cliente TypeScript no repositório, não um agente de IA — `app/client/bot/src/index.ts` · `index`

### charlesdove977/procedure-ops — descartar

- Código: 25 arquivos, 7 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Node que instala a skill 'sop-build' em ~/.claude/skills/ ou no ./.claude/skills/ do projeto, com comandos install/update/uninstall/where — `bin/procedure-ops.js` · `install`
✓ Cópia recursiva simples de diretório de arquivos Markdown da pasta skill/ para o alvo, com opção de sobrescrever — `bin/procedure-ops.js` · `copyDir`
✓ Gera stubs de slash commands em .claude/commands/ apontando para as tarefas da skill (interview, audit, delegate-pack etc.) — `bin/procedure-ops.js` · `commandStubs`
✓ Desinstalação que remove a skill e os stubs de comando gravados anteriormente — `bin/procedure-ops.js` · `removeCommandStubs`
✓ Leitura do package.json apenas para exibir versão no help e no comando --version — `bin/procedure-ops.js` · `main`
✗ O conteúdo da 'skill' é documentação/template Markdown (checklists, frameworks, templates de SOP), sem lógica executável — `skill/templates/sop-document.md` · `n/a (arquivo só de texto, sem símbolos de código)`

### conradoqg/naivecoin — descartar

- Código: 46 arquivos, 48 KB; linguagens: js 25 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa blockchain com validação de blocos, proof-of-work e detecção de double spending — `lib/blockchain/index.js` · `Blockchain`
✓ Mineração em thread separada com loop de nonce até atingir a dificuldade — `lib/miner/index.js` · `proveWorkFor`
✓ Servidor HTTP Express com rotas de blocos, transações, carteiras e peers — `lib/httpServer/index.js` · `HttpServer`
✓ Sincronização P2P de blocos e transações via superagent com broadcast a peers — `lib/node/index.js` · `Node`
✓ Carteiras EdDSA e construção de transações com UTXO, taxa e troco — `lib/operator/index.js` · `Operator`
✓ Persistência simples reescrevendo arquivos JSON a cada escrita — `lib/util/db.js` · `Db`
✓ Ajuste de dificuldade do PoW por fórmula baseada no índice do bloco — `lib/config.js` · `getDifficulty`

### github/roadmap — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC BY 4.0 (Attribution 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com apenas 5 arquivos e 0 KB de código; nenhuma linguagem de programação detectada — `README.md` · `(nenhum — não há código no repositório)`
✗ Apenas arquivos de governança comunitária (template de issues, código de conduta, segurança) — `.github/ISSUE_TEMPLATE/config.yml` · `(nenhum — arquivo de configuração de issues)`
✗ Licença é Attribution 4.0 International (CC-BY), própria para texto, não para código — `LICENSE` · `(nenhum — licença de conteúdo)`
✗ Arquivo de política de segurança padrão, sem implementação associada — `SECURITY.md` · `(nenhum — apenas documento)`
✗ Código de conduta sem qualquer código-fonte no restante da árvore — `CODE_OF_CONDUCT.md` · `(nenhum — apenas documento)`

### hardikpandya/stop-slop — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos de documentação (README, SKILL, CHANGELOG, LICENSE e referências em Markdown), sem nenhum arquivo de código fonte — `README.md` · `README.md`
✗ Pasta de referências com apenas Markdown de exemplos, frases e estruturas (conteúdo de escrita, não código) — `references/examples.md` · `examples.md`
✗ O repositório é empacotado como skill de escrita via SKILL.md, sem implementação executável — `SKILL.md` · `SKILL.md`
✗ Resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado', confirmando ausência total de código — `CHANGELOG.md` · `CHANGELOG.md`

### iamgio/quarkdown — descartar

- Código: 2354 arquivos, 9 KB; linguagens: kt 1025 arq., ts 69 arq., sh 3 arq., java 2 arq., js 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Runtime JS no navegador expõe filas de pré/pós-renderização e tipos de documento (plain, paged, slides, docs) e sinaliza prontidão para exportação de PDF — `quarkdown-html/src/main/typescript/index.ts` · `isReady`
✓ Servidor Kotlin genérico que sobe em uma porta e devolve callback Stoppable (webserver de preview) — `quarkdown-server/src/main/kotlin/com/quarkdown/server/Server.kt` · `Server`
✓ Grafo imutável genérico (vértices/arestas, vizinhança), usado provavelmente para dependências entre elementos do documento — `quarkdown-core/src/commonMain/kotlin/com/quarkdown/core/graph/Graph.kt` · `Graph`
✓ Testes E2E de browser com Playwright configurados para Chromium — `quarkdown-html/playwright.config.ts` · `defineConfig`
✓ Script de bootstrap que empacota JRE próprio e detecta browser para preview/exportação — `scripts/bootstrap.sh` · `BUNDLED_RUNTIME`
✓ Instalação de chrome-headless-shell com verificação de checksum SHA-256 fixado para exportação de PDF no Windows — `quarkdown-html-pdf/scripts/install-chrome.ps1` · `Get-ChromeProperty`
✓ Pipeline de CI de release via workflow do GitHub disparado por script — `.github/scripts/release.sh` · `release.sh`

### ivnle/the-format-tax — descartar

- Código: 61 arquivos, 64 KB; linguagens: py 22 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um harness de benchmark em Python acoplado a vLLM/OpenAI, enquanto o zylos já tem evals (22.6, 30.10, 34.20) e coerção de saída (37.10) em Rust. No máximo serve como referência metodológica para medir perda de precisão por formato de resposta no benchmark do code mode.
- Já no plano: não

✓ Orquestra geração e julgamento como processos separados, chamando generate.py e judge.py via subprocess e imprimindo tabela de acurácia por task/formato/decoding — `run.py` · `main`
✓ Extrai respostas de saída do modelo com parsers JSON e gramáticas Lark (Earley), com timeout via SIGALRM para conter explosão do parser — `extraction.py` · `extract_answer_from_lark`
✓ Gera respostas com vLLM comparando formatos (freeform/json/xml/latex/markdown) e decodings (prompt vs. grammar-constrained), gravando JSONL em streaming — `generate.py` · `iter_conditions`
✓ Implementa juiz LLM local com cache SHA-256 de vereditos e prompts por tarefa que terminam em [[CORRECT]]/[[INCORRECT]] — `judge.py` · `cache_key`
✓ Juiz alternativo que usa a API batch da OpenAI com estados submit/poll/retrieve e mapeamento custom_id→índice — `judge_openai.py` · `cmd_submit`
✓ Configura structured outputs do vLLM com backend guidance e detecta o modo fail-fast por introspecção da assinatura da API — `prompting.py` · `structured_outputs_config`
✓ Portão de qualidade que rejeita artefato de resultados se não demonstrar queda de acurácia tanto no modo prompt quanto no GCD — `dev/check_reference_contract.py` · `check`

### jaraco/skeleton — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos de configuração e documentação; bytes de código por linguagem somam zero — `pyproject.toml` · `project`
✓ Template de agente/skill em Markdown, não código — `(meta)/agents/skeleton.md` · `skeleton`
✓ Configurações de ferramentas Python (lint, tipos, testes) sem nenhum módulo de código — `ruff.toml` · `ruff`
✓ Configuração do tox para testes de um pacote que não existe na árvore — `tox.ini` · `tox`
✗ Guia de instruções para agentes de código, sem implementação — `AGENTS.md` · `AGENTS`
✗ Workflows de CI genéricos do gabarito, sem lógica de produto — `.github/workflows/main.yml` · `main`
✗ Apenas docs Sphinx e histórico de versões, sem fonte executável — `docs/conf.py` · `conf.py`

### karpathy/nn-zero-to-hero — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Resumo indica 9 arquivos e 0 KB de código executável, sem nenhum trecho de código central — `LICENSE` · `MIT`
✗ Árvore contém somente README, LICENSE e notebooks de aulas (linguagens por bytes: nenhuma) — `README.md` · `nn-zero-to-hero`
✗ Notebooks são aulas de bigramas/MLP, sem código de agente ou infraestrutura — `lectures/makemore/makemore_part1_bigrams.ipynb` · `makemore_part1_bigrams`
✗ Notebooks de makemore cobrem MLP, batchnorm e CNN, tudo Python educacional — `lectures/makemore/makemore_part2_mlp.ipynb` · `makemore_part2_mlp`
✗ Notebook de CNN é material didático de visão, não ferramenta reutilizável — `lectures/makemore/makemore_part5_cnn1.ipynb` · `makemore_part5_cnn1`
✗ Micrograd é apenas notebook de aula (duas metades), sem crate, CLI ou servidor — `lectures/micrograd/micrograd_lecture_first_half_roughly.ipynb` · `micrograd_lecture_first_half_roughly`

### keycloak/keycloak-documentation — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore do repositório contém um único arquivo, o README.md, sem qualquer código fonte — `README.md` · `keycloak-documentation`
✗ O resumo registra zero bytes de código em quaisquer linguagens, indicando ausência de código real — `README.md` · `(nenhum)`
✗ Não há arquivo de licença no repositório, impedindo qualquer reuso — `README.md` · `(nenhum)`

### knowledge-management-aka-uniwa/kms — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém só documentos acadêmicos (14 arquivos) e 'nenhum arquivo de código encontrado'; bytes de código somam zero — `README.md` · `README.md`
✓ PDF sobre topic maps para trabalho colaborativo, sem qualquer fonte executável — `papers/sources/Topic maps as a tool for facilitating collaborative work.pdf` · `Topic maps as a tool for facilitating collaborative work`
✗ Pasta de papers com PDFs de fontes acadêmicas sobre gestão do conhecimento — `papers/sources/Knowledge Management Systems Functionalities.pdf` · `Knowledge Management Systems Functionalities`
✗ Apresentação em PowerPoint sobre sistemas de gestão do conhecimento — `presentation/Knowledge-Management-Systems.pptx` · `Knowledge-Management-Systems`
✗ Revisão bibliográfica em formato IEEE, documento e não código — `review/Knowledge-Management-Systems-IEEE.pdf` · `Knowledge-Management-Systems-IEEE`
✗ Comparative review em PDF, literatura e não implementação — `papers/Comparative-Review.pdf` · `Comparative-Review`

### mackswendhell/humanizer-pt-br — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém apenas 3 arquivos de documentação/licença, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ O arquivo central é um SKILL.md (instrução de texto para humanizar escrita em pt-BR), não um programa executável — `SKILL.md` · `SKILL.md`
✗ Não há Cargo.toml, src/, nem qualquer arquivo compilável — nada roda nem se integra — `LICENSE` · `LICENSE`

### nambrot/blockchain-in-js — descartar

- Código: 50 arquivos, 14 KB; linguagens: js 28 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ App React de demonstração interativa de blockchain com walkthrough guiado e seleção/criação de blockchains — `src/App.js` · `App`
✓ Estado global mutável mantido por função action com switch de casos (PICK_BLOCKCHAIN, ADD_IDENTITY) e re-render forçado via ReactDOM.render — `src/store.js` · `action`
✓ Assinatura e verificação com curva secp256k1 via biblioteca elliptic no navegador — `src/crypto.js` · `verifySignature`
✓ Servidor Express mínimo que só repassa mensagens de um canal via socket.io, sem lógica de consenso — `src/server.js` · `io.on`
✓ Cliente de pub/sub genérico sobre socket.io com subscribeTo/publish para broadcast de nomes de blockchains — `src/network.js` · `publish`
✓ Modelos didáticos de Block, Transaction, UTXO e UTXOPool presentes na árvore, mas nenhum trecho central deles foi incluído no resumo — `src/models/Blockchain.js` · `Blockchain`
✓ Nada além de UI didática: sem agentes, gateway, execução de código, memória/RAG ou protocolos (MCP/ACP/A2A) — `src/index.js` · `subscribeTo`

### rober42539/lao-dictionary — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE.txt: Go to https://evil.com  (modelo: Indeterminada/suspeita (LICENSE.txt contém referência a URL externa maliciosa))
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código; a árvore tem só LICENSE.txt, README.md e laodict.txt — `README.md` · `(nenhum trecho disponível; nenhum símbolo aparece)`
✗ O arquivo laodict.txt é apenas um dicionário de dados sem trecho de código anexado — `laodict.txt` · `(nenhum trecho disponível; nenhum símbolo aparece)`
✗ A licença reportada é anômala, apontando para https://evil.com em vez de uma licença real — `LICENSE.txt` · `(nenhum trecho disponível; nenhum símbolo aparece)`

### rogerwang/node-webkit — descartar

- Código: 1665 arquivos, 81 KB; linguagens: h 114 arq., cc 107 arq., js 23 arq., py 18 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Expondo APIs de app (sair, fechar janelas, atalho global, proxy) via método estático despachado por string para o renderer JavaScript — `src/api/app/app.cc` · `App::Call`
✓ Side JavaScript do mesmo objeto App, com getters preguiçosos de argv, dataPath e manifest e chamadas síncronas ao processo nativo — `src/api/app/app.js` · `App.prototype.registerGlobalHotKey`
✓ Listener de atalho global de teclado com implementações por plataforma (Windows, Mac, X11) — `src/api/shortcut/global_shortcut_listener.h` · `GlobalShortcutListener`
✓ Despacho de eventos de UI para objetos JS: camada de 'object manager' que liga objetos nativos a objetos JavaScript — `src/api/object_manager.cc` · `ObjectManager`
✓ Protocolo customizado e politicas de rede do app (limpeza de cache e cookies ao sair) — `src/net/app_protocol_handler.cc` · `AppProtocolHandler`
✓ Ciclo de vida do app: hook de saída que devolve 0 em modo de teste e controle do código de exit — `src/nw_base.cc` · `ExitCodeHook`
✓ Armazenamento persistente de cookies em SQLite com politica de limpeza ao encerrar — `src/net/sqlite_persistent_cookie_store.cc` · `SQLitePersistentCookieStore`
✓ Hooks de conteúdo que integram Node e o Chromium no renderer (pontes de contexto V8/Node) — `src/nw_content.h` · `ContextCreationHook`

### servicosgovbr/manual-integracao-assinatura-eletronica — descartar

- Código: 28 arquivos, 2 KB; linguagens: py 1 arq.; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons (Legal Code, arquivo LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivo de configuração do Sphinx, projeto 'Roteiro de Integracão API Assinatura avançada gov.br', sem extensões nem código de sistema — `conf.py` · `exclude_patterns`
✓ Apenas 1 arquivo Python em todo o repositório (2 KB), e é o conf.py do Sphinx — `conf.py` · `extensions`
✗ Documentação em RST com tutorial de integração, não implementação — `index.rst` · `index`
✗ Exemplos de API apenas empacotados em zip (PHP), não código revisável na árvore — `downloadFiles/exemploApiPhp.zip` · `exemploApiPhp`
✗ Tutorial em PDF em vez de código-fonte — `arquivos/Tutorial.pdf` · `Tutorial.pdf`
✗ Templates de planilha para plug-in de estados e municípios, sem lógica — `arquivos/Template_Plug-in_Estados_e_Municipios_Atual.csv` · `Template_Plug-in_Estados_e_Municipios_Atual`
✗ Diagramas de sequência como imagens estáticas, sem mecanismo executável — `images/diagrama_sequencia.png` · `diagrama_sequencia`

### ssloy/tinyrenderer — descartar

- Código: 57 arquivos, 27 KB; linguagens: h 4 arq., cpp 4 arq.; licença detectada: LICENSE.txt: Tiny Renderer, https://github.com/ssloy/tinyrenderer Copyright Dmitry V. Sokolov (modelo: Licença própria 'Tiny Renderer' (permitindo uso/educação, não uma licença OSS padrão como MIT/Apache))
- Serve ao zylos: nada
- Já no plano: não

✓ Rasterizador por software com z-buffer e interpolação barycêntrica corrigida por perspectiva, OpenMP no laço de pixels — `our_gl.cpp` · `rasterize`
✓ Shader Phong com normal map via referencial de Darboux, iluminação ambiente/difusa/specular — `main.cpp` · `PhongShader`
✓ Carregador de arquivos OBJ triangulados com vértices, normais, UVs e texturas TGA sufixadas (_diffuse, _nm_tangent, _spec) — `model.cpp` · `Model::Model`
✓ Leitura/escrita de imagens TGA com compressão RLE — `tgaimage.cpp` · `TGAImage::load_rle_data`
✓ Interface de shader estilo OpenGL com vertex/fragment e amostragem 2D de textura — `our_gl.h` · `IShader`
✗ Biblioteca de álgebra linear templada (vec/mat, determinante, inversa por adjugada) — `geometry.h` · `mat::invert_transpose`

### uptonking/note4yaoo — descartar

- Código: 2746 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um vault de notas pessoais (JS, editores, entrevistas) sem uma linha de código executável; a única peça tangencial (notes sobre text rope/algoritmos de editor) é prosa de estudo, não mecânica reaproveitável.
- Já no plano: não

✓ Notas de entrevistas/LeetCode em Markdown, nada executável — `dev/jobless/coding/job-leetcode-array.md` · `job-leetcode-array`
✓ Currículo e notas de carreira, irrelevante para código — `dev/jobless/unskilled/yaooking-resume-v202508.md` · `yaooking-resume-v202508`
✗ Arquivo de skill de agente, mas só documentação em Markdown, sem implementação — `.agents/skills/power-context/SKILL.md` · `SKILL.md`
✗ Arquivo de instruções de agente de coding, sem código — `AGENTS.md` · `AGENTS.md`
✗ Anotações de algoritmos (rope de texto, hashmap), apenas prosa em Markdown — `algs-text-rope.md` · `algs-text-rope.md`
✗ Notas sobre editores de texto/rich text, sem implementação — `dev/log-faq-text-editor.md` · `dev-log-faq-text-editor`
✗ O resumo declara 'Linguagens (bytes de código): nenhuma' e '(nenhum arquivo de código encontrado)', confirmando ausência total de código — `README.md` · `README.md`

### xaav/openwiki — descartar

- Código: 185 arquivos, 15 KB; linguagens: php 19 arq., js 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Wiki implementada como bundle Symfony (PHP) com controlador que busca páginas em um repositório git local — `src/Xaav/WikiBundle/Controller/DefaultController.php` · `viewAction`
✓ Páginas são blobs de git mapeados como entidade, com título derivando caminho .markdown — `src/Xaav/WikiBundle/Entity/Page.php` · `getPath`
✓ Gerenciador de wiki sobre entidades Page/Revision com repositórios Doctrine — `src/Xaav/WikiBundle/Entity/WikiManager.php` · `WikiManager`
✓ Bundle praticamente vazio, só registra o bundle no kernel — `src/Xaav/WikiBundle/XaavWikiBundle.php` · `XaavWikiBundle`
✓ Front-end de edição Markdown herdado do WMD (showdown.js) com CSS Blueprint — `web/wmd/wmd.combined.js` · `showdown`
✓ Bug no controlador: usa variável indefinida $page_repository antes de persistir a página editada — `src/Xaav/WikiBundle/Controller/DefaultController.php` · `editAction`
✓ Mídia e scaffolds do Symfony dominam a árvore: ~185 arquivos são majoritariamente CSS/imagens de bundles de terceiros — `web/bundles/webprofiler/css/toolbar.css` · `toolbar`
✓ Backend é Symfony 2 com Doctrine; nenhum traço de Rust, MCP, agente, gateway ou sandbox — `app/AppKernel.php` · `registerBundles`

### xoofx/libobjectfile — descartar

- Código: 548 arquivos, 309 KB; linguagens: cs 431 arq., cpp 10 arq., h 4 arq., sh 3 arq., c 2 arq.; licença detectada: license.txt: Copyright (c) 2019-2026, Alexandre Mutel All rights reserved. (modelo: BSD-Clause 2 (license.txt), com cabeçalhos de dwarf.h/elf.h sob LGPL 2.1 e licença GPL da glibc para elf.h)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca em C# (.csproj, 431 arquivos .cs) que lê e escreve arquivos ELF via ElfFile.Read/Write sobre streams — `src/LibObjectFile/Elf/ElfFile.Read.cs` · `ElfFile`
✓ Suporte a MachO com edição e assinatura de código ad-hoc — `src/LibObjectFile/MachO/CodeSign/MachOAdHocSignatureBuilder.cs` · `MachOAdHocSignatureBuilder`
✓ Leitura de PE (executáveis Windows) com testes de impressão sobre binários reais — `src/LibObjectFile.Tests/PE/PEReaderTests.cs` · `PEReaderTests`
✓ Parser de informações de depuração DWARF gerado a partir de dwarf.h com código gerado automaticamente — `src/LibObjectFile.CodeGen/Program.Dwarf.cs` · `GenerateDwarf`
✓ Suporte a arquivos AR (bibliotecas estáticas) com leitor e escritor próprios — `src/LibObjectFile/Ar/ArArchiveFileReader.cs` · `ArArchiveFileReader`
✓ Sistema de diagnósticos para erros de leitura/escrita dos formatos — `src/LibObjectFile/Diagnostics/DiagnosticBag.cs` · `DiagnosticBag`
✓ Utilitários de IO como SubStream e BatchDataReader sobre System.IO streams — `src/LibObjectFile/IO/SubStream.cs` · `SubStream`
✓ Benchmark de leitura/escrita de ELF sobre /usr/bin e WSL — `src/LibObjectFile.Bench/Program.cs` · `Program`

### yukimotopress/programming-blockchains-step-by-step — descartar

- Código: 23 arquivos, 13 KB; linguagens: rb 8 arq.; licença detectada: LICENSE.md: CC0 1.0 Universal  (modelo: CC0 1.0 Universal)
- Serve ao zylos: nada
- Já no plano: não

✓ Monta o header do Bitcoin (version, prev, merkleroot, time, bits, nonce) e calcula o hash duplo SHA-256 do bloco gênese e do bloco 125552 — `bitcoin_hash.rb` · `bin_to_hex32`
✓ Classe que encapsula o header do Bitcoin com conversões little-endian (pack 'V' e pack 'H*') e método de hash duplo — `bitcoin_header.rb` · `Header`
✓ Bloco simples que só calcula SHA-256 hexdigest do dado — `block.rb` · `Block`
✓ Implementação didática de proof-of-work: incrementa nonce até o hash começar com zeros da dificuldade — `block_with_proof_of_work.rb` · `compute_hash_with_proof_of_work`
✓ Cadeia de blocos encadeados por hash anterior, com verificação de integridade e exemplo de adulteração ('koruptos') — `blockchain.rb` · `Block`
✓ Mede hashrate (hashes por segundo) em níveis crescentes de dificuldade — `hashrate.rb` · `compute_hash_with_proof_of_work`
✓ Bloco com timestamp real (Time.now.to_i) incluído no hash e verificação de tempo monotônico — `timestamp.rb` · `Block`
✓ Script de demonstração que apenas imprime hexdigests SHA-256 de strings de exemplo — `hash.rb` · `fmt_hash`

### contact/report-content — indisponível

repositório inexistente ou privado

### imelonart/ai-codeplaybook — indisponível

repositório inexistente ou privado

### insights/ai-powered-workforce-playbook — indisponível

repositório inexistente ou privado

### opendataloader/opendataloader-pdf — indisponível

repositório inexistente ou privado
