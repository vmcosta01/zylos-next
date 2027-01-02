# Instalar o zylos

O zylos foi feito para rodar no computador de quem usa. O caminho normal é o instalador do app; os outros servem para servidor e para quem desenvolve.

| Jeito | Como | Quem mantém de pé |
|---|---|---|
| App no Windows | instalador de cada [release](https://github.com/vmcosta01/zylos-next/releases), com o gateway dentro | o app |
| Serviço do sistema | `zylos-daemon instalar` ([runbook](../runbooks/zylos-daemon.md)); modelos em `deploy/systemd/` e `deploy/launchd/` | o daemon |
| Cargo | `cargo install --path apps/zylos-gateway --locked` | ninguém: use o daemon |
| Docker | `docker compose up zylos-gateway`, ou `ghcr.io/vmcosta01/zylos-next/zylos-gateway` | o Docker |
| Kubernetes | `helm install zylos helm/zylos-gateway` | o cluster |

Para compilar: a versão do Rust está em `rust-toolchain.toml` e em `rust-version`, no `Cargo.toml`. O SQLite vai dentro do programa.

## Configurar

- Dados em `~/.zylos`, ou na pasta de `ZYLOS_DADOS`; no app do Windows, em `%APPDATA%\Zylos` ([detalhes](../runbooks/backup-restore.md)).
- Ordem: linha de comando, variável de ambiente, `config.toml`, padrão.
- Escuta em `127.0.0.1:3000` e só atende esta máquina. Para abrir à rede: `ZYLOS_LISTEN`, `ZYLOS_AUTH_SECRET` (32 bytes ou mais) e um proxy com TLS,
  como os de `deploy/reverse-proxy/`. Leia [seguranca.md](seguranca.md) antes.

## Depois de instalar

- [ ] `GET /api/v1/health` responde `ok` e `zylos-cli doutor` não aponta erro.
- [ ] A [cópia de segurança](../runbooks/backup-restore.md) está ligada e há uma fora do computador.
- [ ] O Telegram está ligado, para receber os [avisos do próprio zylos](../playbooks/pop-zylos-doente.md).

## Atualizar e voltar

O app e o daemon trocam o programa sozinhos, com cópia antes, e voltam ao anterior se o novo não sobe ([runbook do daemon](../runbooks/zylos-daemon.md)). Em Docker, troque
a versão da imagem e mantenha o volume de dados. Mudar de máquina: [POP do computador novo](../playbooks/pop-computador-novo.md).
