## XMUDeepLIT/Self-Context (58877d3, Python, Apache-2.0)
**O que é:** Gateway entre um LLM sem re-treino e qualquer harness que deixa o próprio modelo gerenciar o contexto: um grafo de trabalho editável e turnos antigos "dobráveis" e reversíveis. Artigo com benchmark (Terminal-Bench 2.1: −31,8% de turnos).
**Como funciona:**
- `src/self_context/engine/graph.py` + `parse.py`: o modelo emite `<node op="add|edit|link|remove|fold|unfold">`; o grafo (objetivo, achado, hipótese) é renderizado a cada turno.
- `src/self_context/engine/proxy/native_history.py`, `pipeline.py`: turnos inteiros (resposta + ferramentas + resultados) viram resumos de uma linha e podem ser desdobrados sem perda.
- `src/self_context/gateway.py` + `protocols/`: tradução OpenAI↔Anthropic, funciona como base_url de qualquer harness; `engine/proxy/settings.py` liga/desliga cada mecanismo para ablação.
**Ideias novas para o zylos:**
- Dobrar/desdobrar turnos inteiros de forma reversível, comandado pelo próprio modelo — estende 44.5/35.8.
- Grafo de trabalho (objetivo/achado/hipótese) editado pelo agente — estende 44.5.
- Gateway transparente: dá para testar como proxy na frente da GhostCLI sem mudar o zylos — estende 52.8 (A/B).
**Veredito:** analisar a fundo (ganho medido e encaixe direto na F44).
