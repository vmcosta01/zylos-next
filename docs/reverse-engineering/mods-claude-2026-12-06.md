# F41 — Mods do zylos (aprovada pelo Victor em 2026-12-06)

Data: 06/12/2026. Rascunho: GPTAstra (GhostCLI). Revisão: Opus 5.5 (GhostCLI). Conferência no código: esta thread.

## O que são os mods do Claude, em uma frase

Um mod é um pacote que muda o próprio aplicativo sem esperar uma versão nova: painéis fixos ao lado do chat, uma faixa acima da caixa de texto, a linha de status, avisos rápidos (toasts), temas, comandos com barra que rodam na hora sem gastar o modelo, e ganchos que vigiam ou barram cada ação do agente. O pacote também pode levar skills, subagentes, servidores MCP e estilos de resposta. As pessoas instalam de um catálogo, por usuário ou por projeto, e podem pedir ao próprio Claude que escreva o mod.

## O ponto fraco do Claude que o zylos pode vencer

Os mods do Claude rodam **sem caixa de areia e com todos os seus privilégios**: leem seus arquivos e chaves, acessam a rede, rodam programas e podem até pular aprovações. No zylos, a proposta é que todo mod rode em **wasm isolado**, só com as permissões que declarou e que você aprovou, assinado, e que possa ser desligado na hora.

## O que o zylos já tem (conferido no código)

- Temas: `skin_themes.rs` (aplica cores por variáveis CSS) e `theme_toggle.rs`.
- Linha de status: `barra_status.rs` (monta os pedaços da barra).
- Avisos rápidos: `toast_container.rs`.
- Paleta de comandos e comandos com barra de contexto: `command_palette.rs`, `comandos_contexto.rs`.
- Ganchos em cada ação do agente (antes/depois da ferramenta, fim do turno, início da sessão), dos tipos comando, http, modelo e verificador: crate `zylos-ganchos` + painel `ganchos_painel.rs`, com aprovação por cópia e hash.
- Plugins wasm com limite de memória e de tempo: `zylos-sandbox/src/plugin_skill.rs`, e o porte para wasm do assimilador.
- Carregador de módulo extra no cockpit: `extra_host.rs` (hoje carrega um único módulo, não vários mods).
- Skills, subagentes e servidores MCP já existem como recursos separados.

O que falta é juntar isso num **sistema de mods**: um pacote único, permissões, lugares na tela onde um mod pode aparecer, instalação e compartilhamento.

## Itens propostos

**41.1 Pacote do mod com permissões (P0).** Você ganha um formato único e seguro para qualquer extensão. Um arquivo `mod.toml` diz nome, versão, autor, assinatura e o que o mod pode fazer (rede para tais sites, ler tal pasta, mostrar painel, etc.), e aponta para o código wasm. O pacote pode levar junto skills, subagentes, servidores MCP, ganchos, temas e estilos que o zylos já sabe usar. O zylos recusa mod sem assinatura válida ou que peça algo que você não aprovou. Inclui número de versão da interface de mods, para mods antigos não quebrarem em silêncio quando o zylos mudar.

**41.2 Caixa de areia com permissões declaradas (P0).** Você tem a garantia de que um mod nunca lê seus arquivos nem acessa a rede sem você deixar. O código do mod roda no gateway/daemon (não no navegador), com base no `plugin_skill.rs`, e só enxerga as funções liberadas pelo `mod.toml`. Se tentar outra coisa, para na hora. Um mod que trava não derruba os outros: cada um tem seu próprio espaço e estado.

**41.3 Ganchos em wasm (P0).** Você pode barrar, reescrever ou aprovar ações do agente com regras próprias e seguras: antes de cada ferramenta, ao enviar a mensagem (reescrever o pedido), no início e no fim de cada turno. É um novo tipo "wasm" no `zylos-ganchos`, ao lado dos que já existem, com estado guardado entre um evento e outro.

