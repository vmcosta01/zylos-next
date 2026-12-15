# F45.6 — verificador de citações literais contra a fonte guardada, ligado aos recibos

Anexos: `crates/zylos-agente/src/recibos.rs` (inteiro), `crates/zylos-agente/src/lib.rs` (só as linhas `pub mod` do começo).

## Regra
Uma citação na resposta final é um trecho entre aspas (`"..."` ou `“...”`, 3 palavras ou mais) seguido, em até 20 caracteres, de um recibo `r-xxxxxxxx` (ex.: `"o prazo vence em março" [r-1a2b3c4d]`). Ela precisa estar, palavra por palavra e na mesma ordem, no resultado da ferramenta daquele recibo.

## O que fazer
1. Módulo novo `crates/zylos-agente/src/citacao_literal.rs`:
   - `pub fn palavras(t: &str) -> Vec<String>`: minúsculas, sem acento (á→a, ç→c etc.), separa em tudo que não é letra/dígito.
   - `pub enum Falha { NaoEncontrada, CorteTiraNegacao(String) }` e `pub fn conferir(fonte: &str, citacao: &str) -> Result<(), Falha>`:
     - a citação pode ter cortes `...` ou `…`: cada pedaço entre cortes precisa aparecer na fonte como sequência contígua de palavras, e os pedaços em ordem crescente na fonte;
     - um corte não pode pular uma negação: se as palavras da fonte entre dois pedaços (o trecho cortado) contêm `nao`, `nunca`, `jamais`, `nem`, `sem` ou `ninguem` (depois de `palavras`), é `CorteTiraNegacao(palavra)`;
     - nada encontrado → `NaoEncontrada`.
   - `pub fn citacoes_com_recibo(resposta: &str) -> Vec<(String, String)>`: pares (texto citado, recibo curto em minúsculas), pela regra acima.
2. Em `recibos.rs`:
   - `Marca` ganha `CitacaoNaoLiteral { recibo: String, citacao: String, motivo: String }` (citação cortada em 120 caracteres; motivo "não está na fonte" ou "o corte tira a negação: <palavra>").
   - Em `verificar`, depois das marcas de hoje: para cada par de `citacoes_com_recibo(resposta final)` cujo recibo é válido (um dos `validos`), pegue o texto do resultado daquela chamada (as partes de texto de `Mensagem::ResultadoFerramenta` com o mesmo `id_chamada`, sem a parte do recibo) e confira; falha vira a marca. Recibo inválido já vira `CitacaoInventada` hoje: não duplique. Resultado compactado: não confira (não dá para provar).
   - Use a mesma forma de achar a resposta final que `verificar` já usa para `FerramentaQueNaoRodou`.
3. Testes (no módulo novo e em recibos.rs, como os testes que já existem lá montam uma Execucao assinada): citação certa passa; inventada marca; pedaços fora de ordem marcam; corte que remove "não" marca `CorteTiraNegacao("nao")`; corte sem negação passa; citação com acento diferente da fonte passa.
