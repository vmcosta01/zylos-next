# Ganchos: regras que rodam sozinhas no laço do agente (F37.3)

Um **gancho** é uma regra sua que o zylos roda sozinho num momento do trabalho do agente,
sem você precisar mexer no código. Ele pode:

- **barrar** a ação ("nunca enviar para fora sem teste verde");
- **pedir aprovação** para algo que normalmente não pediria;
- **reescrever** os argumentos de uma ferramenta ou o resultado dela;
- **acrescentar uma nota** para o agente ("rode o formatador depois de editar");
- **manter o agente trabalhando** quando ele quer parar cedo demais.

## Onde ficam

| Arquivo | Vale para |
|---|---|
| `<pasta de dados do zylos>/ganchos.toml` (normalmente `~/.zylos/ganchos.toml`) | todos os bots |
| `<pasta dos bots>/<bot>/ganchos.toml` | só aquele bot |
| `<pasta do projeto>/.zylos/ganchos.toml` | bots com pasta fixa naquele projeto |

Rodam nessa ordem (geral, bot, projeto). Dentro de um arquivo, na ordem em que aparecem.

## Aprovação na instalação

Um arquivo só vale depois que você aprova:

```
zylos-cli ganchos                     # lista os arquivos e a situação de cada um
zylos-cli ganchos --bot meu-bot       # inclui os do bot
zylos-cli ganchos aprovar ~/.zylos/ganchos.toml
zylos-cli ganchos remover ~/.zylos/ganchos.toml
```

O `aprovar` mostra cada regra em português e pergunta antes. Sem terminal (script, CI) ou com `ZYLOS_SEM_TELA=1`, ele não espera
resposta: para na hora e pede `--sim` (F60.14). A aprovação guarda uma **cópia**
do arquivo em `ganchos-aprovados.json`, e é essa cópia que vale. Se o arquivo mudar depois
(até pelo próprio agente), continua valendo a versão aprovada até você aprovar a nova. Se o
arquivo for apagado, a versão aprovada continua valendo até você usar `remover`. Assim o agente
não consegue afrouxar uma regra editando o arquivo. Além disso, o agente é sempre barrado se
tentar escrever num `ganchos.toml` ou no `ganchos-aprovados.json` (vale mesmo sem nenhum gancho
ligado). Se o `ganchos-aprovados.json` estiver ilegível ou tiver sido mexido à mão, a execução
não começa: confira com `zylos-cli ganchos` e aprove de novo.

### Pelo cockpit

Em **Preferências → Regras automáticas (ganchos)** aparece cada arquivo, a situação dele e o que
cada regra faz em português. Num arquivo novo ou que mudou, a tela mostra o que vai valer e o
texto do arquivo; o botão **Aprovar esta versão** pede um segundo clique para confirmar. A
aprovação fica presa ao conteúdo que você viu: se o arquivo mudar depois que a tela abriu, o
zylos recusa e pede para recarregar. **Tirar a aprovação** faz o mesmo que o `remover`.

Só o dono ou um admin da instalação vê e aprova (rotas `GET /api/v1/ganchos`,
`POST /api/v1/ganchos/aprovar` e `POST /api/v1/ganchos/remover`). O agente é barrado se tentar
chamar essas rotas por qualquer ferramenta que faz algo (HTTP, comando, código, MCP).

## Os momentos (eventos)

| Evento | Quando | Pode |
|---|---|---|
| `antes_ferramenta` | o agente pediu uma ferramenta, antes da aprovação | barrar, pedir aprovação, reescrever argumentos, nota |
| `depois_ferramenta` | a ferramenta rodou | reescrever o resultado, marcar como falha, nota |
| `pedido_aprovacao` | o agente vai parar para pedir sua aprovação | negar sem te perguntar, explicar no cartão |
| `fim_turno` | o agente quer terminar | mandar continuar (até 3 vezes seguidas) |
| `arquivo_mudou` | uma ferramenta de arquivo gravou (um disparo por arquivo) | nota |
| `antes_compactar` / `depois_compactar` | a conversa vai ser / foi resumida | nota |
| `inicio_sessao` | começo de cada execução | nota (vai para as instruções) |
| `fim_sessao` | fim de cada execução | só avisar (ex.: mandar um log) |
| `subagente_inicio` | antes de criar um subagente | barrar |
| `subagente_fim` | o subagente terminou | nota |
| `orientacao` | orientações da pessoa entraram no meio do trabalho (F39.12); a entrada traz `orientacoes` | nota (contexto) |


