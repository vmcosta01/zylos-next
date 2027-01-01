# SOAR: Resposta a violação de controle do computador

**Data:** 2026-12-15
**Gatilho:** Controle não autorizado detectado numa sessão de computer view (usuário desconhecido assume o controle, o agente opera fora da concessão de controle, ou aparece ação suspeita durante o controle humano)
**Severidade:** Critical (risco de comprometimento do desktop da pessoa, que é o mesmo computador onde roda o gateway)
**Remediação automática:** Parcial (revoga a concessão e pausa a sessão; não desfaz o que já foi executado)

## Detecção

Sinais de violação no computer view (`crates/zylos-computer-view`):

1. **Concessão (`ControlLease`) por usuário desconhecido:** o dono do lease não é a pessoa que usa o cockpit.
2. **Ação durante controle humano sem lease ativo:** o agente opera no desktop com `state == "user_control"` mas sem lease válido (`ControlLease::is_expired()` é público no `schema.rs`).
3. **Lease além do teto:** o código fixa `MAX_LEASE_MINUTES = 8 * 60` (8 horas); qualquer lease maior é suspeito. O próprio gerenciador expira leases com `ComputerSessionManager::expire_leases()`.
4. **Vários take-controls em curto período:** mais de 3 `take_control` na mesma sessão em menos de 5 minutos (disputa ou automação fora do combinado).
5. **Screenshot com conteúdo sensível:** a captura (`ComputerSessionManager::capture_screenshot`) pode ser passada pelo detector de PII do `crates/zylos-egress`.

### Como detectar (com o código que existe)

O `ComputerSessionManager` guarda tudo em memória (`DashMap`). A checagem é periódica, chamando os métodos públicos:

```rust
for session in manager.list_active_sessions() {
if let Some(lease) = &session.control_lease {
if lease.is_expired() && session.state == SessionState::parse("user_control") {
// registrar e conter
}
}
}
```

Não existe ainda um detector automático embutido no crate nem uma rota de listagem REST dessas sessões; o transporte de tela no gateway é a rota `/ws/computer-view/:session_id` (WebSocket). As variáveis `ZYLOS_COMPUTER_VIEW_CAPTURE`, `ZYLOS_COMPUTER_VIEW_CAPTURE_MS`, `ZYLOS_COMPUTER_VIEW_INPUT` e `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT` configuram captura, entrada e limite de sessões.

## Contenção

1. **Revogar a concessão imediatamente:**
```rust
manager.release_control(session_id)?;
```
2. **Pausar a sessão** para impedir novas ações:
```rust
manager.update_state(session_id, SessionState::parse("paused"))?;
```
3. **Capturar screenshot forense** do estado atual do desktop:
```rust
let screenshot = manager.capture_screenshot(session_id)?;
```
Em ambiente sem display ou sem permissão a captura retorna `Err(ErroCaptura::...)` — nunca uma imagem falsa. Guarde o PNG junto ao caso no `crates/zylos-regressao` (a execução que deu errado vira caso de regressão hermético).
4. **Registrar evidência:** a gravação é feita por dentro, pela API do `crates/zylos-evidence-ledger` (registro append-only, Ed25519 + raiz de Merkle). Não existe ainda rota REST de escrita de evidência; as rotas `/evidence/entries` e `/evidence/entries/:id/prova` servem só para consulta, e `/evidence/verificar` confere a cadeia depois.
5. **Publicar o evento** `ComputerControlBreach { session_id, bot_id, user_id, breach_type }` no EventBus de `crates/zylos-live-comm` (o cockpit acompanha pelas rotas `/eventos/painel` e `/soar/events`).

## Investigação

Para UMA pessoa que não programa, com o agente zylos executando os passos:

1. **Ver o rastro da execução:** quem pediu o take-control e quando, pela rota `/execucoes/:id/rastro` (e, se configurado, `/execucoes/:id/rastro/otlp`).
2. **Ver o que foi feito durante a violação:** capturas quadro a quadro pela rota `/execucoes/:id/quadros` (e `/execucoes/:id/quadros/:arquivo` para cada imagem).
3. **Ver o histórico:** `/execucoes/:id/eventos` e a auditoria geral em `/auditoria`.
4. **Classificar a causa:**
- **Credencial comprometida:** token do cockpit vazado → trocar `ZYLOS_AUTH_SECRET` e reautenticar (`/auth/login`).
- **Bug de autorização:** lease concedido sem conferir quem pediu → corrigir `take_control` em `crates/zylos-computer-view/src/session.rs` e virar teste em `crates/zylos-regressao`.
- **Ação da própria pessoa sem lembrar:** lease sem release → ajustar o hábito; o `expire_leases` já corta no teto de 8 h.

## Remediação

### Automática

- Lease revogado e sessão pausada (`release_control` + `update_state`).
- Screenshot forense capturado e arquivado.
- Entrada gravada no livro de evidências (via `crates/zylos-evidence-ledger`) e evento no EventBus.

### Manual (após a investigação)

