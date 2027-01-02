# Runbook: delegar a Claude/Codex, ACP nas duas direções, A2A, coordenação de agentes no mesmo repositório (zylos)
**Versão:** 1.0.0 · **Data:** 2026-12-25 · **Pacotes:** `crates/zylos-ferramentas`, `crates/zylos-acp`, `crates/zylos-a2a`, `crates/zylos-agente`, `apps/zylos-cli`, `apps/zylos-gateway`

## 1. O que é

Este runbook explica como o zylos entrega uma tarefa a um agente de código que você já tem instalado, como fala com editores e com outros agentes, e como vários agentes trabalham no mesmo repositório sem se atropelarem.

## 2. Nível Júnior: passo a passo

### 2.1 Conferir se os agentes estão instalados

1. Abra o terminal no PC.
2. Rode `zylos-cli doutor`.
3. Procure as linhas de `claude`, `codex` e dos agentes ACP.
4. Se um agente não aparecer, instale o programa dele e faça login nele antes de continuar.
5. Se o `zylos-cli doutor` não mostrar o agente, pare e peça ajuda. Não invente comando.

### 2.2 Delegar uma tarefa a um agente externo

1. No chat do bot, peça a delegação, por exemplo: delegue ao Claude Code a tarefa de corrigir um erro.
2. O bot chama `codigo.delegar_claude` ou `codigo.delegar_codex`.
3. A chamada pede aprovação. Aprove ou recuse.
5. O resultado traz o diff. Para aplicar na pasta real, o bot chama `codigo.aplicar_delegacao`, que pede aprovação de novo.
6. Se a aprovação for recusada, o diff fica guardado e nada muda na pasta real.
7. O cartão que pede para aplicar mostra o diff. Antes dele, o zylos pode avisar que o relato do agente não bate com o que mudou (F39.68): arquivo que mudou sem ele contar, arquivo que ele disse ter escrito e não está no diff, arquivo fora da pasta pedida, ou mudança na pasta de verdade enquanto ele trabalhava. O aviso não bloqueia nada: leia o diff com mais cuidado antes de aceitar.
8. A mesma conferência fica no livro de evidências, na chamada `codigo.delegar_*`, com o custo que o agente informou. O zylos não tem como medir esse custo por fora. Arquivo que um comando do agente criou aparece como "sem contar" quando a resposta dele não cita o nome.

### 2.3 Usar o zylos dentro de um editor

1. No editor, configure o agente para abrir `zylos-cli acp --bot <nome>`.
2. Use um nome de bot que já existe no zylos.
3. Quando o editor pedir permissão, decida: permitir uma vez, sempre permitir ou recusar.
4. A mesma aprovação pode ser decidida no cockpit, no desktop ou no Telegram. Quem decidir primeiro vence.
5. Se o editor não abrir o processo, pare e rode `zylos-cli doutor` para conferir o ambiente.

### 2.4 Usar o zylos como cérebro de assinatura

2. Use um agente logado na assinatura, como Claude Code ou Codex.
3. O bot pensa pelo agente externo, sem chave de API.
4. O agente externo só lê, numa pasta vazia. Ele não edita nada por conta própria.
5. Se a variável não estiver ligada, o zylos recusa e não abre o agente.

### 2.5 Quando parar e pedir ajuda

Pare e peça ajuda se: o `zylos-cli doutor` não listar o agente; a aprovação ficar esperando sem resposta; o diff não aparecer; ou o editor não abrir o `zylos-cli acp`.

## 3. Nível Pleno: comandos, variáveis e falhas

### 3.1 Comandos

| Comando | Para que serve |
|---|---|
| `zylos-cli doutor` | Lista `claude`, `codex` e agentes ACP com versão |
| `zylos-cli acp --bot <nome>` | Um bot do zylos como agente ACP por stdio |
| `zylos-cli exportar --para claude-code` | Exporta as skills para o Claude Code |
| `zylos-cli exportar --para codex` | Exporta as skills para o Codex |
| `zylos-cli exportar --para copilot` | Exporta as skills para o Copilot |
| `zylos-cli exportar --para gemini` | Exporta as skills para o Gemini |

### 3.2 Variáveis

| Variável | Para que serve |
|---|---|
| `ZYLOS_CLAUDE_BIN` | Caminho do programa `claude` |
| `ZYLOS_CODEX_BIN` | Caminho do programa `codex` |
| `ZYLOS_DELEGACOES_DIR` | Pasta onde ficam as delegações |
| `ZYLOS_ASSINATURA_COMO_CEREBRO` | Liga o cérebro de assinatura com valor `1` |
| `ZYLOS_AGENTES_ACP` | Arquivo de fichas de agentes ACP |
| `ZYLOS_AGENTES_A2A` | Arquivo de fichas de agentes A2A |
| `ZYLOS_A2A_BOTS` | Bots expostos como A2A, separados por vírgula |
| `ZYLOS_A2A_URL_PUBLICA` | URL pública do cartão A2A |
| `ZYLOS_WEB_PERMITIR_PRIVADOS` | Permite URL de rede interna no modelo A2A |
| `ZYLOS_DADOS` | Pasta de dados do zylos |

