### 2026-12-28 — F34 34.10: a execução espera o provedor voltar, e as paradas retomam juntas

- 34.10 🟡 Antes, um 529 sem hora de volta derrubava a execução em poucos segundos. Agora ela espera (`crates/zylos-agente/src/paciencia.rs`), com um aviso só e sem gastar o próprio limite de tempo, e refaz a mesma chamada.
  - Veto terminal: chave recusada, sem saldo, cota sem hora de reset e modelo local desligado falham na hora.
  - Retomada em lote: a primeira resposta boa acorda as outras paradas pelo mesmo provedor (`Governo::esperar_certo`).
  - Quem chega com o provedor já fora do ar também avisa e espera; antes ficava calado na fila, gastando o próprio tempo. O teste de caos achou isso.
  - Queda no meio: a execução continua `rodando` no banco e volta com as outras.
  - Prova: `caos_provedor_fora_do_ar_e_queda_no_meio` com `ZYLOS_CAOS_SEGUNDOS_529=180`, três execuções e `kill -9` na metade: as três concluíram, com um efeito cada. No CI roda com 8 s. O aviso único por espera é provado em `crates/zylos-agente/tests/paciencia.rs`; depois de um reinício ele pode sair de novo.
  - Falta: guardar em disco a orientação mandada para um bot ocupado (hoje fica na memória e se perde numa queda), depois do lote 77, que muda o mesmo banco; e uma prova com provedor real.
