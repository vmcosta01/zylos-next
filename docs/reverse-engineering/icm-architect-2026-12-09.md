# icm-architect (RinDig): o que é e o que o zylos deve aproveitar

Data: 2026-12-09. Repositório: https://github.com/RinDig/icm-architect, commit 8bc2f56 (23/10/2026), licença MIT (Jake Van Clief). Ainda não havia sido analisado no projeto.
Método: código inteiro (~100 KB) lido por GLM-5.3 via GhostCLI; proposta escrita por GPTAstra; revisão por Opus 5.5 (GhostCLI); fatos do zylos conferidos por busca no código do master 6d06f83.

## 1. O que é, em uma frase
Uma "skill" de agente (texto de método + 4 scripts Python pequenos) que organiza qualquer trabalho em pastas, de modo que **a própria estrutura de pastas faz o papel de orquestrador**: um agente só, lendo o arquivo certo na hora certa, substitui um sistema de vários agentes em trabalhos sequenciais. O próprio texto admite onde não serve (SKILL.md, Guardrails): colaboração de vários agentes em tempo real, uso simultâneo por muitas pessoas e ramificação automática no meio do fluxo. Base: método ICM (Van Clief & McDermott, arXiv:2603.16021).

## 2. Como funciona de fato (código)
- **10 regras** (SKILL.md): uma pasta = um trabalho; arquivo de entrada `AGENTS.md` com até ~60 linhas, que só aponta caminhos; pastas numeradas `01_`, `02_` dão a ordem; **cada pasta de trabalho tem um contrato `CONTEXT.md`** (o que lê, o que faz, o que escreve, como é conferido); material fixo (regras, voz, modelos) separado do produto de cada execução; **toda etapa termina numa checagem** e quem não é pessoa escreve `check.md` com primeira linha `pass` ou `fail: motivo`, e o fail para tudo ali; cada etapa carrega no máximo ~8.000 tokens ("prevenir, não comprimir"); texto puro com frontmatter e links relativos; estado fica no disco e índices são gerados por script; trabalho novo nasce como cópia de modelo.
- **Contexto em 5 camadas** (references/core.md): AGENTS.md (rota) → CONTEXT.md raiz (o pipeline) → CONTEXT.md da etapa (a lista de entradas torna a escolha de contexto explícita e auditável, com uma seção "Do NOT load") → referências fixas → produto.
- **Dois modos**: Build (monta a menor estrutura a partir da conversa; pausas viram fronteiras de etapa) e Restructure (inventário sem tocar → classifica cada arquivo em catálogo/contrato/fábrica/produto/morto → descobre **quem aponta para cada arquivo**, inclusive de fora → proposta aprovada → copia, confere contagem e hash, só então apaga o original; cuidado com renomear `context.md`→`CONTEXT.md` em Windows/macOS).
- **Formas** (references/forms.md): pipeline, biblioteca de registros, pacote de conhecimento, mapa de contexto (nós com `consumes:`/`produces:`), mapa de sistema (references/system-map.md: cada coisa vira um cartão com "se mudar isto: atinge / não atinge"; separa o que existe do que é só intenção; **consumidores de fora só aparecem perguntando ao dono**).
- **Pacote de conhecimento a partir de fontes** (references/bundle-from-sources.md): fontes brutas nunca editadas; ideias com citação literal e minuto/página; afirmações com status (verificada / relato / não conferida); palavras da fonte e interpretação própria nunca na mesma linha; lacunas são nomeadas, não preenchidas.
- **Scripts**: `index.py` gera `_index.md` a partir do frontmatter (nunca editar à mão). `links.py` confere todo link relativo e todo caminho de entrada dos contratos (entradas "reference" precisam existir; entradas de trabalho só precisam da pasta) além de imports `@AGENTS.md` e caminhos em `consumes:`/`produces:` do frontmatter; sai com erro se algo quebra; gera grafo JSONL. `quotes.py` confere que cada citação existe palavra por palavra na fonte, em ordem, no trecho citado (transcrição com minuto: ±1 parágrafo; com página: só aquela página; texto simples: em qualquer lugar), recusa cortes com "..." que removem uma negação ou têm pedaço curto demais, falha se falta minuto/página, chave desconhecida ou item sem citação em "In their words", e aplica a lista `keep-out.txt` (termos proibidos) em todos os arquivos. `viz.py` desenha o grafo em HTML (usa bibliotecas via internet).

## 3. O que o zylos já tem
| Mecanismo do ICM | No zylos hoje |
|---|---|
| Arquivo de entrada AGENTS.md | Sim: crates/zylos-agente/src/instrucoes.rs e regras.rs |
| Contrato CONTEXT.md por etapa, "Do NOT load" | Não |
| Pipeline de etapas | Sim, crates/zylos-fluxos (DAG); mas sem checagem pass/fail em arquivo que pare o fluxo, e saídas não ficam como arquivos editáveis |
| Impacto de mudança | Só para código: crates/zylos-grafo-codigo/src/impacto.rs. Nada para documentos/processos nem consumidores de fora |
| Saúde dos documentos | crates/zylos-documentos confere deriva doc↔código; não confere links relativos |
| Citações | zylos-agente guarda fontes e recibos (pesquisa.rs, recibos.rs); não confere citação literal |
| Termos proibidos | Não (gitleaks só pega segredos técnicos) |
| Teto de contexto por etapa | Não declarado por etapa; há economia geral (F39 grupo A, F44) |
| Índices gerados | Índice de documentos existe (zylos-documentos), não `_index.md` por pasta |

