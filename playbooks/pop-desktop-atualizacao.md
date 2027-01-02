# POP — Atualizar o App Desktop e Voltar à Versão Anterior (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Playbook Relacionado:** [`deploy-release.md`](../arquivo/operacao/playbooks/deploy-release.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-desktop-app.md`](../runbooks/rb-zylos-desktop-app.md)
**SOAR:** nenhum workflow automatiza este POP
**Plano/Status:** [PLANO-100 §F19](../docs/PLANO-100.md#f19-app-desktop-completo-15-a-20-dias) · [TRACKRECORD 19.E1, 19.E2, 19.F3](../docs/TRACKRECORD.md#f19--app-desktop-completo)
**Público:** Usuário do desktop (Windows / AppImage), Pleno de suporte
**Tempo Estimado:** 5–10 minutos (rollback manual: +10 minutos)

---

## 1. Objetivo

Instalar uma versão nova do Zylos desktop pelo atualizador assinado, conferir que bots e dados continuaram, e — se a versão nova não servir — voltar os bancos e a versão anterior.

## 2. Pré-Condições

- [ ] App instalado pelo instalador NSIS (Windows x64/arm64) ou AppImage (Linux). **No `.deb` o atualizador fica desligado** → atualizar pelo gerenciador de pacotes (fora deste POP)
- [ ] Nenhuma execução importante em andamento (o gateway embutido é parado antes da troca)
- [ ] Nenhuma aprovação pendente que você queira decidir antes (bandeja mostra "Aprovações pendentes (N)")
- [ ] Espaço em disco para uma cópia de `<dados>\data` (o app copia sozinho antes da primeira partida da versão nova)
- [ ] Anotar a versão atual: Preferências → Atualizações ("Versão instalada: ...")
- [ ] Opcional, mas recomendado: gerar um diagnóstico (Preferências → Ajuda → "Gerar diagnóstico") como registro do "antes"

**Regra:** se o release não tiver `latest.json` assinado (segredo `TAURI_SIGNING_PRIVATE_KEY` ainda não configurado — pendência do 19.E1), o app não encontra atualização; não tente instalar pacote sem assinatura por cima.

## 3. Procedimento

### Passo 1: Procurar a versão nova (1 min)
Preferências → Atualizações → escolher o canal ("estável" ou "beta") → **"Procurar agora"**.
**Output esperado:** "Baixando a versão X…" e depois "A versão X está pronta. Ela entra quando você fechar o Zylos, ou agora:", com as notas da versão. O app também procura sozinho 30 s depois de abrir e a cada 6 h.
**Se aparecer "Você está na versão mais nova.":** nada a fazer — encerrar o POP.
**Se aparecer "Atualização automática desligada: ...":** `.deb` ou versão de desenvolvimento — ver § 6.
**Se aparecer "The signature verification failed":** NÃO prosseguir; o pacote não foi assinado pela chave do app → escalar (release).

### Passo 2: Instalar (1–3 min)
Clicar **"Reiniciar agora"** (ou apenas fechar o app: a versão nova entra ao sair).
**Output esperado:** o app encerra o gateway embutido, o instalador roda em modo `passive` (Windows) ou o AppImage é trocado (Linux), e o app reabre.
**Se o app não reabrir em 2 minutos:** abrir "Zylos" pelo menu Iniciar / AppImage; se não abrir → § Rollback.

### Passo 3: Conferir a partida (1–2 min)
**Output esperado:** o cockpit abre (sem a tela de erro). Na primeira partida da versão nova o app criou `<dados>\backups\antes-de-<versão nova>-<unix>\` com a pasta `data\` e o arquivo `versao-do-gateway` (versão anterior).
**Se aparecer a tela de erro dizendo qual versão rodava antes:** a versão nova não subiu em 3 tentativas e o app **já restaurou** `data\` a partir da cópia → § Rollback, passo 3.

### Passo 4: Conferir dados (2 min)
- Preferências → Atualizações mostra "Versão instalada: <nova>" e "Você está na versão mais nova.".
- Os bots de antes aparecem no chat; uma pergunta simples responde.
- `<dados>\versao-do-gateway` contém a versão nova.
**Se faltar bot ou histórico:** § Rollback.

## 4. Validação Pós-Execução

- [ ] Versão nova mostrada em Preferências → Atualizações
- [ ] Bots, conversas e aprovações anteriores presentes
- [ ] Nenhum `zylos-gateway` sobrando da versão antiga (Gerenciador de Tarefas: um só)
- [ ] Logs do dia sem erro de migração: aba Logs → "Logs do app" (gateway)
- [ ] Pasta `backups\` com no máximo 3 cópias (o app apaga as mais velhas)

## 5. Rollback

**Gatilhos:** versão nova não abre; tela de erro de partida; dados faltando; comportamento quebrado que impede o uso.

1. **Sair do app por completo:** bandeja → Sair (ou `Ctrl+Q`). Confirmar que não há `zylos-desktop` nem `zylos-gateway` rodando.
2. **Preservar o estado atual:** renomear `<dados>\data` para `<dados>\data.manual-<AAAAMMDD>` (não apagar).
3. **Restaurar os bancos:** copiar `<dados>\backups\antes-de-<versão nova>-<unix>\data\` para `<dados>\data\`. (É o mesmo que o app faz sozinho após 3 partidas ruins — `backup_gateway::restaurar`.)
4. **Voltar o app:** instalar o instalador da versão anterior, baixado do release correspondente no GitHub (conferir o arquivo com o `SHA256SUMS.txt` do mesmo release). [VERIFICAR: se o instalador NSIS aceita instalar uma versão mais velha por cima sem desinstalar antes; se recusar, desinstalar **sem** marcar "apagar os dados do aplicativo" e instalar a anterior]
5. **Desligar a procura automática** até a correção sair: Preferências → Atualizações → desmarcar "Procurar versões novas sozinho (ao abrir e a cada 6 horas)" (grava `procurar_atualizacoes: false` em `desktop.json`), para o app não reinstalar a versão ruim.
6. **Validação pós-rollback:** app abre na versão anterior; bots e dados presentes; `versao-do-gateway` volta a ser a anterior depois da partida.
7. **Notificar:** registrar no TRACKRECORD (diário) a versão, o sintoma e o zip do diagnóstico.

## 6. Quando NÃO Usar Este POP

- Linux instalado pelo `.deb` → atualizar pelo gerenciador de pacotes
- Gerar e publicar um release (assinatura, `latest.json`, `canal-beta`) → `.github/workflows/release.yml` e [`runbooks/desktop-installer-build.md`](../runbooks/desktop-installer-build.md)
- Gateway rodando como serviço do sistema (F20, ainda não existe) → não coberto
- Backup/restauração dos bancos do gateway fora do desktop → [`pop-backup-restore.md`](./pop-backup-restore.md) (F18.4 ainda não entregue)
- Mudar a pasta de dados de lugar → Preferências → "Mover dados…" ([runbook §3.3](../runbooks/rb-zylos-desktop-app.md))

## Ver também


