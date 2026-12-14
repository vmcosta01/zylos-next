# Análise do github/spec-kit para o zylos (2026-12-14)

Repositório: github/spec-kit @88a1d6c (licença MIT, Python, ~1.100 arquivos, 3,5 MB de código em `src/`).
Comparado com o zylos-next no `master` b97cab0 e com o PR #290 (ainda na fila), que traz a 56.7 (`zylos spec`).

## Como foi feito

- O código foi baixado na nuvem e dividido em 10 pacotes de até 510 KB (método, motor de workflows A e B, integrações núcleo e adaptadores, extensões, presets e bundles, núcleo do CLI, artifacts e events, extensões oficiais). Pacotes em `pacotes/`.
- No PC, cada pacote foi lido numa conversa nova da GhostCLI: GLM-5.3 em 8 pacotes, MiMo-V2.6-Pro em 2 (o GLM ficou instável nesses). Respostas sem edição em `respostas/p1.md` … `p10.md`.
- Cada ideia foi conferida no código do zylos antes de entrar na proposta. As que o zylos já tem saíram (lista no fim).

## O que é o spec-kit, em uma frase

Um jeito de trabalhar com agentes de código em que **a especificação vem antes do código**: regras do projeto ("constituição") → especificar → esclarecer → planejar → quebrar em tarefas → analisar a consistência → implementar. Os comandos são textos em Markdown que o agente segue; o Python só arruma pastas, instala esses textos em uns 40 agentes (Claude Code, Codex, Gemini, Copilot, Cursor…) e cuida para não estragar arquivos do usuário.

## O que o spec-kit tem de melhor (lido no código)

1. **Esclarecer com limite.** `specify` aceita no máximo 3 marcas `[NEEDS CLARIFICATION]`, escolhidas por prioridade (escopo > segurança/privacidade > experiência > detalhe técnico). `clarify` faz no máximo 5 perguntas, uma por vez, cada uma com uma opção recomendada e resposta por letra, e grava as respostas na própria spec.
2. **Tarefas com marcas úteis.** `tasks.md` numera tarefas, marca as que podem rodar em paralelo (`[P]`) e liga cada uma à história de usuário; fases Preparação → Base → Histórias → Acabamento.
3. **Análise só de leitura.** `analyze` cruza spec × plano × tarefas × constituição e devolve uma tabela de achados com gravidade (crítico se fere uma regra), teto de 50, sem editar nada.
4. **Checklist que testa o texto do requisito**, não o código ("o requisito é mensurável?", com IDs e referência à seção).
5. **Convergência.** `converge` compara o código com a spec e só acrescenta tarefas novas no fim; nunca reescreve as que já existem.
6. **Constituição versionada** (maior/menor/correção) com um relatório de impacto: o que mais precisa mudar quando uma regra muda.
7. **Arquivos com dono.** Tudo que o spec-kit grava no projeto entra num manifesto com SHA-256. Atualizar só sobrescreve o que não foi mexido; o que o usuário editou fica e gera aviso; desinstalar só apaga o que bate com o hash; arquivo compartilhado por duas integrações só sai com a última.
8. **Um registro de agentes.** Cada agente de código é um arquivo pequeno que diz pasta, formato (Markdown, TOML, skill), separador de nome e como chamar sem tela. Daí sai a instalação em todos.
9. **Camadas de texto.** Projeto → presets → extensões → núcleo, com modos substituir / antes / depois / envolver (`{CORE_TEMPLATE}`) / trocar uma seção. Um comando mostra qual camada venceu.
10. **Catálogo comunitário só para descobrir.** A fonte comunitária lista, mas não instala; instalar exige a URL direta e confirmação.
11. **Workflows com sub-workflow e encaixes.** Um workflow pode chamar outro (contrato de saídas, sem ciclo, profundidade máxima 16) e um workflow pronto tem pontos de encaixe (`slot`) onde o projeto acrescenta passos sem copiar o arquivo.

## O que o zylos já tem (conferido, fica fora da proposta)

