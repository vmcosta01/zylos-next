# F95: contratos entre o PC e o app

Plano: `docs/PLANO-100.md`, seção F95. Só Rust; a tela do app é o cockpit (Leptos).

## Peças

| Peça | Onde | O que faz |
|---|---|---|
| Quadros | `crates/zylos-tela` | Compara a imagem com a última enviada, escolhe os pedaços, comprime em JPEG, monta as mensagens e regula a qualidade. Não conhece rede nem sistema |
| Sessão | `apps/zylos-gateway/src/celular/tela.rs` | Permissão, prazo, uma sessão por vez, captura, stream e ações |
| Permissão | `relay_devices.tela_pc` (`nenhuma`, `ver`, `mexer`) | Mudada só no PC, pelo dono |
| App | `apps/zylos-celular/nucleo` | Abre a sessão depois do PIN ou da digital |
| Tela do app | `apps/zylos-cockpit/src/components/pc_tela.rs` | Desenha e lê os gestos |
| Aviso no PC | cockpit e barra do desktop | Mostra quem está olhando e o botão de parar |

## Rotas da porta do celular

Todas exigem o token do aparelho. `sessao` é um valor aleatório de 128 bits em hexadecimal, ligado ao aparelho que a abriu.

| Rota | Pedido | Resposta |
|---|---|---|
| `GET /api/v1/celular/tela` | | `{permissao, ocupada}` |
| `POST /api/v1/celular/tela/abrir` | `{modo: "ver"\|"mexer", minutos?}` | `{sessao, modo, segundos}`. Só o lado Rust do app chama, depois do PIN |
| `GET /api/v1/celular/tela/quadros?sessao=` | | stream `application/x-zylos-tela` |
| `POST /api/v1/celular/tela/acoes` | `{sessao, visto, eventos: []}` | `{modo, segundos}` |
| `POST /api/v1/celular/tela/fechar` | `{sessao}` | `{fechada: true}` |

Erros: `{erro, error}`. 403 `permissao` (o aparelho não pode), 403 `travado` (o PIN foi errado vezes demais), 409 `ocupada` (outra sessão aberta), 410 `encerrada` (acabou o prazo, pararam no PC ou a sessão não existe), 422 `evento` (evento inválido), 503 `captura` (o PC não consegue fotografar a tela), 503 `maos` (o PC não deixa mexer no mouse).

A sessão também acaba quando o stream fica 60 segundos fechado, quando a permissão muda para menos e quando o aparelho é despareado.

No PC, só para o dono: `POST /hermes/desktop/relay/devices/:id/tela` `{permissao}`, `GET /hermes/desktop/relay/tela` `{aberta, aparelho?, modo?, segundos?}` e `POST /hermes/desktop/relay/tela/parar`.

## Stream

Cada mensagem é `u32` com o tamanho do resto, `u8` com o tipo e o conteúdo. Números em little-endian.

| Tipo | Conteúdo |
|---|---|
| 0 | vazio, a cada 2 segundos sem outra mensagem |
| 1 quadro | `u32` número, `u16` largura, `u16` altura, `u16` quantidade e, para cada pedaço, `u16` x, y, largura, altura, `u32` tamanho e os bytes JPEG |
| 2 cursor | `u16` x, `u16` y, de 0 a 65535 na imagem |
| 3 estado | JSON `{modo, segundos, sem_imagem, fim?}`; `sem_imagem` diz que o PC não conseguiu fotografar agora (tela bloqueada, por exemplo); `fim` diz o motivo e é a última mensagem |
| 4 vídeo | `u32` número, `u16` largura, `u16` altura, `u8` quadro-chave (1 ou 0) e H.264 Annex B (95.3) |

O primeiro quadro traz a imagem inteira. `visto` é o maior número de quadro já desenhado.

## Ritmo

- Pedaços de 64 por 64 pixels, juntados em faixas horizontais. Se mais da metade mudou, vai a imagem inteira.
- No máximo 3 quadros sem confirmação. Enquanto espera, o PC não captura; ao voltar, manda o estado mais novo, nunca os do meio.
- Atraso da fila = média do tempo de confirmação menos o menor já visto, que sobe 5% da diferença a cada confirmação, para uma rede mais distante virar o normal. Acima de 50 ms a qualidade JPEG cai 8, até 38; abaixo de 20 ms sobe 4, até 82. No máximo 4 ajustes por segundo.
- Tela parada: a captura cai de 10 para 2 por segundo, e volta a 10 na primeira mudança ou ação.
- A imagem vai com no máximo 1920 pixels no lado maior.

## Ações (95.2)

`eventos` tem até 32 itens, na ordem. Coordenadas de 0 a 1 na imagem.

- `{"tipo":"mover","x":0.5,"y":0.5}`
- `{"tipo":"botao","botao":"left"|"right"|"middle","apertado":true}`
- `{"tipo":"rolar","passos":-3}`, de -20 a 20
- `{"tipo":"texto","texto":"ação"}`, até 500 caracteres, sem caracteres de controle
- `{"tipo":"tecla","tecla":"Enter","apertada":true}`, da lista de `remote_input::tecla_permitida`
- `{"tipo":"atalho","nome":"copiar"}`, de uma lista fechada: `copiar`, `colar`, `recortar`, `desfazer`, `salvar`, `selecionar_tudo`, `trocar_janela`, `inicio`

`eventos` vazio só confirma o quadro. No modo `ver`, evento dá 403. O PC solta tudo o que ficou apertado quando a sessão acaba, quando o modo muda e quando o app passa 5 segundos sem mandar nada com um botão ou tecla apertados. Se o mouse andar mais de 3 pixels sem ter sido a sessão, o modo vira `ver` e o app avisa.

O log guarda aparelho, modo, começo, fim e motivo; nunca o texto, as teclas nem as coordenadas.
