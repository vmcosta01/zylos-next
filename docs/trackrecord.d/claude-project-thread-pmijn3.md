### 2027-01-02 — F107: publicações com final na OAB (107.1)

- **107.1** 🟡 `crates/zylos-juridico-ferramentas/src/djen.rs`: a busca por OAB procura o número puro e os finais A, B, E, N, O e S, além dos configurados, sem repetir publicação. A ferramenta `juridico.djen` passa a usar `ZYLOS_DJEN_SUFIXOS`, que antes ignorava. O relatório diz os finais procurados e quantas publicações só apareceram com final. Quem já consultava sem esses finais lê de novo o período máximo (75 dias), no comando, no bot e no painel. Testes: 155 no pacote, com servidor simulado em que uma publicação só existe com "-A" e outra aparece em dois números. Falta o aceite: contar no PC do Victor, com a API de verdade, quantas ficavam de fora.
- 107.2, 107.3 e 107.4 não começaram.
