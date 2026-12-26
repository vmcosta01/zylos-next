# Extensão do zylos no navegador (2026-12-25)

Base da F87. Nenhum código das extensões estudadas foi copiado; skyvern e BrowserOS são AGPL e serviram só de ideia.

## O que foi testado

Num Chromium 159, com uma extensão descartável de Manifest V3:

- WebAssembly rodou no service worker, na página da extensão e dentro de uma página com CSP `default-src 'none'; script-src 'none'`.
- Um script de página preencheu um campo de texto e um campo de arquivo (`DataTransfer`). O evento sai com `isTrusted` falso; site que exige evento verdadeiro precisa do clique da pessoa.
- Sem permissão para o site, a leitura foi recusada pelo navegador.

Não testado: Edge, painel lateral aberto de verdade, ligação com programa nativo e PJe.

## Riscos e travas

| Risco | Trava |
|---|---|
| Uma página dá ordens escondidas ao robô | O texto da página entra marcado como informação, com o detector que o zylos já tem. Isso reduz o risco, mas não zera. Por isso a permissão é conferida fora do modelo: mesmo enganado, ele não consegue agir sem o sim da pessoa. |
| Outro site ou outra extensão manda ordens (casos ShadowPrompt e ClaudeBleed, na extensão do Claude) | A extensão não aceita mensagem de site nem de outra extensão. Pedido só nasce no painel. |
| Clique falso conta como aprovação (falha publicada em julho de 2026) | O sim só vale com clique verdadeiro, dentro do painel, que as páginas não alcançam. Vale para uma ação, com os valores mostrados. Se a página mudar, o sim cai. |
| Ler o que não devia | Começa com todos os sites fechados. A pessoa libera um por um, só para ler ou também para preencher, por uma vez ou até retirar, e o próprio navegador também pergunta. A lista fica no aplicativo, não na extensão. Bancos e gerenciadores de senha ficam fechados, como no modo "computador inteiro" que a pessoa aprovou. |
| Vazar dado sigiloso ao modelo | Senha, código de verificação e número de cartão são retirados antes de sair da aba. O sigilo processual é mascarado só para o modelo; a pessoa vê o dado real. |
| Levar dado de um site para outro | Dado lido num site só entra em outro se aparecer na lista que a pessoa aprova. O painel não abre links nem carrega imagens sozinho, porque um endereço pode levar dados escondidos. |
| Outro programa finge ser a extensão | A ligação usa o canal oficial do navegador para programas do computador, que só aceita a identidade da extensão do zylos. A primeira ligação pede o sim da pessoa no aplicativo, que também confere se algum arquivo da extensão foi trocado. Nenhuma porta nova é aberta. |

Limite conhecido: a página liberada vai para o modelo que o bot usa. O painel mostra o nome do modelo antes de enviar.

## Caminhos descartados

- Ligação direta ao Chrome aberto (Chrome 144 ou mais novo): dá acesso ao perfil inteiro, sem escolha por site.
- Copiar cookies para o navegador do zylos: não é papel da extensão. Isso é o 32.14, que segue no plano ao lado da F87 por decisão do dono (2026-12-25), com a pessoa escolhendo os sites.
- Publicar na loja: exige cadastro pago e revisão. Fica para depois, se o aviso de "modo de desenvolvedor" do Edge, que não se desliga, incomodar.

## Extensões estudadas

O código foi lido por modelos da GhostCLI, e as permissões, ligações e travas principais foram conferidas no arquivo.

| Extensão | O que levar | O que evitar |
|---|---|---|
| nanobrowser | Se o botão muda depois da avaliação, a ação é cancelada; senha e pagamento ficam com a pessoa | Pede acesso a todos os sites e o modo de depuração |
| agent-native | Canal oficial do navegador, lista fechada de comandos, só age sobre leitura recente | Não pede confirmação humana |
| summarize | O programa do computador só aceita a própria extensão; automação nasce desligada | A confirmação mostra dados técnicos, iguais para ler ou apagar |
| skyvern (só ideias, pela licença) | Só mexe nas abas que a pessoa compartilhou, num grupo visível | Deixa executar qualquer código na página |
| page-agent | Marcar o que apareceu de novo na página | Aceita o primeiro programa que se conectar |
| foxcode | Segredo em arquivo de acesso restrito | Executa qualquer código recebido e lê cookies |
| BrowserOS (só ideias, pela licença) | Permissão temporária por conversa | Trava que existe só como pedido ao modelo |

No agent-native, 32 de cerca de 2.900 linhas chamam o navegador diretamente. É mais um sinal de que o resto cabe em Rust.

## Fontes

- Chrome: [segurança e WebAssembly](https://developer.chrome.com/docs/extensions/develop/migrate/improve-security), [programa dentro da página](https://developer.chrome.com/docs/extensions/develop/concepts/content-scripts), [ligação com programa do computador](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging), [permissões](https://developer.chrome.com/docs/extensions/reference/permissions-list), [ligação direta do Chrome 144](https://developer.chrome.com/docs/devtools/agents/use-cases/auto-connect), [visibilidade na loja](https://developer.chrome.com/docs/webstore/cws-dashboard-distribution), [cadastro pago](https://developer.chrome.com/docs/webstore/register)
- Edge: [ligação com programa do computador](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging), [aviso do modo de desenvolvedor](https://support.microsoft.com/en-us/edge/developer-mode-extension-notification)
- Ataques de 2026: [ShadowPrompt](https://thehackernews.com/2026/03/claude-extension-flaw-enabled-zero.html), [ClaudeBleed](https://www.securityweek.com/vulnerability-in-claude-extension-for-chrome-exposes-ai-agent-to-takeover/), [clique falso](https://thehackernews.com/2026/07/claude-for-chrome-flaw-lets-other.html)
- [Uso seguro do Claude no Chrome](https://support.claude.com/en/articles/12902428-using-claude-in-chrome-safely), que também declara risco maior que zero
