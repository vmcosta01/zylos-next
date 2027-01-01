# POP — Conectar e desconectar a conta Google Workspace (MCP) (Procedimento Operacional Padrão)

**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`arquivo/operacao/playbooks/workflow-orchestration.md`](../arquivo/operacao/playbooks/workflow-orchestration.md)
**Runbook Relacionado:** `runbooks/rb-zylos-servidor-mcp.md`
**Público:** a própria pessoa dona do zylos (com ajuda do agente zylos executando este POP)
**Tempo Estimado:** 10-20 minutos

## 1. Objetivo

Padroniza a operação de conectar a conta Google da pessoa (Gmail, Agenda, Drive, Docs, Planilhas, Apresentações, Tarefas e Contatos) ao zylos pelos servidores MCP oficiais do Google Workspace, fazer o login OAuth, conferir quais ferramentas sempre pedem aprovação e desconectar (logout) no fim.

## 2. Pré-Condições

Checklist obrigatório antes de iniciar:

- [ ] O gateway está no ar: abrir `http://127.0.0.1:3000/api/v1/health` no navegador ou pedir ao zylos para conferir. Deve responder sem erro.
- [ ] O arquivo de cliente OAuth do Google existe em `~/.zylos/google-cliente.json` (o JSON baixado do Google Cloud, com o `client_id` e o segredo). Ele é obrigatório para o login do grupo `google`. Se não existe, pare: ele não pode ser criado pelo zylos, só baixado do Google Cloud por você.
- [ ] O gateway está rodando no seu PC (não é preciso equipe nem janela de manutenção: uso pessoal, uma pessoa).
- [ ] Você tem a senha da conta Google em mãos para o navegador que vai abrir no login.

**Regra:** se qualquer pré-condição não for atendida, NÃO iniciar. Resolver primeiro (na dúvida, peça ao zylos para rodar `zylos-cli mcp listar` e mostrar o estado atual).

## 3. Procedimento

### Passo 1: Instalar o preset do Google Workspace (2 minutos)

```bash
zylos-cli mcp preset google
```

**Output esperado:** mensagem dizendo quais servidores foram acrescentados ao `~/.zylos/mcp.toml`. São 8: `gmail`, `agenda`, `drive`, `docs`, `planilhas`, `apresentacoes`, `tarefas` e `contatos`. Os que já existiam são apenas reportados como "já existentes" e ficam intactos.
**Se falhar:** confira se o `ZYLOS_MCP_FILE` aponta para o `~/.zylos/mcp.toml` e rode de novo. O comando só acrescenta, nunca estraga o arquivo existente.

### Passo 2: Conferir os servidores instalados (1 minuto)

```bash
zylos-cli mcp listar
```

**Output esperado:** lista dos 8 servidores do Google com a coluna de login indicando o grupo `google` (ainda sem login guardado). Todos usam `oauth_cliente_arquivo = ~/.zylos/google-cliente.json`.
**Se falhar:** rode o Passo 1 de novo e confira o output. Se ainda assim não aparecer, vá para § Rollback.

### Passo 3: Fazer o login OAuth do grupo google (5 minutos)

```bash
zylos-cli mcp login google
```

**Output esperado:** o navegador padrão abre na página de consentimento do Google pedindo os escopos de Gmail, Agenda, Drive, Docs, Planilhas, Apresentações, Tarefas, Contatos e perfil. Depois de você aceitar, a CLI mostra que o login foi guardado. Um só login serve para os 8 servidores (mesmo grupo `google`).
**Se falhar:** se o navegador não abrir sozinho, a CLI mostra o endereço para copiar e colar. Se o Google recusar, confira o arquivo `~/.zylos/google-cliente.json` e tente de novo.

### Passo 4: Conferir que o login ficou guardado (1 minuto)

```bash
zylos-cli mcp listar
```

**Output esperado:** os 8 servidores aparecem com o login `google` marcado como guardado. Os tokens ficam só no seu usuário, nunca no repositório.
**Se falhar:** repita o Passo 3.

### Passo 5: Conferir as aprovações sempre exigidas (3 minutos)

Este passo é de conferência, não tem comando: pergunte ao zylos (ou leia o `mcp.toml` em `~/.zylos/mcp.toml`) e confirme que as seguintes ferramentas têm `sempre_aprovar` e, por isso, vão pedir a sua aprovação TODA vez, mesmo em modo que dispensa aprovação:

- **gmail:** `send_message`, `reply`, `forward`, `trash_thread`, `trash_message`, `apply_sensitive_thread_label`, `apply_sensitive_message_label`, `mark_thread_spam`, `mark_message_spam`, `unlabel_thread`, `unlabel_message`, `create_filter`
- **agenda:** `create_event`, `update_event`, `delete_event`, `respond_to_event`
- **drive:** `share_file`, `request_access`, `trash_file`, `update_file`, `upload_file_revision`, `add_comment_reply`, `resolve_comment_thread`
- **docs:** `update_doc`
- **planilhas:** `batch_clear_values`
- **apresentacoes:** `update_presentation`
- **tarefas:** `delete_task`
- **contatos:** nenhuma (todas as ferramentas são de leitura)

**Output esperado:** a lista acima confere com o que o zylos mostrar. Todas essas ferramentas são classificadas como `irreversivel` (enviam, apagam, compartilham ou avisam outras pessoas).
**Se falhar:** se alguma ferramenta dessas aparecer sem aprovação sempre exigida, NÃO use o zylos com a conta Google e vá para § Rollback (desconectar), depois investigue o `mcp.toml`.

### Passo 6: Provar que a conexão funciona (2 minutos)

