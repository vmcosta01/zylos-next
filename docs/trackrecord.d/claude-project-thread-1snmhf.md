### 2026-12-28 — F32.14: logins dos bots numa janela própria do Chrome

- 🟡 **32.14, primeira parte:** a pessoa escolhe o bot e o site em Preferências, entra numa janela do Chrome só daquele login, e só aquele bot, só naquele site, navega com ele. O Chrome atual cifra os logins do perfil da pessoa para outro programa não os ler; a proteção não é contornada.
  - Evidência: `bot_usa_o_login_da_janela_so_no_site_dele` percorre o caminho num Chrome de verdade no Linux, com site e cookies de mentira: entrar, outro bot sem o login, fechar e voltar, não sair do site, aprovação de botão e Enter, a pessoa retomar o login e apagar. `so_o_administrador_ve_cria_e_apaga` cobre as rotas.
  - Logins fora da cópia de segurança (`navegador-bots/`): o `.zip` levaria sessões abertas.
  - Revisado pelo `claude-gpt-6.3-astra` e auditado pelo `claude-fable-5.2`; escrito pelo `claude-opus-5-6`.
  - No PC (29/12), perfil vazio e site de mentira: Chrome 5 de 5; Edge 3 de 5, porque ele ainda segurava a pasta ao ser reaberto (defeito 307, código 21). Conserto: `esperar_perfil_livre` espera a trava do navegador anterior sair, e os dois testes passam a rodar também no Edge quando ele existe.
  - Falta: repetir o Edge no PC com o conserto e entrar num site de verdade.
- 🟡 **32.14, segunda parte:** a pessoa pede no aplicativo e confirma no painel da extensão a cópia do login de um site para um bot. A permissão de ler cookies é opcional, pedida no clique e devolvida em seguida.
  - Evidência: a suíte da extensão, num Chrome de verdade com cookies de mentira, passou inteira (139 rodadas dos ataques e formulários, PDF e cópia de login); a cópia chega só ao bot e só do site pedido, e o valor não aparece no painel, no que vai ao modelo nem em arquivo do zylos fora da pasta do login. `a_extensao_so_entrega_a_copia_pedida_no_aplicativo` cobre as rotas.
  - Conserto junto (F87): "Dar acesso aos sites liberados" falhava sempre, porque o Chrome recusa a origem `*://`. A pergunta de permissão foi vista e aceita numa janela do Chromium no Linux.
  - Falta: uso real no Windows, no Edge e num site de verdade.
