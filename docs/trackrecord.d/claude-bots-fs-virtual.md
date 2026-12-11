### 2026-12-10 — Arquitetura dos bots, melhoria 4: sistema de arquivos virtual (sobreposição)

- ✅ `[espaco] modo` no `bot.toml`: `"disco"` (padrão, comportamento de antes) ou `"sobreposicao"`.
  Na sobreposição as ferramentas `arquivos.*` escrevem em memória por cima do disco; nada toca o
  disco até `arquivos.aplicar`, que pede aprovação humana. Limite de 64 MiB por execução.
- ✅ Defeito corrigido: o que o bot escrevia numa rodada se perdia na seguinte (cada rodada criava
  um armazém novo). Agora o agente guarda um armazém por execução, reutilizado entre as rodadas e
  liberado ao terminar; mudanças não aplicadas viram uma nota no rastro.
  Teste: `laco::sobreposicao_persiste_entre_rodadas_sem_aprovacao`.
- ✅ Isolamento por tenant: o armazém é indexado por tenant + id da execução (o id pode vir do
  cliente). Teste: `laco::sobreposicao_isolada_por_tenant`.
- ✅ Revisão (modelo diferente do que escreveu) achou dois defeitos reais, corrigidos:
  `aplicar` esvaziava a fila antes de gravar (uma falha no meio perdia o resto; teste
  `armazem::aplicar_com_falha_preserva_pendentes`) e a prévia do cartão de aprovação lia o disco
  em vez da sobreposição.
- ✅ Simplificação: a sobreposição usa o `Disco` por baixo em vez de duplicar listar/procurar.
- 🟡 Retomada após reinício: a sobreposição vive só em memória; a retomada registra que as mudanças
  não aplicadas se perderam.
- Evidência: `cargo test -p zylos-ferramentas -p zylos-pensar -p zylos-agente -p zylos-regressao -p zylos-gateway`.
