### 2026-12-31 — F94: provas no PC e consertos dos defeitos 342 e 344

Rodada no PC do zylos com o Claude Sonnet fazendo os pedidos, sobre o master 8de42c5f, só com arquivos de teste.

- 94.1 ✅ PDF de 60 páginas: achou a folha 37 e somou a coluna certa; o PDF escaneado respondeu certo.
- 94.2 🟡 PDFs certos, com e sem as alterações à vista. O bot não contou que havia alterações sem aceitar (344); consertado aqui, falta repetir no PC.
- 94.3 ✅ três lugares tarjados, nome fora do texto e dos bytes, original intacto, foto lida.
- 94.4 ✅ `.pptx` de 4 slides aprovado pela conferência de estrutura; o Victor abriu no PowerPoint em 31/12, tudo correto.
- 94.5 ✅ `.doc`, `.xls` e `.ppt`: os seis arquivos certos.
- 94.6 ✅ Photoshop e InDesign certos.

Consertos:

- 342: `ler_word`, `ler_excel` e `ler_powerpoint` aceitam os formatos antigos, e a apresentação aceita os tópicos em lista. Tabela com bordas em PDF passa a seguir os riscos da página. No PDF de 60 páginas, cuja soma levou 11 min 36 s no PC, saem as 60 tabelas com cabeçalho e as 300 linhas, e a soma confere. Em 264 PDFs públicos e de teste, as tabelas achadas foram de 384 para 426, no mesmo tempo, e nenhum arquivo perdeu tabela.
- 344: o resultado do Word para PDF manda avisar a pessoa das alterações sem aceitar. A conferência da leitura não acusa mais o documento que só foi aberto, a não ser que a pessoa peça o documento inteiro.
