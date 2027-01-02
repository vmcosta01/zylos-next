# Runbook: CI & Release — build, testes e release do zylos-next

**Versão:** 2.1
**Data:** 15 de dezembro de 2026
**Escopo:** Como o código de hoje é construído, testado e lançado — na máquina de UMA pessoa (Windows), sem equipe, sem nuvem, sem Kubernetes. O próprio agente zylos também segue este documento quando executa o procedimento sozinho.
**Gatilho:** mudanças prontas para conferir, tag de release, falha do CI ou do noturno, atualização do cockpit WASM.
**Playbook pai:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (manifesto) e `arquivo/operacao/playbooks/deploy-release.md`. **SOAR:** não existe ainda um workflow SOAR dedicado a CI/release.

---

## 1. Visão Geral

O zylos-next é um workspace Rust com apps (`zylos-cli`, `zylos-gateway`, `zylos-daemon`, `zylos-cockpit`) e dezenas de crates. Não há deploy em nuvem: o gateway roda em `127.0.0.1:3000` no PC da pessoa, supervisionado pelo `zylos-daemon`. "Release" aqui significa: tudo verde no CI do repositório público (GitHub Actions), binários e o WASM do cockpit construídos, e a instalação local atualizada pelo `zylos-cli servico`.

Componentes reais:

  - `apps/zylos-gateway` — o serviço; saúde em `GET /api/v1/health`.
  - `apps/zylos-cli` — terminal (`zylos ...`); gerencia o serviço pelo subcomando `servico`.
  - `apps/zylos-cockpit` — frontend Leptos WASM, compilado pelo Trunk (`Trunk.toml`, saída em `dist/`).
  - `.github/workflows/ci.yml` — CI de cada PR/push.
  - `.github/workflows/release.yml` — release por tag.
  - `.github/workflows/noturno.yml` — execução noturna (avaliadores, provas, caçador).
  - Outros workflows: `revisao.yml`, `deploy-preview.yml`, `deploy-prod.yml`, `segredos.yml`, `delegar.yml`, `bench-*.yml`, `desktop-e2e.yml`, `mobile-android.yml`, `integrations-sandbox.yml`, `ghostcli-mcp.yml`.
  - `scripts/verificar-gate.sh` — gate local antes de empurrar.
  - `scripts/zylos-start.sh` / `zylos-stop.sh` — sobe e para a instalação local.
  - `xtask` — tarefas do repositório (índice, links, provas, manifesto etc.).

---

## 2. Nível Sênior — decisões e limites do desenho

  - **O que existe e o que não existe.** Não existe staging, produção em nuvem, Kubernetes, Helm, Docker Hub, crates.io publish, npm publish, Slack, PagerDuty ou plantão. O documento antigo que falava disso está errado; descarte. `deploy-prod.yml` e `deploy-preview.yml` existem como workflows, mas não há cluster nem servidor corporativo por trás — o alvo final é a máquina local.
  - **A barreira antes do merge é o gate.** `scripts/verificar-gate.sh` concentra as checagens locais; rodar tudo pelo CI depois só move o custo. Decisão rejeitada: confiar só no CI — o retorno é lento e a pessoa não programa, então erro longe dela é erro que ninguém explica.
  - **XTask como guarda-chuva.** As checagens de consistência (índice, links, manifesto, provas formais em `crates/zylos-provado/provas/`, casos herméticos, travas, anéis, quarentena) vivem no `xtask`, não em scripts soltos. O job noturno `anneal` confere as provas no Linux.
  - **WASM do cockpit é caminho crítico.** O `Trunk.toml` roda `rustup target add wasm32-unknown-unknown` no `pre_build`; o peso é medido por `cargo xtask wasm-peso`. Hooks `post_build` com comando do Windows quebravam o CI no Linux — não volte a esse desenho.
  - **Segurança do release.** Skills, plugins e o piso de segurança são assinados (Ed25519) pelo `zylos-assinatura`; o CI de `segredos.yml` vigia segredos. Nada de chaves ou caminhos pessoais no repositório público — o relatório de problema (`zylos-cli problema`) já sai limpo.

---

## 3. Nível Pleno — comandos, variáveis e checagens

Variáveis de ambiente que aparecem neste fluxo:

