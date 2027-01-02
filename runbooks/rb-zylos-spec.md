# Runbook: especificar antes de programar (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-agente`, `crates/zylos-evolucao`, `crates/zylos-empresa`, `crates/zylos-documentos`, `crates/zylos-prs`, `apps/zylos-cli`, `apps/zylos-gateway`

## 1. O que é

Este runbook explica como o zylos escreve o que deve ser feito antes de programar.
A ideia é simples: primeiro uma ideia curta, depois uma proposta, depois a aprovação de uma pessoa.
Só então o código começa.

O fluxo usa especificações com mudanças revisáveis, dúvidas marcadas, checklist do texto e conferência entre especificação, plano e tarefas.
Também há resumo antes de código em tarefas grandes, revisão de plano em estágios e conferência de desvio entre plano e código.

## 2. Nível Júnior: passo a passo

### 2.1. Começar com uma ideia curta

1. Escreva a ideia em 3 linhas: o quê, por quê e custo.
2. Se a melhoria for grande, espere a aprovação da ideia antes de construir.
3. Se o resumo estiver certo, aprove.
4. Se algo estiver errado, peça a correção antes de qualquer código.

### 2.2. Começar um projeto com questionário

1. Responda o questionário fixo do projeto.
2. O questionário pergunta voz, regras, o que é "pronto", público e o que nunca fazer.
3. Responda uma vez só.
4. Se o projeto tiver mais de 15 pastas, confirme antes de seguir.
5. Se o questionário ainda não estiver ligado à criação do projeto, avise e peça ajuda.

### 2.3. Escrever a proposta

1. Crie a mudança com `zylos-cli spec nova --capacidade <CAPACIDADE> <NOME>`.
2. Escreva a proposta em linguagem simples.
3. Marque as dúvidas na seção `## Dúvidas`.
4. Use no máximo 3 dúvidas.
5. Cada dúvida precisa de pelo menos duas opções.
6. Marque exatamente uma opção como `(recomendada)`.
7. Não adivinhe escopo nem segurança.
8. Se o zylos perguntar, responda uma dúvida por vez.

### 2.4. Conferir antes de aprovar

1. Valide a mudança com `zylos-cli spec validar <NOME>`.
2. Se houver problema, corrija o texto e valide de novo.
3. Confira o texto dos requisitos com `zylos-cli spec checklist <NOME>`.
4. Se o checklist apontar problema, corrija o texto.
5. Confira a consistência com `zylos-cli spec analisar <NOME>`.
6. Se o comando sair com código 2, há achado crítico.
7. Corrija o achado crítico antes de aprovar.

### 2.5. Aprovar e gerar tarefas

1. Aprove com `zylos-cli spec aprovar --por <POR> <NOME>`.
2. Depois da aprovação, gere as tarefas com `zylos-cli spec tarefas <NOME>`.
3. Leia as tarefas geradas.
4. Se faltar tarefa, rode o comando de novo.
5. O comando acrescenta só o que falta.

### 2.6. Programar e conferir depois

1. Faça o código seguindo as tarefas.
2. Rode os testes.
3. Confira depois do código com `zylos-cli spec conferir --saida-testes <SAIDA_TESTES> <NOME>`.
4. Se o texto mudou depois da aprovação, pare e corrija.
5. Se algum cenário não tiver teste que passou, pare e corrija.
6. Arquive com `zylos-cli spec arquivar --saida-testes <SAIDA_TESTES> <NOME>`.

### 2.7. Quando parar e pedir ajuda

Pare e peça ajuda se:

- o resumo da tarefa grande não ficar claro;
- houver mais de 3 dúvidas marcadas;
- uma dúvida de escopo ou segurança não tiver resposta;
- o checklist não limpar;
- `zylos-cli spec analisar <NOME>` sair com código 2;
- o texto mudar depois da aprovação;
- o plano citar algo que o código não define;
- o código usar atalho no lugar da implementação.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1. Comandos da CLI

