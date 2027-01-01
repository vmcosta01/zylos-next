# Runbook: confiança verificável — provas e contratos (F58)

Data: 2026-12-15. Dono: uma pessoa que não programa. Quem executa: o próprio agente zylos.

## Visão Geral

Este runbook explica como o zylos garante que as regras pequenas que ele mesmo usa
(classificar uma mudança em testes, comparar dois achados de revisão, saber se uma
execução está perto do fim) têm **prova formal** e como o gateway e o cockpit combinam
um **contrato** comum. Quando algo aqui falha, o agente segue o passo a passo do
Nível Júnior.

Objetivo: rodar a verificação, ler o resultado e agir quando ela falha — sem inventar
comandos.

**Sobre a porta do gateway:** o código anexado define a porta padrão em
`zylos_contrato::gateway::PORTA_PADRAO` como `3917`, e é esse valor que os comandos
deste runbook usam. Se na sua instalação a variável `ZYLOS_LISTEN` estiver apontando
para outro endereço (por exemplo outra porta configurada em outra documentação), use o
endereço que o seu gateway realmente responde; confira com o Passo 1.

## Nível Senior

- **Decisão de arquitetura:** as regras que valem prova moram em `crates/zylos-provado`,
um crate `#![no_std]` com `#![forbid(unsafe_code)]` e **nenhuma dependência** (nem de
teste). Isso é obrigatório: o verificador `anneal` (do google/anneal, piloto F58.14)
só consegue capturar crates sem dependências, e só inteiros e `bool` (perfil 1).
- **Alternativas recusadas:** escrever as regras onde cada sistema decide (cada uma
ficaria com um número diferente para a mesma pergunta) ou usar enums/strings no retorno
(o perfil do anneal não captura). Por isso `classe_da_mudanca` devolve `u8` com
constantes (`NEUTRA`, `INICIAL`, `REFATOR`, `APERTO`, `AFROUXAMENTO`) e quem converte
para enum é `zylos_prs::eco`.
- **Contrato gateway ↔ cockpit:** `crates/zylos-contrato` guarda, sem dependências, o
vocabulário compartilhado (rota, prefixo `/api/v1`, variáveis de ambiente, níveis de
risco de aprovação). Listas que dependem de configuração NÃO ficam lá: o cockpit as lê
em `GET /api/v1/contrato`. Isso deixa o crate utilizável pelo cockpit em WASM.
- **Dois portões de segurança:**
1. Mudar uma regra de `zylos-provado` sem mudar a especificação deixa a prova vermelha.
2. Afrouxar a especificação aparece no diff de `provas/` — o portão "a garantia não
piora".
- **Trade-off aceito:** cada função usa uma comparação por `if` (sem `||` encadeado),
porque atalhos de 3 ou mais termos deixam a análise sem conclusão. O código fica um
pouco mais longo; a prova fica possível.

## Nível Pleno

### Componentes

- `crates/zylos-provado/src/lib.rs` — as regras provadas (`classe_da_mudanca`,
`parecidos`, `perto_do_fim_dos_passos`)
- `crates/zylos-provado/provas/` — especificações e provas conferidas pelo anneal
- `crates/zylos-provado/Cargo.toml` — declaração do crate, sem dependências
- `crates/zylos-contrato/src/lib.rs` — vocabulário compartilhado gateway ↔ cockpit
- `crates/zylos-prs/` — usa `classe_da_mudanca` via `zylos_prs::eco`
- `crates/zylos-documentos/src/runbook.rs` — formato do arquivo `.runbook.yaml`
- `runbooks/README.md` — índice central dos runbooks (tabela e métricas)
- `.github/workflows/noturno.yml` — job noturno `anneal` (Linux) que confere as provas
- `xtask` — tarefas `provas`, `indice` e `links` usadas neste runbook

### Funções provadas hoje