- **Spec com mudanças aprovadas e conferidas** (56.7, PR #290): `zylos spec` com proposta → aprovação com impressão digital → código → conferência por teste → arquivo. É a base onde o ciclo do spec-kit encaixa.
- **Linguagem de condições segura** (`zylos-fluxos/src/expressao.rs`, F21.1): sem funções, validada antes de rodar, tamanho limitado.
- **Ganchos que valem inteiros**: `ganchos.toml` só vale na versão aprovada; arquivo mudado ou ilegível não aplica pela metade (`zylos-ganchos/src/lib.rs`, `carregar`).
- **Instalação de mods com volta atrás**: `zylos-mods/src/catalogo.rs` troca a pasta por rename e restaura a antiga se falhar; nomes só `[a-z0-9-]`; caminhos sem `..`.
- **HTTP sem seguir redirecionamento** (`zylos-ferramentas/src/http.rs`, política `none`): o vazamento de credencial em redirect que o spec-kit combate não acontece.
- **Escrita segura em config de outros programas** (57.1, `zylos-pensar/src/escrita_segura.rs`).
- **Auditor de deriva doc × código** (33.16, `cargo xtask deriva`).

## Lacunas verificadas no zylos

- Não há etapa de esclarecimento: a 42.2 manda resolver a dúvida pela leitura mais provável, sem lista de assuntos em que é proibido adivinhar. A entrevista 47.1 não começou.
- `zylos spec` não gera plano nem tarefas, não tem análise de consistência entre artefatos nem checklist do texto do requisito (lido em `crates/zylos-agente/src/especificacao.rs` do PR #290).
- `ZYLOS.md` (37.2) não tem versão nem relatório de impacto.
- `zylos-skills/src/export.rs` exporta só 3 formatos (Cursor, Cline, plugin do Claude) e não guarda dono nem hash do que grava; `mcp inscrever` (57.1) grava, mas não há como desinscrever.
- Não há camadas de texto com envolver/trocar seção (41.9 só decide qual mod vence).
- O catálogo de mods (41.14) é assinado, mas não separa "só listar" de "pode instalar" por fonte. Skills de fora (51.3/51.4) não começaram.
- `zylos-fluxos` tem 8 tipos de bloco e nenhum chama outro fluxo nem tem encaixe.
- As confirmações do CLI (`ganchos.rs`, `mods.rs`, `login.rs`) leem a entrada sem ver se há tela: rodando sem tela e com a entrada aberta, ficam esperando.

## O que não copiar

- Estado da sessão em variáveis de ambiente que o usuário copia para o shell (`SPECIFY_FEATURE`).
- "Pronto" contado por caixinha marcada pelo agente, sem prova (o zylos exige recibo e teste: 35.1, 56.7).
- Workflows em YAML com conversões de texto para verdadeiro/falso e validação repetida antes e durante a execução.
- O preset `constitution-sync` (o próprio README desaconselha).
- Camadas e mais camadas de checagem de link simbólico em todo lugar: no zylos, uma checagem por fronteira.

## Proposta: fase nova "Especificar antes de programar" (14 itens, ~38 dias, sem P0)

O número da fase (F59 ou F60) fica para quando entrar no plano, porque a proposta do rscode está esperando na mesma hora.

| Item | O que é, em linguagem simples | Prioridade | Dias |
|---|---|---|---|
| 1 | **Plano e tarefas a partir da spec.** Depois que a mudança é aprovada no `zylos spec`, o zylos escreve um plano e uma lista de tarefas numeradas, cada uma ligada ao requisito que atende e marcada quando pode rodar em paralelo. O coordenador de projeto executa a lista. Tarefa só conta como feita com teste ou recibo, não com caixinha. | P1 | 4 |
| 2 | **Perguntar antes de adivinhar, com limite.** Na spec, no máximo 3 dúvidas marcadas, escolhidas pela ordem escopo > segurança e privacidade > experiência > detalhe técnico. O zylos pergunta uma por vez (no máximo 5), sempre com uma opção recomendada e resposta por letra, e grava a resposta na spec. Nos assuntos de escopo e segurança, o bot nunca adivinha (complementa a 42.2). | P1 | 3 |
| 3 | **Conferência de consistência só de leitura.** Um comando cruza spec, plano, tarefas e regras do projeto e aponta requisito sem tarefa, tarefa sem requisito, nomes diferentes para a mesma coisa e choque com uma regra. Sai uma tabela com gravidade (no máximo 50 achados) e nada é editado. Se houver achado crítico, a implementação não começa. | P1 | 3 |
| 4 | **Checklist do texto do requisito.** Antes de aprovar, o zylos pergunta ao texto: dá para medir? tem um caso de erro? está ambíguo? Cada pergunta tem número e aponta a seção. Só aprova com o checklist limpo. | P1 | 2 |
| 5 | **Arquivos com dono.** Tudo que o zylos grava fora da pasta dele (skills exportadas, entrada no config de outros programas, ganchos e arquivos de mods) entra num manifesto com a impressão digital. Atualizar só troca o que ninguém mexeu; o que você editou fica e gera aviso; desinstalar só apaga o que é do zylos; arquivo de dois donos só sai com o último. Inclui o "desinscrever" que falta na 57.1. | P1 | 4 |
| 6 | **Levar o zylos para outros agentes de código.** Um registro com um arquivo pequeno por agente (Claude Code, Codex, Gemini CLI, Copilot, Cursor, opencode e outros) diz pasta, formato e nome. `zylos exportar --para <agente>` instala ali as skills do zylos e o ciclo da spec, usando o item 5. Hoje são só 3 formatos e sem controle de dono. | P1 | 4 |
| 7 | **Regras do projeto com versão.** O `ZYLOS.md` ganha número de versão e, quando uma regra muda, um relatório diz quais specs, planos e skills citam essa regra e precisam ser revistos. | P2 | 2 |
| 8 | **Convergir sem reescrever.** Um comando compara o código com a spec aprovada e só acrescenta tarefas para o que falta, sem mexer nas que já existem. Serve para retomar trabalho pela metade. | P2 | 3 |
| 9 | **Prompts e skills em camadas.** Núcleo, mod, projeto e usuário viram camadas, com modos substituir, pôr antes, pôr depois, envolver ou trocar só uma seção. Um comando mostra a pilha: qual camada venceu e quais ficaram escondidas. | P2 | 4 |
| 10 | **Catálogo comunitário só para descobrir.** Cada fonte de mods e skills tem prioridade e diz se pode instalar. A comunitária só lista; instalar dela pede confirmação. O que vem do cache passa pela mesma checagem do que vem novo. | P2 | 2 |
| 11 | **Instalar skill com volta atrás.** Prepara numa pasta temporária, troca de uma vez e, se o registro falhar, volta ao que era. Registro ilegível faz parar, nunca vira "lista vazia". É o que os mods já fazem, levado às skills (junto da 51.4). | P2 | 2 |
| 12 | **Fluxo que chama fluxo e encaixes.** Um fluxo pode chamar outro, com entradas e saídas declaradas, sem ciclo e com profundidade máxima. Um fluxo pronto pode ter encaixes onde o projeto acrescenta passos sem copiar o fluxo inteiro. | P2 | 3 |
| 13 | **Erros iguais em todo lugar.** As mesmas operações no CLI, no MCP e no HTTP devolvem um código de erro fixo, dizem se dá para tentar de novo e têm versão de contrato. | P2 | 1 |
| 14 | **Confirmação que não trava sem tela.** Se o CLI roda sem tela, a pergunta "sim/não" para na hora com uma mensagem que aponta a opção para responder na linha de comando; fim da entrada conta como "não". | P2 | 1 |

Ordem sugerida: 2 e 4 (perguntar e checar o texto) → 1 e 3 (plano, tarefas e conferência) → 5 → 6 → o resto. Todos dependem do PR #290 (56.7) entrar no `master`.
