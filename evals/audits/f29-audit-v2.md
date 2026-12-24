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
