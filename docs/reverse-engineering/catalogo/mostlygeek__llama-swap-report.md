> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# mostlygeek/llama-swap — relatório espectro

## Veredito (uma frase)

Projeto Go maduro de gateway que troca backends de inferência sob demanda, e o trecho mostrado comprova com qualidade real `kubeswap`, `fake-model`, `vllm-wrapper`, `perftool`, `docbot` e `changelog`, mas os fatos sobre `internal/router`, `internal/server` e evictions por VRAM NÃO puderam ser verificados, porque esses arquivos não vieram no código exibido.

## O que o repositório faz de verdade (lido no código)

1. **kubeswap é um wrapper de ciclo de vida para Kubernetes**: o `cmd` de um modelo lança `kubeswap serve`, que cria ou adota um Deployment + Service; o `cmdStop` roda `kubeswap delete`, e um `serve` em execução observa a deleção e sai sozinho — âncora `cmd/kubeswap/main.go`, `main` (comentário do pacote) e `usage`.
2. **Subcomandos completos**: `serve`, `start` (pré-aquecer sem proxy), `delete`, `gc`, `status`, `logs`, `version` — âncora `cmd/kubeswap/main.go`, `main`.
3. **Adoção com verificação de propriedade**: todo objeto criado carrega a anotação `llama-swap.io/model-id` com o ID ORIGINAL do modelo; `verifyOwnership` impede que dois modelos colidam ao adotar ou destruir backend alheio, com fallback para o label sanitizado em objetos antigos — âncora `cmd/kubeswap/serve.go`, `verifyOwnership`.
4. **Substituição estrita sob drift**: com `--strict`, deployment cuja spec divergiu é deletado e o código espera o objeto sumir de verdade antes de recriar (`waitForDeploymentGone`), porque um Create imediato pode falhar com AlreadyExists e o nome se perder — âncora `cmd/kubeswap/serve.go`, `waitForDeploymentGone` e `ensureResources`.
5. **Adoção de Service com update no lugar**: se o Service driftou (seletor/portas), o código faz Update em vez de replace, preservando ClusterIP, UID e anotações para consumidores que fixam o endereço — âncora `cmd/kubeswap/serve.go`, `ensureResources`.
6. **PVC adotado é validado antes de subir**: PVC read-only montado read-write falha no `ensure` com mensagem clara, não no pod preso em ContainerCreating; host path solta WARNING explícito — âncora `cmd/kubeswap/serve.go`, `createMissing` e `pvcAllowsReadWrite`.
7. **Timeouts everywhere**: `apiCallTimeout` (30 s, variável para testes), `strictReplaceTimeout` (5 min), `ensureTimeout` (10 min), `createRetryInterval` com `maxCreateAttempts = 20`; o comentário explica que `rest.Config` não tem timeout padrão — âncora `cmd/kubeswap/serve.go`, `apiCallTimeout`.
8. **Validação no parse, não no render**: env vars, labels, annotations, GPUs e resource claims são validados com as regras do próprio API server (`IsEnvVarName`, `IsLabelKey`, DNS-1123) na hora do flag — âncora `cmd/kubeswap/main.go`, `parseGPUs` (também `parseEnvVars`, `parseKeyValues`, `parseAnnotations`).
9. **fake-model é um backend simulado determinístico**: flags controlam tokens, TPS, tokens em cache, TPS de prefill, decoding especulativo e tempo de carga; o bloco `timings` estilo llama-server é a fonte autoritativa de métricas — âncora `cmd/fake-model/main.go`, `timingsBlock`.
10. **Consistência interna das métricas simuladas**: `resolve` calcula prefill/decode derivados, e o tempo total observado = prefill + decode, então duração e rates batem como num backend real; enquanto carrega, o endpoint de saúde responde 503 — âncoras `cmd/fake-model/main.go`, `resolve` e `healthHandler`.
11. **Streaming com SSE correto e sensível a desconexão**: `sleepFor` interrompe os estágios simulados quando o cliente desconecta; o streaming manda delta de role, espera o prefill (time-to-first-token) e usa flusher — âncora `cmd/fake-model/main.go`, `sleepFor` e `chatHandler`.
12. **vllm-wrapper gerencia sleep/wake do vLLM**: `serve` garante o daemon acordado e saudável (wake idempotente + `waitForHealthyWithPath` com timeout), depois faz reverse proxy; ao receber SIGTERM, manda POST `/sleep` (nível 1) e só então encerra — âncora `cmd/vllm-wrapper/main.go`, `serveCmd` e `sleepVLLM`.
13. **Proxy do wrapper desliga buffering de SSE**: `ModifyResponse` seta `X-Accel-Buffering: no` para `text/event-stream` e deixa os headers CORS do upstream intactos (o llama-swap tira na frente; issue #85) — âncora `cmd/vllm-wrapper/main.go`, `serveCmd`.
14. **perftool roda os monitores de desempenho fora do gateway**: auto-detecção com poda de monitores desnecessários, snapshot agrupado por dispositivo (sistema/CPU/rede/GPU) em ordem estável, e `-config` exclusivo com as outras flags — âncora `cmd/perftool/main.go`, `run` e `printMetrics`.
15. **Changelog embutido e consultável por API**: `go:embed v*.md` com `Get`/`Versions`/`Latest`; a árvore mostra 79 arquivos (v200 a v278) — âncora `changelog/changelog.go`, `Get`. (Nota: o comentário do pacote cita "v271" e está defasado em relação aos arquivos.)
16. **docbot serve a documentação como MCP sobre HTTP**: ferramentas `docs__*` e `code__*` (com arquivo de código gerado no build); `filterPrompt` remove do prompt do agente toda regra que cita ferramenta não servida e renumera a lista — âncora `docbot/docbot.go`, `filterPrompt`.

## Mecanismos que valem para o zylos

- **Verificação de propriedade antes de tocar objetos** — âncora `cmd/kubeswap/serve.go`, `verifyOwnership`. O que é: só destrói ou adota o que carrega a anotação do modelo correto (ID original, não nome sanitizado), com fallback documentado. Por quê importa: evita que dois modelos (ou dois tenants, no zylos) derrubem backend alheio por colisão de nome sanitizado — padrão direto para o F16.
- **Espera até o recurso estar realmente gone antes de recriar** — âncora `cmd/kubeswap/serve.go`, `waitForDeploymentGone`. O que é: o replace só acontece depois que o objeto antigo desaparece de verdade, não quando o Delete foi aceito. Por quê importa: para troca de modelos locais por VRAM, saber quando o recurso foi liberado evita falha de "AlreadyExists" e nomes perdidos.
- **Timeouts explícitos em toda chamada externa** — âncora `cmd/kubeswap/serve.go`, `apiCallTimeout`. O que é: nenhuma chamada a API externa sem budget, porque a biblioteca cliente não traz timeout; budgets de nível de operação (`ensureTimeout`) além do por-chamada. Por quê importa: lição direta para os clientes HTTP do zylos.
- **Wrapper sleep/wake em volta de um daemon local** — âncora `cmd/vllm-wrapper/main.go`, `serveCmd`. O que é: um proxy que garante o daemon vivo e saudável (wake idempotente, espera de saúde com timeout) e o adormece no encerramento, liberando GPU sem matar o processo. Por quê importa: é exatamente a forma que um executor do F28A precisa para Ollama/vLLM/llama.cpp com unload por API, quando existir.
- **Simulador determinístico de backend para benchmark** — âncora `cmd/fake-model/main.go`, `timingsBlock`. O que é: chat completions falso com prefill/decode/cache/decoding especulativo/tempo de carga configuráveis, saúde coerente com o estado de load e SSE que respeita desconexão. Por quê importa: permite testar o gateway do zylos (métricas, timeouts, troca) sem GPU e de forma reproduzível.
- **Validação no parse, não no render** — âncora `cmd/kubeswap/main.go`, `parseGPUs`. O que é: regras do sistema alvo aplicadas na entrada, com erro claro, em vez de falhar tarde. Por quê importa: o zylos tem muitos arquivos de configuração (bot, política, gatilhos) que hoje falham tarde.

## O que já existe no plano do zylos

- Simulador/backend falso para teste determinístico: tangencia `26.7` (refazer benchmarks) e `34.2` (testes de regressão herméticos com fixtures), mas nenhum item cobre um backend OpenAI falso com timings configuráveis e tempo de carga.
- Timeout em chamadas externas: parcialmente em `28.7` (ferramenta HTTP do gateway) e `14.3` (egress), para o caso de ferramentas; não para clientes de infraestrutura interna.
- Isolamento e propriedade por tenant: `16.3` e `35.6` cobrem filtros de dados; o padrão de "anotação de propriedade antes de destruir objeto" é complemento, não duplicata.
- Provedores locais: `28.5` (descoberta), `28.6` (línguas compatíveis: vLLM, llama.cpp), `34.17b` (sugerir modelo que cabe no hardware, F28A). **Nenhum item cobre ciclo de vida carregando/pronto/adormecido nem troca sob demanda; a eviction por VRAM prometida na triagem não está comprovada no código mostrado.**
- Benchmarks documentados: `26.7`.

## O que construir no zylos (como e por quê)

- **Backend simulado** (`crates/zylos-teste/modelo_falso.rs`): pequeno servidor OpenAI fake com SSE, timings configuráveis (prefill/decode/cache/draft), tempo de carga e saúde 503 durante o load; usar nos testes do gateway e no benchmark do 26.7. Risco: baixo; é a peça mais barata e mais reutilizável.
- **Trait de ciclo de vida de backends locais** (`crates/zylos-provedores/ciclo.rs`): start/stop/status por provedor, com estado "carregando" distinto de "pronto" (orçamento de startup, como o `waitTimeout` do wrapper) e confirmação de recurso liberado antes de responder ao stop (padrão `waitForDeploymentGone`). Implementar primeiro para runtimes com API de sleep/wake (vLLM-style). Risco: Ollama e llama.cpp não expõem unload uniforme; começar só com o que tem API.
- **Registro de propriedade antes de destruir** (nos executores do F17 e no provedor local): toda entidade criada pelo zylos (processo, container, arquivo de trabalho) carrega marcador com ID original + quem criou; nunca tocar objeto sem marcador reconhecido. Risco: baixo; é disciplina, não tecnologia.

(A eviction por VRAM e o `--dry-run` do rascunho foram retirados: o código mostrado não contém router nem lógica de eviction — só a descrição do projeto sugere que ela existe.)

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.29 | P1 | 2 d | Testes do gateway rodam sem GPU e são reproduzíveis em qualquer máquina | Suite do gateway passa com o simulador; tempos de prefill/decode no relatório batem com os configurados; saúde responde 503 durante o load simulado |
| F39.30 | P1 | 3 d | Provedores locais com sleep/wake: modelo sai da VRAM ao encerrar e acorda ao voltar, sem matar o processo | Com vLLM-like simulado, o stop chama a API de sleep, espera a saúde voltar no load seguinte e o teste mostra a GPU liberada |
| F39.31 | P2 | 1 d | `zylos doutor` mostra estado real do backend local (carregando/pronto/erro de load) sem matar loads lentos | Load simulado de 120 s não é reiniciado dentro do orçamento; estado aparece na rota de saúde |
| F39.32 | P2 | 1 d | Nada criado pelo zylos é destruído por engano: marcador de propriedade com ID original | Teste tenta adotar/destruir entidade sem o marcador e falha; com marcador de outro tenant, também falha |

## Licença e riscos de reaproveitamento

MIT — reaproveitamento livre, inclusive em código fechado. Riscos: o código é Go e as partes mais valiosas segundo a triagem (router, evictions, roteamento por VRAM) **não vieram no trecho mostrado**; o que é verificável são kubeswap, fake-model, vllm-wrapper, perftool, docbot e changelog. A troca por VRAM terá que ser desenhada do zero em Rust, usando apenas as ideias. `kubeswap` só vale se o zylos um dia suportar Kubernetes como executor.

## Recomendação (uma linha)

Implementar já o simulador (F39.29), o marcador de propriedade (F39.32) e o ciclo de vida com sleep/wake (F39.30–F39.31), e buscar o código de `internal/router/router.go` antes de prometer eviction por VRAM ao usuário.

## Auditoria independente

Veredito da auditoria: APROVADO

- Âncoras verificadas uma a uma: `verifyOwnership`, `waitForDeploymentGone`, `apiCallTimeout`/`ensureTimeout`/`strictReplaceTimeout` (5 min) e `maxCreateAttempts = 20` existem em `cmd/kubeswap/serve.go` conforme citado.
- `pvcAllowsReadWrite`/`createMissing` validam PVC read-only e WARNING de host path — bate com o item 6.
- `parseGPUs`, `parseEnvVars`, `parseKeyValues`, `parseAnnotations` em `cmd/kubeswap/main.go` confirmam o item 8 (validação no parse).
- fake-model: `timingsBlock`, `resolve`, `healthHandler` (503 antes do ready) e `sleepFor` sensível a desconexão — itens 9–11 corretos.
- vllm-wrapper: wake idempotente, `waitForHealthyWithPath` com `waitTimeout` (120 s), POST `/sleep` no SIGTERM, `X-Accel-Buffering: no` — itens 12–13 corretos.
- perftool (`run`, `printMetrics`, `-config` exclusivo) e docbot (`filterPrompt` com renumeração) — itens 14 e 16 corretos.
- Changelog: contagem confere (v200–v278 = 79 arquivos) e o comentário do pacote realmente cita "v271" — a ressalva do item 15 é justa.
- O relatório é honesto ao retirar eviction por VRAM e router (não constam no código mostrado) — não há afirmação sem base.
- Referências ao plano (26.7, 34.2, 28.7, 14.3, 16.3, 35.6, 28.5, 28.6, 34.17b, 17.8) existem no índice; F39.29–33 não duplicam itens existentes, e F39.31 complementa o 17.8 sem sobrepor.

## Conferência automática das âncoras

7 caminhos citados; todos encontrados na árvore do repositório. 47 símbolos citados; todos achados nos arquivos lidos.