| Variável | Para quê |
|---|---|
| `ZYLOS_GATEWAY_URL` | Endereço do gateway (padrão: `http://localhost:3000`) |
| `ZYLOS_TOKEN` | Token quando o gateway tem `ZYLOS_AUTH_SECRET` |
| `ZYLOS_LISTEN` | Onde o gateway escuta (usado pelos testes) |
| `ZYLOS_DADOS` | Pasta de dados (padrão `~/.zylos` ou `%USERPROFILE%\.zylos`) |
| `ZYLOS_NAV_*` | Variáveis do teste de navegador do cockpit (`ZYLOS_NAV_DIST`, `ZYLOS_NAV_GATEWAY`, `ZYLOS_NAV_SAIDA`, `ZYLOS_NAV_ABAS`, `ZYLOS_NAV_AXE`) |

Checklist operacional:

  1. Gate local: `bash scripts/verificar-gate.sh` — sai 0 e não mostra falha nenhuma.
  2. Testes: `cargo test --workspace` — todos verdes.
  3. Checagens do repositório: `cargo test -p xtask` (inclui `cargo xtask links` e `cargo xtask indice`).
  4. Cockpit: dentro de `apps/zylos-cockpit`, `trunk build --release` — cria `dist/`.
  5. Provas formais: `cargo xtask provas` — especificações e provas batendo.
  6. Manifesto/deriva: `cargo xtask manifesto` e `cargo xtask deriva` — sem deriva apontada.

Problemas comuns:

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `trunk build` falha no alvo wasm | alvo não instalado | rode de novo (o hook `pre_build` faz `rustup target add wasm32-unknown-unknown`) |
| teste de navegador sem axe | `ZYLOS_NAV_AXE` não apontada | aponte o `axe.min.js` ou use `ZYLOS_NAV_SEM_AXE=1` |
| gateway não responde | serviço parado | `zylos-cli servico estado` e, se preciso, `zylos-cli servico iniciar` |
| links quebrados no índice | documento movido | corrija o caminho e rode `cargo xtask links` |

---

## 4. Nível Júnior — passo a passo

Cada passo diz: o que fazer, o comando e o que se espera ver.

### Passo 1 — Conferir que a máquina está sã

  - **Entrada:** nada.
  - **Ação:** rode `zylos-cli doutor`.
  - **Saída esperada:** o diagnóstico dos executores de código e dos bancos do zylos, sem problema apontado. Se apontar banco defeituoso, feche o zylos e rode `zylos-cli doutor --curar` (guarda o original e conserta a cópia).
  - **Porta (gate):** se o diagnóstico não está limpo, PARE aqui. Não siga para build nem release.

### Passo 2 — Gate antes de empurrar

  - **Entrada:** suas mudanças salvas no repositório.
  - **Ação:** rode `bash scripts/verificar-gate.sh`.
  - **Saída esperada:** fim sem erro (código 0). Qualquer vermelho: volte ao passo 1 depois de corrigir.

### Passo 3 — Build completo

  - **Entrada:** gate verde.
  - **Ação:** rode `cargo build --release` na raiz; depois, em `apps/zylos-cockpit`, rode `trunk build --release`.
  - **Saída esperada:** binários em `target/release/` (entre eles `zylos-gateway` e `zylos-cli`) e o site em `apps/zylos-cockpit/dist/`. Anote o peso do WASM com `cargo xtask wasm-peso` se o release importa.

### Passo 4 — Subir e validar a instalação local

  - **Entrada:** binários novos construídos.
  - **Ação:** reinicie com `zylos-cli servico iniciar` (ou `scripts/zylos-start.sh`). Confirme a saúde: `curl http://127.0.0.1:3000/api/v1/health`.
  - **Saída esperada:** resposta de saúde do gateway sem erro. No terminal, `zylos-cli status` mostra o gateway vivo.

### Passo 5 — CI do repositório

  - **Entrada:** mudanças empurradas (o CI roda sozinho em `ci.yml`).
  - **Ação:** abra a aba Actions no GitHub e acompanhe até terminar.
  - **Saída esperada:** `ci.yml` verde. Se caiu só no Linux (por exemplo no build WASM), releia o item de hooks do Trunk no nível Sênior antes de tentar "consertar" com script de Windows.
  - **Porta (gate):** CI vermelho bloqueia o merge. Só siga com verde ou com a falha entendida e registrada como caso de regressão (`zylos-cli portao` repete os casos gravados sem rede e sem custo).