### 3.3 Ferramentas

| Ferramenta | Para que serve |
|---|---|
| `codigo.delegar_claude` | Delega ao Claude Code |
| `codigo.delegar_codex` | Delega ao Codex CLI |
| `codigo.delegar_acp` | Delega a um agente ACP |
| `codigo.aplicar_delegacao` | Aplica o diff guardado na pasta real |
| `agente.a2a` | Delega a qualquer agente A2A pela URL |
| `agente.a2a.<nome>` | Delega a um agente de `agentes_a2a.toml` |
| `agente.delegar` | Delega a um subagente, com `destino = "acp:<ficha>"` |
| `agentes.listar` | Lista quem mais está na mesma pasta |
| `agentes.mensagem` | Envia mensagem a outro agente |

### 3.4 Rotas

| Rota | Para que serve |
|---|---|
| `/.well-known/agent-card.json` | Cartão do primeiro bot exposto |
| `/api/v1/a2a/:bot/.well-known/agent-card.json` | Cartão de cada bot exposto |
| `/api/v1/a2a/:bot` | JSON-RPC 2.0 do A2A |
| `/api/v1/aprovacoes` | Lista aprovações |
| `/api/v1/aprovacoes/:id/decidir` | Decide uma aprovação |
| `/api/v1/bots/:nome/executar` | Executa um bot |
| `/api/v1/execucoes/:id` | Mostra uma execução |
| `/api/v1/execucoes/:id/eventos` | Eventos ao vivo de uma execução |
| `/api/v1/agui/run` | Execução AG-UI |
| `/api/v1/agui/:bot/run` | Execução AG-UI de um bot |

### 3.5 Falhas e consertos

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `zylos-cli doutor` não lista o agente | Programa não instalado ou sem login | Instale o programa e faça login |
| Delegação não abre o agente | `ZYLOS_CLAUDE_BIN` ou `ZYLOS_CODEX_BIN` errado | Confira o caminho do programa |
| Cérebro de assinatura recusa | `ZYLOS_ASSINATURA_COMO_CEREBRO` não é `1` | Ligue a variável com valor `1` |
| A2A sem cartão | `ZYLOS_A2A_BOTS` vazio | Liste o bot na variável |
| A2A responde `-32009` | `A2A-Version` diferente | Use a versão `1.0` |
| Gravação recusada com "leia de novo" | Outro agente mudou o arquivo | Leia o arquivo de novo e tente outra vez |
| Gravação recusada sem ter lido | Outro agente ativo gravou o arquivo | Leia o arquivo antes de gravar |
| "o editor não está ligado ao zylos" | A conversa do editor fechou ou perdeu o contato com o gateway | Reabra a conversa no editor e repita |
| Editor não abre o zylos | Comando do editor errado | Use `zylos-cli acp --bot <nome>` |

## 4. Nível Sênior: decisões, limites e riscos

### 4.1 Decisões

- Delegação com edição usa `git worktree`. A pasta real só muda no segundo aceite, em `codigo.aplicar_delegacao`.
- Cada delegação pede aprovação. O id do diff fica preso ao bot que pediu.
- O Claude Code roda com `claude -p --output-format stream-json`. As permissões viram `--allowedTools`.
- O Codex roda com `codex exec --json`. O sandbox segue a permissão: só leitura ou `workspace-write`.
- O adaptador ACP é genérico. Fichas de fábrica e fichas do usuário vivem em `~/.zylos/agentes_acp.toml`.
- O zylos como agente ACP é um cliente fino do gateway. Execução, aprovação, rastro e evidência ficam no gateway.
- A2A usa JSON-RPC 2.0 por HTTP, com SSE no fluxo. O cartão não traz ALMA.
- O cliente A2A não segue redirecionamento. A interface fica na mesma origem do cartão.
- O token A2A vai só por `https` ou `localhost`. A URL do modelo bloqueia rede interna, salvo `ZYLOS_WEB_PERMITIR_PRIVADOS`.
- O cérebro de assinatura roda só leitura, numa pasta vazia. As ferramentas do zylos vão descritas em texto.
- A coordenação guarda, por arquivo, a versão que cada agente conhece. Aviso com diff vai antes da próxima chamada ao modelo.

### 4.2 Limites

