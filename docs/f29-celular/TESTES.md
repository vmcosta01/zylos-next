# TESTES — F29 Celular

**Versão:** 1.0 · **Data:** 2026-12-01 · Regra: teste antes ou junto do código; **mordida** (reverter o conserto e ver o teste ficar vermelho) registrada na coluna Auditoria do TRACKRECORD.

| Tipo | Checklist | Onde |
|---|---|---|
| Caminho feliz | Parear, listar execuções, aprovar pelo celular e a execução seguir; bot toca no celular pelo app e pelo `adb` Wi-Fi; fluxo YAML pelo app | `apps/zylos-gateway/tests/celular.rs`, E2E no emulador (`tests/celular-e2e/`) |
| Validação | Código mal formado, nome vazio/longo, plataforma desconhecida, `hello` com versão errada, ação com argumentos inválidos | unitários `relay_api`, `celular/canal.rs` |
| Erro | PC offline, canal cai no meio da ação (a ferramenta devolve erro, não trava: timeout 15 s), certificado trocado, porta 3918 ocupada | unitários + E2E |
| Permissões | Sem token 401; token revogado 401; rota fora da lista 403 (varre o roteador inteiro); outro tenant 404; leitor não aprova; aparelho de outro tenant não recebe ações | `tests/celular.rs` nos 3 modos (local, `ZYLOS_AUTH_SECRET`, multi-tenant) |
| Governança | Aparelho real pede aprovação; emulador segue o bot; app proibido recusa; Parar recusa em ≤ 1 s; chave local desligada recusa | `mobile.rs` + `celular-e2e` |
| Responsividade | Cockpit no layout de celular a 360×800 e 412×915 sem rolagem horizontal; alvos ≥ 44 px | Playwright sobre o `trunk serve` com viewport de celular (já usado no cockpit) |
| Acessibilidade | Rótulos em todos os botões novos; TalkBack lê as abas (checagem manual registrada) | teste de rótulos no cockpit + nota de auditoria |
| Regressão | Desktop E2E (Windows x64/arm64) continua verde; `mobile.*` com `adb` e `zylos-cli mobile` iguais; rotas atuais do relay compatíveis | CI existente |
| Desempenho | QR→execuções ≤ 10 s; notificação ≤ 5 s; Parar ≤ 1 s; app abre ≤ 2 s; APK ≤ 30 MB | E2E mede e grava em `evals/mobile/medidas.json` |
| Avaliação (conceito 22) | 20 telas rotuladas (acerto de alvo ≥ 95%); 10 tarefas no emulador (rápido x cuidadoso, sucesso, passos, custo); comparação com o Artemis | `evals/mobile/`, job manual/noturno no runner do PC (GhostCLI) |
| Arquitetura | Só os 3 arquivos Kotlin permitidos; nenhum `.ts/.js/.py` novo de sistema | `tests/arquitetura.rs` (já existe para a regra do Rust) |

## Ambientes

- **Nuvem/CI Linux:** gateway, ferramentas, cockpit (unitários e integração).
- **CI com emulador Android:** `ubuntu-latest` com KVM + `reactivecircus/android-emulator-runner` (API 34, x86_64).
- **CI macOS:** build iOS de simulador.
- **PC do Victor (runner `zylos-noturno`):** benchmark com modelos GhostCLI; teste com o celular real quando o Victor ligar (registro manual na auditoria).
