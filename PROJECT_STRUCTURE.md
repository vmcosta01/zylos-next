# Estrutura do Projeto — Zylos-Next

Atualizado em 2027-01-01 · base master aed44e66

> Mapa do repositório, conferido com `ls` e `cargo metadata`. O workspace tem **115 pacotes**: 97 em
> `crates/` e 18 fora dela (apps, testes, `examples` e `xtask`). `cargo xtask cobertura` avisa quando um
> pacote de `crates/` ou `apps/` não aparece aqui. Ver [ARCHITECTURE.md](./ARCHITECTURE.md) e [AGENTS.md](./AGENTS.md).

## 1. Mapeamento para a estrutura do Conceito #21

O manifesto pede `src/agents`, `src/memory`, `src/workflows`, `src/tools`, `src/evaluation`,
`src/app`, `config`, `scripts`, `docs`. Num workspace Cargo essas pastas viram **crates**; a
separação memória × lógica do agente é feita por fronteira de crate.

| Pasta do Conceito #21 | Onde mora no zylos | Propósito |
|---|---|---|
| `src/agents/` | `crates/zylos-agente`, `crates/zylos-pensar`, `crates/zylos-personalities`, `crates/zylos-empresa` | Laço do agente, governança no laço, subagentes; provedores e definição de bots; personas; empresa de bots |
| `src/memory/` | `crates/zylos-rag`, `crates/zylos-memory-system`, `crates/zylos-memory-sync`, `crates/zylos-cerebro` | Busca semântica e híbrida (ONNX, `sqlite-vec`); memória do gateway; sincronização; segundo cérebro |
| `src/workflows/` | `crates/zylos-fluxos`, `apps/zylos-gateway/src/soar*`, `crates/zylos-swarm-orchestrator` | Fluxos visuais; SOAR é um fluxo com gatilho de incidente, no gateway; enxame/votação/debate |
| `src/tools/` | `crates/zylos-ferramentas`, `crates/zylos-sandbox`, `crates/zylos-browser`, `crates/zylos-rastreador`, `crates/zylos-search-mcp`, `crates/zylos-vlm-ocr`, `crates/zylos-integrations` | Registro de ferramentas e `Perfil`; executores de código; navegador; rastreador; busca; OCR; integrações SaaS |
| `src/evaluation/` | `zylos-agente::avaliacao`, `evals/`, `crates/zylos-independent-verifier`, `crates/zylos-verification` | Datasets e experimentos; avaliação de RAG (200 perguntas); verificador independente `zylos-verificar` |
| (governança) | `crates/zylos-egress`, `crates/zylos-evidence-ledger`, `crates/zylos-approval`, `crates/zylos-vault`, `crates/zylos-auth` | Egress e injeção; livro de evidências; aprovação canônica; cofre; JWT e papéis |
| `src/app/` | `apps/zylos-gateway`, `apps/zylos-cockpit`, `apps/zylos-desktop`, `apps/zylos-celular`, `apps/zylos-extensao`, `apps/zylos-cli`, `apps/zylos-daemon` | Servidor, interface web, app do computador, app do celular, extensão do navegador, CLI, serviço do sistema (`zylos-daemon`) |
| `config/` | não há pasta única: `.env.example`, `deny.toml`, `rust-toolchain.toml`, `apps/zylos-desktop/src-tauri/tauri.conf.json`, `apps/zylos-cockpit/Trunk.toml`, `docker-compose.yml`, `helm/` | Configuração; em tempo de execução a configuração fica em `~/.zylos/` e na pasta de dados do desktop |
| `scripts/` | `xtask/` (Rust: `migrar-skills`, `icones`, `wasm-peso`, `capturas`) e `scripts/` | Automações. Scripts `.sh`/`.ps1` restantes em `scripts/`; a regra "tudo em Rust" (13.10) levou as ferramentas de desenvolvimento para o `xtask` |
| `docs/` | `docs/` + documentos canônicos na raiz | Documentação |

## 2. Árvore de diretórios (nível de propósito)

