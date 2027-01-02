# POP — Validação dos Health Checks do Gateway (Procedimento Operacional Padrão)

**Versão:** 1.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`arquivo/operacao/playbooks/sop-incident-triage.md`](../arquivo/operacao/playbooks/sop-incident-triage.md)
**Runbook Relacionado:** [`runbooks/zylos-gateway.md`](zylos-gateway.md) (o par `.runbook.yaml` deste documento vive na pasta `runbooks/`)
**Público:** a dona do Zylos (que não programa) e o próprio agente zylos, que executa o procedimento
**Tempo Estimado:** 5–10 minutos

---

## Objetivo

Padroniza a checagem de que o gateway do zylos está vivo e respondendo, usando os endpoints de saúde que existem de verdade no código.

---

## Pré-Condições

- [ ] O gateway está rodando nesta máquina (o daemon `zylos-daemon` cuida disso, reiniciando o `zylos-gateway` quando ele cai; monitora `GET /api/v1/health` num intervalo).
- [ ] O endereço do gateway está acessível: por padrão `http://127.0.0.1:3000`.
- [ ] `curl` está disponível (vem com Windows 10/11 e com Git).
- [ ] Se o login estiver ligado (`ZYLOS_AUTH_SECRET` configurado): `/api/v1/health` é rota pública e responde sem token, então não precisa de token para este POP.
- [ ] Nada disso é produção em nuvem: o zylos roda só neste PC, sem plantão, sem Kubernetes e sem avisos externos.

**Regra:** se o gateway não está rodando e o daemon não o trouxe de volta, não siga adiante com os outros passos: primeiro resolva a subida do gateway.

---

## Procedimento

### Passo 1: Conferir a saúde principal (1 min)

```bash
curl -s http://127.0.0.1:3000/api/v1/health
```

**Output esperado:** resposta HTTP 200 com o corpo da rota `GET /api/v1/health` (é a rota que o daemon vigia; se ela responde, o gateway está de pé).

**Se falhar:** o gateway está caído. Verifique se o processo existe e, se não, inicie com `cargo run -p zylos-gateway`. Se o daemon (`apps/zylos-daemon`) está instalado, ele deve reiniciar sozinho; confira o log dele antes de subir o gateway na mão.

### Passo 2: Conferir o teste rápido de "está de pé" (30 s)

```bash
curl -s http://127.0.0.1:3000/ok
```

**Output esperado:** resposta HTTP 200 (a rota `GET /ok` é um ping simples do gateway).

**Se falhar:** se o Passo 1 passou e este falhou, é sinal de rota desmontada — vá para § Rollback (reverter mudanças recentes no roteador).

### Passo 3: Conferir a saúde detalhada (1 min)

```bash
curl -s http://127.0.0.1:3000/health/detalhada
```

**Output esperado:** resposta HTTP 200 com o detalhamento de saúde da rota `GET /health/detalhada` (registrada em `apps/zylos-gateway/src/rotas_abas.rs` junto com o roteador completo).

**Se falhar:** anote a resposta (pode indicar qual subsistema está mal) e siga para o runbook de triagem do problema apontado.

### Passo 4: Conferir se o cockpit está sendo servido (1 min)

```bash
curl -s -o /dev/null -w "%{http_code}" http://127.0.0.1:3000/
```

**Output esperado:** `200` (o gateway serve o cockpit web quando `ZYLOS_COCKPIT_DIR` aponta para o `dist/` compilado pelo Trunk; se devolver outro código, o cockpit não está configurado — o chat e as aprovações não abrem no navegador).

**Se falhar:** confira `ZYLOS_COCKPIT_DIR` e recompile o cockpit com `trunk build` em `apps/zylos-cockpit`. Isso não é falha do health check do gateway: não reverter código por causa deste passo.

### Passo 5: Olhar os logs do gateway (2 min)

Rode de novo o Passo 1 e observe a janela (ou o log) onde o gateway imprime as linhas de `tracing`.

**Output esperado:** nenhum `ERROR` nem `panic` nos segundos depois do pedido; as linhas de acesso mostram status 2xx para as rotas testadas.

**Se falhar:** copie a mensagem de erro completa; ela é o ponto de partida do runbook de triagem, não deste POP.

---

## Validação Pós-Execução

- [ ] `GET /api/v1/health` respondeu 200.
- [ ] `GET /ok` respondeu 200.
- [ ] `GET /health/detalhada` respondeu 200.
- [ ] O cockpit respondeu 200 na raiz (ou a ausência dele é explicada por `ZYLOS_COCKPIT_DIR` vazio).
- [ ] Nenhum `ERROR` ou `panic` no log do gateway durante a validação.

---

## Rollback

**Quando acionar:** se, depois de uma mudança recente no código, algum endpoint de saúde passou a dar erro 500, `panic` ou sumiu (404).

1. Pare o gateway (feche o processo; se o daemon estiver rodando, ele tenta subir de novo — pare o daemon primeiro se for o caso).
2. Reverta as mudanças no roteador do gateway:

```bash
git checkout HEAD -- apps/zylos-gateway/src/lib.rs apps/zylos-gateway/src/rotas_abas.rs
```

3. Recompile e suba de novo:

```bash
cargo build -p zylos-gateway
cargo run -p zylos-gateway
```

4. Rode os Passos 1 a 3 deste POP e confirme que voltam os 200.
5. Nenhuma outra mudança foi feita por este POP (ele só lê), então não há estado para restaurar. Não há notificações para mandar: o sistema é de uso pessoal, a dona é a única pessoa envolvida.

---

## Quando NÃO Usar Este POP

- ❌ O gateway nem sobe (erro na compilação ou no início) → não é checagem de saúde; use o runbook de triagem de falha de inicialização da pasta `runbooks/`.
- ❌ Uma execução de agente travou ou um bot está dando erro → use o painel de execuções do cockpit (`GET /api/v1/execucoes` no gateway) e o runbook de execuções, não este POP.
- ❌ Suspeita de problema de segurança, chave vazada ou dado saindo para fora → use o runbook de segurança (cofre `zylos-vault`, egress `zylos-egress`, auditoria `GET /api/v1/auditoria`).
- ❌ Quer monitorar continuamente → isso já é papel do daemon (`apps/zylos-daemon`), que vigia `GET /api/v1/health` e reinicia o gateway sozinho. Não crie script de monitoramento à parte.
- ❌ Falha durante a execução de um fluxo do editor visual → trate pelo painel de fluxos do cockpit (`GET /fluxos/:id/execucoes`), não por este POP.

---

## Referências

- `apps/zylos-gateway/src/rotas_abas.rs` — registro das rotas (`/api/v1/health`, `/ok`, `/health/detalhada`)
- `apps/zylos-gateway/src/api_auth.rs` — lista de rotas públicas (`rota_publica`, que inclui o health)
- `apps/zylos-daemon` — o serviço que mantém o gateway vivo e monitora `GET /api/v1/health`
- `crates/zylos-documentos` — índice dos documentos e o formato do `.runbook.yaml` (`src/runbook.rs`)


*Documento conforme a skill `pop-author` (versão 1.2, atualizado em 2026-12-15). Próxima revisão: se os endpoints de saúde mudarem ou após qualquer execução que acione o rollback.*

## Ver também

- [PB-Sentry-Integration — Configuração de Error Tracking no Gateway e Cockpit](../playbooks/pb-sentry-integration.md)