### Passo 6 — Noturno e provas

  - **Entrada:** dia fechado com execuções do agente.
  - **Ação:** deixe o `noturno.yml` rodar (avaliadores nomeados e provas). Depois confira localmente com `cargo xtask provas` e veja o que falhou com `zylos-cli portao`.
  - **Saída esperada:** provas conferidas e falhas repetidas viradas em casos herméticos (`zylos-cli evolucao minerar`).

### Passo 7 — Marcar release

  - **Entrada:** CI e noturno verdes, cockpit construído.
  - **Ação:** crie a tag (`git tag vX.Y.Z && git push origin vX.Y.Z`). O `release.yml` roda com a tag.
  - **Saída esperada:** workflow de release termina verde e publica os artefatos no GitHub Releases do repositório.

### Passo 8 — Fechamento e índice

  - **Ação:** rode `cargo xtask indice` e `cargo xtask links` para que este runbook e o par `.runbook.yaml` entrem no índice (o par `.md` ↔ `.runbook.yaml` segue o formato obrigatório definido em `crates/zylos-documentos/src/runbook.rs`; não invente campos fora dele).
  - **Saída esperada:** índice atualizado sem link quebrado.

### Regra de escala

Não existe plantão nem escalação para ninguém. Se um passo trava duas vezes seguidas: pare, registre o problema com `zylos-cli problema` (relatório sem dados pessoais) e deixe o laço de evolução propor a correção (`zylos-cli evolucao melhorias` / `zylos-cli evolucao propostas`).

---

## 5. Critério de validação final

  - [ ] `scripts/verificar-gate.sh` termina sem erro.
  - [ ] `cargo test --workspace` e `cargo test -p xtask` verdes.
  - [ ] `cargo xtask provas` e `cargo xtask manifesto` sem apontamento.
  - [ ] `trunk build --release` criou `apps/zylos-cockpit/dist/`.
  - [ ] `GET /api/v1/health` responde no gateway local.
  - [ ] Workflows `ci.yml` (e `release.yml`, se houve tag) verdes no GitHub.

---

## 6. Referências Cruzadas

  - Manifesto pai: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` (índice das famílias de documentos).
  - Playbook pai: `arquivo/operacao/playbooks/deploy-release.md`.
  - Runbooks irmãos: [runbooks/zylos-cli.md](zylos-cli.md), [runbooks/rb-zylos-checagens-ci.md](rb-zylos-checagens-ci.md), [arquivo/operacao/runbooks/rb-cockpit-release.md](../arquivo/operacao/runbooks/rb-cockpit-release.md), [runbooks/rb-zylos-evolucao.md](rb-zylos-evolucao.md).
  - Formato do par de runbook: `crates/zylos-documentos/src/runbook.rs` (campos obrigatórios do `.runbook.yaml`).
  - Código citado: `apps/zylos-gateway`, `apps/zylos-cli/src/doutor.rs`, `apps/zylos-cli/src/servico.rs`, `apps/zylos-cockpit/Trunk.toml`, `apps/zylos-cockpit/navegador/` (teste de navegador), `xtask`.
  - Workflows: `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/workflows/noturno.yml`, `.github/workflows/segredos.yml`.
  - Scripts: `scripts/verificar-gate.sh`, `scripts/zylos-start.sh`, `scripts/zylos-stop.sh`.

## Complemento de 2026-12-25: versão, assinatura e instaladores

### Como usar (passo a passo simples)

1. Abra o app de desktop. Ele procura uma versão nova 30 segundos depois de abrir e a cada 6 horas.
2. Se houver versão nova, o app baixa em segundo plano e avisa por notificação e na bandeja.
7. Em Preferências, escolha "Reiniciar agora" para instalar a versão nova.
4. Se não escolher, a versão nova entra sozinha quando o app fechar.
5. No Windows, o instalador é por usuário e não pede administrador.
6. No Windows, o instalador mostra o idioma do sistema, pt-BR ou inglês.
7. No Windows, o instalador oferece atalho no menu Iniciar e opção de atalho na área de trabalho.
8. No Linux, instale o pacote `.deb` e deixe o gerenciador de pacotes atualizar.
9. No Linux, o atualizador dentro do app fica desligado.
10. Em desenvolvimento, o atualizador também fica desligado.
11. Para testar outro endereço de atualização, defina `ZYLOS_ATUALIZACAO_URL`.
12. Para conferir o gateway, rode `zylos-cli servico estado`.
13. Para conferir a saúde do gateway, rode `curl http://127.0.0.1:3000/api/v1/health`.