```
zylos-next/
├── Cargo.toml, Cargo.lock  # workspace; a versão mínima do Rust está em `rust-version`
├── rust-toolchain.toml     # versão do Rust e alvo wasm32-unknown-unknown
├── deny.toml               # licenças e avisos de segurança, exceções com motivo
├── guardas.toml            # travas de segurança que a noite desliga uma a uma, para ver se o teste nota
├── .github/workflows/      # lista e função em TESTING.md
├── apps/
│   ├── zylos-gateway/      # servidor HTTP: rotas em src/*_api.rs, aprovação, livro de evidências, SOAR
│   ├── zylos-cockpit/      # painel em Leptos (WASM); navegador/ abre cada aba num Chrome de verdade
│   ├── zylos-desktop/      # app do computador (Tauri v2) em src-tauri/, teste do app instalado em e2e/
│   ├── zylos-celular/      # app Android em src-tauri/, mais nucleo/, plugin-acessibilidade/ e e2e/
│   ├── zylos-extensao/     # extensão para Chrome e Edge; navegador/ faz os testes de ataque
│   ├── zylos-cli/          # linha de comando
│   └── zylos-daemon/       # serviço do sistema que mantém o gateway de pé
├── crates/                 # 97 pacotes, na §3
├── arquivo/                # pacotes tirados do workspace (o README explica cada um)
├── examples/               # exemplos que compilam e rodam, e as regras do repositório em tests/
├── tests/                  # zylos-e2e, zylos-rede-ruim (sala em rede fraca), zylos-terminal-bench
├── regressao/casos/        # falhas reais que viraram teste
├── fuzz/                   # entrada aleatória nos leitores de texto de fora
├── evals/                  # medições, auditorias e juízes
├── xtask/                  # ferramentas de desenvolvimento em Rust
├── scripts/                # scripts que sobraram e simulados_permitidos.txt
├── skills/  specs/         # skills e contratos de projeto
├── docs/                   # PLANO-100.md, TRACKRECORD.md, decisões e guias
├── playbooks/  runbooks/   # procedimentos de operação
├── integracoes/  sdk/      # ação do GitHub e cliente em TypeScript para quem usa o zylos de fora
├── analises/  reports/     # relatórios
└── deploy/  helm/          # serviço no Linux e no macOS, proxy reverso e chart do gateway
```

## 3. Os pacotes de `crates/`

### Agente e modelos

| Pacote | O que faz |
|---|---|
| `zylos-agente` | laço do agente: pensar, usar ferramenta, observar, com limites e aprovação |
| `zylos-pensar` | provedores de modelo, chaves e definição dos bots |
| `zylos-grafo` | grafo de estado com ciclos, pontos de retomada e volta no tempo |
| `zylos-fluxos` | fluxos do editor visual: formato, validação, agenda e importação |
| `zylos-swarm-orchestrator` | divisão de tarefas e ordem de execução entre agentes |
| `zylos-empresa` | projetos e empresa de bots: cargos, tarefas e orçamento |
| `zylos-personalities` | personas dos agentes |
| `zylos-panel` | painel de juízes sem autojulgamento |
| `zylos-decisor` | escolha entre opções fixas, com a probabilidade de cada uma |
| `zylos-goals` | metas e marcos |
| `zylos-ganchos` | regras do dono antes e depois das ações |
| `zylos-mods` | pacotes que mudam o zylos, com permissões e assinatura |
| `zylos-tokens` | contador de tokens comum |
| `zylos-contrato` | nomes e convenções que o gateway e o painel compartilham |

**Reservados (0).** O último, `zylos-mobile`, foi arquivado: o celular ficou com a F29.
`zylos-hermes-adapter` foi apagado na F27.7 (perfil Hermes do
servidor MCP).
`zylos-independent-verifier` tem dono por ser o binário `zylos-verificar` (14.10).

**Arquivados (18)** em `arquivo/crates/`, fora do workspace: `zylos-a2m`, `zylos-ag-ui`,
`zylos-bot-system`, `zylos-brief`, `zylos-cerebelo`, `zylos-core`,
`zylos-docker`, `zylos-learn`, `zylos-mobile`, `zylos-model-config`, `zylos-proof`, `zylos-resolver`,
`zylos-router`, `zylos-soar`, `zylos-spaces`, `zylos-task-durability`, `zylos-templates`,
`zylos-triage`. Destino de cada um
em [arquivo/README.md](arquivo/README.md). O teste `examples/tests/arquitetura.rs` impede que
volte a existir crate sem dono no workspace.

### Motor de IA próprio

| Pacote | O que faz |
|---|---|
| `zylos-motor` | motor do nosso Qwen4 no PC |
| `zylos-gabarito` | contas lentas e simples para conferir o motor |
| `zylos-bancada` | velocidade e qualidade do motor |

