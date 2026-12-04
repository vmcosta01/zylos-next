> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# agentgateway/agentgateway — relatório espectro

## Veredito (uma frase)
O corte de código comprova o protocolo externo de política MCP (Pass/Mutate/Deny por método), um CRD de política com cerca de vinte validações declarativas, catálogo de custo de modelos e um IdP de teste — tudo num controlador Kubernetes em Go que o zylos não deve portar, mas cujos desenhos alimentam itens novos (F39) na camada Rust do zylos.

## O que o repositório faz de verdade (lido no código)

1. **Protocolo gRPC de política na camada de método MCP**: o serviço `ExtMcp` expõe `CheckRequest` e `CheckResponse`; comentário do código: "Modeled on Envoy ext_authz, but at the MCP method layer", cobrindo gating e mutação (`api/ext_mcp_grpc.pb.go`, `ExtMcpServer`).
2. **Resultado Pass/Mutated/Error por requisição MCP**: `McpRequestResult` é um oneof com `Pass`, `Mutated` (substitui os `params` JSON-RPC antes de encaminhar; o gateway "does not re-run other RBAC on the mutated request") e `Error` com códigos `UNKNOWN`, `PERMISSION_DENIED`, `RESOURCE_EXHAUSTED`, `INVALID` (`api/ext_mcp.pb.go`, `McpRequestResult` e `AuthorizationError_Code`).
3. **Metadados avaliados em CEL**: `McpRequest.MetadataContext` é "CEL-evaluated context from gateway config"; `McpRequestResult.Metadata` é uma bolsa exposta ao CEL como `extMcp.<key>`, legível por filtros posteriores (ex.: `transformation`) e "merged with later processors' metadata" (`api/ext_mcp.pb.go`, `McpRequestResult`).
4. **Fã-out MCP multi-backend**: `McpRequest.ServiceNames` documenta exatamente uma entrada para métodos de alvo único (`tools/call`) e uma por backend para fã-out (`*/list`) (`api/ext_mcp.pb.go`, `McpRequest`).
5. **Filtro de cabeçalhos na borda e mutação**: `McpRequest.Headers` chega "after gateway-side allow/deny filtering"; `HeaderMutation` é honrado em Pass/Mutated, ignorado em Error e para upstreams stdio (`api/ext_mcp.pb.go`, `McpRequestResult.HeaderMutation`).
6. **Verificação também na resposta**: além de `CheckRequest`, há `CheckResponse` com `McpResponse` e `McpResponseResult` — erros de upstream pulam o gancho ("Errors skip this hook") (`api/ext_mcp_grpc.pb.go`, `ExtMcpServer`; `api/ext_mcp.pb.go`, `McpResponse`).
7. **CRD de política com cerca de vinte validações CEL**: `AgentgatewayPolicySpec` traz regras `XValidation` — `backend.mcp` não pode mirar `Service` nem `sectionName`, `frontend` só mira `Gateway`, `traffic.phase=PreRouting` só em Gateway/ListenerSet, porta de `Service` entre 1 e 65535 etc. (`controller/api/v1alpha1/agentgateway/agentgateway_policy_types.go`, `AgentgatewayPolicySpec`).
8. **Política em três planos**: o spec separa `traffic`, `frontend` e `backend` (com `backend.mcp`, `backend.ai`, `backend.sessionAffinity`), com regras próprias de anexação por plano (`controller/api/v1alpha1/agentgateway/agentgateway_policy_types.go`, `AgentgatewayPolicySpec`).
9. **Status de política estilo Gateway API**: `AgentgatewayPolicy.Status` é `gwv1.PolicyStatus`, com colunas kubebuilder `Accepted` e `Attached` (`controller/api/v1alpha1/agentgateway/agentgateway_policy_types.go`, `AgentgatewayPolicy`).
10. **Gerador de CRDs com marcadores customizados**: `controller/hack/crdgen/main.go` registra `AtLeastOneFieldSet`, `IfThenOnlyFields`, `ConditionalPolicy`, `OverrideXValidation` e infere campos de marcadores sem valor via reflexão (`controller/hack/crdgen/main.go`, `generateCRDs`, `registerCustomMarkers`).
11. **Dashboards Grafana como código**: `controller/install/dashboards/agentgateway-dashboard.py` constrói painéis com `agentgateway_gen_ai_client_cost_usd_total`, TTFT (`agentgateway_gen_ai_server_time_to_first_token_bucket`), tokens por segundo, latência inter-chunk, chamadas MCP por método/ferramenta e mensagens xDS (`controller/install/dashboards/agentgateway-dashboard.py`, `build_dashboard`).
12. **Catálogo de modelos versionado em arquivo**: `catalog/model-catalog.json` com sobrescritas em `catalog/model-catalog-overrides.yaml` e workflow dedicado `.github/workflows/model-catalog.yml` (presentes na árvore do repositório; conteúdo não exibido neste corte).
13. **IdP falso com JWKS/OIDC para testes**: `controller/hack/testbox/dummy_idp.go` (`startDummyIDP`) serve JWKS por organização (rotas `/org-one/keys` a `/org-four/keys`) e JWKS por discovery em `/.well-known/jwks.json` (handler `handleJWKS`), além de JWTs prontos (`/org-N/jwt`), `/register`, `/authorize`, `/token`, `/token-exchange` e discovery em `/.well-known/oauth-authorization-server`. Certificado e chave são embutidos estáticos (`dummy-idp.cert` e `dummy-idp.key` ao lado do código), não gerados em tempo de execução.
14. **Guardrails plugáveis**: `GuardrailBackend_Bedrock`, `_GoogleModelArmor`, `_AzureContentSafety` e `_OpenAIModeration` são tipos de primeira classe no API gerado (`api/resource_json.gen.go`, `GuardrailBackend_Bedrock`).
15. **Roteador por modelo**: `ModelRouterBackend` é tipo de recurso próprio com marshaler dedicado (`api/resource_json.gen.go`, `ModelRouterBackend`).
16. **Executor de e2e seletivo por grep**: `controller/hack/run-e2e-test.sh` constrói padrões `go test -run` aninhados procurando funções de teste com `git grep` (`controller/hack/run-e2e-test.sh`, `build_test_pattern`).