### Comandos, variáveis e falhas

| Comando ou variável | Para quê |
|---|---|
| `zylos-cli servico estado` | Mostra se o serviço está instalado e rodando, e como está o gateway |
| `curl http://127.0.0.1:3000/api/v1/health` | Confere a saúde do gateway |
| `ZYLOS_ATUALIZACAO_URL` | Troca o endereço de atualização e liga o atualizador mesmo em desenvolvimento ou no `.deb` |
| `TAURI_SIGNING_PRIVATE_KEY` | Segredo da chave privada de assinatura dos pacotes |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| O app não avisa versão nova | O atualizador está desligado | Confira se não está em desenvolvimento nem no `.deb` |
| O app não avisa versão nova | O endereço de atualização está errado | Confira `ZYLOS_ATUALIZACAO_URL` |
| O pacote não é aceito | A assinatura não bate com a chave pública | Não instale; confira o pacote e a chave pública no `tauri.conf.json` |
| O gateway novo não sobe | A versão nova não ficou pronta | O backup volta para o lugar e o erro diz qual versão rodava antes |
| O mesmo pedido roda duas vezes | O pedido não usou a mesma chave | Use a mesma `Idempotency-Key` no pedido repetido |
| O pedido repetido é recusado com 422 | A mesma chave veio com outro corpo | Repita o pedido com o mesmo corpo |
| O pedido repetido é recusado com 409 | O primeiro pedido ainda está rodando | Espere o primeiro terminar e repita |

### Limites e riscos

- O atualizador só roda no app de desktop instalado.
- No Linux instalado pelo `.deb`, quem atualiza é o gerenciador de pacotes.
- A chave pública fica no `tauri.conf.json`.
- A chave privada fica no segredo `TAURI_SIGNING_PRIVATE_KEY`.
- O plugin recusa qualquer pacote que não bata com a chave pública.
- O canal estável lê o `latest.json` do último release.
- O canal beta lê o `latest.json` do release fixo `canal-beta`.
- O `release.yml` atualiza o `canal-beta` em toda tag.
- Antes da primeira partida de uma versão nova, os bancos são copiados para `<dados>/backups/antes-de-<versão>-<unix>/`.
- Só as 3 cópias mais novas ficam guardadas.
- Se o gateway novo não sobe, a cópia volta para o lugar.
- A versão do gateway fica em `<dados>/versao-do-gateway`.
- O `upgradeCode` do instalador é `c388fbd8-...` e nunca deve trocar.
- O instalador Windows usa `webviewInstallMode: embedBootstrapper`.
- O instalador Windows ARM64 não tem MSI.
- O `latest.json` ganha `windows-aarch64` quando o instalador ARM64 sai assinado.
- O código não oferece um comando para isso: instalar o pacote `.deb` ou o instalador NSIS.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 19.E1 | Atualizador assinado: procura 30 s depois de abrir e a cada 6 h, baixa em segundo plano, avisa e instala com "Reiniciar agora" ou ao fechar o app | `atualizacao.rs` |
| 19.E2 | Atualização segura do gateway: copia os bancos antes da primeira partida de uma versão nova e restaura se o gateway novo não subir | `backup_gateway.rs` |
| 19.E5 | Metadados do pacote: `productName` Zylos, `identifier` dev.zylos.desktop, `upgradeCode` novo e ícones completos | `tauri.conf.json` |
| 19.E6 | Instalador NSIS por usuário, pt-BR e inglês pelo idioma do sistema, atalho no menu Iniciar e opção de atalho na área de trabalho | `tauri.conf.json` |
| 19.E7 | Sidecar e cockpit no pacote: o `beforeBuildCommand` compila o cockpit e o `release.yml` copia o `zylos-gateway` com o nome de sidecar de cada alvo | `release.yml` |
| 19.E8 | Windows ARM64: runner `windows-11-arm`, compilação nativa e instalador NSIS ARM64 sem MSI | `release.yml` |
| F39.106 | Tentar de novo o mesmo update não aplica duas vezes nem dá erro confuso | `mesma_chave_de_operacao_nao_cria_duas_execucoes` |

## Ver também


