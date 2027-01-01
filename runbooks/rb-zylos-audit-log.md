# RB-zylos-audit-log: Runbook Operacional

**Version:** 2.0.0
**Crate:** `crates/zylos-audit-log`
**Last Updated:** 2026-12-15
**Related Playbook:** [pb-approval-gate-setup.md](../playbooks/pb-approval-gate-setup.md)
**Related POP:** [pop-audit-log-export.md](../playbooks/pop-audit-log-export.md)
**Related SOAR:** [soar-audit-anomaly.md](../docs/soar/soar-audit-anomaly.md)

## Visão Geral

O `zylos-audit-log` é o registro de auditoria do zylos: ele grava quem fez o quê, em qual tenant e com qual resultado. Duas camadas convivem no mesmo crate:

- **Acesso** (`acesso.rs`): login, tokens pessoais, decisões de aprovação, regras, cofre e cotas. Nunca guarda corpo de pedido nem valor de segredo — só a ação, o alvo (o caminho) e o status da resposta. O middleware `auditar` em `apps/zylos-gateway/src/auditoria.rs` liga este store ao gateway.
- **Ações** (`store.rs`/`schema.rs`): as ações externas dos agentes com hash SHA-256 dos argumentos (nunca o argumento em claro).

A rota de leitura no gateway é `GET /api/v1/auditoria` (dono ou admin do tenant veem o tenant; quem administra a instalação vê todos com `?todos=1`). As rotas `/api/v1/audit/*` citadas no comentário de `lib.rs` **não existem ainda** no roteador do gateway.

Integração: o gateway depende do crate (`zylos-audit-log` em `apps/zylos-gateway/Cargo.toml`) e o middleware já está montado; você não adiciona nada à mão.

## Nível Senior

**Decisões de arquitetura**

- Banco SQLite por caminho: `ZYLOS_AUDITORIA_DB` ou `~/.zylos/auditoria.db`, aberto só no primeiro registro ou leitura (`Auditoria::do_ambiente`).
- Migrações pelo `zylos-migracoes` (F18.3): versão por esquema na tabela `zylos_migracoes` (`AcessoStore::migrar` usa `aplicar_sqlx_nomeado` com o esquema `acessos`; o `AuditStore` usa o esquema `auditoria`). Cada migração roda em transação junto com a nova versão: falha no meio deixa o banco na versão anterior inteira.
- Campos cortados por limite (`tenant` 128, `ator` 260, `acao` 64, `alvo` 512) para que um alvo gigante não engorde o banco.
- `arguments_hash` é SHA-256 em hexadecimal (64 caracteres) do JSON dos argumentos; o texto dos argumentos nunca é persistido.
- Falha ao gravar auditoria vira apenas log (`tracing`): a auditoria não derruba o pedido.
- `#![forbid(unsafe_code)]` no crate inteiro.

**Alternativas rejeitadas**

- Guardar o corpo dos pedidos: rejeitado porque pode conter segredo ou dado pessoal; guarda-se só ação, alvo e status.
- Banco na nuvem ou serviço externo de log: rejeitado — o zylos é de uso pessoal, roda no PC; tudo fica em SQLite local.

**Segurança**

- Leitura de `/api/v1/auditoria` exige identidade (JWT com `ZYLOS_AUTH_SECRET` ou token pessoal); no modo local, só o loopback (127.0.0.1).
- Em WebSocket/EventSource o token é aceito como `?access_token=`, pois o navegador não manda cabeçalho.

## Nível Pleno

**Build e testes**

```bash
cargo build -p zylos-audit-log
cargo test -p zylos-audit-log
```

Esperado: compila sem aviso e os testes passam (o teste de `acesso.rs` registra três acessos e confere filtro por tenant e ordem por data).

**Variáveis de ambiente**

| Variável | O que faz |
|---|---|
| `ZYLOS_AUDITORIA_DB` | Caminho do banco de auditoria (padrão `~/.zylos/auditoria.db`) |
| `ZYLOS_AUTH_SECRET` | Segredo do JWT (≥ 32 bytes); sem ele, as rotas de decisão só aceitam loopback |
| `ZYLOS_APROVACAO_LOCAL` | `0` fecha as decisões de aprovação no modo local |

**Checklist operacional**

| Item | Como conferir |
|---|---|
| Gateway no ar | `curl -sf http://127.0.0.1:3000/api/v1/health` → `ok` |
| Auditoria respondendo | `curl -sf http://127.0.0.1:3000/api/v1/auditoria` → lista de registros (precisa token; sem `ZYLOS_AUTH_SECRET`, funciona no loopback) |
| Banco existe | arquivo `~/.zylos/auditoria.db` na pasta de dados |

