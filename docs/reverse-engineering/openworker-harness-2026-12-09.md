# openworker — a parte nova em Rust (harness/, skill de construtor, stt/) — 2026-12-09

- **Repositório analisado:** `andrewyng/openworker`, licença MIT, commit `83dc779` (2026-12-03).
- **O que foi lido:** código Rust de `harness/` (16 crates com código; testes cortados), `skills/openworker-harness-builder`, `stt/`, e `harness/README.md` + `docs/harness/` só como apoio. A parte Python `coworker/` já foi analisada em 03/12 em [`catalogo/andrewyng__openworker-report.md`](./catalogo/andrewyng__openworker-report.md) (itens F39.1 a F39.3) e não foi repetida aqui.
- **Quem fez o quê (GhostCLI):** leitura do código e comparação com o zylos por **GLM-5.3** (um grupo caiu duas vezes por instabilidade do GLM e foi refeito pelo **MiMo-V2.6-Pro**); rascunho e versão final da proposta por **GPTAstra**; revisão por **Opus 5.5** (modelo diferente de quem escreveu), com os arquivos reais do zylos anexados. A coordenação, a conferência por script e as decisões finais foram minhas (Claude).
- **Comparação feita contra:** `origin/master` do zylos-next em `1de4be53`.
- **Número da fase:** F46 é provisório (a F45 está no PR #227).

## Resumo em linguagem simples

1. O harness do openworker é grande (cerca de 7 MB de Rust) e quase todo voltado a rodar agentes como serviço: nuvem (AWS/GCP/Kubernetes), Postgres com vários clientes, publicação de equipes. Para o uso pessoal e local do zylos, isso não serve.
2. O que serve são peças menores e muito bem feitas: guardas de conteúdo que bloqueiam quando falham, um "porteiro" de git que confere antes de empurrar, controle do computador com botão de pânico, reconexão sem perder eventos, aplicação de patch que desfaz tudo se falhar no meio.
3. O zylos já tem a base de quase tudo isso. A comparação achou 7 mecanismos que o zylos já tem por inteiro, 330 em parte e 161 que não tem; a maioria dos 161 é coisa de nuvem.
4. O primeiro rascunho (15 itens) foi revisado e encolheu: 4 itens já estavam no plano (43.4, 14.3/37.3, 18.6, 34.17) e viraram **acréscimos** a esses itens, 1 foi cortado (catálogo em SQLite) e 1 tinha arquivo errado (corrigido).
5. Ficaram **10 itens novos, ~24 dias**, todos P1 ou P2. Nenhum P0: nada aqui é urgente nem corrige risco aberto.
6. Como o código é Rust e MIT, várias peças podem ser copiadas e adaptadas com o crédito no cabeçalho do arquivo. O `zylos-assimilator` serve para portar CLI ou skill tratados como caixa-preta, não para copiar módulos Rust; para isso basta copiar com crédito e escrever os testes.

## Como foi feito e o que foi conferido

| Etapa | Números |
|---|---|
| Pacotes de código (≤150 KB cada) | 47 pacotes, ~5 MB depois de tirar os testes |
| Fichas (GLM-5.3) | 47 fichas, 799 âncoras do openworker (255 mecanismos marcados "original", 243 "sólido") |
| Âncoras do openworker conferidas por script (o símbolo existe no arquivo citado) | **797 de 799 ok**; 145 tinham só o nome do arquivo e foram resolvidas pelo caminho completo; as 2 que falharam citavam o próprio nome do arquivo como símbolo (`lib.rs`, `process.rs` do git-broker) |
| Comparação com o zylos (GLM-5.3; 1 grupo por MiMo) | 498 vereditos: 7 TEMOS, 330 PARCIAL, 161 NAO; assimilar: 104 direto, 318 adaptar, 76 não |
| Âncoras do zylos conferidas por script | **333 de 334 ok**; falhou `crates/zylos-agente/src/juiz.rs \| JuizModelo` (o símbolo não existe nesse arquivo) |
| Âncoras de origem da proposta conferidas por script | 53 âncoras, 50 ok; 3 estavam no arquivo errado e foram corrigidas: `provider_error` fica em `harness/harness-sdk/src/transport.rs`, `Recorder` em `harness/observability/src/lib.rs`, `publish_checked` em `harness/git-broker/src/publication.rs` |
| Caminhos do zylos citados na proposta | todos existem, menos `crates/zylos-agente/src/sessao.rs` (o certo é `sessao_longa.rs`, corrigido no 46.7) |
| Fatos da revisão que conferi no código | `MAX_FILE_BYTES` em `files_api.rs`, `replay` em `event_bus.rs`, `guardar_antes` em `arquivos.rs`, `compute_digest`/`verify_integrity` em `registry.rs`, `env_clear` só em `zylos-prs/src/git.rs` (não em `repositorio.rs` nem em `worktree.rs`), e os itens 14.3, 18.6, 18.7, 23.9, 31.1, 34.17 e 43.4 no PLANO-100: tudo confirmado |

**O que rejeitei da revisão:** o revisor pediu para trocar o atalho de pânico do Windows por algo "POSIX". O zylos roda no Windows do dono; o atalho no Windows ficou (pelo plugin de atalho global do Tauri).

**Uma correção minha na versão final:** a lista "Não proposto" dizia que o zylos não tem ditado e que o laço do zylos roda fora de sandbox por desenho. O primeiro é falso (o cockpit tem `apps/zylos-cockpit/src/components/ditado.rs`); o segundo eu não conferi. Reescrevi os dois.

## Proposta F46 (versão final, depois da revisão)

### Tabela da F46

| # | Item | Onde no zylos | Prioridade | Dias | Aceite testável |
|---|------|---------------|------------|------|-----------------|
| 46.1 | Erros de provedor sanitizados | `zylos-pensar/src/falhas.rs` | P1 | 1 | Erro do provedor vira tipo tipado sem corpo cru nem chave; `x-request-id` só se alfanumérico e sem conter a chave da API; retry só quando `retry_after` explícito |
| 46.2 | Parada de emergência e concessão com prazo no controle do computador | `apps/zylos-desktop/src-tauri/src/computador/` | P1 | 5 | Atalho global no Windows (via plugin Tauri) encerra o controle em <500 ms mesmo com agente travado; injeção de tecla é recusada se o humano segura modificador; concessão expira e pede revalidação |
| 46.3 | Re-attach de sessão com cursor e aviso de lacuna | `zylos-live-comm` | P1 | 3 | Cliente reconecta, envia último cursor recebido; servidor pagina eventos faltantes ou sinaliza lacuna se o journal foi truncado; eventos entregues não são repetidos |
| 46.4 | apply_patch multiarquivo com rollback usando pontos::guardar_antes | `zylos-ferramentas`, novo `patch.rs` ao lado de `arquivos.rs` | P1 | 2 | Patch multiarquivo que usa `pontos::guardar_antes`; falha no meio reverte via checkpoints; teste aplica 10 hunks, simula falha no 5º e confere workspace idêntico ao original via git diff |
| 46.5 | Escritor de rastro dedicado com fila limitada e contador de descartes | `zylos-agente/src/rastro.rs`, `ExportadorOtlp` | P2 | 2 | Thread próprio com mpsc limitado; pico de eventos não bloqueia o agente; contador de descartes visível no painel; conversa com item 23.9 |
| 46.6 | Recuperação da conversa no desktop após reinício | `apps/zylos-desktop/src-tauri/src/eventos.rs` + rota de histórico no gateway | P1 | 3 | Reiniciar o desktop chama nova rota de histórico paginado e remonta mensagens na UI; painel já se recupera pelo evento "resumo"; conversa com 31.1 (chat.jsonl) |
| 46.7 | Identidade de host por digest na sessão longa | `zylos-agente/src/sessao_longa.rs` | P2 | 1 | Sessão exportada confere digest de bundle+política+endpoint; incompatibilidade devolve erro tipado ao importar |
| 46.8 | Entrega de código por git bundle verificado | `zylos-agente/src/worktree.rs` | P2 | 2 | Exportação gera bundle com fsck estrito usando invólucro de git do item 43.4; importação confere SHA-256 e marker antes de qualquer checkout |
| 46.9 | Concessões de publicação por prefixo de ramo e prazo | `zylos-prs/src/git.rs` + `zylos-approval` | P2 | 3 | Struct de concessão limita escrita a prefixos de ramo e expira em prazo definido; publicação valida concessão ativa antes de push; revogação imediata |
| 46.10 | Artefatos locais com SHA-256 e retomada | crate nova `zylos-artefatos` | P2 | 2 | Upload de arquivo grande confere SHA-256 final e retoma apenas o que faltou se o processo cair; sem chunks fixos obrigatórios |
| | **Total** | | | **24** | |

### Detalhe dos itens

#### 46.1 — Erros de provedor sanitizados
- **O que:** Transformar erros crus de provedores de IA em tipos seguros, removendo corpos gigantes e garantindo que nenhuma chave de API vaze nas mensagens ou nos registros de atividade.
- **Onde:** `crates/zylos-pensar/src/falhas.rs`.
- **Como:** A estrutura de erro passa a usar validação estrita de campos. O identificador de requisição (`x-request-id`) só é guardado se for puramente alfanumérico, tiver no máximo 128 bytes e não contiver a chave da API. O tempo de espera para tentar de novo (`retry_after`) só é respeitado se vier explícito do provedor. A mensagem mostrada ao dono é fixa e limpa, sem texto de erro interno.
- **Por quê:** Provedores devolvem erros enormes que às vezes incluem a chave secreta dentro do texto. Hoje o erro é uma string crua que pode vazar em logs.
- **Origem no openworker:** `harness/harness-sdk/src/transport.rs | provider_error`
- **No zylos hoje:** O arquivo `falhas.rs` já classifica erros em categorias e sabe se vale a pena tentar de novo, mas não filtra o identificador de requisição nem protege contra vazamento de chaves no corpo do erro.
- **Trazer do openworker:** adaptar

#### 46.2 — Parada de emergência e concessão com prazo no controle do computador
- **O que:** Adicionar um botão de pânico global, um prazo de validade para o controle automático e uma trava que impede o agente de digitar se o dono estiver segurando teclas modificadoras (como Shift ou Ctrl).
- **Onde:** `apps/zylos-desktop/src-tauri/src/computador/`.
- **Como:** O arquivo `regras.rs` já possui `ControleComputador` e `pode_digitar`. Este item acrescenta três coisas: um atalho global de pânico registrado via plugin de atalho global do Tauri (funcionando diretamente no Windows do dono, ignorando restrições POSIX do ambiente de compilação); uma concessão de controle que expira automaticamente após um tempo e exige nova permissão; e uma checagem extra em `pode_digitar` que recusa a injeção de teclas se o hardware detectar que o humano está segurando um modificador.
- **Por quê:** O zylos roda no Windows do dono e controla mouse e teclado. Se o agente travar num laço infinito, o dono precisa de um atalho infalível para parar tudo, e o sistema não pode digitar por cima do que o humano está escrevendo.
- **Origem no openworker:** `harness/examples/computer-tools/src/lib.rs | Lease, Observation, State` e `windows.rs | emergency_stop, inputs, execute`
- **No zylos hoje:** O `regras.rs` já tem regras robustas de controle e bloqueio de janelas sensíveis, mas falta o atalho de pânico, o prazo de validade da concessão e a leitura de modificadores físicos.
- **Trazer do openworker:** adaptar

#### 46.3 — Re-attach de sessão com cursor e aviso de lacuna
- **O que:** Permitir que o painel ou o celular reconecte após uma queda de rede, retomando exatamente de onde parou, e avisar o usuário se algum pedaço da conversa foi perdido no meio do caminho.
- **Onde:** `crates/zylos-live-comm`.
- **Como:** O método `replay(topic, last_sequence, limit)` já existe no `event_bus.rs` e faz o trabalho pesado de buscar eventos antigos. O que falta é o protocolo no cliente: ao reconectar, o cliente envia o último número de sequência (cursor) que recebeu. O servidor usa o replay existente para enviar o que falta. Se o diário de eventos foi limpo e houver um buraco, o servidor devolve um aviso de lacuna explícito em vez de fingir que está tudo certo.
- **Por quê:** Quando a rede cai, o cliente perde eventos. Sem esse protocolo, o painel mostra informações desatualizadas ou duplicadas.
- **Origem no openworker:** `harness/harness-sdk/src/driver.rs | run, attach`
- **No zylos hoje:** O barramento de eventos já tem backpressure, persistência, replay e fila de mortos, mas o cliente não possui o protocolo de re-attach nem o aviso de lacuna.
- **Trazer do openworker:** adaptar

#### 46.4 — apply_patch multiarquivo com rollback usando pontos::guardar_antes
- **O que:** Um aplicador de mudanças de código que altera vários arquivos de uma vez. Se falhar no meio, desfaz tudo automaticamente usando os pontos de salvamento que o zylos já cria.
- **Onde:** `crates/zylos-ferramentas/`, num arquivo novo `patch.rs` criado ao lado de `arquivos.rs`.
- **Como:** Antes de tocar em qualquer arquivo, o sistema chama `pontos::guardar_antes` (que já existe no zylos) para tirar uma foto do estado atual. As mudanças são aplicadas. Se uma delas falhar, o sistema lê as fotos tiradas e restaura todos os arquivos afetados. Não há limite artificial de tamanho de arquivo (sem restrição de 256 KB).
- **Por quê:** O agente edita dezenas de arquivos por turno. Hoje, se uma edição falha no meio, o projeto fica quebrado e o dono precisa limpar manualmente.
- **Origem no openworker:** `harness/runtime/src/coding/patch.rs | apply`
- **No zylos hoje:** O `arquivos.rs` já tem funções seguras de leitura, escrita e edição simples que contam ocorrências de texto e chamam `pontos::guardar_antes`, mas não existe um aplicador de patches unificado para múltiplos arquivos com reversão automática de lote.
- **Trazer do openworker:** direto

#### 46.5 — Escritor de rastro dedicado com fila limitada e contador de descartes
- **O que:** Separar a gravação de telemetria (rastros) numa fila própria com limite de tamanho. Se o coletor de dados travar, o zylos descarta os rastros mais antigos em vez de travar o agente principal.
- **Onde:** `crates/zylos-agente/src/rastro.rs`, estendendo o `ExportadorOtlp`.
- **Como:** Criar um thread dedicado com um canal de comunicação limitado. O agente apenas coloca os eventos na fila e segue trabalhando. Se a fila encher, o evento é descartado e um contador atômico de descartes é incrementado. Esse contador aparece no painel de saúde. Este item conversa diretamente com o item 23.9 (rastro visual).
- **Por quê:** Picos de atividade hoje fazem o agente esperar o exportador de telemetria responder, travando a execução. Telemetria deve ser um esforço melhor-possível, não um bloqueio.
- **Origem no openworker:** `harness/observability/src/lib.rs | Recorder`
- **No zylos hoje:** O `ExportadorOtlp` existe, mas envia o rastro inteiro de forma síncrona no fim da execução. Se o coletor demorar, o encerramento atrasa.
- **Trazer do openworker:** direto

#### 46.6 — Recuperação da conversa no desktop após reinício
- **O que:** Fazer o aplicativo de desktop reconstruir o histórico da conversa aberta após ser fechado ou travar, buscando as mensagens que estão salvas no servidor.
- **Onde:** `apps/zylos-desktop/src-tauri/src/eventos.rs` e uma nova rota de histórico no gateway.
- **Como:** O painel de tarefas já se recupera sozinho porque o gateway manda um evento "resumo" completo a cada conexão. O que falta é a conversa. Será criada uma rota paginada no gateway que serve o histórico. Ao iniciar, o desktop chama essa rota e preenche a tela. Este item conversa com o 31.1, que define o formato de armazenamento das conversas (`chat.jsonl`).
- **Por quê:** Hoje, se o aplicativo fecha, a conversa some da tela e o dono precisa abrir o navegador para ver o que estava acontecendo.
- **Origem no openworker:** `harness/desktop-starters/templates/tauri-game-builder/src-tauri/src/recovery.rs | Projection, save`
- **No zylos hoje:** O `eventos.rs` lê o estado agregado do painel via eventos, mas não busca o histórico bruto da conversa.
- **Trazer do openworker:** adaptar

#### 46.7 — Identidade de host por digest na sessão longa
- **O que:** Criar uma impressão digital única baseada no pacote de regras, política e endereço do servidor, para garantir que uma sessão salva seja reaberta exatamente no mesmo ambiente lógico.
- **Onde:** `crates/zylos-agente/src/sessao_longa.rs`.
- **Como:** Calcular um resumo criptográfico (SHA-256) combinando os dados do ambiente. Ao exportar e depois importar uma sessão, o sistema compara o resumo salvo com o atual. Se forem diferentes, devolve um erro claro impedindo a execução cega.
- **Por quê:** O dono pode exportar uma sessão de uma máquina e abrir em outra. Se as configurações mudaram, rodar comandos antigos pode causar danos.
- **Origem no openworker:** `harness/runtime/src/connections.rs | host_identity`
- **No zylos hoje:** O `sessao_longa.rs` gerencia sessões duráveis e valida mudanças de escopo, mas não calcula nem confere identidade de host por resumo criptográfico.
- **Trazer do openworker:** adaptar

#### 46.8 — Entrega de código por git bundle verificado
- **O que:** Transferir código entre agentes ou máquinas empacotando o histórico do git num único arquivo verificável, usando o invólucro de segurança de git que será criado no item 43.4.
- **Onde:** `crates/zylos-agente/src/worktree.rs`.
- **Como:** Para exportar, gerar o pacote de git e verificar sua integridade com checagem estrita. Gravar um marcador antes de alterar qualquer coisa. Para importar, conferir o resumo criptográfico e o marcador, e só aceitar avanços rápidos que correspondam exatamente à versão esperada. Todas as chamadas ao git passam pelo invólucro seguro do item 43.4.
- **Por quê:** Agentes trocam código entre si. Sem verificação rigorosa, um pacote corrompido pode apagar trabalho.
- **Origem no openworker:** `harness/git-broker/src/publication.rs | publish_checked`
- **No zylos hoje:** O `worktree.rs` gerencia áreas de trabalho e já desativa ganchos de git locais, mas não gera pacotes de transferência nem usa o invólucro endurecido.
- **Trazer do openworker:** adaptar

#### 46.9 — Concessões de publicação por prefixo de ramo e prazo
- **O que:** Criar autorizações temporárias que permitem ao agente publicar código apenas em ramos específicos (ex: `feature/*`) e apenas por um tempo determinado.
- **Onde:** `crates/zylos-prs/src/git.rs` e integração com `zylos-approval`.
- **Como:** Uma estrutura de dados define quais prefixos de ramos estão liberados e qual o horário de expiração. Antes de publicar, o sistema checa se existe uma autorização válida para aquele ramo. Se o prazo passou ou o ramo não bate, a publicação é recusada antes mesmo de tentar conectar à rede. A revogação é imediata.
- **Por quê:** Evitar que um erro no plano do agente resulte em código enviado para o ramo principal sem aprovação humana.
- **Origem no openworker:** `harness/git-broker/src/publication.rs | publish_checked`
- **No zylos hoje:** O módulo de git já bloqueia sobrescrita de ramos existentes e valida caminhos, mas não possui o conceito formal de autorização temporária por prefixo.
- **Trazer do openworker:** direto

#### 46.10 — Artefatos locais com SHA-256 e retomada
- **O que:** Um sistema simples para guardar arquivos grandes gerados localmente, conferindo a integridade no final e permitindo continuar de onde parou caso o programa feche no meio.
- **Onde:** Crate nova `zylos-artefatos`.
- **Como:** Versão enxuta focada no uso pessoal local. Divide o arquivo, grava no disco, calcula o resumo criptográfico final e guarda um manifesto. Se o processo cair, a próxima tentativa lê o manifesto, verifica o que já está gravado e baixa/gera apenas o que falta. Não impõe tamanhos fixos complexos de pedaços.
- **Por quê:** O dono baixa modelos pesados e gera artefatos grandes. Hoje, uma queda obriga a começar tudo do zero.
- **Origem no openworker:** `harness/artifacts/src/lib.rs | put, verify, create, get`
- **No zylos hoje:** Não existe. O gateway atual limita uploads a 10 MB e grava tudo de uma vez.
- **Trazer do openworker:** adaptar

### Acréscimos a itens já planejados

- **43.4** ← Acrescentar `--force-with-lease` e checagem `merge-base --is-ancestor` no push; adicionar watchdog que mata o processo git no drop; aplicar limpeza de ambiente (`env_clear`) também em `zylos-ferramentas/src/repositorio.rs` e `zylos-agente/src/worktree.rs` (hoje só `zylos-prs/src/git.rs` usa). Origem: `harness/git-broker/src/publication.rs | publish_checked` e `harness/git-broker/src/process.rs | watchdog`.
- **14.3 e 37.3** ← Acrescentar guardrails do openworker: falha do detector resulta em bloqueio total (fail-closed); modo sombra que apenas registra sem interromper; feedback de bloqueio testado contra o próprio detector antes de ir ao modelo; revalidação do texto final após redação. Origem: `harness/guardrails/src/engine.rs | apply_scoped, safe_block, bounded`.
- **18.6** ← Acrescentar preview de conteúdo gerado pelo agente servido em origem própria com política de segurança restrita (`CSP default-src 'none'`). Origem: `harness/desktop-starters/templates/tauri-game-builder/src-tauri/src/main.rs | register_uri_scheme_protocol`.
- **34.17** ← O upload retomável já planejado (protocolo TUS) cobre os anexos em pedaços do openworker; não criar protocolo próprio de pedaços na F46.

### Não proposto e por quê

- **Catálogo SQLite de ferramentas:** O registro atual (`registry.rs`) já calcula resumos criptográficos e verifica integridade periodicamente. Mudar para SQLite agora quebraria a arquitetura baseada em arquivos. Fixar versões por sessão fica como ideia futura.
- **Deploy em nuvem AWS/GCP/Kubernetes:** O zylos é uma ferramenta de uso pessoal local no Windows/macOS/Linux. Infraestrutura de nuvem, sondas de identidade AWS, reconciliação Helm e geração de templates CloudFormation estão fora do escopo.
- **Store-postgres multi-inquilino:** Filas com travas de banco de dados (`FOR UPDATE SKIP LOCKED`) e revisores de conformidade por gatilhos SQL são específicos de Postgres multi-inquilino. O zylos usa armazenamento local leve.
- **Ditado local offline (`stt/`, whisper.cpp + cpal):** o zylos já tem ditado no cockpit (`apps/zylos-cockpit/src/components/ditado.rs`). Boas ideias do `stt/` para quando o ditado for mexido: download do modelo em `.part` com SHA-256 e cancelamento, timeout por leitura em vez de total, marcador de verificado com data do arquivo (`stt/src/lib.rs | install_default_model_with_progress`, `model_verification_marker_matches`).
- **Onde roda o laço (cluster/openshell):** decide em qual máquina de um cluster o laço do agente roda (`docs/harness/guides/openshell.md`); é assunto de nuvem, sem uso no zylos local.


## Anexo — o que cada pacote faz (fichas do GLM-5.3)

| Pacote | Mecanismos “original” | Resumo (GLM-5.3) |
|---|---|---|
| 01-artifacts | 7 | Crate de artefatos duráveis imutáveis: bytes versionados em chunks de 1 MiB + manifest, com store plugável (filesystem, S3, Azure) atrás de uma trait `Backend` mínima. A autoridade de metadados fica no catálogo PostgreSQL do host; esta crate só publica bytes a |
| 02-compliance | 1 | Define o contrato de evidência de metadados de compliance do harness: projeta eventos de agentes em registros allowlist (não é arquivo de transcrição), valida configuração/consultas e implementa checkpoint durável com lease para entrega de eventos a sinks, com |
| 03-desktop-starters | 3 | Scaffolder de apps desktop (Electron/Tauri) para o harness openworker, gerando uma UI de agente que constrói jogos HTML jogáveis. O pacote é majoritariamente documentação + template Tauri em Rust que embute o SDK Rust, registra um tool `show_preview` e serve o |
| 04-examples | 4 | Exemplos do SDK OpenWorker: apps de referência (Arcade Studio, InspectionBuddy, quickstart) e crates de ferramentas nativas opcionais (computer-tools, device-tools, notification-tools) que registram tools Rust num runtime. O núcleo técnico relevante está nas t |
| 05-git-broker | 7 | Adapter confiável de repositório Git para o harness do openworker: faz staging de commits exatos (export sem checkout) e publicação de bundles via push, com autorização externa via `Grant`. Projetado para semântica de efeito único em dispatch durável: conexão  |
| 06-guardrails | 5 | Crate de guardrails de conteúdo "app-owned": avalia regras (regex, cartões, segredos, detector por modelo) e hooks por fase do pipeline (input, output, tool call/result) sobre o texto, produzindo uma `Evaluation` com findings sem conteúdo original e uma decisã |
| 07-harness-sdk-1 | 5 | SDK Rust que embute (ou gerencia via processo filho) o runtime de agentes do OpenWorker na aplicação: definição declarativa de `Agent`, sessões/runs duráveis com interrupções, times/quadros de trabalho, credenciais de provider resolvidas no processo do app e c |
| 08-harness-sdk-2 | 5 | Parte do SDK "harness" do openworker: o `HarnessClient`/host que executa runtimes de agentes (coworkers) com sessões duráveis, tools de aplicação via callbacks, anexos em chunks, e exportação de scores/compliance. Inclui o host multi-agente com reconciliação p |
| 09-harness-sdk-3 | 6 | Este trecho cobre a camada "host" do SDK do openworker: o boundary confiável que expõe observabilidade, evidência de conformidade e execuções de agentes (`run`) via protocolo, além de compilação de tipos de agentes com escopo de equipe, reconciliação de aposen |
| 10-harness-sdk-4 | 3 | SDK cliente do openworker: conecta a runtimes de agentes em três backends (host in-process, runtime embutido, processo filho via stdio JSON-RPC) e a um serviço REST/SSE remoto, com reconexao, idempotência e verificação de identidade. Inclui também uma ponte de |
| 11-observability | 7 | Camada de gravação diagnóstica de observabilidade: converte records de telemetria em `Step`s imutáveis somente-metadados, grava-os num banco dedicado (SQLite ou PostgreSQL) através de um escritor independente e limitado, e oferece consultas delimitadas (`timel |
| 12-partner | 0 | Diretório de integração para parceiros que criam executáveis customizados com ferramentas Rust nativas linkadas. Contém documentação de roteamento para guias/SDKs e um par de fixtures de teste que verificam o protocolo nativo ponta a ponta: uma ferramenta nati |
| 13-runtime-1 | 6 | Runtime de agentes do OpenWorker: coordenação de equipes de agentes com documento transacional durável (roster, mensagens, orçamento, handoff de código), cliente MCP sobre gateways OpenShell mTLS, e adaptador de provider Anthropic com decodificador de streamin |
| 14-runtime-2 | 6 | Este pacote implementa o runtime do agente openworker: ferramentas internas de memória/agendamento duráveis com controle de revisão e capacidades, uploads de anexos imutáveis com validação de bytes, orçamento durável de geração, carregamento/verificação de bun |
| 15-runtime-3 | 8 | Ferramentas de coding first-party (arquivos, patch, processos, git, web) executadas via MCP stdio dentro do workspace, com forte enfase em limites, hashes CAS e atomicidade. O submódulo `coding_handoff` define o contrato portável de handoff de código baseado e |
| 16-runtime-4 | 7 | Parte do runtime do openworker que cobre transferência segura de artefatos Git entre agentes (import/export chunkado com receipts verificáveis), o ciclo de submissão/verificação/integração de código em equipes, uma política de compactação de histórico derivada |
| 17-runtime-5 | 5 | Núcleo de runtime de agentes do openworker: conexão a MCPs (subprocesso supervisionado direto, HTTP local, OpenShell remoto), gestão de ambientes/execução com semântica de "resultado incerto" (nunca reexecutar ações ambíguas), integrações configuráveis com pol |
| 18-runtime-6 | 6 | Núcleo do runtime de agentes OpenWorker: o canal de stdio versionado entre o "driver" no host e o modelo iterando dentro do sandbox (loop de contexto incremental → inferência → proposta → commit durable), a abstração de chamada de modelo (múltiplas APIs, telem |
| 19-runtime-7 | 8 | Este trecho do runtime implementa a borda JSON-RPC sobre stdio do SDK (protocol.rs), o modelo tipado de falhas/telemetria de provedores LLM e adapters nativos com contexto de equipe de agentes (provider.rs, provider_adapters.rs), um gate de tokens de acesso cu |
| 20-runtime-8 | 3 | Este módulo é o coração do harness: o struct `Runtime` orquestra sessões duráveis, turnos, amostragem do modelo com orçamento, execução de ferramentas MCP (sandbox OpenShell, direto ou HTTP), compação de contexto, interações de aprovação, equipes de agentes e  |
| 21-runtime-9 | 7 | Núcleo do runtime de agentes openworker: pipeline de guardrails (checagem de input, tool-call, tool-result e output do modelo com retry limitado), integração com sandbox NVIDIA OpenShell (ciclo de vida pinado, mTLS, MCP sobre exec gRPC), observers duráveis dre |
| 22-runtime-10 | 8 | Este pacote é a camada de persistência e coordenação do runtime de agentes: um `Store` SQLite (WAL, lock exclusivo de arquivo, sessões/histórico/eventos append-only) que implementa a trait `StateStore`, mais o domínio de "times" de agentes — boards de itens, f |
| 23-runtime-11 | 7 | Este trecho do runtime implementa o "harness" multiagente: boards de equipes lead/worker com itens e transições transacionais, catálogo de tipos com propostas/aprovações duráveis, ciclo de vida de membros (placement, retirement, workspaces), políticas de ferra |
| 24-security-adapters | 3 | Adapter de scanner de segurança outbound opcional para o harness openworker. Implementa um `Scanner` que envia apenas o texto de uma fronteira selecionada (input/output/tool) para um serviço de varredura externo (protocolo próprio "SelectedContext v1" ou contr |
| 25-server-reference-1 | 5 | Adaptador de servidor HTTP (axum + PostgreSQL) que expõe sessões do runtime openworker via REST/SSE, com workers independentes que reivindicam sessões do banco (padrão API/workers desacoplados, sem socket vivo). Inclui também camadas de autorização por papel,  |
| 26-server-reference-2 | 4 | Binário executável de referência do openworker que agrupa todos os papéis do plano de controle — API HTTP, workers de sessão, controlador de provisionamento, workers de eval e de observação — sobre `PostgresStore` e runtime OpenShell. Implementa catalogação de |
| 27-server-reference-3 | 4 | Serviços confiáveis ("harness") que executam I/O de import/export de fontes, integrações, colocação de ambientes, publicação Git, compilação de tipos de equipe e preparação de workspaces — sempre fora dos sandboxes dos agentes. Inclui também uma API HTTP (axum |
| 28-service-cli-1 | 7 | CLI Rust (clap) que gera planos de deploy offline imutáveis (AWS/GCP/Azure), verifica-os localmente (inspect/validate), exporta artefatos de identidade/infraestrutura (CloudFormation/IAM, scripts de bootstrap), faz preflights read-only e instala em kind/Kubern |
| 29-service-cli-2 | 8 | Camadas de deployment cloud do `service-cli`: geração offline de grafos ARM/AWS (infraestrutura Azure, bootstrap de identidade AWS), ciclo de vida cloud com controle durável em Blob (ETag CAS) e cleanup autônomo por Container Apps Job, preflight read-only via  |
| 30-service-cli-3 | 10 | Este pacote é o "harness" de implantação em nuvem do service-cli: um runtime de ciclo de vida para provisionar (AWS CloudFormation/EKS/ECR/Lambda), observar e destruir stacks, publicar imagens em ECR, fazer handoff de instalação Kubernetes, aplicar artefatos d |
| 31-service-cli-4 | 7 | Implementa o ciclo de vida de deployment GCP do openworker como máquina de estados durable: um objeto de controle imutável (content-addressed) + checkpoint CAS no Cloud Storage dirigem criação/destruição de um deployment Terraform via Cloud Infrastructure Mana |
| 32-service-cli-5 | 6 | Subsistema de deployment do CLI: observação read-only do bootstrap GCP (`gcloud`), journal de ciclo de vida em fases com despacho assíncrono, empacotamento determinístico do guard Lambda (ZIP sem dependências), exportação offline de templates CloudFormation AW |
| 33-service-cli-6 | 6 | Implementa o ciclo de vida de implantação do serviço openworker em Kubernetes (kind local, EKS, AKS) como um instalador com journal persistido, planos com digest e receitas de identidade — nada é adotado ou reexecutado sem prova de efeito original. Um `up` uni |
| 34-service-cli-7 | 3 | Implementa o fluxo `up` do CLI de serviço, que provisiona infraestrutura AWS/Azure e instala a stack no Kubernetes sem nunca repetir mutações de resultado incerto. Tudo se apoia em "receipts" duráveis locais: cada escrita na nuvem tem intenção persistida antes |
| 35-service-cli-8 | 3 | CLI fina (`owcluster`) do OpenWorker Service: cliente de sessões/submissões/aprovações, gestão de catálogos e credenciais, e um subcomando `deploy` que orquestra provisioning AWS/Azure via CLIs nativas com resolução read-only de máquinas, catálogos de preço pú |
| 36-store-postgres-1 | 7 | Adaptador PostgreSQL do trait `StateStore` do runtime openworker, implementando persistência durável e transacional de sessões, fila de turnos idempotente (submissão por nós de API), controles fora-de-banda (aprovações/cancelamento), propriedade de execução po |
| 37-store-postgres-2 | 6 | Camada de persistência PostgreSQL do runtime openworker: posse de sessões por lease/epoch com eventos e histórico canônicos append-only, fila de controles de operador, ambientes remotos com attachments, e subsistemas de avaliação (judge, replay, agendamento) e |
| 38-store-postgres-3 | 7 | Adapter StateStore em PostgreSQL (crate `postgres` síncrona em thread dedicada) que dá durabilidade ao runtime de agentes: sessões, submissions, leases, eventos/audit, avaliações (datasets, avaliadores versionados, jobs), guardrails consultáveis e registro de  |
| 39-store-postgres-4 | 6 | Extensões do store PostgreSQL para modo "serviço": catálogo imutável de releases/perfis com admissão durável de operações, pools de workers com presença e cobertura, e outbox de jobs para importações/integrações de equipe com semântica "uma única dispatch". Ta |
| 40-store-postgres-5 | 8 | Persistência PostgreSQL do harness para operações de equipe de agentes: placements de ambientes (sandboxes), publicações em repositórios, recepções/checkouts de fontes, submissões e tipos delegados — todos modelados como "outboxes" duráveis com intenções (`Int |
| 41-store-postgres-6 | 4 | Implementação Postgres durável do "harness" do openworker: store de equipes (boards) com eventos/commands idempotentes, entrega de turnos entre membros via fila de submissions, e um worker de slots que faz claim de sessões por lease com heartbeat, drain planej |
| 42-telemetry | 5 | Instrumentação de telemetria por instância do runtime, content-free por padrão: registros fixos de operações/outcomes, hashes de identidade, contagens de tokens e métricas, sem subscriber global nem provedor implícito. Um thread dedicado com fila limitada desp |
| 43-tools-sdk | 3 | SDK de contrato (crate pequena) para ferramentas nativas de parceiro e registro explícito de provedores MCP no harness OpenWorker. Define o trait `Tool`, descritores, contexto de execução com cancelamento/progresso, e o modelo de seleção por bundle: apenas as  |
| 44-apoio-docs-1 | 7 | Este pacote é a documentação do OpenWorker Harness SDK: o README do repositório e os guias (architecture, sessions/approvals, guardrails, attachments, providers, observability, compliance, deployment em AWS/Azure/GCP/Kubernetes/Railway). Não contém código Rust |
| 45-apoio-docs-2 | 6 | Este pacote é a documentação de guias do harness (docs/harness/guides/*.md), cobrindo sessões duráveis e recuperação, streaming com retries e diagnósticos de provedor, sub-agentes/equipes, registro de ferramentas/MCP, troubleshooting e upgrades de storage. É m |
| 46-skill-builder | 5 | Skill de documentação que ensina a construir apps desktop (Electron/Tauri), web (Node server + harness como subprocesso Rust) e scripts Node locais sobre o OpenWorker Harness SDK. Cobre o ciclo de vida (`Harness.start` → `createAgent` → sessões streamadas), fe |
| 47-stt | 1 | Crate autônoma de ditado local offline (whisper.cpp via whisper-rs + cpal) para hosts OpenWorker. Expõe `Dictation`, um gerenciador reutilizável de sessão única de microfone que baixa/verifica o modelo, grava áudio em memória e transcreve sob demanda. Sem depe |

As fichas completas, a comparação por mecanismo e a revisão ficam fora do repositório (pasta `target/` local), por serem saída bruta de modelo.