Um gancho **nunca aprova** sozinho: ele só aperta as regras. O bloqueio do egress e do filtro de
comandos sempre vence.

## Os tipos

- `comando`: roda um comando nesta máquina (na pasta da execução). Recebe os dados em JSON no
  stdin. Saiu com 0: libera (se imprimir um JSON, vale a resposta; se imprimir texto, vira nota).
  Saiu com 2: barra, com a mensagem de erro como motivo.
- `http`: manda os dados num POST e lê a resposta em JSON.
- `modelo`: pergunta a um modelo (o barato do bot, se houver) se a regra foi cumprida.
- `verificador`: cria um subagente que investiga com as ferramentas e responde.

Resposta em JSON (tudo opcional):

```json
{"decisao": "bloquear", "motivo": "os testes estão vermelhos"}
{"decisao": "pedir_aprovacao", "motivo": "mexe no contrato"}
{"argumentos": {"ramo": "trabalho"}}
{"resultado": "texto novo", "contexto": "rode cargo fmt"}
{"continuar": true, "motivo": "faltou abrir o PR"}
{"ok": false, "motivo": "..."}
```

**Se a regra falhar** (erro, tempo esgotado, resposta sem JSON, JSON com campo errado): nos momentos que podem barrar,
a ação é barrada (uma regra que não roda não pode virar "passa"). Para seguir com aviso, use
`se_falhar = "seguir"`.

**Fim do turno nunca prende o agente (F39.52).** No `fim_turno`, uma regra que **falha** (revisor
não conectado, servidor fora do ar, tempo esgotado) nunca manda continuar: o turno termina e o
rastro mostra o aviso. Sem pausa, o zylos espera a regra no máximo **10 s** (mesmo com
`tempo_limite_s` maior). Para esperar uma pessoa revisar de verdade, ponha `pausa = true`: aí o
turno espera até o `tempo_limite_s` da regra (no máximo 1800 s). `pausa` só vale em `fim_turno`.

```toml
[[gancho]]
nome = "revisão humana antes de terminar"
evento = "fim_turno"
tipo = "comando"
comando = "minha-revisao --esperar"
pausa = true
tempo_limite_s = 900
```

## Exemplos

```toml
# Nunca enviar para fora sem teste verde.
[[gancho]]
nome = "teste verde antes de enviar"
evento = "antes_ferramenta"
ferramentas = ["git.enviar", "github.*"]
tipo = "comando"
comando = "cargo test -q"
tempo_limite_s = 900

# Formatar depois de editar arquivo Rust (só avisa se falhar).
[[gancho]]
nome = "formatador"
evento = "arquivo_mudou"
tipo = "comando"
comando = "cargo fmt"
se_falhar = "seguir"

# Não terminar sem dizer o que foi testado.
[[gancho]]
nome = "terminou de verdade?"
evento = "fim_turno"
tipo = "modelo"
instrucao = "A resposta final diz quais testes rodaram e o resultado? Se não, ok=false."
se_falhar = "seguir"
```

## Limites desta primeira versão

- Dentro do code mode (`programa.executar`), os ganchos de `antes_ferramenta` **barram e pedem
  aprovação**, mas não reescrevem argumentos.
- Dentro do code mode, os ganchos de `depois_ferramenta` e `arquivo_mudou` não rodam para as
  chamadas de dentro do programa (rodam para o programa inteiro).
- Um comando que passa do tempo é encerrado; processos que ele abriu por conta própria podem
  continuar rodando.
- O subagente de um gancho `verificador` não é cancelado junto com a execução que o chamou; ele
  termina no próprio tempo limite.
- O `comando` roda com o mesmo ambiente do gateway, na pasta da execução. Só aprove regras que
  você mesmo escreveu ou leu.
- A proteção dos arquivos de regras é uma camada a mais, não uma muralha: um agente com
  terminal roda como o seu usuário e, em tese, acha outro caminho. O que segura de verdade é o
  filtro de comandos e as aprovações.
- O cockpit mostra o que os ganchos fizeram na linha do tempo da execução. Editar o arquivo
  continua sendo no seu editor; ver e aprovar dá pela CLI ou pelo cockpit (abaixo).
