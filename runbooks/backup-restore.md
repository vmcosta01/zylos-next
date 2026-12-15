# Runbook de Backup e Restore — Zylos-Next

## Visão Geral

Este runbook descreve como a pessoa dona do zylos-next (e o próprio agente zylos, quando
executar o procedimento) protege e recupera os bancos SQLite do sistema. O zylos-next roda
no PC Windows da dona: o gateway atende em `127.0.0.1:3000`, o `zylos-daemon` mantém o
gateway vivo, e os dados ficam em bancos SQLite locais (WAL), um por store, com migrações
versionadas pelo crate `crates/zylos-migracoes` (a versão do banco é a `PRAGMA user_version`).

O memória persistente vive no crate `crates/zylos-memory-system` (`ContextGraph`, SQLite
WAL + petgraph). Cada store tem seu próprio banco, apontado por variáveis `ZYLOS_*`
(por exemplo `ZYLOS_MEMORY_DB`, `ZYLOS_EXECUCOES_DB`, `ZYLOS_CHANNELS_DB`,
`ZYLOS_GOALS_DB`, `ZYLOS_EVIDENCIAS_DB`).

**O que este runbook cobre:** backup dos bancos, verificação de integridade, restore
completo e teste de restauração.
**O que não existe ainda no código:** comando de backup nativo do zylos, criptografia
dedicada de backups e rotação automática de cópias. O backup é feito com ferramentas
comuns (`sqlite3`) sobre os arquivos de banco; não há script de backup no repositório
(`scripts/` não tem nenhum de backup).

## Nível Senior

**Decisões de arquitetura relevantes:**

- Cada store tem migrações individuais (`crates/zylos-migracoes`), aplicadas na abertura
dentro de uma transação junto com a nova `user_version`. Consequência: um banco
restaurado na versão anterior continua íntegro e as migrações que faltam rodam sozinhas
na próxima abertura — não é preciso recriar esquema na mão.
- O `ContextGraph` usa SQLite em modo WAL. Um backup consistente precisa do comando
`.backup` do sqlite3 (não basta copiar o arquivo `.db` com o serviço rodando, porque
o `-wal` pode ter páginas ainda não aplicadas).
- Não há serviço de backup no código: qualquer automação é externa (Agendador de Tarefas
do Windows) e o restore é manual.

**Trade-offs:**

| Opção | Prós | Contras |
|---|---|---|
| `sqlite3.backup` com gateway rodando | Consistente, sem parar nada | Cópia maior; WAL não é incluído no `.db` copiado |
| Copiar arquivos com gateway parado | Cópia exata (db + wal) | Exige parar o gateway (`zylos-stop.sh` ou `POST /api/v1/sistema/encerrar`) |

Recomendado: `.backup` no dia a dia; cópia completa de arquivos só com o gateway parado.

## Nível Pleno

**Comandos e variáveis usados:**

| Item | Onde |
|---|---|
| Subir / parar o sistema | `scripts/zylos-start.sh`, `scripts/zylos-stop.sh` |
| Encerrar limpo via API | `POST /api/v1/sistema/encerrar` |
| Saúde do gateway | `GET /api/v1/health` e `GET /health/detalhada` |
| Diagnóstico pela CLI | `zylos doutor`, `zylos diagnostico`, `zylos status` |
| Pasta dos bancos | controlada pelas variáveis `ZYLOS_*_DB` (por store) |
| Saúde contínua | `zylos-sentinel` (`GET /sentinel/stats`, `GET /sentinel/metrics`) |

**Checklist de backup:**
1. Anotar os caminhos dos bancos (das variáveis `ZYLOS_*_DB` ou os padrões em `~/.zylos`).
2. Rodar `sqlite3 "<banco>" ".backup '<destino>.db'"` para cada banco.
3. Rodar `sqlite3 "<destino>.db" "PRAGMA integrity_check;"` — espera-se `ok`.
4. Conferir a versão do esquema: `sqlite3 "<destino>.db" "PRAGMA user_version;"`.

**Problemas comuns:**

| Sintoma | Causa provável | Ação |
|---|---|---|
| `integrity_check` não retorna `ok` | Cópia feita sem `.backup` | Refazer o backup com o gateway parado |
| Gateway não sobe após restore | Pasta de banco com `-wal`/`-shm` antigos | Apagar `-wal` e `-shm` do banco restaurado e subir de novo |
| Rota `/api/v1/health` não responde | Gateway não está rodando | `scripts/zylos-start.sh`; o `zylos-daemon` também reinicia sozinho |

## Nível Júnior — passo a passo

Todos os comandos rodam no PC da dona, num terminal comum. Nenhuma etapa precisa de
equipe ou de ambiente externo.

### Passo 1 — Backup dos bancos