1. **Se credencial comprometida:** trocar os segredos de auth e deslogar as sessões (`/auth/logout`, `/auth/refresh`). Chaves ficam no `crates/zylos-vault` (AES-256-GCM) ou no cofre do sistema do desktop.
2. **Se bug de autorização:** corrigir `take_control`, virar caso de regressão em `crates/zylos-regressao` e abrir a correção pelo laço de PRs (`zylos-cli prs`, rotas `/prs/rodar`).
3. **Se uso legítimo esquecido:** nada a bloquear; confiar no `expire_leases` e reduzir o lease padrão se quiser.

Não existe ainda rate limiting por rota de take-control nem bloqueio de IP no gateway; se precisar, escreva o gancho em `crates/zylos-ganchos` em vez de inventar rota nova.

## Recuperação

1. Causa resolvida, despausar a sessão:
```rust
manager.update_state(session_id, SessionState::parse("active"))?;
```
2. Confirmar que o agente voltou a operar normal (uma execução de teste pelo cockpit).
3. Observar por 24 h se o sinal volta (`/execucoes` e `/soar/events`).
4. Atualizar as regras de detecção deste documento se houver causa nova.

## Pós-incidente

| Item | Ação |
|------|------|
| Documentação | Atualizar `runbooks/rb-zylos-computer-view.md` e este documento; o par `.runbook.yaml` deste documento ainda não existe e deve ser criado seguindo `docs/soar/runbook-schema.yaml` e o formato de `crates/zylos-documentos/src/runbook.rs` |
| Auth | Conferir a checagem de quem pede o take-control em `crates/zylos-computer-view/src/session.rs` |
| Regressão | Virar o caso em `crates/zylos-regressao` |
| Evidência | Conferir a cadeia em `/evidence/verificar` |
| Índice | `cargo xtask indice` e `cargo xtask links` para o documento novo/atualizado |

## POPs ligados

- `playbooks/pop-computer-control-emergency.md` — procedimento legítimo de take/release control.

## Runbooks ligados

- `runbooks/rb-zylos-computer-view.md` — diagnóstico e acompanhamento de sessões de computer view.
- O par `.runbook.yaml` deste documento não existe ainda; quando for criado em `docs/soar/runbooks/`, deve seguir o formato de `crates/zylos-documentos/src/runbook.rs` e o esquema de `docs/soar/runbook-schema.yaml`, com comandos só os que existem neste documento.

## Métricas

| Métrica | Alvo | Limite de alerta |
|---------|------|------------------|
| Tempo até detectar | <1 min | >5 min |
| Tempo até conter | <30 s | >2 min |
| Violações em 30 dias | 0 | Qualquer ocorrência pede investigação |
| Falsos positivos | <5% | >20% (regras agressivas demais) |
| Tempo até resolver | <1 h | >4 h |

Não existe ainda dashboard de métricas dedicado a computer view; os números saem de `/evidence/stats`, `/execucoes` e do bloco de assinaturas de falha em `/custos` (`crates/zylos-agente/src/assinaturas.rs`).

## Kill switch

A automação SOAR para de imediato desligando o laço que executa o playbook. Não existe ainda um subcomando `zylos soar halt` na CLI; enquanto isso não existe, o corte é cancelar a execução pela rota `/execucoes/:id/cancelar` (ou `zylos-cli` com o subcomando de cancelamento) e, em último caso, parar o serviço com `scripts/zylos-stop.sh`.

## Componentes

- `crates/zylos-computer-view/src/lib.rs`
- `crates/zylos-computer-view/src/schema.rs`
- `crates/zylos-computer-view/src/session.rs`
- `crates/zylos-computer-view/src/rfb.rs`
- `crates/zylos-evidence-ledger`
- `crates/zylos-live-comm`
- `crates/zylos-regressao`
- `crates/zylos-egress`
- `crates/zylos-ganchos`
- Rota do gateway: `/ws/computer-view/:session_id`
- Variáveis: `ZYLOS_COMPUTER_VIEW_CAPTURE`, `ZYLOS_COMPUTER_VIEW_CAPTURE_MS`, `ZYLOS_COMPUTER_VIEW_INPUT`, `ZYLOS_COMPUTER_VIEW_SESSOES_POR_TENANT`Arquivo final corrigido: a única pendência apontada pelo revisor foi resolvida — a linha de Documentação do Pós-incidente agora cita `crates/zylos-documentos/src/runbook.rs` (antes citava `runbook.yaml`). O resto do documento permanece inalterado.

## Ver também

- [POP — Controle Emergencial de Computer View (Procedimento Operacional Padrão)](../../playbooks/pop-computer-control-emergency.md)
- [POP — Parada de Emergência e Desligamento do Controle do Computador (Desktop, F19.G) (Procedimento Operacional Padrão)](../../playbooks/pop-desktop-controle-computador-emergencia.md)
- [RB-zylos-desktop-app: App Desktop Tauri v2 (F19)](../../runbooks/rb-zylos-desktop-app.md)
