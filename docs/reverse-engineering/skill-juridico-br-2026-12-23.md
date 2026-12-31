# Skill-Juridico-BR: o que serve para o zylos (23/12/2026, virou a F83)

Data: 2026-12-23. Repositório: https://github.com/cgamboa-fisher/Skill-Juridico-BR, commit ebbf458 (versão 0.3.1). Comparado com o zylos-next no master 1538979b. Todos os arquivos relevantes foram lidos por inteiro.

**Licença:** não há licença aberta (só um aviso de uso "as-is" no README). Usamos as ideias, nunca o texto nem o código.

## O que é

Dois roteiros em português para o Claude: direito societário (contratos, acordo de sócios, compra de empresa, startups, LGPD, tributação) e direito de família (divórcio, partilha, pensão, guarda). Junto vem uma biblioteca em Python que devolve o contrato em Word com **marcas de revisão**, o "controlar alterações" que o outro escritório espera receber.

O zylos já é mais forte em processo judicial: citação conferida no texto da lei, prazos, DJEN, DataJud, TJES, prescrição, sigilo e revisão por modelos diferentes. O repositório é mais forte em **contratos**, assunto para o qual não achei nenhum item no plano do zylos (as fichas da F82 são de peças de processo).

## Defeito do zylos achado nesta comparação

Montei um contrato pequeno em Word com alterações marcadas pela "outra parte" e passei pelo leitor do zylos (`crates/zylos-rag/src/formatos.rs::docx`, usado ao importar documentos).

- O arquivo dizia: multa de ~~2%~~ **20%**. O zylos leu "A multa é de 20% do contrato", sem nenhum aviso de que alguém mudou.
- Uma cláusula movida de lugar apareceu duas vezes.
- Pela leitura do código, também se perdem os comentários, as notas de rodapé e os números automáticos das cláusulas ("5.2").

Para um advogado isso é grave: o bot analisa o contrato como se a mudança da outra parte sempre tivesse estado ali.

## Pontos fracos deles, que não devemos repetir

- **Textos que se contradizem.** Um arquivo avisa que o divórcio em cartório com filhos menores deixou de ser proibido; o roteiro de divórcio ainda lista "inexistência de filhos menores" como requisito. O de sociedades traz a regra certa para administrador não sócio e, na linha seguinte, a antiga (2/3 do capital). Conferi no art. 1.061 do Código Civil: depois de integralizado o capital, basta mais da metade.
- **Separação obrigatória aos 70 anos** aparece sem a decisão do STF no Tema 1.236, que permite afastá-la por escritura pública. ([notícia do STF](https://noticias.stf.jus.br/postsnoticias/separacao-de-bens-em-casamento-de-pessoas-acima-de-70-anos-nao-e-obrigatoria-decide-stf/))
- **A conferência do Word olha só o texto visível.** Pela leitura do código, trocar um trecho que passa por cima de uma nota de rodapé apaga a referência da nota sem acusar erro. Não executei a biblioteca deles.
- **Sem testes automatizados** no repositório, nem contratos de exemplo. Eles descrevem testes feitos à mão.
- Não usar: bloqueio de tarefas pelo nome do modelo e revisão humana obrigatória, contrária à regra do Victor.

## F83 "Contratos de ponta a ponta" (7 itens, ~32 dias)

| # | O que fazer | Prioridade | Dias |
|---|---|---|---|
| 83.1 | **Ler o contrato como ele é.** O leitor de Word mostra o que foi incluído, excluído e movido, por quem e quando, além dos comentários, notas de rodapé e números das cláusulas. Se há marcas, o bot avisa. Onde: `zylos-rag/src/formatos.rs`. Aceite: o contrato de teste mostra "2% → 20%, por Outra Parte", a cláusula movida uma vez só e os números iguais ao gabarito gravado uma vez a partir do LibreOffice (os testes não dependem dele). | P0 | 4 |
| 83.2 | **Devolver o contrato com marcas de revisão.** Altera, inclui, exclui e comenta no próprio arquivo, em nome do advogado, sem tocar nas marcas dos outros. Saem duas versões: com marcas e limpa. Onde: crate novo, em Rust. Aceite: recusar as nossas marcas devolve o original, inclusive notas, campos e formatação; aceitar devolve o texto novo; os arquivos de teste têm tabela, nota de rodapé, campo de remissão e marcas de outro autor; nenhuma cláusula muda de número sem querer; os arquivos de teste abrem no Word do PC. | P1 | 10 |
| 83.3 | **Comparar duas versões sem marcas.** Mostra o que mudou entre a versão enviada e a devolvida, também o que a outra parte não marcou. Aceite: 10 pares com mudanças escondidas (número, prazo, "não" retirado), todas achadas. | P1 | 4 |
| 83.4 | **Revisar cláusula a cláusula, de um lado declarado.** Para cada cláusula: risco para o seu cliente, fundamento conferido pelo `zylos citacoes`, redação sugerida e uma segunda opção para negociar. Se o lado não foi dito, a IA escreve a suposição e segue. Vale para contratos; a estratégia da 82.8 continua sendo a dos processos. O resultado alimenta a 83.2. Aceite: 12 contratos fictícios com defeitos plantados e gabarito separado, 3 rodadas cada, juiz de outro modelo. | P1 | 6 |
| 83.5 | **Lista de regras vencidas.** Frases que os modelos repetem e já não valem (quórum de 3/4 na limitada, EIRELI, divórcio em cartório proibido com filhos menores), cada uma com a regra atual, a fonte oficial e a data da conferência. Completa a conferência de vigência que já existe (66.5 e 66.7), que depende de haver artigo citado. Onde: `verificar.rs`. Aceite: 20 frases vencidas acusadas e 20 corretas sem alarme. | P1 | 3 |
| 83.6 | **Fichas de contratos, sociedades e família.** No formato das fichas da F82: contrato social, acordo de sócios, prestação de serviços, confidencialidade, divórcio, partilha, pensão, guarda. A de contratos cobre a transição do IBS e da CBS na cláusula de preço. Escritas do zero, com artigos conferidos. Depende da 82.4. | P2 | 3 |
| 83.7 | **Da proposta comercial ao contrato.** Cada campo da proposta vai para a cláusula certa, e o que falta aparece como lacuna, nunca inventado. Aceite: 5 propostas de exemplo, zero dado inventado. | P2 | 2 |

P0: 4 dias. P1: 23 dias. P2: 5 dias.

**Ordem:** 83.1 (defeito), 83.5, 83.2, 83.3, 83.4, depois as P2.

Os dias são estimativas de trabalho, sem medição.

## Como foi feito

Leitura por Sonnet 5.5 e GPT 6.3 Astra na GhostCLI, conferência de Opus 5.6 no código e nas leis (cópia ctresb/leis dos textos legais, de 09/12/2026, porque o Planalto não respondeu daqui), revisão por Opus 5.6. Da revisão entraram os ajustes nos critérios de aceite da 83.1 e da 83.2 e a separação em relação à F66 e à F82. Não acatei que a 83.4 repete a F82, porque lá só há peças de processo. As demais afirmações legais deles não foram conferidas uma a uma.