## Mecanismos que valem para o zylos

- **Portão por método MCP (Pass/Mutate/Deny)** (`api/ext_mcp_grpc.pb.go`, `ExtMcpServer`; `api/ext_mcp.pb.go`, `McpRequestResult`): gancho por chamada JSON-RPC que passa, muta `params` ou nega com código tipado. É o desenho direto do portão por método para o MCP do 27.1, com a ressalva explícita do proto: o gateway não reavalia RBAC sobre o pedido mutado.
- **Bolsa de metadados avaliada em CEL, mesclável entre processadores** (`api/ext_mcp.pb.go`, `McpRequestResult.Metadata`): estado computado no gateway e visível a filtros posteriores. Modelo para o pipeline de regras encadeadas do 32.8.
- **Validações de política como regras declarativas sobre o spec** (`controller/api/v1alpha1/agentgateway/agentgateway_policy_types.go`, `AgentgatewayPolicySpec`): checagens como regras do próprio arquivo, não código espalhado. Insumo de desenho para as validações do 32.8 (política declarativa em arquivo; o plano ainda não fixa o caminho do arquivo), sem depender de Kubernetes.
- **Catálogo de custo de modelos com sobrescritas** (`catalog/model-catalog.json` + `catalog/model-catalog-overrides.yaml`): base mesclável de preços; a métrica `agentgateway_gen_ai_client_cost_usd_total` mostra o consumo do catálogo (`controller/install/dashboards/agentgateway-dashboard.py`, `build_dashboard`). Liga ao 16.7 e ao 35.2.
- **IdP falso JWKS/OIDC embutido** (`controller/hack/testbox/dummy_idp.go`, `startDummyIDP`): rotas de JWKS por organização, `/token`, `/token-exchange`, discovery OAuth. Padrão de suíte de teste para identidade sem serviço externo; serve ao 16.2 e ao 37.16.
- **Métricas LLM com nomes estáveis (semântica gen_ai)** (`controller/install/dashboards/agentgateway-dashboard.py`, `llm_ttft`): TTFT, tokens/s, latência inter-chunk, custo USD. Vale para o rastro do 14.6 e o painel do 23.9.

