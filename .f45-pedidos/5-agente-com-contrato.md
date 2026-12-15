# T5 — F45.1/45.4/45.8 no gateway: bloco agente com contrato de etapa

Depende de T1 (contrato.rs), T2 (`LimitesPedidos.nao_carregar`) e T3 (`Fluxo.pasta`, `para_dag` põe `pasta` no payload do portão).

Peça à GhostCLI só blocos BUSCAR/TROCAR. Código simples (parágrafo de .f45-pedidos/simplificador.md).

## O que fazer
1. `crates/zylos-fluxos/src/lib.rs`: o bloco `agente` aceita `contrato` (texto, caminho relativo do CONTEXT.md dentro da pasta do fluxo, ex.: `etapas/02/CONTEXT.md`). Com `contrato`, `tarefa` passa a ser opcional. Valide o caminho com `portao::caminho_relativo` e exija `pasta` no fluxo (mesma mensagem do portão, adaptada). `traduzir`/`para_dag` levam `contrato` e `pasta` no payload do agente. Esquema do bloco ganha o campo. Testes em lib.rs.
2. `apps/zylos-gateway/src/orchestrate_api.rs`, `rodar_agente`: se o payload tem `contrato`:
   - lê `<pasta>/<contrato>` (canonicalize dentro da pasta, ≤ 64 KiB), `zylos_agente::contrato::ler`, e `montar(raiz = pasta, pasta_etapa = pasta do CONTEXT.md)`; erro de contrato/teto vira `Err` do nó com a mensagem.
   - `tarefa` final = `ctx.texto` + (se houver) "\n\n" + tarefa do bloco.
   - `limites.nao_carregar` recebe cada padrão do contrato tornado absoluto: `normalizar(pasta_etapa.join(padrao))` com `/`.
   - 45.8: se `ctx.estourou` (ao_estourar = avisar), registra com `tracing::warn!` (etapa, tokens, teto) e põe `"aviso_teto": {"usados": n, "teto": t}` na saída do nó; com `bloquear` o `montar` já devolve erro.
   - 45.4: no fim, se o contrato tem saídas e a execução concluiu, grava a resposta final do agente em `<pasta_etapa>/<saidas[0]>` (cria as pastas; recusa caminho que sai da pasta do fluxo) SÓ se o arquivo não foi modificado durante a execução (compare o mtime de antes e depois; se o agente gravou, não sobrescreve). Saída do nó ganha `"saida_arquivo": "<relativo>"`.
3. Teste de integração em `apps/zylos-gateway/tests/execucoes_api.rs` (o bot falso "calc" responde com texto): projeto em tempdir com `etapas/01/CONTEXT.md` (saída `output/r.md`) e `etapas/02/CONTEXT.md` (entrada `../01/output/r.md`). Rode só a etapa 01 → `etapas/01/output/r.md` tem a resposta. Reescreva o arquivo à mão ("corrigido pela pessoa"). Rode a etapa 02 com um bloco `juntar`/agente e confira que a tarefa que chegou à execução 02 contém "corrigido pela pessoa" e não a resposta antiga (leia a tarefa pela execução gravada, como outros testes do arquivo fazem). Outro teste: contrato com `teto_tokens: 5` e `ao_estourar: bloquear` → o nó falha com "passa do teto".
4. `cargo test -p zylos-gateway --test execucoes_api` (só os testes novos e os de fluxo, por nome) e `cargo test -p zylos-fluxos` verdes; clippy sem avisos nos crates mexidos.