| Função | Pergunta que responde |
|---|---|
| `classe_da_mudanca` | Qual a classe de uma mudança em testes (códigos 0 a 4)? |
| `parecidos` | Dois achados de revisão falam da mesma coisa (Jaccard ≥ 60%)? |
| `perto_do_fim_dos_passos` | A execução está a 2 passos ou menos do limite? |

### Checklist operacional

- [ ] `cargo test -p zylos-provado` passa (testes de unidade das regras).
- [ ] `cargo test -p zylos-contrato` passa (contrato de rotas e risco).
- [ ] `cargo xtask provas` roda sem erro (conferência local das provas).
- [ ] `cargo xtask indice` e `cargo xtask links` passam depois de qualquer documento novo.
- [ ] `runbooks/README.md` foi atualizado na mesma sessão (entrada na tabela e métricas).
- [ ] Nenhuma dependência nova entrou em `crates/zylos-provado/Cargo.toml`.

### Problemas comuns

| Sintoma | Causa provável |
|---|---|
| Prova vermelha no job noturno | Regra mudou e a especificação em `provas/` ficou para trás |
| Diff grande em `provas/` | Especificação afrouxada — o portão deve barrar |
| anneal não captura | Nova dependência ou tipo que não é inteiro/`bool` |
| `cargo xtask provas` não existe | Ver `cargo xtask -h`; a conferência roda no job noturno |

### Arquivo `.runbook.yaml` correspondente

O arquivo `.runbook.yaml` correspondente a este runbook **não existe ainda** no
repositório. Quando for criado, siga exatamente o formato de
`crates/zylos-documentos/src/runbook.rs` (campos obrigatórios: nome, título,
descrição, caminho do documento `.md`, componentes com os caminhos do código, e os
passos com comando e resultado esperado). Os comandos são exatamente os do Nível
Júnior: `cargo test -p zylos-provado`, `cargo test -p zylos-contrato`,
`cargo xtask provas`, `cargo xtask indice`, `cargo xtask links` e as chamadas
`GET /api/v1/health` e `GET /api/v1/contrato` no gateway local. Se ao validar o campo
exigido não existir no formato atual do `runbook.rs`, siga o formato atual e não invente
campo. Depois de criar o arquivo, rode `cargo xtask indice` e `cargo xtask links`
(Passo 8) para que ele entre no índice e os links sejam checados.

## Nível Júnior

Cada passo diz o que fazer, o comando exato e o que se espera ver.

### Passo 1 — Verificar se o gateway está de pé

- Entrada: gateway local rodando em `127.0.0.1`, porta padrão `3917`
(`zylos_contrato::gateway::PORTA_PADRAO`).
- Ação: `GET http://127.0.0.1:3917/api/v1/health`
- Saída esperada: resposta de saúde do gateway. Se não responder, o daemon
(`apps/zylos-daemon`) sobe o gateway de novo; espere e repita. Se a sua instalação
usa outra porta (via `ZYLOS_LISTEN`), troque o número no comando.

### Passo 2 — Rodar os testes das regras provadas

- Entrada: repositório do zylos no seu PC.
- Ação: `cargo test -p zylos-provado`
- Saída esperada: todos os testes verdes (`afrouxamento_vence_ate_arquivo_novo`,
`jaccard_no_limite_e_sem_volta`, `passos_perto_do_fim_sem_volta`).

### Passo 3 — Rodar os testes do contrato

- Entrada: Passo 2 verde.
- Ação: `cargo test -p zylos-contrato`
- Saída esperada: testes `risco_por_categoria` e
`rotas_do_gateway_ficam_sob_o_prefixo` verdes. Estes testes garantem que rota e risco
batem entre gateway e cockpit.

### Passo 4 — Conferir as provas localmente

- Entrada: Passos 2 e 3 verdes.
- Ação: `cargo xtask provas`
- Saída esperada: comando termina sem erro. Se `cargo xtask provas` não existir na sua
versão, veja a lista com `cargo xtask -h`; a conferência completa também roda no job
noturno `anneal` (workflow `noturno.yml`, no Linux).
- Gate: se este passo falha, NÃO siga; vá ao Passo 6.

