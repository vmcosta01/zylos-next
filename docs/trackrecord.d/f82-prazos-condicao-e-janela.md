### 2026-12-30 — 82.1: condição na frase anterior e busca do DJEN de 75 dias

- 🟡 "Pague em 15 dias. Não havendo o pagamento, anote-se. Ao credor em 5 dias.": o prazo do credor
  sai com a mesma data e agora com o aviso "só corre depois de outro ato". Só herda a condição quando
  o ato esperado também tem prazo no texto. Teste: `condicao_na_frase_anterior_marca_o_prazo_que_a_continua`.
- 🟡 `zylos djen` voltava no máximo 30 dias, e o painel do dia, 75. Agora os dois voltam 75, e o
  comando avisa quando a última consulta boa é mais antiga do que isso. Testes:
  `janela_cresce_depois_de_dias_sem_consulta` e `avisa_quando_ficou_dia_sem_ler`.
- Falta repetir a consulta real no PC.