Pergunte ao zylos algo de leitura que use uma ferramenta do Google, por exemplo pedir para listar as agendas ou procurar um e-mail. Leitura não pede aprovação; o agente deve responder usando `mcp.agenda.*` ou `mcp.gmail.*`.

**Output esperado:** resposta real com dados da sua conta (nomes de agendas, e-mails etc.). Na primeira chamada, se o gateway precisar renovar o token, ele faz sozinho.
**Se falhar:** rode `zylos-cli mcp listar` de novo; se o login sumiu, refaça o Passo 3.

## 4. Validação Pós-Execução

Checklist depois de completar os passos:

- [ ] `GET /api/v1/health` do gateway responde sem erro.
- [ ] `zylos-cli mcp listar` mostra os 8 servidores com o login `google` guardado.
- [ ] A lista de `sempre_aprovar` do Passo 5 confere.
- [ ] Uma chamada de leitura (Passo 6) funcionou de ponta a ponta.
- [ ] O arquivo `~/.zylos/google-cliente.json` continua só na sua pasta, sem ser copiado para lugar nenhum.

## 5. Rollback

**Quando acionar:** qualquer passo falhou de forma que a conta ficou conectada num estado que você não confia, ou você simplesmente decidiu não usar a integração.

1. Esquecer o login de todo o grupo (tokens apagados):

```bash
zylos-cli mcp logout google
```

**Output esperado:** confirmação de que o login `google` foi esquecido. A partir daí os servidores não têm token e o zylos não consegue chamar as ferramentas do Google.

2. Se você também quer tirar os 8 servidores do `mcp.toml`: não existe ainda um comando de "des-instalar preset". Apague à mão os blocos `[[servidor]]` com `oauth_grupo = "google"` no `~/.zylos/mcp.toml`, guardando uma cópia do arquivo antes (o login do Google é o único conjunto acrescentado pelo preset, então o resto do arquivo não deve ser tocado).

3. No Google Cloud, se quiser, revogue o acesso do aplicativo na página de permissões da sua conta Google (fora do zylos).

**Validação pós-rollback:** `zylos-cli mcp listar` não mostra mais login guardado; chamadas a ferramentas `mcp.gmail.*` (etc.) falham por falta de token — isso é o esperado.
**Notificações obrigatórias:** nenhuma (uso pessoal de uma pessoa).

## 6. Quando NÃO Usar Este POP

- Quer inscrever o zylos como servidor MCP em outro programa (Claude Code, Cursor, VS Code, Zed etc.) → use `zylos-cli mcp inscrever <cliente>`; veja o POP de `playbooks/pop-mcp-conectar-cliente.md`, é outro procedimento.
- Quer conectar servidores MCP que NÃO são do Google Workspace → o preset aqui é só o `google`; outros servidores entram à mão no `mcp.toml`.
- Problema no gateway em si (não sobe, health falha por outro motivo) → use `runbooks/zylos-gateway.md` ou `playbooks/pop-gateway-restart.md`, não este POP.
- Criar ou revisar o arquivo de cliente OAuth do Google Cloud → é passo manual seu, fora do zylos; este POP só assume que ele existe.

## 7. Componentes

- `crates/zylos-ferramentas/src/presets/google.toml` — o preset F55 com os 8 servidores, escopos e `sempre_aprovar`.
- `crates/zylos-ferramentas/src/mcp.rs` — cliente MCP, `ConfigServidor`, `PRESET_GOOGLE`, grupo de OAuth, custos e elicitação.
- `apps/zylos-cli/src/mcp_login.rs` — `mcp login`, `mcp logout`, `mcp listar` e `mcp preset`.
- `apps/zylos-cli/src/mcp_inscrever.rs` — inscrição do zylos como servidor MCP em outros clientes (fora do escopo deste POP).
- Rota de saúde: `GET /api/v1/health` no gateway local (`127.0.0.1:3000`).

## 8. Runbook `.runbook.yaml`

```yaml
runbook: pop-google-workspace-conectar
versao: "1.1"
data: 2026-12-15
componente: mcp
pop: playbooks/pop-google-workspace-conectar.md
pre_condicoes:
- gateway saudavel (GET /api/v1/health)
- ~/.zylos/google-cliente.json existe
passos:
- id: preset
  comando: zylos-cli mcp preset google
  esperado: 8 servidores do google acrescentados ao ~/.zylos/mcp.toml
- id: listar-antes
  comando: zylos-cli mcp listar
  esperado: 8 servidores com grupo google, sem login
- id: login
  comando: zylos-cli mcp login google
  esperado: navegador abre, consentimento aceito, login guardado
- id: conferir-aprovacoes
  comando: ler ~/.zylos/mcp.toml
  esperado: sempre_aprovar confere com a lista do POP (gmail, agenda, drive, docs, planilhas, apresentacoes, tarefas; contatos sem nenhum)
- id: listar-depois
  comando: zylos-cli mcp listar
  esperado: 8 servidores com login google guardado
rollback:
- id: logout
  comando: zylos-cli mcp logout google
  esperado: login do grupo google esquecido
- id: remover-servidores
  comando: apagar à mão os blocos [[servidor]] com oauth_grupo = "google" em ~/.zylos/mcp.toml
  esperado: nenhum servidor do google no mcp.toml (comando automático não existe ainda)
```

## Ver também

- [Runbook: usar servidores MCP de terceiros (zylos)](../runbooks/rb-zylos-mcp-cliente.md)
- [RB-zylos-servidor-mcp: o zylos como servidor MCP (F27A)](../runbooks/rb-zylos-servidor-mcp.md)
