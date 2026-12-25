# Segunda conferência da F29 etapas E a G

**Alvo:** as correções listadas em `f29-audit.md`. **Auditor:** Fable 5.2 em conversas novas, só leitura, sobre o diff das correções e dos testes. **Data:** 24/12/2026. **Resultado:** as cinco correções de código foram dadas como aplicadas; o auditor manteve um pedido de mudança, recusado abaixo.

O auditor lê texto e não roda programas. Os testes citados foram rodados por quem gerou o código, e o CI do PR roda de novo.

| # | Mudança | Conferência |
|---|---|---|
| 1 | Aparelho travado não decide | Aplicada; o teste exige 403 antes de destravar |
| 2 | 1.200 pedidos por minuto por aparelho | Aplicada; o teste enche o limite de um aparelho e confere que o outro continua |
| 3 | `mobile.*` é conteúdo externo | Aplicada em todas as ferramentas |
| 4 | Aviso de conexão pela internet | Aplicada. Na primeira leitura saiu "parcial", porque o registro e o painel estavam em partes diferentes; relida com os arquivos juntos, confirmada |
| 5 | Texto e nomes no SEGURANCA.md | Não passou pelo auditor; conferida por busca de cada nome no código |
| 6 | Parar cedo não derruba o app | Aplicada; sem teste automático |

## Pedido recusado

- **O aviso de conexão pela internet some quando o gateway reinicia, porque fica só na memória.** É verdade e está escrito no código. O aviso volta na próxima conexão pela internet, e a conexão fica no registro de auditoria. Guardar no banco deixaria o aviso aceso para sempre depois de a pessoa fechar a porta no roteador.

## Depois do teste no Android simulado (25/12/2026)

A primeira rodada completa no emulador achou defeitos que a leitura não tinha mostrado. O Fable 5.2 leu cada correção.

| Defeito | Correção |
|---|---|
| O teclado do zylos contava como app proibido e parava o bot no primeiro campo | O teclado, e só ele, sai da conta: teste `teclado_do_zylos_pode_e_o_app_nao` |
| Caixa de texto das Configurações recusada por não ter título | Herda o título da tela de trás, menos senha; caixa de confirmação segue recusada |
| O botão Parar ficava recolhido no aviso | O canal do aviso passou a importância normal, sem som |
| Ler a tela no meio de uma troca de tela era recusado | Só a leitura espera, até 1 s: teste `troca_de_tela_a_leitura_espera_e_o_toque_nao` |
| As abas do app ficavam atrás dos botões do Android | A tela respeita as barras do sistema e o teclado |
| Aviso falso de "Conexão perdida" | A situação do computador passa pelo filtro do celular |

Dos 10 apontamentos da primeira leitura, um valeu (ler o título sem a cópia guardada). Os outros não se confirmam no código: o título só é gravado e lido dentro da mesma trava, e a caixa sem campo de texto não herda título.
