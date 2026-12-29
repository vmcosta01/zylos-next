# HANDOFF F70 — Explicar falhas com prova

> **Situação em 2026-12-29:** 12 itens: 10 concluídos ✅, 2 com defeito aberto 🟡 (70.2 e 70.7).

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md) · **Auditoria:** [f70-audit](../../evals/audits/f70-audit.md)

## 1. Contexto Aprovado

A fase F70 foi aprovada pela pessoa dona do sistema em 2026-12-18, com 12 itens.
O objetivo é uma análise de falhas honesta: o juiz pode dizer que falta prova, cada afirmação aponta um passo do rastro, e vitória com trapaça não conta.
As ideias vêm do NVIDIA/AutoFA (código Apache-2.0, documentação CC-BY-4.0, com crédito); o código é próprio, em Rust.

## 2. Artefatos Gerados

Os arquivos sem pasta ficam em `crates/zylos-agente/src/julgamento/`.

| Item | O que ficou pronto | Onde |
|---|---|---|
| 70.1 | Coorte com identidade: a mesma semente repete a seleção, e o resumo diz quantas tarefas mediu | `crates/zylos-agente/src/coorte.rs` |
| 70.2 | O juiz só recebe os campos permitidos, mascarados | `evidencia.rs` |
| 70.3 | Execução longa lida em janelas, com recibo do que ficou de fora | `janelas.rs` |
| 70.4 | Sem prova dá "insuficiente", sem chamar o modelo | `prova.rs` |
| 70.5 | Rubrica com assinatura pelo conteúdo e lista de equivalentes | `rubrica.rs` e `rubricas/` |
| 70.6 | Conclusão calculada dos critérios obrigatórios | `veredito.rs` |
| 70.7 | Triagem de trapaça sem modelo, com foto dos caminhos antes do primeiro passo | `trapaca.rs` |
| 70.8 | Vitória suja fora do placar, com número próprio | `crates/zylos-evolucao/tests/portao.rs` |
| 70.9 | Citação conferida, com uma rodada de reparo | `juiz.rs` e `veredito.rs` |
| 70.10 | Caso minerado leva controles que deram certo | `crates/zylos-evolucao/tests/minerador.rs` |
| 70.11 | Tipos de falha com código fixo e lado | `tipos_falha.rs` |
| 70.12 | Julgamento guardado e custo estimado antes | `guarda.rs` e `POST /api/v1/julgamentos` |

## 3. Blockers Conhecidos

- 70.2: nota e veredito escritos em JSON no texto do próprio bot chegam ao juiz (defeito 275).
- 70.7: proibir um arquivo na tarefa vale como pedir por ele (defeito 274).

## 4. Próximo Passo Esperado

Consertar os defeitos 274 e 275, com um teste para cada um, e passar 70.2 e 70.7 a ✅.

## 5. Perguntas Abertas

Nenhuma.