Entrada: caminhos dos bancos (variáveis `ZYLOS_MEMORY_DB`, `ZYLOS_EXECUCOES_DB` etc.).
Para cada banco, rodar:

```
sqlite3 "%USERPROFILE%\.zylos\<banco>.db" ".backup '%USERPROFILE%\.zylos\backup\<banco>-<data>.db'"
```

Saída esperada: o comando termina sem mensagem; o arquivo do backup aparece na pasta
`backup`. Se a pasta não existir, criá-la antes.

### Passo 2 — Verificar integridade do backup

Rodar, para cada cópia:

```
sqlite3 "<copia>.db" "PRAGMA integrity_check;"
sqlite3 "<copia>.db" "PRAGMA user_version;"
```

Saída esperada: `ok` e um número de versão. Qualquer coisa diferente de `ok`: descartar a
cópia e refazer o Passo 1.

### Passo 3 — Teste de restauração (sem substituir o banco real)

Abrir a cópia e contar registros de uma tabela conhecida para confirmar que a cópia tem
dados:

```
sqlite3 "<copia>.db" "SELECT count(*) FROM sqlite_master;"
```

Saída esperada: um número maior que zero. Não há comando nativo do zylos para teste de
restore; este passo é manual mesmo.

**Gate:** só siga para o Passo 4 se o Passo 2 devolveu `ok` em todas as cópias.

### Passo 4 — Restore completo

Entrada: uma cópia com integridade `ok`.

1. Parar o zylos: `scripts/zylos-stop.sh` (ou `curl -X POST http://127.0.0.1:3000/api/v1/sistema/encerrar`).
Esperado: gateway e daemon param.
2. Guardar o banco atual de lado (renomear, não apagar): `ren <banco>.db <banco>-antes-do-restore.db`.
3. Copiar a cópia de backup por cima do caminho original do banco.
4. Se sobraram arquivos `<banco>.db-wal` ou `<banco>.db-shm` da sessão anterior, apagá-los.
5. Subir de novo: `scripts/zylos-start.sh`.
Esperado: as migrações que faltarem aplicam sozinhas na abertura (crate `zylos-migracoes`).
6. Conferir a saúde: `curl http://127.0.0.1:3000/api/v1/health` — esperado resposta de
saúde ok. Opcional: `curl http://127.0.0.1:3000/health/detalhada`.
7. Pela CLI: `zylos doutor` e `zylos status` — esperado diagnóstico sem erro apontado.

**Gate:** se `GET /api/v1/health` não responder ou o `zylos doutor` apontar problema,
voltar o banco renomeado no passo 2 e repetir do início com outra cópia.

### Passo 5 — Registro

Anotar num arquivo próprio da dona (por exemplo em `%USERPROFILE%\.zylos\`) a data, quais
bancos foram copiados e o resultado do `integrity_check`. Não existe ainda no código um
registro automático de backups; não invente comando para isso.

## Regras de segurança

- Só copiar bancos com `.backup` ou com o gateway parado; nunca copiar o `.db` "a quente" direto.
- As cópias ficam na máquina da dona; não contêm chaves de API (elas estão no arquivo de
chaves do Hermes e no vault `crates/zylos-vault`), mas mesmo assim não devem sair do PC.
- Em caso de perda de senha do cofre (`ZYLOS_COFRE_SENHA`), os segredos do
`crates/zylos-vault` não são recuperáveis do backup: a chave mestra é derivada da senha
e não é persistida.

## Rollback

| Cenário | Ação |
|---|---|
| Restore e o gateway não sobe | Devolver o banco renomeado no Passo 4.2 e subir de novo |
| Banco restaurado reclama de WAL | Apagar `<banco>.db-wal` e `<banco>.db-shm` |
| Cópia sem integridade `ok` | Refazer o backup com o gateway parado |

## Verificação final

1. `GET /api/v1/health` responde ok.
2. `zylos status` mostra o sistema em funcionamento.
3. Cada cópia de backup passou no `PRAGMA integrity_check;` com `ok`.
4. A versão das cópias (`PRAGMA user_version;`) está anotada.

## Referências Cruzadas

- Migrações dos bancos: `crates/zylos-migracoes` (padrão `PRAGMA user_version`).
- Memória persistente: `crates/zylos-memory-system` (`context_graph.rs`, SQLite WAL + petgraph).
- Supervisão do gateway: `apps/zylos-daemon` (usa `GET /api/v1/health` e `POST /api/v1/sistema/encerrar`).
- Subir e parar: `scripts/zylos-start.sh`, `scripts/zylos-stop.sh`.
- Saúde e diagnóstico: `GET /api/v1/health`, `GET /health/detalhada`, `zylos doutor`, `zylos diagnostico`.
- Documentos e índice: `crates/zylos-documentos` (registro deste runbook; atualizar
`runbooks/README.md` na mesma sessão e rodar `cargo xtask indice`).
