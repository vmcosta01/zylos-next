# 🧬 Conceitos de Desenvolvimento com IA — Manifesto Operacional (v4.2)

> **Este arquivo é inviolável.** Todo agente, sessão, workflow ou orquestração que envolva escrita, modificação, revisão ou auditoria de código DEVE cumprir este documento. Violação faz o artefato voltar ao passo violado e ser refeito (camada 4).
>
> **Precedência:** instrução explícita do Victor > este documento > AGENTS.md / RULES.md > skills. Em conflito, vale o item mais alto da lista.
>
> ⚠️ Este documento não é "22 conceitos". São **11 camadas obrigatórias**. Ler só a camada 1 e ignorar as demais = violação.
>
> **Regra sem verificação é sugestão.** Toda regra traz uma linha **"Como se verifica"**: comando ou CI automático quando existir; senão "revisão por outro modelo"; senão "checagem no fechamento da fase" (auditoria `isolated-audit` com Fable). Onde deveria existir ferramenta e não existe, a regra está marcada como **LACUNA**.
>
> Fontes: Vibe Coding MD Files Guide · Vibe Coding Complete Guide (33 steps) · App Planning Guide (4 Prompts) · Beginner Template Pack · vibe-coding-context-kit · criar_estrutura.py · estrutura-projeto-agente-ia.md · Requisitos do Victor · LICOES.md · CLAUDE.md · lições do projeto zylos-next (11–12/2026).
>
> CÓRTEX (sistema antigo, em JavaScript) é citado apenas como fonte histórica de ideias. Nenhuma ferramenta dele é usada ou exigida aqui.
>
> Última atualização: 2027-01-01 · Versão: 4.2.0

---

## Estrutura Completa do Manifesto (11 Camadas Obrigatórias)

