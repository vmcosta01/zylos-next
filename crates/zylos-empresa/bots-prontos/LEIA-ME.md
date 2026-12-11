# Bots prontos

Cada pasta `<id>/` é um bot pronto do zylos (catálogo em
`docs/reverse-engineering/bots-prontos-2026-12-02.md`). A ideia pode vir de um concorrente,
mas o texto é sempre nosso: nada copiado.

## Arquivos

- `bot.toml`: `provedor = "padrao"` (sem `modelo`), `nome_exibicao`, `[ferramentas] permitidas`,
  `[aprovacao]`, `[limites] max_passos` e `max_custo_usd` (decimal, até 10.0). Se usar
  ferramenta de rede, `[egress] bloquear = ["segredo", "chave_api"]`. Code mode por
  `[codigo_modo]`, nunca `programa.executar` na lista. Espaço virtual por `[espaco] modo`
  (`"disco"` padrão ou `"sobreposicao"` — overlay em memória até `arquivos.aplicar`;
  mudanças não aplicadas se perdem se o zylos reiniciar; sandbox de código lê o disco
  real). Injeção automática de memória/perfil no prompt por `[memoria_prompt]` (desligado
  por padrão): `ativo = true` liga; `max_bytes`
  (padrão 2048, teto 8192) limita o bloco injetado em UTF-8; `max_fatos` (padrão 8) quantos
  fatos entram; `perfil = true` inclui resumo do perfil do usuário quando existir. O bloco
  é isolado por tenant + bot + usuário; falha na fonte segue só com a ALMA.
  **Fatos gravados antes desta versão não têm a etiqueta de usuário** e, por isso, não entram
  na memória automática; para que passem a entrar, precisam ser lembrados de novo pelo usuário.
  Skills auto-propostas: o bot só pode criar/melhorar skills se tiver `skills.propor`,
  `skills.melhorar` e `skills.publicar` em `[ferramentas] permitidas` (padrão: não tem).
  Rascunhos ficam isolados por inquilino em `skills-rascunho/<tenant>/` e só viram skill
  após aprovação humana via `skills.publicar`.
- `ALMA.md`: começa com `# Título` e tem as seções `## Como trabalho`, `## Regras`,
  `## Quando paro e pergunto` e `## Como entrego`. Entre 1,5 KB e 32 KB. Só cita
  ferramentas que o bot pode usar.
- `ficha.toml`: `id`, `titulo`, `area`, `prioridade` (P0/P1/P2), `resumo`, `origem`
  (URLs `https://github.com/...` ou `"criação própria"`), `licenca_origem`, `como_melhor`
  e ao menos 3 `[[avaliacao]]` com `pedido` e `contem = [...]`.

Áreas: engenharia, testes, seguranca, dados, design, pesquisa, escrita, marketing, vendas,
financas, juridico, atendimento, produto, operacoes, empresa, celular-computador, nichos,
pessoal.

## Gatilho por evento (fluxos)

Fluxos podem disparar automaticamente quando um evento interno ocorre. Declare no
fluxo (não no `bot.toml`):

```toml
[gatilho_evento]
evento = "AgentStateChanged"   # nome da variante ou do Custom publicado
bot = "redator"                # opcional: filtra pelo agent_id/bot de origem
max_por_minuto = 5             # opcional: limite de disparos/minuto
```

O gatilho é desligado por padrão (campo ausente = sem gatilho). A chave global
`ZYLOS_GATILHOS_EVENTO=0` desliga todos. Os eventos publicados hoje pelo gateway
são `TaskCompleted` (fim de execução de bot, com `outcome` e `profundidade`),
`AgentStateChanged`, `ApprovalRequested` e os `Custom` (`ApprovalResolved`,
`SentinelAlert`, etc.). Variantes como `MemoryUpdated`, `DagProgressChanged` e
`SkillInvoked` existem no tipo mas não têm publicador ativo — filtros por elas
nunca casarão até que um seja adicionado. Proteções: isolamento por tenant,
profundidade máxima de cadeia (3), anti-laço (bot não se redispara) e rate limit.
Detalhes em `docs/fluxos.md`.

---

Novo bot: crie a pasta, acrescente o id em `lista.rs` e rode
`cargo test -p zylos-empresa --test bots_prontos`.
