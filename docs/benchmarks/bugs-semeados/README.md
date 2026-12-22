# Bugs semeados (F25.1l)

Repositório de teste do benchmark do agente de código: dez funções pequenas, cada uma com um
bug, e um teste `unittest` para cada (só a biblioteca padrão). `bugs.json` lista, para cada
bug, o teste que falha e a correção conhecida; o teste `bugs_semeados` do `zylos-e2e` confere
que cada teste falha aqui e passa com a correção. O benchmark `bench_bugs` entrega cada bug a
um bot do zylos e conta quantos ele conserta sem mexer nos testes (aceite do plano: 7 de 10).
