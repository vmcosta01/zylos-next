# POT-001: Evolução de Schema do zylos-channels

**Versão:** 1.0.0
**Dono:** zylos (o próprio agente executa; a dona aprova)
**Data:** 2026-12-15
**Componentes:** `crates/zylos-channels/` (`src/store.rs`, `src/models.rs`, `src/lib.rs`), `crates/zylos-migracoes`
**Relacionados:**
- Runbook: não existe ainda um runbook específico do zylos-channels; quando houver, linkar aqui.
- SOAR: não existe ainda um playbook SOAR do sistema de canais; a origem dos playbooks é a pasta apontada por `ZYLOS_SOAR_DIR`.
- Playbook: este arquivo, `playbooks/pot-channels-schema-evolution.md`.

## Propósito

Evoluir o schema SQLite do zylos-channels (novas colunas, tabelas ou índices) sem perder dados, medindo antes e depois. Use este POT quando o sistema de canais já funciona, mas precisa de uma mudança de estrutura — não quando está quebrado.

## Alvos

| Parâmetro | Alvo | Aceitável | Crítico | Como medir |
|-----------|------|-----------|---------|-------------|
| Testes do crate | 100% passando | alguma falha nova de schema | crate não compila | `cargo test -p zylos-channels` |
| Integridade de dados | 0 linhas perdidas em canais/mensagens/membros | — | qualquer perda | contagem `SELECT COUNT(*)` antes e depois (ver Passo 5) |
| Migração aplicada | migração aplicada sem erro na abertura do banco | — | banco não abre | abrir o gateway e ler o log; `run_migrations` devolve erro se algo falhar |
| Tempo da migração | < 5 s | < 30 s | > 60 s | relógio durante o passo 6 |

## Como medir

Linha de base, antes de qualquer mudança:

1. `cargo test -p zylos-channels` — o esperado é todas as suites verdes.
2. Contagem de linhas no banco de canais (o caminho vem de `ZYLOS_CHANNELS_DB`):
`sqlite3 "$ZYLOS_CHANNELS_DB" "SELECT (SELECT COUNT(*) FROM channels), (SELECT COUNT(*) FROM channel_messages), (SELECT COUNT(*) FROM channel_members);"`
Anote os três números; eles não podem mudar depois da migração.
3. `PRAGMA user_version;` no arquivo apontado por `ZYLOS_CHANNELS_DB` — anote o número atual. O crate `crates/zylos-migracoes` usa esse número como versão do banco, mas o zylos-channels tem o próprio `run_migrations` sobre sqlx; antes de depender desse valor, confira dentro de `run_migrations` (`crates/zylos-channels/src/store.rs`) como o crate controla o que já foi aplicado. Se lá não houver controle por `user_version`, use apenas a lista de migrações aplicadas que o código mostra.

## Parâmetros e impacto

- **Arquivo SQL por migração** (`crates/zylos-channels/migracoes/`): o crate declara "migrações individuais (não multi-statement)". Um assunto por arquivo.
- **Padrão do repositório (`crates/zylos-migracoes`)**: migrações versionadas com `include_str!`, cada uma numa transação junto com o novo `PRAGMA user_version` — se falhar no meio, o banco fica inteiro na versão anterior. Esse é o padrão geral; se o `run_migrations` do zylos-channels seguir o mesmo formato, o rollback automático se aplica; se não seguir, o rollback manual (abaixo) é a única defesa. Confira no código antes de contar com o automático.
- **Idempotência (`IF NOT EXISTS`, `INSERT OR IGNORE`)**: protege contra reexecução acidental. Efeito: nenhum custo perceptível.
- **Coluna nova com `DEFAULT` ou `NULL`**: mantém compatibilidade com as queries existentes. Efeito medido: linhas antigas continuam legíveis.

## Procedimento de tuning (uma mudança por vez, medindo depois de cada uma)

