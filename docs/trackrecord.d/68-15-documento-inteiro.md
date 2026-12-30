### 2026-12-30 — F68/68.15: ler o documento inteiro numa chamada e mostrar o trabalho feito quando o tempo acaba

- 68.15 🟡 Prova no PC com o Sonnet, PDF inventado de 340 páginas (170 partes), lido pelo `pdftotext` do Git para Windows: achou os fatos do meio e do fim e avisou quando sobrou parte sem ler. Ao somar um campo do documento todo, leu as 170 partes, com contagem e soma certas por lote, mas o tempo acabou antes da resposta.
- Causa: o bot não sabia que uma chamada só traz o texto inteiro dentro de um programa. Pediu as partes uma a uma, bateu no limite de 50 chamadas e seguiu em lotes. Agora a ficha de `documentos.abrir`, a leitura direta cortada e o erro do limite dizem como fazer.
- O "Não terminei" mostrava só o último lote e uma frase vencida. Agora diz quanto foi lido de cada documento, mostra o resultado de cada programa (até os oito últimos) e marca como desatualizado o texto escrito antes deles.
- Testes em `documento_inteiro.rs`, `documentos_lidos.rs` e `resumo.rs`. Revisão pelo GPT-6.3 Astra; um achado era real e foi corrigido.
- aceite: repetir a soma no PC, com um modelo real entregando a resposta de um PDF de mais de 300 páginas lido inteiro.
