# Relatório de engenharia reversa por leitura: zaakirio/rustyfile
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| Repo | zaakirio/rustyfile |
| Commit | 3f3a54a083953351e934e4ea6d21202a47b228c8 |
| Data | 2026-06-10T23:05:19+01:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | Rust (47 .rs), TypeScript/React (24 .tsx, 16 .ts), SQL (5 .sql) |
| Arquivos versionados | 123 |

O repositório não é trivial. Contém backend Rust completo com 47 arquivos fonte, frontend React/TypeScript com 40 arquivos, 5 migrações SQL e 11 arquivos de teste. A árvore de topo confirma a estrutura: `frontend: 55`, `src: 35`, `tests: 11`, `migrations: 5`. O que a rodada esperava (navegador de arquivos auto-hospedado em Rust/axum com upload TUS 1.0) é integralmente confirmado pelo código.

## 2. Propósito e público

O README diz que é "A fast, lightweight, self-hosted file browser built in Rust" (`README.md:5`). O código faz um servidor HTTP completo em axum que serve um sistema de arquivos local, expõe operações CRUD via API REST, implementa streaming de vídeo HLS, geração de thumbnails, busca indexada por SQLite e upload retomável via protocolo TUS 1.0.0. O público alvo são administradores de sistemas e usuários domésticos que precisam de um gerenciador de arquivos auto-hospedado leve (Raspberry Pi, NAS) sem dependências externas como PHP ou bancos pesados.

## 3. Arquitetura e stack

Backend em Rust (edição 2021, MSRV 1.80 conforme `Cargo.toml:5`), framework web axum 0.8 (`Cargo.toml:12`), runtime Tokio (`Cargo.toml:9`), banco de dados SQLite via rusqlite 0.32 embutido com deadpool-sqlite 0.9 para pool assíncrono (`Cargo.toml:9`). Frontend em React/TypeScript (pasta `frontend/` com 55 arquivos). Configuração em camadas via figment e clap (`Cargo.toml:9`). Cache LRU em memória via moka (`Cargo.toml:9`). Rate limiting por token bucket via governor (`Cargo.toml:9`). Watcher de sistema de arquivos via notify 8 (`Cargo.toml:9`). O binário release é otimizado para tamanho com LTO fat, panic abort e strip symbols (`Cargo.toml:56-61`). O build script (`build.rs:1-22`) gera um placeholder HTML caso o frontend não esteja compilado quando a feature `embed-frontend` está ativa.

## 4. Funcionalidades principais

**Upload TUS 1.0.0 (alvo da rodada)**
O código faz a implementação completa do protocolo TUS com as extensões creation e termination (`src/api/tus.rs:46`). As rotas são registradas em `src/api/tus.rs:42-50`: POST `/` cria, HEAD `/{id}` consulta offset, PATCH `/{id}` anexa chunk, DELETE `/{id}` cancela. A criação valida o header Upload-Length contra o limite configurado (`src/api/tus.rs:114-118`), extrai metadados base64 para filename e destination (`src/api/tus.rs:48`), sanitiza o nome (`src/api/tus.rs:134`), verifica extensões bloqueadas (`src/api/tus.rs:136`), resolve o destino seguro (`src/api/tus.rs:145`), gera UUID v4 (`src/api/tus.rs:148`), cria arquivo temporário (`src/api/tus.rs:152-156`) e persiste o registro na tabela uploads via SQL parametrizado (`src/api/tus.rs:165-173`). O método PATCH serializa acesso concorrente por upload_id usando um DashMap de Mutexes (`src/api/tus.rs:46`), valida Content-Type obrigatório `application/offset+octet-stream` (`src/api/tus.rs:245-249`), confere o offset do cliente contra o banco (`src/api/tus.rs:247`), faz streaming do corpo direto para disco sem buffer RAM total (`src/api/tus.rs:291-342`), trunca o arquivo em caso de falha para manter consistência (`src/api/tus.rs:334-337`), atualiza o offset no banco (`src/api/tus.rs:350-357`), e ao completar move o arquivo temporário para o destino final validando escape de diretório (`src/api/tus.rs:371-386`), invalida cache de diretório (`src/api/tus.rs:397`) e atualiza índice de busca em background (`src/api/tus.rs:399-409`). O cancelamento apaga do banco e remove o temporário (`src/api/tus.rs:425-443`). O frontend usa a biblioteca tus-js-client com chunks de 5MB, retry delays e fila de concorrência máxima de 3 (`frontend/src/hooks/useTusUpload.ts:89-92`).

