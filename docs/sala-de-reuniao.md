# Sala de reunião quando a internet cai

A página da sala volta sozinha depois de uma queda (F78.10). Quem já tinha sido aprovado recebe
um passe secreto, que fica só na memória da página. Se a conexão cair, a página mostra "A conexão
caiu. Voltando para a reunião…" e tenta de novo por 2 minutos.

- O passe vale uma volta, por até 2 minutos depois da queda, só naquela sala. A cada volta a
  pessoa recebe outro. Não gasta o convite nem pede nova aprovação do dono.
- Quem o dono tirou da sala não volta com o passe.
- Trocar de Wi-Fi para 4G conta como queda: leva uns 25 segundos para o sistema perceber que o
  endereço antigo morreu.
- Se quem caiu foi o dono, a gravação e o agente que ouve param, como em qualquer saída, e ele
  precisa ligá-los de novo.
- Passados os 2 minutos, ou se a página for fechada, é preciso entrar pelo link.

## Laboratório de internet ruim

`tests/zylos-rede-ruim` sobe o gateway de verdade numa rede simulada com
[patchbay](https://github.com/n0-computer/patchbay) (MIT/Apache-2.0, só para teste) e confere que
os participantes voltam a se ouvir com Wi-Fi fraco, queda curta, queda longa e troca de rede.
Precisa de Linux, `tc` e `nft`:

```bash
ZYLOS_REDE_RUIM=1 cargo test -p zylos-rede-ruim
```
