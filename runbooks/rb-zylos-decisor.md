# Runbook: zylos-decisor (F77.1 a F77.4)

**Escopo:** ligar, conferir e desligar o decisor em modo sombra, e julgar se ele já pode trocar uma regra.
**Código:** `crates/zylos-decisor` (núcleo, sombra, registro e portão), `apps/zylos-gateway/src/decisor_sombra.rs` (ligação no gateway) e `apps/zylos-cli/src/decisor.rs` (`zylos-cli decisor`). Explicação geral: [docs/decisor.md](../docs/decisor.md).

## Ligar em modo sombra

1. Crie um bot chamado `decisor` (ou outro nome, informado em `ZYLOS_DECISOR_BOT`) com o provedor `ghostcli` e o modelo `z-ai/glm-5.3-flash`.
2. Suba o gateway com `ZYLOS_DECISOR=sombra`.
3. Sem o bot ou com o provedor fora do ar, o gateway segue normalmente, sem decisor.

Em modo sombra nada muda nas decisões: as regras continuam decidindo e o decisor só grava o que teria escolhido. Nos pontos de segurança (juiz, detector de injeção e risco de comando) ele nunca manda.

## Conferir

- Registros: pasta `decisor/` dos dados do gateway, um `decisor-AAAA-MM-DD.jsonl` por dia, com o estado já mascarado.
- Fila cheia (256 casos) descarta casos novos sem atrasar o caminho principal; erro ou pânico do decisor perde só aquele caso.

## Julgar e exportar

```bash
zylos-cli decisor portao --pasta ~/.zylos/decisor
zylos-cli decisor exportar --pasta ~/.zylos/decisor --saida ./treino-decisor
```

O portão dá, por ponto, Trocar, Manter, PoucosDados ou SóOpinião (pontos de segurança). Trocar exige acerto e calibração melhores que a regra e ganho que passe o teste anti-sorte.

## Desligar

Tire `ZYLOS_DECISOR` (ou ponha outro valor) e reinicie o gateway. Os registros já gravados ficam na pasta.