## O que já existe no plano do zylos

- **Proxy MCP e servidor MCP completo** — 27.1 a 27.6 (núcleo compartilhado, stdio, recursos/prompts, identidade no MCP); não recriar.
- **ACP e A2A** — 27.15–27.28 (ACP como agente e cliente) e 27.17–27.19 (A2A servidor, cliente, ponte AG-UI); não recriar.
- **Governança no laço e portão de egress** — 14.1–14.7 já cobrem o laço por ferramenta e o rastro; o gancho por *método MCP* do ExtMcp é refinamento (F39.34), não duplicação.
- **Cotas e custo por tenant** — 16.7 já pede limite de custo; 35.2 já pede gasto aprovado e contabilizado. O catálogo do agentgateway alimenta esses itens como referência de formato.
- **Política declarativa com testes** — 32.8 já cobre; as validações CEL do CRD são insumo de desenho, sem item novo.
- **Identidade por chamada** — 16.2 (extrator único) e 27.6 (identidade no MCP) já cobrem.
- **Cliente MCP com OAuth** — 37.16 já cobre OAuth, elicitation, recursos e prompts; o IdP falso é suporte de teste (F39.35), não duplicação.
- **Controlador Kubernetes, CRDs, Helm, xDS, dashboards em Go** — fora do escopo do zylos (stack e foco diferentes: desktop/daemon local); nenhum item novo.

## O que construir no zylos (como e por quê)

**F39.34 — Portão por método MCP (Pass/Mutate/Deny) no servidor MCP.** Módulo `crates/zylos-mcp-servidor/src/portao.rs` (novo): trait `PortaoMcp { async fn verificar_pedido(&self, chamada: &ChamadaMcp) -> ResultadoPortao }` com enum `ResultadoPortao { Passar, Mutado(Vec<u8>), Negado(CodigoErro) }`, espelhando `McpRequestResult` (códigos: `PERMISSION_DENIED`, `RESOURCE_EXHAUSTED`, `INVALID`). Contexto de metadados computado antes da avaliação, em bolsa mesclável exposta às regras (modelo do `Metadata` do proto). Passos: extrair método/params, rodar as regras do 32.8, permitir mutação de `params` antes do encaminhamento, registrar no rastro do 14.6. Riscos: mutação pode quebrar o esquema da ferramenta — validar contra o esquema após mutar; o proto avisa que o gateway não reavalia RBAC sobre o pedido mutado — o zylos deve decidir explicitamente (recomendado: reavaliar ou proibir mutação que mude o alvo).

**F39.35 — Catálogo de custo de modelos mesclável.** Arquivo `catalogo/modelos.json` embutido (`include_str!`) + sobrescrita do usuário em `ZYLOS_DADOS/catalogo-overrides.json`; módulo `crates/zylos-ferramentas/src/catalogo_modelos.rs` (novo) com mescla por chave `provedor/modelo`, alimentando custo no rastro (14.5), cotas (16.7) e gasto aprovado (35.2). Riscos: preços mudam rápido — guardar data de coleta no arquivo; aceitar `custo: null` para modelos grátis/locais do 28A.

**F39.36 — IdP falso JWKS/OIDC para testes.** Módulo de teste `crates/zylos-gateway/tests/idp_falso.rs` com rotas de JWKS, `/token`, `/token-exchange` e discovery, ao estilo do `dummy_idp.go` (que usa chaves embutidas estáticas; no zylos, gerar chaves Ed25519 no início do teste dá cobertura extra de rotação). Serve ao 16.2 e ao 37.16. Risco baixo; só código de teste.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.34 Portão Pass/Mutate/Deny por método MCP | P1 | 3 d | Ferramentas MCP podem ser liberadas só para leitura (`tools/list`), reescritas ou negadas por regra, sem bloquear tudo | Teste: `tools/call` de ferramenta bloqueada volta `PERMISSION_DENIED`; regra de mutação altera `params` visíveis no rastro; pedido mutado que muda de ferramenta é reavaliado |
| F39.35 Catálogo de custo de modelos mesclável | P1 | 2 d | Custo por execução aparece no livro de evidências e nas cotas mesmo com provedores novos, sem mudar código | Teste: override em `catalogo-overrides.json` muda o custo calculado de uma execução fixa |
| F39.36 IdP falso JWKS/OIDC para testes | P2 | 1 d | Mais confiança na identidade por tenant sem depender de serviço externo | Teste de integração sobe o IdP, emite JWT, o gateway aceita via JWKS e rejeita chave errada |