**Solução de problemas**

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| 401 em `/api/v1/auditoria` | token vencido ou revogado | entrar de novo (`zylos login` ou reabrir o cockpit) |
| 403 | usuário sem papel de dono/admin no tenant | usar a conta de dono, ou `?todos=1` como administrador da instalação |
| 503 | gateway exposto sem `ZYLOS_AUTH_SECRET` | definir a variável ou acessar pelo 127.0.0.1 |
| banco não cria | pasta de dados sem permissão de escrita | conferir a pasta e reiniciar o gateway |

## Nível Júnior

Cada passo diz o que fazer, o comando e o que se espera ver. Execute na mesma máquina onde o zylos roda.

**Passo 1 — Conferir que o gateway está no ar**

Entrada: nenhuma. Comando:

```bash
curl -sf http://127.0.0.1:3000/api/v1/health
```

Saída esperada: `ok`. Se der erro de conexão, inicie o gateway (`scripts/zylos-start.sh` ou abra o cockpit); o daemon (`apps/zylos-daemon`) também o sobe e reinicia sozinho.

**Passo 2 — Gerar um registro de auditoria para conferir**

Entrada: o cockpit aberto no mesmo PC. Ação: decidir qualquer aprovação pendente na caixa do cockpit (ou fazer login no cockpit). Isso dispara o middleware `auditar` no gateway.

Saída esperada: nenhum erro visível; a ação funcionou normalmente.

**Passo 3 — Ler a auditoria**

Comando (sem `ZYLOS_AUTH_SECRET`, modo local pelo loopback):

```bash
curl -sf http://127.0.0.1:3000/api/v1/auditoria
```

Saída esperada: JSON com registros; o mais novo primeiro. Cada registro tem `tenant`, `ator`, `acao`, `alvo`, `status`, `sucesso` e `criado_em`. Se houver login configurado, acrescente o cabeçalho `Authorization: Bearer <jwt>`.

**Passo 4 — Conferir o banco**

Comando:

```bash
sqlite3 ~/.zylos/auditoria.db "SELECT acao, alvo, status, sucesso, criado_em FROM acesso_audit ORDER BY criado_em DESC LIMIT 5;"
```

Saída esperada: as mesmas ações do passo 3. Se a tabela não existir, reinicie o gateway — as migrações (`AcessoStore::migrar`, esquema `acessos`) rodam na abertura do store.

**Passo 5 — Fazer backup**

O backup da pasta de dados inclui os bancos (via `VACUUM INTO`). Comando:

```bash
zylos-gateway dados backup
```

Saída esperada: um `.zip` em `<pasta>/backups/zylos-<AAAAMMDD-HHMMSS>.zip` com o `manifesto.json`. Guarde junto o `cofre.senha` (sem ele o cofre não abre na restauração). Restaurar é com o gateway parado: `zylos-gateway dados restaurar <arquivo.zip>`. Ver também [backup-restore.md](backup-restore.md) e [pop-backup-restore.md](../playbooks/pop-backup-restore.md).

**Escalonamento**

- Se a auditoria parar de gravar, procure no log do gateway erros ao inserir no banco; o middleware não derruba o pedido, então só o log denuncia.
- Se o banco ficar corrompido, restaure o último backup do passo 5. Não existe ainda comando de rotação ou export agendado da auditoria; para exportar, copie o `.db` parado ou consulte com `sqlite3`.

## Referências Cruzadas

**Componentes**

- `crates/zylos-audit-log/src/lib.rs` — reexporta `AcessoStore`, `AuditStore`, `NovoAcesso`, `RegistroAcesso` e o módulo `schema`
- `crates/zylos-audit-log/src/acesso.rs` — `AcessoStore`, migrações do esquema `acessos`
- `crates/zylos-audit-log/src/store.rs` — `AuditStore`, `hash_arguments`, migrações do esquema `auditoria`
- `crates/zylos-audit-log/src/schema.rs` — `AuditEntry`, `AuditStats`, `AuditFilter`, `CreateAuditEntry`
- `crates/zylos-audit-log/migracoes/acessos/001_inicial.sql` — migração inicial
- `apps/zylos-gateway/src/auditoria.rs` — middleware `auditar` e rota `GET /auditoria`
- `crates/zylos-migracoes` — o padrão de migrações versionadas

**Documentos**

- Playbook pai: [pb-approval-gate-setup.md](../playbooks/pb-approval-gate-setup.md)
- POP de exportação: [pop-audit-log-export.md](../playbooks/pop-audit-log-export.md)
- SOAR de anomalia: [soar-audit-anomaly.md](../docs/soar/soar-audit-anomaly.md)
- Índice: [runbooks/README.md](README.md) (atualize-o ao mudar este runbook)
- Índice geral do manifesto: `docs/INDICE.md` (`cargo xtask indice`; checagem de links com `cargo xtask links`)

## Ver também

- [Playbook SOAR: Aplicação de Guardrails (guardrail-enforcement)](../playbooks/soar-guardrail-enforcement.md)