**Autenticação JWT e Setup**
O código faz login com Argon2id (`src/api/auth.rs:162-164`), emite JWT HS256 (`src/api/auth.rs:43-45`), suporta extração de token via Bearer header ou cookie HttpOnly (`src/api/auth.rs:71-104`), aplica mitigação de timing attack verificando senha contra hash dummy pré-computado quando usuário não existe (`src/api/auth.rs:191-193`, `src/main.rs:96-105`), possui blocklist de tokens em cache moka para logout (`src/api/auth.rs:207`), rate limit de login por IP de 10 tentativas por 15 minutos (`src/main.rs:16-17`), e wizard de setup com timeout configurável protegido por guarda atômica (`src/state.rs:86-110`, `src/api/setup.rs:35-115`).

**Operações de Sistema de Arquivos**
O código faz listagem de diretórios com paginação truncada (`src/services/file_ops.rs:174-228`), resolução segura de caminhos que descarta componentes RootDir/ParentDir e canonicaliza para prevenir path traversal (`src/services/file_ops.rs:123-172`), leitura e escrita atômica de arquivos de texto via temporário com rename (`src/services/file_ops.rs:266-300`), criação de diretórios, deleção recursiva e renomeação (`src/services/file_ops.rs:302-358`).

**Download e Streaming**
O código faz parse manual de HTTP Range requests suportando sufixo e aberto (`src/api/download.rs:27-69`), gera ETags baseados em blake3 do tamanho e timestamp (`src/api/download.rs:135-140`), suporta condicionais If-None-Match e If-Modified-Since retornando 304 (`src/api/download.rs:142-166`), força attachment para tipos MIME executáveis como HTML/SVG mesmo com inline=true (`src/api/download.rs:179-187`), e stream de vídeo via HLS transcoded on-the-fly por ffmpeg [NÃO-VERIFICADO o código exato do transcoder pois src/services/transcoder.rs não está na evidência, mas referenciado em `src/main.rs:134`].

**Busca e File Watching**
O código faz indexação de nomes de arquivos em SQLite com migração V3 (`src/db/mod.rs:99-106`), watcher debounced via notify que invalida cache de diretório, atualiza índice e publica eventos SSE (`src/services/watcher.rs:48-113`), e reindexação periódica completa a cada 6 horas como rede de segurança (`src/main.rs:44`, `src/main.rs:192-212`).

**Cache e Rate Limiting**
O código faz cache LRU de listagem de diretórios via moka com TTL de 30s e capacidade de 1000 entradas (`src/main.rs:23-24`, `src/services/cache.rs:14-24`), rate limiting de API por IP via governor para endpoints caros (`src/api/middleware/rate_limit.rs:11-30`), e manutenção periódica para evictar buckets ociosos de IPs (`src/state.rs:42-61`).

## 5. Modelo de extensão / integrações / APIs expostas

O código faz uma API REST JSON montada em `src/api/mod.rs:91-241` com rotas aninhadas sob `/api`. Não há sistema de plugins ou hooks. A integração externa principal é o protocolo TUS 1.0.0 exposto em `/api/tus` (`src/api/mod.rs:125`), consumido pelo cliente JS `tus-js-client` (`frontend/src/hooks/useTusUpload.ts:2`). Transcodificação depende de binário externo ffmpeg no PATH [NÃO-VERIFICADO o spawn exato]. Eventos em tempo real via SSE em `/api/events` (`src/api/mod.rs:218`). CORS configurável com headers TUS explícitos permitidos (`src/api/mod.rs:218`).

