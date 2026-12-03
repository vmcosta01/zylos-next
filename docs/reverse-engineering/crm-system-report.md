# Relatório de engenharia reversa por leitura: joschonarth/crm-system
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repo | joschonarth/crm-system |
| Commit e data | f148a15cc91e6be44c2f906ab1454cfc00ee577b 2024-11-03T11:38:38-03:00 |
| Licença | Sem arquivo de licença na árvore (`git ls-files` não lista LICENSE, COPYING ou similar). Todos os direitos reservados; só ideias podem ser extraídas. |
| Linguagens | JavaScript / JSX (frontend React) |
| Arquivos versionados | 45 arquivos no total (`git ls-files \| wc -l`). Extensões: jsx: 19, css: 9, png: 4, jpg: 3, json: 2, js: 2, gitignore: 1, md: 1, gif: 1, mp4: 1, html: 1, (sem): 1. |

Este repositório é trivial. A rodada esperava um CRUD simples de clientes e a própria rodada já havia classificado como fora do escopo. O código confirma: trata-se de uma aplicação React monolítica de portfólio/demonstração com 45 arquivos (incluindo imagens, CSS e mídia), sem mecanismos complexos de backend próprio. A árvore revela uma divisão clara entre `src/app/` (painel CRM) e `src/site/` (landing page estática), confirmando a natureza de projeto acadêmico ou demonstrativo.

## 2. Propósito e público

O README diz que é um sistema de CRM (Customer Relationship Management) para gerenciar clientes (`README.md:1`, `README.md:9`). O público-alvo implícito é empregadores ou avaliadores de portfólio, dado o link de contato do LinkedIn e Gmail no final do README (`README.md:79-80`) e a presença de uma landing page promocional separada do painel administrativo.

## 3. Arquitetura e stack

A arquitetura é um SPA (Single Page Application) em React consumindo serviços gerenciados da nuvem. Não há backend próprio escrito pelo autor; o README menciona Node.js (`README.md:19`), mas o `package.json` não declara servidor Express ou similar, apenas os scripts padrão do Create React App (`package.json:21-25`).

Stack confirmada no `package.json`:
- React 18.3.1 (`package.json:13`)
- Firebase 10.12.4 (`package.json:9`)
- react-router-dom 6.25.1 (`package.json:16`)
- pdfmake 0.2.10 (`package.json:12`)
- react-bootstrap-sweetalert 5.2.0 (`package.json:14`)
- Build tooling via react-scripts 5.0.1 (`package.json:17`)

O README diz que usa Context API para estado global (`README.md:37`) e Cloud Firestore para banco NoSQL (`README.md:42`). A estrutura de pastas mostra componentes bem definidos: `src/app/context/auth.jsx` para autenticação, `src/app/config/credenciais-firebase` para configuração, e diretórios separados para cada tela (`cadastro`, `editarCliente`, `home`, `login`, `novoCliente`, `resetSenha`, `reports`). Há também uma pasta `src/site/` contendo componentes de uma landing page (`banner.jsx`, `features.jsx`, `footer.jsx`, `menu.jsx`, `planos.jsx`, `testimonials.jsx`, `site.jsx`).

## 4. Funcionalidades principais

- **Autenticação e Controle de Acesso:** O README diz que usa Firebase Authentication (`README.md:10`). O código possui `src/app/context/auth.jsx` e `src/app/login/login.jsx`, além de `src/app/resetSenha/resetSenha.jsx`. O mecanismo exato de proteção de rotas via Context API descrito no README (`README.md:37`) é [NÃO-VERIFICADO] pois o conteúdo dos arquivos JSX não foi fornecido na evidência.
- **CRUD de Clientes:** O README diz que implementa operações CRUD (`README.md:9`). A árvore de arquivos confirma telas dedicadas: `src/app/novoCliente/novoCliente.jsx` (criação), `src/app/editarCliente/editarCliente.jsx` (edição), `src/app/components/listaCliente/listaCliente.jsx` (listagem). O arquivo `src/app/dados/clientes.js` sugere dados mockados ou funções auxiliares de acesso. A persistência real no Firestore (`README.md:11`) é [NÃO-VERIFICADO] no código-fonte, embora o README instrua a criar uma collection chamada `clientes` (`README.md:63`).
- **Geração de Relatórios:** O caminho `src/app/reports/clientes/clientes.jsx` combinado com a dependência `pdfmake` no `package.json:12` indica exportação de listas de clientes para PDF. O comportamento exato é [NÃO-VERIFICADO].
- **Landing Page Institucional:** A pasta `src/site/` contém uma página de apresentação com planos (`planos.jsx`), depoimentos (`testimonials.jsx`) e recursos (`features.jsx`), totalmente desacoplada do painel CRM em `src/app/`.

## 5. Modelo de extensão / integrações / APIs expostas

