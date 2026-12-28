### 2026-12-28 — F90 (código): 90.5, tela do que nasce desligado

- **90.5** Preferências ganha "O que vem desligado": 55 recursos em 65 variáveis, cada um com o que faz, por que vem desligado e o que falta. O registro é um só (`apps/zylos-gateway/recursos.toml`). Os que são só liga e desliga têm botão, que vale quando o zylos reabre e fica na auditoria; os que já têm tela própria apontam para ela. Nada liga sozinho.
- `cargo xtask variaveis`: variável `ZYLOS_*` nova no código que não está no registro nem na lista com motivo reprova o PR. A lista `docs/deriva/variaveis-fora-da-tela.txt` tem 307 variáveis que não são interruptor, cada uma com o motivo.
- Jornada nova no navegador, em português e inglês, dentro das 52 do teste do cockpit.
- Defeito antigo achado por ela e corrigido: sair da conversa no instante errado fazia um quadro de animação ler um elemento já descartado, e a tela inteira parava.
- Sem causa achada: "closure invoked recursively or after being dropped" apareceu 2 vezes em cerca de 20 rodadas do navegador (a primeira junto com o defeito acima). Em 13 rodadas instrumentadas não voltou.
- 90.1: a trava acusava como solta uma função chamada pelo nome do método (`FilaAvisos::chegou`). Corrigida; a lista antiga caiu para 744.
- 90.4: o bot `estudioso-repositorios` parava aos 600 s do padrão, achado no ensaio da prova com modelo de mentira. Agora tem 3.600 s.
- Rascunhos por `claude-gpt-6.3-astra`, acabamento por Claude Opus 5.6; revisão por `claude-opus-5-6`, pela GhostCLI, em cinco pedidos. Corrigidos: o leitor de variáveis errava com aspas escapadas e `//` em endereço, e a tela mostrava estado errado para recurso com ajuste em arquivo próprio.

**Para a fila de merge:** na tabela da F90, a 90.5 passa a 🟡; no resumo, F90 fica com 4 em andamento e 1 não começada.

| 90.5 | Tela do que está desligado, com o motivo e o que falta… | 🟡 | (este PR) | Em `apps/zylos-gateway/recursos.toml`, `apps/zylos-gateway/src/recursos.rs` e `xtask/src/variaveis.rs`: 55 recursos e a trava de variável fora da tela. | aceite: ligar e desligar pela tela no PC vale depois de reabrir. |

Em `docs/deriva/documentos-por-item.txt`, depois da 90.4:

```
90.5 runbooks/rb-zylos-recursos-desligados.md
```