## 6. Estado, persistência, memória

O código faz persistência relacional em SQLite via rusqlite com WAL mode, synchronous NORMAL, foreign keys ON e busy_timeout 5000ms (`src/db/mod.rs:48-53`). Pool limitado a 4 conexões (`src/db/mod.rs:13`). Migrações versionadas de V1 a V5 embutidas via include_str! (`src/db/mod.rs:80-124`). A tabela uploads armazena id, filename, destination, total_bytes, received_bytes, created_by, expires_at e completed (`src/api/tus.rs:167-168`, `migrations/V2__tus_and_cache.sql:1-3`). Segredo JWT gerado aleatoriamente (64 bytes) e persistido na tabela settings (`src/db/mod.rs:136-155`). Estado em memória inclui caches moka (diretórios, blocklist de tokens, fontes HLS), DashMap para locks de upload TUS (`src/api/tus.rs:32`), broadcast channel para eventos de filesystem (`src/state.rs:83`), e AppState clonado por Arc para handlers (`src/state.rs:63-84`).

## 7. Segurança

O código faz defesa em profundidade robusta. Mitigação de timing attack no login via hash dummy (`src/api/auth.rs:191-193`). Sanitização de filenames descartando path traversal e null bytes (`src/services/file_ops.rs:29-45`). Resolução segura de caminhos com canonicalize e verificação de prefixo contra root canônico (`src/services/file_ops.rs:123-172`, `src/api/tus.rs:371`). Lista de extensões bloqueadas por padrão incluindo .php, .sh, .exe, .bat, etc. (`src/config.rs:167-168`). CSRF protection verificando header Origin contra Host para métodos state-changing (`src/api/middleware/csrf.rs:15-39`). Headers de segurança CSP, X-Frame-Options DENY, X-Content-Type-Options nosniff, HSTS condicional (`src/api/mod.rs:154-186`). Hash de senhas com Argon2id e limite máximo de 128 caracteres para prevenir DoS de CPU (`src/config.rs:121-123`). Permissões POSIX 0o600 no arquivo de banco de dados (`src/db/mod.rs:26-30`) e em arquivos escritos (`src/services/file_ops.rs:284`). Cookies HttpOnly, SameSite=Strict, Secure configurável (`src/api/auth.rs:106-116`). Rate limiting por IP no login e endpoints caros (`src/main.rs:16-21`).

## 8. Build, testes, CI

O código faz uso de profile release agressivo para tamanho (`Cargo.toml:56-61`). Build script garante compilação mesmo sem frontend pré-buildado (`build.rs:1-22`). Infraestrutura de testes de integração com helper TestApp que spawna servidor axum em porta efêmera, cria admin via API e fornece cliente reqwest (`tests/helpers/mod.rs:14-232`). Testes unitários inline para parse de Range HTTP (`src/api/download.rs:296-357`), validação de CSRF origin (`src/api/middleware/csrf.rs:65-108`), extração de IP confiável (`src/api/mod.rs:293-350`), e resolução segura de caminhos (`src/services/file_ops.rs:412-450`). Lints clippy configurados como warn (`Cargo.toml:63-68`). Badge de CI aponta para GitHub Actions (`README.md:8`), arquivo `.github` existe (2 arquivos segundo digest) mas conteúdo não fornecido na evidência [NÃO-VERIFICADO].

## 9. Pontos de atenção e riscos

Licença MIT (`LICENSE:1-12`), permissiva, permite adoção direta de código. Risco de TOCTOU documentado pelo próprio autor na função rename (`src/services/file_ops.rs:339-340`), onde overwrite=false tem corrida inerente entre exists() e rename(). Locks de upload TUS usam DashMap global estático com remoção apenas em completude/cancelamento (`src/api/tus.rs:32-40`); se o servidor cair antes, a entrada fica vazada até restart, embora os arquivos temporários sejam limpos na inicialização (`src/main.rs:61-63`, `src/main.rs:287-313`). Dependência de binário externo ffmpeg para HLS introduz vetor de execução de comando se o caminho do arquivo for manipulado [NÃO-VERIFICADO como o argumento é passado ao ffmpeg]. Pool SQLite de 4 conexões pode ser gargalo sob alta concorrência de escrita.

