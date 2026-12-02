# Auditoria isolada pós-correção da análise do CÓRTEX (v2)

**Alvo:** `analises/cortex-2026-12-01.md`, versão 2. **Auditor:** nova instância do agente auditor, contexto-zero, só leitura. **Data:** 2026-12-02. **Veredito:** MUDANCAS-NECESSARIAS (sem P0, 1 P1, 6 P2).

Registro do relatório do auditor, condensado na forma. Ressalva dele: conferiu as mudanças contra `cortex-analise-audit.md`, que é a transcrição feita pelo gerador, não a saída bruta da primeira auditoria; dois erros abaixo vieram dessa transcrição.

## Mudanças obrigatórias da v1

| # | Mudança | Status |
|---|---|---|
| 1 | Reescrever situações C3, C10, C17, C4, C2, C8, C9 e incluir o defeito do `orchestrate_api.rs` | Aplicada, com resíduo (C0, C8, C5) |
| 2 | Trocar `checar_simulados.sh` pelo teste real | Aplicada |
| 3 | Corrigir fatos refutados | Parcial: "14 PRs (#82 e #85 a #96)" enumera 13; erro herdado da v1 |
| 4 | Refazer aceites C10/C17, limiar C5/C14, tirar Ollama do C12, limite do C1 | Aplicada |
| 5 | Conciliar C15/C21 com C16 | Parcial: C15 resolvido; C21 criou exceção que `GATILHOS.md` não tem |
| 6 | Tirar "cada situação foi conferida" e separar `master` × proposto | Aplicada |

## Furos novos

- **[P1] Reprodução do C0 errada.** `PanelConfig::default()` tem `min_agreement: 2`; com um veredito vazio o painel devolve `agreed: false`. A reprodução certa: `{"verdicts":[{},{}]}` aprova e `{"verdicts":[{"ground":"refuted"},{"ground":"refuted"}]}` também aprova, porque `valid: true` é fixo (`orchestrate_api.rs:191`) e a deliberação só lê `valid`. A mordida deve mirar o `valid: true`. Linhas reais 173-194.
- [P2] Contagem de PRs e frase "corrige todos" na seção 8.
- [P2] C8: o símbolo é `WitnessCheckType::ContentMatch`, não `Witness::ContentMatch`.
- [P2] C5: as capturas não ficam "todas" no histórico; a compactação troca o `ResultadoFerramenta` inteiro acima de 80% da estimativa, que subestima imagem.
- [P2] C4: `arquivos.ler` já pagina (`inicio_linha`, `max_linhas`); o parâmetro não se chama `offset`; a fonte diz que a releitura é cerca de 2% do gasto e "não é a alavanca principal".
- [P2] C13: a probation está em `agent-marketplace.mjs:18` e `materializar-roster.mjs:106-123`, não no `agent-track.mjs`.
- [P2] Seção 8 dizia "seis situações" listando sete.

## Resolução no gerador (v3)

Todos os itens acima foram aplicados no relatório. O C21 passou a declarar a colisão com o C16 e virou decisão do Victor (seção 7, item 4). Não houve terceira rodada de auditoria.