| Comando | Para que serve |
|---|---|
| `zylos-cli spec nova --capacidade <CAPACIDADE> <NOME>` | Cria o esqueleto de uma mudança |
| `zylos-cli spec validar <NOME>` | Confere formato e delta contra a especificação de hoje |
| `zylos-cli spec esclarecer <NOME>` | Pergunta as dúvidas, uma por vez, e grava as respostas |
| `zylos-cli spec checklist <NOME>` | Confere obrigação, medida, caso de erro e ambiguidade |
| `zylos-cli spec analisar <NOME>` | Confere spec, tarefas e regras do projeto |
| `zylos-cli spec aprovar --por <POR> <NOME>` | Uma pessoa aprova o texto de agora |
| `zylos-cli spec tarefas <NOME>` | Escreve ou completa o `tarefas.md` |
| `zylos-cli spec conferir --saida-testes <SAIDA_TESTES> <NOME>` | Confere aprovação e testes depois do código |
| `zylos-cli spec arquivar --saida-testes <SAIDA_TESTES> <NOME>` | Aplica o delta e move a mudança para `mudancas/arquivo/` |
| `zylos-cli spec estado <NOME>` | Mostra o estado da mudança |
| `zylos-cli evolucao desvio <PLANO> [CAMINHOS]...` | Compara plano com código e aponta desvios |
| `zylos-cli evolucao pastas --bot <BOT>` | Escreve um `_visao.md` por pasta, só leitura |
| `zylos-cli instrucoes revisar [PASTA]` | Compara regras do `ZYLOS.md` com a última versão vista |

### 3.2. Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_RESUMO_ANTES` | Manda por cima da tela: `1` exige o resumo de tarefa grande em todos os bots, também pela API; `programa` deixa a regra só nos bots que programam; `0` desliga |
Sem a variável, vale o que está em Preferências > Ajustes automáticos; de fábrica, todo bot pergunta e mostra o plano antes de um trabalho complexo (F103). Quem chama pela API só recebe perguntas se mandar `"plateia": "pessoa"`.

### 3.3. Rotas

| Rota | Para que serve |
|---|---|
| `POST /api/v1/planos/arvore` | O bot forte monta a árvore de decisões e a primeira rodada de perguntas |
| `POST /api/v1/planos/responder` | Aplica as respostas e devolve a próxima rodada |
| `POST /api/v1/planos/plano` | O bot forte escreve o plano autocontido; com `estagios` ligado, revisa em estágios |
| `POST /api/v1/planos/executar` | Executa o plano pelo bot barato e revisa pelo bot forte |

### 3.4. Arquivos e pastas

| Caminho | Para que serve |
|---|---|
| `especificacoes/<capacidade>/spec.md` | A especificação de hoje |
| `mudancas/<nome>/proposta.md` | Por que e o que muda |
| `mudancas/<nome>/especificacoes/<capacidade>/spec.md` | O delta da mudança |
| `mudancas/<nome>/aprovacao.json` | Quem aprovou e a impressão digital do texto aprovado |
| `mudancas/<nome>/tarefas.md` | Tarefas geradas a partir da mudança aprovada |
| `mudancas/arquivo/<data>-<nome>/` | Mudanças já aplicadas |
| `estado/trilha-d/melhorias.json` | Backlog de melhorias |
| `questionario.json` | Questionário fixo do projeto |
| `_visao.md` | Visão de uma pasta, gerada por leitor só de leitura |
| `ZYLOS.md` | Regras do projeto com versão |
| `.zylos/regras-vistas.json` | Última versão vista das regras |

### 3.5. Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Tarefa grande começa sem resumo | O bot não programa, ou o ajuste está em "Nunca" | Em Preferências > Ajustes automáticos, escolha "Em todos os bots" |
| `zylos-cli spec analisar <NOME>` sai com código 2 | Achado crítico entre spec, tarefas e regras | Corrija o achado crítico e rode de novo |
| Checklist não limpa | Requisito sem obrigação, sem medida, sem caso de erro ou ambíguo | Corrija o texto do requisito e rode de novo |
| Texto mudou depois da aprovação | A especificação foi editada após aprovar | Corrija o texto e aprove de novo |
| Cenário sem teste que passou | Falta teste ou o teste falhou | Rode os testes e confira de novo |
| Plano cita algo que o código não define | Função ausente | Adicione a função ou corrija o plano |
| Código atende só parte do plano | Modelo incompleto | Complete o código ou corrija o plano |
| Código usa `todo!` ou comentário de simulação | Atalho ou simulação | Implemente de verdade |
| Estrutura do código não é a do plano | Arquitetura diferente | Ajuste o código ou o plano |
| Mais de 15 pastas | Limite sem confirmar atingido | Confirme antes de seguir |
| `_visao.md` não foi sobrescrito | Arquivo escrito à mão | Não sobrescreva; edite à mão |
| Dúvida de escopo ou segurança sem resposta | Só uma pessoa responde | Peça a resposta a uma pessoa |