### Passo 5 — Ler o resultado do job noturno

- Entrada: histórico de execuções do workflow `noturno.yml` (GitHub Actions, aba Actions).
- Ação: olhar o resultado do job `anneal` da noite anterior.
- Saída esperada: job verde. Se vermelho, vá ao Passo 6.

### Passo 6 — Agir quando a prova falha

- Entrada: Passo 4 ou Passo 5 vermelho.
- Ação, nesta ordem:
1. Abra `crates/zylos-provado/src/lib.rs` e compare com os arquivos de
`crates/zylos-provado/provas/`. Pergunta: a regra mudou, ou a especificação mudou?
2. Se alguém mudou a regra sem atualizar a especificação: ou volta a regra, ou escreve
a nova especificação — mas a especificação **não pode piorar a garantia** (portão
"a garantia não piora", aparece no diff de `provas/`).
3. Se apareceu uma nova dependência em `crates/zylos-provado/Cargo.toml`: remova-a.
O anneal só captura crates sem dependências.
4. Rode de novo o Passo 2 e o Passo 4.
- Se não conseguir resolver com isso, não force: registre o problema e peça ajuda ao
agente com a mensagem de erro completa do `cargo xtask provas`.
- Saída esperada: Passo 2 e Passo 4 verdes, e o job da noite seguinte verde.

### Passo 7 — Confirmar o contrato em uso

- Entrada: gateway de pé (Passo 1).
- Ação: `GET http://127.0.0.1:3917/api/v1/contrato`
- Saída esperada: JSON com as listas que dependem da configuração do gateway (modos,
níveis, limites). Isso confirma que o cockpit está lendo o mesmo contrato.

### Passo 8 — Atualizar o índice

- Entrada: este runbook criado na pasta `runbooks/`.
- Ação: `cargo xtask indice` e depois `cargo xtask links`
- Saída esperada: os dois comandos terminam sem erro; o documento entra em
`docs/INDICE.md` e todos os links passam.

### Passo 9 — Atualizar o índice central dos runbooks

- Entrada: Passo 8 terminou sem erro.
- Ação: abra `runbooks/README.md` e, na mesma sessão:
1. Acrescente a entrada deste runbook na tabela apropriada (seção de Crate-App,
apontando para `runbooks/rb-zylos-provado.md`).
2. Atualize a tabela de métricas (total de runbooks, crates documentados, testes
cobertos — aqui: os testes de `zylos-provado` e `zylos-contrato`).
3. Se o componente ainda não tem cobertura completa, anote na seção de lacunas (gaps).
- Saída esperada: `runbooks/README.md` mostra a nova entrada e as métricas novas.
- Gate: rode de novo `cargo xtask links` para confirmar que nenhum link quebrou com a
edição do README.

## Autorrevisão

1. O runbook segue os três níveis (Senior, Pleno, Júnior), mais Visão Geral,
Componentes e Referências Cruzadas.
2. Todo passo tem entrada e saída explícitas.
3. Há gate de decisão no Passo 4 (prova vermelha vai direto ao Passo 6) e no Passo 9
(reverificar links depois de editar o README).
4. O runbook aponta o playbook pai e o workflow SOAR correspondente: não existe ainda
no repositório.
5. Os comandos citados existem no código.
6. O índice de documentos é atualizado no Passo 8 (`cargo xtask indice`) e o índice
central dos runbooks (`runbooks/README.md`) no Passo 9, ambos na mesma sessão em que
o documento é criado.

## Referências Cruzadas

- Regras provadas: `crates/zylos-provado/src/lib.rs`
- Especificações: `crates/zylos-provado/provas/`
- Contrato compartilhado: `crates/zylos-contrato/src/lib.rs`
- Índice de documentos: `docs/INDICE.md` (atualize com `cargo xtask indice`; os links
são checados por `cargo xtask links`, também rodado por `cargo test -p xtask`)
- Índice central dos runbooks: `runbooks/README.md` (Passo 9)
- Manifesto de documentos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
- Formato do `.runbook.yaml`: `crates/zylos-documentos/src/runbook.rs`
- Automação noturna: `.github/workflows/noturno.yml`
- Playbook pai e workflow SOAR correspondentes: não existe ainda no repositório.

