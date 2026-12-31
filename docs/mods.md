# Mods do zylos (F41)

Um mod é um pacote pequeno que muda o comportamento ou a tela do zylos sem
mexer no código do zylos. O código do mod é um componente wasm que roda
isolado no gateway: sem WASI, sem disco, sem rede, a não ser o que o dono
aprovou nas permissões. A tela nunca recebe HTML do mod: o mod devolve uma
descrição em JSON e o cockpit desenha.

Este guia serve para pessoas e para o próprio agente (item 41.11: "crie um
mod que...").

## Onde ficam

- Mods do usuário: `<casa>/mods/<nome>/` (a casa é `ZYLOS_DADOS` ou `~/.zylos`).
- Mods do projeto: `<projeto>/.zylos/mods/<nome>/`.
- O nome da pasta tem de ser igual ao `nome` do `mod.toml`.
- Modo seguro (nenhum mod roda): arquivo `<casa>/mods-modo-seguro` ou
  `ZYLOS_MODS_MODO_SEGURO=1`, ou `zylos-cli mods modo-seguro ligar`.
- Mods e recursos nativos desligados: `<casa>/mods-desligados.txt`
  (`zylos-cli mods desligar <nome>` ou `nativo:<memoria|busca-web|...>`).

## Ciclo de vida

```sh
zylos-cli mods novo clima --comando clima --painel   # projeto Rust pronto
# edite clima/src/lib.rs
zylos-cli mods compilar clima                        # gera clima/mod.wasm
zylos-cli mods assinar clima                         # assina com a chave desta máquina
zylos-cli mods aprovar clima                         # você lê e aprova as permissões
zylos-cli mods comando clima "São Paulo"
```

`compilar` precisa de `rustup target add wasm32-unknown-unknown`. Só a pasta
com `mod.toml`, `mod.wasm`, a assinatura e os recursos precisa ir para
`<casa>/mods/<nome>/`; `src/`, `wit/` e `Cargo.toml` podem ficar fora.

Se o mod mudar as permissões, a aprovação antiga deixa de valer (a aprovação
guarda o hash das permissões em `<casa>/mods-aprovados.json`).

Sem terminal (script, CI) ou com `ZYLOS_SEM_TELA=1`, `mods aprovar` não espera resposta: para na
hora e pede `--sim` (F60.14).

## mod.toml

```toml
api = 1
nome = "clima"            # [a-z0-9-], igual ao nome da pasta
versao = 1
autor = "fulano"
descricao = "Mostra o clima"
wasm = "mod.wasm"

[permissoes]
rede = ["api.exemplo.com"]   # hosts que o mod pode chamar (só no gateway)
ler = ["mod:dados"]          # arquivos que pode ler (mod: = pasta do mod)
estado = true                # guardar chave/valor em <casa>/mods-estado/
tela = ["status", "painel"]  # status, painel, faixa, pensando
comandos = ["clima"]         # comandos /clima
ferramentas = ["clima.agora"]# ferramentas oferecidas aos modelos

[[comando]]
nome = "clima"
descricao = "Clima de uma cidade"

[[ferramenta]]
nome = "clima.agora"
descricao = "Clima atual de uma cidade"
esquema = '{"type":"object","properties":{"cidade":{"type":"string"}}}'

[[gancho]]
nome = "avisar"
evento = "antes_ferramenta"     # também: enviar_mensagem, inicio_turno, ...
ferramentas = ["shell.rodar"]

[recursos]
temas = ["temas/noite.toml"]
estilos = ["estilos/curto.md"]
```

Todo comando e toda ferramenta listados em `permissoes` precisam ter a sua
entrada `[[comando]]`/`[[ferramenta]]` com descrição, e vice-versa.

## O código: um único evento

O mundo WIT é `zylos:mods/zylos-mod` (`crates/zylos-mods/wit/mod.wit`). O mod
exporta `versao-api() -> u32` e `evento(tipo, entrada) -> result<string, string>`;
a entrada e a saída são JSON. Funções do host (todas conferidas contra as
permissões): `http`, `ler-arquivo`, `estado-ler`, `estado-gravar`, `log`.

| tipo         | entrada                         | saída esperada                       |
|--------------|---------------------------------|--------------------------------------|
| `gancho`     | dados do gancho                 | decisão do gancho (como em zylos-ganchos) |
| `comando`    | `{"comando","args"}`            | `{"texto": "..."}`                   |
| `ferramenta` | `{"ferramenta","argumentos"}`   | JSON com o resultado                 |
| `status`     | `{}` ou dados do turno          | `{"texto": "..."}` (até 200 caracteres) |
| `tela`       | `{"lugar","dados"}`             | uma tela (abaixo)                    |
| `acao`       | `{"lugar","acao"}`              | a tela nova, depois do clique        |

## Telas declarativas (41.5)

```json
{"titulo": "Clima",
 "blocos": [
   {"tipo": "texto", "texto": "Sol, 28 °C", "destaque": true},
   {"tipo": "lista", "itens": ["manhã: 22", "tarde: 28"]},
   {"tipo": "tabela", "colunas": ["dia", "máx"], "linhas": [["seg", "28"]]},
   {"tipo": "progresso", "rotulo": "chuva", "valor": 3, "maximo": 10},
   {"tipo": "grafico", "rotulo": "semana", "pontos": [22, 25, 28]},
   {"tipo": "botoes", "botoes": [{"rotulo": "Atualizar", "acao": "atualizar"}]}
 ]}
```

Limites: 30 blocos, 2000 caracteres por texto, 100 itens, 10 colunas, 200
linhas, 500 pontos, 8 botões; `acao` só com `[a-z0-9_-]`, até 40 caracteres.
Campos desconhecidos são recusados.

No cockpit, o painel se atualiza sozinho a cada 10 s enquanto a página está à
vista; o evento `tela` precisa ser rápido e não pode mudar nada.

Rotas do gateway: `GET /api/v1/mods/telas?lugar=painel`,
`POST /api/v1/mods/telas/acao` (`{"mod","lugar","acao"}`).

## Temas (41.12)

```toml
nome = "Noite"
[cores]   # fundo, superficie, texto, texto_suave, destaque, perigo, sucesso, borda (#rgb ou #rrggbb)
fundo = "#0b1020"
[fontes]  # texto, codigo
texto = "Inter"
```

## Estilos de resposta (41.13)

Arquivo Markdown com cabeçalho TOML entre `+++`. O cockpit mostra o custo
estimado em tokens por turno (caracteres ÷ 4, arredondado para cima).

```
+++
nome = "Curto"
descricao = "Respostas curtas e diretas"
+++
Responda em no máximo três frases.
```

## Comandos nos canais (41.15)

Mods rodam sem tela: no Telegram e nos outros canais, quem administra a
instalação pode mandar `/clima São Paulo` e o comando do mod responde.

## Catálogo (41.14)

Um catálogo é um arquivo JSON assinado (assinatura ao lado, em
`<arquivo>.assinatura.json`, nome de assinatura `catalogo-mods`). Só vale com
uma chave listada em `<casa>/mods-chaves.txt`.

```json
{"versao": 1,
 "mods": [{"nome": "clima", "versao": 2, "descricao": "...", "autor": "...",
           "permissoes": {"rede": ["api.exemplo.com"], "comandos": ["clima"]},
           "arquivos": [{"caminho": "mod.toml", "url": "https://...", "sha256": "..."},
                        {"caminho": "mod.wasm", "url": "https://...", "sha256": "..."}]}]}
```

`zylos-cli mods catalogo <arquivo>` mostra o que há e o que mudou (inclusive
permissões novas); `zylos-cli mods instalar <nome> --catalogo <arquivo>` baixa
por HTTPS, confere cada sha256 e troca a pasta de uma vez. Atualização que pede
permissão nova mostra o que mudou e espera o seu sim; sem ele, a versão
instalada continua como estava (`--aceitar-permissoes` responde sem perguntar). Depois da
instalação ou atualização, o mod só roda quando você aprovar as permissões.

### Fontes de catálogo (60.9)

Em vez de passar o arquivo toda vez, liste as fontes em `<casa>/mods-fontes.toml`:

```toml
[[fonte]]
nome = "oficial"
arquivo = "catalogos/oficial.json"   # relativo à casa, ou absoluto
prioridade = 10                       # maior vence quando duas fontes têm o mesmo mod

[[fonte]]
nome = "comunidade"
arquivo = "catalogos/comunidade.json"
tipo = "comunitaria"                  # só para descobrir
```

- `zylos-cli mods catalogo` (sem arquivo) mostra todas as fontes, da maior
  prioridade para a menor, e diz quais só servem para descobrir.
- `zylos-cli mods instalar <nome>` (sem `--catalogo`) pega o mod da fonte de
  maior prioridade que o tem. Se for comunitária, pergunta antes; `--sim`
  confirma sem perguntar.
- Cada catálogo aceito é copiado para `<casa>/mods-cache/`. Se o arquivo da
  fonte sumir, a cópia é usada, e ela passa pela mesma conferência do arquivo
  novo (assinatura, conteúdo e proteção contra versão velha, registrada por
  fonte). Um arquivo de fonte que existe mas não passa é erro: a cópia não o
  esconde.
- Campo desconhecido, nome de fonte inválido ou repetido recusam o arquivo
  inteiro. Uma fonte que falha vira aviso e as outras seguem.

## Atualizar e desinstalar sem perder o que você mudou (60.5)

- Cada arquivo instalado do catálogo fica anotado em `<casa>/.zylos/arquivos.json`, com o
  SHA-256 de quando chegou.
- `mods instalar` de um mod que já existe para se você mudou algum arquivo dele, e lista quais.
  `--trocar-editados` troca mesmo assim, e a sua mudança se perde.
- `zylos-cli mods desinstalar <nome>` tira só o que continua como foi instalado, revoga a
  aprovação e diz o que ficou.

## Site vira mod (F56.1)

Os conectores de API que `zylos rotina gravar` achou e que você verificou e aprovou
(`zylos rotina conector R C --verificar` e `--aprovar QUEM`) viram um mod com uma
ferramenta por conector (`site.<conector>`):

```sh
zylos rotina mod minha-rotina      # escreve <casa>/mods/site-minha-rotina
zylos-cli mods assinar site-minha-rotina
zylos-cli mods aprovar site-minha-rotina
```

O mod usa sempre o mesmo `mod.wasm` (`crates/zylos-mods/exemplos/conector-site`, pronto em
`crates/zylos-mods/prontos/conector-site.wasm`) e lê os pedidos do `conector.json`, que
leva junto o registro de verificação. A permissão de rede fica só nos sites que os
conectores chamam. Ficam de fora: conector não aprovado, conector que precisa de
credencial (o mod não leva segredos) e site sem https. Para mandar cabeçalhos como
`Content-Type`, o mod usa `http-cabecalhos`, que recusa `authorization`, `cookie`,
`host`, `x-api-key`, `proxy-*` e os de controle da conexão.