### Memória, documentos e busca

| Pacote | O que faz |
|---|---|
| `zylos-rag` | busca por significado, com modelo local e reordenador |
| `zylos-memory-system` | memória dos bots |
| `zylos-memory-sync` | sincronização de memória entre ferramentas |
| `zylos-fatos` | fatos com tempo e origem |
| `zylos-cerebro` | segundo cérebro: páginas em Markdown, ligadas e separadas por cliente |
| `zylos-grafo-codigo` | mapa de código: quem chama quem |
| `zylos-estudos` | estudo de repositório que diz quanto leu |
| `zylos-licoes` | caderno de lições da construção |
| `zylos-pdf` | leitura de PDF em Rust puro |
| `zylos-vlm-ocr` | leitura de texto em imagem |

### Ferramentas dos bots

| Pacote | O que faz |
|---|---|
| `zylos-ferramentas` | ferramentas que os bots chamam |
| `zylos-sandbox` | execução isolada de código: Docker, Podman, WSL, sistema e WASM |
| `zylos-browser` | navegador controlado pelo agente |
| `zylos-browser-persistent` | sessões de navegador por agente |
| `zylos-browser-takeover` | tomada de controle do navegador por uma pessoa |
| `zylos-rastreador` | rastreador de sites |
| `zylos-search-mcp` | busca na internet |
| `zylos-planilha` | planilhas, fórmulas e xlsx |
| `zylos-gravacao` | gravação de tela e roteiro do procedimento |
| `zylos-skills` | catálogo e execução de skills |
| `zylos-cli-skill-gen` | skill gerada a partir da ajuda de um programa |
| `zylos-assimilator` | porte de skill de fora para Rust, conferido caso a caso |
| `zylos-terminais` | terminais vivos para agentes de terceiros |
| `zylos-processos` | encerra um comando com todos os filhos |
| `zylos-posse` | marca de dono antes de apagar e trocas que voltam atrás |
| `zylos-artefatos` | arquivos grandes com retomada |
| `zylos-telas` | telas ao vivo descritas pelo agente no chat |

### Jurídico

| Pacote | O que faz |
|---|---|
| `zylos-juridico` | citações de lei, prazos e cálculos, sem rede |
| `zylos-juridico-ferramentas` | DJEN, DataJud, TJES e autos |
| `zylos-minutas` | revisão de contratos cláusula por cláusula |
| `zylos-word` | leitura e escrita de contratos em Word |
| `zylos-pje-simulado` | PJe de mentira para testes |

### Segurança e governança

| Pacote | O que faz |
|---|---|
| `zylos-approval` | aprovação humana, com um tipo só |
| `zylos-egress` | barra dado sensível antes de sair |
| `zylos-agent-shield` | máscara de credenciais e filtro de saída |
| `zylos-risco-comando` | risco de um comando de terminal |
| `zylos-repo-armadilha` | armadilhas em repositório de fora |
| `zylos-evidence-ledger` | livro de evidências assinado |
| `zylos-independent-verifier` | programa `zylos-verificar`, que confere o livro de fora |
| `zylos-verification` | provas e barreiras de verificação |
| `zylos-audit-log` | registro de acesso |
| `zylos-auth` | identidade, papéis e tokens |
| `zylos-vault` | cofre de credenciais |
| `zylos-assinatura` | assinatura de skills e plugins |
| `zylos-provado` | decisões puras com prova formal |
| `zylos-redteam` | ataques às próprias defesas |

### Conexões

| Pacote | O que faz |
|---|---|
| `zylos-mcp-servidor` | servidor MCP |
| `zylos-acp` | protocolo de editores de código, nos dois sentidos |
| `zylos-a2a` | protocolo entre agentes |
| `zylos-adapters` | agentes feitos em outras bibliotecas |
| `zylos-integrations` | catálogo de serviços com login |
| `zylos-channels` | canais de mensagem |
| `zylos-live-comm` | eventos ao vivo |
| `zylos-ponte` | ponte para programas sem API |
| `zylos-bancos-locais` | leitura dos bancos de programas fechados |
| `zylos-extensao-nucleo` | regras da extensão do navegador |
| `zylos-extensao-leitor` | leitura da página aberta na extensão |
| `zylos-extensao-ponte` | liga a extensão ao zylos |

### Tela, celular e voz