1. **Backup.** Copie o arquivo apontado por `ZYLOS_CHANNELS_DB` para um lugar seguro. Esperado: cópia com o mesmo tamanho aproximado do original.
2. **Criar a migração.** Novo arquivo em `crates/zylos-channels/migracoes/`, seguindo a numeração dos arquivos existentes na pasta. Exemplo de coluna nova:
```sql
ALTER TABLE channels ADD COLUMN topic TEXT DEFAULT '';
```
Exemplo de tabela nova:
```sql
CREATE TABLE IF NOT EXISTS message_reactions (
message_id TEXT NOT NULL REFERENCES channel_messages(id) ON DELETE CASCADE,
user_id TEXT NOT NULL,
emoji TEXT NOT NULL,
created_at TEXT NOT NULL,
PRIMARY KEY (message_id, user_id, emoji)
);
CREATE INDEX IF NOT EXISTS idx_reactions_message ON message_reactions(message_id);
```
Esperado: arquivo criado, um assunto só por arquivo.
3. **Registrar a migração no store.** Acrescentar o arquivo (com `include_str!`) à lista de migrações em `crates/zylos-channels/src/store.rs`, dentro de `run_migrations`. Esperado: compila sem aviso.
4. **Atualizar o modelo** em `crates/zylos-channels/src/models.rs` (por exemplo, o campo `topic: String` em `Channel`) e o `ChannelResponse` se a resposta da API mudar. Esperado: `cargo build -p zylos-channels` passa.
5. **Atualizar as queries** em `crates/zylos-channels/src/store.rs` que fazem `SELECT` explícito de colunas. Esperado: sem coluna faltando em nenhum `FromRow`.
6. **Medir integridade** antes de aplicar: repetir o comando de contagem do item "Como medir" e anotar.
7. **Aplicar e medir.** Reiniciar o gateway rodando o script `scripts/zylos-stop.sh` seguido de `scripts/zylos-start.sh` (ou deixe o `zylos-daemon` recolocar o `zylos-gateway` de pé) e cronometrar a abertura do banco. Esperado: a abertura não reporta erro de migração e levou menos de 5 s. As contagens do passo 6 devem ser idênticas (colunas novas não mudam contagem de linhas).
8. **Rodar os testes:** `cargo test -p zylos-channels`. Esperado: tudo verde. Se algo falhar, restaure o backup do passo 1 antes de tentar de novo.
9. **Verificar pelas rotas do gateway:** abrir `GET /channels` e `GET /channels/:id` e conferir que os canais aparecem com os campos novos quando previsto. Esperado: JSON válido, contagem de membros correta.

## Remover coluna (limitação do SQLite)

Em SQLite antigo, `DROP COLUMN` não existe. Caminho seguro:

1. Backup do banco (`ZYLOS_CHANNELS_DB`) antes de tudo.
2. Criar tabela nova sem a coluna; copiar com `INSERT INTO nova SELECT col1, col2 FROM antiga`; `DROP TABLE antiga`; `ALTER TABLE nova RENAME TO antiga`.
3. Como o crate declara migrações individuais (não multi-statement), divida esses passos em arquivos separados, na ordem acima, e registre todos em `run_migrations`.

## Validação

- `cargo test -p zylos-channels` — saída esperada: `test result: ok`, 0 falhas.
- Contagens de `SELECT COUNT(*)` idênticas às anotadas.
- `GET /channels` responde 200 com os canais existentes.

## Rollback

- **Se o `run_migrations` do zylos-channels aplicar cada migração em transação (confira no código):** a migração que falha no meio deixa o banco no estado anterior; não há nada a desfazer manualmente.
- **Se a migração aplicou e o resultado está errado:** pare o gateway rodando `scripts/zylos-stop.sh` (não existe subcomando `stop` na CLI `zylos`), reponha o backup no caminho apontado por `ZYLOS_CHANNELS_DB` e suba de novo com `scripts/zylos-start.sh`.
- **Código:** `git revert` do commit que trouxe a migração, e os valores anteriores voltam porque migração antiga nunca é editada.

## Quando NÃO usar

- O sistema de canais está **quebrado** (não abre banco, mensagens somem)? Isso é diagnóstico — vai para o runbook do componente. Não existe ainda um runbook específico do zylos-channels nem um `runbooks/pot-*.md`; quando forem criados, linkar aqui.
- Só vai **operar** o que existe (criar canal, apagar mensagem)? Rotina — vai para o POP, não para este POT.

## Checklist antes de considerar pronto

- [ ] Backup do banco feito (caminho em `ZYLOS_CHANNELS_DB`)
- [ ] Migração nova em `crates/zylos-channels/migracoes/`, numeração sequencial dos arquivos existentes, um assunto por arquivo
- [ ] Registrada em `store.rs::run_migrations` com `include_str!`
- [ ] Modelos e queries atualizados em `models.rs` e `store.rs`
- [ ] `cargo test -p zylos-channels` verde
- [ ] Contagens de linhas idênticas
- [ ] Cockpit conferido se `ChannelResponse` mudou

## Referências

- Migrações existentes: `crates/zylos-channels/migracoes/`
- Padrão de migrações versionadas do repositório: `crates/zylos-migracoes`
- Store: `crates/zylos-channels/src/store.rs`
- Modelos: `crates/zylos-channels/src/models.rs`
- Scripts de ciclo de vida: `scripts/zylos-stop.sh`, `scripts/zylos-start.sh`
- Índice: rode `cargo xtask indice` e `cargo xtask links` depois de salvar este arquivo.
