> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# ai-openshell/openshell — relatório espectro

## Veredito (uma frase)
O repositório é duas coisas distintas no código entregue: uma plataforma NVIDIA em Rust para sandboxes isolados com gateway e autenticação OIDC/mTLS (crates `openshell-*`), e um subsistema Python de triagem de issues por agente LLM (`.agents/agents/labeler/`) — o rascunho só cobriu o segundo e errou ao dizer que os crates Rust "não aparecem"; agora os dois lados estão lidos e avaliados.

## O que o repositório faz de verdade (lido no código)
- Resolve a identidade de um processo Linux via procfs: caminho canônico do executável, digest SHA-256 do binário vivo e cadeia de ancestrais, com cache de digests e limites de leitura (`CMDLINE_READ_LIMIT` de 128 KiB) — `crates/openshell-binary-identity/src/lib.rs` (`ProcfsIdentityResolver`, `resolve`, `resolve_open_executable`)
- O resolutor tem dois escopos de ancestralia: namespace de PID aninhado ou árvore de processos confiável da carga, e não funciona fora do Linux (erro explícito `ResolveError::Failed`) — `crates/openshell-binary-identity/src/lib.rs` (`for_pid_namespace`, `for_process_tree`, `resolve`)
- Hora de início do processo convertida de ticks de `/proc/<pid>/stat` para epoch em ms, com taxa de ticks resolvida por `sysconf(_SC_CLK_TCK)` e degradação à constante ABI 100 (comentário cita o bug #6069 em RHEL 9) — `crates/openshell-binary-identity/src/lib.rs` (`start_time_ms`, `clock_ticks_per_second`, `PROCFS_CLOCK_TICKS_PER_SECOND`)
- A CLI gera um pacote PKI completo (CA, certificado de servidor com SANs para Docker/Podman/Kubernetes, certificado de cliente e chave Ed25519 para JWT por sandbox com `kid`) — `crates/openshell-bootstrap/src/pki.rs` (`generate_pki`, `PkiBundle`, `DEFAULT_SERVER_SANS`)
- Autenticação do CLI suporta três modos por gateway (`mtls`, `cloudflare_jwt`, `oidc`), com renovação automática do token OIDC perto do vencimento via `block_in_place` — `crates/openshell-cli/src/main.rs` (`apply_auth`, `apply_auth_with_status`)
- Fluxo OIDC implementa Authorization Code + PKCE (navegador), Device Grant (sem tela) e Client Credentials (CI), com verificação de que o `issuer` do documento de descoberta bate com o configurado (defesa contra SSRF/misdirection) — `crates/openshell-cli/src/oidc_auth.rs` (`oidc_browser_auth_flow`, `discover`)
- Callback de login em localhost é defensivo: código de confirmação de 7 caracteres sem caracteres ambíguos, gerado por dois hashers independentes misturados, que vincula a sessão do navegador à do CLI contra ataques de redirecionamento de porta — `crates/openshell-cli/src/auth.rs` (`generate_confirmation_code`, `browser_auth_flow`)
- O listener de callback pode fixar porta e endereço por variável de ambiente para funcionar dentro de contêineres, mas liga em `0.0.0.0` só sob pedido explícito, nunca por padrão — `crates/openshell-cli/src/callback.rs` (`bind_callback_listener`, `CALLBACK_BIND_ADDRESS_ENV`, `callback_target`)
- Metadados de gateway têm duas camadas de registro (usuário e sistema, instalador) com sombreamento do usuário sobre o sistema e resolução de alias SSH via `ssh -G` — `crates/openshell-bootstrap/src/metadata.rs` (`GatewayMetadata`, `resolve_gateway_metadata_path`, `resolve_ssh_hostname`)
- Resolução de endpoint normaliza URL (caixa do host, barra final, userinfo, IPv6) e aceita `--gateway-endpoint` direto, variável `OPENSHELL_GATEWAY` ou gateway ativo salvo, nessa ordem — `crates/openshell-cli/src/main.rs` (`normalize_gateway_endpoint`, `resolve_gateway`)
- Cor do terminal resolvida por fluxo (stdout e stderr separadamente), com precedência `--color` → `NO_COLOR` → `FORCE_COLOR` → detecção de terminal, e override global de `console`, `indicatif`, `dialoguer` e `miette` — `crates/openshell-cli/src/color.rs` (`init`, `resolve`, `painted_enabled`)
- No subsistema Python, `run.py` orquestra em fases (prepare → classify → expand → preview → apply) com orçamento em centavos, teto de 1 a 8 rodadas e diretório de artefatos novo com permissão `0o700` — `.agents/agents/labeler/run.py` (`run`)
- O classificador roda com instruções confiáveis vindas só de arquivos do checkout; a mensagem do usuário é tratada como evidência não confiável — `run.py` (`instructions`), `bin/classifier.py` (`CLASSIFIER_BOUNDARY`, `session_request`, conforme rascunho; o arquivo consta na árvore)
- Expansão de evidência limitada: 1 a 16 IDs por pedido, repetição sem progresso falha, pacote de entrada com teto de 2 MiB (`MAX_INPUT_BYTES`); o `evidence_index` entregue não inclui `content` — `run.py` (`evidence_payload`, laço de rodadas)
- Todo rótulo proposto precisa citar evidência inspecionada e substantiva; fechamento por stale-bot não conta como resolução; invocação só de humano com permissão `write/maintain/admin` — `bin/policy.py` (`validate_result`), `bin/evidence.py` (`preflight`, `_closure_evidence`), `bin/events.py` (`select_invocation`), conforme rascunho e estrutura de arquivos/testes

Nota de triagem: os módulos do subsistema Python (`bin/classifier.py`, `bin/evidence.py`, `bin/checkpoint.py`, `bin/github.py`, `bin/policy.py`, `bin/acceptance.py`, `bin/events.py`, `bin/reconciliation.py`) existem na árvore com testes dedicados, mas só `run.py` foi entregue em texto; as afirmações sobre esses arquivos foram mantidas do rascunho onde coerentes e marcadas como não verificadas no texto completo.

## Mecanismos que valem para o zylos
1. **Identidade de binário por digest + ancestralia com escopo** (`crates/openshell-binary-identity/src/lib.rs`, `ProcfsIdentityResolver`): o processo que fez uma conexão é identificado por caminho canônico, hash do executável aberto e cadeia de ancestrais limitada a um namespace ou árvore confiável, com cache de digest e snapshots validados antes de entrar no cache. Importa para o zylos: os recibos (35.1) e o livro de evidências (14.4) podem provar *qual binário* executou uma ação, e o sandbox do F17 pode atar identidade a conexão mediada.
2. **Pacote de evidências com teto e índice por digest** (`run.py`, `evidence_payload`; `bin/evidence.py`, `expand_evidence`): o conteúdo dado ao modelo é fatiado, limitado (2 MiB), indexado por identidade, e derivados só valem se o pai existe com o mesmo digest. Importa para o zylos: respostas e recibos citáveis e reprodutíveis (14.4/14.5).
3. **Código de confirmação no login por navegador** (`crates/openshell-cli/src/auth.rs`, `generate_confirmation_code`): um código curto legível vincula o callback local à sessão do navegador, evitando que outro processo local redirecione a porta e capture o token. Importa para o zylos: o desktop Tauri e o deep link `zylos://` (19.x, 32.12) fazem login parecido.
4. **Callback ligável dentro de contêiner com endereço explícito** (`crates/openshell-cli/src/callback.rs`, `bind_callback_listener`): fixação de porta/bind por variável, wildcard nunca padrão. Importa para o zylos: o CLI do zylos em devcontainer/WSL (17.6) terá o mesmo problema.
5. **Descoberta OIDC com verificação de issuer** (`crates/openshell-cli/src/oidc_auth.rs`, `discover`): o documento `.well-known` só vale se o `issuer` dele bate com o configurado. Importa para o zylos: 28.5 (descoberta automática de provedores) deve aplicar a mesma checagem.
6. **Cor por fluxo com override global das bibliotecas** (`crates/openshell-cli/src/color.rs`, `init`): decisão por stream, não por processo, para pipes limpos. Importa para o zylos: o CLI (37.20) precisa de comportamento idêntico.
7. **Instruções confiáveis separadas de conteúdo não confiável** (`run.py`, `instructions`): só checkout alimenta as instruções. Confirma o 32.1; não é peça nova.

## O que já existe no plano do zylos
- Sandbox/containers e egress: F17 (17.1–17.12), 14.3, 32.5 — cobre o lado de execução da plataforma Rust.
- Cofre de credenciais por tenant: 16.5, 16.6 — cobre o credential issuer citado na triagem.
- Integridade por hash: 32.9 e 35.4 (SHA-256 + Ed25519, anti-replay) — cobrem a ideia de identidade por digest do crate de identidade binária no que toca plugins/skills; falta o uso em *processo vivo* (item novo abaixo).
- Idempotência com resultado desconhecido: 32.4 — cobre o `uncertain_write` por inteiro; não duplicar.
- Conteúdo não confiável com nonce: 32.1 — cobre o boundary prompt.
- Livro de evidências e verificação: 14.4, 14.5, 14.10 — cobrem o espírito do checkpoint; falta o formato canônico.
- Recibos de execução: 35.1 — já pede recibo por execução; falta o fingerprint canônico do material citado.
- OAuth/login de provedor: 28.1 e 27.16 (cliente MCP com OAuth) tangem o fluxo OIDC; nenhuma cobre o código de confirmação do callback local.
- CLI e cor: 37.20 não menciona resolução de cor por fluxo.

## O que construir no zylos (como e por quê)
1. **Identidade de processo vivo nos recibos**: um módulo `crates/zylos-processo-identidade/` (ou extensão do `zylos-sandbox`) que, no Linux, resolva caminho canônico + digest SHA-256 do executável aberto + cadeia de ancestrais do processo que executou uma ferramenta, e grave isso no recibo do 35.1. Passos: (a) leitura de `/proc/<pid>/exe`, `/proc/<pid>/stat` com `sysconf(_SC_CLK_TCK)`; (b) cache de digest por (device, inode); (c) escopo de ancestralia limitado à árvore do daemon (sem subir além do `zylos-gateway`). Riscos: TOCTOU entre observação e hash (mitigar: hash do fd aberto, como o original); custo em execução frequente (mitigar: cache). No Windows (primeira classe no zylos), equivalente via `ProcessImageFileName`/Job Object do 32.5 — escopo menor.
2. **Recibo de login local com código de confirmação**: no fluxo de login do desktop/CLI (F19, 32.12), gerar código curto legível (sem caracteres ambíguos) que o usuário confere antes de conectar, e o callback só aceita POST com esse código. Crate `zylos-login` ou módulo do gateway. Risco pequeno; passo único.
3. **Fingerprint canônico de evidência nos recibos**: serializador canônico (JSON com chaves ordenadas, sem floats, `allow_nan=false`) sobre o material citado, acoplado ao 14.4/14.5/14.10 e ao recibo do 35.1; citações no formato `texto:(pai):(sha256):(inicio):(fim)` só valem se o pai existe com o mesmo digest. Testes de propriedade com `proptest` (26.3). Risco: custo de hashing em volume; drift pós-edição (citação vale no momento da leitura, como no original).
4. **Cliente OIDC com verificação de issuer e callback por fluxo**: no 28.5 e no login de provedores, exigir que o `issuer` descoberto bata com o configurado e resolver cor por stream no CLI (37.20). Passos pequenos dentro dos itens existentes, sem fase nova.

## Itens propostos
| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.58 | P1 | 3 d | Recibos e respostas citam fatos por digest com fingerprint canônico, verificáveis de fora | Verificador independente (14.10) reconfirma o fingerprint de 100 recibos gravados |
| F39.59 | P1 | 2 d | Recibo prova qual binário (caminho + SHA-256) executou cada ação no Linux | Recibo gerado por execução contém digest que bate com o hash do binário do sandbox; teste com binário trocado no meio falha |
| F39.60 | P2 | 1 d | Login no desktop/CLI não pode ser sequestrado por outro processo local | Teste automatizado: callback sem o código de confirmação é recusado; com código, aceito |

(A verificação de issuer OIDC e a cor por fluxo entram como passos nos itens existentes 28.5 e 37.20; sem item novo.)

## Licença e riscos de reaproveitamento
Apache-2.0 (cabeçalhos NVIDIA), uso e adaptação permitidos com atribuição no `NOTICE`. A parte Rust é reaproveitável de verdade — `ProcfsIdentityResolver` é Linux-only por desenho e o zylos precisa da variante Windows, que não existe no original. O subsistema Python transfere só desenho. Risco: os módulos Python citados pelo rascunho (`bin/checkpoint.py`, `bin/github.py` etc.) existem na árvore mas não foram entregues em texto; afirmações sobre eles foram mantidas com base no rascunho e devem ser refeitas se o original mudar.

## Recomendação (uma linha)
Aproveite o lado Rust (identidade de processo por digest e callback de login com código de confirmação) diretamente, além do padrão de evidência canônica já apontado — F39.58, F39.59, F39.60.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS

- As âncoras nos arquivos entregues conferem: `CMDLINE_READ_LIMIT` 128 KiB, escopos `for_pid_namespace`/`for_process_tree`, erro Linux-only, `start_time_ms` com `sysconf(_SC_CLK_TCK)` e bug #6069 existem em `openshell-binary-identity/src/lib.rs` como descrito.
- `generate_confirmation_code` (7 caracteres, sem 0/O/1/I, dois hashers), `bind_callback_listener` com wildcard nunca padrão, verificação de `issuer` em `discover` e precedência de cor por stream (`--color` → `NO_COLOR` → `FORCE_COLOR` → terminal) batem com `auth.rs`, `callback.rs`, `oidc_auth.rs` e `color.rs`.
- `run.py` confirma as fases, orçamento em centavos, teto de 1–8 rodadas, diretório `0o700`, `MAX_INPUT_BYTES` 2 MiB, `evidence_index` sem `content` e expansão de 1–16 IDs.
- Ressalva: as afirmações sobre `bin/classifier.py` (`CLASSIFIER_BOUNDARY`), `bin/policy.py`, `bin/evidence.py`, `bin/events.py` etc. não são verificáveis — os arquivos constam na árvore mas não foram entregues em texto; o relatório marca isso, mas as prioridades P1 de F39.58 dependem parcialmente de material não lido.
- Nenhum dos itens propostos (F39.58–62) duplica o índice: 32.9/35.4, 14.4/14.5/14.10 e 28.1/27.16 são corretamente citados como cobertura parcial, e as lacunas apontadas (identidade de processo vivo, fingerprint canônico, código de confirmação) não têm item próprio no plano.
- Prioridades parecem proporcionais (P1 para recibos/identidade, P2 para login local); sem exagero detectado.
- A meta-afirmação de que "o rascunho errou ao dizer que os crates Rust não aparecem" é não verificável contra o material fornecido.

## Conferência automática das âncoras

18 caminhos citados; todos encontrados na árvore do repositório. 56 símbolos citados; não achados nos arquivos lidos: `CLASSIFIER_BOUNDARY`, `validate_result`, `preflight`, `_closure_evidence`, `select_invocation`, `uncertain_write`.