| Pacote | O que faz |
|---|---|
| `zylos-computer-view` | tela do computador do agente |
| `zylos-tela` | tela do PC no celular |
| `zylos-celular-canal` | protocolo entre o celular e o PC |
| `zylos-celular-tunel` | túnel cifrado pela internet |
| `zylos-mobile` | controle de celular antigo |
| `zylos-sala-cripto` | criptografia da sala de reunião |
| `zylos-fala` | fala para texto no próprio computador |
| `tinyasr` | modelo de fala para texto, copiado do projeto de origem |

### Medição, evolução e operação

| Pacote | O que faz |
|---|---|
| `zylos-avaliacao` | datasets, juízes e portão de qualidade |
| `zylos-evolucao` | aprendizado dos bots, com orçamento e volta atrás |
| `zylos-regressao` | falha real que vira teste |
| `zylos-medicao` | tokens, custo e desempenho |
| `zylos-memgym` | cenários de avaliação da memória |
| `zylos-regua-cerebro` | prova do segundo cérebro, com 120 perguntas |
| `zylos-visual-qa` | comparação visual entre site e cópia |
| `zylos-analytics` | uso de agentes e skills |
| `zylos-sentinel` | vigia da saúde do sistema |
| `zylos-documentos` | índice dos documentos e da deriva |
| `zylos-prs` | cuida dos próprios PRs: fila, conflitos e CI |
| `zylos-migracoes` | migrações dos bancos SQLite |
| `zylos-relogio` | relógio falso e sementes para testes |
| `zylos-modelo-falso` | modelo de mentira para testes |

**Sem app que use (12):** `zylos-artefatos`, `zylos-extensao-leitor`, `zylos-gabarito`, `zylos-independent-verifier`, `zylos-medicao`, `zylos-memgym`, `zylos-mobile`, `zylos-modelo-falso`, `zylos-motor`, `zylos-pje-simulado`, `zylos-redteam`, `zylos-regua-cerebro`. São programas à parte, peças de
teste e de medição, ou o motor, que ainda não está ligado ao gateway (conferido com `cargo metadata`, dependências
normais, diretas e indiretas, a partir dos sete apps).

**Arquivados (17)** em `arquivo/crates/`, fora do workspace: `zylos-a2m`, `zylos-ag-ui`, `zylos-bot-system`, `zylos-brief`, `zylos-cerebelo`, `zylos-core`, `zylos-docker`, `zylos-learn`, `zylos-model-config`, `zylos-proof`, `zylos-resolver`, `zylos-router`, `zylos-soar`, `zylos-spaces`, `zylos-task-durability`, `zylos-templates`, `zylos-triage`. O destino de
cada um está em [arquivo/README.md](arquivo/README.md). O teste `examples/tests/arquitetura.rs` impede que volte a
existir crate sem dono no workspace.

## 4. Dependências

A fonte é o `Cargo.toml` de cada pacote. As direções que importam: o gateway e a CLI usam os pacotes de `crates/`; o app do
computador sobe o gateway e fala com ele por HTTP, e o painel também; `zylos-agente` usa `zylos-ferramentas`,
`zylos-pensar` e `zylos-egress`, nunca o contrário. As proibições estão em `arquitetura.toml`, conferidas por
`examples/tests/arquitetura.rs`.

## 5. Convenções de Organização
- **Crates:** `crates/zylos-<nome>/`; nomes novos em português são a regra nas fases recentes
  (`zylos-agente`, `zylos-ferramentas`, `zylos-pensar`, `zylos-fluxos`).
- **Apps:** binários em `apps/zylos-<nome>/`.
- **Tudo em Rust:** código de sistema novo só em Rust; exceções na regra 7 do TRACKRECORD.
- **Simulação:** nada de `sample_*`/placeholder fora de `#[cfg(test)]`, salvo o listado em
  `scripts/simulados_permitidos.txt` com motivo e issue; conferido por `examples/tests/regras.rs`.
- **Docs:** documentos canônicos do manifesto na raiz; andamento só no `docs/TRACKRECORD.md`.

## Referências
- [Manifesto, Conceito #21](docs/CONCEITOS-DESENVOLVIMENTO-IA.md) · [ARCHITECTURE.md](./ARCHITECTURE.md) · [AGENTS.md](./AGENTS.md)
- [DECISIONS.md](./DECISIONS.md) · [docs/TRACKRECORD.md](docs/TRACKRECORD.md) · [docs/PLANO-100.md](docs/PLANO-100.md)
