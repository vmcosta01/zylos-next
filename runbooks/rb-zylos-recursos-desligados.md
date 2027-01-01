# Runbook: o que vem desligado (rb-zylos-recursos-desligados)

Data: 2026-12-28

## Visão Geral

Vários recursos do zylos nascem desligados, por custo, por segurança ou porque precisam de um dado seu. Em **Preferências, "O que vem desligado"**, cada um aparece com o que faz, por que vem desligado e o que falta para ligar. Quando dá para ligar ali mesmo, há um botão. A mudança vale quando o zylos reabre.

## Nível Senior

- **Registro:** `apps/zylos-gateway/recursos.toml` é a única lista. O gateway e a trava leem o mesmo arquivo.
- **Como liga:** a escolha fica em `<dados>/recursos.json`. Na subida, `recursos::aplicar()` põe o valor na variável de ambiente, antes de o resto do gateway ler.
- **Quem manda:** variável definida no sistema vence a tela. O item aparece travado, com o nome da variável.
- **Segredo:** a API devolve nomes de variáveis, nunca os valores.
- **Outra tela:** recurso que liga em outra parte de Preferências leva `outra_tela = true`. Se o ajuste dele não passa pela variável, `por_outra_tela` (`recursos_api.rs`) diz se está ligado.
- **Trava:** `cargo xtask variaveis` reprova variável `ZYLOS_` lida no código que não esteja no registro nem em `docs/deriva/variaveis-fora-da-tela.txt`, com motivo. Ela não descobre se um recurso do registro passou a nascer ligado: isso se confere no código.

## Nível Pleno

| Rota | Para quê |
|---|---|
| `GET /api/v1/recursos` | lista, com `ligado_agora`, `ligado_depois`, `travado_por` e `falta_variavel` |
| `PUT /api/v1/recursos/:id` com `{"ligado": true}` | liga ou desliga para a próxima abertura |

As duas pedem o administrador da instalação. A mudança fica na auditoria como `recurso.mudar`.

**Recurso novo que nasce desligado:** acrescente um `[[recurso]]` com os textos em português e inglês. Só ponha `botao = true` se ligar não abrir acesso ao computador ou à rede.

**Variável nova que não é recurso desligado:** rode `cargo xtask variaveis --base` e troque `CLASSIFICAR` pelo motivo.

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| Liguei e nada mudou | o zylos ainda não reabriu | fechar e abrir o zylos |
| Item sem botão, com o nome de uma variável | definido no sistema | mudar ou apagar a variável no sistema |
| "recursos.json mal feito" | arquivo editado à mão | corrigir ou apagar `<dados>/recursos.json`; sem ele, nada fica ligado pela tela |

## Nível Júnior

1. Abra **Preferências** e desça até **O que vem desligado**.
2. Leia "Por que vem desligado" antes de ligar.
3. Clique em **Ligar**. Aparece "Vai ligar quando o zylos reabrir."
4. Feche e abra o zylos. O item passa para **Já ligados**.
5. Para voltar atrás, clique em **Desligar** e reabra.

Item do plano coberto aqui: 90.5 (tela do que está desligado).

## Ver também

- [Runbook — zylos-gateway](zylos-gateway.md)
