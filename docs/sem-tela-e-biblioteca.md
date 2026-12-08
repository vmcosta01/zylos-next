# Modo sem tela e uso como biblioteca (F37.20)

## `zylos -p`: o zylos dentro de scripts e CI

```sh
zylos -p "rode os testes e diga o que quebrou" --bot dev
zylos -p - --bot dev < pedido.txt                 # pedido pela entrada padrão
zylos -p "extraia os campos" --bot dev --saida json --esquema campos.json
zylos -p "corrija o lint" --bot dev --modo aceitar_edicoes --max-usd 0.50 --max-passos 30
zylos -p "acompanhe o build" --bot dev --saida fluxo   # uma linha JSON por evento
```

O pedido vai ao gateway (`POST /api/v1/bots/:bot/executar`) e a CLI acompanha sem perguntar
nada no terminal. O bot vem de `--bot` ou de `ZYLOS_BOT`.

| Opção | O que faz |
|---|---|
| `--saida texto` | padrão: só a resposta final em stdout; avisos em stderr |
| `--saida json` | um objeto: `estado`, `motivo_fim`, `resposta`, `resposta_estruturada`, `erro`, `gasto`, `pendentes`, `codigo_saida` |
| `--saida fluxo` | linhas JSON: `{"tipo":"inicio"}`, uma `{"tipo":"mensagem"}` por mensagem nova (com `texto` e as `linhas` das chamadas de ferramenta) e `{"tipo":"fim",...}` com o mesmo conteúdo do `json` |
| `--esquema arquivo.json` | esquema JSON da resposta final (37.10); ela volta em `resposta_estruturada` |
| `--max-usd`, `--max-passos`, `--max-segundos` | tetos desta execução |
| `--modo`, `--modelo`, `--objetivo` | modo de permissão (37.4), modelo só para este pedido (37.23), condição de término (37.8) |

Códigos de saída fixos:

| Código | Quando |
|---|---|
| 0 | concluiu |
| 1 | falhou (erro do provedor, recusa, sem evidência, formato inválido...) |
| 2 | parou à espera de uma pessoa (aprovação ou pergunta): siga com `zylos bot decidir` / `zylos bot responder` |
| 3 | bateu num teto (passos, tempo ou dólar) |
| 4 | cancelada |
| 5 | erro de uso ou de conexão com o gateway |

Para CI sem ninguém olhando, use `--modo sem_perguntar` só em ambiente descartável; com
`--modo plano` o bot só planeja.

## `zylos-agente` como biblioteca

O laço do agente é um crate Rust comum. Um programa monta o agente com o cérebro (provedor),
as ferramentas e o que quiser por cima, e decide as aprovações por código:

```rust
use std::sync::Arc;
use zylos_agente::{Agente, Decisao, PedidoExecucao};
use zylos_ferramentas::{Cancelamento, Registro};

let agente = Agente::novo(cerebro, Registro::padrao_do_ambiente(&|k| std::env::var(k).ok()))
    .com_ganchos(ganchos)          // as mesmas regras do dono (37.3)
    .com_revisor(meu_revisor);     // primeira triagem das aprovações (RevisorAprovacao)

let mut e = agente.executar(pedido, Cancelamento::new()).await;
while e.estado.aguardando() {
    // Aprovação por código: olhe e.pendentes e decida.
    let d = Decisao { aprovar: true, motivo: None, quem: Some("meu-script".into()), resposta: None };
    agente.retomar(&mut e, d, Cancelamento::new()).await?;
}
println!("{:?}: {:?}", e.estado, e.resposta);
```

- **Sessões**: a `Execucao` é serializável (serde); guarde e retome com `executar_existente`.
- **Formato e objetivo**: `e.pedir_formato(esquema)` e `e.pedir_condicao("...")` antes de rodar.
- **Limites e modo**: `e.limites` e `e.trocar_modo(...)`.
- **Eventos**: `com_observador` recebe cada `EventoAgente` (passo, ferramenta, fim).
