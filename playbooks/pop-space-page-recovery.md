# POP — Recuperação de Página Deletada em Spaces (Procedimento Operacional Padrão)

**Versão:** 2.1
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-spaces-onboarding.md`](./pb-spaces-onboarding.md)
**Runbook Relacionado:** [`rb-zylos-spaces.md`](../arquivo/operacao/runbooks/rb-zylos-spaces.md)
**Público:** a dona do zylos (uma pessoa, sem precisar programar) e o próprio agente zylos executando o procedimento
**Tempo Estimado:** 10-25 minutos

## Objetivo

Este POP padroniza a recuperação de uma página (ou de um Space inteiro) apagada por engano do sistema de Spaces do zylos. A recuperação hoje só é possível restaurando um backup `.zip` da pasta de dados; não existe comando de recuperação de página individual no código.

## Componentes

- `apps/zylos-gateway/src/spaces_api.rs` — as rotas dos Spaces no gateway (`GET /api/v1/spaces`, `GET /api/v1/spaces/:id`, `PUT /api/v1/spaces/:id`).
- `apps/zylos-gateway/src/backup.rs` — o backup e a restauração da pasta de dados (`zylos-gateway dados backup` e `zylos-gateway dados restaurar`).
- Variável `ZYLOS_SPACES_DB` — o arquivo SQLite onde as páginas ficam guardadas.
- Variável `ZYLOS_DADOS` — a pasta de dados (o padrão é `~/.zylos`).
- `crates/zylos-documentos` — índice dos documentos do manifesto, citado aqui só como referência de documentação; a correção por documento pode ser registrada pela rota `POST /api/v1/manifesto/corrigir`.

## O que o código permite hoje

O banco dos Spaces (`ZYLOS_SPACES_DB`) é SQLite e não tem comando de desfazer no código: apagar uma página é apagar de verdade. Não existe rota para restaurar uma página sozinha, não existe exportação de páginas em JSON e não existe lixeira. O único caminho é restaurar um backup `.zip` criado pelo `zylos-gateway dados backup`. O backup é feito com `VACUUM INTO`, então é uma cópia consistente mesmo com o gateway rodando.

⚠️ A restauração substitui TODA a pasta de dados (todos os bancos, não só os Spaces). Tudo o que aconteceu depois do backup se perde. A pasta atual vai para `<pasta>.antes-<data>`, então dá para voltar.

## Pré-Condições

- [ ] O gateway está rodando e responde no `GET http://127.0.0.1:3000/api/v1/health` (esperado: `ok`).
- [ ] Existe pelo menos um backup em `~/.zylos/backups/` com o nome `zylos-<AAAAMMDD-HHMMSS>.zip` de uma data ANTES do apagamento. Se não houver, a página não pode ser recuperada — veja § Quando NÃO Usar Este POP.
- [ ] Você sabe a data aproximada em que a página foi apagada (para escolher o backup certo).
- [ ] Uma janela de alguns minutos em que você pode aceitar o gateway reiniciando (a restauração é feita com o gateway parado).
- [ ] Você guardou o arquivo `cofre.senha` fora do PC ou sabe a senha do cofre: o backup leva o `cofre.senha` junto, mas guarde o `.zip` como se guarda uma senha.

Se qualquer pré-condição não for atendida, NÃO iniciar. Sem backup anterior ao apagamento, não há recuperação possível no código de hoje.

## Procedimento

### Passo 1: Confirmar que a página sumiu (2 minutos)

```bash
curl -s http://127.0.0.1:3000/api/v1/spaces
```

**Output esperado:** a lista dos Spaces em JSON. Abra o Space onde a página estava e confirme que ela realmente não está lá. Confira também o nome exato do Space no retorno.

**Se falhar:** se o `curl` não responder, veja primeiro o [`pop-gateway-restart.md`](./pop-gateway-restart.md) para recolocar o gateway de pé.

### Passo 2: Listar os backups disponíveis (2 minutos)

```bash
dir "%USERPROFILE%\.zylos\backups\zylos-*.zip"
```

(Em Linux/macOS: `ls -la ~/.zylos/backups/`)

**Output esperado:** um ou mais arquivos `zylos-<AAAAMMDD-HHMMSS>.zip`. Escolha o mais recente cuja data/hora seja ANTES de a página ter sido apagada.

**Se falhar:** pasta vazia ou sem backup útil = não há recuperação. Vá para § Quando NÃO Usar Este POP e depois crie uma rotina de backup recorrente (veja § Validação Pós-Execução, item de prevenção).

### Passo 3: Conferir o manifesto do backup escolhido (1 minuto)

O `.zip` tem um `manifesto.json` com o formato, a versão do zylos, a data e o `user_version` de cada banco. Antes de restaurar, confira que a data do manifesto é anterior ao apagamento.

```bash
tar -tf "%USERPROFILE%\.zylos\backups\<arquivo>.zip" | findstr manifesto
```

**Output esperado:** o caminho `manifesto.json` aparece na listagem.

**Se falhar:** arquivo corrompido ou vazio → escolha outro backup mais antigo e repita.

Nota: a restauração recusa um backup de versão do zylos MAIS NOVA que a instalada (não aceita downgrade dos bancos). Se o gateway recusar por isso, use um backup da versão certa.

### Passo 4: Parar o gateway (2 minutos)

A restauração exige o gateway parado. Feche o processo do `zylos-gateway` (se o daemon `zylos-daemon` estiver cuidando dele, ele pode reiniciar sozinho — feche o daemon primeiro ou aguarde a janela em que ele não está rodando).

