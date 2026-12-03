> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# mostlygeek/llama-swap — relatório espectro

## Veredito (uma frase)

Projeto Go maduro de gateway que troca backends de inferência sob demanda, e o trecho mostrado comprova com qualidade real os subprojetos `kubeswap` (backend Kubernetes), `fake-model` (simulador determinístico) e `changelog`, mas os fatos da triagem sobre `internal/router`, `internal/server` e `vllm-wrapper` NÃO puderam ser verificados, porque esses arquivos não vieram no código exibido.

## O que o repositório faz de verdade (lido no código)

1. **kubeswap é um wrapper de ciclo de vida para Kubernetes**: o `cmd` de um modelo lança `kubeswap serve`, que cria ou adota um Deployment + Service, e o `cmdStop` roda `kubeswap delete` para derrubar — âncora `cmd/kubeswap/main.go`, `main`.
2. **Subcomandos completos**: `serve`, `start` (pré-aquecer), `delete`, `gc`, `status`, `logs`, `version` — âncora `cmd/kubeswap/main.go`, `main`.
3. **Adoção com verificação de propriedade**: todo objeto criado carrega a anotação `llama-swap.io/model-id` com o ID original; `verifyOwnership` impede que dois modelos colidam ao adotar ou destruir backend alheio — âncora `cmd/kubeswap/serve.go`, `verifyOwnership`.
4. **Substituição estrita sob drift**: com `--strict`, deployment cuja spec divergiu é deletado e o código espera o objeto sumir de verdade antes de recriar (`waitForDeploymentGone`), evitando perder o nome — âncora `cmd/kubeswap/serve.go`, `waitForDeploymentGone`.
5. **GC de órfãos**: `gcCollect` lista deployments gerenciados e deleta os cujo modelo não está no config; objetos sem anotação são pulados com log alto em vez de adivinhados — âncora `cmd/kubeswap/manage.go`, `gcCollect`.
6. **Nomes de objeto à prova de colisão**: ID sanitizado a DNS-1123 + hash SHA-256 de 4 bytes do ID original, porque IDs distintos podem sanitizar iguais (`Model_A` vs `model-a`) — âncora `cmd/kubeswap/naming.go`, `deploymentName`.
7. **Probes que respeitam o carregamento de modelo**: startup probe com limiar derivado de `--startup-timeout` (padrão 600 s) evita que o liveness mate o pod durante o load — âncora `cmd/kubeswap/objects.go`, `startupFailureThreshold`.
8. **Validação no parse, não no render**: env vars, labels, annotations, GPUs e resource claims são validados com as regras do próprio API server na hora do flag — âncora `cmd/kubeswap/main.go`, `parseGPUs`.
9. **Espera de pods sumirem antes de liberar a GPU**: `waitForPodsGone` espera os objetos de pod desaparecerem, não só o timestamp de deleção — âncora `cmd/kubeswap/manage.go`, `waitForPodsGone`.
10. **Render determinístico e independente**: cópias de mapas em vez de referências, para que mutar o config depois não reescreva objetos já renderizados — âncora `cmd/kubeswap/objects.go`, `renderDeployment`.
11. **Proxy de resposta cuidadoso**: `statusRecorder` marca se a resposta já começou, para não escrever segunda linha de status, e repassa `Flush` para streaming — âncora `cmd/kubeswap/proxyrec.go`, `statusRecorder`.
12. **Timeouts everywhere**: `apiCallTimeout` (30 s), `ensureTimeout` (10 min), budget do delete (2 min + wait); o comentário explica que `rest.Config` não tem timeout padrão — âncora `cmd/kubeswap/serve.go`, `apiCallTimeout`.
13. **fake-model é um backend simulado determinístico**: flags controlam tokens, TPS, tokens em cache, TPS de prefill, decoding especulativo e tempo de carga; o bloco `timings` estilo llama-server é a fonte autoritativa de métricas — âncora `cmd/fake-model/main.go`, `timingsBlock`.
14. **Consistência interna das métricas simuladas**: tempo total observado = prefill + decode calculados (`resolve`), então duração e rates batem como num backend real; enquanto carrega, o endpoint de saúde responde 503 — âncoras `cmd/fake-model/main.go`, `resolve` e `healthHandler`.
15. **Changelog embutido e consultável por API**: `go:embed v*.md` com `Get`/`Versions`/`Latest`; no código mostrado há 79 versões (v200 a v278) — âncora `changelog/changelog.go`, `Get`.

## Mecanismos que valem para o zylos

