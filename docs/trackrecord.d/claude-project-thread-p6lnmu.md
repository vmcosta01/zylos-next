### 2026-12-25 — F85.4 a F85.6: certidão do DJEN, prazo sugerido e painel do dia

Ideias do Rito (matheusmongarde/rito, MIT), reescritas em Rust. Nenhum teste usa processo, OAB ou parte de verdade.

- 🟡 **85.4** A certidão da publicação é guardada em PDF com SHA-256 e nunca trocada; período acima do teto da API é
  dividido em partes (também em `djen-parte`, 78.2). Evidência: servidor simulado com 450 publicações em 5 dias e teto
  de 200 volta completo e sem repetição; um dia só acima do teto dá erro que cita o dia; pedir de novo não troca o PDF.
  Falta: uma consulta real no PC.
- 🟡 **85.5** `zylos_juridico::movimentacoes` classifica a movimentação e sugere o prazo com artigo, calendário usado e
  aviso de conferir. Evidência: 36 exemplos escritos antes do código (`tests/dados/movimentacoes.jsonl`), conferidos às
  cegas pelo Opus 5.6 e pelo Fable 5.2; as divergências foram decididas caso a caso, com as datas contadas à mão. O
  texto das leis não foi aberto no site do Planalto, que não respondeu à nuvem. Falta: uso com publicações reais.
- 🟡 **85.6** Aba "Painel do dia" com conferidos, sugeridos, o que chegou e processos parados. Sugerido só vira
  conferido quando a pessoa grava a data; nenhum bot tem ferramenta para isso. Fonte que falhou aparece como "não
  consultada", com a hora da última consulta boa, e "nada a fazer" só aparece quando todas responderam no dia.
  Evidência: testes da ordem, da guarda por cliente e das rotas; tela vista no navegador com dados fictícios. Falta:
  uso real pelo Victor.
