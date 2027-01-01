# Runbook: Build e distribuição do instalador desktop

**Versão:** 2.0
**Data:** 2026-12-15
**Autor:** Agente zylos
**Gatilho:** gerar um instalador novo do app desktop (ou conferir que o último está bom)
**Público-alvo:** você (a pessoa que usa o zylos) e o próprio agente zylos, que executa o procedimento
**Pré-requisitos:** Rust toolchain estável, `trunk` instalado (o cockpit é WASM), Tauri CLI v2. **Não há Node nem `npm install`** no caminho do build.

> **Correção 2026-12-01 (F19.A1, #59):** o desktop não usa Node (nem `npm install`): o cockpit é compilado pelo `trunk` no `beforeBuildCommand` e o app por `cargo tauri build`, com o `zylos-gateway` como sidecar. Esta versão corrige também a tabela de plataformas (o zylos roda no seu PC Windows; os outros alvos ficam no `release.yml` do repositório, não no seu uso diário) e o onboarding (não há comando `is_first_run` da CLI; os comandos são do app Tauri).

---

## Visão Geral

Este runbook gera e confere o instalador Windows do app desktop (casca Tauri v2 que sobe o `zylos-gateway` embutido e mostra o cockpit). O app vive em `apps/zylos-desktop` (`apps/zylos-desktop/src-tauri`, binário `zylos-desktop-app`). O build é local, no seu PC, e o repositório público também monta os instaladores em `.github/workflows/release.yml`, que assina com `TAURI_SIGNING_PRIVATE_KEY` e publica o `latest.json` para o atualizador (canais estável e `canal-beta`).

**Componentes**
- `apps/zylos-desktop/src-tauri/Cargo.toml` — pacote `zylos-desktop-app`, plugins Tauri (updater, single-instance, bandeja, global-shortcut, autostart, dialog, deep-link, keyring)
- `apps/zylos-desktop/src-tauri/build.rs` — lista de comandos e manifesto Windows
- `apps/zylos-desktop/src-tauri/src/atualizacao.rs` — atualizador assinado; `ZYLOS_ATUALIZACAO_URL` troca o endereço
- `apps/zylos-desktop/src-tauri/src/backup_gateway.rs` — cópia dos bancos antes de subir versão nova do gateway
- `apps/zylos-desktop/e2e` — binário `zylos-desktop-e2e` (testa o app instalado de verdade)
- `.github/workflows/release.yml` — build e assinatura dos pacotes do release
- `apps/zylos-desktop/src-tauri/tauri.conf.json` — chave pública do atualizador e configuração do bundle

---

## Nível Senior

Decisões e porquês:

| Decisão | Motivo | Alternativa descartada |
|---|---|---|
| Cockpit compilado pelo `trunk` no `beforeBuildCommand` | O cockpit é Leptos/WASM; não existe fase de JavaScript no build | `npm install` + bundler JS (não existe mais no projeto) |
| Gateway como sidecar embutido | Uma instalação só, sem instalar o gateway à parte | Instalar o gateway separado e depender do `zylos-daemon` no desktop |
| Atualizador com assinatura Ed25519 do Tauri | O plugin `tauri-plugin-updater` recusa pacote sem a chave pública que está no `tauri.conf.json` | Publicar instalador sem assinatura (o app simplesmente não atualiza) |
| Cópia dos bancos antes de subir versão nova do gateway (`backup_gateway.rs`) | As migrações do gateway podem mudar os bancos; se o gateway novo não sobe, a cópia volta | Confiar só no `VACUUM INTO` do backup manual (F18.4) |

Segurança: a chave de assinatura (`TAURI_SIGNING_PRIVATE_KEY` + `TAURI_SIGNING_PASSWORD`) fica no segredo do repositório e nunca no seu PC em texto puro; o `.deb` no Linux e a versão de desenvolvimento ficam com o atualizador desligado (ver `motivo_desligado` em `apps/zylos-desktop/src-tauri/src/atualizacao.rs`). `ZYLOS_ATUALIZACAO_URL` liga o atualizador mesmo assim, para auditoria e teste.

Trade-off conhecido: o build é lento (compila o cockpit WASM e o workspace Rust inteiro). Não há cache de artefatos local; o workflow do repositório tem o dele.

---

## Nível Pleno

Comandos de build (rode na raiz do repositório):

```bash
cargo update -p zylos-desktop-app # opcional: alinhar as dependências do app
cargo tauri build  # compila o cockpit (trunk) e monta o instalador
```

Saída esperada (Windows): instalador NSIS e MSI em `apps/zylos-desktop/src-tauri/target/release/bundle/nsis/` e `.../bundle/msi/`.

Variáveis de ambiente relevantes:

| Variável | Para que serve |
|---|---|
| `ZYLOS_ATUALIZACAO_URL` | Troca o endereço do `latest.json` e liga o atualizador mesmo em build de desenvolvimento |
| `ZYLOS_DESKTOP_PORTA_DEPURACAO` | Porta de depuração da WebView2 (o E2E usa 9333) |
| `ZYLOS_DESKTOP_DADOS` | Pasta de dados do app (o E2E aponta para uma temporária) |
| `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PASSWORD` | Assinatura dos pacotes (no workflow do release) |

Checklist operacional:

- [ ] `cargo tauri build` termina sem erro e gera o `.exe` do NSIS
- [ ] `cargo test -p zylos-desktop-app` passa (com `--features teste` roda o `ciclo_gateway`)
- [ ] Instalador em modo silencioso funciona: `zylos-desktop-e2e --app <exe> --instalador <nsis.exe>` (cenários: instalar, primeira-vez, queda, notificacoes, controle-do-computador, atualizacao, desinstalar)
- [ ] Relatório do E2E (`--relatorio <md>`) sem cenário vermelho

Problemas comuns:

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `trunk` não encontrado | Ferramenta não instalada | Instale o `trunk` antes do `cargo tauri build` |
| Atualizador recusa o pacote | Assinatura não bate com a chave pública do `tauri.conf.json` | Confira `TAURI_SIGNING_PRIVATE_KEY` e refaça o pacote |
| App não sobe com `STATUS_ENTRYPOINT_NOT_FOUND` | Manifesto Windows faltando | O `build.rs` embute `windows-app-manifest.xml`; não remova essa etapa |
| Gateway novo não sobe após atualização | Migração quebrou um banco | O `backup_gateway.rs` restaura a cópia de `<dados>/backups/antes-de-<versão>-<unix>/` |

---

## Nível Júnior (passo a passo)

Você não precisa programar: cada passo é um comando ou uma olhada na tela.

**Passo 1 — Gerar o instalador.**
Entrada: repositório atualizado no master. Comando: `cargo tauri build`. Saída esperada: no fim, pastas `bundle/nsis` e `bundle/msi` com um `.exe` e um `.msi` novos.

**Passo 2 — Conferir os arquivos.**
Entrada: pasta do passo anterior. Comando: `dir apps\zylos-desktop\src-tauri\target\release\bundle\nsis`. Saída esperada: um `.exe` com a versão nova na data de hoje.

**Passo 3 — Testar o instalador de verdade (o agente zylos pode fazer por você).**
Entrada: o `.exe` do app instalado e o instalador NSIS. Comando: `zylos-desktop-e2e --app <exe> --instalador <nsis.exe> --relatorio e2e.md`. Saída esperada: todos os cenários verdes e o `e2e.md` escrito. O cenário `atualizacao` precisa de `--atualizacao <pasta>` e `--versao-nova <x.y.z>` e serve um `latest.json` local assinado com a chave de teste.

**Passo 4 — Instalar e conferir a primeira vez.**
Entrada: nenhum. Comando: rodar o instalador (clique duplo). Saída esperada: o assistente inicial aparece (ele aparece só enquanto `~/Zylos/.onboarding_complete` não existe); ao terminar, o app abre e o `zylos-gateway` fica rodando (Processos com o nome `zylos-gateway`).

**Gate de decisão:** se o passo 3 falhar, não distribua o instalador. Pergunte ao agente zylos o relatório `e2e.md` e corrija antes de continuar.

**Passo 5 — Reset do assistente inicial (só para testar de novo).**
Entrada: nenhum. Comando: apagar o arquivo `%USERPROFILE%\Zylos\.onboarding_complete`. Saída esperada: na próxima abertura o assistente volta.

**Passo 6 — Se algo der errado depois de uma atualização.**
Entrada: app que não sobe. Comando: nenhuma linha de comando; veja a pasta `%USERPROFILE%\Zylos\backups\` — as cópias `antes-de-<versão>-<unix>` contêm os bancos de antes da atualização, e o próprio app restaura quando o gateway novo não sobe. Saída esperada: app volta a abrir com os dados de antes.

O que **não existe ainda**: comando de CLI para gerar o instalador (`zylos... build`) e desinstalador com confirmação controlado pelo gateway. A desinstalação é a do Windows (Painel de Controle/Configurações).

---

## Referências Cruzadas

- Runbook do componente: `runbooks/rb-zylos-desktop-app.md`
- Workflow de release: `.github/workflows/release.yml` (assinatura e `latest.json`)
- E2E do app instalado: `apps/zylos-desktop/e2e/src/main.rs` (cenários e argumentos)
- Atualizador: `apps/zylos-desktop/src-tauri/src/atualizacao.rs` e `tauri.conf.json` (chave pública)
- Backup/restauração dos bancos: `apps/zylos-gateway/src/backup.rs` (F18.4) e `apps/zylos-desktop/src-tauri/src/backup_gateway.rs`
- Playbook pai: não existe ainda um playbook de release em `playbooks/`; quando existir, aponte-o aqui.

## Ver também

- [POP — Atualizar o App Desktop e Voltar à Versão Anterior (Procedimento Operacional Padrão)](../playbooks/pop-desktop-atualizacao.md)
- [RB-zylos-desktop-app: App Desktop Tauri v2 (F19)](rb-zylos-desktop-app.md)
