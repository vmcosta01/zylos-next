# Bancos Access de teste

Cada `NOME.mdb.gz` tem um `NOME.esperado.gz`: o que o Jackcess 5.0.4 (Java, outro leitor) leu do
mesmo arquivo, num formato de texto simples. Nenhum tem dado de pessoa.

- `sintetico`: gerado pelo próprio Jackcess, com valores inventados. Tem o que os outros não têm:
  memo em corrente e maior que 1 MB, datas antes de 1900, registro que mudou de página, mapa de
  páginas em mais de uma página e 700 linhas.
- Os outros foram feitos pelo Access 97, 2000 e 2003 e vêm dos testes do
  [Jackcess](https://sourceforge.net/p/jackcess/code/HEAD/tree/jackcess/trunk/src/test/data/),
  licença Apache 2.0, Copyright (c) Health Market Science e James Ahlborn. Sem mudança, só
  comprimidos.
