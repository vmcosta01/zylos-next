# POP — Reportar e Corrigir Falso Positivo do Verificador de Egress (Procedimento Operacional Padrão)

**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-egress-rules-management.md`](./pb-egress-rules-management.md)
**Runbook Relacionado:** `runbooks/rb-zylos-egress.md`
**Público:** a dona do sistema (uma pessoa que não programa) e o próprio agente zylos, que executa os passos
**Tempo Estimado:** 10-20 minutos

## 1. Objetivo

Este POP padroniza o que fazer quando o verificador de egress (`crates/zylos-egress`) acusa dado sensível em um texto legítimo — um falso positivo — e o texto é barrado ou avisado sem necessidade.

## 2. Pré-Condições

- [ ] O gateway está de pé: `curl http://127.0.0.1:3000/ok` responde sem erro (ou `curl http://127.0.0.1:3000/api/v1/health` mostra o estado).
- [ ] Você tem em mãos o texto exato que foi barrado (copiado antes de tentar de novo).
- [ ] Você conferiu, de olho, que o texto realmente NÃO tem dado sensível (e-mail, telefone, CPF, CNPJ, cartão, chave de API, senha ou dado de saúde não é falso positivo — é defesa funcionando).
- [ ] Você está na pasta do repositório (os passos de código e de teste rodam aí).

**Regra:** se o texto de fato contém dado sensível real, pare. NÃO é falso positivo; use o procedimento de bloqueio normal (`soar-egress-block-response.md`).

## 3. Procedimento

**Nota importante sobre rotas:** a documentação do crate (`crates/zylos-egress/src/lib.rs`) menciona rotas como `/api/v1/egress/check` e `/api/v1/egress/rules`, mas elas NÃO aparecem na lista de rotas registradas do gateway. Trate-as como **não confirmadas**: teste com `curl` e, se o gateway responder 404, considere que a rota não existe ainda e valide pela suíte de testes do crate (Passo 5) e pelo relatório do agente.

### Passo 1: Confirmar o falso positivo (2 minutos)
Peça ao agente zylos que rode a checagem do crate sobre o texto copiado (o agente pode fazer um teste rápido com `zylos-egress`), ou experimente a rota documentada:

```bash
curl -X POST http://127.0.0.1:3000/api/v1/egress/check -H "Content-Type: application/json" -d "{\"text\": \"<texto copiado aqui>\"}"
```

**Output esperado:** um JSON com `"passed": false` e uma lista `findings` com ao menos um item. Se vier 404, a rota não existe ainda no gateway: pule para a validação por testes (Passo 5) e use o relatório do agente como confirmação do finding.

**Se falhar:** confira se o gateway está no ar (pré-condição 1). Se a rota não existe, siga com a classificação pelo texto do finding que o agente relatar.

### Passo 2: Anotar os campos do finding (2 minutos)
Do `SensitiveFinding` (tipo definido em `crates/zylos-egress/src/schema.rs`), anote:

- `category` (`email`, `phone`, `credit_card`, `brazilian_tax_id`, `secret`, `health_data`, `financial_account`, `ip_address`, `custom`)
- `rule_name` (o nome da regra que casou)
- `confidence` (número entre 0 e 1)
- o trecho em `redacted_text` (nunca o texto puro)

**Output esperado:** uma linha do tipo `category=credit_card, rule_name=luhn_card, confidence=0.9`.

**Se falhar:** se o resultado vier sem `findings`, repita com o texto exato que causou o bloqueio.

### Passo 3: Classificar a causa (2 minutos)
Compare com o que o código faz hoje:

- **Cartão que passa no Luhn mas não é cartão:** o `checker.rs` valida Luhn; números longos de outro tipo podem casar. (Alta.)
- **CPF/CNPJ com dígito válido por coincidência:** o `checker.rs` valida dígitos verificadores; ainda pode coincidir. (Alta.)
- **Regra customizada com regex larga:** uma regra sua criada pela API de regras está pegando mais do que devia. (Alta.)
- **Segredo em texto documentado:** o `varredura.rs` detecta chaves de API conhecidas e senhas anunciadas ("senha: ..."); se o texto cita o FORMATO de uma chave (não a chave), é falso positivo. (Média.)
- **Palavra de saúde genérica:** o detector de `health_data` usa palavras-chave; termos técnicos podem coincidir. (Baixa.)

**Output esperado:** uma causa escolhida na lista acima.

### Passo 4: Corrigir regra customizada, se for o caso (3 minutos)
Regras customizadas são gerenciadas pela API de regras documentada no crate. Como não há confirmação de que a rota está registrada no gateway, prefira pedir ao agente que ajuste a regra onde ela é carregada; se a rota responder, use:

```bash
curl -X DELETE http://127.0.0.1:3000/api/v1/egress/rules/<id_da_regra>
curl -X POST http://127.0.0.1:3000/api/v1/egress/rules -H "Content-Type: application/json" -d "{\"id\": \"<id>\", \"name\": \"<nome>\", \"pattern\": \"\\\\b<regex mais estreita>\\\\b\", \"category\": \"custom\", \"blocks\": true, \"enabled\": true}"
```

**Output esperado:** resposta de sucesso nas duas chamadas; `curl http://127.0.0.1:3000/api/v1/egress/rules` mostra a regra nova. Se der 404, a rota não existe ainda: peça ao agente para corrigir o arquivo/fonte onde a regra customizada vive e siga para o Passo 5.