## Complemento de 2026-12-25: selo e verificação com prova

### Como usar (passo a passo simples)

1. Abra o repositório do zylos no seu PC.
2. Rode `cargo xtask trackrecord` para conferir o resumo e as linhas.
3. Se o comando reprovar, leia a mensagem e corrija a linha apontada.
4. Rode de novo `cargo xtask trackrecord` até passar.
5. Para regrav o resumo a partir das linhas, use `cargo xtask trackrecord --gerar`.
6. Para regrav a lista de exceções antigas, use `cargo xtask trackrecord --base`.
7. Rode `cargo test -p xtask` para conferir também como teste.

### Comandos, variáveis e falhas

| Comando | O que faz |
|---|---|
| `cargo xtask trackrecord` | Confere as tabelas e o resumo de `docs/TRACKRECORD.md`. |
| `cargo xtask trackrecord --gerar` | Regrava o resumo a partir das linhas. |
| `cargo xtask trackrecord --base` | Regrava a lista de exceções antigas. |
| `cargo test -p xtask` | Confere a checagem como teste. |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Linha quebrada | Um `|` sem escape na linha. | Corrija a linha em `docs/TRACKRECORD.md`. |
| Status fora da lista | Status fora de ✅, 🟡, ⬜, ❌, 🔵, ⏸️, ⏸, ➖. | Use um status da lista. |
| 🟡 sem local do código | Falta o local do código na linha. | Acrescente o local do código. |
| 🟡 sem "aceite:" | Falta o teste real que fecha o item. | Acrescente o "aceite:". |
| ✅ sem teste ou evidência | Falta teste ou evidência na linha. | Acrescente teste ou evidência. |
| ⬜ mexido sem dizer o que bloqueia | Falta o bloqueio na linha. | Diga o que bloqueia. |
| ➖ ou ⏸️ sem motivo | Falta o motivo na linha. | Acrescente o motivo. |
| Resumo diferente da soma das linhas | O resumo não bate com as linhas. | Rode `cargo xtask trackrecord --gerar`. |
| Fase fechada sem auditoria | Falta a auditoria da fase. | Acrescente a auditoria. |
| Fase fechada sem resumo de entrega | Falta o resumo de entrega da fase. | Acrescente o resumo de entrega. |
| Achado novo falha | A lista de exceções só encolhe. | Corrija a linha ou mantenha a exceção. |

### Limites e riscos

- O código não oferece um comando para isso: fechar uma fase sem prova.
- A lista de exceções antigas fica em `docs/deriva/trackrecord-base.txt`.
- A lista é uma catraca: só encolhe.
- Achado novo ou exceção vencida falha.
- O resumo do topo era somado à mão e tinha linhas faltando e status errados.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| C1 | Teste enfraquecido (menos asserções) barra o "terminei" | `crates/zylos-agente/src/catraca.rs` |
| C6 | Código em esboço barra o "terminei" | `crates/zylos-agente/src/esbocos.rs` |
| 79.4 | Fechar fase só com prova: conferência em xtask que aponta fase dada como pronta… | `xtask/src/trackrecord.rs`: fase de exemplo sem auditoria reprova e com os dois documentos passa; fases antigas sem prova em `docs/deriva/trackrecord-base.txt` |

## Ver também

- [Runbook & Playbook: Fase 3 — VERIFICATION_PROOF (Ground Enum + Proof Engine + Panel Adversarial)](fase3-verification-proof.md)
- [Runbook: checagens automáticas do CI pelo `cargo xtask`](rb-zylos-checagens-ci.md)
- [Runbook — zylos-gateway](zylos-gateway.md)
