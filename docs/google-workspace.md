# Google Workspace no zylos-next

## 1. O que é
O zylos usa os servidores MCP oficiais do Google Workspace.
Isso inclui Gmail, Agenda, Drive, Docs, Planilhas, Apresentações, Tarefas e Contatos.
O sistema lê e age na sua conta Google através desses servidores.
Cada ferramenta vira um comando no formato `mcp.<servidor>.<ferramenta>`.
Por exemplo: `mcp.gmail.search_threads`.

## 2. Passo 1: criar o cliente OAuth no Google Cloud (uma vez)
1. Entre em console.cloud.google.com com a sua conta Google.
2. Crie um projeto com qualquer nome.
3. Ative as APIs: gmailmcp, calendarmcp, drivemcp, docsmcp, sheetsmcp, slidesmcp, tasksmcp e people.
4. Ative também as APIs dos produtos: Gmail, Calendar, Drive, Docs, Sheets, Slides e People.
5. A API Tasks não precisa de API separada.
6. Vá para a tela de consentimento OAuth ("Google Auth Platform").
7. Escolha o tipo de público "Externo".
8. Coloque o nome do app e seu e-mail de contato.
9. Em "Público-alvo", adicione a própria conta como usuário de teste.
10. Crie a credencial "ID do cliente OAuth".
11. Escolha o tipo **App para computador** (Desktop app).
O motivo é simples: o zylos recebe a volta do login num endereço do próprio computador (http://127.0.0.1 com porta que muda a cada login). Só o tipo "App para computador" aceita isso sem precisar cadastrar um endereço fixo.
12. Baixe o arquivo JSON.
13. Salve o arquivo como `~/.zylos/google-cliente.json`.
No Windows, salve na pasta do usuário como `.zylos\google-cliente.json`.
Esse arquivo tem um segredo. Nunca cole no chat, nunca ponha no repositório e nunca mande por e-mail.

## 3. Prazo do login em modo de teste
Com o app em status "Teste" e público "Externo", o Google derruba o login depois de 7 dias.
O zylos passa a pedir login de novo.
Para o login não vencer, vá em "Público-alvo" e clique em "Publicar app" (status "Em produção").
Para uso pessoal com menos de 100 usuários, não precisa de verificação do Google.
A tela de login vai mostrar o aviso "O Google não verificou este app".
Clique em "Avançado" e depois em "Acessar (nome do app)".
Você tem uma escolha:
- Deixar em teste: você refaz o login a cada 7 dias.
- Publicar: o login dura até você revogar.

## 4. Passo 2: ligar no zylos
Execute o comando: `zylos-cli mcp preset google`.
Isso acrescenta os 8 servidores ao arquivo `~/.zylos/mcp.toml`.
Se quiser usar outro arquivo de cliente, use `--cliente CAMINHO`.
Confira se funcionou com o comando: `zylos-cli mcp listar`.

## 5. Passo 3: fazer login uma vez para todos
Execute o comando: `zylos-cli mcp login google`.
O navegador vai abrir.
Escolha a conta, marque todas as permissões e confirme.
Uma página vai dizer "Pronto, login feito".
O login vale para os 8 servidores do grupo "google".
Depois, recarregue os servidores MCP do gateway ou reinicie o zylos.
Para sair, execute: `zylos-cli mcp logout google`.
Os tokens ficam em `~/.zylos/mcp-oauth/google.json`. Eles servem só para o seu usuário.

## 6. Permissões pedidas (escopos mínimos)
O sistema pede as permissões mínimas para cada servidor:
- Gmail: gmail.readonly, gmail.compose, gmail.modify. Não usa o acesso total `mail.google.com`.
- Agenda: calendar.calendarlist.readonly, calendar.events.freebusy, calendar.events.readonly, calendar.events.
- Drive: drive.readonly, drive.file. O escopo "drive.file" só deixa mexer em arquivos criados ou abertos pelo zylos. O escopo "drive.readonly" deixa ler todos os arquivos.
- Docs: documents.readonly, documents.
- Planilhas: spreadsheets.readonly, spreadsheets.
- Apresentações: presentations.readonly, presentations.
- Tarefas: tasks.readonly, tasks.
- Contatos: contacts.readonly, userinfo.profile.

## 7. O que pede sua aprovação
Toda ferramenta que apenas lê roda sozinha.
Toda ferramenta que muda algo pede a sua aprovação.
Algumas ferramentas pedem aprovação SEMPRE, mesmo com regras automáticas ou confirmação do próprio Google.
O motivo é que elas enviam, apagam, compartilham ou avisam outra pessoa.

Gmail (envia, apaga, move ou cria regras):
- send_message, reply, forward
- trash_thread, trash_message
- apply_sensitive_thread_label, apply_sensitive_message_label
- mark_thread_spam, mark_message_spam
- unlabel_thread, unlabel_message
- create_filter (um filtro pode encaminhar e-mails; de propósito, o zylos não pede a permissão `gmail.settings.basic`, então criar filtro fica bloqueado pelo próprio Google até alguém decidir liberar)

Agenda (cria, muda, apaga ou avisa outras pessoas):
- create_event, update_event, delete_event, respond_to_event

Drive (compartilha, apaga, muda ou comenta):
- share_file, request_access, trash_file, update_file
- upload_file_revision, add_comment_reply, resolve_comment_thread

Planilhas (apaga dados em lote):
- batch_clear_values

Apresentações (muda o arquivo):
- update_presentation

Tarefas (apaga a tarefa):
- delete_task

## 8. Resumo da manhã e código de verificação
**Resumo da manhã.** A tela Preferências > Ajustes automáticos liga o resumo da manhã e define a hora. Se o sistema tiver a variável `ZYLOS_RESUMO_MANHA`, ela manda sobre a tela.
Ele sai todo dia, na hora escolhida, com a agenda do dia, os e-mails que pedem resposta e o que os bots fizeram à noite.
Ele usa os servidores `agenda` e `gmail` e só lê. Fonte fora do ar aparece como "não consegui ler".
`GET /api/v1/resumo-da-manha` mostra o de agora sem enviar.

**Relatório diário.** Vai no mesmo aviso, depois do resumo, e sai todo dia mesmo com o resumo desligado (às 8h, se nenhuma hora foi escolhida).
Diz se o zylos está funcionando, o que ele consertou ou achou sozinho, se a cópia de segurança saiu, que mensagem ficou sem resposta e que chave ou conector parou; o que não deu para conferir aparece como "não conferido".
O último fica no painel do Sentinel e em `GET /api/v1/relatorio-diario`; `POST` na mesma rota confere na hora, sem enviar. `ZYLOS_RELATORIO_DIARIO=0` desliga.

**Código de verificação.** Desligado até você autorizar: ponha `codigos = true` no servidor `gmail` do `mcp.toml`.
Com isso, a ferramenta `navegador.preencher_codigo` procura o código que o site acabou de mandar e preenche o campo da página.
- Antes de preencher, você vê o site e o remetente e diz sim. Nenhum modo de aprovação dispensa a pergunta.
- Só vale e-mail dos últimos 10 minutos e de remetente do mesmo site da página.
- O bot não recebe o código, e ele não fica gravado.
- Se o bot também pode ler o seu e-mail (`mcp.gmail.*`), ele consegue abrir a mensagem por lá. Para ele nunca ver o código, tire essa permissão dele.

## 9. E o Gmail antigo (`crates/zylos-integrations/specs/gmail.yaml`)?
Ele fica como plano B, sem nenhuma mudança.
É a integração antiga que envia com aprovação, lista e lê e-mail, e lê a agenda.
Ele usa as variáveis GMAIL_CLIENT_ID e GMAIL_CLIENT_SECRET e não depende dos servidores MCP.
Bots que já usam o Gmail antigo continuam funcionando.
Use o Gmail antigo quando os servidores MCP do Google estiverem fora do ar ou recusarem o login.
Os dois sistemas não se misturam.
O MCP usa o login do grupo "google". O spec antigo usa o próprio login.

## 10. Problemas comuns
- "o servidor de autorização recusou: access_denied": a conta não está como usuário de teste ou as permissões foram desmarcadas.
- "redirect_uri_mismatch": o cliente criado não é do tipo App para computador.
- Login pedido de novo depois de 7 dias: veja a seção 3 sobre o prazo em modo de teste.
- "API não ativada": falta ativar a API do serviço e a API MCP do serviço na seção 2.
