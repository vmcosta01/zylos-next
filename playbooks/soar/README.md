# Playbooks SOAR de exemplo (F21.7)

Cada arquivo é um **fluxo** (`zylos-fluxos`) com gatilho `incidente`. O gateway embute todos e os oferece em
`GET /api/v1/soar/modelos`; `POST /api/v1/soar/modelos/<id>/instalar` grava uma cópia nos fluxos do tenant.
Como ligar uma origem: [`pop-soar-ligar-origem.md`](../pop-soar-ligar-origem.md). Operação:
[`rb-zylos-soar.md`](../../runbooks/rb-zylos-soar.md).

| Arquivo | Gatilho | O que faz | Precisa de |
|---|---|---|---|
| `alerta-de-saude.json` (`soar-alerta-de-saude`) | `origem == "sentinela" && categoria == "remediacao_sentinela" && severidade >= "alta"` | Avisa no Telegram que o Sentinel achou algo grave na saúde do gateway; não muda nada | Telegram; nada de origem (vem do Sentinel) |
| `ci-falhou.json` (`soar-ci-falhou`) | `origem == "github" && categoria == "falha_ci" && severidade >= "alta"` | Bot `investigador` lê o log e o playbook abre issue com o laudo | Origem `github`, `GITHUB_TOKEN`, bot `investigador` ([exemplo](../../docs/exemplos/bots/investigador/)) |
| `segredo-vazado.json` (`soar-segredo-vazado`) | `origem == "egress" && categoria == "segredo_vazado"` | Pede aprovação, revoga a chave no cofre e avisa no Telegram | Telegram; nada de origem (vem do egress) |
| `site-fora-do-ar.json` (`soar-site-fora-do-ar`) | `categoria == "site_fora" \|\| titulo contem "fora do ar"` | Bot `investigador` confere a página e o playbook avisa no Telegram com o laudo | Origem `monitor` (ou outra), Telegram, bot `investigador` |
| `zylos-doente.json` (`soar-zylos-doente`) | `origem == "sentinela" && severidade >= "alta"` | O agente que cuida do zylos: acha a causa nos registros, avisa, reinicia sozinho o que travou (até 2 vezes em 24 horas) e, nos outros casos em que reiniciar ajuda, pede o sim antes ([POP](../pop-zylos-doente.md)) | Nada: instala-se sozinho na primeira partida. Telegram para o aviso; bot `investigador` para o palpite |

`soar-alerta-de-saude` e `soar-zylos-doente` escutam os mesmos incidentes: com os dois instalados chegam dois avisos.

Testados ponta a ponta em `apps/zylos-gateway/tests/soar_api.rs` (servidores falsos de modelo, Telegram e GitHub)
e validados no teste `modelos_validos` de `soar_api.rs`.