- Em só leitura, o Claude Code ainda lê fora da pasta.
- O hash do patch no `aplicar` não foi feito.
- O cérebro de assinatura não tem streaming por token nem controle fino de tokens.
- O custo do cérebro aparece em uso, não em dinheiro de API.
- O zylos como agente ACP não anuncia imagem nem MCP HTTP.
- Arquivos, terminal e servidores MCP do editor já servem às ferramentas do bot, com aprovação antes (veja `docs/acp.md`), mas só foram testados com um editor simulado.
- Fichas `agente_cli` e `agente_acp` só valem com `ZYLOS_ASSINATURA_COMO_CEREBRO=1`.
- O painel com worktree fica na F31.

### 4.3 Riscos

- Um agente externo pode ler fora da pasta em só leitura. Trate a pasta como limite de escrita, não de leitura.
- Sem o segundo aceite, o diff não entra na pasta real. Não pule `codigo.aplicar_delegacao`.
- A aprovação do editor pode ser decidida em outro lugar. Quem decidir primeiro vence.
- A2A sem `ZYLOS_A2A_BOTS` não expõe nada. Não presuma que o bot está fora se a variável estiver vazia.
- A coordenação recusa gravação sobre versão antiga. Isso evita conflito silencioso, mas exige reler o arquivo.

## 5. Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 27.8 | Trait `AgenteExterno` | `crates/zylos-ferramentas/src/agentes_externos/mod.rs` |
| 27.9 | Claude Code | `crates/zylos-ferramentas/src/agentes_externos/claude.rs` |
| 27.10 | Codex CLI | `crates/zylos-ferramentas/src/agentes_externos/codex.rs` |
| 27.11 | Antigravity e outros | `crates/zylos-ferramentas/src/agentes_externos/acp.rs` |
| 27.12 | Ferramentas `codigo.delegar_*` | `crates/zylos-ferramentas/src/agentes_externos/mod.rs` |
| 27.13 | "Assinatura como cérebro" | `crates/zylos-agente/src/cerebro_agente.rs` |
| 27.14 | Detecção e diagnóstico | `crates/zylos-ferramentas/src/agentes_externos/mod.rs` |
| 27.15 | ACP como agente | `apps/zylos-cli/src/acp.rs` |
| 27.16 | ACP como cliente | `crates/zylos-acp/src/cliente.rs` |
| 27.17 | A2A como servidor | `apps/zylos-gateway/src/a2a_api.rs` |
| 27.18 | A2A como cliente | `crates/zylos-ferramentas/src/a2a.rs` |
| 27.19 | Ponte para AG-UI | `apps/zylos-gateway/src/agui_api.rs` |
| 27.20 | Sessões ACP | `crates/zylos-acp/src/agente.rs` |
| 27.21 | Turno de prompt ACP | `crates/zylos-acp/src/agente.rs` |
| 27.22 | Permissões ACP = aprovação do F15 | `crates/zylos-acp/src/agente.rs` |
| 27.23 | Arquivos e terminal do editor | `crates/zylos-acp/src/agente.rs` |
| 27.24 | Servidores MCP vindos do editor | `crates/zylos-acp/src/agente.rs` |
| 27.25 | Cliente ACP servindo fs/terminal/permissão | `crates/zylos-acp/src/cliente.rs` |
| 27.26 | Agentes ACP como subagentes e como cérebro | `crates/zylos-agente/src/cerebro_agente.rs` |
| 27.27 | Configuração dos editores | `docs/acp.md` |
| 27.28 | Conformidade ACP | `crates/zylos-acp/tests/conformidade.rs` |
| 34.3 | Coordenação de agentes no mesmo repositório | `crates/zylos-agente/src/coordenacao.rs` |
| 32.10 | Painel de agentes paralelos com worktree e rewind | `apps/zylos-cockpit/src/components/projetos_panel.rs` |
| 37.13 | Subagentes declarados em arquivo | `apps/zylos-gateway/src/agentes_arquivo.rs` |
| F39.37 | Retomada da sessão certa do agente externo | `crates/zylos-ferramentas/src/retomada.rs` |
| F39.68 | Auditoria do que um agente externo fez | `crates/zylos-ferramentas/src/agentes_externos/mod.rs` |
| 60.6 | Levar o zylos para outros agentes de código | `apps/zylos-cli/src/exportar.rs` |
| 78.5 | AG-UI 1.0 | `crates/zylos-agente/src/agui_oficial.rs` |

## Complemento de 2026-12-26: o agente externo recebe o contexto e aparece na conta certa

