VEREDITO: reprovado

1. `examples/tests/ensaio.rs`, linha ~148 (`checkpoint_e_retomada`): chave do `match` não fechada, falta `});`. Erro de compilação.
Correção: `Some(r) => Volta::Texto(format!("São {r}.")), });`

2. `examples/tests/ensaio.rs`, linha ~150 (`checkpoint_e_retomada`): o roteiro usa `"matematica.calcular"`, mas a spec exige parar em `AguardandoAprovacao`. Como `sempre` aprova essa ferramenta automaticamente, o agente conclui e nunca para. O teste falhará no `assert_eq!(e.estado, EstadoExecucao::AguardandoAprovacao)`.
Correção: remova a ferramenta da lista `sempre` ou use uma ferramenta fictícia que exija aprovação manual.

3. `examples/tests/ensaio.rs`, linha ~197 (`edicao_de_plano`): usa literais `"plano.escrever"` e `"plano.atualizar"`. A spec manda usar as constantes `zylos_ferramentas::PLANO_ESCREVER` e `zylos_ferramentas::PLANO_ATUALIZAR`.
Correção: `nome: zylos_ferramentas::PLANO_ESCREVER.into(),`

4. `examples/tests/ensaio.rs`, linha ~236 (`espera_estruturada`): bloco `tokio::spawn` aberto com `{` mas sem `});` de fechamento. O código seguinte (`let tem = quadro.esperar...`) fica dentro do spawn, gerando erro de escopo/compilação.
Correção: adicione `});` após `q.enviar(...).unwrap();`.

5. `examples/tests/ensaio.rs`, linha ~236 (`espera_estruturada`): a spec pede que `enviar` seja chamado "de 'a' para 'b' sem mensagem". O código passa `Some("mensagem de teste")`.
Correção: `q.enviar("a", Some("b"), "", None).unwrap();` (ou adapte à assinatura real passando vazio/None).

6. `examples/tests/ensaio.rs`, linha ~136 (`falha_do_provedor`): a spec exige verificar se o número de chamadas ao cérebro é finito (≤ 5). Não há contador nem assert para isso.
Correção: envolva `CerebroFalha` num `Arc<AtomicUsize>` incrementando no `pensar` e faça `assert!(chamadas.load(Ordering::SeqCst) <= 5);`.

7. `examples/tests/ensaio.rs`, linha ~246 (`bloqueio_em_trabalho_pousado`): a spec diz "ambos leem o mesmo arquivo (registrar_leitura com o mesmo conteúdo)", mas o código escreve o arquivo via `std::fs::write` antes. Se a API lê o disco internamente, está correto, mas se apenas registra o buffer passado, o `std::fs::write` é inútil. Verifique a assinatura de `registrar_leitura`.