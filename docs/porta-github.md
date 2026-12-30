# Porta do GitHub (F43: 43.1, 43.2, 43.3, 43.7)

Um comentário "@zylos ..." numa issue ou PR, de uma pessoa autorizada, vira tarefa do
coordenador de um projeto e recebe uma resposta só, na própria issue/PR.

## Ligar

Sem `<dados>/porta-github.toml` a porta fica desligada. O gateway precisa de
`ZYLOS_PRS_GITHUB_TOKEN` (o token próprio do zylos, que os agentes não veem; sem ele vale
`ZYLOS_GITHUB_TOKEN`; nunca o login da pessoa).

```toml
# <dados>/porta-github.toml
intervalo_s = 60          # mínimo 20
[[repo]]
nome = "dono/repo"
projeto = "zylos"         # projeto cujo coordenador recebe as tarefas
tenant = "local"          # opcional
```

Os dois arquivos valem inteiros ou não valem (F60.13): um campo com nome errado ou qualquer
outro erro faz o zylos ignorar o arquivo novo inteiro, manter a última versão válida e avisar
uma vez no log. Sem versão válida anterior, a porta fica parada até o arquivo ser corrigido.

## Quem pode pedir (43.2)

`<dados>/quem-pode.toml`; sem o arquivo ninguém gera tarefa.

```toml
[[regra]]
lugar = "github:dono/repo"   # ou "telegram:<id do chat>" ou "direta"
pessoa = "login"             # ou "*" para qualquer pessoa
nivel = "explicito"          # "explicito" | "inferido" | "ignorar"
```

- Explícito: gera tarefa só quando a pessoa chama o `@zylos`.
- Inferido: chamando, gera; sem chamar, só fica registrado "aceitaria" (o trabalho proativo
  começa em observar, 43.5).
- Ignorar: nunca gera.
- A regra com o login exato vence a de `*`; entre iguais vale a mais restritiva.
- Robô e CI nunca autorizam, mesmo listados: conta `[bot]`, `user.type = "Bot"`,
  `github-actions`, `dependabot`, `renovate`, `copilot`.

Cada decisão (de quem chamou o zylos ou que gerou tarefa) vai, com o motivo, para
`<dados>/porta-github/decisoes.jsonl`.

## Texto citado não é pedido (43.3)

Só o texto que a própria pessoa escreveu pode virar pedido. Linhas com `>`, resposta de e-mail
("Em ..., Fulano escreveu:", "On ... wrote:") e encaminhamento ("Forwarded message",
"Mensagem encaminhada") entram na tarefa só como contexto. Imagens contam só se estão no texto
próprio (e só `https://`).

## Uma resposta só

- Cada evento tem id fixo (`issue:<id>` ou `comentario:<id>`, o id do GitHub): editar o
  comentário não gera outro pedido. Os ids vistos ficam em `<dados>/porta-github/estado.json`.
- A resposta leva o marcador escondido `<!-- zylos-pedido:<id> -->`. Antes de criar a tarefa e
  antes de responder, o fio é lido: achou o marcador, não faz de novo (vale depois de reiniciar
  sem o estado).
- Resposta que não chegou (rede caiu) fica em `a_responder` e é tentada a cada consulta.
- Quando a tarefa termina, o "Recebi" do zylos é trocado pelo resultado, no mesmo comentário
  (57.15). Se ele não for achado ou não puder ser editado, o resultado sai num comentário novo.
- Na primeira consulta o histórico antigo não vira trabalho.

## Vaga da pessoa (43.7)

Com `max_simultaneas` na cota do tenant, o trabalho automático (conversas abertas pelo
coordenador, avaliação, pedidos da porta) para uma vaga antes da cota; a última vaga fica
para pedido de pessoa (chat, API, coordenador respondendo). A cota continua sendo o teto de
todos. Com cota 1 não há o que reservar: a única vaga é de quem chegar primeiro.

## Código

- `crates/zylos-prs/src/pedido.rs`: separar texto próprio de citado, eventos, marcador.
- `crates/zylos-prs/src/quem_pode.rs`: a lista de quem pode pedir.
- `crates/zylos-prs/src/forja.rs`: `eventos_desde` e `comentarios` na API REST.
- `apps/zylos-gateway/src/porta_github.rs`: a consulta, o estado e a ligação com o coordenador.
- `apps/zylos-gateway/src/cotas.rs`: `Vaga`.
- Credenciais isoladas do git e a ferramenta `github.gh` (43.4): ver `docs/agente.md`.
