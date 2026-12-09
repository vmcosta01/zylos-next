# Catálogo — lote 809

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 1 · descartar 49 · tempo do lote: 8 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [human-agent-society/reef-client](https://github.com/human-agent-society/reef-client) | garimpar | SDK Python real e bem testado, mas é um cliente de serviço de avaliação/treinamento externo (Reef); só mecanismos de protocolo (SSE, folding, recibo, sidecar proxy) valem como referência, não como dependência. |
| 2 | [human-agent-society/.github](https://github.com/human-agent-society/.github) | descartar | O repositório não contém nenhum arquivo de código (0 arquivos, 0 KB, nenhuma linguagem); é apenas vazio/docs de organização GitHub, sem nada aproveitável. |
| 3 | [sjtu-ipads/bamboo](https://github.com/sjtu-ipads/bamboo) | descartar | Repositório sem nenhum código real: apenas LICENSE, README.md e uma figura SVG, sem funções, structs ou mecanismo aproveitável. |
| 4 | [sjtu-ipads/cloud-operating-systems](https://github.com/sjtu-ipads/cloud-operating-systems) | descartar | Projeto de curso (minik8s em Go, Kubernetes caseiro com etcd/rabbitmq/gin): não há nenhum mecanismo de agentes de IA, RAG, MCP ou execução de código para agentes; domínio e linguagem distantes do zylos e sem licença no repositório. |
| 5 | [sjtu-ipads/cocytus](https://github.com/sjtu-ipads/cocytus) | descartar | É um fork do memcached em C (2016) que adiciona armazenamento com paridade/erasure coding, sem relação com agentes de IA, Rust ou qualquer área do plano do zylos. |
| 6 | [sjtu-ipads/copier](https://github.com/sjtu-ipads/copier) | descartar | Benchmarks de rede em C (TLS/Redis) medindo uma syscall de cópia zero do kernel customizado; nada relacionado a agentes de IA em Rust e nada reaproveitável ao zylos. |
| 7 | [sjtu-ipads/coremu](https://github.com/sjtu-ipads/coremu) | descartar | Framework C de 2010 para emulação paralela de múltiplos núcleos (QEMU/SeaBIOS), sem relação com agentes de IA, Rust ou qualquer subsistema do zylos. |
| 8 | [sjtu-ipads/desearch](https://github.com/sjtu-ipads/desearch) | descartar | Motor de busca descentralizada em C/C++ sobre SGX enclaves e Redis — domínio, linguagem e arquitetura sem nenhuma sobreposição com o zylos; grosso do repositório é código vendado (kanban=Redis, sphinx, hiredis, ed25519). |
| 9 | [sjtu-ipads/dgc-artifacts](https://github.com/sjtu-ipads/dgc-artifacts) | descartar | Artifacts de pesquisa acadêmica sobre GC distribuído em JVM (Java/C++/HotSpot), sem relação com agentes de IA em Rust; nada reaproveitável ao zylos. |
| 10 | [sjtu-ipads/disb](https://github.com/sjtu-ipads/disb) | descartar | Framework C++ de benchmark de inferência de DNN (TensorRT/TensorFlow Serving/Triton) com CUDA; nada tem a ver com agentes de IA em Rust nem com qualquer subsistema do zylos. |
| 11 | [sjtu-ipads/drtm](https://github.com/sjtu-ipads/drtm) | descartar | Banco de dados transacional distribuído em C++ (HTM+RDMA, LevelDB fork) de pesquisa acadêmica de 2015, sem qualquer relação com agentes de IA em Rust; além disso, duas âncoras anteriores não conferiram no código. |
| 12 | [sjtu-ipads/drtmh](https://github.com/sjtu-ipads/drtmh) | descartar | Sistema C++ de transações distribuídas em memória com RDMA/HTM (DrTM/NOCC) e benchmarks TPC-C/TPC-E/SmallBank — nada relacionado a agentes de IA, gateways de modelo, MCP/ACP, sandbox de código, memória/RAG ou coordenação de agentes; além disso não tem arquivo de licença. |
| 13 | [sjtu-ipads/dst](https://github.com/sjtu-ipads/dst) | descartar | Código C++/Python de benchmarks acadêmicos de transações distribuídas (DrTM/Rococo, TPC-C/TPC-E, RDMA), sem qualquer relação com agentes de IA em Rust do zylos. |
| 14 | [sjtu-ipads/eunomia](https://github.com/sjtu-ipads/eunomia) | descartar | Pesquisa acadêmica em C++ sobre índices em memória (RTM/HTM sobre LevelDB fork), sem relação com agentes de IA, sem licença e com boost vendado |
| 15 | [sjtu-ipads/fgnn-artifacts](https://github.com/sjtu-ipads/fgnn-artifacts) | descartar | Sistema C++/CUDA/Python de treinamento de GNNs em GPU (artefatos de paper), sem qualquer relação com agentes de IA, Rust ou os domínios do zylos. |
| 16 | [sjtu-ipads/fisslock](https://github.com/sjtu-ipads/fisslock) | descartar | Pesquisa acadêmica em C/C++ de travas distribuídas via RDMA e switch P4 programável (Tofino) — sem Rust, sem relação com agentes de IA, sem licença. |
| 17 | [sjtu-ipads/gnnlab](https://github.com/sjtu-ipads/gnnlab) | descartar | Sistema C++/CUDA de treinamento de GNN (sampling de grafos em GPU) para benchmark acadêmico, sem relação com agentes de IA em Rust do zylos. |
| 18 | [sjtu-ipads/gpu-graph-ann](https://github.com/sjtu-ipads/gpu-graph-ann) | descartar | Biblioteca CUDA de busca vetorial aproximada (cuVS) com bindings Rust finos; GPU-dependente e sem relação com agentes de IA — o RAG do zylos já usa sqlite-vec/ONNX local. |
| 19 | [sjtu-ipads/hackwrench](https://github.com/sjtu-ipads/hackwrench) | descartar | Banco de dados transacional distribuído em C++ (pesquisa de sistema de transações, TPC-C/YCSB), sem relação com agentes de IA e sem licença definida. |
| 20 | [sjtu-ipads/hedb](https://github.com/sjtu-ipads/hedb) | descartar | Banco de dados criptografado em C/C++ com TEE (SGM/TrustZone) e KLEE — área sem relação com o zylos e em linguagem que não entra no workspace Rust. |
| 21 | [sjtu-ipads/jade-artifacts](https://github.com/sjtu-ipads/jade-artifacts) | descartar | Benchmarks JVM de pesquisa em coletor de lixo (Java/shell/Python, DaCapo/YCSB/HBase); nenhum código Rust nem mecanismo aproveitável para agentes de IA. |
| 22 | [sjtu-ipads/kernel-twinfunction](https://github.com/sjtu-ipads/kernel-twinfunction) | descartar | Repositório sem código real: é apenas um corpus de patches do Linux/FreeBSD para estudo de correção automática de bugs (Coccinelle/aprendizado), sem nenhum projeto Rust, agente, gateway ou mecanismo aproveitável pelo zylos. |
| 23 | [sjtu-ipads/krcore-artifacts](https://github.com/sjtu-ipads/krcore-artifacts) | descartar | Infraestrutura de RDMA em Rust no kernel Linux (KRdmaKit), sem qualquer relação com agentes de IA, gateway de modelos, sandbox de ferramentas ou qualquer componente do zylos. |
| 24 | [sjtu-ipads/kunserve](https://github.com/sjtu-ipads/kunserve) | descartar | Motor de inferência LLM em Python sobre Ray (infra de serving multi-GPU de pesquisa, sem licença), sem mecanismo reaproveitável pelo plano zylos, que já cobre provedores locais e gateway. |
| 25 | [sjtu-ipads/librdpma](https://github.com/sjtu-ipads/librdpma) | descartar | Código C/C++ de pesquisa acadêmica sobre RDMA/NVM e transações distribuídas (DrTM/TPCC), sem qualquer relação com agentes de IA, Rust ou qualquer mecanismo do zylos. |
| 26 | [sjtu-ipads/metaattention](https://github.com/sjtu-ipads/metaattention) | descartar | Projeto Python/CUDA/Triton de geração e ajuste de kernels de atenção para GPU (H100/MI250/A100), sem nenhum mecanismo aplicável a um agente de IA em Rust; nada no plano cobre ou pede kernels de atenção. |
| 27 | [sjtu-ipads/on-demand-remote-paging](https://github.com/sjtu-ipads/on-demand-remote-paging) | descartar | Sistema C de paging remoto via RDMA/InfiniBand (kernel-bypass, mlx5, memória de usuário) sem qualquer relação com agentes de IA, e sem arquivo de licença no topo do repositório. |
| 28 | [sjtu-ipads/os-course-lab](https://github.com/sjtu-ipads/os-course-lab) | descartar | Repositório de laboratório didático de ICS (bomb, CPU, cache, sockets, y64) mais um agente pedagógico em Python; nada que o plano do zylos ainda não cubra. |
| 29 | [sjtu-ipads/phoenixos](https://github.com/sjtu-ipads/phoenixos) | descartar | PhOS é um sistema C++/CUDA de checkpoint/migração de estado de GPU (remoting de APIs CUDA/cuBLAS), sem relação com agentes de IA em Rust do zylos; o pouco de Rust é um patcher de PTX de nicho. |
| 30 | [sjtu-ipads/phoenixos-remoting](https://github.com/sjtu-ipads/phoenixos-remoting) | descartar | Código real e substancial, mas é um sistema de remoting de APIs CUDA (hijack de CUDA/cuDNN/cuBLAS via canais shm/TCP/RDMA) — nada relacionado a agentes de IA, gateway de modelos, MCP/ACP ou coordenadores, sem licença declarada. |
| 31 | [sjtu-ipads/pipellm](https://github.com/sjtu-ipads/pipellm) | descartar | É um hook CUDA/OpenSSL em C++ para acelerar criptografia AES-GCM de transferências de memória em inferência de LLM, sem relação com Rust, agentes, MCP, RAG ou qualquer componente do zylos. |
| 32 | [sjtu-ipads/reef](https://github.com/sjtu-ipads/reef) | descartar | Código C++/HIP/CUDA real para escalonamento GPU de inferência DNN com preempção de kernels — nada relacionado a agentes de IA em Rust no zylos. |
| 33 | [sjtu-ipads/reef-artifacts](https://github.com/sjtu-ipads/reef-artifacts) | descartar | Sistema C++ de escalonamento de inferência em GPU (OpenCL/ROCm) para servidores, sem qualquer relação com agentes de IA em Rust; o grosso do repositório é o runtime ROCm/ROCclr embutido como submódulo. |
| 34 | [sjtu-ipads/serverlessbench](https://github.com/sjtu-ipads/serverlessbench) | descartar | É um benchmark acadêmico de FaaS (serverless) em Python/Java/JS/C para medir latência e custo em plataformas como OpenWhisk — nada reaproveitável para um projeto Rust de agentes de IA. |
| 35 | [sjtu-ipads/skvm](https://github.com/sjtu-ipads/skvm) | descartar | CLI TypeScript de benchmark/compilação de skills para harnesses de agentes externos (bench, profiling, JIT-boost), sem mecanismo reaproveitável que o plano do zylos não cubra já em F27/F30/F34/F36/F37. |
| 36 | [sjtu-ipads/skvm-data](https://github.com/sjtu-ipads/skvm-data) | descartar | Coleção de dados de benchmark (JSONs de perfis de modelos) e skills em Python/Bash/Markdown para um harness de agentes; nada em Rust e nenhum mecanismo reaproveitável ao zylos. |
| 37 | [sjtu-ipads/smallthinker](https://github.com/sjtu-ipads/smallthinker) | descartar | O repositório não contém código nenhum: só LICENSE, README, uma figura e o PDF do relatório técnico, sem nenhum mecanismo executável para avaliar ou reaproveitar. |
| 38 | [sjtu-ipads/spars-artifacts](https://github.com/sjtu-ipads/spars-artifacts) | descartar | Código C++/C de renderização Android com Vulkan (artefato de pesquisa SPARS) — nada de agentes de IA, gateways, sandbox Rust ou qualquer mecanismo do zylos; a maior parte da árvore é build cru (.cxx, .gradle, objetos .o). |
| 39 | [sjtu-ipads/sqldriller](https://github.com/sjtu-ipads/sqldriller) | descartar | Pesquisa acadêmica em Python para refinar rótulos gold de benchmarks text-to-SQL (Spider/BIRD) com contraexemplos e GPT; nada reutilizável para agentes de IA em Rust. |
| 40 | [sjtu-ipads/sqlsolver](https://github.com/sjtu-ipads/sqlsolver) | descartar | Resolvedor SMT de equivalência/superoptimização de SQL em Java com Z3; nada com agentes, gateway, ferramentas ou protocolos que o zylos reaproveite. |
| 41 | [sjtu-ipads/sqlsolver-artifacts](https://github.com/sjtu-ipads/sqlsolver-artifacts) | descartar | Artefato acadêmico Java/Lean de verificação de equivalência SQL (benchmarks de otimização de consultas), sem qualquer mecanismo reaproveitável para agentes de IA em Rust e sem licença declarada. |
| 42 | [sjtu-ipads/ugache](https://github.com/sjtu-ipads/ugache) | descartar | Biblioteca C++/CUDA de cache colaborativo para treinamento distribuído de GNN/DLR em GPU — sem qualquer relação com agentes de IA, gateway de modelos ou qualquer componente do zylos. |
| 43 | [sjtu-ipads/ugache-artifacts](https://github.com/sjtu-ipads/ugache-artifacts) | descartar | Biblioteca C++/CUDA de cache colaborativo de embeddings para treinamento de GNN (herdeira do SamGraph), sem qualquer relação com agentes de IA, Rust ou o escopo do zylos. |
| 44 | [sjtu-ipads/vegito](https://github.com/sjtu-ipads/vegito) | descartar | Banco de dados HTAP em C++ com RDMA de artigo acadêmico (DrTM/VEGITO), sem relação com agentes de IA em Rust; mecanismos (corotinas boost, memstore RDMA, índices) não são reaproveitáveis ao zylos. |
| 45 | [sjtu-ipads/wukong](https://github.com/sjtu-ipads/wukong) | descartar | Banco de dados RDF/SPARQL distribuído em C++ com RDMA e MPI — código real e bem feito, mas sem qualquer relação com agentes de IA, gateway de modelos, MCP ou o domínio do zylos. |
| 46 | [sjtu-ipads/wukong-cube](https://github.com/sjtu-ipads/wukong-cube) | descartar | Banco de dados de grafos RDF distribuído em C++ (SPARQL, RDMA, MPI), sem qualquer relação com agentes de IA, MCP, gateway de modelos ou qualquer área do plano do zylos. |
| 47 | [sjtu-ipads/wukong-g](https://github.com/sjtu-ipads/wukong-g) | descartar | Banco de dados de grafos RDF/SPARQL distribuído em C++ com RDMA e GPU (pesquisa acadêmica de 2016-2021), sem qualquer relação com agentes de IA, gateway de modelos ou o ecossistema Rust do zylos. |
| 48 | [sjtu-ipads/xstore](https://github.com/sjtu-ipads/xstore) | descartar | Sistema de armazenamento KV acadêmico em C++ com RDMA e índices aprendidos (OSDI'20); código real e testado, mas sem nenhuma relação com agentes de IA, gateway de modelos ou qualquer componente do zylos, além de não ter licença. |
| 49 | [snapotter-hq/cloudron-snapotter](https://github.com/snapotter-hq/cloudron-snapotter) | descartar | É apenas empacotamento Cloudron (shell + Docker) de um app Node/Python de processamento de imagens com IA; não há código Rust, gateway de modelos, agentes nem MCP — nada aproveitável. |
| 50 | [snapotter-hq/unraid-community-apps](https://github.com/snapotter-hq/unraid-community-apps) | descartar | Não há nenhum código real: só 7 arquivos de empacotamento (README, LICENSE, imagens, templates XML de app do Unraid), sem bytes de código em nenhuma linguagem. |

## Detalhe por repositório

### human-agent-society/reef-client — garimpar

- Código: 25 arquivos, 127 KB; linguagens: py 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco diretamente: é Python e gira em torno de um serviço externo de treinamento/avaliação. Como referência, o StreamFold/SSEFrameDecoder e o cabeçalho de recibo por chamada (x-reef-agent-record-id) dialogam com o rastro e com 35.1; o sidecar com sessões endereçáveis por prefixo de path é um padrão interessante para o gateway. O harness com plugin no agente externo é redundante com 27.9–27.12.
- Já no plano: parcial: 35.1 (recibos de execução), 14.6 (rastro), 27.9-27.12 (agentes externos), F18/F25 (gateway servindo clientes); o fold de SSE e a heurística has_tools não têm item dedicado

✓ Cliente HTTP só-stdlib para o serviço Reef: cria cenários, lê contratos com report_schema e valida relatórios contra JSON Schema (draft 2020-12) localmente antes de enviar — `reef_client/client.py` · `check_schema_value`
✓ Laço ask/observe/report com espera paginada por commit de treinamento, com cursor e timeout — `reef_client/client.py` · `wait_for_commit`
✓ Decodificador SSE byte a byte que lida com CR/LF/CRLF sem alterar bytes, reutilizável para streaming de provedores — `reef_client/provider_protocol.py` · `SSEFrameDecoder`
✓ Protocolo de fio de provedores (Chat Completions, Responses, Anthropic Messages) com rotas de chamada de modelo, cabeçalhos por dialeto e fold de stream em resposta não-streamada — `reef_client/provider_protocol.py` · `StreamFold`
✓ Sidecar local que o agente usa como base_url OpenAI-compatível: encaminha para upstream, marca sessão por cabeçalho e captura turnos em store limitada, com sessões endereçáveis por prefixo /s/{id} — `reef_client/serve.py` · `ServeConfig`
✓ Heurística para distinguir chamadas do laço principal (com tools) de tarefas laterais do harness na captura — `reef_client/serve.py` · `has_tools`
✓ Importação resumível de JSONL com lotes limitados por bytes, checkpoint ligado ao checksum do arquivo, lock exclusivo e reenvio com IDs deduplizáveis — `reef_client/record_import.py` · `import_records_file`
✓ CLI de harness que instala o artefato como plugin do agente (ex.: claude plugin install), intercepta o binário do agente via PATH e sincroniza arquivos alterados com lock de sessão — `reef_client/harness.py` · `route_through_reef`

### human-agent-society/.github — descartar

- Código: 0 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore do repositório está vazia: nenhum arquivo listado e nenhum código em nenhuma linguagem — `.` · `(inexistente — não há símbolos)`
✗ O resumo indica explicitamente que não há arquivo de código encontrado nos trechos centrais — `.` · `(inexistente — não há símbolos)`
✗ Não há arquivo de licença no repositório — `.` · `(inexistente — não há símbolos)`

### sjtu-ipads/bamboo — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há trechos de arquivos centrais com símbolos (nenhum arquivo de código encontrado) — `LICENSE` · `LICENSE`
✗ A árvore contém só três arquivos, todos não-código: licença, README e uma imagem SVG de CDF — `README.md` · `README.md`
✗ Nenhum arquivo de código foi encontrado em nenhuma linguagem (bytes de código: nenhuma), tamanho total 0 KB — `figures/cdf.svg` · `figures/cdf.svg`
✗ É material de paper (figura cdf.svg), não projeto executável — `figures/cdf.svg` · `cdf.svg`

### sjtu-ipads/cloud-operating-systems — descartar

- Código: 240 arquivos, 16 KB; linguagens: go 111 arq., sh 17 arq., py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas example-minik8s/LICENSE, sem licença identificada no nível raiz))
- Serve ao zylos: nada
- Já no plano: não

✓ API server HTTP em Go com rotas CRUD de Pod, ReplicaSet, Node, HPA, Service, Endpoints, DNS, PV/PVC — `example-minik8s/pkg/apiserver/server/server.go` · `setupRoutes`
✓ Objetos da API declarados como structs Go (pod, node, service, workflow, função serverless) — `example-minik8s/pkg/apiobject/apiobject.go` · `APIObject`
✓ Kubelet com PLEG, probes e runtime de containers via cliente Docker — `example-minik8s/pkg/kubelet/kubelet/kubelet.go` · `Kubelet`
✓ Controladores de reconciliação para ReplicaSet, HPA, PV/PVC e DNS — `example-minik8s/pkg/controller/controller_manager/controller.go` · `ControllerManager`
✓ Componente serverless que registra funções, dispara por trigger e executa workflows via RabbitMQ — `example-minik8s/pkg/serverless/server/server.go` · `serverlessServer`
✓ Funções serverless em Python expostas como Flask na porta 8082 — `example-minik8s/pkg/serverless/app/main.py` · `execute_function`
✓ Persistência direta em etcd com prefixos de chave e snapshot/restore por script bash — `example-minik8s/pkg/etcd/client.go` · `EtcdCli`
✗ Proxy de rede com regras iptables estilo kube-proxy — `example-minik8s/pkg/kube-proxy/iptables_util.go` · `IPTablesHandler`

### sjtu-ipads/cocytus — descartar

- Código: 154 arquivos, 31 KB; linguagens: c 26 arq., h 23 arq., sh 3 arq.; licença detectada: COPYING: Copyright (c) 2003, Danga Interactive, Inc. All rights reserved. (modelo: Apache License 2.0 (cabeçalhos IPADS 2016) sobre código do memcached com Copyright Danga Interactive 2003 (COPYING); parte BSD via LICENSE)
- Serve ao zylos: nada
- Já no plano: não

✓ O projeto é um fork do memcached em C com compilação condicional ENABLE_COCYTUS que cria uma hashtable por shard para servidores de paridade — `assoc.c` · `switch_hashtable`
✓ Mantém a estrutura completa do memcached original (slabs, itens, threads, SASL) herdada do Danga Interactive — `slabs.c` · `slabs`
✓ Implementa árvore AVL própria para ordenação de itens, reaproveitada do código de multiversioning — `avltree.c` · `avl_insert`
✓ Fila de operações bloqueadas para coordenar esperas de unidades de recuperação entre shards — `bop_queue.c` · `bop_queue_add`
✓ Módulo de recuperação de dados com fila de réplicas, parte do mecanismo de tolerância a falhas do armazenamento — `recovery.c` · `recovery`
✓ Configuração de shards e geração de topologia para os servidores de paridade — `shard.gen.sh` · `shard.gen.sh`
✓ Testes herdados do memcached em Perl via Test::More, não cobrindo a lógica nova de paridade de forma dedicada — `t/lib/MemcachedTest.pm` · `MemcachedTest`

### sjtu-ipads/copier — descartar

- Código: 9456 arquivos, 746 KB; linguagens: h 2006 arq., c 1829 arq., sh 307 arq., cc 285 arq., java 126 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Bench de servidor TLS que, ao compilar com COPIER, troca recv por uma syscall customizada NR_RECVFROM_COPYER (número 600) com descritor de buffer compartilhado via mmap — `libs/openssl/baseline/server.c` · `arecv`
✓ Funções que criam/removem/vinculam uma fila de cópia no kernel via syscalls 602/603/605 sobre um fd dedicado — `libs/openssl/copier/server.c` · `createCpThread`
✓ Leitura do BIO do OpenSSL decide entre recv síncrono e a syscall de cópia assíncrona conforme o tamanho (limiar de 16384 bytes) — `libs/openssl/copier/server.c` · `bio_read`
✓ Variante do Redis 6.2 modificada para usar o mecanismo, com fila de cópia declarada como globais no servidor — `redis/redis-6.2-copier-get/src/server.c` · `syncQueueCtx`
✓ O server.h do Redis modificado inclui diretamente o cabeçalho do mecanismo de cópia — `redis/redis-6.2-copier-get/src/server.h` · `copier.h`
✓ Laço de echo com poll + ioctl(FIONREAD) + SSL_read cronometrado com clock_gettime apenas para medir latência de recv — `libs/openssl/baseline/server.c` · `bio_ctrl`
✗ Suite é benchmark comparativo (baseline vs copier vs io_uring) de recv/send por syscall, com scripts por variante e código C/Java/h — sem nenhuma lógica de agente, gateway ou protocolo de IA — `micro/syscall/recv/io_uring.c` · `normal.c`

### sjtu-ipads/coremu — descartar

- Código: 149 arquivos, 21 KB; linguagens: c 67 arq., h 49 arq., py 6 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (cabeçalhos LGPL-2.1 nos arquivos próprios; SeaBIOS embutido tem COPYING próprio))
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca C que orquestra núcleos de CPU emulados como threads pthread com pausa e retomada coordenada — `main/core.c` · `coremu_run_all_cores`
✓ Primitivas atômicas x86-64 escritas em assembly inline (cmpxchg, xadd, mfence), só para Linux/i386 — `incl/coremu-atomic.h` · `atomic_compare_exchange16b`
✓ Template de atomics gerado por macro para larguras de 8 a 64 bits — `incl/atomic-template.h` · `coremu_glue`
✓ Estrutura de core por thread com fila de interrupção e estado de execução — `main/core.h` · `CMCore`
✓ Configuração por macros de sinais POSIX para timer, alarme e interrupções do emulador — `incl/coremu-config.h` · `TIMERRTSIG`
✓ Vender o SeaBIOS inteiro embutido no repositório (BIOS de firmware x86), não código próprio de agente — `bios/seabios/src/boot.c` · `boot`
✓ Utilitário de monitor/debug do emulador via linha de comando — `utils/monitor.c` · `monitor`
✓ Fila de interrupções por núcleo com mutex error-check — `main/core.c` · `coremu_pause_core`

### sjtu-ipads/desearch — descartar

- Código: 1168 arquivos, 425 KB; linguagens: h 257 arq., c 198 arq., cpp 85 arq., hpp 44 arq., sh 25 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (apenas licenças de código vendado: BSD Redis, GPL hiredis/jemalloc, MIT httpserver.h))
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline distribuído com papéis crawler/indexer/reducer/querier/manager/auditor, despachados por argumento de linha de comando — `executor/App/main.cpp` · `crawler_loop`
✓ Coordenação via instância Redis como fila de tarefas (kanban) — `manager/main.cpp` · `manager`
✓ Versão do executor que roda dentro de enclaves Intel SGX, com ORAM (ZeroTrace) para índice e digest — `sgx-executor/App/App.cpp` · `ZeroTrace_Init`
✓ Configuração de papéis, sharding de índice e épocas por macros — `config.hpp` · `INDEX_POOL_MAX`
✓ Benchmark HTTP em Go de requisições de consulta com embaralhamento de palavras-chave — `bench/bench.go` · `main`
✗ Enclaves separadas por papel (crawler, indexer, querier, reducer, witness) com chaves dentro do enclave — `executor/Enclave/enclave_key.cpp` · `enclave_key`
✗ Auditoria local no cliente do buscador — `client/local_auditor.cpp` · `local_auditor`

### sjtu-ipads/dgc-artifacts — descartar

- Código: 64438 arquivos, 129 KB; linguagens: java 13635 arq., hpp 1902 arq., cpp 1553 arq., h 859 arq., c 823 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (subárvores JDK/DaCapo carregam GPL-2.0/classpath próprias, mas o repositório raiz não declara licença))
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de benchmarking que roda workloads Java (H2, DaCapo, HBase, SPECjbb) contra variantes de GC (g1, shenandoah, dgc-shm, dgc-rdma) com lock por flock e limpeza de processos órfãos — `run.sh` · `_kill_zombies`
✓ Árvore inteira do JDK 17 com HotSpot embutida (fontes C++ do compilador C2), ex. o compilador ADL do HotSpot — `jdk17-snic-gc/src/hotspot/share/adlc/main.cpp` · `ADLParser`
✓ Runtimes do compilador C2 do HotSpot com stubs gerados para alocação e exceções — `jdk17-snic-gc/src/hotspot/share/opto/runtime.cpp` · `OptoRuntime::generate`
✓ Declaração do runtime C2 com contadores nomeados de profiling de locks — `jdk17-snic-gc/src/hotspot/share/opto/runtime.hpp` · `NamedCounter`
✓ Launcher nativo do JDK que processa argumentos e chama JLI_Launch — código de infraestrutura de JVM, não de agentes — `jdk17-snic-gc/src/java.base/share/native/launcher/main.c` · `JLI_Launch`
✓ Bindings JNI triviais de java.lang.Runtime (freeMemory, gc) — `jdk17-snic-gc/src/java.base/share/native/libjava/Runtime.c` · `Java_java_lang_Runtime_freeMemory`
✓ Benchmarks DaCapo vendidos como artefatos de dados (configs, patches, checksums), sem lógica de agentes — `dacapo-bench/benchmarks/bms/cassandra/build.xml` · `project`

### sjtu-ipads/disb — descartar

- Código: 204 arquivos, 14 KB; linguagens: cpp 25 arq., h 23 arq., sh 2 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Suite de benchmark que carrega workload JSON e roda clientes de inferência, gerando relatório — `src/benchmark.cpp` · `BenchmarkSuite`
✓ Analisador que mede latências por fase (preprocess, infer, copy) e throughput em req/s — `src/analyzer.cpp` · `BasicAnalyzer::generateReport`
✓ Integração com TensorRT: constrói engine CUDA a partir de ONNX com perfis de otimização — `benchmarks/frameworks/tensorrt/src/engine.cpp` · `TensorRTEngine::TensorRTEngine`
✓ Cliente benchmark para TensorFlow Serving via protos — `benchmarks/frameworks/tfserving/src/tfclient.cpp` · `tfClientFactory`
✓ Cliente benchmark para Triton Inference Server — `benchmarks/frameworks/triton/src/tritonclient.cpp` · `tritonClientFactory`
✓ Script de entrada que escolhe o binário por framework (trt/tfs/triton) — `run.sh` · `run.sh`
✓ Amostra customizada que usa a factory de cliente do Reef — `samples/reef/main.cpp` · `reef_client_factory`
✗ Modelos ONNX/SavedModel e workloads de imagem pré-empacotados no repo — `benchmarks/models/models.config` · `models.config`

### sjtu-ipads/drtm — descartar

- Código: 130 arquivos, 56 KB; linguagens: h 72 arq., cc 36 arq., py 2 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 (LICENSE-2.0.txt presente, mas sem cabeçalho de licença no projeto))
- Serve ao zylos: nada
- Já no plano: não

✓ Camada transacional distribuída com conjuntos de leitura/escrita, locks remotos e leases sobre RDMA — `db/dbsstx.h` · `DBSSTX`
✓ Transação raw sobre memstore local cuja camada transacional é essencialmente vazia (Begin/Abort/End triviais) — `db/dbrawtx.cc` · `DBRAWTX`
✓ Comunicação entre nós via ZeroMQ com sockets ZMQ_PULL/ZMQ_PUSH e portas derivadas de hash(pid,nid) — `db/network_node.h` · `Network_Node`
✓ Gerenciador de snapshot serializado por época com thread de atualização em pthread — `db/snapshotmanage.cc` · `SSManage`
✓ Travessia de índice RDMA sobre hash encadeado para localizar registros locais ou remotos — `db/dbsstx.cc` · `chain_travel`
✓ Travessia alternativa sobre hash cuckoo em memória RDMA — `db/dbsstx.cc` · `cuckoo_travel`
✓ Orquestração de benchmark TPC-C por SSH em máquinas fixas com Python 2 (commands, print statement) — `run.py` · `start_server`

### sjtu-ipads/drtmh — descartar

- Código: 444 arquivos, 19 KB; linguagens: h 239 arq., cc 46 arq., cpp 33 arq., hpp 31 arq., py 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas cabeçalho Apache 2.0 no trecho de src/framework/main.cc))
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de benchmarks OLTP distribuído (TpccTest, TpceTest, MicroTest, BankTest, GraphTest) selecionado por linha de comando, não um serviço de agentes — `src/framework/main.cc` · `TpccTest`
✓ Fila circular single-producer/single-consumer de mensagens entre threads, utilitária de rede — `src/core/commun_queue.hpp` · `SingleQueue`
✓ Worker TPC-C com cache local de transações — carga de benchmark, não ferramenta de agente — `src/app/tpcc/tpcc_worker.cc` · `tpcc_worker`
✓ Geração de dados TPC-E embutida (EGen), código de benchmark padrão do mercado — `src/app/tpce/egen/EGenGenerateAndLoad.cpp` · `EGenGenerateAndLoad`
✓ Scripts Python só para orquestrar SSH/implantação em servidores e AWS — `scripts/cmd.py` · `ConnectProxy`
✓ Parsing de arquivo de hosts XML para montar a rede do cluster — `src/core/config.hpp` · `parse_network`
✓ Corrotinas via boost para workers, mecanismo de baixo nível sem relação com IA — `src/all.h` · `coroutine_func_t`
✗ Núcleo é um scheduler RDMA com workers e RPC próprio em C++ — `src/core/rdma_sched.h` · `rdma_sched`

### sjtu-ipads/dst — descartar

- Código: 37192 arquivos, 111 KB; linguagens: js 7345 arq., h 2175 arq., cc 1371 arq., hpp 1174 arq., cpp 1078 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Runner de benchmarks distribuídos que seleciona workloads TPC-C, TPC-E, SmallBank, micro e graph via flag de linha de comando — `drtm-dst/src/framework/main.cc` · `main`
✓ Worker TPC-C sobre infraestrutura RDMA/corotinas do DrTM — `drtm-dst/src/app/tpcc/tpcc_worker.cc` · `tpcc_worker`
✓ Geração de dados do benchmark TPC-E reimplementada em C++ (EGen) — `drtm-dst/src/app/tpce/egen/EGenGenerateAndLoad.cpp` · `EGenGenerateAndLoad`
✓ Motor de agendamento RDMA do núcleo do sistema — `drtm-dst/src/core/rdma_sched.cc` · `rdma_sched`
✓ Estrutura de grafo de dependências de transações com SCC e ordenação topológica (controle de concorrência Rococo) — `rococo-dst/deptran/graph.hpp` · `strong_connect`
✓ Serialização do grafo de transações em Marshal para comunicação RPC — `rococo-dst/deptran/graph.cc` · `GraphMarshaler`
✓ Harness Python de medição de latência/TPS percentil para experimentos — `rococo-dst/run.py` · `TxnInfo`
✓ Vendoring de código de terceiros (regex do MySQL) apenas como parte dos experimentos — `mysql-dst/mysql-cluster/regex/engine.c` · `matcher`

### sjtu-ipads/eunomia — descartar

- Código: 928 arquivos, 93 KB; linguagens: hpp 241 arq., h 137 arq., cc 100 arq., sh 29 arq., py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (cabeçalhos boost sob Boost Software License 1.0 e trechos LevelDB sob BSD))
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore B+ em memória que faz inserção via transação de hardware RTM (_xbegin via RTMArenaScope) — `bplustree/bplustree.h` · `Insert_rtm`
✓ Variante de B+-tree com folhas segmentadas (Leaf_Seg) e filtros de Bloom por folha, classe derivada de Memstore do leveldb — `memstore_eunotree.h` · `MemstoreEunoTree`
✓ Interface de iterator sobre a árvore em memória (Seek, SeekPrev, SeekToFirst) — `memstore_eunotree.h` · `Iterator`
✓ Fork do LevelDB com builder de SSTable intacto e namespaces leveldb — `db/builder.cc` · `BuildTable`
✓ Vendoring integral dos cabeçalhos boost (config, type_traits, pool), não é código do projeto — `boost/static_assert.hpp` · `BOOST_STATIC_ASSERT`
✓ Componente de coleta de lixo/epoch do fork — `db/gcqueue.cc` · `gcqueue`
✗ Camada de transações sobre o LevelDB com implementação por template — `db/dbtransaction_template.h` · `dbtransaction`
✗ Estruturas de memstore auxiliares: hashtable e skiplist lock-free próprios do fork — `db/hashtable_template.h` · `hashtable`

### sjtu-ipads/fgnn-artifacts — descartar

- Código: 326 arquivos, 59 KB; linguagens: cc 62 arq., py 53 arq., h 41 arq., sh 10 arq., java 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução de amostragem/treino de grafos em C++ com fila de tarefas e pool de workspaces — `samgraph/common/task_queue.cc` · `task_queue`
✓ Pipeline de treino GNN distribuído com cache e shuffler alinhado entre hosts — `samgraph/common/dist/dist_shuffler_aligned.cc` · `dist_shuffler_aligned`
✓ Treino multi-GPU com pipeline, cache por porcentagem e trabalhadores de amostragem/treino configuráveis — `exp/fig14a/run.py` · `fgnn_scalability_test`
✓ Adaptador PyTorch via binding C++/Python para o motor de grafos — `samgraph/torch/adapter.cc` · `adapter`
✓ Hashtables de GPU para deduplicação de amostragem ponderada — `samgraph/common/cuda/cuda_frequency_hashmap.cu` · `cuda_frequency_hashmap`
✓ Carregador de datasets de grafos gigantes (papers100M, uk-2006) em C++/notebooks — `utility/data-process/common/graph_loader.cc` · `graph_loader`
✓ Configuração de execução do motor (não é agente, nem gateway, nem sandbox de código arbitrário) — `samgraph/common/run_config.cc` · `run_config`
✗ Testes nativos CUDA/C++ de corrida de memória e consulta de dispositivo — `tests/memory_race_test.cu` · `memory_race_test`

### sjtu-ipads/fisslock — descartar

- Código: 135 arquivos, 40 KB; linguagens: h 27 arq., cc 25 arq., sh 19 arq., py 13 arq., c 5 arq.; licença detectada: sem arquivo de licença (modelo: sem licença declarada (nenhum arquivo LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor RPC de lock manager com registro de travas e recuperação de falha usando RDMA (rdmaio) — `rpc/main.cc` · `rpc_server`
✓ Controle do switch Barefoot/Tofino via bf_switchd e bfrt — `switch/control/main.c` · `bf_switchd_lib_init`
✓ Baseline NetLock: servidor de travas com DPDK e filas primário/secundário — `baseline/NetLock/server/main.cc` · `rx_loop`
✓ Baseline ParLock: concessão de travas exclusivas/compartilhadas com fila de espera — `baseline/ParLock/lib/server.cc` · `server_handle_exclusive_lock`
✓ Geração de traces de travas dos benchmarks TATP e TPC-C — `experiments/trace_gen/tatp_trace_gen/main.cc` · `PopulateTables`
✓ Parser de latências comparando fisslock contra baselines — `experiments/results/timer_parser/main.cc` · `handle_an_acquire`
✓ Sem arquivo LICENSE no repositório — `README.md` · `fisslock`
✗ Data plane da trava implementado em P4 no switch — `switch/p4/lock.p4` · `ingress`

### sjtu-ipads/gnnlab — descartar

- Código: 326 arquivos, 59 KB; linguagens: cc 62 arq., py 53 arq., h 41 arq., sh 10 arq., java 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução com filas de tarefas, loops de pipeline e arquiteturas numeradas para treinamento de GNN em CPU — `samgraph/common/cpu/cpu_engine.cc` · `cpu_engine`
✓ Implementação CUDA de hashtable de frequência para cache de vértices em GPU — `samgraph/common/cuda/cuda_frequency_hashmap.cu` · `cuda_frequency_hashmap`
✓ Cache de embeddings em GPU com gerenciador de cache por host/dispositivo — `samgraph/common/cuda/cuda_cache_manager_host.cc` · `cuda_cache_manager`
✓ Adapter PyTorch em C++ que expõe o motor de sampling ao treinamento — `samgraph/torch/adapter.cc` · `adapter`
✓ Distribuição do treinamento com loops, shuffler alinhado e cache manager distribuído — `samgraph/common/dist/dist_engine.cc` · `dist_engine`
✓ Runner de benchmarks comparando DGL, PyG e o sistema próprio com parse de logs e gnuplot — `exp/fig14a/run.py` · `ConfigList`
✓ Carregador de grafos gigantes (CSR/COO) para datasets como papers100M — `utility/data-process/common/graph_loader.cc` · `graph_loader`
✗ Amostragem de grafos k-hop em CUDA (várias variantes, incluindo deduplicação por hash) — `samgraph/common/cuda/cuda_sampling_weighted_khop_hash_dedup.cu` · `cuda_sampling_weighted_khop_hash_dedup`

### sjtu-ipads/gpu-graph-ann — descartar

- Código: 1369 arquivos, 66 KB; linguagens: hpp 69 arq., py 57 arq., h 45 arq., java 38 arq., cpp 27 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o plano usa sqlite-vec e embeddings ONNX locais (F22), sem GPU e sem dependência CUDA; no máximo seria referência de benchmarks de recall/latência para o F22.6.
- Já no plano: F22 (22.1, 22.2) já cobre índice vetorial local; não há item que peça GPU/CUDA

✓ Bindings Rust que apenas incluem bindgen gerado e expõem funções C da biblioteca cuVS — `rust/cuvs-sys/src/lib.rs` · `cuvsCagraIndexCreate`
✓ Crate Rust de alto nível com módulos de busca vetorial em GPU (brute_force, cagra, ivf_flat, ivf_pq) — `rust/cuvs/src/lib.rs` · `ManagedTensor`
✓ Geração de groundtruth de nearest neighbors por busca exata em lote, com fallback CPU (numpy) quando não há GPU — `python/cuvs_bench/cuvs_bench/generate_groundtruth/__main__.py` · `calc_truth`
✓ Runner de benchmark de ANN em C++ configurado por YAML, escolhendo executáveis por algoritmo e grupo — `python/cuvs_bench/cuvs_bench/run/run.py` · `run_benchmark`
✓ Plots de recall vs throughput/latência comparando algoritmos de ANN — `python/cuvs_bench/cuvs_bench/plot/__main__.py` · `create_plot_search`
✓ Download e conversão de datasets do ann-benchmarks (HDF5 para fbin) para os benchmarks — `python/cuvs_bench/cuvs_bench/get_dataset/__main__.py` · `download_dataset`
✗ Núcleo C++/CUDA com kernels de distance, cluster e neighbors para GPU NVIDIA — `cpp/src/cluster/kmeans_balanced_fit_float.cu` · `kmeans_common`

### sjtu-ipads/hackwrench — descartar

- Código: 129 arquivos, 54 KB; linguagens: h 51 arq., py 18 arq., sh 17 arq., cc 8 arq., hpp 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor com papéis de nó (storage, database, timestamp, cliente) escolhidos pela configuração para benchmarks de transações — `src/main.cpp` · `run_server`
✓ Cargas de trabalho TPCC e YCSB com 10 chaves por transação para medir throughput e latência — `src/benchmarks/workload_ycsbt10.h` · `WorkloadYcsbt10`
✓ Nó folha do índice mapeado direto sobre a página do gerenciador de páginas, com metadados fixos de 32 bytes — `src/index/pbtree_node.h` · `LocalPBtreeNode`
✓ Trava leitor-escritor por registro com spin e controle de lote em READ_COMMITTED — `src/index/record_lock.h` · `RecordRWLock`
✓ Lógica de transação com caminho rápido de commit, lógica de reparo e GC por transação — `src/benchmarks/workload_ycsbt10.h` · `get_txn_logic`
✓ Filas bloqueantes e mapa com variável de condição para mensagens RPC — `src/rpc/message_buffer.h` · `blockingQueue`
✓ API de dataflow separada com benchmark TPC-C próprio em C++ — `dataflow_api/src/benchmark/tpcc/tpcc.cc` · `tpcc`
✗ Índice de partição estática sobre nós folha em página, sem suporte a split — `src/index/pbtree.h` · `PBtree::insert_range`

### sjtu-ipads/hedb — descartar

- Código: 457 arquivos, 66 KB; linguagens: cpp 27 arq., h 24 arq., py 16 arq., hpp 15 arq., c 12 arq.; licença detectada: LICENSE: HEDB is licensed under Mulan PSL v2.  (modelo: Mulan PSL v2)
- Serve ao zylos: Nada diretamente: é um SGBD criptografado com TEE em C/C++, não um mecanismo de agente. A ideia de record-and-replay determinístico de execuções poderia inspirar o 34.2 em espírito, mas o plano já cobre isso com fixtures herméticas próprias.
- Já no plano: não

✓ Extensão PostgreSQL com UDFs que alternam modos cliente/servidor e gravação/replay de execução de consultas — `src/integrity_zone/hedb.cpp` · `enable_record_mode`
✓ Tipos criptografados com IV e tag GCM por valor (int, float, timestamp, string) — `src/include/enc_types.h` · `EncStr`
✓ Servidor de operações em memória compartilhada com spinlock e bitmap de regiões para descriptografia fora do enclave — `src/include/ops_server.h` · `OpsServer`
✓ Replay determinístico de consultas TPC-H gravadas em arquivos por prefixo — `src/integrity_zone/hedb.cpp` · `enable_replay_mode`
✓ Fork modificado do executor simbólico KLEE para gerar restrições de desinfetamento de dados — `scripts/klee_scripts/klee_mod/main.cpp` · `KleeHandler`
✓ Barreiras de memória específicas para arm64 vs x86_64 no caminho do enclave — `src/include/barrier.h` · `LOAD_BARRIER`
✗ Protocolo de requisições de operações criptográficas entre zona de integridade e zona de privacidade — `src/include/request_types.h` · `EncIntCalcRequestData`

### sjtu-ipads/jade-artifacts — descartar

- Código: 654 arquivos, 18 KB; linguagens: java 95 arq., sh 14 arq., py 9 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (subarquivos herdam Apache-2.0 do DaCapo))
- Serve ao zylos: nada
- Já no plano: não

✓ Script compara GCs (G1, Shenandoah, ZGC, LXR, Jade) rodando o harness DaCapo com flags da JVM — `scripts/run-dacapo.sh` · `BENCH_NAMES`
✓ Ferramenta de linha de comando YCSB carrega e mede latência p99 em HBase sob GCs diferentes — `scripts/run-hbase-insert.sh` · `HBASE_HOME`
✓ Parser Python que extrai tempo de execução de logs do DaCapo por nome de benchmark, GC e heap — `scripts/parse-dacapo.py` · `process_log_file`
✓ Parser que extrai critical-jOPS e max-jOPS de relatórios SPECjbb em CSV — `scripts/parse-specjbb.py` · `rt_file`
✓ Harness de benchmark Lucene de indexação de documentos da Wikipédia (código Java do DaCapo) — `h2-throttle/benchmarks/bms/luindex/src/org/dacapo/luindex/Index.java` · `indexDir`
✓ Métricas de throughput e latência do benchmark H2 TPC-C empacotadas no DaCapo — `h2-throttle/benchmarks/bms/h2/src/org/dacapo/h2/TPCC.java` · `TPCC`
✗ Índice do repositório é um fork/variante do benchmark suite DaCapo ('h2-throttle'), sem código original de agente ou protocolo — `h2-throttle/benchmarks/bms/common.xml` · `common.xml`

### sjtu-ipads/kernel-twinfunction — descartar

- Código: 641 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas arquivos .patch organizados por tema de correção (ex.: pastas por padrão de refatoração) e diretórios de patches estudados do Linux e do FreeBSD identificados por hash de commit; não há nenhum arquivo Rust, Makefile ou projeto compilável — `new-patch/atomic_*/0001-crypto-cryptd-Use-refcount_t-for-refcount.patch` · `refcount_t`
✓ A coleção é sobre reescritas de APIs do kernel Linux, como substituir strncmp por str_has_prefix em vários subsistemas — `new-patch/strncmp/0001-ARM-Replace-strncmp-with-str_has_prefix.patch` · `str_has_prefix`
✓ Patches de conversão de alocação em kernel, trocando kmalloc+memset por kzalloc ou kmemdup — `new-patch/kmalloc/0025-kernel-power-use-kzalloc-rather-than-kmalloc-followe.patch` · `kzalloc`
✓ Correções de gerenciamento de memória, substituindo kfree por kvfree — `new-patch/kfree/0001-IB-mlx5-Replace-kfree-with-kvfree.patch` · `kvfree`
✓ Há um ramo FreeBSD separado com patches estudados categorizados (context, others, performance, security, style), indicando dataset de treinamento/avaliação, não uma ferramenta — `studied-patch/freebsd/security/f405fcd259d8` · `f405fcd259d8`
✓ Substituição de strncpy com NULL-terminação forçada em drivers de rede, tema típico de dataset de correção de bugs — `new-patch/strncpy/0001-net-can-sja1000-force-the-string-buffer-NULL-termina.patch` · `NULL`
✗ Nenhum trecho de arquivo central foi extraído pelo resumidor ('nenhum arquivo de código encontrado'), confirmando que não existe código executável ou biblioteca no repositório — `README.md` · `README`
✗ Sem arquivo de licença e nenhum byte de código nas linguagens detectadas, inviável qualquer integração direta de fonte — `README.md` · `LICENSE`

### sjtu-ipads/krcore-artifacts — descartar

- Código: 709 arquivos, 26 KB; linguagens: rs 231 arq., cc 41 arq., h 18 arq., py 15 arq., c 13 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (o módulo declara license: b"GPL" no código; subdependências vendadas têm GPL/BSD próprias))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa um módulo de kernel Linux em Rust que registra um dispositivo de caractere 'krdma' para exposição de filas RDMA a usuário — `KRdmaKit-syscall/src/lib.rs` · `KRdmaKitSyscallModule`
✓ Conexão de QP RC em espaço de kernel criando fila de par com SRQ e handshake — `KRdmaKit-syscall/src/core.rs` · `qp_connect`
✓ Abstração de alto nível de queue pairs com builder e endpoints datagrama para RDMA em espaço de usuário — `KRdmaKit/src/lib.rs` · `QueuePairBuilder`
✓ Cache local de path_rec e endpoints para clientes RDMA two-sided/DC — `KRdmaKit-syscall/src/core.rs` · `LocalCache`
✓ Mensuração de latência/throughput de operações de rede com timer de kernel — `KRdmaKit/src/lib.rs` · `Profile`
✓ Benchmarks C++ de servidor RDMA com registro de região de memória grande — `exp/rcopy/server.cc` · `RCtrl`
✓ Biblioteca de testes que carrega/remonta módulo de kernel via sudo insmod/rmmod e verifica dmesg — `testlib/src/lib.rs` · `with_kernel_module`
✓ Macro proc para declarar parâmetros de módulo de kernel expostos via extern C — `krdmakit-macros/src/lib.rs` · `declare_module_param`

### sjtu-ipads/kunserve — descartar

- Código: 73 arquivos, 33 KB; linguagens: py 62 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (LICENSE ausente))
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote Python 'kunserve' descrito como inference engine para LLMs, distribuído via setuptools — `setup.py` · `setup`
✓ Exige biblioteca C++ externa FlashTransformer (libflash_pybinding.so) carregada via torch.ops, ou seja o núcleo do motor nem está neste repositório — `kunserve/__init__.py` · `load_library`
✓ Orquestra clusters Ray e cria servidores LLM remotos para benchmark — `evaluation/bench.py` · `setup_kunserve`
✓ Coleta métricas por época (TTFT, TBT, fila, vazão) de múltiplos servidores e grava CSV — `evaluation/bench.py` · `collect_server_metrics`
✓ Micro-benchmark de prefill com lotes de token_ids sintéticos e métricas de fila — `evaluation/micro.py` · `benchmark`
✓ Geração de carga sintética com distribuições uniforme/gamma/poisson e replay de traces — `evaluation/trace.py` · `async_request_gen`
✓ Perfilamento de TTFT por comprimento de prefixo — `evaluation/prefill-profile.py` · `benchmark`
✓ Núcleo de serving tem arquivos Python com nomes como worker, block_manager e colocated_scheduler, mas o trecho fornecido só mostra código de avaliação, sem evidência dos mecanismos internos — `kunserve/block_manager.py` · `block_manager`

### sjtu-ipads/librdpma — descartar

- Código: 865 arquivos, 49 KB; linguagens: h 283 arq., cc 84 arq., cpp 51 arq., hpp 45 arq., c 34 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (cabeçalhos citam Apache 2.0 para DrTM; pciutils é GPL/ BSD))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor RDMA que registra regiões de memória NVM/DRAM e QPs para benchmarks de latência/banda — `nvm/benchs/one_sided/server.cc` · `NVMRegion::create`
✓ Benchmark two-sided com sessões UD recebendo mensagens e atendendo pedidos de leitura/escrita em memória NVM com clflush — `nvm/benchs/two_sided/server.cc` · `UDSession::create`
✓ Framework de benchmarks OLTP distribuído (DrTM/NOCC) com TPCC, TPCE, SmallBank e microbenchmarks — `sys/drtmh/src/framework/main.cc` · `TpccTest`
✓ Ferramenta PCI para inspecionar/alternar Direct Cache Access (DCA) em NICs Intel via pciutils — `ddio_tools/dca.cc` · `enable_dca`
✓ Ferramenta de ajuste de IIO LLC ways via MSR (rdmsr/wrmsr) para particionar cache entre CPU e NIC — `ddio_tools/ddio_tune.cc` · `wrmsr`
✓ Script de análise de contadores de performance de NVM (ipmctl) para amplificação de leitura — `nvm/analysis.py` · `report_delta`
✓ Script de orquestração de benchmarks em cluster via SSH/paramiko — `scripts/bootstrap_proxy.py` · `Courier2`
✗ Grande volume de código vendorizado de terceiros (pciutils 3.5.1, TPC-E EGen) embutido no repositório — `ddio_tools/pciutils-3.5.1/lib/names.c` · `pci_init`

### sjtu-ipads/metaattention — descartar

- Código: 223 arquivos, 113 KB; linguagens: py 69 arq., h 43 arq., hpp 17 arq., cpp 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ DSL simbólica em Python que constrói grafo de operações escalares com diferenciação automática (backward por tipo de nó) — `attention_engine/core/transform/core.py` · `SymbolScalar`
✓ Grafo de nós com classes de operadores (Add, Mul, Div, reduz) e backward implementado por tipo — `attention_engine/core/transform/graph.py` · `Node`
✓ Kernel Triton de decodificação MLA com split-KV e mesclagem de softmax online — `ref/flash_mla_decode_triton.py` · `_mla_attn_kernel`
✓ Heurística para decidir o número de splits de KV visando ocupação de SMs de GPU — `ref/sparse_gqa_decode_varlen_triton.py` · `num_splits_heuristic`
✓ Harness de benchmark que compara o motor próprio contra FlashAttention-2 e exporta CSV de latências fwd/bwd — `testing/benchmark_h100.py` · `bench_attention`
✓ Biblioteca de atenção exige dependências de GPU (tilelang, triton, flash_attn) e não tem relação com gateway/agentes — `testing/benchmark_mi250.py` · `dump_bench_result`
✓ Criação de máscara de atenção a partir de função modificadora, estilo score_mod do PyTorch — `attention_engine/core/transform/core.py` · `create_mask`
✗ Rotas alternativas em C++/CUDA/CUTLASS para FlashAttention e MLA em template — `attention_engine/core/template/cute_template/flash_api.cpp` · `flash_api`

### sjtu-ipads/on-demand-remote-paging — descartar

- Código: 81 arquivos, 75 KB; linguagens: h 24 arq., c 19 arq., sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem licença no topo (lib/libmlx5 contém código Mellanox sob GPL-2/BSD dual em COPYING, mas o repositório não declara licença própria))
- Serve ao zylos: nada
- Já no plano: não

✓ Agente RDMA com loop de eventos cliente/servidor e callbacks de conexão/recebimento, escrito em C com pthreads — `src/rdma/agent.c` · `init_rdma_agent`
✓ Gerencia conexões RDMA (rdma_cm) com QP, CQ, canal de completions e registro de regiões de memória (MR) — `src/rdma/connection.c` · `setup_connection`
✓ Protocolo de mensagens interno de bootstrap com tipos MSG_INIT/MSG_MR sobre buffers RDMA — `src/rdma/messaging.c` · `create_message`
✓ Contexto de conexão inclui tabela de páginas do cliente e campos específicos de QP mlx5 (WQE, blueflame) — `src/rdma/common.h` · `conn_context`
✓ Escrita direta de doorbell do mlx5 com barreiras de memória por arquitetura (x86_64/aarch64) e cópia SIMD — `src/rdma/doorbell.h` · `__ring_db`
✓ Daemon e backend de swap dedicados ao esquema de paging sob demanda (ODRP) — `ODRP_daemon/infinity_daemon.c` · `infinity_daemon`
✓ Limites fixos de dispositivos/conexões/MRs em cabeçalho de constantes do sistema RDMA — `src/rdma/globals.h` · `MAX_CONNECTIONS`

### sjtu-ipads/os-course-lab — descartar

- Código: 11053 arquivos, 80 KB; linguagens: c 3562 arq., h 2160 arq., py 582 arq., sh 74 arq., cpp 21 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz; cabeçalhos Mulan PSL v2 no SocketLab)
- Serve ao zylos: nada — é material de curso (arquitetura de computadores e um agente didático mínimo); os mecanismos de agente, evals, cache e sandbox já estão cobertos e bem além pelo plano.
- Já no plano: não

✓ Mini-ollama em C que roda inferência Q4_0 de um modelo (Qwen3-VL-2B) com operadores trocáveis por build (scalar/SIMD/CUDA), com KV cache por camada — `ICS-Labs/ParallelDot/main.c` · `attention`
✓ Lab de KV cache com limite de memória configurável (--kv-limit) que valida endereços das linhas de key/value dentro dos blocos do cache — `ICS-Labs/KVCache/frame/main.c` · `key_value`
✓ Mini-CPU com interpretador, cache S,W, TLB/page fault e ramfs sobre imagem de disco como opções de lab — `ICS-Labs/MiniCPU/frame/main.c` · `interp_run`
✓ Agente educacional em Python com loop de turno JSON, skills, tools de arquivo/bash, memória e trace jsonl, provider só OpenRouter — `ICS-Labs/AgentLab/ics_agent_lab/cli.py` · `build_runtime`
✓ Framework de avaliação de cenários JSON para o agente (bash_workspace, edit_file_replace, memory_persistent etc.) com seed/temperature fixos — `ICS-Labs/AgentLab/lab_eval/cli.py` · `run_scenario`
✓ Gerador de aulas (lecturekit) em Python com render para html/pdf/png/pptx, i18n por overlay TOML e servidor watch — `ICS-PPT/lecturekit/cli.py` · `build_parser`
✓ Lab de soquete com cabeçalho licenciado Mulan PSL v2 (única indicação de licença; não há arquivo LICENSE na raiz) — `ICS-Labs/SocketLab/include/server.h` · `send_token`

### sjtu-ipads/phoenixos — descartar

- Código: 483 arquivos, 53 KB; linguagens: h 98 arq., cpp 95 arq., py 28 arq., sh 14 arq., rs 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente cliente que registra o processo num daemon via OOB, carrega config de pos.yaml e faz proxy de chamadas de API CUDA — `pos/src/agent.cpp` · `POSAgent::oob_call`
✓ CLI com ações de checkpoint/restore/migrate/pre-dump sobre processos CUDA — `pos/cli/cli.h` · `pos_cli_arg`
✓ Gerador automático de parser/worker a partir de headers de vendor e YAMLs de suporte CUDA — `autogen/main.cpp` · `POSAutogener`
✓ Patch de fatbin/PTX escrito em Rust, com parser e impressão do PTX — `pos/cuda_impl/patcher/src/lib.rs` · `fatbin`
✓ Analisador Python de DAG de operações a partir de arquivo de traço do POS — `deprecated/analyse/main.py` · `POSDag`
✓ Microbenchmarks de RDMA/GPUDirect e NCCL allreduce, não relacionados ao produto — `microbench/gpudirect/server.cpp` · `on_connect_request`
✓ Sistema de build próprio em Go com LD_PRELOAD de cricket-client — `scripts/build_scripts/main.go` · `CmdOptions`
✗ Definições protobuf para remoting das APIs de memória/evento/stream do CUDA — `pos/cuda_impl/proto/memory.proto` · `memory.proto`

### sjtu-ipads/phoenixos-remoting — descartar

- Código: 315 arquivos, 50 KB; linguagens: rs 47 arq., h 38 arq., cpp 16 arq., py 15 arq., sh 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório (apenas subprojetos vendidos têm LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente LD_PRELOAD que intercepta chamadas CUDA e as encaminha por canal de comunicação configurável (shm, tcp ou rdma) a um servidor com GPU — `client/src/lib.rs` · `ClientThread`
✓ Macro procedurais que geram funções de hijack que serializam parâmetros e os enviam pelo canal — `codegen/src/lib.rs` · `cuda_hook_hijack`
✓ Daemon que faz fork de um processo servidor por PID de cliente e reap colhe filhos terminados — `server/src/main.rs` · `daemon`
✓ Camada de transporte com trait CommChannelInner e implementações SHMChannel, RDMAChannel e EmulatorChannel — `network/src/lib.rs` · `CommChannelInner`
✓ Servidor que despacha requisições de proc_id para as APIs CUDA reais via dispatch — `server/src/lib.rs` · `ServerWorker`
✓ Cache no cliente de imagens de módulo e parâmetros de kernel populado por cuModuleLoadData/cuModuleGetFunction — `client/src/lib.rs` · `DriverCache`
✓ Biblioteca de tipos e bindings gerados das APIs CUDA, cuDNN, cuBLAS, NCCL e NVML — `cudasys/src/lib.rs` · `cudaError`
✓ Ferramenta de medição de latência com rdtscp por estágio da chamada remota — `measure/src/lib.rs` · `Timer`

### sjtu-ipads/pipellm — descartar

- Código: 15 arquivos, 56 KB; linguagens: h 3 arq., cpp 3 arq., c 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Intercepta símbolos da libcudart via dlopen/dlsym para envolver chamadas como cudaMemcpyAsync — `hack.h` · `real_cudaMemcpyAsync`
✓ Intercepta funções de criptografia da libcrypto (EVP) para aproveitar criptografia AES-GCM feita por outro processo — `openssl.cpp` · `EVP_EncryptUpdate`
✓ Detecta padrão repetido de memcopys H2D (profiling de swap read-only) e os criptografa de forma assíncrona — `pipellm.cpp` · `Predictor`
✓ Workers dedicados fazem criptografia AES-256-GCM com IV previsto, transferindo depois para GPU — `worker.cpp` · `encrypt_worker`
✓ Sequencia IV de forma não-crescente com base em perfil gravado em arquivo — `openssl.cpp` · `next_iv`
✓ Configuração por variáveis de ambiente (workers de criptografia/decifragem, threads de cópia, afinidade de núcleo) — `pipellm.cpp` · `init_encrypt_ctx`
✓ Processo auxiliar que se rebaixa à prioridade 19 e gira em loop vazio — `loop.c` · `main`

### sjtu-ipads/reef — descartar

- Código: 101 arquivos, 32 KB; linguagens: py 13 arq., h 12 arq., cpp 10 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor gRPC com filas de prioridade (tempo real vs. melhor esforço) para tarefas de inferência — `src/reef/server/server.cpp` · `REEFServer::SetPriority`
✓ Cliente que carrega modelos no servidor e obtém handles para submissão de inferência síncrona e assíncrona — `src/reef/client/client.cpp` · `REEFClient::load_model`
✓ Comunicação de entrada/saída de tensores por memória compartilhada registrada via RPC — `src/reef/server/server.cpp` · `REEFServer::RegisterBlob`
✓ Executor base que carrega módulos GPU (HIP/CUDA), aloca storage e lança kernels por stream — `src/reef/executor/executor_base.cpp` · `ExecutorBase::launch_kernel`
✓ Executor híbrido com versão preemptável do modelo usando flag de preempção em memória de dispositivo e task slots — `src/reef/executor/hybrid_executor.cpp` · `HybridExecutor::init_hybrid_executor`
✓ Descoberta do kernel melhor-esforço em andamento lendo contadores de blocos concluídos — `src/reef/executor/hybrid_executor.cpp` · `HybridExecutor::get_be_kernel_offset`
✓ Scheduler no servidor que cria filas, carrega modelos e coordena tarefas — `src/reef/server/scheduler.h` · `REEFScheduler`

### sjtu-ipads/reef-artifacts — descartar

- Código: 4321 arquivos, 105 KB; linguagens: h 1397 arq., c 632 arq., cpp 218 arq., hpp 155 arq., py 33 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor gRPC que expõe LoadModel, Infer e filas com prioridade (tempo real vs. melhor esforço) para inferência de modelos — `src/reef/server/server.cpp` · `REEFServer::LoadModel`
✓ Transferência de dados de entrada/saída via memória compartilhada registrada por blob — `src/reef/server/server.cpp` · `REEFServer::RegisterBlob`
✓ Runtime OpenCL da AMD (ROCclr) copiado dentro do repositório sob reef-env, com eventos de contexto, memória e kernel — `reef-env/rocclr/platform/agent.cpp` · `Agent::setCallbacks`
✓ Gerenciamento de memória de dispositivo/host com coherência e subbuffers do runtime OpenCL — `reef-env/rocclr/platform/memory.cpp` · `Memory::allocHostMemory`
✓ Inicialização e encerramento do runtime OpenCL, código de driver de GPU, não de agente — `reef-env/rocclr/platform/runtime.cpp` · `Runtime::init`
✓ Avaliação acadêmica com scripts gnuplot/Python para figuras de artigo — `evaluation/fig1/generate.py` · `generate`
✗ Escalonador central com criação de filas por tipo (RealTimeQueue/BestEffortQueue) e tarefas de inferência — `src/reef/server/server.cpp` · `REEFScheduler::create_queue`

### sjtu-ipads/serverlessbench — descartar

- Código: 1343 arquivos, 39 KB; linguagens: cc 135 arq., sh 83 arq., js 83 arq., h 78 arq., py 51 arq.; licença detectada: LICENSE:                      木兰宽松许可证, 第1版  (modelo: Mulan PSL v1 (LICENSE, 木兰宽松许可证 第1版))
- Serve ao zylos: nada
- Já no plano: não

✓ Casos de teste medem cold/warm start de funções serverless com warmup, clientes concorrentes e cálculo de latência em percentis, não qualquer mecanismo de agente — `Testcase9-Concurrent-startup/Fn/C/run.py` · `formatResult`
✓ Case de emulação de app real aloca memória e tempo de execução aleatórios lendo CDFs de CSV para simular cargas de FaaS — `Testcase11-Real-world-app-emulation/__main__.py` · `mallocRandMem`
✓ Scripts de avaliação orquestram invocações via shell (wsk CLI do OpenWhisk, docker stop, arquivos de ativação em log) e escrevem CSV de resultado — `Testcase4-Application-breakdown/data-analysis/scripts/run.py` · `parseEnd`
✓ Casos são aplicações FaaS do mundo real (Alexa skills, análise de dados no CouchDB, processamento de imagens em Java), sem relação com agentes, gateways de modelo ou RAG — `Testcase4-Application-breakdown/alexa/src/fact/index.js` · `main`
✓ Caso de comparação de sandboxes apenas mede tempo de inicialização de containers de runtime (chamando binário dentro do container e lendo timestamp) — `Testcase7-Sandbox-comparison/Python-app/action/__main__.py` · `main`
✓ Comparação de sandboxes em nível de aplicação real: transações bancárias como funções OpenWhisk em Java — `Testcase12-TP-Transaction/src/balance/src/main/java/org/serverlessbench/Balance.java` · `Balance`

### sjtu-ipads/skvm — descartar

- Código: 361 arquivos, 154 KB; linguagens: ts 183 arq., sh 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é uma ferramenta de benchmark/compilação de skills em TypeScript para harnesses de terceiros. A ideia de juiz diferido e comparador de skills já tem equivalentes no plano (36.1-36.6, 26.7); o mapeamento modelo→skill compilada é tangente ao 30.8/37.12, mas o código não oferece mecanismo pronto para a stack Rust do zylos.
- Já no plano: F26.7 (benchmarks), F36.1-36.6 (laço com juiz cego/diferido), 30.8/37.12 (skills), 27.9-27.11 (agentes externos)

✓ CLI Bun/TypeScript com subcomandos profile, aot-compile, bench, jit-optimize, proposals e ui; nenhum gateway de modelos ou cockpit próprio — `src/index.ts` · `main`
✓ Orquestrador de benchmark que executa tarefas por condições (no-skill, original, aot-*, jit-optimized) com progress.json e retomada de sessão — `src/bench/orchestrator.ts` · `prepareBenchSession`
✓ Pipeline de compilação de skills em passes topológicos com guard de validação e artifacts persistidos — `src/compiler/index.ts` · `compileSkill`
✓ JIT-boost que solidifica padrões repetitivos de execução em templates para evitar chamadas de LLM — `src/jit-boost/index.ts` · `Solidifier`
✓ Adapters para harnesses externos (claude-code, codex, opencode, pi, hermes, openclaw) rodados como subprocesso — `src/adapters/registry.ts` · `createAdapter`
✓ Driver de agente headless selecionável (opencode/pi) para geração de candidatos — `src/core/headless-agent/index.ts` · `shared`
✓ Avaliação com juiz LLM diferido (async judge) com manifest e merge de resultados — `src/bench/index.ts` · `handleJudge`
✓ Configuração interativa de provedores com rotas e auto-descoberta de provedores — `src/cli-config/index.ts` · `runConfig`
✓ Geração de perfil de capacidades primitivas do modelo com geradores por primitiva (tool-exec, reason-logic, etc.) — `src/profiler/runner.ts` · `runner`

### sjtu-ipads/skvm-data — descartar

- Código: 1302 arquivos, 18 KB; linguagens: py 202 arq., sh 112 arq., ts 4 arq., js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Skills são entradas ClawHub com ponto de entrada Python `main(params: dict)` que retorna relatório e métricas, não biblioteca reutilizável — `skills/code-analysis-skills/src/main.py` · `run_analysis`
✓ Skill de produtividade é JS com casamento por palavras-chave e retorno de texto estático em Markdown — `skills/personal-productivity/index.js` · `match`
✓ Tasks de benchmark executam soluções via shell com fixtures copiadas, formato próprio do harness e sem relação com executores Rust — `tasks/document-pdf_task_01/REFERENCE/run.sh` · `run.sh`
✓ Skill de lembretes é CLI Python que despacha comandos create/list/cancel por argv, dependendo de módulo `service` externo ao trecho — `skills/remind-me-pro/src/main.py` · `main`
✓ Muitos skills são só documentos de referência (SKILL.md, templates e guias), sem código — `skills/decide/SKILL.md` · `SKILL.md`
✓ Analisadores de código do skill code-analysis rodam sobre repositórios Git locais e geram relatórios markdown/json/html/pdf — `skills/code-analysis-skills/src/analyzers/commit_analyzer.py` · `CommitAnalyzer`
✗ Repositório é principalmente dados de benchmark: pastas por perfil (bare-agent, hermes, openclaw) com apenas latest.json, runs versionados e failure-reports.json por modelo — `profiles/openclaw/openrouter--z-ai--glm-5-turbo/failure-reports.json` · `failure-reports.json`
✗ Sem arquivo de licença e sem qualquer crate Rust na árvore de 1302 arquivos — `README.md` · `README.md`

### sjtu-ipads/smallthinker — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore tem apenas 4 arquivos, todos documentos/imagens, e nenhum arquivo de código em nenhuma linguagem — `README.md` · `smallthinker-technical-report.pdf`
✗ A lista de linguagens por bytes de código está vazia ('nenhuma'), confirmando ausência de código — `LICENSE` · `Apache-2.0`
✗ O conteúdo principal é um relatório técnico em PDF, não implementação — `smallthinker-technical-report.pdf` · `smallthinker-technical-report.pdf`
✗ Só há uma imagem de banner, sem qualquer crate, teste ou binário Rust — `figures/banner.png` · `banner.png`

### sjtu-ipads/spars-artifacts — descartar

- Código: 3503 arquivos, 95 KB; linguagens: h 655 arq., c 442 arq., cpp 59 arq., py 20 arq., sh 8 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O arquivo é só glue do GameActivity do Android: inclui GameActivity.cpp, gametextinput.cpp e o native_app_glue, sem lógica própria — `Sequential/common/src/GameActivitySources.cpp` · `android_main`
✓ Wrapper gerado do Vulkan que carrega libvulkan.so dinamicamente com dlopen e resolve ponteiros de função com dlsym — `Sequential/common/vulkan_wrapper/vulkan_wrapper.cpp` · `InitVulkan`
✓ App Android que roda um laço com ALooper_pollAll e chama VulkanDrawFrame enquanto a janela existe — `Sequential/prf/app/src/main/cpp/AndroidMain.cpp` · `android_main`
✓ Linha de base sequencial que constrói uma árvore de renderização, gera DrawTaskList e desenha com Vulkan, fixando afinidade de CPU com sched_setaffinity — `Sequential/prf/app/src/main/cpp/VulkanMain.cpp` · `RenderWorkerPool`
✓ Teste de render tree constrói 200 nós com primitivas aleatórias (Rect, RRect, Circle, Text, Image) via DrawCmd — `Sequential/prf/app/src/main/cpp/VulkanMain.cpp` · `testRenderTree`
✓ Árvore repleta de artefatos de build Android commitados: CMakeCache, objetos .o, respostas CMake e binários .a para arm64-v8a e armeabi-v7a — `Sequential/prf/app/.cxx/cmake/debug/arm64-v8a/CMakeCache.txt` · `CMAKE_HOME_DIRECTORY`
✓ Duplicação quase total do código entre duas cópias do mesmo projeto na árvore (Sequential/ e Spars/), com mesmos wrappers e glue — `Spars/common/vulkan_wrapper/vulkan_wrapper.h` · `VK_NO_PROTOTYPES`

### sjtu-ipads/sqldriller — descartar

- Código: 795 arquivos, 73 KB; linguagens: py 33 arq., sh 18 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa SQL em SQLite com subprocesso isolado e timeout para comparar resultados de queries — `utils/db_info/run.py` · `exec_db_path`
✓ Refina o dataset gerando contraexemplos mínimos e pedindo ao GPT para julgar resultados de execução entre gold e predições — `dataset_refine.py` · `judge_gold`
✓ Avalia detecção e correção de erros comparando contra baseline de consistência de LLM — `dataset_refine_eval.py` · `evaluate_fix`
✓ Seleciona a melhor predição entre candidatos usando contraexemplos e pontuação via LLM na inferência — `inference_optimize.py` · `select_prediction`
✓ Baseline de consistência usa múltiplos prompts e logprob para escolher SQL candidato — `llm_consistency_baseline.py` · `infer_confidence_scores`
✓ Microbenchmark de execução de linguagem natural contra resultados SQL em instâncias de banco — `nl_exec_microbench.py` · `check_nl_exec_res`
✓ Repositório é majoritariamente datasets embutidos (Spider, BIRD, Beaver) em .sqlite/.json e scripts shell de reprodução de artigo — `click_to_run/dataset_refine.sh` · `dataset_refine`

### sjtu-ipads/sqlsolver — descartar

- Código: 1032 arquivos, 10 KB; linguagens: java 553 arq., lua 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ API de verificação de pares de consultas SQL como ponto de entrada público — `api/src/main/java/sqlsolver/api/entry/Verification.java` · `Verification`
✓ Motor de planos SQL com nós de junção, agregação e inferência de not-null e unicidade — `sql/src/main/java/sqlsolver/sql/plan/PlanNode.java` · `PlanNode`
✓ Superoptimização usa provador LIA* traduzido para o Z3 (jars e bibliotecas nativas no lib/) — `superopt/src/main/java/module-info.java` · `liastar`
✓ Parsing de MySQL e PostgreSQL via ANTLR com builders de AST próprios — `sql/src/main/java/sqlsolver/sql/mysql/MySQLAstBuilder.java` · `MySQLAstBuilder`
✓ Bancos de testes medem latência de statements reais (p50/p90/p99) em Lua, comparando SQL original vs otimizado — `stmt/src/main/resources/testbed/eval.lua` · `evalStmt`
✓ Integração com Apache Calcite para planos e checagem de equivalência de planos — `sql/src/main/java/sqlsolver/sql/calcite/PlanEq.java` · `PlanEq`
✓ Pipeline extenso de reescritas de SQL para normalização pré-prova (mais de 40 rewriters) — `sql/src/main/java/sqlsolver/sql/preprocess/rewrite/RecursiveRewriter.java` · `RecursiveRewriter`

### sjtu-ipads/sqlsolver-artifacts — descartar

- Código: 3580 arquivos, 14 KB; linguagens: java 1249 arq., h 434 arq., sh 45 arq., lua 32 arq., py 21 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas cabeçalhos Lean de terceiros sob Apache 2.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts de runner apenas executam benchmarks de equivalência SQL via Maven e greppam 'pass'/'fail' na saída, sem lógica de agente ou gateway — `runners/no-order-by-spes.py` · `load_tags`
✓ Orquestração de experimentos é bash chamando scripts Python para comparar SQLSolver, SPES, UDP e WeTune em Calcite/Spark/TPC-C/TPC-H — `all-in-one.sh` · `run-tests-sqlsolver.py`
✓ Interface Java de aplicação é um cache de esquema/conexão de banco para workload, domínio de banco de dados, não de agentes — `sqlsolver/stmt/src/main/java/sqlsolver/stmt/App.java` · `App`
✓ Réplica idêntica do mesmo código em pacote wtune dentro de other-verifiers, indicando empacotamento de artefatos de paper, não biblioteca — `other-verifiers/wetune/stmt/src/main/java/wtune/stmt/App.java` · `AppImpl`
✓ Bulk do repositório são cabeçalhos C do verificador Lean empacotados (binários lean/bin e includes), código de terceiros copiado — `lean/include/lean_ext/shell/server.h` · `server`
✓ Instalação assume Docker no Linux via apt e docker-compose, sem suporte Windows/WSL/WASM que o zylos exige — `install-docker.sh` · `docker-ce`
✗ Sem arquivo de licença; cabeçalhos Lean citam Apache 2.0 de terceiros mas o código Java/Python do artefato não declara licença — `README.md` · `README.md`

### sjtu-ipads/ugache — descartar

- Código: 1093 arquivos, 70 KB; linguagens: py 98 arq., cc 30 arq., h 26 arq., sh 10 arq., hpp 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cache colaborativo multi-GPU com políticas de cache (por grau, heurística, colaborativa) para embeddings de GNN — `coll_cache_lib/common.h` · `CachePolicy`
✓ Sincronização de jobs entre workers de GPU via barreiras atômicas e semáforos — `coll_cache_lib/cache_context.h` · `JobSyncer`
✓ Abstração de dispositivos (CPU, CUDA, mmap) com alocação de workspace e cópia de dados — `coll_cache_lib/device.h` · `Device`
✓ Tensores com memória compartilhada entre processos via mmap e shm nomeado — `coll_cache_lib/common.cc` · `Tensor::CreateShm`
✓ Tabela de hash CUDA para localização de entradas de cache em GPU — `coll_cache_lib/cache_context.h` · `CacheContext`
✓ Alocação de memória GPU externa injetada por callback do framework de treino — `coll_cache_lib/common.h` · `ExternelGPUMemoryHandler`
✓ Runners de avaliação comparando políticas de cache em benchmarks de论文 (logs de submissão de paper) — `eval/dlr/figure11-4v100/runner.py` · `runner`
✓ Recursos de frequência de acesso a nós para política de cache dinâmica — `coll_cache_lib/freq_recorder.h` · `FreqRecorder`

### sjtu-ipads/ugache-artifacts — descartar

- Código: 950 arquivos, 83 KB; linguagens: py 97 arq., h 42 arq., cc 39 arq., sh 11 arq., hpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa cache colaborativo de embeddings em GPU com resolvedores de placement (ótimo, particionado, clique) para treinamento multi-GPU de GNN — `coll_cache_lib/coll_cache/optimal_solver_class.cc` · `OptimalSolver`
✓ Kernel CUDA de hash table de cache com lookup e eviction para keys de embeddings — `coll_cache_lib/cuda/cache_hashtable.cu` · `SimpleHashTable`
✓ Primitivas de sincronização entre workers/trainers via barreira atômica — `coll_cache_lib/atomic_barrier.h` · `AtomicBarrier`
✓ Contexto de cache por GPU com troca de ponteiros entre processos por memória compartilhada — `coll_cache_lib/cache_context.h` · `DevicePointerExchanger`
✓ Abstração de tensores com suporte a mmap, memória compartilhada e cópia entre CPU/GPU — `coll_cache_lib/common.cc` · `Tensor::CreateShm`
✓ Benchmarks/scripts de avaliação reproduzindo figuras de paper em DLRM e GraphSAGE (V100/A100), com logs de execução prontos — `eval/dlr/figure11-4v100/runner.py` · `runner`
✓ Estudo isolado de desempenho de hash table com eviction e hit-rate configuráveis — `study/hash-table-speed/main.cc` · `subtensor`

### sjtu-ipads/vegito — descartar

- Código: 280 arquivos, 23 KB; linguagens: h 92 arq., cc 87 arq., py 5 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Framework de benchmark OLTP/OLAP em C++ com corotinas boost, não Rust, não agentes — `src/all.h` · `yield_func_t`
✓ Sistema distribuído sobre RDMA com hardware dedicado (NIC, NUMA, huge pages), irrelevante ao zylos — `src/framework/rdma_config.cc` · `init_rdma`
✓ Memstore em memória com variantes B+tree, hash e cuckoo para transações HTAP — `src/memstore/memstore_bplustree.cc` · `memstore_bplustree`
✓ Workload é TPC-C/CH (pedidos e order lines) com consultas analíticas somando receita — `src/app/ch/micro_query/graph.cc` · `micro_graph`
✓ Consulta micro que percorre índice secundário somando ol_quantity com paralelismo por threads — `src/app/ch/micro_query/index.cc` · `micro_index`
✓ Main do sistema seleciona apenas benchmarks 'ch' e 'mindex', não há gateway, CLI, cockpit nem MCP — `src/framework/main.cc` · `sigsegv_handler`
✓ Controle de concorrência OCC/SI com validação de leitura e transações distribuídas — `src/db/txs/dbtx.cc` · `dbtx`
✗ Scripts de avaliação em Python para medir freshness/latência do cluster — `scripts/run-fresh.py` · `run-fresh`

### sjtu-ipads/wukong — descartar

- Código: 399 arquivos, 88 KB; linguagens: hpp 72 arq., sh 6 arq., cpp 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com partes do RDF-3X sob CC BY-NC-SA 3.0 em core/SPARQLLexer.hpp e core/SPARQLParser.hpp, o que além de irrelevante ao zylos conflitaria com uso comercial))
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução de consultas SPARQL com fila de tarefas por thread e work stealing entre engines (padrões pair e ring) — `core/engine/engine.hpp` · `Engine`
✓ Lexer completo de SPARQL herdado do RDF-3X que tokeniza IRI, variáveis, strings e operadores — `core/SPARQLLexer.hpp` · `SPARQLLexer`
✓ Parser SPARQL que constrói grupos de padrões de grafo com filtros, optional e union — `core/SPARQLParser.hpp` · `SPARQLParser`
✓ Alocação de threads a núcleos via hwloc com detecção de topologia NUMA — `core/bind.hpp` · `load_node_topo`
✓ Configuração global de cluster com portas, buffers RDMA, memstore e flags como work stealing — `core/config.hpp` · `load_config`
✓ Execução do binário distribuído via mpiexec com hostfile e arquivo de binding de cores — `scripts/run.sh` · `mpiexec`
✗ Comunicação entre servidores via adaptadores TCP e RDMA sobre ZeroMQ/MPI — `core/comm/rdma_adaptor.hpp` · `rdma_adaptor`

### sjtu-ipads/wukong-cube — descartar

- Código: 485 arquivos, 90 KB; linguagens: hpp 83 arq., cpp 11 arq., sh 9 arq., py 6 arq., h 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Console interativo do servidor de grafos com comandos config, logger, sparql, load e gsck — `src/client/console.hpp` · `run_config`
✓ Inicialização do sistema distribuído com MPI, memória RDMA e armazenamento de grafo RDF em memória — `src/wukong.cpp` · `RDMA_init`
✓ Script de execução em cluster via mpiexec com hostfile e binding de núcleos — `scripts/run.sh` · `mpiexec`
✗ Motor de execução de consultas SPARQL com fila de tarefas por thread e work stealing entre engines — `src/core/engine/engine.hpp` · `Engine::run`
✗ Proxy RPC que atende consultas SPARQL pela rede e serializa resultados em JSON — `src/client/rpc_proxy.hpp` · `RPCProxy::serve`
✗ Cliente RPC que conecta a um servidor Wukong via TCP e executa consultas SPARQL — `src/client/rpc_client.hpp` · `RPCClient::execute_sparql_query`
✗ Proxy base que distribui consultas aos engines e recolhe respostas — `src/client/proxy.hpp` · `Proxy::send_request`
✗ Proxy de console que preenche templates de consulta e calcula planos de execução — `src/client/console_proxy.hpp` · `ConsoleProxy::fill_template`

### sjtu-ipads/wukong-g — descartar

- Código: 447 arquivos, 127 KB; linguagens: hpp 75 arq., sh 6 arq., cpp 5 arq., py 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de consulta SPARQL distribuído com threads Engine que rouba tarefas (work stealing) de runqueues vizinhas e faz snooze adaptativo quando ociosas — `src/core/engine/engine.hpp` · `Engine`
✓ Servidor principal que inicializa MPI, memória RDMA, adaptadores TCP/RDMA, string server e cria vetores de proxies e engines por thread — `src/wukong.cpp` · `engine_thread`
✓ Console interativo CLI com comandos config/logger/sparql/load/gsck via boost::program_options, com barrier entre servidores via MPI — `src/client/console.hpp` · `init_options_desc`
✓ Proxy que parseia consultas SPARQL, gera sub-consultas distribuídas por servidor com hash e encaminha a engines CPU ou agente GPU — `src/client/proxy.hpp` · `send_request`
✓ Agente de GPU que gerencia fila de tarefas, combinando consultas médias em CombinedSPARQLQuery e descarregando resultados de VRAM com thrust — `src/gpu/gpu_agent.hpp` · `GPUAgent`
✓ Cache de kvstore em GPU com alocação e despejo de blocos por segmento RDF (vértices e arestas) — `src/gpu/gpu_cache.hpp` · `GPUCache`
✗ A maior parte do repositório é massa de teste de consultas (LUBM, WatDiv, DBPSB) e scripts de deploy MPI/HDFS, não código de produto — `scripts/sparql_query/lubm/basic/lubm_q1` · `lubm_q1`

### sjtu-ipads/xstore — descartar

- Código: 199 arquivos, 35 KB; linguagens: cc 14 arq., sh 7 arq., py 3 arq., h 2 arq., hpp 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença no repositório)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor de benchmark carrega dataset, treina o índice e serializa o DB com RDMA via rlib (RCtrl, RNic, memória registrada) — `benchs/ycsb/server/main.cc` · `train_db`
✓ Cliente RDMA que emula leitura de folhas da XTree com operações em lote e leitura assíncrona do valor — `benchs/bench_basic_rw.cc` · `BatchOp`
✓ Benchmark de inserção concorrente em CXTree com múltiplas threads r2 — `benchs/bench_insert.cc` · `CXTree`
✓ Nó de árvore XNode com layout de chaves e valores em página fixa (kNodeMaxKeys=16) — `benchs/bench_basic_rw.cc` · `XNode`
✓ Aloçador XAlloc sobre região de memória huge page para folhas do DBTree — `benchs/data_dist/server/main.cc` · `XAlloc`
✓ Verificação de erro dos modelos de segunda camada do learned index no cache — `benchs/ycsb/server/main.cc` · `total_error`
✓ Framework de build próprio em Python (magic.py) que gera CMakeLists a partir de TOML — `magic.py` · `configure_deps`
✓ Barreira local usada para sincronizar workers antes de servir — `benchs/data_dist/server/main.cc` · `PBarrier`

### snapotter-hq/cloudron-snapotter — descartar

- Código: 18 arquivos, 4 KB; linguagens: sh 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ start.sh só prepara diretórios, gera senha de admin inicial com openssl e exporta variáveis de ambiente antes de executar o app via tsx (Node/TypeScript), sem nenhum código Rust — `start.sh` · `DEFAULT_PASSWORD`
✓ start.sh integra autenticação OIDC do Cloudron apenas por variáveis de ambiente (OIDC_ENABLED, OIDC_ISSUER_URL etc.), sem implementar lógica própria — `start.sh` · `OIDC_CLIENT_ID`
✓ start.sh sobe o processo com entrypoint.sh e tsx apontando para src/index.ts, confirmando que a aplicação empacotada é TypeScript, não Rust — `start.sh` · `tracing.ts`
✓ smoke-test.sh faz build Docker e espera a rota /api/v1/health responder, teste de saúde de empacotamento e não de agentes — `scripts/smoke-test.sh` · `cleanup`
✓ Prepara pastas de modelos IA e venv Python (/app/data/ai/venv, MODELS_PATH), indicando inferência de modelos via Python embutido, nada reaproveitável para o zylos — `start.sh` · `MODELS_PATH`
✗ O repositório tem 18 arquivos, 2 deles shell; o resto são manifestos, docs e imagens, sem código de gateway, CLI, cockpit ou sandbox — `Dockerfile` · `Dockerfile`

### snapotter-hq/unraid-community-apps — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Template XML de aplicativo do Unraid, não código Rust — `templates/snapotter.xml` · `snapotter`
✓ Licença AGPL-3.0 presente, sem fonte para avaliar — `LICENSE` · `LICENSE`
✗ Repositório tem apenas 7 arquivos e nenhuma linguagem com bytes de código — `README.md` · `README`
✗ Perfil XML do CA (Community Applications) do Unraid — `ca_profile.xml` · `ca_profile`