**Se falhar:** confira se a regex está com as barras dobradas corretas no JSON (`\\b` no JSON vira `\b` na regex). Em caso de dúvida, remova a regra e siga sem ela.

**Nota:** não existe ainda um comando de CLI para editar regras de egress, e não há confirmação de rota PATCH — a correção é apagar e criar de novo (ou editar a fonte com o agente).

### Passo 5: Corrigir pattern built-in, se for o caso (5-10 minutos)
Se o falso positivo vem de um pattern compilado no código (`crates/zylos-egress/src/checker.rs` ou `crates/zylos-egress/src/varredura.rs`), a correção é mudar o código — não há configuração para isso:

1. Peça ao agente: ajustar o pattern no arquivo apontado no Passo 3 para o caso anotado no Passo 2 (por exemplo, exigir separadores no cartão).
2. Rode os testes do crate: `cargo test -p zylos-egress`.
3. Recompile e reinicie o gateway pelo jeito que você já usa (`zylos-start.sh`, ou deixe o daemon `apps/zylos-daemon` reiniciar sozinho quando o processo cai).

**Output esperado:** `cargo test -p zylos-egress` termina com `test result: ok`, e `curl http://127.0.0.1:3000/ok` volta a responder.

**Se falhar:** se algum teste quebrar, volte o arquivo (`git checkout -- crates/zylos-egress/src/checker.rs`) e registre o caso para revisão (ver § Quando NÃO Usar).

### Passo 6: Validar a correção (1 minuto)
Repita a checagem do Passo 1 (rota, se ela existir, ou novo teste com o agente sobre o mesmo texto).

**Output esperado:** `"passed": true` e `findings` vazio para o texto legítimo.

**Se falhar:** a correção não pegou — confira se o gateway foi reiniciado (caso de código) ou se a regra nova está habilitada (caso de API) e repita o passo.

### Passo 7: Provar que a defesa continua funcionando (2 minutos)
Cheque um texto que DEVE ser detectado, com dado sensível real (mesma via do Passo 1):

```bash
curl -X POST http://127.0.0.1:3000/api/v1/egress/check -H "Content-Type: application/json" -d "{\"text\": \"meu email é teste@exemplo.com\"}"
```

**Output esperado:** `"passed": false` com um finding de `category=email`. Se passar sem findings, a correção foi agressiva demais — vá para § Rollback.

## 4. Validação Pós-Execução

- [ ] O texto legítimo passa na checagem (rota do Passo 1 ou teste com o agente).
- [ ] Um texto com dado sensível real continua barrado (Passo 7).
- [ ] `cargo test -p zylos-egress` verde (se houve mudança de código).
- [ ] Nenhuma aprovação nova pendente em `/aprovacoes` causada pelo texto corrigido.
- [ ] O caso ficou registrado pelo agente no repositório de conhecimento (`crates/zylos-evolucao`, camada de memória).

## 5. Rollback

**Quando acionar:** se depois da correção um texto com dado sensível REAL passou sem detecção (falso negativo), ou o gateway parou de subir após mudança de código.

Passos:

1. Reverter regra customizada: apague a regra nova (`DELETE /api/v1/egress/rules/<id>`, se a rota existir) e recrie a antiga pelo comando do Passo 4, com o pattern original.
2. Reverter código: na pasta do repositório, `git checkout -- crates/zylos-egress/src/checker.rs` (ou o arquivo alterado) e recompile.
3. Reiniciar o gateway (`zylos-start.sh`, ou deixe o daemon reiniciar).
4. Validar: repita o Passo 1 — o texto deve voltar a ser barrado como antes.
5. Se um dado sensível real chegou a sair da máquina, confira os recibos encadeados (`crates/zylos-egress/src/recibo.rs`, log JSONL do livro) para saber o destino. Para trocar o valor de uma credencial no cofre, use a rota `PUT /cofre/:nome` do gateway — não existe ainda subcomando de CLI para o cofre.

Validação pós-rollback: o texto legítimo volta a ser barrado (defesa restaurada) e `/ok` responde.

Notificação: não existe equipe; a notificação é para você mesma — o caso volta como proposta na fila de evolução (`/evolucao/propostas`) quando o agente registrar.

## 6. Quando NÃO Usar Este POP

- O texto contém dado sensível REAL (e-mail, CPF, chave, senha de verdade) → use o fluxo de bloqueio e aprovação normal; veja `soar-egress-block-response.md`.
- Você quer cadastrar ou revisar regras de egress de forma geral (não um falso positivo específico) → use `pb-egress-rules-management.md`.
- O texto foi barrado por injeção de instruções (o detector `injecao.rs` achou ordens escondidas em conteúdo de rede) → isso é o módulo agindo corretamente; não é falso positivo de PII.
- O problema é erro de comando, configuração ou o gateway não sobe → use o runbook `runbooks/rb-zylos-egress.md` e, para diagnóstico geral, `zylos doutor` / `zylos diagnostico`.

## Ver também

- [SOAR: Egress Block Response](../docs/soar/soar-egress-block-response.md)
- [POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)](pop-evidencias-verificacao-independente.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](soar-guardrail-enforcement.md)
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../runbooks/rb-zylos-governanca-agente.md)
