<!-- rascunho GhostCLI; modelo: gpt-6-astra; repo OpenBot @ 3417abe63fe47cd8c617cae59717785ea24f82a4 2026-12-01 18:25:09 -0800; resumo 101987 chars; gerado em 2026-12-02T11:43:56.522Z; NAO conferido no codigo -->
# Relatório de Engenharia Reversa: OpenBot

## 1. Identificação

O repositório analisado é o **OpenBot**, na versão `1.2.7`, sob o commit `3417abe63fe47cd8c617cae59717785ea24f82a4` datado de 2026-12-01 (`package.json`, `desktop/src-tauri/Cargo.toml`). O projeto contém 6674 arquivos versionados, sendo a grande maioria escrita em TypeScript (4252 arquivos) e TSX (1542 arquivos), seguidos por Python (159), Rust (142) e Go (7) (resumo do repositório). A licença aplicada ao template da aplicação é a MIT, com copyright de 2026 pertencente à CopilotKit (`LICENSE`, `README.md`). O componente "CopilotKit Intelligence" possui licenciamento separado (`README.md`).

## 2. Propósito e público

O OpenBot é descrito como um espaço de trabalho modular e auto-hospedável para "colegas de trabalho de IA" (AI coworkers), voltado para o ambiente corporativo (`README.md`). O público-alvo inclui tanto usuários individuais que executam a aplicação localmente em seus laptops quanto equipes e empresas que utilizam a edição "OpenBot for Business", a qual oferece login corporativo, permissões de ferramentas, aprovações e auditoria (`README.md`). O sistema permite que os usuários escolham seus próprios modelos de IA, tragam seus próprios agentes e mantenham a propriedade de sua infraestrutura (`README.md`).

## 3. Arquitetura e stack

A arquitetura é dividida em três partes principais: frontends, backend e o serviço CopilotKit Intelligence (`README.md`).

- **Frontend Web:** Construído com React 19, Vite 7, Tailwind CSS 4, TanStack Router, TanStack Query e shadcn/ui, utilizando o runtime Bun (`app/package.json`, `package.json`).
- **Desktop:** Aplicação nativa construída com Tauri v2, onde o backend é escrito em Rust (edição 2021, rust-version 1.90) e o frontend utiliza React (`desktop/package.json`, `desktop/src-tauri/Cargo.toml`).
- **Mobile:** Aplicação desenvolvida com Expo (SDK ~55) e React Native 0.83 (`mobile/package.json`).
- **Backend/Servidor:** Executa a API do espaço de trabalho e os Bots integrados, publicado como imagens Docker assinadas e gráficos Helm para implantação no Kubernetes com PostgreSQL e armazenamento persistente (`README.md`, `docker-compose.yml`).
- **Banco de Dados:** PostgreSQL 17 com a extensão pgvector (`docker-compose.yml`).
- **Armazenamento de Objetos:** Um serviço S3-compatível baseado em MinIO é utilizado para armazenar artefatos com controle de versionamento (`docker-compose.yml`).
- **Agentes:** Múltiplos diretórios de agentes (`agent-adk`, `agent-ag2`, `agent-claude-sdk`, `agent-langgraph-ts`, etc.) escritos em Python ou TypeScript, containerizados via Dockerfile individual e comunicando-se através do protocolo AG-UI (resumo do repositório, `agent-ag2/src/main.py`, `agent-langgraph-ts/package.json`).

## 4. Funcionalidades principais