- **Contexto.** Na primeira mensagem, o zylos põe antes da tarefa as regras da pasta (`ZYLOS.md`) e as memórias do bot que combinam com o pedido. Segredos são mascarados, o texto para em 12.000 letras e a busca desiste em 5 segundos sem travar a tarefa. Ao retomar uma sessão, nada é repetido. Bot sem acesso à memória, e conversa temporária, não mandam memória nenhuma.
- **Conta.** O zylos marca o programa que abre com `ZYLOS_NINHADA`. Se esse programa chamar `zylos -p`, a execução nasce como subagente, e o painel de custos separa "pessoa" de "subagente". A marca só vale se apontar para um processo pai ainda vivo: variável herdada por acaso não conta. Ela não dá nem tira permissão.

| Sintoma | Causa provável | Conserto |
| --- | --- | --- |
| O agente externo ignora uma regra da pasta | O `ZYLOS.md` não está na raiz da pasta da tarefa nem no caminho até ela | Crie o arquivo ali |
| O agente externo não sabe o que o bot lembra | O bot não tem `memoria.buscar`, ou nada na memória combina com o pedido | Dê a ferramenta ao bot, ou escreva o fato no pedido |
| Execução de subagente aparece como da pessoa | O programa foi aberto por fora do zylos | É o esperado |

| Item | O que entrega | Onde está no código |
| --- | --- | --- |
| F39.70 | Memória e regras na conversa do agente externo | `crates/zylos-ferramentas/src/agentes_externos/envelope.rs` |
| F39.71 | Gasto de subagente separado do da pessoa | `crates/zylos-processos/src/ninhada.rs`, `apps/zylos-cli/src/ninhada.rs`, `apps/zylos-gateway/src/rastro_api.rs` |

## Complemento de 2026-12-26: desinstalar o zylos de outro agente sem apagar a configuração

### Como usar (passo a passo simples)

1. Abra o terminal no PC.
2. Rode `zylos-cli desinstalar`. Ele só mostra o plano, sem mudar nada.
3. Se concordar com o plano, rode `zylos-cli desinstalar --sim`. Ele desliga o daemon depois da resposta em curso.
4. O comando tira só as entradas `zylos` e `zylos-*` das configurações de outros programas.
5. O resto do arquivo de cada programa fica como estava.
6. Para apagar também a pasta de dados, rode `zylos-cli desinstalar --apagar-dados --sim`.
7. A pasta de dados só é apagada se for provadamente do zylos.
8. Se a pasta for apontada por `ZYLOS_DADOS`, ela nunca é apagada.
9. Para conferir restos depois, rode `zylos-cli doutor`.
10. A varredura só lê e mostra arquivo e motivo.
11. O que não atrapalha aparece como aviso.

### Comandos, variáveis e falhas

| Comando | Para que serve |
|---|---|
| `zylos-cli desinstalar --sim` | Tira o zylos desta máquina, sem apagar a configuração |
| `zylos-cli desinstalar --apagar-dados --sim` | Guarda a pasta de dados ao lado, se ela for do zylos |
| `zylos-cli doutor` | Varre restos e mostra arquivo e motivo |

| Variável | Para que serve |
|---|---|
| `ZYLOS_DADOS` | Variável que aponta para a pasta de dados; se ela estiver ligada, a pasta nunca é apagada |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| Configuração de outro programa mudou além do zylos | Entrada de outro programa foi apagada | Rode `zylos-cli desinstalar --sim` de novo e confira o plano antes de aplicar |
| Pasta de dados não foi apagada | Pasta não é provadamente do zylos ou `ZYLOS_DADOS` aponta para ela | Confira se a pasta é `.zylos` com o arquivo sentinela e se `ZYLOS_DADOS` não está ligada |
| Restos aparecem no `zylos-cli doutor` | Arquivo ou entrada ainda presente | Confira o arquivo e o motivo mostrados |
| Daemon ainda responde | Resposta em curso | Aguarde o fim da resposta |

### Limites e riscos

- O código não oferece um comando para desfazer a desinstalação.
- Sem `--sim`, nada é mudado: o comando só mostra o plano.
- Sem `--apagar-dados`, a pasta de dados fica guardada.
- Com `--apagar-dados`, a pasta é guardada ao lado como `.apagada-<AAAAMMDD-HHMMSS>`; só com `--sem-copia` ela é apagada de vez.
- A pasta apontada por `ZYLOS_DADOS` nunca é apagada.
- A varredura de restos só lê e mostra; ela não apaga nada.
- 🟡 O item F39.55 tem código pronto, mas ainda sem prova em uso real.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| F39.55 | Desinstalar o zylos de um agente externo não apaga config do usuário | `apps/zylos-cli/src/desinstalar.rs` |

## Ver também

- [RB-zylos-aprovacao-unica: Caixa Única de Aprovações (F15)](rb-zylos-aprovacao-unica.md)
- [Runbook: projetos com coordenador (zylos)](rb-zylos-projetos.md)
