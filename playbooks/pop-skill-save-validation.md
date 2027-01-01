# POP — Salvar e Validar Skill no Editor de Skills do Cockpit (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-15
**Playbook Relacionado:** não existe ainda um playbook pai para skills; use [`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`](../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) como referência de documento
**Runbook Relacionado:** `runbooks/` — não existe ainda um runbook do cockpit; este POP é o documento de referência até um ser criado
**Público:** a dona do sistema (uma pessoa, sem precisar programar) e o próprio agente zylos que executa o procedimento
**Tempo Estimado:** 10-15 minutos

## Objetivo
Padronizar como salvar uma skill pelo painel de edição de skills do cockpit (`skill_editor_panel`), com validação local do YAML antes de enviar ao gateway, e o que fazer se o salvamento falhar.

## Pré-Condições
Marque cada item antes de começar. Se qualquer um falhar, não inicie: resolva primeiro.

- [ ] O gateway está de pé e responde na porta local. Teste com:
  ```bash
  curl http://127.0.0.1:3000/api/v1/health
  ```
  Esperado: resposta `200` com `ok`. Se não responder, o gateway está desligado; ligue-o antes (o daemon `zylos-daemon` mantém o gateway vivo).
- [ ] O cockpit está aberto (no navegador ou no app desktop) e o painel de skills carregou sem mensagem de erro.
- [ ] Você sabe qual skill vai editar (o nome dela aparece na lista lateral do painel).
- [ ] Antes de editar, copie o texto atual da skill para um arquivo seu (bloco de notas salvo em `%USERPROFILE%`). Não existe ainda backup automático da edição no cockpit; a cópia manual é o rollback.
- [ ] Se o gateway pedir login (`ZYLOS_AUTH_SECRET` configurado), faça login no cockpit antes de salvar.

## Procedimento

### Passo 1: Abrir a skill e editar (2 minutos)
Abra o painel de skills no cockpit, selecione a skill na lista lateral e faça as mudanças nos passos (steps).

```text
(ação na interface: selecionar skill → editar steps)
```
**Output esperado:** o texto da skill aparece à direita e muda conforme você edita.
**Se falhar:** se a lista de skills vier vazia ou com erro, recarregue a página do cockpit; se persistir, volte ao Passo 0 (pré-condição do health) e vá para § Rollback.

### Passo 2: Conferir a validação local do YAML (1 minuto)
A validação roda automaticamente a cada mudança. Erros aparecem abaixo da área de edição. Corrija todos antes de salvar.

```text
(leitura da área de validação — nada para digitar)
```
**Output esperado:** nenhuma mensagem de erro de validação visível.
**Se falhar:** mensagens típicas e o que significam:
- `YAML vazio` — o texto está em branco; escreva o conteúdo.
- `Campo 'name' obrigatório` — falta a chave `name` no YAML.
- `tabulação não permitida` — troque tabulações por espaços.
- `Chave duplicada no nível raiz` — há uma chave repetida; apague a repetida.
**Não salve com erros de validação abertos.**

### Passo 3: Salvar no gateway (2 minutos)
Clique no botão de salvar do painel. O cockpit valida localmente e depois envia ao gateway.

```text
(ação na interface: clicar em salvar)
```
**Output esperado:** uma mensagem de confirmação por alguns segundos:
- `Salvo com sucesso` — salvou (resposta HTTP de sucesso).
- `Erro HTTP {code}` — o gateway recusou; leia o código e veja § Rollback.
- `Falha de conexão` — o gateway está desligado ou inalcançável; refaça a pré-condição do health.
- `Validação falhou: {erro}` — volte ao Passo 2.
**Se falhar:** vá para § Rollback.

### Passo 4: Conferir que a skill foi salva (2 minutos)
Recarregue a lista de skills no cockpit (ou recarregue a página) e confira que o texto mostrado é o que você escreveu.

```bash
curl http://127.0.0.1:3000/api/v1/health
```
**Output esperado:** a skill na lista com o conteúdo novo e o health respondendo `ok`.
**Se falhar:** o conteúdo não bateu? Volte para a cópia do Passo 3 (pré-condições) e refaça a edição; se o gateway caiu no meio, vá para § Rollback.

## Validação Pós-Execução

- [ ] `GET /api/v1/health` responde `ok`.
- [ ] A skill aparece na lista do painel com o conteúdo novo.
- [ ] Nenhuma mensagem de erro de validação está visível.
- [ ] Nenhum erro no console do navegador (F12 → Console) durante o salvamento.
- [ ] A cópia manual feita nas pré-condições pode ser descartada (ou guardada como histórico).

## Rollback

**Quando acionar:** a mensagem foi `Erro HTTP {code}` ou `Falha de conexão`, ou o conteúdo mostrado depois de salvar não é o que você escreveu.

1. Copie de volta o texto original salvo nas pré-condições para a área de edição do painel.
2. Confira que a validação local não mostra erro (Passo 2).
3. Salve de novo (Passo 3) e confira (Passo 4).
4. Se o salvamento continuar falhando com `Falha de conexão`, o gateway caiu: deixe o `zylos-daemon` reiniciá-lo ou rode o gateway de novo, e depois repita o procedimento inteiro.

**Validação pós-rollback:** a skill mostra o conteúdo original na lista e o health responde `ok`.
**Aviso:** não existe ainda no código um comando de restauração automática da versão anterior de uma skill editada; o rollback é a cópia manual feita antes de editar.

## Quando NÃO Usar Este POP

- Criar ou apagar skills inteiras pela pasta de skills no disco (`ZYLOS_SKILLS_DIR`) → não use este POP; o painel edita o que já existe e não existe ainda um POP para gestão da pasta.
- Instalar skills de fora (assimilador, porte de plugin) → veja o painel do assimilador no cockpit e `POST /api/v1/skills/:nome/assimilate`; é outro procedimento.
- Gerar skill a partir do `--help` de uma CLI → `POST /api/v1/skills/from-cli` (assistente "Importar CLI" no cockpit), não este POP.
- Problemas do gateway como um todo (não só salvamento de skill) → trate como incidente do gateway, não como operação de skill.

## Referências

- Componente: `apps/zylos-cockpit/src/components/skill_editor_panel.rs`
- Configuração do build do cockpit: `apps/zylos-cockpit/Trunk.toml`
- Contrato cockpit ↔ gateway: `crates/zylos-contrato` (rota `GET /api/v1/contrato`)
- Documento de conceitos: [`docs/CONCEITOS-DESENVOLVIMENTO-IA.md`](../docs/CONCEITOS-DESENVOLVIMENTO-IA.md)

**Nota sobre o salvamento no backend:** o documento antigo citava um endpoint de salvamento de contratos de skill evolution que não existe nas rotas do gateway hoje. Se o painel oferecer salvar e o gateway recusar com `Erro HTTP`, é porque o endpoint de destino não existe ainda no código; registre o fato e não tente outro caminho inventado.

## Ver também

- [Runbook: skills: criar, instalar, quarentena, assinatura, varredura (zylos)](../runbooks/rb-zylos-skills.md)
