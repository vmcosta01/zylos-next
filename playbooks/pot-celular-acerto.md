# POT: acerto no celular
**Versão:** 1.0.0 / **Data:** 2026-12-25 / **Runbook relacionado:** runbooks/rb-zylos-celular.md

## 1. Propósito
Este documento mede o acerto do celular no zylos.
Ele usa as telas de avaliação do F29 e as tarefas no emulador.
Ele não mede o pareamento nem a porta do celular.

## 2. Quando executar
Execute quando o código do celular mudar.
Execute antes de dizer que o celular está pronto.
Execute no emulador, não em aparelho real.

## 3. Procedimento
1. Gere as telas de avaliação com `cargo xtask telas-mobile`.
2. Rode as tarefas no emulador com `cargo run -p zylos-exemplos --example tarefas_celular`.
3. Para só conferir o arquivo das tarefas, rode `cargo run -p zylos-exemplos --example tarefas_celular -- --so-validar`.
4. Guarde a saída literal de cada comando.

## 4. O que é medido
| Item | O que se mede |
|---|---|
| 29.D1 | Telas de avaliação geradas em `evals/mobile/telas/` |
| 29.D2 | Localização pela árvore, depois pelo OCR, depois pela coordenada |
| 29.D3 | Verificação depois da ação e modo cuidadoso |
| 29.D4 | 10 tarefas no emulador, nos modos rápido e cuidadoso |
| 53.2 | Dump repetido com XML validado, até 3 tentativas |
| 53.5 | Modo cuidadoso só aceita "concluído" com prova lida na tela |
| 53.6 | Esperar a tela assentar antes de ler |
| 53.7 | Responder pergunta pelo par rótulo-valor |
| 53.10 | Gesto pronto para abrir o painel rápido |
| 53.11 | Tocar interruptores pela borda direita |
| 53.12 | Reler a tela depois de tocar OK, Salvar ou Confirmar |
| 53.13 | Bloquear a mesma ação repetida |

## 5. Metas
| Meta | Origem |
|---|---|
| Localização de 95% ou mais | 29.D2 |
| 20 telas rotuladas e linha de base | 29.D1 |
| 10 tarefas no emulador com o relatório gravado | 29.D4 |

## 6. Registro
Guarde a saída literal de cada comando.
Não estime número.
O resultado das tarefas vai para `evals/mobile/tarefas-resultado.json` e `evals/mobile/tarefas-resultado.md`.

## 7. Armadilhas
Os itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real.
A linha de base de 29.D1 só usa a árvore: 14 de 20.
A localização de 29.D2 deu 20 de 20, mas falta execução real.
A rodada 7 no emulador deu 50 de 60.

## 8. Itens cobertos
- 29.D1
- 29.D2
- 29.D3
- 29.D4
- 53.2
- 53.5
- 53.6
- 53.7
- 53.10
- 53.11
- 53.12
- 53.13

## Ver também

- [Runbook: Celular Android pareado com o zylos](../runbooks/rb-zylos-celular.md)
