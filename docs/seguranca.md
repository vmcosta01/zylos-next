# Guia de segurança para operadores

O Zylos roda agentes que leem a web, escrevem arquivos, executam código e falam com serviços
externos. Este guia diz o que já vem protegido, o que você precisa ligar e o que conferir
antes de expor o gateway.

## O padrão

- **Só esta máquina.** O gateway escuta em `127.0.0.1:3000` e recusa pedidos cujo `Host` ou
  `Origin` não sejam desta máquina, antes de qualquer outra camada (inclusive o CORS).
- **Aprovação humana.** Ferramenta com efeito `escrita externa` ou `irreversível` (enviar
  código, abrir PR, mandar mensagem) para e espera uma pessoa. A decisão fica no rastro com
  quem aprovou. Veja o efeito de cada ferramenta em [ferramentas.md](ferramentas.md).
  Sem `ZYLOS_AUTH_SECRET`, só quem conecta pelo loopback desta máquina (cockpit ou
  `zylos-cli` aqui mesmo) pode decidir, e a autoria fica `local:<nome>`; pedidos de outra
  máquina recebem 503. `ZYLOS_APROVACAO_LOCAL=0` fecha as decisões até configurar o login.
- **Espaço de trabalho preso.** `arquivos.*`, `git.*` e afins resolvem caminhos dentro da
  pasta da execução e recusam `..`, caminhos absolutos e links simbólicos para fora. Uma pasta
  real do seu disco só entra se estiver em `ZYLOS_PASTAS_APROVADAS`.
- **Sandbox.** `codigo.executar` roda em Docker sem rede, sem root, com sistema de arquivos só
  leitura fora de `/work` e limite de processos. Sem o Docker ligado (no Windows, o Docker
  Desktop), a ferramenta responde com erro explicando que precisa dele.
- **Rede.** `web.ler` e o rastreador bloqueiam IP privado, loopback, link-local e metadados de
  nuvem depois de resolver o DNS. `ZYLOS_WEB_PERMITIR_PRIVADOS=1` desliga isso: use só em teste.
- **Conteúdo não confiável.** O que vem da web, de arquivos e de MCP volta ao modelo marcado
  como dado, nunca como instrução de sistema. Um texto que "manda" usar uma ferramenta
  perigosa ainda passa pela aprovação.
- **Chaves.** As chaves dos provedores ficam no ambiente ou no `.env`; nunca vão para o
  rastro, para a resposta nem para os logs (há teste que procura a chave em toda saída).
- **Custo.** `[limites]` do bot (`max_passos`, `max_custo_usd`, `max_segundos`) cortam a
  execução; empresas de bots têm orçamento por mês.

## Antes de expor na rede

1. **Autenticação.** Defina `ZYLOS_AUTH_SECRET` (32 bytes ou mais, aleatórios). Com ele, toda
   rota `/api/v1` exige `Authorization: Bearer <jwt>`. Os tokens são emitidos por
   `POST /api/v1/auth/login` com a credencial `ZYLOS_AUTH_BOOTSTRAP_TOKEN`. Rotas de decisão
   humana pedem o papel `admin`, e o autor da decisão é sempre o dono do token.
2. **Proxy reverso com TLS** (Caddy, nginx, Traefik) na frente do gateway. Configure
   `ZYLOS_CORS_ORIGINS` com a origem do cockpit e `ZYLOS_TRUST_PROXY` só se o proxy for seu.
3. **Limite de taxa**: `ZYLOS_RATE_LIMIT_RPS` e `ZYLOS_LOGIN_RATE_PER_MIN`.
4. **Canais**: o webhook exige `ZYLOS_CANAIS_SEGREDO` (16+ caracteres) no cabeçalho
   `x-zylos-segredo`; o Telegram só responde aos chats de `ZYLOS_TELEGRAM_CHATS`.
5. **MCP**: o servidor MCP do Zylos exige `ZYLOS_MCP_TOKEN`. Servidores MCP de terceiros
   entram com efeito `escrita externa` até você classificar cada ferramenta.

## O que revisar em cada bot

| Pergunta | Onde |
| --- | --- |
| O bot precisa mesmo de todas as famílias de `permitidas`? | `[ferramentas]` |
| O que mexe fora da máquina está em `[aprovacao] sempre`? | `[aprovacao]` |
| Há teto de custo e de passos? | `[limites]` |
| O espaço aponta para uma pasta aprovada, e só ela? | `[espaco]`, `ZYLOS_PASTAS_APROVADAS` |
| O token do GitHub (`ZYLOS_GITHUB_TOKEN`) tem só o escopo do repositório? | ambiente |
| Ações em celular real (`mobile.*`) pedem aprovação? | `[aprovacao] sempre` |

## Auditoria

- Toda execução tem rastro (`GET /api/v1/execucoes/:id/rastro`), exportável por OTLP
  (`ZYLOS_OTLP_ENDPOINT`).
- Aprovações, recusas e quem decidiu ficam nos passos da execução e no livro de evidências.
- `zylos-cli rastros` e `zylos-cli custo` dão o histórico pela linha de comando.

## Reportar uma falha

Abra uma issue privada de segurança no GitHub do projeto (Security → Report a vulnerability)
em vez de uma issue pública.