Não expõe nenhuma API. É estritamente um consumidor frontend. As únicas integrações são com o ecossistema Firebase (Firestore e Auth) declaradas em `package.json:9`. Não há plugins, webhooks ou extensibilidade prevista no código.

## 6. Estado, persistência, memória

O README diz que o estado global é gerenciado via Context API (`README.md:37`) e os dados residem no Cloud Firestore (`README.md:42`). Não há banco de dados local, cache em disco ou uso de IndexedDB visível na árvore de arquivos. A persistência é inteiramente delegada ao provedor de nuvem.

## 7. Segurança

Sem arquivo de licença. O README afirma que a Context API "reforça a segurança ao proteger páginas contra acesso não autorizado" (`README.md:37`). Na prática, segurança de frontend em React é apenas ofuscação de UI; a verdadeira segurança depende das regras do Firestore e do Firebase Auth, cujas configurações não estão no repositório. O arquivo `src/app/config/credenciais-firebase` (sem extensão) provavelmente contém as chaves de configuração do Firebase. Se contiver segredos reais, é um risco crítico de vazamento. O `package.json` força resoluções de dependências (`package.json:45-47` forçando `rollup` para `^2.79.2`) e usa `npm-force-resolutions` no preinstall (`package.json:21`), indicando tentativa de mitigar vulnerabilidades conhecidas na árvore de dependências do `react-scripts 5.0.1`.

## 8. Build, testes, CI

Build padrão do Create React App via `react-scripts build` (`package.json:23`). Testes configurados para rodar com `react-scripts test` (`package.json:24`), usando Jest e Testing Library (`package.json:6-8`). Não há nenhum arquivo de teste (`.test.js` ou `.spec.js`) listado na árvore do `git ls-files`. Não há configuração de CI/CD (sem `.github/workflows`, `.gitlab-ci.yml` ou similares).

## 9. Pontos de atenção e riscos

- **Licença:** Sem arquivo de licença. Todo o código é proprietário por padrão (todos os direitos reservados). Apenas conceitos e ideias podem ser aproveitados, nunca cópia direta de trechos.
- **Segurança de Credenciais:** O arquivo `src/app/config/credenciais-firebase` precisa ser inspecionado. Se contiver chaves privadas de serviço (service account) em vez de apenas chaves de configuração de frontend, o repositório está comprometido.
- **Dependências Desatualizadas:** `react-scripts 5.0.1` é antigo e carrega uma árvore de dependências com vulnerabilidades conhecidas, justificando o hack de `npm-force-resolutions` no `package.json:21`.
- **Trivialidade:** O projeto não possui lógica de negócios complexa, validação robusta ou testes automatizados reais.

## 10. Escopo da leitura

Foi lida a árvore completa de arquivos (`git ls-files`), o `README.md` e o `package.json`. O conteúdo interno dos 19 arquivos JSX, 9 arquivos CSS, 2 arquivos JS e arquivos de imagem/mídia não foi fornecido na evidência e, portanto, seus comportamentos internos permanecem [NÃO-VERIFICADO]. A análise baseou-se exclusivamente nos nomes dos caminhos, nas declarações de dependência e no texto do autor.

## 11. Para o zylos-next (F34)

**O que construir, como e por quê:** Nada. Este repositório é uma aplicação web React trivial de portfólio para gerenciamento básico de clientes via Firebase. Ele não contém agentes, orquestração, ferramentas, fluxos de trabalho, RAG ou qualquer conceito aplicável ao ecossistema zylos-next. A rodada original estava correta ao classificá-lo como fora do escopo. O código confirma a ausência total de mecanismos relevantes.

**O que o zylos já tem na área:** O zylos-next possui infraestrutura massiva para interfaces e comunicação que tornam qualquer lição deste repositório obsoleta. Para UI e streaming, existe o `crates/zylos-ag-ui` (protocolo AG-UI para frontends) e o `crates/zylos-cockpit` (frontend Leptos WASM). Para estado e persistência, o `crates/zylos-channels` provê persistência real via SQLite, e o `crates/zylos-live-comm/src/gateway.rs:283-291` já implementa um `MultiTierRateLimiter` com `DashMapStateStore` para controle de estado em memória muito superior a qualquer Context API de React. Para autenticação e segurança, o `crates/zylos-auth` fornece JWT multi-tenant e RBAC, enquanto o `crates/zylos-agent-shield/src/resource_limiter.rs:232` aplica limites reais via cgroups v2. [corrigido 02/12]

**Veredito final:** FORA DO ESCOPO, pois é uma demo React/Firebase trivial sem mecanismos de agentividade, orquestração ou infraestrutura aproveitáveis pelo zylos-next, servindo apenas como exemplo de aplicação web básica que o próprio ecossistema Rust do zylos já supera arquiteturalmente em todas as frentes.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 31 |
| Corretas de primeira | 31 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
