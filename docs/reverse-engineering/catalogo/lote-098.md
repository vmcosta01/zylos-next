# Catálogo — lote 098

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 24 · indisponível 25 · tempo do lote: 2 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [microsoft/waza](https://github.com/microsoft/waza) | garimpar | Harness de avaliação de agentes em Go, maduro e com mecanismos concretos (graders, engine-neutral events, mocks de comando/MCP, isolamento de execução) que o plano não cobre como infraestrutura de evals, apesar de não ser Rust. |
| 2 | [masilab/adsp_autoqa](https://github.com/masilab/adsp_autoqa) | descartar | Pipeline de QA de neuroimagem (Flask/Pandas/shell para FreeSurfer, PreQual, Tractseg em cluster Slurm) sem qualquer relação com agentes de IA, gateway de modelos ou mecanismos reutilizáveis pelo zylos. |
| 3 | [microsoft/torchscale](https://github.com/microsoft/torchscale) | descartar | Biblioteca Python de arquiteturas de modelo (Transformer, RetNet, MoE) para treinar/avaliar LLMs; nada reaproveitável para um projeto Rust de orquestração de agentes. |
| 4 | [microsoft/unilm](https://github.com/microsoft/unilm) | descartar | Coleção de pesquisas em Python/PyTorch sobre modelos de linguagem e visão (treinamento, fine-tuning, avaliação de benchmarks), sem qualquer mecanismo em Rust ou infraestrutura de agentes reaproveitável pelo zylos. |
| 5 | [minedojo/voyager](https://github.com/minedojo/voyager) | descartar | Agente de LLM jogando Minecraft (Python/JS, mineflayer) sem relação com gateway Rust, cockpit, MCP ou qualquer fase do plano; a biblioteca de skills é domínio de jogo. |
| 6 | [mustbeperfect/definitive-opensource](https://github.com/mustbeperfect/definitive-opensource) | descartar | É apenas um gerador de listas/README de projetos open source (Python + site Vue de catálogo), sem relação com agentes de IA, gateway, execução ou RAG do zylos. |
| 7 | [newtoncodes/devil](https://github.com/newtoncodes/devil) | descartar | Debugger GUI em JavaScript para Node.js com protocolo V8/Chrome DevTools; nada relacionado a agentes de IA, gateway, MCP ou qualquer domínio do zylos. |
| 8 | [nextjs/saas-starter](https://github.com/nextjs/saas-starter) | descartar | Template SaaS em Next.js/TypeScript (auth com sessão, Stripe, times, dashboard) sem qualquer relação com agentes de IA, Rust ou os mecanismos do zylos. |
| 9 | [nvm-sh/nvm](https://github.com/nvm-sh/nvm) | descartar | nvm é um gerenciador de versões do Node.js em shell POSIX, sem qualquer relação com agentes de IA, gateway, MCP ou RAG do zylos. |
| 10 | [ossdrop/ossdrop](https://github.com/ossdrop/ossdrop) | descartar | É apenas um diretório/curadoria de links para outras ferramentas (README gerado a partir de tools.json), sem qualquer código de agente, gateway, sandbox ou mecanismo reaproveitável ao zylos. |
| 11 | [pandas-dev/pandas](https://github.com/pandas-dev/pandas) | descartar | Biblioteca de análise de dados em Python, sem relação com agentes de IA em Rust; nenhum mecanismo reaproveitável além de ideias marginais de automação de triagem de PRs/Issues que o plano já cobre. |
| 12 | [phineas/lanyard](https://github.com/phineas/lanyard) | descartar | Serviço em Elixir que expõe presenças do Discord via API/WebSocket; nada mecanicamente aproveitável para o zylos em Rust. |
| 13 | [playkostudios/gypsum](https://github.com/playkostudios/gypsum) | descartar | Biblioteca TypeScript de malhas 3D procedurais e CSG para Wonderland Engine, sem relação com agentes de IA, gateways de modelo ou qualquer componente do zylos. |
| 14 | [prettier/prettier](https://github.com/prettier/prettier) | descartar | Formatador de código em JavaScript, sem relação com agentes de IA, gateways de modelo, MCP, RAG ou qualquer mecanismo do zylos. |
| 15 | [psf/black](https://github.com/psf/black) | descartar | Formatador de código Python (psf/black): código real e maduro, mas sem qualquer mecanismo aplicável a gateway de modelos, agentes, RAG, MCP ou coordenação do zylos. |
| 16 | [pydantic/jiter](https://github.com/pydantic/jiter) | descartar | Parser JSON de alta performance em Rust com SIMD, mas é biblioteca de parsing genérica sem relação com agentes de IA; o zylos já usa serde_json e o plano não tem lacuna que um parser JSON rápido cubra. |
| 17 | [rahulmirji/vibe-coding-context-kit](https://github.com/rahulmirji/vibe-coding-context-kit) | descartar | Sem nenhum código real: 7 arquivos Markdown de documentação/template de contexto para IA, zero bytes de código e sem licença. |
| 18 | [riandyrn/chat](https://github.com/riandyrn/chat) | descartar | Servidor de mensagens instantâneas (Tinode) em Go — chat/IM com tópicos, sessões e push — sem relação com agentes de IA, gateway de modelos, RAG, MCP, ACP ou coordenação de agentes; nada do código é reaproveitável pelo zylos. |
| 19 | [rosejn/cortex](https://github.com/rosejn/cortex) | descartar | Biblioteca Clojure/CUDA de deep learning (tensores, redes neurais) sem qualquer relação com agentes de IA, gateway, MCP ou qualquer subsistema do zylos. |
| 20 | [rust-embedded/cortex-m](https://github.com/rust-embedded/cortex-m) | descartar | Runtime e acesso a periféricos para microcontroladores Cortex-M (no_std/embedded), sem qualquer relação com agentes de IA, gateway, sandbox de código, MCP ou qualquer mecanismo do zylos |
| 21 | [sanster/lama-cleaner](https://github.com/sanster/lama-cleaner) | descartar | IOPaint é uma ferramenta Python de inpainting/remoção de objetos em imagens com web app React; nada liga com agentes de IA, gateway, sandbox, RAG ou coordenação do zylos. |
| 22 | [savjeetutorials/savjeecoin](https://github.com/savjeetutorials/savjeecoin) | descartar | Blockchain didática em JavaScript (tutorial de criptomoeda), sem qualquer relação com agentes de IA, gateway de modelos, MCP, RAG ou qualquer área do zylos. |
| 23 | [shadowoff09/lucifer-quotes](https://github.com/shadowoff09/lucifer-quotes) | descartar | API trivial de citações de série em Express com dados estáticos, sem qualquer relação com agentes de IA, Rust ou mecanismos do zylos. |
| 24 | [shevabam/breaking-bad-quotes](https://github.com/shevabam/breaking-bad-quotes) | descartar | API trivial de frases de Breaking Bad em Express (3 arquivos JS pequenos), sem relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 25 | [steipete/camsnap](https://github.com/steipete/camsnap) | descartar | CLI em Go para capturar frames/clips de webcams locais e câmeras RTSP via ffmpeg/AVFoundation — domínio (vídeo/vigilância) e linguagem (Go) sem sobreposição com o zylos (agentes de IA em Rust). |
| 26 | [nandhakishorm/la](https://github.com/nandhakishorm/la) | indisponível | repositório inexistente ou privado |
| 27 | [netoferraz/py-lexm](https://github.com/netoferraz/py-lexm) | indisponível | repositório inexistente ou privado |
| 28 | [nirdiamant/genai_a](https://github.com/nirdiamant/genai_a) | indisponível | repositório inexistente ou privado |
| 29 | [openclaudecode/openc](https://github.com/openclaudecode/openc) | indisponível | repositório inexistente ou privado |
| 30 | [org/repo](https://github.com/org/repo) | indisponível | repositório inexistente ou privado |
| 31 | [oss/mindforger](https://github.com/oss/mindforger) | indisponível | repositório inexistente ou privado |
| 32 | [pencil/open-pencil](https://github.com/pencil/open-pencil) | indisponível | repositório inexistente ou privado |
| 33 | [peterskoett/self-i](https://github.com/peterskoett/self-i) | indisponível | repositório inexistente ou privado |
| 34 | [projects/ob1](https://github.com/projects/ob1) | indisponível | repositório inexistente ou privado |
| 35 | [rlafuente/d9d92a90164e8d560fde027eca9844e4](https://github.com/rlafuente/d9d92a90164e8d560fde027eca9844e4) | indisponível | repositório inexistente ou privado |
| 36 | [rohitg00/2067ab416f7bbe447c1977edaaa681e2](https://github.com/rohitg00/2067ab416f7bbe447c1977edaaa681e2) | indisponível | repositório inexistente ou privado |
| 37 | [rooveterinary/supercontext](https://github.com/rooveterinary/supercontext) | indisponível | repositório inexistente ou privado |
| 38 | [rphobbyist/neuronmapping](https://github.com/rphobbyist/neuronmapping) | indisponível | repositório inexistente ou privado |
| 39 | [rs/topcoat](https://github.com/rs/topcoat) | indisponível | repositório inexistente ou privado |
| 40 | [ruvnet/15c6ef556be49e173ab0ecd6d252a7b9](https://github.com/ruvnet/15c6ef556be49e173ab0ecd6d252a7b9) | indisponível | repositório inexistente ou privado |
| 41 | [saas/app](https://github.com/saas/app) | indisponível | repositório inexistente ou privado |
| 42 | [settings/tokens](https://github.com/settings/tokens) | indisponível | repositório inexistente ou privado |
| 43 | [sh/dyad](https://github.com/sh/dyad) | indisponível | repositório inexistente ou privado |
| 44 | [sh/nvm](https://github.com/sh/nvm) | indisponível | repositório inexistente ou privado |
| 45 | [sh/ruff](https://github.com/sh/ruff) | indisponível | repositório inexistente ou privado |
| 46 | [sillytavern/sillytave](https://github.com/sillytavern/sillytave) | indisponível | repositório inexistente ou privado |
| 47 | [silverbulletmd/sil](https://github.com/silverbulletmd/sil) | indisponível | repositório inexistente ou privado |
| 48 | [software/qm](https://github.com/software/qm) | indisponível | repositório inexistente ou privado |
| 49 | [solutions/meetily](https://github.com/solutions/meetily) | indisponível | repositório inexistente ou privado |
| 50 | [sovareq/savings-mirror](https://github.com/sovareq/savings-mirror) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### microsoft/waza — garimpar

- Código: 2788 arquivos, 59 KB; linguagens: go 686 arq., ts 46 arq., tsx 44 arq., sh 16 arq., cjs 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O design de graders (juiz LLM, pairwise, expectativas textuais) e a ideia de fixtures/mocks determinísticos de MCP e de comandos podem inspirar os evals do zylos (34.2, 22.6) e os testes do 27A/27.16; nada é portável direto por ser Go. O mecanismo de 'job incompleto nunca vira verde' vale para o noturno e o CI.
- Já no plano: não (só tangencialmente: 34.2, 26.7, 22.6)

✓ Motor de execução de testes com interface AgentEngine (Initialize/Execute/Shutdown), eventos engine-neutral para suportar outros motores além do Copilot, captura de workspace e controle de políticas de ferramenta — `internal/execution/engine.go` · `AgentEngine`
✓ Pipeline de graders que roda validadores de spec e de tarefa, com graders de prompt via LLM (incluindo modo pairwise) e expectativas textuais _output_contains/_output_not_contains/_output_contains_any — `internal/graders/run.go` · `RunAll`
✓ Executor em lote que exporta dataset para o Harbor, controla concorrência/tentativas/timeout, contém a árvore de processos e marca jobs incompletos como erro em vez de verde falso — `internal/harborengine/engine.go` · `RunBenchmark`
✓ Servidor MCP próprio sobre JSON-RPC 2.0 expõe ferramentas de eval (listar/validar/rodar evals, status e resultados) delegando a handlers existentes — `internal/mcp/server.go` · `dispatchTool`
✓ Mock de servidores MCP com fixtures, casamento de argumentos por valor/regex/esquema e sequências de falha com atraso, para testar agentes contra MCP determinístico — `internal/mcpmock/server.go` · `ServeStdio`
✓ Sistema de mocks de comando que injeta shims temporários na PATH do processo filho (com variante .cmd para Windows) para simular CLIs durante o turno do agente — `internal/commandmock/runtime.go` · `RuntimeEnvironment`
✓ SDK Go para sandboxes efêmeros (app, instância, grupo, snapshot, volume, port-forward, exec em stream) usado como isolamento de execução — `.adc-sdk/sandbox.go` · `Sandbox`
✓ CLI com códigos de saída distintos (teste falhado vs erro), isolamento de subprocesso e telemetria de uso por comando — `cmd/waza/main.go` · `runMain`

### masilab/adsp_autoqa — descartar

- Código: 83 arquivos, 444 KB; linguagens: py 9 arq., sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ App Flask que monta imagens de QA de neuroimagem e permite atualizar status em CSV, com chave secreta fixa no código — `CODE/app_montage.py` · `get_BIDS_fields_from_png`
✓ Script gerador monolítico (275 KB) que cria scripts Slurm/scp para rodar pipelines de MRI num cluster ACCRE específico — `CODE/scripts/ScriptGenerator/ADSP_SCRIPT_GENERATOR_v2.py` · `ScriptGeneratorSetup`
✓ Mapa de geradores para pipelines de neuroimagem (PreQual, FreeSurfer, Tractseg etc.) — `CODE/scripts/ScriptGenerator/ADSP_SCRIPT_GENERATOR_v2.py` · `GENERATOR_MAP`
✓ Mescla CSVs de QA de múltiplos pipelines por sub/ses/acq/run com merge outer — `CODE/scripts/combine_qa_csv.py` · `reorder_columns`
✓ Combina CSVs de datasets diferentes detectando linhas duplicadas por sub/ses/acq/run — `CODE/scripts/combine_dataset_qas.py` · `pa`
✓ Cria symlinks de PNGs de QA de conectoma a partir de diretórios de derivados BIDS — `CODE/scripts/link_connectome_pngs.py` · `pa`
✓ Permissões de arquivo fixadas para grupo Unix local 'p_masi', acoplado à infraestrutura da instituição — `CODE/app_montage.py` · `set_file_permissions`
✗ Teste mínimo de carregamento de JSON corrompido no gerador de scripts — `CODE/scripts/ScriptGenerator/test/test_corrupt_json_load.py` · `test_corrupt_json_load`

### microsoft/torchscale — descartar

- Código: 81 arquivos, 70 KB; linguagens: py 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define as configurações de encoder, decoder e encoder-decoder com hiperparâmetros como deepnorm, subln e opções de MoE (moe_freq, moe_expert_count) — `torchscale/architecture/config.py` · `EncoderDecoderConfig`
✓ Implementa camadas de decoder Transformer com atenção multi-cabeça, XMoE (Top1Gate/Top2Gate) e inicialização deepnorm/subln — `torchscale/architecture/decoder.py` · `DecoderLayer`
✓ Implementa camadas de encoder com multiway network e checkpointing via fairscale — `torchscale/architecture/encoder.py` · `EncoderLayer`
✓ Implementa a arquitetura RetNet com retenção multiscale, RMSNorm e GLU, com modos recorrente e chunkwise — `torchscale/architecture/retnet.py` · `RetNetRelPos`
✓ Implementa atenção dilatada esparsa com gathering/scattering por segmento e mistura de LSE entre razões de dilatação — `torchscale/component/dilated_attention.py` · `DilatedAttention`
✓ Monta encoder+decoder compartilhando embeddings num único módulo nn.Module — `torchscale/architecture/encoder_decoder.py` · `EncoderDecoder`
✓ Utilitário de inicialização de pesos estilo BERT para Linear, Embedding e MultiheadAttention (com variante multiway) — `torchscale/architecture/utils.py` · `init_bert_params`

### microsoft/unilm — descartar

- Código: 6050 arquivos, 33 KB; linguagens: py 2889 arq., sh 151 arq., cpp 44 arq., lua 10 arq., h 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa atenção diferencial como módulo PyTorch para treino de transformers, fora do escopo de agentes — `Diff-Transformer/multihead_diffattn.py` · `MultiheadDiffAttn`
✓ Atenção multi-cabeça com GQA em PyTorch, componente de modelo e não de orquestração — `Diff-Transformer/multihead_attention.py` · `MultiheadAttention`
✓ Script de treino CLIP distribuído (DDP/Horovod) com checkpoints e wandb, pesquisa de modelo visão-linguagem — `kosmos-2/open_clip/src/training/main.py` · `train_one_epoch`
✓ Treino VLMo com PyTorch Lightning em cluster OMPI, pipeline de pesquisa acadêmica — `vlmo/run.py` · `OMPIClusterEnvironment`
✓ Centenas de YAML de configuração vLLM/DeepSpeed para experimentos de geração de código e matemática, sem runtime de agente — `PFPO/conf/exp/apps/code_gen/deepseek_coder/sft/v1.0-a100.yaml` · `train_hybrid_engine_zero1`
✓ CLI de inferência herdada do transformers para rodar pipelines, não gateway nem ferramentas de agente — `xtune/src/transformers/commands/run.py` · `RunCommand`
✓ Servidor Flask/WebSocket de visualização de detecção de texto, utilitário de demo de pesquisa — `dit/text_detection/ditod/concern/webcv2/server.py` · `get_server`
✓ Conversor de checkpoint TensorFlow para PyTorch, código legado de BERT — `unilm-v1/src/pytorch_pretrained_bert/__main__.py` · `convert_tf_checkpoint_to_pytorch`

### minedojo/voyager — descartar

- Código: 457 arquivos, 73 KB; linguagens: js 202 arq., py 19 arq., ts 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente. A ideia conceitual de 'programa que funcionou vira skill recuperável por similaridade' já aparece no plano (30.8, 32.6, 34.20); não há mecanismo de código reaproveitável em Rust.
- Já no plano: 30.8, 32.6, 34.20

✓ Servidor Express controla um bot mineflayer com rotas /start e /step que executam código JavaScript via eval — `voyager/env/mineflayer/index.js` · `evaluateCode`
✓ Classe principal orquestra quatro agentes (Ação, Currículo, Crítico, Gerenciador de Skills) em torno do ambiente do Minecraft — `voyager/voyager.py` · `Voyager`
✓ Agente de ação monta a mensagem de sistema com skills recuperadas e parseia funções async JavaScript com @babel/core — `voyager/agents/action.py` · `ActionAgent`
✓ Gerenciador de skills persiste código e descrição em arquivos .js/.txt e indexa descrições em vectordb Chroma com OpenAIEmbeddings — `voyager/agents/skill.py` · `SkillManager`
✓ Agente crítico verifica sucesso da tarefa por LLM ou por entrada humana (modos auto/manual) — `voyager/agents/critic.py` · `CriticAgent`
✓ Agente de currículo propõe a próxima tarefa a partir de observações do jogo, com cache de perguntas/respostas em vectordb — `voyager/agents/curriculum.py` · `CurriculumAgent`
✓ Biblioteca de skills pré-gravadas são scripts de Minecraft (craftItem, mineBlock etc.), não mecanismos genéricos — `skill_library/trial1/skill/code/craftIronPickaxe.js` · `craftIronPickaxe`

### mustbeperfect/definitive-opensource — descartar

- Código: 120 arquivos, 16 KB; linguagens: py 17 arq., vue 11 arq., ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Site Vue com Pinia e vue-router que só renderiza catálogo de aplicativos — `apps/web-client/src/main.ts` · `createApp`
✓ Roteador do site com apenas duas rotas (home e list) — `apps/web-client/src/router/index.ts` · `createRouter`
✓ Interface TypeScript que descreve entradas da lista (nome, stars, licença, plataforma) — `apps/web-client/src/types/index.ts` · `Application`
✓ Gera seção de projetos arquivados/removidos do README a partir de archive.json — `core/source/generation/archive_generator.py` · `generate_archive_section`
✓ Gera tabela markdown do backlog de projetos a partir de JSON gerado — `core/source/generation/backlog_generator.py` · `generate_backlog_markdown`
✓ Gera conteúdo do README por plataforma (windows/macos/linux/selfhost) filtrando apps — `core/source/generation/contents_generator.py` · `generate_contents`
✓ Monta o README final por plataforma juntando cabeçalho, TOC, conteúdo e rodapé — `core/source/generation/readme_generator.py` · `generate_readme_for_platform`

### newtoncodes/devil — descartar

- Código: 205 arquivos, 1681 KB; linguagens: js 53 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor WebSocket que recebe pedidos JSON do cliente (run, stop, pause, resume) e spawna uma sessão de depuração — `src/server/Server.js` · `_clientRequestHandler`
✓ Agente base que despacha métodos do protocolo de debug por nome com callbacks — `src/server/Agent.js` · `Agent.prototype.execute`
✓ Agente Runtime que implementa evaluate, callFunctionOn e getProperties sobre o protocolo DevTools — `src/server/agents/Runtime.js` · `agents.Runtime`
✓ Converte objetos JavaScript em RemoteObject do protocolo do Chrome DevTools com previews — `src/server/Debuggee.js` · `RemoteObject.wrapObject`
✓ Índice de agentes do debugger (Console, Debugger, Page, Profiler, Runtime, Timeline), demais são dummies desativados — `src/server/agents/index.js` · `agents`
✓ Cliente WebSocket com handshake fixo ('Greetings, Master!') e requisições com id incremental — `src/client/Client.js` · `_request`
✓ UI desktop legada (nw.js/jQuery) que abre o devtools do Chrome num iframe — `src/client/Ui.js` · `Ui`
✓ Autenticação por token gerado para a conexão do DevTools na URL — `src/server/Server.js` · `_connectionHandler`

### nextjs/saas-starter — descartar

- Código: 55 arquivos, 34 KB; linguagens: tsx 23 arq., ts 18 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Autenticação server-side com sessão em cookie, hash de senha e log de atividade — `app/(login)/actions.ts` · `signIn`
✓ Wrapper de validação de server actions com Zod e usuário autenticado — `lib/auth/middleware.ts` · `validatedActionWithUser`
✓ Multi-tenancy simples por equipe com convites e papéis owner/member — `app/(login)/actions.ts` · `inviteTeamMember`
✓ Schema de banco com Drizzle ORM (usuários, times, membros, activity logs, invitations) — `lib/db/schema.ts` · `ActivityType`
✓ Layout raiz com SWR para pré-carregar dados de usuário e equipe — `app/layout.tsx` · `RootLayout`
✓ UI de login/cadastro reativa com useActionState — `app/(login)/login.tsx` · `Login`
✗ Integração de pagamentos com Stripe (checkout e webhook) — `app/api/stripe/webhook/route.ts` · `createCheckoutSession`

### nvm-sh/nvm — descartar

- Código: 632 arquivos, 305 KB; linguagens: sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instala o nvm clonando ou baixando o repositório para $NVM_DIR via git/curl/wget — `install.sh` · `install_nvm_from_git`
✓ Emula curl com wget traduzindo sinalizadores um a um, sem injeção de comandos — `nvm.sh` · `nvm_download`
✓ Envia credenciais do mirror por stdin/config em vez de argumentos visíveis em `ps` — `nvm.sh` · `nvm_wget_with_auth_header`
✓ Verifica se uma URL http(s) tem userinfo (usuário:senha@) na autoridade — `nvm.sh` · `nvm_url_has_credentials`
✓ Script de instalador com detecção de bash/zsh e download paralelo em segundo plano — `install.sh` · `install_nvm_as_script`
✓ Cache de imagem Docker no CI validado por digest SHA-256 do registry antes de usar — `.github/scripts/docker-image.sh` · `image_matches`
✓ Gera notas de release agrupando commits por prefixo [new]/[fix] via gh api — `release-notes.sh` · `print_section`
✓ Atualiza mocks de testes de `nvm ls-remote` gravando saídas fixas em arquivos — `update_test_mocks.sh` · `nvm_ls_remote`

### ossdrop/ossdrop — descartar

- Código: 44 arquivos, 32 KB; linguagens: py 3 arq.; licença detectada: LICENSE: CC0 1.0 Universal — Public Domain Dedication  (modelo: CC0 1.0 Universal (domínio público))
- Serve ao zylos: nada
- Já no plano: não

✓ Gera o README.md a partir de data/tools.json, buscando contagem de estrelas na API do GitHub e renderizando tabelas por categoria e cartões SVG — `scripts/build_readme.py` · `build_readme`
✓ Validador de formato da lista de ferramentas que rejeita campos e rótulos de link fora de um conjunto fechado (ALLOWED_FIELDS) — `scripts/build_readme.py` · `problems`
✓ Busca estrelas/linguagem de um repositório com retentativas e queda para o último snapshot quando o repositório responde 404/5xx — `scripts/build_readme.py` · `fetch_repo`
✓ Adia novas submissões de ferramentas para data/queue.json com publishOn no próximo drip, comparando contra o último commit do bot — `scripts/defer_submissions.py` · `last_bot_commit`
✓ Promove diariamente entradas vencidas da fila para tools.json no horário fixo de 7h Mountain, mantendo o processo idempotente — `scripts/promote_queue.py` · `drop_utc`
✓ Holds entradas devidas que falham na validação de formato na fila em vez de parar toda a publicação — `scripts/promote_queue.py` · `promoted`
✓ Renderiza cartões SVG com tema claro/escuro por ferramenta no diretório assets/cards — `scripts/build_readme.py` · `render_card`

### pandas-dev/pandas — descartar

- Código: 2702 arquivos, 134 KB; linguagens: py 390 arq., h 13 arq., c 11 arq., cpp 5 arq., hpp 2 arq.; licença detectada: BSD (modelo: BSD-3-Clause)
- Serve ao zylos: nada
- Já no plano: F37 (37.1 cuida dos próprios PRs, 37.17 revisão de código) já cobre a única ideia tangencial (automação de triagem/revisão); o restante é domínio de dados, fora do plano

✓ Biblioteca pública de análise de dados com API de DataFrame/Series e lazy imports de subsistemas raramente usados — `pandas/__init__.py` · `DataFrame`
✓ Motor de plotagem com matplotlib que monta gráficos a partir de Series/DataFrame — `pandas/plotting/_matplotlib/core.py` · `MPLPlot`
✓ Automação de triagem de issues/PRs do GitHub com lógica de decisão pura (excesso de mudanças pedidas, stale, gate de atribuição) — `scripts/issue_assignment/core.py` · `gate_decision`
✓ Skill para agentes revisarem PRs do próprio repositório — `.agents/skills/pandas-review/SKILL.md` · `pandas-review`
✓ Geração de código a partir de templates Tempita para extensões Cython — `generate_pxi.py` · `process_tempita`
✓ Verificação de vazamento de memória rodando LSan dentro de cada worker do pytest-xdist — `ci/lsan_check.py` · `pytest_sessionfinish`
✗ Checagem de CI que garante que o import do pandas não puxa dependências opcionais — `ci/import_pandas_check.py` · `main`

### phineas/lanyard — descartar

- Código: 49 arquivos, 12 KB; linguagens: ex 34 arq., exs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Supervisor OTP sobe tabela ETS de presenças, bot do Discord, Redis, métricas e servidor HTTP Bandit com o router Plug — `lib/lanyard.ex` · `GenRegistry`
✓ Router Plug com CORS, medição de duração de requisições HTTP e contadores por classe de status — `lib/api/router.ex` · `track_request`
✓ Coletor de métricas Prometheus com histograma de latência por request — `lib/api/router.ex` · `Collector.observe`
✓ Upgrade de conexão WebSocket para streaming de presenças do Discord — `lib/api/router.ex` · `WebSockAdapter.upgrade`
✓ Respostas JSON padronizadas de sucesso/erro com códigos e mensagens — `lib/api/util.ex` · `Lanyard.Api.Util`
✓ Cache ETS de IDs de comandos slash do Discord para renderizar menções — `lib/bot/command_cache.ex` · `CommandCache`
✓ Registro de comandos slash na API do Discord via Finch com cache do corpo da resposta — `lib/bot/command_registration.ex` · `register`
✓ Autenticação simples por header Authorization sem assinatura ou tenant — `lib/api/util.ex` · `authorization_header`

### playkostudios/gypsum — descartar

- Código: 98 arquivos, 59 KB; linguagens: ts 83 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pool de Web Workers que despacha árvores de operações CSG ao worker menos ocupado, com inicialização lazy e rejeição de jobs de workers mortos — `src/client/CSGPool.ts` · `CSGPool`
✓ Worker que avalia a árvore de operações CSG usando manifold-3d (WASM), convertendo submeshes codificadas em Manifolds com união/subtração/interseção — `src/worker.ts` · `evaluateOpTree`
✓ Malha procedural híbrida prisma/pirâmide com triangulação de base, normais suavizadas e UVs específicas para ápice — `src/client/BasePrismoidPyramidMesh.ts` · `BasePrismoidPyramidMesh`
✓ Esfera cúbica procedural feita por warp de cubo com projeção equirretangular opcional — `src/client/CubeSphereMesh.ts` · `CubeSphereMesh`
✓ Primitivas malhadas (cone como pirâmide de base circular, cilindro como prisma) sobre Wonderland Engine — `src/client/ConeMesh.ts` · `ConeMesh`
✓ Índice barrel que exporta todas as classes de malha e utilitários de geração de malha — `src/client.ts` · `MeshBuilder`
✗ Triangulação 2D de polígonos por decomposição em polígonos monótonos — `src/client/triangulation/triangulate-monotone-2d-polygon.ts` · `triangulate-monotone-2d-polygon`

### prettier/prettier — descartar

- Código: 9854 arquivos, 11 KB; linguagens: js 671 arq., jsx 11 arq., cjs 6 arq., mjs 5 arq., vue 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ API pública do formatador com funções format, check, resolveConfig e getSupportInfo — `src/index.js` · `format`
✓ Compara texto formatado com o original para verificar formatação — `src/index.js` · `check`
✓ CLI com subcomandos, validação de flags conflitantes e formatFiles/formatStdin — `src/cli/index.js` · `run`
✓ Wrapper CommonJS com lazy loading da API ESM — `src/index.cjs` · `formatWithCursor`
✓ Plugin de parser via oxc definindo astFormat e printers — `packages/plugin-oxc/index.js` · `parsers`
✓ Plugin de parser alternativo (yuku) com a mesma estrutura de printers — `packages/plugin-yuku/index.js` · `printers`
✓ Módulos de linguagem (CSS) expondo languages, options, parsers e printers — `src/language-css/index.js` · `parsers`

### psf/black — descartar

- Código: 594 arquivos, 153 KB; linguagens: py 57 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de formatação em Click com opções de check/diff/write-back e leitura de config de pyproject.toml — `src/black/__init__.py` · `read_pyproject_toml`
✓ Rastreador de brackets com prioridades de delimitadores para decidir quebras de linha — `src/black/brackets.py` · `BracketTracker`
✓ Formatação paralela de vários arquivos via ProcessPoolExecutor com loop asyncio e cache — `src/black/concurrency.py` · `reformat_many`
✓ Processamento de diretivas # fmt: off/on/skip nos comentários do código — `src/black/comments.py` · `normalize_fmt_off`
✓ GitHub Action que cria venv, instala black com versão resolvida do pyproject e roda a formatação — `action/main.py` · `determine_version_specifier`
✓ Parser Python próprio (blib2to3/pgen2) com driver, gramática e tokenizador — `src/blib2to3/pgen2/driver.py` · `Driver`
✗ Cache de arquivos formatados com invalidação por mtime, tamanho e hash SHA-256 — `src/black/cache.py` · `Cache.is_changed`

### pydantic/jiter — descartar

- Código: 86 arquivos, 48 KB; linguagens: rs 26 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Parser JSON iterável com três interfaces: enum de valor, iterator de streaming e conversão para objetos Python — `crates/jiter/src/lib.rs` · `Jiter`
✓ Decodificação SIMD de chunks de dígitos e strings com caminhos para x86_64, aarch64 e fallback — `crates/jiter/src/simd/mod.rs` · `decode_string_chunk`
✓ Parser exposto como módulo Python via pyo3 com opções de cache de strings e modo parcial — `crates/jiter-python/src/lib.rs` · `from_json`
✓ Modo de parse parcial que permite JSON truncado/sem fechamento — `crates/jiter/src/lib.rs` · `PartialMode`
✓ Benchmarks comparando contra serde_json em múltiplos fixtures JSON — `crates/jiter/benches/main.rs` · `jiter_value`
✓ Fuzzing comparando comportamento de erro com serde_json — `crates/fuzz/fuzz_targets/compare_to_serde.rs` · `values_equal`
✓ Cache de strings Python para evitar realocação — `crates/jiter/src/py_string_cache.rs` · `cached_py_string`

### rahulmirji/vibe-coding-context-kit — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Documento de arquitetura em Markdown, sem implementação — `ai-context-docs/Architecture.md` · `Architecture`
✓ Documento de regras em Markdown, sem implementação — `ai-context-docs/Rules.md` · `Rules`
✓ Documento de memória em Markdown, sem implementação — `ai-context-docs/Memory.md` · `Memory`
✓ Documento de design em Markdown, sem implementação — `ai-context-docs/design.md` · `design`
✓ Documento de tarefas em Markdown, sem implementação — `ai-context-docs/Task.md` · `Task`
✓ Documento de requisitos de produto em Markdown, sem implementação — `ai-context-docs/PRD.md` · `PRD`
✗ O repositório contém apenas 7 arquivos Markdown de documentação, nenhum arquivo de código em qualquer linguagem — `ai-context-docs/README.md` · `README`

### riandyrn/chat — descartar

- Código: 80 arquivos, 23 KB; linguagens: go 33 arq., sh 4 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de chat em Go com hub de roteamento de mensagens, sessões WebSocket e long polling para clientes de mensagens instantâneas — `server/main.go` · `newHub`
✓ Autenticação por token HMAC-SHA256 de formato binário fixo (UID, expiração, nível de autenticação, número serial e assinatura de 48 bytes) — `server/auth_token.go` · `TokenAuth`
✓ Validação de chave de API assinada com HMAC-MD5, com flag de raiz (isRoot) embutida no payload — `server/api_key.go` · `checkApiKey`
✓ Esquema de autenticação anônima registrado apenas para criação de conta, sem Authenticate — `server/auth_anon.go` · `AnonAuth`
✓ Plugin de notificação push via FCM que consulta dispositivos no banco e remove tokens inválidos após falha de envio — `push_fcm/push_fcm.go` · `sendNotification`
✓ Suporte a cluster multi-nó com configuração por DynamoDB e eleição de líder — `server/cluster.go` · `clusterInit`
✓ Gerador de chaves de API assinadas em formato binário little-endian com validação embutida — `keygen/keygen.go` · `generate`
✗ Adaptadores de armazenamento plugáveis para DynamoDB e RethinkDB por trás de uma interface comum — `server/store/store.go` · `store.Open`

### rosejn/cortex — descartar

- Código: 238 arquivos, 16 KB; linguagens: sh 12 arq., py 7 arq., h 6 arq., java 1 arq.; licença detectada: LICENSE.md: Eclipse Public License -v 1.0 ============================= (modelo: Eclipse Public License 1.0 (LICENSE.md))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa kernels CUDA para operações de tensor (binárias, unárias, ternárias) com sistema de índices até 5 dimensões — `resources/operations.h` · `general_operation`
✓ Faz atualização atômica compare-and-swap em memória de GPU para acumulação concorrente de tensores — `resources/cas.h` · `perform_cas`
✓ Define conversão de tipos float/double para representação inteira em kernels CUDA — `resources/cuda_convert.h` · `Converter`
✓ Camada de abstração de backend de computação com drivers para CPU e CUDA em Clojure — `src/cortex/compute/driver.clj` · `driver`
✓ Implementa camadas de rede neural e forward/backward compute — `src/cortex/compute/nn/layers.clj` · `layers`
✓ Otimizadores de gradiente (adadelta, adam, sgd) para treino de redes — `src/cortex/optimize.clj` · `optimize`
✓ Importadores de modelos do Keras e Caffe via scripts Python e Docker — `importers/keras/src/think/cortex/keras/core.clj` · `core`
✗ Pipeline de build e teste roda via Leiningen e Docker de imagem específica de build — `scripts/build-and-test.sh` · `build-and-test`

### rust-embedded/cortex-m — descartar

- Código: 181 arquivos, 77 KB; linguagens: rs 63 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Dupla licença MIT e Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes; sem arquivo LICENSE único))
- Serve ao zylos: nada
- Já no plano: não

✓ Fornece código de startup e runtime mínimo no_std para microcontroladores Cortex-M, com tabela de vetores, inicialização de estáticos e atributos #[entry]/#[exception]/#[interrupt] — `cortex-m-rt/src/lib.rs` · `entry`
✓ Expõe interface de syscalls semihosting via instrução bkpt #0xab para comunicação alvo-host durante debug — `cortex-m-semihosting/src/lib.rs` · `syscall`
✓ Define traits seguros para enums de números de exceção, interrupção, prioridade e core id usados por PACs gerados com svd2rust — `cortex-m-types/src/lib.rs` · `InterruptNumber`
✓ Oferece acesso de baixo nível a periféricos do core (NVIC, SCB, SysTick, MPU, FPU, DWT) e registradores (CONTROL, MSP, PSP) — `cortex-m/src/lib.rs` · `Peripherals`
✓ Implementa handler de pânico que desabilita interrupções e imprime a mensagem via porta de estímulo 0 do ITM — `panic-itm/src/lib.rs` · `panic`
✓ Suite de testes em alvo real ou QEMU valida seções críticas aninhadas, barreiras de memória (dmb/dsb/isb) e regiões SAU do ARMv8-M — `testsuite/src/lib.rs` · `critical_section_nesting`
✓ Handler de pânico alternativo que reporta ao stderr do host via semihosting, com feature exit para encerrar o QEMU — `panic-semihosting/src/lib.rs` · `debug::exit`

### sanster/lama-cleaner — descartar

- Código: 332 arquivos, 23 KB; linguagens: py 178 arq., tsx 51 arq., ts 7 arq., sh 3 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Typer com comandos start/download/list/run que sobe servidor FastAPI de inpainting — `iopaint/cli.py` · `typer_app`
✓ API principal empacota modelos de inpainting (LaMa, SD, plugins) num FastAPI próprio — `iopaint/api.py` · `Api`
✓ Catálogo de modelos de difusão/inpainting embarcados no projeto — `iopaint/model_manager.py` · `ModelManager`
✓ Plugins de restauração de imagem (GFPGAN, RealESRGAN, remoção de fundo) acoplados ao pipeline — `iopaint/plugins/gfpgan_plugin.py` · `GFPGANPlugin`
✓ Plugin de segmentação interativa com SAM/SAM2 para gerar máscara por clique — `iopaint/plugins/interactive_seg.py` · `InteractiveSeg`
✓ Web frontend React de edição de imagem com drag-and-drop e colagem de arquivo — `web_app/src/App.tsx` · `Home`
✓ Verificação de dispositivo (cuda/mps/cpu) e diretório de modelos no runtime — `iopaint/runtime.py` · `check_device`

### savjeetutorials/savjeecoin — descartar

- Código: 16 arquivos, 11 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um blockchain de tutorial com prova de trabalho por nonce e dificuldade fixa — `src/blockchain.js` · `mineBlock`
✓ Define transações assinadas com ECDSA secp256k1 via biblioteca elliptic — `src/blockchain.js` · `Transaction`
✓ Valida saldo e transações pendentes duplicadas antes de aceitar transação — `src/blockchain.js` · `addTransaction`
✓ Verifica integridade da cadeia comparando hashes e validando transações de cada bloco — `src/blockchain.js` · `isChainValid`
✓ Gera par de chaves pública/privada para carteira na linha de comando — `src/keygenerator.js` · `genKeyPair`
✓ Script de demonstração que minera blocos e imprime saldo no console — `src/main.js` · `minePendingTransactions`
✓ Projeto tem 16 arquivos, ~11 KB, só JavaScript de exemplo com testes de tutorial — `tests/blockchain.test.js` · `Blockchain`

### shadowoff09/lucifer-quotes — descartar

- Código: 18 arquivos, 28 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express que expõe rotas GET de citações aleatórias e envia telemetria ao PostHog — `src/server.js` · `PostHog`
✓ Repositório que carrega citações por idioma e retorna N aleatórias sem repetição — `src/quotesRepository.js` · `quotesRepository`
✓ Importação dinâmica de módulo de idioma com fallback para inglês quando o arquivo não existe — `src/quotesRepository.js` · `loadQuotesForLang`
✓ Array estático de citações em inglês da série Lucifer — `src/quotes.js` · `quote`
✓ Array estático de citações traduzidas em francês — `src/quotes.fr.js` · `quote`
✓ Rota com validação de idioma por regex e contagem de citações via parseInt — `src/server.js` · `app.get`
✓ Configuração de CORS liberado para todas as origens em todas as rotas — `src/server.js` · `Access-Control-Allow-Origin`

### shevabam/breaking-bad-quotes — descartar

- Código: 11 arquivos, 24 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor Express com uma única rota GET que devolve citações aleatórias — `server.js` · `app.get`
✓ Repositório de citações só sorteia itens de um array fixo — `quotesRepository.js` · `getRandom`
✓ Dataset estático de citações embutido como módulo CommonJS — `quotes.js` · `module.exports`
✓ CORS liberado para qualquer origem em todas as rotas — `server.js` · `Access-Control-Allow-Origin`
✗ Configuração de deploy na Vercel, sem testes nem CI além de funding — `vercel.json` · `vercel.json`

### steipete/camsnap — descartar

- Código: 97 arquivos, 23 KB; linguagens: go 40 arq., h 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Go com cobra que orquestra subcomandos de captura de câmeras — `cmd/camsnap/main.go` · `NewRootCommand`
✓ Captura de frames de webcams do macOS via AVFoundation com cgo, incluindo sessão persistente e captura de frame único — `internal/avf/avf.go` · `CaptureFrame`
✓ Construção de argumentos ffmpeg para snapshot, clipe, detecção de mudança de cena e probe de saúde — `internal/capture/args.go` · `WatchArgs`
✓ Resolução de configuração de câmera com precedência flag/config/default para fontes RTSP ou locais — `internal/capture/resolve.go` · `Resolve`
✓ Cliente RTSP próprio em Go — `internal/rtspclient/client.go` · `client`
✓ Subcomando de gravação de clipe que verifica ffmpeg no PATH e aplica timeout — `internal/cli/clip.go` · `newClipCmd`
✓ Controle PTZ de câmeras com backends por plataforma — `internal/cli/ptz.go` · `ptz`
✗ Descoberta de dispositivos de vídeo com backends por plataforma (Linux/darwin/stub) — `internal/cli/devices_linux.go` · `devices_linux`

### nandhakishorm/la — indisponível

repositório inexistente ou privado

### netoferraz/py-lexm — indisponível

repositório inexistente ou privado

### nirdiamant/genai_a — indisponível

repositório inexistente ou privado

### openclaudecode/openc — indisponível

repositório inexistente ou privado

### org/repo — indisponível

repositório inexistente ou privado

### oss/mindforger — indisponível

repositório inexistente ou privado

### pencil/open-pencil — indisponível

repositório inexistente ou privado

### peterskoett/self-i — indisponível

repositório inexistente ou privado

### projects/ob1 — indisponível

repositório inexistente ou privado

### rlafuente/d9d92a90164e8d560fde027eca9844e4 — indisponível

repositório inexistente ou privado

### rohitg00/2067ab416f7bbe447c1977edaaa681e2 — indisponível

repositório inexistente ou privado

### rooveterinary/supercontext — indisponível

repositório inexistente ou privado

### rphobbyist/neuronmapping — indisponível

repositório inexistente ou privado

### rs/topcoat — indisponível

repositório inexistente ou privado

### ruvnet/15c6ef556be49e173ab0ecd6d252a7b9 — indisponível

repositório inexistente ou privado

### saas/app — indisponível

repositório inexistente ou privado

### settings/tokens — indisponível

repositório inexistente ou privado

### sh/dyad — indisponível

repositório inexistente ou privado

### sh/nvm — indisponível

repositório inexistente ou privado

### sh/ruff — indisponível

repositório inexistente ou privado

### sillytavern/sillytave — indisponível

repositório inexistente ou privado

### silverbulletmd/sil — indisponível

repositório inexistente ou privado

### software/qm — indisponível

repositório inexistente ou privado

### solutions/meetily — indisponível

repositório inexistente ou privado

### sovareq/savings-mirror — indisponível

repositório inexistente ou privado
