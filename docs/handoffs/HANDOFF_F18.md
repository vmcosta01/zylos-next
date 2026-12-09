# HANDOFF F18 — Estado persistente e gateway servindo o cockpit

> **Status:** 8 de 8 tarefas ✅ no [#82](https://github.com/vmcosta01/zylos-next/pull/82) (mesclado), junto com
> 15.8 (aprovar fora do cockpit) e 22.9 parte 1 (modelo local mais rápido). Os 14 achados da auditoria
> isolada da F16 foram corrigidos no mesmo PR.

**Data:** 2026-12-03 · **Plano:** [PLANO-100, F18](../PLANO-100.md) · **Registro:** [TRACKRECORD.md](../TRACKRECORD.md)

## 1. Contexto Aprovado

- **18.1 pasta de dados única:** `zylos_pensar::casa_zylos` lê `ZYLOS_DADOS` (padrão `~/.zylos`); os antigos
  `data/...` relativos viraram arquivos nessa pasta, e `dados::migrar_legado` traz instalações antigas na
  partida sem sobrescrever. O Dockerfile usa `ZYLOS_DADOS=/var/lib/zylos/data`.
- **18.2 sem `:memory:`:** `dados::abrir_bancos()` abre todos os stores em arquivo; `:memory:` só em teste.
- **18.3 migrações versionadas:** crate `zylos-migracoes`, cada migração em transação junto com a versão; banco
  de versão mais nova é recusado. `aplicar`/`aplicar_sqlx` (por `user_version`, store dono do arquivo) e
  `aplicar_nomeado`/`aplicar_sqlx_nomeado` (tabela `zylos_migracoes`, conexão compartilhada).
- **18.4 backup e restauração:** `VACUUM INTO` de cada `.db` num `.zip` com `manifesto.json`; restaurar recusa
  versão mais nova e caminho para fora da pasta. Rota `POST /api/v1/sistema/backup` (admin da instalação) e
  `zylos-gateway dados backup|restaurar`.
- **18.5 cockpit servido pelo gateway**, **18.6 CSP com hash dos scripts e cache por tipo**, **18.7 encerramento
  limpo** (Ctrl+C, SIGTERM e `POST /api/v1/sistema/encerrar`, com `wal_checkpoint(TRUNCATE)` antes de sair),
  **18.8 saúde detalhada** (`GET /api/v1/health/detalhada`, só admin).
- **15.8:** vínculo do Telegram por `/vincular CÓDIGO` (uso único, 10 min, só o hash guardado) e link assinado
  para e-mail (HMAC-SHA256, 24 h, uso único).

## 2. Artefatos Gerados

`crates/zylos-migracoes/`, `apps/zylos-gateway/src/{dados,backup,encerramento,cockpit_servido,link_assinado}.rs`,
`migracoes/.../001_inicial.sql` em cada store, testes `reinicio_persiste`, `backup_rota`, `saude_detalhada`.

## 3. Pendências

- 22.9: medir no CI o tempo por pedaço nas 4 variantes do modelo local (runner EPYC) para fechar a tarefa.
- Feature `embutir-cockpit` ficou de fora (o desktop serve pelo Tauri, o Docker pela pasta).
- **Auditoria de 2026-12-03** (Fable 5.2 pela GhostCLI): nenhum defeito real. As suspeitas (backup de SQLite
  aberto, migração fora de transação, chave do link no Windows) não se sustentaram no código: o backup usa
  `VACUUM INTO` e cada migração roda em transação com a versão.

## 4. Como continuar

Nova tabela ou store: criar `migracoes/<store>/00N_*.sql` e chamar o `aplicar*` certo; nunca editar uma migração
já publicada.