## Licença e riscos de reaproveitamento

Licença Apache-2.0: uso e derivação permitidos com atribuição; copiar trechos é seguro mantendo o aviso de licença. Riscos: (1) o miolo Rust do gateway (proxy MCP/A2A/LLM, HBONE, CEL) **não veio neste corte de código** — este corte mostra protos gerados e o controlador Go; qualquer fato sobre o núcleo Rust precisa ser conferido antes de implementar; (2) o que o corte comprova é majoritariamente o lado Kubernetes/Go, que não deve ser portado; (3) copiar desenho (ExtMcp Pass/Mutate/Deny, bolsa de metadados, catálogo com overrides, IdP de teste), não código Go.

## Recomendação (uma linha)

Aprovar F39.34 e F39.35 como refinamentos das fases F14/F16/F27/F35, usar o desenho do ExtMcp e do catálogo como referência e ignorar todo o lado Kubernetes do repositório.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras do ExtMcp conferidas: `CheckRequest`/`CheckResponse`, comentário "Modeled on Envoy ext_authz, but at the MCP method layer", oneof `Pass`/`Mutated`/`Error` e códigos `PERMISSION_DENIED`/`RESOURCE_EXHAUSTED`/`INVALID` existem em `api/ext_mcp_grpc.pb.go` e `api/ext_mcp.pb.go` como relatado.
- A ressalva do proto ("does not re-run other RBAC on the mutated request") está correta e foi citada com fidelidade, inclusive refletida no risco do F39.34.
- Metadados CEL (`extMcp.<key>`, "merged with later processors' metadata"), headers pós allow/deny, `HeaderMutation` ignorado em Error/stdio e "Errors skip this hook" na resposta: todos confirmados nos comentários do proto.
- CRD: `AgentgatewayPolicySpec` tem ~19 regras `XValidation` nas exatas linhas citadas (Service/sectionName, frontend só Gateway, PreRouting só Gateway/ListenerSet, porta 1–65535); "cerca de vinte" é honesto.
- `catalog/model-catalog.json`, `model-catalog-overrides.yaml` e `.github/workflows/model-catalog.yml` existem na árvore; o relatório marca corretamente o conteúdo como "não exibido neste corte" — não afirma nada sem base.
- `dummy_idp.go`: JWKS por organização (`/org-one/keys` a `/org-four/keys`), `handleJWKS`, `/token-exchange`, discovery e cert/chave embutidos via `//go:embed` — tudo confere.
- Métricas do dashboard (`agentgateway_gen_ai_client_cost_usd_total`, TTFT, tokens/s, inter-chunk, MCP por método, xDS) e `build_test_pattern` com `git grep` confirmados nos arquivos citados.
- Não há duplicação com o plano: o relatório próprio exclui MCP/ACP/A2A (27.x), cotas (16.7), política declarativa (32.8) e controlador Kubernetes; F39.34–38 são posicionados como refinamento/suporte, com justificativa explícita por item.
- Ressalva 1: a numeração "F39.34/37/38" pressupõe itens F39.37–F39.38 que não constam do índice fornecido; só se sabe que "itens novos começam em F39" — a numeração não é verificável contra o índice.
- Ressalva 2: prioridade P1 do F39.35 (catálogo de custo) é discutível, pois 16.7 e 35.2 já pedem custo/contabilização; o valor novo é só o formato mesclável — poderia ser P2.
- Ressalva 3: o relatório reconhece (corretamente) que o núcleo Rust do gateway não veio no corte; qualquer inferência sobre o runtime deve ser tratada como hipótese até nova verificação.

## Conferência automática das âncoras

12 caminhos citados; não encontrados na árvore: `/.well-known/jwks.json`. 58 símbolos citados; todos achados nos arquivos lidos.
