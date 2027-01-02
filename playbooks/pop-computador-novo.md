# POP: trazer o zylos para um computador novo

**Versão:** 1.0 · **Data:** 2027-01-01 · **Tempo:** cerca de 30 minutos, mais os downloads · **Público:** quem perdeu, trocou ou formatou o computador

## Objetivo

Ter no computador novo os mesmos bots, conversas, páginas e cofre, com as chaves e o celular ligados de novo.

## Antes de começar

- [ ] A cópia de segurança mais nova (`zylos-AAAAMMDD-HHMMSS.zip` ou `.zylos`), tirada do computador antigo, do disco externo
      ou da pasta de `ZYLOS_COPIA_SEGURA_DESTINO`. Se o antigo ainda liga, tire uma na hora:
      `zylos-gateway dados backup zylos-mudanca.zip` (quem usa o app roda antes as duas linhas do passo 3).
- [ ] **Quem usa o app e só tem uma cópia de antes de janeiro de 2027:** também a pasta `%USERPROFILE%\.zylos\bots` do antigo, copiada na mão. Aquelas cópias não levavam os bots.
- [ ] **Se a cópia termina em `.zylos`, o código de recuperação** que você anotou ao trancar as cópias. Sem ele, ela não abre em outro computador.
- [ ] As chaves dos serviços de IA. Elas ficam no cofre do Windows e **não** vão na cópia; se perdeu, crie outras no site de cada serviço.
- [ ] Se você definiu `ZYLOS_COFRE_SENHA`, essa senha. Sem ela o cofre não abre. Quem nunca definiu não precisa: a senha vai dentro da cópia.

O `.zip` abre o seu cofre: leve-o num disco que só você usa, não por e-mail nem pasta compartilhada.

## Procedimento

1. **Instale o zylos** com o instalador da mesma versão do antigo, ou de uma mais nova. Cópia de versão mais nova que o programa é recusada.
2. **Abra uma vez e feche** pela bandeja. Com o zylos aberto a volta não roda.
3. **Abra o PowerShell.** Quem usa o app roda estas duas linhas, que apontam para os dados dele; não feche a janela até o passo 4:

   ```powershell
   $env:ZYLOS_DADOS = "$env:APPDATA\Zylos"
   Set-Alias zylos-gateway "$env:LOCALAPPDATA\Zylos\zylos-gateway.exe"
   ```

   Depois veja o que a cópia traz: `zylos-gateway dados restaurar <arquivo.zip>`. Aparecem as pastas que serão trocadas, a data e a versão da cópia, e `nada foi mudado`. Cópia trancada pede o código de recuperação aqui e no passo 4.
4. **Traga os dados:** `zylos-gateway dados restaurar <arquivo.zip> --sim`. Aparece `restaurado do backup da versão ...` e a lista das pastas; no app, a dos bots está nela. Se aparecer `este backup não traz os bots`, copie a pasta `bots` guardada para `%USERPROFILE%\.zylos\bots`.
5. **Abra o zylos** e ponha as chaves em Preferências, **Provedores e chaves**. Faça uma pergunta a um bot: a resposta prova que a chave vale.
6. **Entre de novo nos sites dos bots** em Preferências, **Logins dos bots**. Os logins não vão na cópia, de propósito.
7. **Pareie o celular de novo** em Preferências, **Celular**, lendo o QR code ([runbook do celular](../runbooks/rb-zylos-celular.md)).
8. **Tire do antigo o que ele ainda pode fazer**, se foi perdido ou roubado: troque as chaves dos serviços de IA, a do GitHub e a do Telegram, e siga o
   [playbook de incidente de segurança](pb-incidente-seguranca.md).
9. **Ligue a cópia de segurança** em Preferências, **Cópia de segurança e resumo da manhã**, e refaça o espelho em outro disco, se usava.

Os modelos que rodam no próprio computador são baixados de novo no primeiro uso.

## Como saber que terminou

- [ ] `zylos-cli doutor` não aponta erro.
- [ ] As conversas antigas abrem e um bot responde.
- [ ] Os seus bots aparecem na lista, e o caderno mostra as suas páginas.
- [ ] Uma cópia nova aparece em `<dados>/backups/`.

## Se der errado

| O que aparece | O que fazer |
|---|---|
| `o gateway está no ar` | Feche o app na bandeja e rode `zylos-daemon parar` |
| `o código de recuperação não abre esta cópia` | Confira cada letra. Se você trocou o código depois desta cópia, use o antigo |
| A cópia é de versão mais nova | Instale a versão mais nova e repita o passo 4 |
| O cofre não abre | A senha veio de `ZYLOS_COFRE_SENHA` no antigo: defina a mesma no novo |
| Quero desfazer | Feche o zylos e devolva a cada pasta terminada em `.antes-<data>` o nome que ela tinha |

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](pb-incidente-seguranca.md)
- [Runbook: cópia de segurança e volta dos dados do zylos](../runbooks/backup-restore.md)
- [Runbook: Celular Android pareado com o zylos](../runbooks/rb-zylos-celular.md)