## 4. Nível Sênior: decisões, limites e riscos

### 4.1. Decisões

- Especificar antes de programar evita código que não atende ao pedido.
- A ideia de 3 linhas vem antes de função grande.
- O resumo antes de código vale para tarefa grande.
- A revisão de plano em estágios é opcional e desligada por padrão.
- O plano é autocontido e revisado em estágios quando ligado.
- O bot forte planeja e o bot barato executa.
- A conferência de consistência é só leitura.
- A documentação por pasta usa leitores só de leitura.

### 4.2. Limites

- No máximo 3 dúvidas marcadas.
- No máximo 5 perguntas por rodada.
- No máximo 3 PRs da trilha abertos.
- Só 1 deles com função grande.
- US$ 2 por dia.
- Nunca cofre, permissões, aprovações ou tetos de gasto.
- Mais de 15 pastas pede confirmação.
- Cada pasta custa uma chamada de modelo.
- No máximo 3 revisões limpas de pelo menos 2 famílias de modelo.
- Resposta cortada, vazia ou fora do formato nunca vale como "sem desvio".

### 4.3. Riscos

- Bot que escreve código e teste tende a ajustar o teste ao código.
- Teste mais frouxo pode esconder erro.
- Atalho ou simulação pode passar como implementação.
- Função ausente pode passar sem conferência.
- Modelo incompleto pode atender só parte do plano.
- Arquitetura diferente pode divergir do plano.
- Regra NUNCA pode ser quebrada por requisito ou cenário.
- Texto mudado depois da aprovação invalida a aprovação.
- Pasta não lida pode sumir do relatório se não for registrada.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| D.8 | Ideia em 3 linhas antes de função grande; melhoria grande espera a ideia | `crates/zylos-evolucao/src/melhorias.rs` |
| 38.10 | Resumo simples aprovado antes de qualquer código em tarefa grande | `crates/zylos-agente/src/porte.rs` |
| 45.14 | Questionário fixo de projeto: voz, regras, o que é "pronto", público e o que nunca fazer | `crates/zylos-empresa/src/questionario.rs` |
| 50.6 | Revisão de plano grande em estágios, cada estágio com o recorte certo | `crates/zylos-agente/src/estagios_plano.rs` |
| 50.8 | Relatório de desvio plano × código: função ausente, modelo incompleto, atalho e arquitetura diferente | `crates/zylos-evolucao/src/desvio.rs` |
| 50.12 | Documentação inicial por pasta com leitores só de leitura; mais de 15 pastas pede confirmação | `crates/zylos-documentos/src/doc_pasta.rs` |
| 56.7 | Especificação com mudanças revisáveis, cenários quando/então e aprovação antes do código | `crates/zylos-agente/src/especificacao.rs` |
| 58.11 | Anti-eco quando bots escrevem specs, skills ou testes: pelo menos 2 fontes além do código | `crates/zylos-prs/src/eco.rs` |
| 60.1 | Plano e tarefas a partir da spec aprovada, e retomada | `crates/zylos-agente/src/tarefas_spec.rs` |
| 60.2 | Perguntar antes de adivinhar, com limite: no máximo 3 dúvidas marcadas | `crates/zylos-agente/src/esclarecer.rs` |
| 60.3 | Conferência de consistência entre spec, plano e tarefas, só leitura | `crates/zylos-agente/src/analise_spec.rs` |
| 60.4 | Checklist do texto do requisito antes de aprovar | `crates/zylos-agente/src/checklist_requisito.rs` |
| 60.7 | Regras do projeto com versão; `zylos-cli instrucoes revisar` diz o que mudou | `crates/zylos-agente/src/regras_versao.rs` |

Itens 🟡 têm código pronto, mas ainda sem prova em uso real: D.8, 45.14 e 50.12.

Fim do runbook.

## Ver também

- [Runbook: Autoaprendizado e Evolução do zylos](rb-zylos-evolucao.md)
- [Runbook: checkpoints, voltar atrás, retomar depois de queda, entrega sem duplicar, laço do agente que trava ou promete e não faz (zylos)](rb-zylos-retomada.md)
