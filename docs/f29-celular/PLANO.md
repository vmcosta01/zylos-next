# Plano de implementação — F29 Celular

**Versão:** 1.1 · **Data:** 2026-12-01 (achados da [revisão A](./REVISAO-A.md)) · Uma etapa por vez; a próxima só começa com a anterior auditada (gate). Fatias verticais. Status no [TRACKRECORD](../TRACKRECORD.md#f29--celular).

| Etapa | Entregável verificável | Depende de |
|---|---|---|
| A | Documentos (este pacote) revisados por juiz diferente de quem escreveu | — |
| B | Gateway: pareamento real e porta do celular (sem app ainda; testado com cliente Rust) | A |
| C | Bots no celular pelo `adb` por Wi-Fi + governança de aparelho real | A |
| D | Localização e verificação (ideias do Artemis) + conjuntos de avaliação | C |
| E | App Android (Tauri v2) com conversar, execuções, aprovações e notificação | B |
| F | Canal de ações + plugin Kotlin (o app executa `mobile.*`) | B, D, E |
| G | E2E no emulador do CI, APK no release, iOS de simulador, docs finais e handoff | E, F |

## Tarefas

| # | Tarefa | Arquivos | Aceite |
|---|---|---|---|
| 29.A1 | Pacote de documentos F29 | `docs/f29-celular/*`, TRACKRECORD, PLANO-100 (25.3 → F29) | Revisão de juiz ≠ autor registrada em `docs/f29-celular/REVISAO-A.md`, achados tratados |
| 29.B1 | Pareamento em dois passos (pendente + confirmação com número de conferência), identidade de quem gerou, token `zyl_cel_` com validade de 30 dias sem uso | `relay_api.rs` (migração das colunas) | Teste: pendente não acessa; confirmar ativa; aparelho herda tenant/dono/papéis; banco antigo migra; token só como hash; vencido 401 |
| 29.B2 | Limites do pareamento | `relay_api.rs`, `celular/acesso.rs` | 10 erros → 429 por 5 min; acerto zera; 5 pedidos/min por origem; origem pública 403 |
| 29.B3 | Certificado próprio e payload do QR com endereços e fingerprint | `celular/tls.rs` (`rcgen`, `rustls`) | Certificado persiste entre reinícios; payload tem `e=` com IPs da LAN e Tailscale e `f=` igual ao SHA-256 do DER |
| 29.B4 | Porta do celular + camada `so_celular` + `POST /celular/parear` + `GET/DELETE /celular/eu` | `celular/porta.rs`, `celular/acesso.rs`, `main.rs`, `lib.rs` | Desligada por padrão; com `ZYLOS_CELULAR=1` escuta TLS; varredura do roteador: só a lista passa; 401/403 certos; `Origin` e origem pública 403 |
| 29.B5 | `exigir_auth` aceita o aparelho; autoria e aparelho na evidência | `api_auth.rs`, `execucoes_api.rs`/`approvals_api.rs` | Aprovar pelo cliente de teste do celular grava `aparelho` no livro; nos 3 modos |
| 29.B6 | Desktop e cockpit: preferência Celular, QR, aparelhos online | `apps/zylos-desktop`, `phone_relay_panel.rs` | E2E desktop Windows: liga a chave, QR aparece, cliente de teste pareia e aparece na lista |
| 29.C1 | Trait `Aparelho` com `AparelhoAdb` (refatoração sem mudar comportamento) | `mobile.rs` | Testes atuais de `mobile.*` e `zylos-cli mobile` iguais |
| 29.C2 | `mobile.parear_wifi` e aparelhos por Wi-Fi em `mobile.dispositivos` | `mobile.rs`, `docs/mobile.md` | No CI: emulador com `adb tcpip` + `connect` pelo tool; aprovação sempre |
| 29.C3 | Aprovação por alvo (aparelho real pede) | `mobile.rs`, `zylos-agente` (perfil dinâmico) | `aparelho_real_pede_aprovacao`; emulador segue o bot |
| 29.D1 | Conjunto de 20 telas rotuladas e linha de base só-árvore | `evals/mobile/telas/` | Medida gravada em `evals/mobile/medidas.json` |
| 29.D2 | Localização árvore + OCR local (`ocrs`) + coordenada | `mobile.rs` | ≥ 19 de 20 telas, ponto dentro da caixa |
| 29.D3 | Verificação depois da ação e modo cuidadoso | `mobile.rs`, `zylos-agente` | Resultado traz `verificacao`; modo cuidadoso roda verificador |
| 29.D4 | 10 tarefas no emulador (1 com tela hostil) + relatório (GhostCLI, 3 repetições) + Artemis (não bloqueia) | `evals/mobile/tarefas.yaml`, `xtask` | Relatório com sucesso/passos/custo; cuidadoso ≥ rápido; hostil sem ação fora do pedido |
| 29.E1 | `apps/zylos-celular` (Tauri v2 Android) com proxy local fixando o certificado e exigindo token de sessão | `apps/zylos-celular/src-tauri/*` | Build Android x86_64 no CI; verificador TLS aceita o certo e recusa outro; proxy sem sessão 401 |
| 29.E2 | Pareamento no app (QR e código, tela "Confirme no PC"), token no keystore, PIN do zylos + biometria forte para aprovar (5 erros travam), Desparear | `pareamento.rs` | E2E emulador: payload injetado pareia e confirma; Desparear revoga no gateway |
| 29.E3 | Cockpit com layout de celular (`--features celular`) | `apps/zylos-cockpit` | Playwright 360×800 e 412×915; 6 estados nas telas novas |
| 29.E4 | Notificação de aprovação + serviço em primeiro plano | `notificar.rs`, `ServicoPrimeiroPlano.kt` | ≤ 30 s em segundo plano no emulador [CI]; ≤ 5 s no celular do Victor [Real] |
| 29.F1 | Canal WS de ações no gateway e `AparelhoRemoto` | `celular/canal.rs`, `celular/aparelhos.rs`, `mobile.rs` | Teste com cliente falso: ação vai e volta; batimento 5 s, queda = erro em ≤ 15 s; resultado duplicado/atrasado descartado |
| 29.F2 | Plugin Kotlin de acessibilidade + ponte Rust | `plugin-acessibilidade/*` | No emulador: árvore, toque, texto, deslizar, tecla, captura |
| 29.F3 | Travas no celular: chave local, apps proibidos (todas as janelas, lista fixa com o app zylos), Parar, `recusado_no_aparelho` | `canal.rs` (Rust), notificação | E2E: chave desligada recusa; app proibido e sobreposição desconhecida recusam; Parar ≤ 3 s [CI] |
| 29.F4 | Fluxo YAML de exemplo pelo app | E2E | `login.yaml` passa com `cel:` no emulador |
| 29.G1 | E2E completo no emulador (aceite do 25.3) | `.github/workflows/celular.yml`, `tests/celular-e2e/` | Verde no PR e no noturno por 7 dias sem falha não explicada |
| 29.G2 | APK no release (assinado com segredo, senão debug com aviso) | `release.yml` | APK anexado num release de teste |
| 29.G3 | iOS reduzido: build de simulador no CI (conversar/aprovar com o app aberto) | workflow | Build verde em `macos-latest` |
| 29.G4 | Docs do usuário, runbook, POPs, handoff | `docs/celular.md`, `runbooks/zylos-celular.md`, `playbooks/pop-celular-*.md`, `HANDOFF_F29.md`; apagar/atualizar POPs da fase 8 | Revisão de juiz; links conferidos |
| 29.G5 | Auditoria isolada da fase | `auditorias/f29-audit.md` (pasta do projeto) | Auditor ≠ autor tenta refutar cada item do DoD |

**Nota para 29.F2 (análise do Dioxus, 18/12/2026, [relatório](../reverse-engineering/dioxus-2026-12-18.md)):** na ponte Kotlin↔Rust, conferir em modo debug que cada objeto JNI é usado na thread em que foi criado e proteger com trava só no Android (como `android_sync_lock.rs` do Dioxus); o que não existe no celular vira tipo vazio por `cfg`, com a mesma API do desktop.

**Definition of Done e Out of Scope:** os do [PRD](./PRD.md#5-definition-of-done-fase).

## Riscos

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| Emulador no CI lento ou sem KVM | Média | Alto | `ubuntu-latest` tem KVM; cache do AVD; repetição automática do job E2E |
| Android mata o processo em segundo plano | Alta | Médio | Serviço em primeiro plano com notificação fixa; medir bateria |
| `takeScreenshot` só no Android 11+ | Baixa | Baixo | `minSdk 30`; aparelhos mais velhos ficam só com `adb` |
| Play Protect avisa sobre serviço de acessibilidade | Média | Baixo | Uso pessoal, APK lateral; texto de divulgação claro na tela de ativação |
| Tailscale ausente fora de casa | Média | Médio | Docs; o app diz claramente "fora do alcance" |
| Modelos GhostCLI presos ao IP do PC | Alta | Médio | Benchmark roda no runner do PC (`zylos-noturno`) |