- **Integração Multi-modelo:** Suporte a OpenAI, Claude, Gemini e modelos abertos via endpoints compatíveis com OpenAI (`README.md`).
- **Execução de Computador (Computer Execution):** Provisionamento de máquinas virtuais ou containers isolados por usuário e bot, com suporte a provedores externos como Daytona, E2B ou Modal (`README.md`, `docker-compose.yml`).
- **Gestão de Artefatos:** Armazenamento versionado de artefatos gerados, onde cada salvamento cria uma nova versão no bucket S3/MinIO (`docker-compose.yml`).
- **Sistema de Aprovações e Auditoria:** Fluxos de aprovação de ações executadas pelos bots e registro de eventos de auditoria (`README.md`, resumo do repositório).
- **Extensão de Navegador (Recorder):** Uma extensão de navegador baseada em React e AG-UI para gravação e interação (`extension/package.json`).
- **Atualizações Automáticas Desktop:** O aplicativo desktop verifica e aplica atualizações assinadas sem necessidade de reinstalação manual, utilizando o plugin `tauri-plugin-updater` (`desktop/src-tauri/Cargo.toml`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Protocolo AG-UI:** É o mecanismo central para conectar agentes externos. Há integrações de primeira classe com frameworks como LangChain, Mastra, Pydantic AI, Agno, CrewAI, Anthropic Claude Agent SDK, Microsoft Agent Framework, Google ADK e AWS Strands (`README.md`, `agent-langgraph-ts/package.json`, `agent-mastra/package.json`).
- **MCP (Model Context Protocol):** Utilizado para conectar ferramentas externas aos agentes (`README.md`).
- **APIs REST e AsyncAPI:** A API é estritamente definida por especificações OpenAPI e AsyncAPI localizadas no diretório `api/`. Existem dezenas de testes automatizados para validar contratos OpenAPI (ex: `openapi-bots.test.ts`, `openapi-conversations.test.ts`) e verificação de quebras de compatibilidade (`api/asyncapi-diff.ts`, `README.md`, resumo do repositório).
- **Gerenciamento de Cofres (Vaults):** Integração com 1Password (via SDK em Go e helper nativo), HashiCorp Vault e AWS Secrets Manager (`README.md`, `desktop/onepassword-helper/go.mod`, `desktop/src-tauri/Cargo.toml`).
- **Webhooks e Sockets:** Comunicação em tempo real via WebSockets (ex: socket `artifactEvents` para sincronização de artefatos no Desktop) (`CHANGELOG.md`).

## 6. Estado, persistência e memória

- **Banco de Dados Relacional e Vetorial:** O estado principal, trilhas de auditoria, políticas e tabelas de agentes são persistidos no PostgreSQL com pgvector. O servidor aplica suas próprias migrações de banco de dados automaticamente durante a inicialização (`docker-compose.yml`, `README.md`).
- **Memória e Aprendizado:** O serviço "CopilotKit Intelligence" fornece conversas duráveis, memória, aprendizado automático (Automatic Learning) e serviços de governança (`README.md`).
- **Armazenamento de Arquivos/Artefatos:** O conteúdo dos artefatos nunca vai para o PostgreSQL; é armazenado exclusivamente no serviço de objetos (MinIO) com versionamento habilitado (`docker-compose.yml`).
- **Estado Local Desktop:** Credenciais de login para instâncias remotas são salvas no cofre nativo do sistema operacional (Keychain no macOS, Credential Manager no Windows, Secret Service no Linux) usando a biblioteca `keyring` (`desktop/src-tauri/Cargo.toml`).

## 7. Segurança, isolamento e permissões

- **Isolamento de Rede Rigoroso:** No Docker Compose, o banco de dados PostgreSQL e o armazenamento de objetos ficam em uma rede isolada (`data`), separada da rede padrão onde rodam os computadores dos agentes. Isso impede que um bot com acesso a shell alcance diretamente o banco de dados ou o storage através da resolução de DNS interna do Compose (`docker-compose.yml`).
- **Autenticação de Agentes:** Os endpoints dos agentes exigem um token validado via middleware HTTP (`x-openbot-agent-token`), comparado de forma segura contra timing attacks utilizando `hmac.compare_digest` (`agent-ag2/src/main.py`).
- **Sanitização de Logs:** O log do backend no Desktop foi corrigido para não mais gravar endereços de e-mail em texto plano, substituindo-os por IDs de conta e removendo tokens, chaves e nomes de usuários dos caminhos (`CHANGELOG.md`).
- **Assinatura Criptográfica:** O Desktop verifica o "security floor" (piso de segurança) usando assinaturas Ed25519 estritas (RFC 8032) via `ed25519-dalek`, e as atualizações do macOS são verificadas contra chaves públicas minisign (`desktop/src-tauri/Cargo.toml`).
- **Gerenciamento de Memória Segura:** Senhas obtidas do 1Password são zeradas da memória assim que descartadas, utilizando a crate `zeroize` (`desktop/src-tauri/Cargo.toml`).
- **Escopo OAuth:** Foi introduzido o escopo `openbot` para aplicativos próprios (Desktop, Mobile, CLI), garantindo acesso dinâmico a todas as permissões sem estourar limites de tamanho de URL de redirecionamento, enquanto aplicativos de terceiros recebem apenas os escopos explicitamente concedidos (`CHANGELOG.md`).

## 8. Observabilidade, testes, CI e maturidade

- **CI/CD:** Pipeline extenso no GitHub Actions com workflows específicos para builds de desktop (incluindo assinatura macOS), mobile, validação de modelos, varreduras de segurança (`security_zizmor.yml`), filas de mesclagem e orçamentos de CI (`ci-budgets.json`) (resumo do repositório).
- **Testes Automatizados:** O repositório possui uma suíte massiva de testes. Apenas no diretório `app/tests/` há mais de 1000 arquivos de teste. Os testes cobrem componentes UI, fluxos de API, contratos de agentes e lógica de negócios, executados localmente via `bun test` (`CONTRIBUTING.md`, resumo do repositório).
- **Validação de API:** Uso de Redocly para linting e empacotamento das especificações OpenAPI, além de scripts dedicados para detectar quebras de compatibilidade em esquemas AsyncAPI (`package.json`, `api/asyncapi-tools/package.json`).
- **Observabilidade Desktop:** O aplicativo desktop utiliza `tauri-plugin-log` para gerar logs rotacionados com carimbo de data/hora UTC e níveis de severidade, aplicando expressões regulares para redigir chaves e tokens antes da gravação em disco (`desktop/src-tauri/Cargo.toml`).
- **Política de Estabilidade:** Qualquer endpoint utilizado por um aplicativo lançado deve continuar funcionando por 12 meses, e migrações de banco de dados não podem quebrar um servidor em execução (`AGENTS.md`, `CONTRIBUTING.md`).

## 9. Limitações e lacunas observadas

- **Licenciamento Fragmentado:** Embora o template do aplicativo seja MIT, o núcleo de inteligência ("CopilotKit Intelligence") possui licenciamento separado e restritivo, exigindo licenças específicas para uso local, avaliação em Kubernetes ou produção (`README.md`).
- **Limitações de Plataforma no Desktop:** A API de Notificações nativa do WKWebView no macOS responde com "denied" sem perguntar ao usuário, exigindo que o Tauri intercepte e forneça as notificações via plugin nativo (`desktop/src-tauri/Cargo.toml`).
- **Resolução de Endereços Loopback:** O uso de `localhost` falha em algumas máquinas devido à ordem de resolução entre IPv6 (`::1`) e IPv4 (`127.0.0.1`), obrigando o sistema a publicar portas explicitamente em ambos os endereços loopback para garantir funcionamento universal (`docker-compose.yml`).
- **Tamanho de URLs de Autenticação:** O fluxo de login anterior solicitava mais de 90 permissões por nome na URL, ultrapassando o limite de 2048 caracteres e quebrando o login no OpenBot Cloud até a versão 1.2.7 (`CHANGELOG.md`).
- [NÃO CONSTA NO RESUMO] detalhes sobre limites exatos de taxa (rate limits) de execução de agentes em produção.

## 10. Multiagente, celular/remoto e outras superfícies

- **Multiagente:** O sistema suporta a coexistência de múltiplos frameworks de agentes no mesmo espaço de trabalho. Agentes construídos com stacks diferentes (ex: LangGraph, CrewAI, ADK) conectam-se via endpoints AG-UI e compartilham as mesmas políticas e ferramentas (`README.md`, resumo do repositório).
- **Celular/Mobile:** Presença de um aplicativo dedicado para iOS e Android construído com Expo e React Native, consumindo a mesma API do espaço de trabalho (`mobile/package.json`, `README.md`).
- **Superfície Desktop:** Aplicativo unificado para macOS (Apple Silicon e Intel) e Windows, atuando como um wrapper que orquestra o backend Docker localmente ou conecta-se a instâncias remotas via relay HTTP/1 em loopback (`desktop/src-tauri/Cargo.toml`, `README.md`).
- **Chat/Colaboração:** Integrações diretas com Slack e Microsoft Teams listadas como plataformas de frontend suportadas (`README.md`).
- **Extensão de Navegador:** Superfície adicional operando como um "Recorder" para capturar interações web, utilizando comunicação via Phoenix channels e IndexedDB falso para testes (`extension/package.json`).

## Funcionalidades marcantes

- **Arquitetura de Isolamento de Rede via Docker Compose:** A decisão explícita de mover o banco de dados e o armazenamento de objetos para uma rede Docker separada (`data`), distinta da rede onde os agentes ganham acesso a shell, demonstra um design de segurança defensiva profundo documentado nos próprios comentários de infraestrutura (`docker-compose.yml`).
- **Abstração Unificada via AG-UI:** A capacidade de rotear requisições transparentemente para agentes escritos em Python (ADK, AG2, CrewAI) ou TypeScript (LangGraph TS, Mastra) mantendo um contrato de streaming idêntico para o frontend (`agent-ag2/src/main.py`, `agent-langgraph-ts/package.json`, `README.md`).
- **Criptografia e Sanitização de Memória Nativa:** O uso combinado de `zeroize` para limpar senhas da RAM após o uso, `ed25519-dalek` para verificar pisos de segurança e regex para redigir tokens de logs antes de tocar o disco mostra uma maturidade rara em aplicações de interface de agente (`desktop/src-tauri/Cargo.toml`).
- **Versionamento de Artefatos via Object Storage:** Em vez de armazenar histórico de documentos no banco relacional, o sistema utiliza o versionamento nativo de objetos do MinIO/S3, tratando cada salvamento de artefato como uma nova versão imutável do objeto (`docker-compose.yml`).
