# HANDOFF F52 — Economia que aprende com a experiência: ideias do TokenEconomizer

> **Situação em 2026-12-25:** 8 itens no registro: 5 concluídos ✅, 3 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F52 foi aprovada pela pessoa dona do sistema em 2026-12-10, com 8 itens. O objetivo é tornar os agentes de código mais baratos usando o que sessões anteriores no mesmo repositório ensinaram, a partir das ideias do TokenEconomizer (MIT, Microsoft Research + UC Berkeley), que reduziu o custo de 18,4% a 30,9% no SWE-Bench. Só ideias foram adotadas: nenhum código foi copiado.

O zylos já tinha assinaturas de falha (F40.1), conselheiro (F37.9), memória experiencial (F40.4) e esquema compacto (F25.2); a F52 estende esses módulos. Tudo nasce em modo sombra e só liga por padrão depois do benchmark A/B (52.8).

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 52.1 | Fatos do projeto aprendidos com ciclo de vida sobre `experiencia.rs`: candidato, ativo após 3 confirmações, aposentado; contradição pesa 5x, decaimento 0,8, fato de alto risco cai com 1 contradição; portão de disparo (só injeta se evitou desperdício em ≥40% de ≥4 execuções pertinentes); teto 4 fatos/150 tokens; lint recusa "pule/não verifique"; esquecer por id sem reaprender; modelo propõe fato + detector que o zylos confere sem modelo, só com apoio em ≥2 execuções | `crates/zylos-agente/src/f52_fatos.rs` e `f52_armazem.rs`; `GET/DELETE /api/v1/fatos/:bot`; `tests/f52_fatos.rs` |
| 52.2 | Detectores sem modelo alimentados por `assinaturas.rs`: forma de comando que falhou × forma que funcionou como digitada, grafia de teste, variável de ambiente, host recusado, ferramenta ausente; viram fatos do 52.1 (não corrigem comando sozinhos) | `crates/zylos-agente/src/f52_detectores.rs`; testes `cargo test -p zylos-agente --lib f52_` |
| 52.3 | Poda de ferramentas por uso real entre execuções (por bot/projeto) em `economia.rs`: sem uso em 10 pedidos em ≥2 execuções (ou 5 execuções) sai da lista; ler/editar/terminal/busca protegidas; usada uma vez fica; reauditoria periódica com a lista inteira; troca só após ~1 h parada (cache, F39.19); um comando desfaz; erro = manda todas; aviso se o catálogo não for lido | `crates/zylos-agente/src/f52_poda.rs`: poda por bot (5 execuções sem uso), ligada por padrão (decisão da pessoa dona do sistema 16/12) · aceite no PC 2026-12-19 (#455): poda (9) verde |
| 52.4 | Estagnação e envelope: fração de falhas que repetem uma anterior em `assinaturas.rs`; edições feitas pelo terminal (`sed -i`, `>`, `tee`, patch) contam como edição; envelope = p90 dos passos das execuções que deram certo no projeto (≥5 amostras, só alimenta execuções futuras); limite duro de 2,5x que o juiz não veta | `crates/zylos-agente/src/lib.rs` (`passou_envelope_f52`): limite duro a 2,5x o p90 do bot, em sombra por padrão (`ZYLOS_F52_ENVELOPE`) |
| 52.5 | Juiz de "preso" (módulo novo que reusa a chamada do conselheiro): só abre depois do portão grátis; recebe resumo sem conteúdo de arquivos (comandos, nomes, assinaturas, "aqui termina em ~N passos"); devolve {preso, certeza, motivo}; age com ≥0,7; ambíguo não age; 1 recado curto por turno (nomeia o padrão, propõe passo diferente, nunca dá a solução nem manda parar); roda em segundo plano com backoff; se seguir preso avisa a pessoa, nunca para sozinho | `crates/zylos-agente/src/f52_juiz.rs`: juiz de "preso" depois do portão grátis, espera crescente, sombra por padrão · aceite no PC 2026-12-19 (#455): f52_juiz (8) e f52_fatos (2) verdes |
| 52.6 | Modo sombra (calcula e registra sem agir) em 52.1-52.5, uma linha de anúncio por ação, falha do mecanismo nunca quebra a execução, custo do próprio mecanismo descontado da economia mostrada | `apps/zylos-cockpit/src/components/f52_painel.rs`: economia líquida em 7 dias, tabela por bot, fatos e Esquecer · aceite no PC 2026-12-19 (#455): f52_painel (2) verde |
| 52.7 | Importar rastros antigos (mais antigos primeiro) para aquecer fatos e envelope, sem contar duas vezes | `reprocessar` e `Aprendizado::aprender` em `crates/zylos-agente/src/f52_armazem.rs`; importar duas vezes não duplica (testado) |
| 52.8 | Benchmark A/B real (custo e acerto) com e sem cada item, no PC via GhostCLI, como o exemplo 18 da F39 A; nada liga por padrão sem ganho líquido | `examples/24_f52_ab.rs`: A/B desligada × ligada; medição no PC 16/12 (Claude Opus 5.6): ligada 6/6 com 2.596 tokens contra 4.360 · aceite no PC 2026-12-23 (#508): comparação A/B rodou com a chave da GhostCLI; a economia não apareceu nesta medição. |

## 3. Blockers Conhecidos

- 52.1 (🟡): falta prova em uso real — aceite: A/B real (52.8) antes de ligar por padrão.
- 52.4 (🟡): falta prova em uso real — aceite: execução com modelo real.
- 52.7 (🟡): falta prova em uso real — aceite: gravar o estado aprendido com rastros reais no PC.
- 52.8 (✅): a economia não apareceu na medição do aceite no PC 2026-12-23 (#508), embora a comparação A/B tenha rodado com a chave da GhostCLI.

## 4. Próximo Passo Esperado

1. Rodar o A/B real (52.8) para validar 52.1 antes de ligar por padrão.
2. Rodar uma execução com modelo real para validar 52.4.
3. Gravar o estado aprendido com rastros reais no PC para validar 52.7.
4. Investigar por que a economia não apareceu na medição do aceite no PC 2026-12-23 (#508).

## 5. Perguntas Abertas

Nenhuma no registro.
