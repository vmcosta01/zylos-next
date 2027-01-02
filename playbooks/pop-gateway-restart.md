# POP — Restart Seguro do Gateway (Procedimento Operacional Padrão)

**Versão:** 1.2
**Data:** 2026-12-15
**Playbook Relacionado:** `arquivo/operacao/playbooks/deploy-release.md`, `arquivo/operacao/playbooks/incident-response.md` (se existirem na sua instalação; confira em `playbooks/`)
**Runbook Relacionado:** `runbooks/zylos-gateway.md`
**Público:** A pessoa dona da instalação e o agente zylos que executa este procedimento
**Tempo Estimado:** 3-5 minutos

---

## 1. Objetivo

Parar e subir de novo o `zylos-gateway` desta máquina, de forma limpa, verificando a saúde antes e depois, sem perder dados dos bancos SQLite.

## 2. Pré-Condições
- [ ] O gateway roda nesta máquina, no endereço `127.0.0.1:3000` (padrão do zylos-next; sem servidor remoto).
- [ ] A CLI está instalada: `zylos-cli status` responde sem erro de "comando não encontrado".
- [ ] O serviço do zylos está instalado: `zylos-cli servico estado` mostra o estado atual (se não estiver instalado, instale com `zylos-cli servico instalar` antes de começar; este POP não cobre a instalação).
- [ ] Backup recente da pasta de dados, se você suspeita de problema nos bancos: `zylos-gateway dados backup` cria um `.zip` em `<pasta de dados>/backups/`.

**Regra:** se qualquer pré-condição não se cumpre, resolva-a antes de continuar. Nada aqui exige acesso remoto, equipe ou plantão: é uma instalação pessoal, de uma pessoa.