| # | Camada | Conteúdo | Verificação típica |
|---|--------|----------|--------------------|
| 1 | **Conceitos Canônicos** | 22 regras (#1 PRD → #22 Avaliação), adaptadas ao workspace Rust do zylos-next | CI (`cargo xtask …`, `cargo test -p xtask`) · revisão por outro modelo |
| 2 | **Princípios Anti-Slop** | 7 filtros de qualidade; ✅ só com aceite real | `cargo xtask trackrecord` · revisão por outro modelo |
| 3 | **Loop Profissional** | LER → ENTENDER → LISTA → ESCREVER → TESTAR/MORDIDA → SIMPLIFICAR → REVISAR → CONFERIR → CORRIGIR → COMMIT → DOCS → PR → LOTE → ACEITE | `cargo xtask travas` · `guardas` · revisão por outro modelo |
| 4 | **Penalidade Proporcional** | Volta ao passo violado + registro em `docs/trackrecord.d/<PR>.md` | `docs/trackrecord.d/<PR>.md` + fechamento de fase |
| 5 | **Arquivos Obrigatórios** | Nomes reais do repositório e quando atualizar cada um | `cargo xtask trackrecord`, `deriva`, `cobertura` e `documentos` (CI) |
| 6 | **Templates de Prompts** | Prompts de revisão de PRD, fluxo, fase, spec, handoff, benchmark e lote | Revisão por outro modelo |
| 7 | **Matriz de Rastreabilidade** | Fonte → conceito → como se verifica no zylos | Revisão por outro modelo |
| 8 | **Integração com o Zylos** | `cargo xtask`, workflows, `zylos-revisao`, `zylos prs`, `/simplificar` | CI automático |
| 9 | **Skills** | Skills em `skills/` e quando carregar cada uma | Revisão por outro modelo |
| 10 | **Protocolo de Evolução** | Gatilhos, processo de atualização e versionamento | Conferência mensal + a cada regra nova do Victor |
| 11 | **Regras de Trabalho com IA neste Projeto** | Quem escreve, quem revisa, subagentes, mordida, fila em lotes, repositório público, Victor não programa | `cargo xtask olhar` · `manifesto` · `segredos.yml` · revisão por outro modelo |

**Regra de leitura:** os agentes leem as camadas na ordem 1 → 11. Parar na camada 1 é violação. A camada 11 é a operacional: no dia a dia é ela que diz como trabalhar, e as camadas 1–10 explicam e sustentam as regras dela.

---

## Camada 1: Os 22 Conceitos Canônicos

Os 22 conceitos mantêm a numeração #1..#22. Cada um traz **Regra**, **Arquivo**, **Fontes**, **Como se verifica** e **Contra-exemplo**.

### 1. PRD Antes de Código (Product Requirements Document)
**Regra:** Nenhum código sem PRD. O PRD define O QUÊ e POR QUÊ: visão e problema, usuários-alvo com nome e dor (nunca "todos"), funcionalidades e fluxo (apontando para `APP_FLOW.md`), resumo de pesquisa, Definition of Done objetivo, Out of Scope explícito, métricas de sucesso, requisitos funcionais, de UX e de desempenho. Fase nova não nasce de ideia solta: nasce de uma proposta (análise) aprovada pelo Victor e entra como itens numerados em `docs/PLANO-100.md`.
**Arquivo:** `PRD.md` (raiz) · `docs/PLANO-100.md`
**Fontes:** F1 Steps 2,7 · F2 Step 7 · F3 §1 · F4 TRD · F5
**Como se verifica:** revisão por outro modelo (skills `prd-author` e `acceptance-criteria-author` ao escrever). DoD e Out of Scope conferidos no fechamento de fase pela auditoria `isolated-audit` com Fable (`evals/audits/`).
**Contra-exemplo:** PRD sem Out of Scope = scope creep. "Usuários: todos" = produto para ninguém. Fase iniciada sem itens numerados em `docs/PLANO-100.md` = fora do plano.

### 2. Arquitetura Definida Antes da Implementação
**Regra:** A arquitetura (COMO) é documentada antes da funcionalidade: estrutura de apps e crates, fluxo de dados, armazenamento, serviços externos, distribuição, padrões de API. Diagrama obrigatório em sistema complexo. O zylos é um workspace Rust: apps `gateway`, `cli`, `cockpit` (Leptos), `daemon` e `desktop` (Tauri v2), mais dezenas de crates em `crates/`. Todo sistema em Rust; exceção mínima em Kotlin só no serviço de acessibilidade Android; outras linguagens apenas como linguagem convidada que os bots executam.
**Arquivo:** `ARCHITECTURE.md` (raiz) e `docs/ARCHITECTURE.md` · decisões em `DECISIONS.md` e `docs/ADR-*.md` · estrutura em `PROJECT_STRUCTURE.md`
**Fontes:** F2 Step 11 · F3 §4 · F6 · F7
**Como se verifica:** `cargo xtask aneis` (anéis de confiança entre crates) e `cargo xtask quarentena` (regra de 72 h para crate nova) rodam no CI. `cargo xtask deriva` (documento × código) roda à mão — **LACUNA:** colocar no CI. Decisão nova: revisão por outro modelo.
**Contra-exemplo:** Crate nova sem passar pela quarentena = violação. Arquitetura sem diagrama = agente inventa conexões. Código do produto em linguagem fora da regra = violação.

### 3. Design System como Contrato Visual
**Regra:** Tokens e estados são definidos ANTES da UI: cores, tipografia, espaçamento, sombras, raios, breakpoints. Seis estados obrigatórios por componente: loading, empty, error, success, validation, disabled. Rótulos e dicas em todo elemento interativo; acessibilidade não é funcionalidade futura. O agente segue o design system e nunca inventa estilo solto.
**Arquivo:** `DESIGN_SYSTEM.md`
**Fontes:** F1 Step 4 · F2 Step 12 · F3 §3 · F4 TESTING · F5
**Como se verifica:** `cargo xtask capturas` (capturas de tela de referência) roda no CI. `cargo xtask trava-tela`, `telas-mobile`, `wasm-peso` e `icones` rodam à mão — **LACUNA:** colocar `trava-tela` e `telas-mobile` no CI. Estados obrigatórios conferidos no fechamento de fase.
**Contra-exemplo:** Componente sem estado de erro = tela branca na falha. Cor fora da tabela de tokens = retrabalho. Mudança visual sem captura de referência = regressão invisível.

### 4. Regras do Agente (AGENTS.md / RULES.md)
**Regra:** Todo agente trabalha com regras explícitas: contexto do projeto, arquivos a ler antes de codar, convenções, regras de segurança, comandos disponíveis (`cargo xtask …`) e limites (o que não se muda sem aprovação do Victor). Regra sem ferramenta de verificação é sugestão e deve estar marcada como tal. `AGENTS.md` é arquivo sensível: mexer nele exige explicação no PR.
**Arquivo:** `AGENTS.md`, `RULES.md`
**Fontes:** F2 Step 13 · F3 §2
**Como se verifica:** `cargo xtask manifesto` (CI) confere o SHA-256 dos arquivos críticos; quem muda um deles roda `cargo xtask manifesto --base`, commita o manifesto novo e explica no bloco "o que o Victor precisa olhar", conferido por `cargo xtask olhar` (CI). A qualidade do conteúdo das regras: revisão por outro modelo.
**Contra-exemplo:** `AGENTS.md` com "seja cuidadoso e escreva código limpo" = inútil. Regra mudada sem PR e sem explicação no bloco = violação.

### 5. Spec Antes de Gerar Código
**Regra:** Nenhuma tarefa entra em código sem spec escrita antes: contexto, tarefa em uma frase, arquivos que serão tocados, restrições, critérios de aceitação testáveis, testes esperados e o que fica fora da tarefa. Proibido "construa o app". A spec da tarefa é menor que o item do plano. Critério sem número ou sem observação repetível é critério vazio.
**Arquivo:** item numerado em `docs/PLANO-100.md` + lista de tarefas da thread
**Fontes:** F1 Step 4 · F2 Steps 20,21 · F4 TRD · F5
**Como se verifica:** revisão da spec por um modelo diferente de quem escreveu, antes de codar (skill `spec-author`; template na camada 6).
**Contra-exemplo:** Spec que diz "deve ser rápido" sem número = vazia. Spec sem lista de arquivos = o modelo escolhe o escopo sozinho.

### 6. TDD com IA no Loop
**Regra:** Teste nasce antes ou junto do código, nunca depois. Teste verde do caminho feliz não é prova: precisa de borda, validação, permissão e regressão. **Mordida obrigatória:** ao consertar um bug, reverter o conserto e ver o teste ficar vermelho; depois refazer o conserto.

**TESTING.md (checklist por tipo):**

| Tipo | Checklist | Status |
|------|-----------|--------|
| Happy Path | Fluxo principal funciona | ☐ |
| Validação | Entradas inválidas tratadas | ☐ |
| Erro | Falhas recuperáveis, mensagem clara | ☐ |
| Permissões | Acesso negado funciona (isolamento por tenant) | ☐ |
| Responsividade | Desktop, cockpit web e celular | ☐ |
| Acessibilidade | Teclado / leitor de tela | ☐ |
| Regressão | Recursos antigos intactos | ☐ |
| Performance | Dentro do orçamento medido | ☐ |

**Arquivo:** `TESTING.md`
**Fontes:** F2 Steps 18,22,23 · F4 TESTING · F5
**Como se verifica:** `cargo xtask travas` (bug em duas fases: teste vermelho antes do conserto) e `cargo xtask guardas` (mutação das guardas de segurança) rodam no CI. Skill `mordida-protocol`. Fora das guardas, a mordida é registrada na linha `mordida:` do `docs/trackrecord.d/<PR>.md`.
**Contra-exemplo:** PR que corrige bug sem a linha `mordida:` = mordida não feita. Teste que só exercita o caminho feliz = falso positivo.

### 7. Contexto Baseado em Documentos Vivos
**Regra:** O contexto não é um prompt gigante: é um conjunto de documentos interligados que o agente lê antes de cada tarefa. Documento desatualizado é pior que ausência de documento, porque parece verdade. **O andamento vive em um lugar só: `docs/TRACKRECORD.md`** (mais o detalhe por PR em `docs/trackrecord.d/<PR>.md`). `TASKS.md` e `MEMORY.md` são ponteiros para o TRACKRECORD e para `docs/PLANO-100.md`, revistos ao fechar cada fase. Decisão técnica vai para `DECISIONS.md` / `docs/ADR-*.md`.

**Template mínimo de MEMORY.md:**

```markdown
## Decisions
- [DATA] Decisão X porque Y (apontar para o ADR)
## Current State
- Andamento: ver docs/TRACKRECORD.md e docs/PLANO-100.md (não duplicar)
## Known Issues
- Bugs abertos com impacto
## Lessons Learned
- O que aprendemos nesta fase
## Failed Approaches
- O que se tentou e NÃO funcionou (não repetir)
## Useful Commands
- Comandos frequentes (cargo xtask, zylos prs)
```

**Arquivo:** `docs/TRACKRECORD.md`, `docs/trackrecord.d/`, `MEMORY.md`, `TASKS.md`, `DECISIONS.md`
**Fontes:** F2 Steps 13,16,33 · F4 · F5 · F7 src/memory
**Como se verifica:** `cargo xtask trackrecord` confere o TRACKRECORD; `cargo xtask deriva`, `cobertura` e `documentos` conferem documento × código, documento por pacote e documento por item. Os quatro rodam no CI, no job "aneis", em todo PR.
**Contra-exemplo:** Andamento copiado em três lugares = três verdades diferentes. Item marcado ✅ sem aceite real = falso.

### 8. Orquestração com Handoff Estruturado
**Regra:** Tarefas complexas são decompostas em tarefas pequenas, uma conversa NOVA por tarefa (camada 11). Cada fase fechada gera handoff gravado em disco, com cinco seções: (1) Contexto Aprovado, (2) Artefatos Gerados (com caminhos), (3) Blockers Conhecidos, (4) Próximo Passo Esperado, (5) Perguntas Abertas. Cada PR gera seu registro de andamento. O receptor confirma entendimento antes de executar.
**Arquivo:** `docs/handoffs/HANDOFF_Fxx.md` (por fase) · `docs/trackrecord.d/<PR>.md` (por PR)
**Fontes:** F2 · F6 · F7
**Como se verifica:** `cargo xtask trackrecord` (CI) reprova fase fechada sem handoff ou sem auditoria (79.4; as antigas estão em `docs/deriva/trackrecord-base.txt`).
**Contra-exemplo:** Handoff só na conversa = contexto perdido para a próxima thread. Fase fechada sem `HANDOFF_Fxx.md` = a próxima recomeça do zero.

### 9. Code Review com Juiz ≠ Gerador e Gate de Merge
**Regra:** Juiz ≠ gerador quer dizer MODELO diferente. Quem escreve e quem revisa nunca são o mesmo modelo. Todo PR passa por revisão de correção, arquitetura, segurança, tratamento de erro, acessibilidade, responsividade, desempenho e duplicação.
**Arquivo:** marcador `zylos-revisao:v1` no PR, gerado por `zylos-revisao gerar` (crate `zylos-prs`)
**Fontes:** F2 Step 24 · Workflow Victor
**Como se verifica:** workflow `revisao.yml` ("Revisão com prova") procura o marcador com dois modelos diferentes. **LACUNA:** hoje é só relatório; só reprova com a variável `ZYLOS_REVISAO_OBRIGATORIA="sim"`. Até ligar, a prova da revisão fica no `docs/trackrecord.d/<PR>.md` e na revisão do lote.
**Contra-exemplo:** Merge sem revisão = bug em produção. Revisão pelo mesmo modelo que escreveu = viés confirmado.

### 10. Análise de Qualidade de Código Escrito por IA
**Regra:** "Compilou" ≠ "está correto". Código de IA passa por análise estruturada: complexidade, dependências entre crates, cobertura de testes e mordida. Parte que atende várias pessoas, bots ou pedidos ao mesmo tempo passa por **teste de carga**: o teste diz quantos pedidos simultâneos usou, a latência p95, a taxa de erro e o limite de aprovação, com número escolhido antes de rodar, e o resultado fica em `docs/BENCHMARKS.md`. Achado de revisor é conferido no código antes de corrigir. Fim de fase exige auditoria isolada que tenta REFUTAR, não confirmar.
**Arquivo:** `evals/audits/fNN-audit.md`
**Fontes:** F2 Steps 22-23 · Workflow Victor
**Como se verifica:** `cargo xtask guardas`, `cargo xtask travas` e `cargo xtask provas` (as provas formais não pioram) rodam no CI. Auditoria de fase: skill `isolated-audit` com Fable. Teste de carga: `cargo xtask orcamento`, toda noite, com 1, 10 e 50 conversas juntas e os limites em `docs/orcamentos.toml`. **LACUNA:** o AGENTS.md exige duas auditorias por fase e só F17, F21, F22 e F23 têm arquivo em `evals/audits/`.
**Contra-exemplo:** "Os testes passam" sem auditoria isolada = confiança cega. Rota que só foi testada com um pedido por vez = trava no primeiro dia cheio. Corrigir achado sem conferir no código = conserto imaginário.

### 11. Agentes de Monitoramento Contínuo
**Regra:** Monitoramento não é opcional. Uma rodada noturna automática roda os testes com modelo real e registra o resultado. Todo dia o zylos também confere se ele está funcionando, se a cópia de segurança foi feita e abre, se alguma mensagem de usuário ficou sem resposta e se as assinaturas dos serviços pagos ligados a ele (provedores de modelo e conectores) estão válidas. Tudo sai em **um relatório diário único**, que diz também o que não pôde ser conferido. Se algo não está visível, não existe. Métrica sem alerta é ruído. Sinal repetido vira item numerado em `docs/PLANO-100.md`.
**Arquivo:** `EVALUATION.md`, `docs/BENCHMARKS.md`; achados em `docs/trackrecord.d/<PR>.md`
**Fontes:** F2 · Workflow Victor · Requisito Victor
**Como se verifica:** `noturno.yml` roda todo dia na máquina de testes. A cópia de segurança agendada já confere o próprio arquivo (`apps/zylos-gateway/src/backup.rs`). O relatório diário único (`apps/zylos-gateway/src/relatorio_diario.rs`) junta funcionamento, o que o agente que cuida do zylos fez, cópia, mensagens sem resposta, chaves e conectores; sai de manhã e fica no painel do Sentinel. Ele confere se a chave vale, não a data de vencimento da assinatura, que os provedores não informam.
**Contra-exemplo:** Monitorar só quando quebra = reação tardia. Relatório que ninguém lê = sinal perdido.

### 12. Segurança como Camada Zero (Não Afterthought)
**Regra:** Segurança é definida ANTES do código: regras de acesso, validação de entrada no servidor, nada de segredo no código-fonte, `.env.example` como lista das variáveis. `SECURITY.md` é documento de planejamento, não de auditoria pós-fato. O repositório é público: nenhuma chave, nome de usuário, caminho do PC, dado pessoal ou de cliente.
**Arquivo:** `SECURITY.md`, `.env.example`
**Fontes:** F2 Steps 15,18 · F3 §2 Security · Requisito Victor
**Como se verifica:** `segredos.yml` (gitleaks), `cargo xtask manifesto` e `cargo xtask guardas` rodam no CI. Regra de acesso nova: revisão por outro modelo. Fechamento de fase: `isolated-audit` com Fable.
**Contra-exemplo:** Token no código "porque compilou". Segredo no histórico = vazamento mesmo depois de apagado.

### 13. Sistema Multiusuário com Regras de Acesso
**Regra:** Isolamento por tenant (identidade) é aplicado no servidor, no gateway. Nunca só no cliente: UI que esconde botão não é autorização. Toda decisão "quem pode fazer o quê" é documentada e tem teste do caso de acesso negado.
**Arquivo:** `SECURITY.md`
**Fonte:** Requisito Victor
**Como se verifica:** os testes de isolamento por tenant do gateway rodam na suíte de testes do `ci.yml`. Regra de acesso nova: revisão por outro modelo (skill `access-control-author` ao escrever).
**Contra-exemplo:** Tenant A lê dados do tenant B porque o filtro foi feito na tela.

### 14. Cockpit como Sistema Operacional Vivo
**Regra:** O cockpit (Leptos, também dentro do app de desktop) não é página decorativa: é o painel vivo do sistema. Métricas, execuções, saúde do daemon e alertas aparecem ali. Se não está visível, não existe. Dado velho na tela é pior que tela vazia.
**Arquivo:** `docs/ARCHITECTURE.md`, `APP_FLOW.md`
**Fonte:** Requisito Victor
**Como se verifica:** `desktop-e2e.yml` e `cargo xtask capturas` no CI. **LACUNA:** nenhuma checagem de que os dados exibidos estão frescos.
**Contra-exemplo:** Cockpit com número da semana passada = sensação de controle sem controle.

### 15. Git como Rede de Segurança
**Regra:** Nada entra no master diretamente: só PR. Branch por trabalho, commits pequenos, mensagem que diz o que mudou. Fila de merge em lotes (camada 11). O corpo do PR traz o bloco "o que o Victor precisa olhar".
**Arquivo:** `docs/trackrecord.d/<PR>.md`
**Fontes:** F1 Step 8 · F2 Steps 8,26 · F5
**Como se verifica:** `ci.yml` em todo PR; `segredos.yml`; `cargo xtask olhar` e `cargo xtask manifesto` no CI.
**Contra-exemplo:** PR de 40 arquivos "pra não perder o trabalho" = rollback impossível.

### 16. Entrega em Estágios (Nunca Direto em Produção)
**Regra:** O produto é um app de desktop. Caminho obrigatório: LOCAL → CI do PR → fila de merge em lotes → master → release (`release.yml`, atualizador Tauri) → aceitação real no PC. O cockpit web sai por `deploy-preview.yml` e `deploy-prod.yml`; o app Android passa por `mobile-android.yml`. Nenhum estágio é pulado; "entrou no master" não é release.
**Arquivo:** `docs/PLANO-100.md`, `docs/TRACKRECORD.md`
**Fontes:** F2 Steps 28-31
**Como se verifica:** `release.yml` e `desktop-e2e.yml`; status no TRACKRECORD conferido por `cargo xtask trackrecord`. Aceite real no PC = ✅; código pronto sem aceite = 🟡.
**Contra-exemplo:** Item marcado ✅ "porque o teste passa", sem aceite real.

### 17. Documentação Viva e Atualizada
**Regra:** `docs/TRACKRECORD.md` é a fonte única de andamento. `TASKS.md`, `MEMORY.md` e `docs/PLANO.md` (plano antigo, F0–F12) apontam para ele e para `docs/PLANO-100.md`, e são revistos ao fechar cada fase. Toda fase fecha com handoff; todo PR fecha com `docs/trackrecord.d/<PR>.md`. Documento que descreve um sistema que não existe mais é pior que nenhum.
**Arquivo:** `docs/TRACKRECORD.md`, `docs/trackrecord.d/<PR>.md`, `docs/handoffs/HANDOFF_Fxx.md`, `TASKS.md`, `MEMORY.md`
**Fontes:** F2 Step 33 · F3 · F4 · F5
**Como se verifica:** `cargo xtask trackrecord` (CI). `cargo xtask deriva`, `cargo xtask cobertura` e `cargo xtask documentos` (CI, job "aneis", em todo PR). Fechamento de fase: `isolated-audit` com Fable.
**Contra-exemplo:** `MEMORY.md` parado enquanto o código anda = contexto falso para o próximo agente.

### 18. User Journey como Documento Obrigatório (APP_FLOW.md)
**Regra:** Todo fluxo é mapeado antes de codar a tela: entrada → telas → ações → respostas → estados (loading/empty/error/success/validation/disabled) → saída e recuperação. Vale para o cockpit, o desktop, o celular e a CLI. O fluxo é testável no papel antes de existir código.
**Arquivo:** `APP_FLOW.md`
**Fontes:** F1 Steps 2-4 · F2 §DESIGN.md · F4 §02 · F5
**Como se verifica:** `cargo xtask capturas` (CI). `cargo xtask telas-mobile` e `cargo xtask casos` à mão (**LACUNA**). Cobertura de estados por tela: revisão por outro modelo.
**Contra-exemplo:** Cinco telas listadas e só três com estado de erro = violação.

### 19. Plano de Implementação por Fases (docs/PLANO-100.md)
**Regra:** Toda fase nova nasce de uma proposta aprovada pelo Victor e entra em `docs/PLANO-100.md` com itens numerados (ex.: 57.12) e linhas no TRACKRECORD. Cada item tem entregável verificável e fora de escopo. Fatias verticais são preferidas a camadas horizontais. "Fazer tudo de uma vez" é violação. Uma fase só é declarada concluída com itens conferidos, handoff escrito e auditoria.
**Arquivo:** `docs/PLANO-100.md` · `docs/TRACKRECORD.md` · `docs/handoffs/HANDOFF_Fxx.md`
**Fontes:** F1 Step 4 · F2 Steps 11-12 · F4 §03 · F5
**Como se verifica:** `cargo xtask trackrecord` (CI). Fechamento de fase: `isolated-audit` com Fable em `evals/audits/fNN-audit.md`.
**Contra-exemplo:** Item no plano sem linha no TRACKRECORD = invisível. Fase declarada pronta sem handoff = violação.

### 20. Definition of Done e Out of Scope Explícitos
**Regra:** Toda spec, item de fase e PR tem: (1) DoD — critérios objetivos, com o caminho do código ou o teste que os prova; (2) Out of Scope — o que NÃO entra. Sem DoD o item nunca fecha; sem Out of Scope o escopo cresce sozinho. Os dois são revisados por quem não escreveu.
**Arquivo:** `docs/PLANO-100.md` e corpo do PR
**Fontes:** F1 Step 2 · F2 Step 7 §Out of Scope · F4 TRD §8 · F5
**Como se verifica:** a linha 🟡 do TRACKRECORD exige caminho do código e "aceite:" (`cargo xtask trackrecord`, CI). Conteúdo: revisão por outro modelo (skill `acceptance-criteria-author`).
**Contra-exemplo:** DoD "funciona bem" sem critério testável = declaração vazia.

### 21. Estrutura Padronizada do Workspace Rust
**Regra:** O zylos é um workspace Rust único. A estrutura padrão é a registrada em `PROJECT_STRUCTURE.md` (apps em `apps/`, bibliotecas em `crates/`), não a árvore `src/agents/` genérica de projetos de agente. Todo sistema novo é em Rust; exceção mínima: Kotlin, só no serviço de acessibilidade Android; outras linguagens só como linguagem convidada executada pelos bots. Crate nova passa pela regra de 72 h e respeita os anéis de confiança.
**Arquivo:** `PROJECT_STRUCTURE.md`
**Fontes:** F6 (criar_estrutura.py) · F7 (estrutura-projeto-agente-ia.md)
**Como se verifica:** `cargo xtask aneis` e `cargo xtask quarentena` (CI). Linguagem ou pasta fora da regra: revisão por outro modelo.
**Contra-exemplo:** Lógica do produto escrita em outra linguagem "porque foi mais rápido" = violação.

### 22. Avaliação, Benchmarking e Legenda de Andamento
**Regra:** Todo agente e componente tem métricas definidas e medidas (taxa de sucesso, latência, custo por tarefa, falhas por categoria) em `EVALUATION.md` e `docs/BENCHMARKS.md`. A legenda de andamento é fechada: ✅ só com aceite real (modelo real ou PC); 🟡 = código pronto sem aceite, e a linha exige caminho do código e "aceite:"; ⬜ = não começou; ❌ = auditoria reprovou. "Funciona no meu teste" ≠ "é bom o suficiente".
**Arquivo:** `EVALUATION.md`, `docs/BENCHMARKS.md`, `docs/TRACKRECORD.md`
**Fontes:** F2 Steps 22-23 · F7 §src/evaluation
**Como se verifica:** `cargo xtask trackrecord` (CI); workflows `bench-*.yml`; `cargo xtask orcamento` (orçamento de desempenho, à mão).
**Contra-exemplo:** ✅ em item que nunca rodou com modelo real ou no PC = violação da legenda.

---

## Camada 2: Princípios Anti-Slop

1. **Nunca aceite "parece funcionar" como prova.** Prova é artefato verificável: teste verde, captura de tela, log, métrica.
2. **Nunca comece a codar sem spec aprovada.** Retrabalho por falta de spec custa de 3 a 10 vezes mais.
3. **Nunca pule o estado de erro.** Se o que acontece quando falha não foi definido, nada foi definido.
4. **Nunca documente depois.** Documento escrito no fim descreve um sistema que já mudou. Documente antes, como contrato.
5. **Nunca confie em memória de conversa.** O que não está em disco não existe na sessão seguinte: `docs/TRACKRECORD.md`, `docs/trackrecord.d/<PR>.md` e `docs/handoffs/HANDOFF_Fxx.md` são a memória do projeto.
6. **Nunca marque ✅ sem aceite real.** ✅ = só com aceite real (modelo real ou PC); 🟡 = código pronto sem aceite; ⬜ = não começou; ❌ = auditoria reprovou.
7. **Nunca omita o Out of Scope.** O que não será feito é tão importante quanto o que será.

**Como se verifica:** `cargo xtask trackrecord` (princípio 6); os demais, revisão por outro modelo (skill `anti-slop-filter`).

---

## Camada 3: O Loop Profissional (Obrigatório para Toda Tarefa)

```
LER → ENTENDER → LISTA DE TAREFAS PEQUENAS
para cada tarefa:
    ESCREVER (modelo A, conversa nova)
    → TESTAR + MORDIDA
    → SIMPLIFICAR (/simplificar, conversa nova)
    → REVISAR (modelo B, conversa nova)
    → CONFERIR OS ACHADOS NO CÓDIGO
    → CORRIGIR
depois:
    COMMIT → ATUALIZAR trackrecord.d / TRACKRECORD / HANDOFF
    → PR (bloco "o que o Victor precisa olhar")
    → FILA DE MERGE EM LOTE (revisão multimodelo do diff combinado)
    → ACEITE REAL NO PC
```

1. Uma conversa nova por tarefa. Quem escreve e quem revisa são sempre modelos diferentes.
2. Simplificar vem antes de revisar. Nenhum achado de revisor vira correção sem conferência no código.
3. Pular etapa é violação tratada na camada 4. Sem aceite real no PC, o item fica 🟡, nunca ✅.

**Como se verifica:** `cargo xtask travas` e `cargo xtask guardas` (CI) para a mordida; `cargo xtask olhar` (CI) para o bloco do PR; o resto, revisão por outro modelo e fechamento de fase (skill `professional-loop`).

---

## Camada 4: Penalidade Proporcional

Não existe "descartar tudo". A penalidade é proporcional ao passo violado.

1. **Regra geral.** Violou um passo do loop? O artefato volta ao passo violado e é refeito a partir dali. O que estava correto antes desse passo continua válido.
2. **Registro obrigatório.** Toda violação entra em `docs/trackrecord.d/<PR>.md`: qual regra, qual passo, o que foi refeito, quem revisou.
3. **Violação de fase.** Se a fase inteira violou uma regra, ela volta ao gate e precisa de auditoria `isolated-audit` com Fable antes de seguir.
4. **Reincidência.** A mesma violação duas vezes no mesmo PR tira o PR da fila de merge até ser corrigida.
5. **Funcionar não perdoa.** Resultado bom não apaga violação; ela é corrigida no mesmo lote.

**Como se verifica:** revisão por outro modelo lê o `docs/trackrecord.d/<PR>.md`; no fechamento de fase, a auditoria confere se as violações registradas foram tratadas.

---

## Camada 5: Arquivos Obrigatórios por Projeto

Nomes reais do repositório. Documento não atualizado ao fechar fase = violação (camada 4).

| Arquivo | Propósito | Quando atualizar | Conceito |
|---------|-----------|------------------|----------|
| `PRD.md` | O que e por quê; DoD e Out of Scope | Antes de código; a cada mudança de escopo | #1, #20 |
| `ARCHITECTURE.md`, `docs/ARCHITECTURE.md` | Como funciona: apps, crates, dados | A cada decisão de arquitetura | #2 |
| `DECISIONS.md`, `docs/ADR-*.md` | Registro de decisões técnicas | No mesmo PR da decisão | #2, #7 |
| `DESIGN_SYSTEM.md` | Tokens e 6 estados de UI | Antes da UI; a cada token novo | #3 |
| `AGENTS.md`, `RULES.md` | Como a IA trabalha aqui | A cada regra nova | #4 |
| `APP_FLOW.md` | Telas, ações, estados, recuperação | Antes da UI; ao mudar fluxo | #18 |
| `PROJECT_STRUCTURE.md` | Estrutura real do workspace Rust | Ao criar ou remover app/crate | #21 |
| `SECURITY.md`, `.env.example` | Segurança como camada zero; variáveis | Antes do código; a cada variável nova | #12, #13 |
| `TESTING.md` | Checklist dos 8 tipos de teste | Antes de implementar | #6 |
| `docs/PLANO-100.md` | Plano em vigor; itens numerados (ex.: 57.12) | Fase nova aprovada pelo Victor | #19 |
| `docs/TRACKRECORD.md` | Fonte única de andamento (✅/🟡/⬜/❌) | A cada PR e no fechamento de fase | #17, #22 |
| `docs/trackrecord.d/<PR>.md` | Andamento do PR; linha `mordida:` em conserto de bug | Em todo PR | #8, #17 |
| `docs/handoffs/HANDOFF_Fxx.md` | Contexto, artefatos, blockers, próximo passo, perguntas | Ao fechar cada fase | #8 |
| `evals/audits/fNN-audit.md` | Auditoria isolada que tenta refutar | Fechamento de fase | #10, #19 |
| `EVALUATION.md`, `docs/BENCHMARKS.md` | Métricas e benchmarks | Antes de promover; após rodadas | #22 |
| `TASKS.md`, `MEMORY.md` | Ponteiros para o TRACKRECORD e o PLANO-100, mais lições | Ao fechar cada fase | #7, #17 |

**Como se verifica:** `cargo xtask trackrecord` (CI) confere o andamento; `cargo xtask deriva` e `cargo xtask cobertura` conferem documento × código e documento por pacote, e `cargo xtask documentos` confere documento por item (CI).

---

## Camada 6: Templates de Prompts para Revisão

1. **Revisão de PRD:** "Leia `PRD.md`. O problema é real e específico? O usuário-alvo tem dor nomeada? O Out of Scope está explícito? As métricas são mensuráveis? O que falta para codar?"
2. **APP_FLOW → checklist de telas:** "Leia `APP_FLOW.md` e gere a tabela Tela | Estados obrigatórios | Critérios de aceitação | Dependências. Marque estados indefinidos como GAP."
3. **Planejar fase:** "Com base em `docs/PLANO-100.md`, detalhe a fase N: tarefas pequenas e numeradas, dependências, entregável verificável, riscos, fora de escopo. Nada além do escopo da fase."
4. **Revisão de spec:** "Todos os arquivos estão listados? Restrições explícitas? Aceite testável? Fora de escopo definido? Há ambiguidade que exige pergunta antes de codar?"
5. **Handoff de fase:** "Gere `docs/handoffs/HANDOFF_Fxx.md` com: contexto aprovado, artefatos com caminhos, blockers conhecidos, próximo passo esperado, perguntas abertas."
6. **Benchmark de agente:** "Rode o conjunto de avaliação de `EVALUATION.md` e registre em `docs/BENCHMARKS.md`: taxa de sucesso, latência p95, custo por tarefa, falhas por categoria, comparação com a linha de base. Regressão > 5% bloqueia a promoção."
7. **Revisão de lote da fila de merge:** "Este é o diff combinado do lote. Revise como modelo diferente de quem escreveu, em conversa nova: correção, arquitetura, segurança, tratamento de erro, acessibilidade, desempenho, duplicação, segredos, nomes e caminhos pessoais. Liste achados numerados com arquivo e linha; nada de elogio." Todo achado é conferido no código antes de corrigir.

**Como se verifica:** os templates são aplicados por um modelo diferente de quem escreveu (skill `review-prompts`).

---

## Camada 7: Matriz de Rastreabilidade — Fonte → Conceito → Verificação

Colunas F1–F7 como na v3.1. A última coluna deixou de ser "Diferencial CÓRTEX" e passou a ser "Como se verifica no zylos". **CI** = roda sozinho no CI; **à mão** = existe mas só roda se alguém executar; **LACUNA** = deveria existir e não existe.

| Conceito | F1 | F2 | F3 | F4 | F5 | F6 | F7 | Como se verifica no zylos |
|----------|----|----|----|----|----|----|----|---------------------------|
| #1 PRD | ✓ | ✓ | ✓ | ✓ | ✓ | | | Revisão por outro modelo; fechamento de fase |
| #2 Arquitetura | | ✓ | ✓ | | | ✓ | ✓ | CI: `aneis`, `quarentena`. À mão: `deriva` |
| #3 Design System | ✓ | ✓ | ✓ | ✓ | ✓ | | | CI: `capturas`. À mão: `trava-tela`, `telas-mobile`, `wasm-peso`, `icones` |
| #4 Regras do Agente | | ✓ | ✓ | | | | | CI: `manifesto`, `olhar` |
| #5 Spec Antes de Código | ✓ | ✓ | | ✓ | ✓ | | | Revisão por outro modelo |
| #6 TDD + Mordida | | ✓ | | ✓ | ✓ | | | CI: `travas`, `guardas`; linha `mordida:` |
| #7 Documentos Vivos | | ✓ | | ✓ | ✓ | | | CI: `trackrecord`, `deriva`, `cobertura`, `documentos` |
| #8 Orquestração + Handoff | | ✓ | | | | ✓ | ✓ | `cargo xtask trackrecord` (CI) |
| #9 Review juiz ≠ gerador | | ✓ | | | | | | `revisao.yml` (LACUNA: só relatório) |
| #10 Qualidade de código IA | | ✓ | | | | | ✓ | CI: `guardas`, `travas`, `provas`; `isolated-audit`, teste de carga no `orcamento` da noite |
| #11 Monitoramento | | ✓ | | | | | ✓ | `noturno.yml` e o relatório diário único |
| #12 Segurança | | ✓ | ✓ | | | | | CI: `segredos.yml`, `manifesto`, `guardas` |
| #13 Multiusuário | | | | | | | | CI: testes de isolamento por tenant do gateway (suíte de testes do `ci.yml`) |
| #14 Cockpit vivo | | | | | | | | `desktop-e2e.yml`, `capturas`. LACUNA: frescor dos dados |
| #15 Git | ✓ | ✓ | | | ✓ | | | CI em todo PR; `olhar` |
| #16 Entrega em estágios | | ✓ | | | | | ✓ | `release.yml`, `deploy-*.yml`, aceite no PC |
| #17 Documentação viva | | ✓ | ✓ | ✓ | ✓ | | | CI: `trackrecord`, `deriva`, `cobertura`, `documentos` |
| #18 User Journey | ✓ | ✓ | | ✓ | ✓ | | | CI: `capturas`. À mão: `telas-mobile`, `casos` |
| #19 Plano por fases | ✓ | ✓ | | ✓ | ✓ | | ✓ | CI: `trackrecord`; auditoria de fase |
| #20 DoD + Out of Scope | ✓ | ✓ | | ✓ | ✓ | | | CI: `trackrecord` (🟡 exige "aceite:"); revisão |
| #21 Estrutura do workspace | | | | | | ✓ | ✓ | CI: `aneis`, `quarentena` |
| #22 Avaliação | | ✓ | | | | | ✓ | CI: `trackrecord`; `bench-*.yml`. À mão: `orcamento` |

As linhas com LACUNA estão na seção "Conformidade em 2026-12-18".

---

## Camada 8: Integração com o Zylos

Só existem aqui as ferramentas abaixo. As ferramentas do sistema antigo em JavaScript não fazem parte do fluxo.

**Rodam sozinhas no CI (`ci.yml` / `noturno.yml`):**
- `cargo xtask aneis` → #2, #21: anéis de confiança entre crates.
- `cargo xtask capturas` → #3, #18: capturas de tela de referência.
- `cargo xtask guardas` → #6, #12: mutação das guardas de segurança.
- `cargo xtask manifesto` → #4, #12: SHA-256 de arquivos críticos e ações do GitHub.
- `cargo xtask olhar` → #4, #15: confere o bloco "o que o Victor precisa olhar" no PR.
- `cargo xtask provas` → #10: as provas formais não pioram.
- `cargo xtask quarentena` → #2, #21: regra de 72 h para crate nova.
- `cargo xtask travas` → #6: bug em duas fases (teste vermelho antes do conserto).
- `cargo xtask trackrecord` (via `cargo test -p xtask`) → #7, #19, #22: conferência do TRACKRECORD.
- `cargo xtask deriva` → #7, #17 (documento × código).
- `cargo xtask cobertura` → #7, #17 (todo pacote tem documento operacional).
- `cargo xtask documentos` → #7, #17 (todo item com código aponta o documento que o explica).

**Existem e rodam só à mão (LACUNA: colocar no CI):**
- `cargo xtask casos` → #18 (casos ao vivo tocados).
- `cargo xtask origem` → tabelas de porte do assimilador.
- `cargo xtask orcamento` → #22 (orçamento de desempenho).
- `cargo xtask trava-tela`, `telas-mobile`, `wasm-peso` → #3, #18.
- `cargo xtask icones`, `plugins` → inventários de apoio, sem conceito próprio.

**Workflows:** `ci.yml` (todo PR) · `revisao.yml` ("Revisão com prova", #9) · `segredos.yml` (gitleaks, #12) · `noturno.yml` (rodada noturna, #11) · `delegar.yml` (manda trabalho à GhostCLI pela máquina de testes, camada 11) · `release.yml`, `deploy-preview.yml`, `deploy-prod.yml`, `desktop-e2e.yml`, `mobile-android.yml` (#16) · `bench-*.yml` (#22).

**Comandos:** `zylos-revisao gerar` (crate `zylos-prs`, #9) gera o marcador de revisão · `zylos prs` acompanha os PRs e a fila · `/simplificar` faz a passada de simplificação (camada 3).

**Regra de integração:** ferramenta que só roda à mão não é gate. Enquanto não entrar no CI, ela é rodada e registrada no fechamento de fase.

---

## Camada 9: Skills

**Regra:** carregar a skill ANTES de criar o documento correspondente.
**Como se verifica:** revisão por outro modelo; no fechamento de fase, a auditoria confere se o documento segue a skill.

**Operacionais:**
- `runbook-builder` → runbooks (#5, #6, #7)
- `playbook-author` → playbooks com RACI e gates de decisão (#1, #2, #7)
- `sop-author` → SOPs (#5, #7, #19)
- `pop-author` e `pot-author` → procedimentos operacionais por componente, com rollback (#5, #12)
- `soar-orchestration` → resposta a incidentes automatizada (#12, #22)
- `aiops-observability` → métricas, alertas e anomalias (#11, #22)

**Documentos canônicos:**
- `prd-author` → #1 · `architecture-author` → #2 · `design-system-author` → #3 · `agents-rules-author` → #4 · `spec-author` → #5 · `testing-checklist-author` → #6 · `project-memory-author` → #7 · `handoff-author` → #8 · `continuous-monitoring` → #11 · `access-control-author` → #13 · `dashboard-author` → #14 · `staged-deploy-author` → #16 · `app-flow-author` → #18 · `implementation-plan-author` → #19 · `acceptance-criteria-author` → #20 · `project-structure-author` → #21

**Camadas estruturais:**
- `anti-slop-filter` → camada 2 · `professional-loop` → camada 3 · `review-prompts` → camada 6

**Orquestração e verificação:**
- `isolated-audit` → auditoria isolada que tenta REFUTAR; juiz ≠ gerador (#9, #10)
- `mordida-protocol` → mordida dos testes (#6)
- `conferir-pronto` → conferência com o zylos aberto, antes de dizer "pronto" (#9, camada 3)
- `subagent-driven-dev` e `coordenar-subagentes` → lista de tarefas pequenas, conversa nova por tarefa, revisão após cada uma (#8, camada 11)

---

## Camada 10: Protocolo de Evolução

Este documento muda quando o projeto muda.

**Gatilhos:**
1. **Regra nova do Victor** → atualizar este documento no mesmo dia.
2. **Conferência mensal** → reler tudo, comparar com o que o projeto faz e corrigir o que divergiu.
3. **Lição de thread** → achado de revisão ou auditoria que vire regra permanente entra aqui.
4. **Fonte nova analisada** → código de concorrente que mude uma prática.
5. **Ferramenta nova** → novo `cargo xtask`, workflow ou skill muda a coluna "Como se verifica".

**Processo:**
1. Abrir PR; mudança neste documento não entra por conversa.
2. Escrita por um modelo, revisão por outro (juiz ≠ gerador).
3. Atualizar a matriz (camada 7) e o Histórico de versões.
4. Registrar a decisão em `DECISIONS.md` e apontar em `MEMORY.md`.
5. Rodar `cargo xtask deriva` para ver se o texto ainda bate com o código.

**Versionamento semântico (MAJOR.MINOR.PATCH):**
- **MAJOR** → conceito removido ou redefinido, ou camada obrigatória nova (ex.: 3.1.0 → 4.0.0).
- **MINOR** → regra nova ou adaptação de conceito.
- **PATCH** → correção de texto, caminho, nome de comando ou skill.

**Como se verifica:** o Histórico de versões tem uma linha por versão; a conferência mensal fica registrada no `docs/trackrecord.d/<PR>.md` do PR que a fez.

---

## Camada 11: Regras de Trabalho com IA neste Projeto

Lições de 11/2026 a 12/2026 que viraram regra. Cada uma tem "Por quê" e "Como se verifica".

### 11.1 A Anthropic (Claude) só coordena
Rascunho de código, revisão, leitura em massa, testes e análises vão para modelos da GhostCLI. Mapa: escrita = GPTAstra; revisão = Opus 5.5; auditoria = Fable 5.2; tarefas simples ou em massa (classificar, resumir, conferir) = GLM-5.3-Flash. Quando um deles não estiver na lista viva da GhostCLI (`GET /v1/models`), vale o da mesma família ou o mais barato que estiver nela, nunca o mesmo para escrever e revisar. Em 24/12/2026 a lista tinha só `claude-gpt-6.3-astra`, `claude-opus-5-6`, `claude-fable-5.2` e `claude-sonnet-5-5`; o GLM-5.3-Flash não estava, e as tarefas em massa foram para o Sonnet. Quem escreve e quem revisa são SEMPRE modelos diferentes.
**Por quê:** corta o gasto que mais pesa e o modelo que escreve não enxerga o próprio erro.
**Como se verifica:** o `docs/trackrecord.d/<PR>.md` registra quem escreveu e quem revisou; `revisao.yml` procura dois modelos diferentes no marcador (LACUNA: ainda só relatório).

### 11.2 Reserva quando os modelos fortes falham
Se o modelo do papel falha, usar outro da lista viva da GhostCLI, mantendo quem escreve diferente de quem revisa. Os modelos da NVIDIA não são usados (decisão do Victor em 23/12/2026: erravam demais). GLM-5.3, MiMo e DeepSeek eram a reserva e saíram da lista em dezembro; só voltam a valer se voltarem à lista. Se a GhostCLI inteira cair, não se escreve código com tokens da Anthropic: espera-se.
**Por quê:** queda de fornecedor não pode virar código sem revisão nem gasto indevido.
**Como se verifica:** registro dos modelos usados no `docs/trackrecord.d/<PR>.md`; revisão por outro modelo.

### 11.3 Desenvolvimento por subagentes
Primeiro uma lista escrita de tarefas pequenas. Uma conversa NOVA por tarefa. Depois de cada tarefa, revisão de spec e de qualidade por outro modelo. Só então a próxima.
**Por quê:** conversa longa perde contexto e acumula erro; tarefa pequena é revisável.
**Como se verifica:** a lista fica na thread e no `docs/trackrecord.d/<PR>.md`; revisão por outro modelo. LACUNA: nada prova "uma conversa por tarefa".

### 11.4 Blocos de edição, nunca o arquivo inteiro
Pedir ao modelo blocos de edição (antes/depois ou BUSCAR/TROCAR), nunca o arquivo inteiro. Pedir cada linha prefixada com "¦ ", porque as respostas às vezes perdem linhas que só fecham blocos e a indentação.
**Por quê:** arquivo reescrito inteiro apaga código que ninguém releu e gasta mais.
**Como se verifica:** o código compila e os testes passam no CI; o diff é revisado por outro modelo.

### 11.5 Erros 502/524, contexto e ids de modelo
502/524 = resposta longa demais ou conversa longa: usar streaming, conversa nova e pedidos menores; manter cada pedido bem abaixo de 256k tokens de contexto. Ids de modelo mudam: consultar a lista de modelos e a página de status antes de concluir que o serviço caiu.
**Por quê:** muitas "quedas" eram pedido grande demais ou id errado.
**Como se verifica:** revisão por outro modelo; tentativa e erro registrados no `docs/trackrecord.d/<PR>.md`.

### 11.6 Passada de simplificação
Depois que os testes passam e antes da revisão, rodar `/simplificar` (GPTAstra, conversa nova).
**Por quê:** revisar código inchado custa mais e esconde achado real.
**Como se verifica:** menção no `docs/trackrecord.d/<PR>.md`. LACUNA: nada automático prova que rodou.

### 11.7 Achado de revisor é conferido no código
Todo achado de revisor é conferido no código antes de corrigir. O status no TRACKRECORD só muda quando o código prova o item.
**Por quê:** revisores apontam problemas que não existem, e corrigir o imaginário quebra o que estava certo.
**Como se verifica:** `cargo xtask trackrecord` (CI) exige caminho do código nas linhas 🟡/✅; o resto, revisão por outro modelo.

### 11.8 Mordida: reverter o conserto
Ao consertar um bug, reverter o conserto e ver o teste ficar vermelho (skill `mordida-protocol`).
**Por quê:** teste que não fica vermelho quando o bug volta não é teste.
**Como se verifica:** `cargo xtask travas` e `cargo xtask guardas` (CI); fora disso, linha `mordida:` no `docs/trackrecord.d/<PR>.md`.

### 11.9 Fila de merge em lotes
Cada thread envia uma vez por lote, não a cada passo. Ninguém mescla o master no próprio PR. Marcar "pronto para revisão" para entrar na fila. Cada lote recebe revisão de vários modelos (conversas novas) sobre o diff combinado; achados reais são corrigidos num único envio.
**Por quê:** a máquina de CI é limitada; envios a cada passo enfileiram builds inúteis.
**Como se verifica:** a fila é conduzida pela thread de merge com `zylos prs`; revisão do lote registrada no PR do lote.

### 11.10 Repositório público
Nada de chaves, nomes de usuário, caminhos do PC, dados pessoais ou de clientes, nem conteúdo de conversas. Execuções reais só entram anonimizadas.
**Por quê:** o repositório é público e vazamento não se desfaz.
**Como se verifica:** `segredos.yml` (gitleaks, CI). LACUNA: nada varre dados pessoais além de segredos; revisão do lote cobre.

### 11.11 Corpo do PR e arquivos sensíveis
O corpo do PR traz o bloco "o que o Victor precisa olhar". Mexer em `Cargo.lock`, `deny.toml`, `quarentena.toml`, `aneis.toml`, `AGENTS.md`, `CODEOWNERS` ou workflows exige rodar `cargo xtask manifesto --base`, commitar o manifesto e explicar no bloco.
**Por quê:** o Victor aprova olhando um resumo, não o diff.
**Como se verifica:** `cargo xtask olhar` e `cargo xtask manifesto` (CI).

### 11.12 Victor não programa
Todo pedido de aprovação explica em linguagem simples o que está sendo aprovado, o que muda para ele, as opções, as consequências e a recomendação. Testes que dependem dele (celular, Telegram, Google etc.) ficam para o fim do projeto.
**Por quê:** ele decide pelo efeito no uso, não pela implementação.
**Como se verifica:** revisão por outro modelo. LACUNA: nada automático.

### 11.13 Análise de concorrente lê o código, não o README
Repositório ou concorrente é analisado pelo código (agente espectro + GhostCLI), e o resultado diz exatamente o que construir, como e por quê.
**Por quê:** o README descreve intenção; o código descreve comportamento.
**Como se verifica:** a proposta só vira itens em `docs/PLANO-100.md` depois de aprovada pelo Victor; revisão por outro modelo.

### 11.14 Teste abaixo de 100%: procurar antes de desistir
Quando um teste não chega a 100%, procurar a solução nos repositórios e relatórios já analisados antes de desistir, e registrar o que foi procurado.
**Por quê:** a solução muitas vezes já foi vista em outro projeto.
**Como se verifica:** registro no `docs/trackrecord.d/<PR>.md`; revisão por outro modelo.

### 11.15 Comandos com "/" e linguagem natural
Os comandos com "/" continuam, mas os bots reconhecem a intenção em linguagem natural; a barra só força.
**Por quê:** o Victor pede em linguagem natural.
**Como se verifica:** testes do reconhecimento de intenção no CI onde existirem; revisão por outro modelo.

### 11.16 Máquina de testes
Limitar compilações paralelas (RAM), limpar pastas de build e nunca deixar o runner self-hosted rodar workflow de PR (repositório público).
**Por quê:** runner self-hosted em repositório público executaria código de estranhos, e builds em paralelo derrubam a máquina.
**Como se verifica:** todo PR que toca workflow é revisado (arquivo sensível, regra 11.11) e conferido no fechamento de fase. LACUNA: nenhuma checagem automática impede um workflow de PR de usar o runner self-hosted.

### 11.17 Documento e código não divergem
Todo pacote e todo item com código têm documento de operação (runbook, playbook, POP, POT ou SOAR), ou o motivo escrito de não precisar, em `docs/deriva/documentos-por-item.txt`. O PR que entrega o item traz o documento e a linha. Documento que diz o contrário do código é defeito, corrigido no mesmo PR.
**Por quê:** documento desatualizado faz o próximo agente escrever código errado.
**Como se verifica:** `cargo xtask deriva`, `cargo xtask cobertura` e `cargo xtask documentos` no job "aneis" do CI, que roda também em PR só de documentação.

---

## Conformidade em 2026-12-24 e plano para voltar à regra

| Regra | Situação | Evidência | Ação |
|-------|----------|-----------|------|
| Nada direto no master; tudo por PR | Cumprida | Master formado por PRs e lotes da fila | Manter |
| CI em todo PR | Cumprida | `ci.yml` com os xtask automáticos | Manter |
| Revisor ≠ escritor (modelo diferente) | Cumprida, com exceções | Exceção nos dias de queda da GhostCLI | Registrar a exceção no `docs/trackrecord.d/<PR>.md` |
| TRACKRECORD conferido | Cumprida | `cargo xtask trackrecord` no CI | Manter |
| Auditoria de fim de fase (AGENTS.md exige duas) | Não cumprida | `cargo xtask trackrecord` já reprova fase fechada sem auditoria; as antigas que faltam são as linhas `fase-fechada-sem-prova` de `docs/deriva/trackrecord-base.txt` | Auditar essas fases com Fable e tirar as linhas da lista |
| HANDOFF ao fechar fase | Cumprida em parte | O CI cobra desde o item 79.4; em 2026-12-25 entraram os 35 que faltavam entre as fases com código entregue | Escrever o handoff das fases que ainda têm item sem começar, quando fecharem |
| `MEMORY.md`, `TASKS.md` e `docs/PLANO.md` vivos | Cumprida | Desde 2026-12-24 apontam para o TRACKRECORD e o PLANO-100; o conteúdo parado está em `docs/historico/` | Manter sem status dentro deles |
| Mordida em todo conserto | Não cumprida | Nenhum dos 9 registros de PR lidos em 2026-12-24 tem a linha `mordida:`; `cargo xtask travas` confere o conserto em duas fases, mas não a linha | Exigir a linha no `docs/trackrecord.d/<PR>.md` de todo PR de conserto |
| ✅ só com aceite real | Pendente | A contagem de 🟡 fica no resumo do `docs/TRACKRECORD.md` | Rodadas de aceitação no PC |
| Documento de operação por item | Cumprida em parte | `cargo xtask documentos` no CI desde 2026-12-24; em 2026-12-25 só os 12 itens da F73 seguem `pendente`, porque o código deles ainda não entrou | Zerar os `pendente` |
| Este documento atualizado | Cumprida em 2026-12-24 | Versão 4.1.0 | Camada 10: atualizar a cada regra nova e conferir todo mês |

**Lacunas de ferramenta:**
- Não há teste de carga (#10). Ação: virar item do plano, começando pelo gateway.
- Não há relatório diário único (#11). Ação: virar item do plano, aproveitando a saúde, a cópia de segurança e o resumo da manhã que já existem.
- `revisao.yml` só gera relatório (`ZYLOS_REVISAO_OBRIGATORIA` não é "sim"). Ação: ligar depois de um lote piloto.
- `cargo xtask casos` só roda no `noturno.yml`; `trava-tela` e `telas-mobile` estão fora do CI. Ação: avaliar o custo de cada um antes de ligar.
- Nada confere a linha `mordida:` nem quem escreveu e quem revisou. Ação: criar a checagem no registro do PR.

---

## Lições Aprendidas no Projeto zylos-next (2026-11 a 2026-12)

1. Erro 502/524 quase nunca é queda: é resposta ou conversa longa demais. Streaming, conversa nova e pedidos menores resolvem.
2. Ids de modelo mudam sem aviso. Consultar a lista de modelos e a página de status antes de declarar queda.
3. Modelo forte às vezes gasta todo o teto de saída pensando e devolve resposta vazia. Pedido menor ou outro modelo.
4. A GhostCLI pode limitar o contexto (256k). Manter cada pedido bem abaixo disso, com uma tarefa só.
5. Respostas perdem linhas de fechamento de bloco e indentação. Pedir blocos de edição com cada linha prefixada.
6. Várias máquinas usando a mesma chave estouram o limite e parecem defeito da máquina.
7. A máquina de testes tem disco e RAM finitos: limitar compilações paralelas e limpar builds.
8. Revisor superestima "parcial" quando a fase nova reusa código antigo; só o código prova o item.
9. Achado de revisor precisa ser conferido: parte deles não existe.
10. Fila de merge em lotes evita enfileirar CI sem máquina livre.
11. Documento "inviolável" que ninguém atualiza deixa de ser seguido; regra precisa de verificação automática.
12. Sem mordida, o conserto pode não consertar nada.

---

## Lições Aprendidas na Criação de Skills Canônicas (2026-11-10)

1. **Descrição de skill tem limite de 60 caracteres.** O `skill_manage` rejeita descrições maiores e faz rollback de todo o batch. Escreva a descrição como trigger + comportamento em uma frase curta; detalhes vão no corpo da skill.
2. **Batch de creates é atômico.** Se um item falha, todos os anteriores são revertidos. Valide descrições antes de submeter batches grandes.
3. **Skills existentes podem ter nomes desatualizados.** Sempre verifique com `skills_list` antes de referenciar em documentação externa. Nomes como `runbook-authoring` e `playbook-authoring` foram substituídos por `runbook-builder` e `playbook-author`.
4. **Cross-linking entre skills deve ser bidirecional.** Atualizar `related_skills` em ambas as direções (ex: `playbook-author` referencia `sop-author` E `sop-author` referencia `playbook-author`). Links unidirecionais criam gaps de descoberta.
5. **Manifesto e README devem ser atualizados na mesma sessão da criação das skills.** Postergar gera divergência entre o que existe e o que está documentado.

---

## Histórico de versões

- **3.1.0 (2026-11-10):** 22 conceitos e 10 camadas, escrita para o fluxo antigo (ferramentas do CÓRTEX em JavaScript).
- **4.0.0 (2026-12-18):** reescrita para o zylos-next. Toda regra ganhou "Como se verifica" com as ferramentas reais (`cargo xtask`, workflows). Precedência explícita (Victor > este documento > AGENTS.md/RULES.md > skills). Penalidade proporcional. Conceitos adaptados ao workspace Rust e ao app de desktop (#2, #16, #21), ao TRACKRECORD como fonte única (#7, #17, #22) e ao PLANO-100 (#19). Nova camada 11 com as regras de trabalho com IA (GhostCLI, escritor ≠ revisor, subagentes, simplificação, fila em lotes, repositório público). Nova seção de conformidade e de lições do projeto. Removidas as citações às ferramentas do sistema antigo.
- **4.1.0 (2026-12-24):** documento de operação por item vira regra cobrada no CI (#17, 11.17, `cargo xtask documentos`); `deriva`, `cobertura` e `trackrecord` passam a rodar também em PR só de documentação; 11.1 e 11.2 seguem a lista viva da GhostCLI e tiram os modelos da NVIDIA; conformidade refeita.
- **4.2.0 (2027-01-01):** voltam duas exigências da 3.1.0 que a 4.0.0 tirou do texto: teste de carga (#10) e conferência diária com relatório único (#11), a pedido do Victor. Corrigidas a data e a versão do cabeçalho.
