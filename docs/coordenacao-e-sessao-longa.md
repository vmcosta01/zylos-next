# Coordenação de agentes e sessões longas (F34.3 e F34.19)

Duas peças para quando mais de um agente, ou muitas sessões seguidas, trabalham no mesmo
repositório (bot com `[agente.espaco] pasta` aprovada).

## Coordenação no mesmo repositório (F34.3)

Ideia do jcode (`file_activity.rs`, MIT) e do DeskcommCRM (briefing de passagem). Código em
`crates/zylos-agente/src/coordenacao.rs`; o gateway tem um quadro só (`ExecucoesState::coordenacao`)
e liga em todo agente (`Agente::com_coordenacao`).

O quadro guarda, por arquivo, a versão que cada agente conhece (a que leu com `arquivos.ler` ou a
que ele mesmo gravou). Com isso:

| O que acontece | Efeito |
|---|---|
| A grava um arquivo que B leu | B recebe um aviso com o diff da versão que conhece para a nova. O laço entrega antes da próxima chamada ao modelo, junto do último resultado de ferramenta, e grava um passo `coordenacao` (aparece na linha do tempo do cockpit). Várias gravações de A no mesmo arquivo viram um aviso só. |
| B tenta gravar sobre uma versão que não é a do disco | A gravação é recusada: "x mudou pelo agente A desde que você o leu. Leia de novo". |
| B tenta sobrescrever, sem ter lido, um arquivo que outro agente ativo gravou | Recusada: "leia antes de gravar". |
| Duas gravações no mesmo arquivo ao mesmo tempo | Uma trava por arquivo faz conferir, gravar e registrar sem outro agente no meio. |

Valem para `arquivos.escrever`, `arquivos.editar` e `arquivos.editar_varios`.

Ferramentas (o bot só vê se o `[ferramentas]` permitir, por exemplo `permitidas = ["arquivos.*", "agentes.*"]`):

- `agentes.listar`: quem mais está na mesma pasta, com o id.
- `agentes.mensagem`: `{"para": "<id>", "texto": "..."}` para um agente, ou sem `para` para todos
  da pasta. `briefing` (`contexto`, `motivo`, `checkpoint`) estrutura a passagem de trabalho.

Medido nos testes (`crates/zylos-agente/tests/coordenacao.rs`): o aviso está na caixa de B antes
de A terminar a gravação (menos de 1 s, teste `o_aviso_chega_em_menos_de_um_segundo`); 4 agentes
que leem a mesma versão e gravam o mesmo arquivo terminam com as 4 linhas, e 3 gravações sobre
versão velha são barradas.

Limites: o quadro vive em memória (gateway reiniciado começa vazio). Arquivos mudados por
`codigo.executar` ou por um comando de shell não passam pelo quadro; o diff fica de fora para
arquivos acima de 256 KB ou binários. O painel com worktree por conversa (32.10) é da F31
(lotes 7 e 8).

## Protocolo de sessão longa (F34.19)

Do artigo da Anthropic "Effective harnesses for long-running agents". Código em
`crates/zylos-agente/src/sessao_longa.rs`.

`sessao_longa::inicializar(raiz, funcionalidades, comando_inicio)` cria em `.zylos/sessao/`:

- `funcionalidades.json`: `{"funcionalidades": [{"id", "categoria", "descricao", "passos", "passa": false}]}`.
- `progresso.md`: notas das sessões.
- `inicio.sh`: sobe o ambiente e roda o teste básico (é do projeto; o agente roda com `codigo.executar`).

e faz o primeiro commit (cria o repositório git se faltar).

Cada sessão de agente usa três ferramentas:

1. `sessao.iniciar`: pega a trava (uma sessão por vez; trava abandonada vence em 120 min) e devolve
   quantas passam, a próxima funcionalidade com os passos de teste, os últimos 20 commits e o fim do
   progresso, lembrando de rodar o teste básico antes de mexer.
2. `sessao.marcar_pronta {id, evidencia}`: o único jeito de mudar `passa`. Exige a trava e uma
   evidência de como testou de ponta a ponta; a evidência vai para o progresso.
3. `sessao.encerrar {nota}`: confere que a lista só mudou em `passa` desde o começo da sessão
   (apagar, reordenar ou reescrever descrição ou passos é recusado, mesmo que um commit por fora
   tenha entrado no meio), grava a nota, faz o commit de tudo e solta a trava.

As ferramentas `arquivos.*` nunca gravam `funcionalidades.json` nem `trava.json`, com ou sem
coordenação.

Testes: 30 funcionalidades em 10 sessões, cada uma terminando com commit e árvore limpa; lista
mexida por fora é recusada no encerramento; sem `sessao.iniciar` não se marca nada.

Falta medir com modelo real o aceite do plano (projeto de 30 funcionalidades em 10 sessões sem a
pessoa, nenhuma marcada pronta quebrando no teste de ponta a ponta): roda no PC do Victor.
