### 2026-12-28 — F32.14: logins dos bots numa janela própria do Chrome

- 🟡 **32.14, primeira parte:** a pessoa escolhe o bot e o site em Preferências, entra numa janela do Chrome só daquele login, e só aquele bot, só naquele site, navega com ele. O Chrome atual cifra os logins do perfil da pessoa para outro programa não os ler; a proteção não é contornada.
  - Evidência: `bot_usa_o_login_da_janela_so_no_site_dele` percorre o caminho num Chrome de verdade no Linux, com site e cookies de mentira: entrar, outro bot sem o login, fechar e voltar, não sair do site, aprovação de botão e Enter, a pessoa retomar o login e apagar. `so_o_administrador_ve_cria_e_apaga` cobre as rotas.
  - Logins fora da cópia de segurança (`navegador-bots/`): o `.zip` levaria sessões abertas.
  - Revisado pelo `claude-gpt-6.3-astra` e auditado pelo `claude-fable-5.2`; escrito pelo `claude-opus-5-6`.
  - Falta: uso real no Windows e no Edge.
- ⬜ **32.14, segunda parte:** copiar pela extensão do zylos o login de um site escolhido. Espera a etapa 2 da extensão (F87) entrar.
