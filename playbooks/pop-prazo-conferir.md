# POP — conferir prazo processual (Procedimento Operacional Padrão)
**Versão:** 1.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-prazos-e-processos.md / **Público:** pessoa dona do sistema e o próprio agente / **Tempo estimado:** depende do tamanho do caso

## 1. Objetivo
Conferir o prazo de uma intimação ou de um processo.
O resultado é uma estimativa, não um prazo fatal confirmado.

## 2. Pré-condições
- [ ] O zylos está instalado nesta máquina.
- [ ] O número do processo está em mãos, quando a conferência for por processo.
- [ ] O teor da intimação está em mãos, quando a conferência for pelo teor.
- [ ] A chave do DataJud está pronta, quando a conferência for pelo DataJud.

## 3. Procedimento
1. Escolha o caminho pelo que você tem em mãos.
   Se tiver o teor da intimação, vá ao passo 2.
   Se tiver só o número do processo, vá ao passo 4.
   Se tiver a OAB, vá ao passo 5.
2. Leia o teor da intimação.
  O prazo escrito no teor vale mais que a regra geral.
  Se o prazo escrito diferir do prazo da lei, as duas contas aparecem, a mais cedo primeiro.
  Se o prazo não aparecer no teor, o código não oferece um comando para isso.
3. Confira o prazo contra o calendário forense.
  Dias sem expediente: sábado, domingo, feriados nacionais fixos e móveis, e o recesso de 20 de dezembro a 20 de janeiro.
  O vencimento que cai em dia sem expediente passa para o próximo dia útil.
  Se o tribunal tiver feriado local ou suspensão própria, informe isso antes de confiar no resultado.
  Se não houver feriado local informado, o calendário não conhece o que não lhe disseram.
4. Consulte o processo pelo DataJud.
 Rode: `zylos-cli processo <NUMERO>`
  O que deve aparecer: as movimentações novas e os alertas.
  Se aparecer erro de consulta, não trate como "sem novidades".
  Erro de consulta nunca é "sem novidades".
  Se o processo tiver sigilo, o relatório fica na máquina.
  Se o relatório não aparecer, confira a chave do DataJud e rode de novo.
5. Consulte o Diário de Justiça Eletrônico pela OAB.
 Rode: `zylos-cli djen`
  O que deve aparecer: as comunicações novas.
  Se aparecer erro de consulta, não trate como "sem novas".
  Erro de consulta nunca é "sem novas".
  Se nada aparecer, confira a OAB e a UF antes de concluir que não há nada.
6. Se o prazo for de prescrição ou decadência, rode: `zylos-cli prescricao`
  O que deve aparecer: o prazo calculado com cada passo e o artigo, ou "falta prova", ou "depende do juiz".
  Se aparecer "falta prova", junte o que falta e rode de novo.
  Se aparecer "depende do juiz", leia os cenários e não feche o prazo.

## 4. Validação
- O prazo conferido é uma estimativa.
- O prazo escrito no teor vale mais que a regra geral.
- Se as duas contas aparecerem, a mais cedo vem primeiro.
- Erro de consulta nunca é "sem novidades" nem "sem novas".
- O vencimento em dia sem expediente passa para o próximo dia útil.
- Se o processo tiver sigilo, o relatório fica na máquina.

## 5. Como voltar atrás
- O código não oferece um comando para desfazer a conferência.
- A conferência não muda o processo nem o diário.
- Se o resultado estiver errado, confira os dados de entrada e rode de novo.

## 6. Quando parar e pedir ajuda
- Se o prazo escrito no teor não aparecer.
- Se a consulta ao DataJud ou ao DJEN falhar sem explicação.
- Se o processo estiver em segredo e o relatório sair da máquina.
- Se o prazo for de prescrição e aparecer "depende do juiz".
- Se o tribunal tiver feriado local ou suspensão própria não informada.

## 7. Itens cobertos
- 64.2: Monitor do DJEN (`zylos-cli djen`)
- 66.1: Calendário forense. Feriados nacionais (Páscoa calculada), recesso de 20/12 a 2…
- 66.3: `zylos-cli processo <CNJ>` pelo DataJud. Capa e movimentações pela API pública do C…
- 78.3: Calculadora de prescrição e decadência em crates/zylos-juridico: regras do Cód…
- 82.1: Ler o prazo que está na intimação. O prazo escrito pelo juiz (dias, horas, por…

Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.

## Ver também

- [Runbook: prazos, DJEN, processos, autos, sigilo, prescrição (zylos)](../runbooks/rb-zylos-prazos-e-processos.md)
