# Runbook: mods do zylos (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-mods`

## 1. O que é

Um mod é um pacote pequeno que muda o comportamento ou a tela do zylos sem mexer no código do zylos. O código do mod é um componente wasm que roda isolado no gateway: sem WASI, sem disco, sem rede, a não ser o que o dono aprovou nas permissões.

A tela nunca recebe HTML do mod: o mod devolve uma descrição em JSON e o cockpit desenha. Este guia serve para pessoas e para o próprio agente (item 41.11: "crie um mod que...").

## 2. Nível Júnior: passo a passo

Para instalar um mod de um catálogo assinado, siga estes passos:

1. Abra o terminal e rode `zylos-cli mods catalogo` para ver os mods das fontes de `mods-fontes.toml` (ou `zylos-cli mods catalogo <arquivo>` para um arquivo local). Sem arquivo, mostra todas as fontes, da maior prioridade para a menor.
2. Rode `zylos-cli mods instalar <nome>` para instalar ou atualizar o mod (sem `--catalogo`, procura nas fontes; de fonte comunitária, pede confirmação; atualização que pede permissão nova também pergunta). Com arquivo local, use `zylos-cli mods instalar <nome> --catalogo <arquivo>`.
3. Depois da instalação ou atualização, o mod só roda quando você aprovar as permissões. Rode `zylos-cli mods aprovar <pasta>` e revise as permissões antes de aprovar (use `--sim` para aprovar sem perguntar).
4. Para ver os mods instalados e seus status, rode `zylos-cli mods listar`.

Para criar um mod novo a partir do modelo, rode `zylos-cli mods novo <nome>`. Isso cria um projeto Rust pronto para compilar. Opções: `--descricao <DESCRICAO>`, `--comando <COMANDO>`, `--painel`, `--destino <DESTINO>`.

Para compilar a pasta de um mod, rode `zylos-cli mods compilar <pasta>`. Isso precisa de `rustup target add wasm32-unknown-unknown`. Opção: `--projeto <PROJETO>`.

Para validar um mod, rode `zylos-cli mods validar <pasta>`. Isso confere pacote, assinatura, código, permissões e aprovação. Opção: `--projeto <PROJETO>`.

Para ligar ou desligar um mod, rode `zylos-cli mods ligar <nome>` ou `zylos-cli mods desligar <nome>`. Opção: `--projeto <PROJETO>`.

Para ver os comandos que os mods oferecem, rode `zylos-cli mods comandos`. Para rodar um comando de mod, rode `zylos-cli mods comando <comando> [args]...`. Opção: `--projeto <PROJETO>`.

Para ver as ferramentas que os mods oferecem aos modelos, rode `zylos-cli mods ferramentas`. Opção: `--projeto <PROJETO>`.

Para ver o texto de status publicado por cada mod, rode `zylos-cli mods status`. Opção: `--projeto <PROJETO>`.

Para ver os recursos nativos e se estão ligados, rode `zylos-cli mods nativos`. Opção: `--projeto <PROJETO>`.

Para mostrar a chave pública desta máquina, rode `zylos-cli mods chave`. Opção: `--projeto <PROJETO>`.

Para assinar um mod com a chave desta máquina, rode `zylos-cli mods assinar <pasta>`. Opção: `--projeto <PROJETO>`.

Para revogar a aprovação de um mod, rode `zylos-cli mods revogar <nome>`. O mod para de rodar. Opção: `--projeto <PROJETO>`.

Para ligar, desligar ou mostrar o modo seguro, rode `zylos-cli mods modo-seguro [acao]`. No modo seguro, nenhum mod roda. Opção: `--projeto <PROJETO>`.

Se algo não aparecer como esperado, pare e peça ajuda. O código não oferece um comando para isso além dos listados acima.

## 3. Nível Pleno: comandos, variáveis e falhas

### Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli mods aprovar <pasta>` | Aprova um mod (você revisa as permissões antes) |
| `zylos-cli mods assinar <pasta>` | Assina um mod com a chave desta máquina |
| `zylos-cli mods catalogo [arquivo]` | Mostra os mods de um catálogo assinado (arquivo local com `.assinatura.json` ao lado). Sem arquivo, mostra todas as fontes de `mods-fontes.toml`, da maior prioridade para a menor |
| `zylos-cli mods chave` | Mostra a chave pública desta máquina (cria se não existir) |
| `zylos-cli mods comando <comando> [args]...` | Roda um comando de mod |
| `zylos-cli mods comandos` | Lista os comandos que os mods oferecem |
| `zylos-cli mods compilar <pasta>` | Compila a pasta de um mod para `mod.wasm` |
| `zylos-cli mods desligar <nome>` | Desliga um mod ou um recurso nativo (`nativo:<nome>`) |
| `zylos-cli mods ferramentas` | Lista as ferramentas que os mods oferecem aos modelos |
| `zylos-cli mods instalar <nome>` | Instala ou atualiza um mod de um catálogo assinado (depois você aprova as permissões). Sem `--catalogo`, procura nas fontes; de fonte comunitária, pede confirmação |
| `zylos-cli mods ligar <nome>` | Liga um mod ou um recurso nativo (`nativo:<nome>`) |
| `zylos-cli mods listar` | Lista os mods instalados e seus status |
| `zylos-cli mods modo-seguro [acao]` | Liga, desliga ou mostra o modo seguro (nenhum mod roda) |
| `zylos-cli mods nativos` | Lista os recursos nativos e se estão ligados |
| `zylos-cli mods novo <nome>` | Cria um mod novo a partir do modelo |
| `zylos-cli mods revogar <nome>` | Revoga a aprovação de um mod (ele para de rodar) |
| `zylos-cli mods status` | Mostra o texto de status publicado por cada mod |
| `zylos-cli mods validar <pasta>` | Valida um mod (pacote, assinatura, código, permissões, aprovação) |

### Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_MODS_MODO_SEGURO` | Controla o modo seguro dos mods (lida ao iniciar) |

### Rotas do gateway

| Rota | Para que serve |
|---|---|
| `GET /api/v1/mods/telas?lugar=painel` | Lista telas declarativas de um lugar |
| `POST /api/v1/mods/telas/acao` | Envia uma ação de tela (`{"mod","lugar","acao"}`) |

### Telas declarativas

As telas declarativas usam blocos JSON com tipos: `texto`, `lista`, `tabela`, `progresso`, `grafico` e `botoes`. Limites: 30 blocos, 2000 caracteres por texto, 100 itens, 10 colunas, 200 linhas, 500 pontos, 8 botões. `acao` só com `[a-z0-9_-]`, até 40 caracteres. Campos desconhecidos são recusados.

### Temas

Temas são arquivos TOML com seções `[cores]` e `[fontes]`. As cores aceitas são `fundo`, `superficie`, `texto`, `texto_suave`, `destaque`, `perigo`, `sucesso` e `borda`, no formato `#rgb` ou `#rrggbb`. As fontes aceitas são `texto` e `codigo`.

### Estilos de resposta

Estilos de resposta são arquivos Markdown com cabeçalho TOML entre `+++`. O cockpit mostra o custo estimado em tokens por turno (caracteres ÷ 4, arredondado para cima).

### Catálogo

Um catálogo é um arquivo JSON assinado (assinatura ao lado, em `<arquivo>.assinatura.json`, nome de assinatura `catalogo-mods`). Só vale com uma chave listada em `<casa>/mods-chaves.txt`.

`zylos-cli mods catalogo <arquivo>` mostra o que há e o que mudou (inclusive permissões novas). `zylos-cli mods instalar <nome> --catalogo <arquivo>` baixa por HTTPS, confere cada sha256 e troca a pasta de uma vez. Atualização que pede permissão nova mostra o que mudou e espera o seu sim; sem ele, a versão instalada continua como estava (`--aceitar-permissoes` responde sem perguntar). Sem `--catalogo`, procura nas fontes; de fonte comunitária, pede confirmação. Depois da instalação ou atualização, o mod só roda quando você aprovar as permissões.

### Comandos nos canais

Mods rodam sem tela: no Telegram e nos outros canais, quem administra a instalação pode mandar `/clima São Paulo` e o comando do mod responde.

### Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Mod não roda após instalar | Permissões ainda não aprovadas | Rode `zylos-cli mods aprovar <pasta>` |
| Mod não aparece na lista | Não instalado | Rode `zylos-cli mods listar` para conferir |
| Comando de mod não responde | Mod desligado ou sem permissão | Rode `zylos-cli mods ligar <nome>` e confira com `zylos-cli mods validar <pasta>` |
| Tela não aparece no cockpit | Descrição JSON inválida ou campo desconhecido | Confira os limites e os tipos de blocos |
| Tema não muda as cores | Valor de cor inválido | Use `#rgb` ou `#rrggbb` |
| Mod não compila | Falta o alvo wasm | Rode `rustup target add wasm32-unknown-unknown` |

## 4. Nível Sênior: decisões, limites e riscos

O código do mod roda isolado no gateway, sem WASI, sem disco e sem rede, a não ser o que o dono aprovou nas permissões. A tela nunca recebe HTML do mod: o mod devolve uma descrição em JSON e o cockpit desenha.

O modo seguro faz nenhum mod rodar. A variável `ZYLOS_MODS_MODO_SEGURO` controla esse modo (lida ao iniciar).

Mods do projeto vencem os do usuário. Recursos nativos podem ser desligados com `zylos-cli mods desligar nativo:<nome>`.

Um mod em uso não troca no meio da execução: recarregar ou atualizar não muda a execução que já está rodando. O gerente fixa a versão em `Gerente::fixar` em `crates/zylos-mods/src/gerente.rs`.

O catálogo só vale com uma chave listada em `<casa>/mods-chaves.txt`. A instalação baixa por HTTPS, confere cada sha256 e troca a pasta de uma vez. Atualização que pede permissão nova mostra o que mudou e espera o seu sim; sem ele, a versão instalada continua como estava (`--aceitar-permissoes` responde sem perguntar). Depois da instalação ou atualização, o mod só roda quando você aprovar as permissões.

Telas declarativas têm limites rígidos: 30 blocos, 2000 caracteres por texto, 100 itens, 10 colunas, 200 linhas, 500 pontos, 8 botões. `acao` só com `[a-z0-9_-]`, até 40 caracteres. Campos desconhecidos são recusados.

Estilos de resposta mostram o custo estimado em tokens por turno (caracteres ÷ 4, arredondado para cima).

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 41.1 | Pacote mod.toml com assinatura | `crates/zylos-mods` |
| 41.2 | Caixa de areia wasm no gateway | `crates/zylos-mods/tests/caixa.rs` |
| 41.3 | Ganchos wasm com eventos | `crates/zylos-mods` |
| 41.4 | Modo seguro, recarregar e validar | `crates/zylos-mods/tests/gerente.rs` |
| 41.5 | Telas declarativas no cockpit | `docs/mods.md` |
| 41.6 | Linha de status pelos mods | `crates/zylos-mods/tests/acoes.rs` |
| 41.7 | Comandos sem modelo, na paleta | `crates/zylos-mods/tests/acoes.rs` |
| 41.8 | Ferramentas de mods com limites | `crates/zylos-mods/tests/acoes.rs` |
| 41.9 | Escopos do usuário e do projeto | `crates/zylos-mods` |
| 41.10 | Recursos nativos desligáveis | `crates/zylos-mods/tests/acoes.rs` |
| 41.11 | Criar mod pedindo no chat | `docs/mods.md` |
| 41.12 | Temas instaláveis | `docs/mods.md` |
| 41.13 | Estilos de resposta com custo | `docs/mods.md` |
| 41.14 | Catálogo de mods assinado | `docs/mods.md` |
| 41.15 | Mods sem tela na CLI e no Telegram | `docs/mods.md` |
| 59.7 | Mod em uso não troca no meio da execução (41.4): recarregar/atualizar não muda e… | `crates/zylos-mods/src/gerente.rs` |

Itens marcados 🟡 têm código pronto, mas ainda sem prova em uso real: 41.5, 41.9, 41.11, 41.13, 41.14 e 41.15.

## Ver também

- [POP — Instalar, conferir permissões, desligar e revogar um mod (Procedimento Operacional Padrão)](../playbooks/pop-mods-instalar-revogar.md)
