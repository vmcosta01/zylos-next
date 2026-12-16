### 2026-12-16 — F50.6: revisão de plano grande em estágios

| Item | Status | Evidência |
|---|---|---|
| 50.6 Revisão do plano em estágios | 🟡 | `zylos_agente::estagios_plano`, sobre o `PlanoAutocontido` de `afiar.rs`: 4 estágios (escopo, decisões, passos, pronto), cada um com o seu recorte do plano (o de passos não leva os critérios de pronto; o de escopo não leva as instruções). `ConfigEstagios` desligada por padrão; ligada, roda na ordem e para no primeiro bloqueador ou estágio não lido; ligada com lista vazia roda todos. Leitura estrita: resposta cortada, vazia, sem JSON, `verificado` falso/ausente, gravidade desconhecida, achado sem texto/evidência ou com evidência que não está no recorte → "não lido". `aprovado` só com todos os estágios lidos e sem achado maior/bloqueador. 7 testes, incluindo instrução plantada no plano que não muda o resultado. Falta: chamar `rodar` no fluxo de afiação e medir com modelo real no PC. |

Escrita na GhostCLI: rascunho GLM-5.3 (dois erros: `Estagio` sem serde e `achados` opcional contra a especificação; corrigidos). Revisão MiMo-V2.6-Pro, 8 achados conferidos:
- Corrigidos: achado sem evidência era descartado em silêncio (um bloqueador podia sumir); evidência não era conferida contra o recorte; ligado com lista vazia aprovava sem revisar; achado sem texto era aceito.
- Descartados: espaçamento duplo no markdown e `(nenhum)` repetido (cosméticos); nomes com acento na configuração (a configuração usa os nomes sem acento, como o serde); resultados duplicados em `aprovado` (`rodar` é a única fonte).

Testes: zylos-agente `estagios_plano` 7/7; clippy `-D warnings` em zylos-agente limpo.