## 3. Procedimento
### Passo 1: Verificar o estado atual (1 minuto)
```bash
zylos-cli status
curl -s http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** o `status` responde sem erro de conexão; o `health` responde com o corpo de saúde do gateway (uma resposta curta de "ok/saudável").
**Se falhar:** se nem a porta responde, o gateway já está fora do ar — siga direto para o Passo 3.

### Passo 2: Parar o gateway de forma limpa (1 minuto)
```bashzylos-cli servico parar
zylos-cli servico estado
```
**Output esperado:** o `estado` mostra o serviço parado (ou o processo do gateway ausente).
**Se falhar:** o gateway também aceita encerramento limpo pela rota `POST /api/v1/sistema/encerrar` (é o mesmo caminho que o `zylos-daemon` usa para pedir encerramento limpo). Alternativa: feche o serviço pelo sistema operacional (Serviços do Windows).
**Atenção:** o `zylos-daemon` reinicia o gateway sozinho quando ele cai. Se o daemon estiver ativo, pare-o antes (ou use o `servico`, que cuida dos dois) para o gateway não subir no meio do procedimento.

### Passo 3: Subir o gateway de novo (1 minuto)
```bash
zylos-cli servico iniciar
zylos-cli servico estado
```
**Output esperado:** o `estado` mostra o serviço em execução e o processo `zylos-gateway` vivo.
**Se falhar:** rode `zylos-cli doutor` (diagnóstico local, não precisa do gateway) e vá para § Rollback se apontar banco ou executores com defeito.

### Passo 4: Validar a saúde depois do restart (1 minuto)
```bash
curl -s http://127.0.0.1:3000/api/v1/health
curl -s http://127.0.0.1:3000/health/detalhada
zylos-cli status
```
**Output esperado:** o `health` responde normalmente; a `health/detalhada` traz o estado por subsistema; o `status` da CLI confirma.
**Se falhar:** espere até 30 segundos (o gateway pode ainda estar subindo) e repita; se persistir, vá para § Rollback.

## 4. Validação Pós-Execução
- [ ] `GET /api/v1/health` responde com sucesso em até 30 segundos.
- [ ] `zylos-cli servico estado` mostra o serviço em execução.
- [ ] `zylos-cli doutor` não aponta banco com defeito (se apontar, rode `zylos-cli doutor --curar` com o zylos fechado).
- [ ] Uma execução de teste funciona de ponta a ponta: `zylos-cli perguntar assistente "Diga ok"` responde sem erro (subcomando de topo da CLI, sem ferramentas).
- [ ] As evidências continuam íntegras: `zylos-cli evidencias verificar` confere a cadeia nesta máquina sem apontar quebra.

## 5. Rollback

**Quando acionar:** o gateway não sobe, o `health` não volta em 30 segundos, ou o `doutor` aponta banco corrompido.

1. Pare de novo: `zylos-cli servico parar`.
2. Diagnóstico local, sem o gateway: `zylos-cli doutor`.
3. Se algum banco está com defeito, cure com o zylos fechado: `zylos-cli doutor --curar` (ele copia, refaz índices e guarda o original; os `-wal`/`-shm` órfãos vão para uma pasta `orfao-<data>`).
4. Se o problema continua e há backup recente, restaure com o gateway parado: `zylos-gateway dados restaurar <caminho-do-backup.zip>`. A pasta atual vai para `<pasta>.antes-<data>` antes da extração (é o caminho de volta).
5. Suba de novo: `zylos-cli servico iniciar` e refaça a § Validação Pós-Execução.
6. Registre o que aconteceu no livro de evidências do gateway (`zylos-cli evidencias listar --execucao <id>` ajuda a apontar a execução do procedimento) e, se o problema persistir, prepare um relatório com `zylos-cli problema` (mostra o texto pronto, sem enviar nada e sem dados pessoais).

**Validação pós-rollback:** mesmo checklist da § Validação Pós-Execução.

## 6. Quando NÃO Usar Este POP

- **Banco com defeito já confirmado** → pare e use diretamente `zylos-cli doutor --curar` e, se preciso, `zylos-gateway dados restaurar` (§ Rollback deste POP).
- **Atualização de versão do zylos-next** → siga o procedimento de atualização do próprio zylos (`ZYLOS_ATUALIZACAO_URL` e os fluxos de release); este POP não troca versão.
- **Falha de provedor ou de chave de IA** (o gateway está de pé, mas os bots falham) → verifique com `zylos-cli provedores` e `zylos-cli provedores descobrir`; restart não conserta chave.
- **Execução presa ou esperando aprovação** → cancele ou decida na execução com os subcomandos de topo da CLI: `zylos-cli cancel <id>` (cancela a execução) e `zylos-cli decidir <id>` com `--aprovar` ou recusa (`zylos-cli decidir --help` mostra as opções); não reinicie o gateway para "destravar" execução.
- **Configuração nova que não sobe** → valide a configuração pelo grupo `config` da CLI antes de qualquer restart: rode `zylos-cli config --help` para ver o subcomando exato de validação na sua versão (o código tem variantes `validar`/`validate`).

## 7. Referências

- Diagnóstico local: `zylos-cli doutor` (crates `zylos-cli`, `zylos-sandbox`, bancos do zylos).
- Backup e restauração: `zylos-gateway dados backup` e `zylos-gateway dados restaurar` (módulo `backup` de `apps/zylos-gateway`).
- Encerramento limpo: rota `POST /api/v1/sistema/encerrar`, usada pelo `zylos-daemon` (`apps/zylos-daemon`).
- Serviço do sistema: `zylos-cli servico instalar|iniciar|parar|estado|remover`.
- Livro de evidências: `zylos-cli evidencias` (crate `zylos-evidence-ledger`).

## Ver também

- [Playbook: Resposta a Incidente de Segurança — Zylos-Next](pb-incidente-seguranca.md)
- [POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)](pop-evidencias-verificacao-independente.md)
- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](pop-executor-wsl-preparar.md)
- [POP — Trocar o Modelo de Embeddings e Reindexar Coleções (Procedimento Operacional Padrão)](pop-memoria-trocar-modelo-reindexar.md)
- [POP — Integração Sentinel → Axiom (Ingestão de Métricas em Tempo Real)](pop-sentinel-axiom-integration.md)
- [POP — Recuperação de Página Deletada em Spaces (Procedimento Operacional Padrão)](pop-space-page-recovery.md)
- [RB-zylos-governanca-agente: Governança no Laço do Agente (F14)](../runbooks/rb-zylos-governanca-agente.md)
- [RB-zylos-memoria-semantica: Memória Semântica Local (F22)](../runbooks/rb-zylos-memoria-semantica.md)
- [Runbook: zylos-daemon — Supervisor do Gateway](../runbooks/zylos-daemon.md)
