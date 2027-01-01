### 2027-01-01 — Guia de desenvolvimento com IA: testes da noite, registro da revisão e cinco documentos

- `cargo xtask guardas`: a guarda pode pedir uma feature do cargo (`recursos`) e reprova quando o teste do catálogo não roda. A `foto-com-chave` aparecia como morta porque o teste dela fica atrás de `navegador` e nunca rodava; agora "1 de 1 mutações pegas".
- Miri: pula o teste de fonemas que abre um processo, coisa que o Miri não faz. Sem rodada do Miri depois da mudança; quem prova é a próxima noite.
- Exemplo 21: as quatro perguntas de cada rodada saem ao mesmo tempo, para caber nos 30 minutos. Rodou até o fim com o modelo de mentira; com modelo de verdade, quem prova é a próxima noite.
- `cargo xtask trackrecord` avisa, sem reprovar, quando o registro do PR não diz quem escreveu, quem revisou ou como se viu o teste falhar. `cargo xtask cobertura` avisa quando um pacote não está no mapa.
- PRD, TESTING, APP_FLOW, PROJECT_STRUCTURE e EVALUATION descreviam o zylos de 01/12 e foram conferidos com o master aed44e66.
- O guia (versão 4.2.0) volta a exigir teste de carga e conferência diária com relatório único (ADR-065). As duas estão marcadas como LACUNA: falta o código.
- escrito por: Opus 5.6 (código)
- revisado por: GPT-6.3 Astra (1 achado confirmado e consertado: falso aviso com dois autores no mesmo registro)
- escrito por: GPT-6.3 Astra e Opus 5.6 (documentos)
- revisado por: Fable 5.2 (6 achados confirmados e consertados)
- escrito por: Opus 5.6 (guia 4.2.0)
- revisado por: Fable 5.2 (2 achados confirmados e consertados, 2 recusados)
- mordida: antes do conserto, `cargo xtask guardas` dava a `foto-com-chave` como morta, com 0 testes rodados