```bash
taskkill /IM zylos-gateway.exe /F
```

**Output esperado:** mensagem de sucesso do `taskkill` e o comando a seguir não responde:

```bash
curl -s http://127.0.0.1:3000/api/v1/health
```

**Se falhar:** se o daemon reiniciar o gateway, pare também o serviço do daemon antes de prosseguir.

### Passo 5: Restaurar o backup (5 minutos)

```bash
zylos-gateway dados restaurar "%USERPROFILE%\.zylos\backups\<arquivo>.zip"
```

**Output esperado:** o comando termina sem erro e informa que a pasta atual foi guardada como `~/.zylos.antes-<data>` (a pasta antiga fica ali, intacta, como forma de voltar atrás).

**Se falhar:** confira que o caminho do `.zip` está certo e que o gateway está parado. Em último caso, a pasta antiga está em `~/.zylos.antes-<data>` — renomeie de volta e registre o problema num documento de correção (rota `POST /api/v1/manifesto/corrigir`); não há suporte externo.

### Passo 6: Subir o gateway de novo (2 minutos)

```bash
zylos-gateway
```

**Output esperado:** o log de subida do gateway aparece e a porta 3000 responde.

**Se falhar:** confira que nenhuma outra instância ficou presa na porta 3000 e rode de novo.

### Passo 7: Conferir que a página voltou (3 minutos)

```bash
curl -s http://127.0.0.1:3000/api/v1/spaces
```

**Output esperado:** o Space aparece na lista. Abra o cockpit (a interface web servida pelo gateway na mesma origem, ou pelo app desktop) e navegue até a página recuperada: o conteúdo de antes do apagamento deve estar lá.

**Se falhar:** a página pode ser mais antiga que o backup disponível; repita com um backup anterior. Ou o apagamento aconteceu depois do último backup — aí não há mais o que fazer (documente e previna).

### Passo 8: Fazer um backup novo do estado restaurado (2 minutos)

```bash
zylos-gateway dados backup
```

**Output esperado:** um novo arquivo em `~/.zylos/backups/zylos-<AAAAMMDD-HHMMSS>.zip`. Ele preserva o estado recuperado, inclusive as mudanças feitas depois do apagamento (que a restauração desfez).

**Se falhar:** confira espaço em disco e permissão de escrita em `~/.zylos/backups/`.

## Validação Pós-Execução

- [ ] `GET http://127.0.0.1:3000/api/v1/health` responde `ok`.
- [ ] `GET /api/v1/spaces` lista o Space com a página recuperada.
- [ ] No cockpit, abrir a página mostra o conteúdo de antes do apagamento.
- [ ] Um backup novo (`zylos-gateway dados backup`) foi criado depois da recuperação.
- [ ] Registrado num documento próprio (rota `POST /api/v1/manifesto/corrigir`, ou a pasta de documentos do manifesto via `GET /api/v1/manifesto/documentos`): o que foi apagado, de que backup se restaurou e o que se perdeu no caminho. Não existe ainda uma entrada automática de incidente — registre à mão.
- [ ] Prevenção: configurar uma rotina para rodar `zylos-gateway dados backup` com frequência (não existe ainda um agendador embutido; o próprio agente zylos pode cuidar disso por fluxo do `zylos-fluxos` ou por um gatilho do gateway).

## Rollback

Acione o rollback se a restauração trouxe um estado pior do que o atual (por exemplo, outras coisas sumiram).

### Passo R1: Parar o gateway

```bash
taskkill /IM zylos-gateway.exe /F
```

**Output esperado:** gateway fora do ar (`/api/v1/health` não responde).

### Passo R2: Voltar a pasta anterior

A restauração guardou a pasta de antes em `~/.zylos.antes-<data>`. Renomeie:

```bash
ren "%USERPROFILE%\.zylos" ".zylos-ruim"
ren "%USERPROFILE%\.zylos.antes-<data>" ".zylos"
```

**Output esperado:** a pasta `~/.zylos` volta a ser o estado anterior à restauração.

### Passo R3: Subir o gateway e conferir

```bash
zylos-gateway
curl -s http://127.0.0.1:3000/api/v1/health
```

**Output esperado:** `ok`. Confira no cockpit que o estado voltou ao de antes do POP.

### Passo R4: Registrar

Anote o que deu errado (rota `POST /api/v1/manifesto/corrigir`) e revise este POP (revisão obrigatória após toda execução que resultar em rollback).

## Quando NÃO Usar Este POP

- Não existe backup anterior ao apagamento → a página não pode ser recuperada; recrie o conteúdo e instale um backup recorrente. Este POP não resolve isso.
- O problema é o gateway fora do ar ou lento → não é caso de Spaces; use [`pop-gateway-restart.md`](./pop-gateway-restart.md).
- O problema é uma página com conteúdo errado ou um Space renomeado → corrija direto pelo cockpit ou pelo `PUT /api/v1/spaces/:id`; não restaurar banco.
- A perda é de outro componente (memórias de bot, fluxos, cofre) → este POP é só de Spaces; a restauração de backup geral cobre, mas siga o runbook do componente correspondente (por exemplo [`rb-zylos-channels.md`](../runbooks/rb-zylos-channels.md) para canais) ou o [`pop-backup-restore.md`](./pop-backup-restore.md) genérico.
- É preciso apagar ou mover páginas de forma controlada → não existe rota de exclusão de página no código; use o cockpit e confira antes.

## Ver também


