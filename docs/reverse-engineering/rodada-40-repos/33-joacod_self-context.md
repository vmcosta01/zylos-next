## joacod/self-context (73258a0, Markdown + Python, MIT)
**O que é:** Camada de contexto pessoal local e portátil: um cofre Markdown com skills de agente e scripts determinísticos, sem servidor nem banco.
**Como funciona:**
- `.agents/skills/self-context/SKILL.md` + `references/`: ciclo ingerir → consultar → checkpoint → revisar → atualizar; contexto efêmero por padrão.
- `scripts/prepare_context.py`: pacote de contexto limitado e só leitura, com checagem de versão do esquema e `expected_snapshot` para mudanças.
- `scripts/ordinary_commit.py`, `file_transaction.py`, `backup_vault.py`, `vault_utils.py`: commit com snapshot, backup, validação e rollback; cada fato marcado pela origem (dito pelo usuário, tirado de fonte, inferência do agente, síntese) com `verified`/`stale_after`.
**Ideias novas para o zylos:**
- Marcar cada memória pela origem (o Victor disse / veio de fonte / o agente deduziu) com data de validade — estende 33.2/34.20.
- Recusar abrir dados com esquema mais novo que o programa — estende 18.3.
**Veredito:** garimpar.