- **Backend de modelo como objeto de ciclo de vida em outro sistema (Kubernetes)** — âncora `cmd/kubeswap/main.go`, `main`. O que é: o "backend" de um modelo vira Deployment + Service criados, adotados, com probe, GC e proxy. Por quê importa: o plano do zylos trata provedores locais como processos locais; a ideia de "backend gerenciado com adoção e GC de órfãos" generaliza para qualquer executor remoto.
- **Verificação de propriedade antes de tocar objetos** — âncora `cmd/kubeswap/serve.go`, `verifyOwnership`. O que é: só destrói ou adota o que carrega a anotação do modelo correto, com hash do ID original. Por quê importa: evita que dois modelos (ou dois tenants, no zylos) derrubem backend alheio por colisão de nome sanitizado — padrão direto para o F16.
- **Startup probe com orçamento de carregamento** — âncora `cmd/kubeswap/objects.go`, `startupFailureThreshold`. O que é: separa "carregando modelo" (600 s tolerados) de "morto". Por quê importa: o zylos vai carregar/descarregar modelos locais (F28A) e precisa não matar um load lento por erro de saúde.
- **Espera até o recurso estar realmente livre** — âncora `cmd/kubeswap/manage.go`, `waitForPodsGone`. O que é: o stop só retorna quando os pods sumiram, não quando o delete foi aceito. Por quê importa: para troca sob demanda com eviction, saber quando o recurso foi liberado é essencial.
- **Simulador determinístico de backend para benchmark** — âncora `cmd/fake-model/main.go`, `timingsBlock`. O que é: chat completions falso com prefill/decode/cache/decoding especulativo/tempo de carga configuráveis e saúde coerente com o estado de load. Por quê importa: permite testar o gateway do zylos (métricas, timeouts, troca) sem GPU e de forma reproduzível.
- **Timeouts explícitos em toda chamada externa** — âncora `cmd/kubeswap/serve.go`, `apiCallTimeout`. O que é: nenhuma chamada a API externa sem budget, porque a biblioteca cliente não traz timeout. Por quê importa: lição direta para os clientes HTTP do zylos.

## O que já existe no plano do zylos

- Simulador/backend falso para teste determinístico: tangencia `26.7` (refazer benchmarks) e `34.2` (testes de regressão herméticos com fixtures), mas nenhum item cobre um backend OpenAI falso com timings configuráveis.
- Timeout em chamadas externas: parcialmente em `28.7` (ferramenta HTTP do gateway) e `14.3` (egress), para o caso de ferramentas; não para clientes de infraestrutura.
- Isolamento e propriedade por tenant: `16.3` e `35.6` cobrem filtros de dados; o padrão de "anotação de propriedade antes de destruir objeto" é complemento, não duplicata.
- Descoberta e provedores locais: `28.5`, `28.6`, `34.17b`. **Nenhum item cobre troca sob demanda com eviction de backends locais por VRAM.**
- Benchmarks documentados: `26.7`.

## O que construir no zylos (como e por quê)

- **Módulo de ciclo de vida de backends locais** (`crates/zylos-provedores/ciclo.rs`): trait de start/stop/status por provedor local, com estado de "carregando" distinto de "pronto" (startup budget) e confirmação de recurso liberado antes de responder ao stop. Passos: definir a trait, implementar para Ollama/llama.cpp/vLLM, testar com simulador. Risco: cada runtime expõe stop de forma diferente; alguns não têm API de unload.
- **Política de eviction por VRAM** (mesmo módulo, `eviction.rs`): quando um novo modelo não cabe, escolher vítima por custo (VRAM ocupada, última utilização) e permitir "dry run" que só relata quem seria despejado (como o `--dry-run` do `gc`). Risco: VRAM real é difícil de medir por processo no Windows; começar com estimativa declarada por modelo.
- **Backend simulado** (`crates/zylos-teste/modelo_falso.rs`): pequeno servidor OpenAI fake com SSE, timings configuráveis e tempo de carga; usar nos testes do gateway e no benchmark do 26.7. Risco: baixo; é a peça mais barata e mais reutilizável.
- **Registro de propriedade antes de destruir** (nos executores do F17 e no provedor local): toda entidade criada pelo zylos carrega marcador com ID original + hash; nunca tocar objeto sem marcador reconhecido.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.29 | P1 | 4 d | Modelos locais carregam e descarregam sob demanda; um modelo grande entra sem o usuário fechar outro à mão | Com dois modelos cuja soma excede a VRAM, a troca despeja o menos usado e o teste E2E mostra unload antes do load |
| F39.30 | P1 | 2 d | Testes do gateway rodam sem GPU e são reproduzíveis em qualquer máquina | Suite do gateway passa com o simulador; tempos de prefill/decode no relatório batem com os configurados |
| F39.31 | P2 | 2 d | `zylos doutor` mostra estado real do backend local (carregando/pronto/erro de load) sem matar loads lentos | Load simulado de 120 s não é reiniciado; estado aparece na rota de saúde |
| F39.32 | P2 | 1 d | `--dry-run` de eviction: o usuário vê qual modelo seria despejado antes de permitir | Comando relata a vítima e não descarrega nada |

## Licença e riscos de reaproveitamento

MIT — reaproveitamento livre, inclusive em código fechado. Riscos: o código é Go e as partes mais valiosas (router, evictions, roteadores, métricas de hardware) **não vieram no trecho mostrado**; só kubeswap, fake-model e changelog são verificáveis. A troca por VRAM terá que ser desenhada do zero em Rust, usando apenas as ideias. `kubeswap` só vale se o zylos um dia suportar Kubernetes como executor.

## Recomendação (uma linha)

Buscar o código de `internal/router/router.go` e `internal/server/server.go` antes de decidir F39.29 — a triagem promete evictions e roteadores que este trecho não comprova, mas o fake-model e o padrão de ciclo de vida com propriedade verificada já justificam F39.30 a F39.32 agora.

## Conferência automática das âncoras

8 caminhos citados; todos encontrados na árvore do repositório. 32 símbolos citados; todos achados nos arquivos lidos. Houve um passe de correção das âncoras.
