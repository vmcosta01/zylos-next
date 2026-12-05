# Bots prontos

Cada pasta `<id>/` é um bot pronto do zylos (catálogo em
`docs/reverse-engineering/bots-prontos-2026-12-02.md`). A ideia pode vir de um concorrente,
mas o texto é sempre nosso: nada copiado.

## Arquivos

- `bot.toml`: `provedor = "padrao"` (sem `modelo`), `nome_exibicao`, `[ferramentas] permitidas`,
  `[aprovacao]`, `[limites] max_passos` e `max_custo_usd` (decimal, até 10.0). Se usar
  ferramenta de rede, `[egress] bloquear = ["segredo", "chave_api"]`. Code mode por
  `[codigo_modo]`, nunca `programa.executar` na lista.
- `ALMA.md`: começa com `# Título` e tem as seções `## Como trabalho`, `## Regras`,
  `## Quando paro e pergunto` e `## Como entrego`. Entre 1,5 KB e 32 KB. Só cita
  ferramentas que o bot pode usar.
- `ficha.toml`: `id`, `titulo`, `area`, `prioridade` (P0/P1/P2), `resumo`, `origem`
  (URLs `https://github.com/...` ou `"criação própria"`), `licenca_origem`, `como_melhor`
  e ao menos 3 `[[avaliacao]]` com `pedido` e `contem = [...]`.

Áreas: engenharia, testes, seguranca, dados, design, pesquisa, escrita, marketing, vendas,
financas, juridico, atendimento, produto, operacoes, empresa, celular-computador, nichos,
pessoal.

Novo bot: crie a pasta, acrescente o id em `lista.rs` e rode
`cargo test -p zylos-empresa --test bots_prontos`.
