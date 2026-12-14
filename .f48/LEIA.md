# F48 — roteiro para a sessão no PC (temporário: some antes do PR ficar pronto)

Ramo: `claude/project-thread-jcj5t7`. Trabalhe num worktree separado: `git worktree add ..\zylos-f48 claude/project-thread-jcj5t7`.

Para CADA arquivo de `.f48/tarefas/` em ordem (T1, T2, ...), uma tarefa por vez:

1. **Rascunho** — conversa NOVA no GhostCLI (`ghostcli__perguntar`), modelo `gpt-6-astra`
   (se der 502/524: `XiaomiMiMo/MiMo-V2.6-Pro[1m]`). Mande: o parágrafo "Simplicidade desde o
   início" do prompt do simplificador, a especificação da tarefa e os arquivos que ela cita
   (anexos). Peça SÓ blocos de edição BUSCAR/TROCAR (ou arquivo novo inteiro quando for
   arquivo novo), nunca arquivos existentes inteiros, e cada linha de código prefixada com "¦ ".
2. Aplique, rode `cargo test -p zylos-prs` (e `-p zylos-cli` quando a tarefa mexe na CLI),
   `cargo clippy -p <crate> --all-targets -- -D warnings`, `cargo fmt`. Conserte até passar.
3. **Simplificador** — conversa NOVA, `gpt-6-astra`, com o prompt do simplificador
   (o mesmo de sempre) e o diff da tarefa. Aplique os blocos; descarte o que quebrar teste.
4. **Revisão** — conversa NOVA, `claude-opus-5-5[1m]` (se falhar: `claude-fable-5.2[1m]`),
   só com a especificação + o diff da tarefa: conformidade com a especificação e qualidade.
   Confira cada achado no código; conserte só os reais.
5. Commit em português (`feat(prs): 48.x ...`), SEM push a cada tarefa.

No fim de todas: um único `git push origin claude/project-thread-jcj5t7` e um relatório
curto (tarefa → commit, testes, achados reais da revisão e o que foi feito com eles).

Regras: repositório público — nada de nomes de pessoas, caminhos do PC, chaves, conversas.
Não junte o master no ramo. Só Rust.