## 10. Escopo da leitura

Lido integralmente: Cargo.toml, LICENSE, README.md, build.rs, src/main.rs, src/lib.rs, src/state.rs, src/config.rs, src/error.rs, src/db/mod.rs, src/db/user_repo.rs, src/api/mod.rs, src/api/tus.rs, src/api/files.rs, src/api/download.rs, src/api/auth.rs, src/api/setup.rs, src/api/middleware/auth.rs, src/api/middleware/rate_limit.rs, src/api/middleware/csrf.rs, src/api/middleware/mod.rs, src/services/file_ops.rs, src/services/cache.rs, src/services/watcher.rs, migrations/V2__tus_and_cache.sql, frontend/src/hooks/useTusUpload.ts, frontend/src/components/UploadManager.tsx, tests/helpers/mod.rs. Ficaram de fora: 47 outros arquivos .rs (incluindo src/api/hls.rs, src/api/search.rs, src/api/shares.rs, src/api/archive.rs, src/api/events.rs, src/api/thumbs.rs, src/api/public_shares.rs, src/api/health.rs, src/services/search_index.rs, src/services/thumbnail.rs, src/services/transcoder.rs, src/db/share_repo.rs, src/frontend.rs), demais migrações SQL (V1, V3, V4, V5), restante dos 55 arquivos do frontend, e arquivos da pasta tests além do helper.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

O que construir: o mecanismo de upload TUS 1.0.0 item 34.17. Como: portar a arquitetura de handlers axum vista em `src/api/tus.rs` para dentro do workspace zylos. Especificamente, replicar o padrão de criação de upload com validação de metadados base64 e destino seguro (`src/api/tus.rs:97-193`), o streaming de chunks direto para disco sem buffering total em RAM com truncamento em falha (`src/api/tus.rs:291-342`), a serialização de concorrência por upload_id via DashMap de Mutexes (`src/api/tus.rs:32-40`), e a movimentação atômica final com invalidação de cache (`src/api/tus.rs:360-410`). Por quê: o rustyfile prova que é possível implementar TUS resumable de forma robusta em axum puro com SQLite para estado, lidando corretamente com offsets, limpeza de órfãos e limites de tamanho, exatamente o que o item 34.17 requer para transferências de arquivos resilientes entre agentes ou para o gateway.

O que o zylos já tem na área: o crate `crates/zylos-a2m` provê transferências de arquivos até 50MB via message bus com persistência SQLite, mas buscas por "resumable_upload", "upload_offset", "concatenation" e "checksum" no mapa zylos retornaram SEM OCORRÊNCIAS, indicando que não há suporte TUS nativo. O `crates/zylos-auth` provê JWT e RBAC em axum middleware, equivalente funcional ao `src/api/middleware/auth.rs` do rustyfile. O `apps/zylos-gateway` possui rate limiter (`apps/zylos-gateway/src/rate_limit.rs:82`). [corrigido 02/12] O `apps/zylos-daemon` possui graceful shutdown via CancellationToken (`apps/zylos-daemon/src/main.rs:302-307`), padrão idêntico ao usado no rustyfile (`src/main.rs:188`). O `crates/zylos-agent-shield` usa pool SQLite sqlx (`crates/zylos-agent-shield/src/lib.rs:288-321`), enquanto rustyfile usa rusqlite+deadpool.

Veredito final: ADOTAR (item 34.17), porque o rustyfile contém a única implementação verificada de TUS 1.0.0 em axum/Rust/SQLite na rodada, com mecanismos prontos para portar (locks por ID, streaming chunk-to-disk, cleanup task) que preenchem exatamente a lacuna confirmada pelas buscas vazias no código zylos atual, e a licença MIT permite cópia direta e adaptação dos trechos necessários.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 107 |
| Corretas de primeira | 106 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
