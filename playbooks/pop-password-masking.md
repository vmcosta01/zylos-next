# POP — Mascaramento de Senha no Transcript (Procedimento Operacional Padrão)

**Versão:** 2.0
**Data:** 2026-12-15
**Playbook Relacionado:** `playbooks/pb-approval-gate-setup.md`
**Runbook Relacionado:** `runbooks/rb-zylos-approval.md`
**Público:** a pessoa dona do zylos e o próprio agente zylos, que executa este procedimento no PC dela
**Tempo Estimado:** 10-15 minutos

## Objetivo

Padronizar a conferência de que senhas e credenciais que passam pelo gateway (`127.0.0.1:3000`) são mascaradas antes de serem gravadas em transcript, logs ou trilha de auditoria, e o que fazer quando uma senha aparece em texto puro.

O mascaramento mora no módulo `apps/zylos-gateway/src/password_masking.rs` do gateway. Ele intercepta o conteúdo antes da persistência e substitui o valor dos campos sensíveis por `"********"`. O trabalho complementar de segurança fica em `crates/zylos-agent-shield` (detecção de PII, máscara de credenciais, filtro de saída) e em `crates/zylos-egress` (verificação de PII e segredos antes de enviar algo para fora). A trilha do que aconteceu fica em `crates/zylos-audit-log`.

## Pré-Condições

- [ ] O gateway está no ar: `curl -s http://127.0.0.1:3000/api/v1/health` responde `ok`.
- [ ] Você está sentada nesta máquina (as rotas de decisão do modo local só aceitam conexão do próprio computador; com `ZYLOS_AUTH_SECRET` configurado, use o login normal pelo cockpit).
- [ ] O arquivo `apps/zylos-gateway/src/password_masking.rs` existe nesta cópia do repositório (é dele que vem a lista exata de campos sensíveis).
- [ ] Não há execução do agente rodando no momento da conferência (veja `GET /api/v1/execucoes`).

Se qualquer pré-condição falhar, não comece: suba o gateway primeiro (o daemon `zylos-daemon` cuida disso sozinho) ou espere a execução terminar.

## Procedimento

### Passo 1: Conferir que o gateway está saudável (1 minuto)

```bash
curl -s http://127.0.0.1:3000/api/v1/health
```

**Output esperado:** `ok`

**Se falhar:** não há mascaramento para conferir sem gateway. Verifique o daemon e espere ele reiniciar o `zylos-gateway`, depois repita o passo. Se continuar caindo, vá para § Rollback e corrija a causa antes de continuar.

### Passo 2: Conferir a lista de campos sensíveis no código (2 minutos)

Abra `apps/zylos-gateway/src/password_masking.rs` e procure a lista de nomes de campos considerados sensíveis (nada de executar nada; é só leitura).

**Output esperado:** você encontra a lista de campos (por exemplo, variações de `password`, `token`, `api_key`, `secret`) e a lógica que substitui o valor por `"********"`.

**Se falhar:** o arquivo não existe nesta cópia — então o mascaramento no gateway **não existe ainda** neste computador. Não invente configuração: registre o fato e trate toda saída do agente como potencialmente exposta até o módulo existir. O que existe hoje de garantia é a máscara de credenciais do `crates/zylos-agent-shield` e a verificação de saída do `crates/zylos-egress`.

### Passo 3: Rodar os testes do módulo (3 minutos)

```bash
cargo test -p zylos-gateway password_masking
```

**Output esperado:** linhas `test result: ok` e nenhum teste com falha.

**Se falhar:** algum teste do mascaramento quebrou. Não edite o código sem entender: anote o nome do teste que falhou e use a rota de correção do próprio zylos (`POST /ci/investigar` existe no gateway para investigação de CI) ou deixe o incidente registrado antes de qualquer mudança.

### Passo 4: Conferir a trilha de auditoria (2 minutos)

```bash
curl -s "http://127.0.0.1:3000/api/v1/auditoria" | jq 'length'
```

**Output esperado:** um número maior ou igual a zero. A auditoria registra ação, caminho e status — nunca o corpo do pedido, então nenhuma senha aparece aqui.

