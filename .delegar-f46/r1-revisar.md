Você é revisor de código Rust de um projeto (zylos-next, textos em português). Revise o diff anexado (arquivo .delegar-f46/f46.diff). Ele implementa dois itens:

F46.1 — Erros de provedor sanitizados: o corpo cru do erro do provedor de IA nunca pode levar a chave do bot nem outro segredo; o id do pedido (x-request-id/request-id) só entra se for alfanumérico (mais - e _), até 128 bytes e não contiver nem for pedaço da chave. Aceite: "teste com resposta de erro contendo a chave: ela nunca aparece no texto nem no rastro".

F46.4 — `arquivos.aplicar_patch`: patch em vários arquivos no formato *** Begin Patch / Add File / Delete File / Update File / Move to / @@ / End of File / End Patch; tudo ou nada: fase 1 só em memória, fase 2 grava com pontos::guardar_antes e, se uma escrita falhar, desfaz as anteriores. Aceite: "10 trechos, falha simulada no 5º: área de trabalho idêntica à original". Os caminhos de dentro do patch precisam aparecer em `capacidades.caminhos` (é o que a checagem de pastas protegidas e as aprovações usam).

Procure: (1) defeitos reais (lógica, casos de borda do formato do patch, desfazer incompleto, caminhos que escapam da pasta, link simbólico, arquivo grande, \r\n, Unicode); (2) segredo que ainda vaza; (3) desvio do aceite; (4) no código novo: ligações escondidas, ligações desnecessárias, sobras e casos especiais.

Responda em lista numerada, cada item com arquivo:linha, gravidade (alta/média/baixa), o problema em 1-2 frases e a correção sugerida (curta). Não elogie, não resuma o diff. Se não achar nada sério, diga "SEM ACHADOS GRAVES" e liste só os pequenos.