## 4. Proposta: F45 (14 itens)
| Item | O quê (simples) | Como no zylos | Por quê | Prior. | Dias |
|---|---|---|---|---|---|
| 45.1 | Contrato de etapa: cada pasta de trabalho de um projeto ganha um `CONTEXT.md` curto dizendo o que lê (caminhos exatos), o que faz, o que escreve e quem confere | novo `zylos-agente/src/contrato.rs`; o montador de contexto injeta só o contrato da etapa atual | o agente deixa de carregar o projeto inteiro | P0 | 5 |
| 45.2 | "Não carregue isto": lista de exclusões no contrato, aplicada pelo carregador (não só pedida ao modelo) | filtro em `contrato.rs` antes de montar o contexto | menos tokens inúteis, menos mistura entre etapas | P0 | 4 |
| 45.3 | Checagem que para: toda etapa termina numa conferência (pessoa, script ou modelo pequeno) que grava `check.md` `pass`/`fail: motivo`; fail para o fluxo ali | novo bloco "portão" em `zylos-fluxos` | erro pego no ponto mais barato; status visível abrindo a pasta | P0 | 7 |
| 45.4 | Saídas como arquivos editáveis: cada etapa grava a saída em `output/`; a pessoa pode corrigir e a próxima etapa lê o arquivo corrigido | `zylos-fluxos` serializa a saída em disco | humano corrige no meio do caminho | P1 | 5 |
| 45.5 | Verificador de links e entradas: aponta todo link/caminho de markdown que não existe (com notas "stub" para o que ainda vai existir) | `zylos-documentos/src/links.rs` + comando no CLI + CI | fecha o buraco que o auditor de deriva não cobre | P1 | 4 |
| 45.6 | Verificador de citações literais: toda citação precisa existir palavra por palavra na fonte guardada; corte com "..." não pode tirar um "não" | `zylos-agente/src/citacoes.rs` ligado a `recibos.rs` | hoje o recibo prova de onde veio, não que foi citado fielmente | P1 | 6 |
| 45.7 | Lista de termos proibidos (keep-out): nomes, dados pessoais, caminhos do PC, conferidos em qualquer saída e em todo PR | parser + portão de saída + checagem no CI | privacidade conferida por máquina; útil já no repo público | P1 | 3 |
| 45.8 | Teto de contexto por etapa: o contrato declara o máximo (~8 mil tokens); estouro é registrado e bloqueia ou avisa | liga 45.1 aos portões de `zylos-avaliacao` e ao F39 grupo A / 44.7 | orçamento auditável por etapa | P1 | 4 |
| 45.9 | Índices gerados, nunca à mão: `_index.md` por pasta refeito por comando | extensão do índice que já existe em `zylos-documentos` | índice nunca fica desatualizado | P2 | 3 |
| 45.10 | Impacto de mudança em documentos e processos, com registro de "quem usa de fora" | `zylos-grafo-codigo/src/impacto_docs.rs` ao lado de `impacto.rs` | o que já existe para código passa a valer para docs | P2 | 6 |
| 45.11 | Reorganizar pastas com segurança: inventário → proposta aprovada → copiar → conferir contagem e hash → só então apagar | subcomando no CLI usando 45.5/45.10 e aprovação existente | reorganização sem perder arquivo nem quebrar referência | P2 | 5 |
| 45.12 | Teste do "agente frio": dá para se orientar e saber o status só lendo os arquivos? (entrada pequena, contrato por pasta, sem fato duplicado) | checagem composta no CLI chamando 45.1/45.5/45.8/45.9 | qualidade do projeto vira teste, não opinião | P2 | 4 |
| 45.13 | Uma casa por fato: aponta o mesmo fato copiado em dois documentos e sugere trocar a cópia por link | `zylos-documentos` (junto da deriva) | evita documentos que se contradizem | P2 | 3 |
| 45.14 | Projeto começa com questionário fixo (voz, regras, o que é "pronto") respondido uma vez, e regra contra excesso de estrutura (conversa → prompt salvo → pastas só quando há etapas reais) | criação de projeto em `zylos-empresa` (F31) | não repergunta o que é estável; não cria pastas especulativas | P2 | 3 |

Total ~62 dias. Ordem: 45.1 → 45.2 → 45.3 → 45.4 (caminho crítico); 45.5, 45.6 e 45.7 em paralelo desde o início; 45.8 depois de 45.1; 45.9 → 45.10 → 45.11; 45.12 fecha.

**Descartado**: `viz.py` (página que baixa bibliotecas da internet; o zylos já tem tela de grafo); importar o texto da skill como está (o zylos já importa SKILL.md; o que falta é a infraestrutura acima); DAG/agenda (zylos-fluxos já tem); segredos (gitleaks já cobre); mapa de contexto estilo consultoria (pouco código, 45.10 cobre o núcleo).

## 5. Crédito
Método ICM e skill icm-architect: MIT, Jake Van Clief (RinDig); ICM: Van Clief & McDermott, arXiv:2603.16021. Só ideias e formatos; nenhum código Python será copiado (tudo em Rust).
