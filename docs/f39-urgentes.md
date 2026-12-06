# F39: os 7 itens urgentes (P0)

Aprovados pelo Victor em 2026-12-04 junto com o resto da F39 (lista completa em
`docs/reverse-engineering/catalogo/f39-consolidado.md`). Aqui fica o que cada um faz e onde mora.

## F39.89 Portão fecha quando o verificador fica doente

`crates/zylos-agente/src/circuito.rs`. O revisor automático de aprovações (F32.2) e o juiz de
objetivo (F32.3) passam por um disjuntor: **3 falhas seguidas** (erro, tempo esgotado, resposta
fora do formato) fecham o portão por **30 s**. Nesse tempo o revisor nem é chamado e o pedido vai
para a pessoa (nunca é liberado); o juiz não é chamado e vale só o piso heurístico. Depois dos
30 s passa **uma** chamada de prova: boa fecha, ruim reabre. Cada abertura e cada pedido negado
com o portão fechado aparecem no rastro (`quem = "circuito:revisor"`, campo `circuito`). O egress
(14.3) é local e não tem verificador que possa cair; o disjuntor fica pronto para quando tiver.

## F39.1 Pastas protegidas em qualquer modo

`crates/zylos-agente/src/piso_caminhos.rs`, ligado em `GovernancaComGanchos::antes` (a governança
que embrulha toda chamada, com ou sem ganchos). Nenhum modo de permissão, nem o automático, nem
regra do bot, libera gravar em: pastas do sistema (Unix e Windows), o que **executa depois**
(cron, systemd, autostart, launchd, Agendador do Windows, pasta Inicializar, chave Run, arquivos
de início do shell e perfis do PowerShell), **ganchos do git** (`.git/hooks`, `.husky`,
`.git/config`, `git config core.hooksPath`), **CI** (`.github/workflows`, GitLab, CircleCI, Azure,
Buildkite, Jenkins, Bitbucket) e os **programas do zylos**. Ler continua livre
(`cat .github/workflows/ci.yml` passa). Caminhos relativos são juntados ao espaço de trabalho antes
de resolver `..`, então `../../../etc/passwd` não escapa. Para comandos, o piso olha sinais de
gravação (redirecionamento, `cp`/`mv`/`tee`/`sed -i`, `Set-Content`...) e agendadores; é uma
camada a mais, não uma muralha: um script baixado que grava sozinho não aparece no texto do
comando (para isso servem as sandboxes do F17).

## F39.8 Motivo com nome quando a noite falha

Crate `zylos-avaliacao` (biblioteca + `zylos-portao`). Avaliadores nomeados sobre as execuções
gravadas: `custo`, `trabalho_repetido`, `sem_progresso` e `sucesso_ferramentas`. O portão devolve
falhas tipadas (`CustoAlto`, `TrabalhoRepetido`, `SemProgresso`, `FerramentasFalhando`,
`ExecucaoComErro`) com uma frase em português. No noturno, os exemplos 02, 09 e 11 gravam as
execuções em `ZYLOS_NOTURNO_EXECUCOES` e o passo final roda `zylos-portao`; o resultado entra no
resumo e no issue "Saúde noturna" (só ids, números e nomes de ferramenta).

## F39.21 Saídas grandes de ferramenta gastam poucos tokens sem perder nada

`crates/zylos-agente/src/ccr.rs` e a ferramenta interna `contexto.recuperar`. Saída com mais de
12 mil caracteres (ou acima do limite do bot, para `arquivos.ler`) vai inteira para um depósito em
memória, chaveado por sha256 (24 hex). O modelo recebe uma visão compacta: cabeçalho com o
marcador `<<ccr:CHAVE>>`, começo, fim e **todas as linhas de erro ou aviso** (até 60). Se mais da
metade das linhas é erro, não compacta (perder erro é pior que gastar token). O modelo pede trechos
exatos com `contexto.recuperar {"chave", "de", "ate"}` ou `{"chave", "busca"}`. O depósito esquece
o que ficou 30 min sem uso (cada leitura renova) e tudo depois de 4 h. A meta de "≥ 60% de redução
em 50 execuções reais" é nova (não vem do headroom) e só se mede com modelo real, no PC.

## F39.44 Regressão da busca falha no CI

`crates/zylos-rag/tests/portao/mod.rs` e `evals/rag/limiares.json`. A avaliação de 200 perguntas
agora: confere as fixtures antes de tudo e lista **todos** os problemas (id repetido, documento que
não existe, trecho que não aparece exatamente uma vez); mede também o MRR por documento e o de uma
linha de base por palavras inteiras (como `rg -nw`); e compara com os limiares gravados (tolerância
0,01). Para regravar depois de uma melhora: `ZYLOS_GRAVAR_LIMIARES=1 cargo test -p zylos-rag --test
avaliacao`. Limite honesto: o portão que roda em todo CI mede o hashing local (sem modelo); o do
modelo e5 + jina só roda no job `rag-modelo`.

## F39.52 Fim de turno nunca prende o agente

`crates/zylos-ganchos`. Um gancho `fim_turno` que falha (revisor não conectado, tempo esgotado)
não manda mais continuar: vira aviso e o turno termina. Sem `pausa`, o fim do turno espera no
máximo 10 s. Com `pausa = true`, espera de verdade até o `tempo_limite_s` (ver `docs/ganchos.md`).

## F39.37 Responder retoma a sessão certa do agente externo

`crates/zylos-ferramentas/src/retomada.rs`. Cada motor (Claude Code, Codex, OpenCode, Gemini)
escreve e reconhece a sua linha de retomada (`↩ claude --resume <id>`). O resolvedor acha o token
na mensagem ou, se não houver, na mensagem respondida; a linha nunca entra no pedido; ids com
caracteres fora de `[A-Za-z0-9_-]` são recusados. **Falta ligar**: a delegação a Claude/Codex
(27.8-27.10) está no PR #91, ainda na fila, e os canais ainda não passam o texto da mensagem
respondida. A ligação entra depois do #91.
