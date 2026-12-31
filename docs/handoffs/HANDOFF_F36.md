# HANDOFF F36 — Lições do harness2

> **Situação em 2026-12-25:** 9 itens no registro: 9 concluídos ✅.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F36 foi aprovada pela pessoa dona do sistema em 2026-12-03, com todas as 9 tarefas aprovadas. A origem e os detalhes estão em `docs/reverse-engineering/harness2-report.md`, cuja seção 7 traz o como e o porquê de cada item.

O objetivo é trazer para o laço de melhoria do zylos (crate `zylos-evolucao`, F33 e 34.18) o que o Harness² faz melhor: escolher a melhor ideia sem viés, não punir uma ideia quando o juiz quebra, isolar o gabarito, aprender com cada adoção e contabilizar cada rodada. Todos os itens dependem do PR #105 (`zylos-evolucao`) estar no master.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 36.1 | Seletor cego de candidatos (`zylos-evolucao::seletor`): mesma semente dá mesmos ids e ordem em 100 chamadas; base fora do pool; avaliador com viés escolhe a cópia em ≥ 8/10 no modo aberto e ≤ 2/10 no cego. | `zylos-evolucao::seletor`, `seletor::testes` |
| 36.2 | Falha do juiz não conta como falha do candidato (`portao`: `AvaliadorIndisponivel`, `Placar::indisponiveis`, `Decisao::Indecisivo`): juiz sempre fora dá indeciso sem mexer na paciência; 1 de 10 fora sai do denominador e o candidato é aceito; reprovação real continua contando; juiz que só cai com o candidato num caso que passava é regressão. | `portao`, `tests/portao.rs` |
| 36.3 | Travas contra vazar o gabarito (`isolamento`: tripwire no crítico, `limpar_ambiente` por lista de permissão; avaliador `Execucao::Direto` recusado). 🟡 Nenhum avaliador do crate cria processo: o avaliador que executar código tem de usar o `zylos-sandbox` e declarar `Execucao::Sandbox`. | `isolamento`, `isolamento::testes`, `tests/portao.rs` |
| 36.4 | Refletor de adoção com lição estruturada: lição gravada via `Evolucao::propor` em `wiki/experiencia/<domínio>.md` no fim de cada laço (`laco::rodar_laco`); prejudiciais voltam ao proponente. | `laco::rodar_laco`, `laco::testes` |
| 36.5 | Teto de custo por laço (`OrcamentoLaco`): sub-teto US$ 0,05, candidatos de US$ 0,02: o 3º recusado; diário com US$ 0,25 durante e 0,26 depois. | `OrcamentoLaco`, `orcamento::testes_laco` |
| 36.6 | Conferência contábil de cada laço (`contabilidade`): 2 de 3 candidatos, rótulo repetido e caso alterado falham; `registrar_incompleto` não mexe na paciência. | `contabilidade`, `contabilidade::testes` |
| 36.7 | Superfície editável declarada em arquivo em TOML (`superficie`): cap, `name:` ausente, componente novo sem recompilar, id repetido, caminho com `..` ou absoluto recusado. | `superficie`, `superficie::testes` |
| 36.8 | Modos paralelo e sequencial do portão: `examples/bench_modos.rs` (20 skills sintéticas): sequencial além do paralelo em 6 (meta ≥ 5), paralelo 50% mais rápido em 16 (meta ≥ 40%); `docs/benchmarks/zylos-evolucao/modos.md`. Aceite com modelos reais em 2026-12-09 (#210): as duas metas cumpridas. | `examples/bench_modos.rs`, `docs/benchmarks/zylos-evolucao/modos.md` |
| 36.9 | Retomada do laço depois de queda: checkpoint por rodada sem rodar a base de novo; `GET /evolucao/lacos`, `POST /evolucao/lacos/:id/descartar`, `zylos-cli evolucao lacos [--descartar]`; laço ligado na volta ociosa do gateway (`laco_ocioso`, 1×/dia, sub-teto US$ 0,05) com `proponente::{ProponenteModelo, AvaliadorModelo}`. | `laco::testes`, `proponente::testes`, `tests/evolucao_api.rs` (`lacos_pausados_listados_e_descartados`) |

## 3. Blockers Conhecidos

- 36.3: nenhum avaliador do pacote cria processo hoje. O avaliador que vier a executar código tem de usar o `zylos-sandbox` e declarar `Execucao::Sandbox`; `Execucao::Direto` é recusado.
- 36.8: não há bloqueio. O aceite com modelos reais foi registrado em 2026-12-09 (#210), com as duas metas cumpridas.

## 4. Próximo Passo Esperado

1. Nada pendente na fase. Ao criar um avaliador que execute código, seguir a regra do item 36.3.

## 5. Perguntas Abertas

Nenhuma no registro.