**Se falhar:** o banco de auditoria (variável `ZYLOS_AUDITORIA_DB`, senão `~/.zylos/auditoria.db`) não abre. Verifique se a pasta `~/.zylos` existe e tem espaço em disco.

### Passo 5: Se uma senha apareceu em texto puro (5 minutos)

1. Identifique onde apareceu (transcript de conversa, log do gateway ou auditoria). A auditoria não guarda corpo, então o vazamento só pode estar em transcript ou log local.
2. **Troque a credencial comprometida imediatamente** no serviço de origem. Isso é a única ação que realmente resolve.
3. Guarde a credencial nova no cofre do gateway (`GET /api/v1/cofre` lista, `PUT /api/v1/cofre/:nome` grava): o `crates/zylos-vault` cripta com AES-256-GCM e nunca devolve o valor.
4. Se o vazamento veio de uma resposta do agente indo para fora, confira as regras de saída em `POST /hermes/security/egress/rules` (leitura em `GET /hermes/security/egress/rules`).
5. Não há ferramenta de mascaramento retroativo de transcript **ainda**. Se o transcript fica em arquivo local sob `~/.zylos`, apague manualmente a parte afetada depois de anotar o incidente.

**Output esperado:** credencial nova no cofre, incidente anotado, nenhum texto puro novo nos logs seguintes.

**Se falhar:** se não conseguir trocar a credencial, trate a conta como comprometida e desligue o bot que a usava até resolver.

## Validação Pós-Execução

- [ ] `GET /api/v1/health` responde `ok`.
- [ ] Os testes de `password_masking` passam (`cargo test -p zylos-gateway password_masking`).
- [ ] A lista de campos sensíveis em `apps/zylos-gateway/src/password_masking.rs` cobre os campos que você realmente usa (a lista do código é a verdade; este POP não mantém cópia dela).
- [ ] Nenhuma credencial nova em texto puro aparece nos logs do gateway nos minutos seguintes.
- [ ] A credencial trocada (se houve incidente) está no cofre, não em arquivo de configuração solto.
- [ ] O incidente (se houve) está registrado na auditoria (`GET /api/v1/auditoria`).

## Rollback

**Quando acionar:** se uma mudança no mascaramento começar a quebrar o funcionamento do agente (por exemplo, um bot que precisa ler um campo que passou a ser mascarado antes da persistência).

1. Reverta a última alteração no repositório que tocou `apps/zylos-gateway/src/password_masking.rs` (o zylos guarda o histórico no git; `POST /evolucao/desfazer` existe para desfazer melhorias propostas pelo próprio agente).
2. Rode `cargo test -p zylos-gateway password_masking` de novo e confirme `test result: ok`.
3. Reinicie o gateway parando o processo — o `zylos-daemon` sobe de novo e monitora `GET /api/v1/health` automaticamente.
4. Confirme `curl -s http://127.0.0.1:3000/api/v1/health` → `ok`.
5. Registre na auditoria o que foi revertido e por quê.

**Validação pós-rollback:** health `ok`, testes verdes, e o comportamento que quebrou voltou ao normal. Nenhuma notificação externa é necessária: o zylos é de uma pessoa só, e quem decide é você.

## Quando NÃO Usar Este POP

- Decidir ou revogar uma aprovação (o gate HITL) → use `playbooks/pop-approval-decide.md`.
- Configurar os portões de aprovação (nível de decisão, regras "sempre permitir") → use `playbooks/pb-approval-gate-setup.md`.
- Depurar por que uma execução falhou de verdade → é trabalho de runbook, não de POP; veja `runbooks/rb-zylos-approval.md`.
- Verificar segredos antes de envio para fora (egress) → isso é comportamento do `crates/zylos-egress` e das regras em `/hermes/security/egress/rules`, não uma operação manual deste POP.
- Mascaramento retroativo de transcripts antigos → a ferramenta **não existe ainda**; não use este POP como se existisse.

## Ver também

- [SOAR: Detecção e Resposta a Anomalias no Audit Log](../docs/soar/soar-audit-anomaly.md)
- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](soar-guardrail-enforcement.md)
