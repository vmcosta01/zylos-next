### 2027-01-02 — F109.1 e F109.3: resposta travada é interrompida, e as aulas saem dos momentos certos

- 🟡 109.1: em `crates/zylos-pensar/src/travada.rs`, o fim do stream é conferido a cada 200 caracteres; quatro cópias seguidas do mesmo trecho fecham a ligação com o provedor. Em `crates/zylos-agente/src/lib.rs`, o texto travado sai da conversa, o modelo recebe um aviso e, travando de novo, entra a reserva ou a execução falha com `texto_repetido`.
  - Conjunto usado para criar o detector (161 respostas de modelos locais): 5 travadas, todas em respostas erradas.
  - Conjunto novo (20 respostas de modelos locais e 907 textos de outros trabalhos do projeto): 2 travadas, as duas de verdade, e nenhum texto normal cortado. A primeira parou em 3.200 de 6.486 caracteres; a segunda, em 12.200 de 62.439.
  - Zylos aberto, com um modelo de mentira que repete por 60 s: parou em 0,3 s e o bot terminou a tarefa; travando sempre, o chat diz por quê. Desligado, leu os 60 s (2.959 cópias).
  - Texto repetido pedido de propósito ("escreva 100 vezes") também é interrompido; o aviso manda gravar em arquivo.
  - aceite: uma travada com modelo de verdade, pelo zylos aberto, no PC.
- 🟡 109.3: `crates/zylos-agente/src/momentos.rs` separa as aulas; `POST /trajetorias/aulas` e `zylos-cli rastros aulas` gravam as aulas, as tarefas da prova e o que ficou de fora com o motivo. Só prepara; nada é treinado.
  - Zylos aberto: três execuções com erro e conserto viraram aulas de plano, conserto e encerramento; origem `pessoal` e linha sem `origem` são recusadas.
  - aceite: aulas de tarefas públicas com o professor e o Qwen4 de verdade, três tentativas de cada um.
- ⬜ 109.2: não começou; usa as ferramentas do motor do #740.