**41.4 Modo seguro, recarregar e validar (P0).** Se algo der errado, um botão (e `--modo-seguro`) desliga todos os mods de uma vez. Mods novos ou alterados passam a valer sem reiniciar. O comando `zylos mods validar` confere pacote, assinatura e permissões antes de instalar.

**41.5 Lugares na tela para mods, sem HTML solto (P1).** Você ganha painéis fixos ao lado do chat, uma faixa acima da caixa de texto e texto extra no indicador de "pensando". Para ser seguro, o mod **não desenha HTML próprio**: ele devolve uma descrição simples (texto, lista, tabela, barra de progresso, gráfico, botões) e o cockpit desenha com os próprios componentes. Assim um mod não consegue roubar dados da tela nem injetar código. Gráficos ao vivo entram aqui.

**41.6 Linha de status e avisos por mods (P1).** Você vê na barra de baixo o que importa (custo, quanto do contexto já foi usado, ramo do git, modelo, limites de uso), atualizado durante a conversa. O mod recebe os mesmos dados que o Claude entrega à linha de status dele e devolve pedaços de texto para a `barra_status.rs`. Também pode disparar avisos rápidos pela `toast_container.rs`.

**41.7 Comandos com barra que não gastam o modelo (P1).** Você digita `/meucomando` e o mod responde na hora, sem mandar nada ao modelo e sem custo de tokens. Os comandos aparecem na paleta de comandos junto dos que já existem.

**41.8 Ferramentas próprias para o agente (P1).** Você dá novas habilidades ao agente (consultar algo seu, por exemplo) e elas rodam isoladas, com os limites de memória e tempo que o zylos já usa.

**41.9 Escopos: só para mim ou só para este projeto (P1).** Um mod pode valer em tudo ou só numa pasta de projeto, e o do projeto ganha do geral, igual aos ganchos de hoje.

**41.10 Recursos nativos viram mods desligáveis (P1).** Partes embutidas do zylos (como os comandos de contexto) passam a ser mods do sistema, que você pode desligar em Preferências sem reinstalar nada.

**41.11 Criar um mod pedindo ao zylos (P1).** Você descreve o que quer no chat ("quero um painel que mostre quanto gastei hoje") e o zylos escreve o mod em Rust, compila para wasm no PC (não no navegador), mostra quais permissões ele pede e só instala com o seu sim. Usa a trilha D da F33 (o zylos mexendo no próprio código).

**41.12 Temas instaláveis (P2).** Você aplica visuais novos sem mexer no código: o mod entrega só cores e fontes, conferidas pelo zylos, e o `skin_themes.rs` aplica.

**41.13 Estilos de resposta (P2).** Você escolhe como o agente responde (só código, formal, explicativo para quem não programa) por um arquivo simples. O zylos mostra quanto cada estilo custa em tokens por turno, porque instruções extras gastam em toda resposta.

**41.14 Catálogo e compartilhamento (P2).** Uma aba no cockpit para ver, instalar, atualizar e publicar mods a partir de um índice assinado, com aviso quando um mod pede permissão nova numa atualização.

**41.15 Mods sem tela (P2).** Ganchos, ferramentas e comandos de mods também valem quando o zylos roda sem interface (linha de comando, Telegram, daemon); só as partes de tela ficam de fora.

## Ordem sugerida

1. Base de segurança: 41.1, 41.2, 41.3, 41.4.
2. Uso no dia a dia: 41.7, 41.8, 41.9, 41.10, 41.6.
3. Tela e ecossistema: 41.5, 41.11, 41.12, 41.13, 41.14, 41.15.

## O que a revisão mudou no rascunho

- O código do mod roda no gateway/daemon, e a tela recebe só descrições (o rascunho misturava wasm no navegador com HTML do mod, o que abriria brecha de segurança).
- Entraram: reescrever a mensagem antes de enviar, início de turno, estado entre ganchos, versão da interface de mods, gráficos, custo em tokens dos estilos, mods sem tela.
- "Criar mod pedindo ao zylos" subiu de P2 para P1, porque é o que deixa você, sem programar, aproveitar tudo isso.
