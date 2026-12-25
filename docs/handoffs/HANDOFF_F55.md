# HANDOFF F55 — Google Workspace completo pelos servidores MCP oficiais do Google

> **Situação em 2026-12-25:** 6 itens no registro: 5 concluídos ✅, 1 com código pronto e sem prova em uso real 🟡.

**Plano:** [PLANO-100](../PLANO-100.md) · **Registro:** [TRACKRECORD](../TRACKRECORD.md)

## 1. Contexto Aprovado

A fase F55 foi aprovada pela pessoa dona do sistema em2026-12-11, com 6 itens. O objetivo é ligar os servidores MCP oficiais do Google Workspace ao zylos, que já tem cliente MCP com login OAuth, para ampliar o acesso atual, que só envia, lista e lê e-mail no Gmail e só lê a Agenda, e incluir Drive, Docs, Planilhas, Apresentações, Tarefas e Contatos.

A política aprovada é que enviar, apagar, compartilhar e mudar permissão sempre pedem aprovação no zylos, somando à confirmação do próprio Google, sem dispensar a aprovação do zylos. A parte da Meta (WhatsApp, Instagram, Facebook, Meta Ads) e o Telegram pessoal ficam para depois da F29 e não fazem parte desta fase.

## 2. Artefatos Gerados

| Item | O que ficou pronto | Onde (arquivos citados no registro) |
|---|---|---|
| 55.1 | Testar o login OAuth do zylos (`zylos-cli mcp login`) contra o Gmail MCP oficial e registrar o resultado | PR #270 |
| 55.2 | Presets de configuração em `mcp.toml` para Gmail, Agenda, Drive, Docs, Planilhas, Apresentações, Tarefas e Contatos, com escopos mínimos e efeito por ferramenta | PR #270 |
| 55.3 | Política de aprovação para enviar, apagar, compartilhar e mudar permissão | PR #270 |
| 55.4 | Decisão sobre o destino de `specs/gmail.yaml`, sem quebrar bots que já o usam | PR #270 |
| 55.5 | Guia em português simples para criar o projeto e o cliente OAuth no Google Cloud (modo pessoal) | PR #270 |
| 55.6 | Teste de aceite real no PC: ler um e-mail, criar um rascunho, ler e criar um evento, buscar um arquivo no Drive e ler uma planilha | PR #270 |

## 3. Blockers Conhecidos

55.6 está 🟡: o código está pronto, mas falta prova em uso real. O registro indica que a evidência é o log de 2026-12-14 do PR #270, e o aceite exige que os 5 passos passem com a conta da pessoa dona do sistema, com log anonimizado antes de entrar no repositório.

Os itens 55.1, 55.2, 55.3, 55.4 e 55.5 estão ✅, concluídos com prova no log de 2026-12-14 do PR #270.

## 4. Próximo Passo Esperado

1. Executar o teste de aceite real no PC da pessoa dona do sistema: ler um e-mail, criar um rascunho, ler e criar um evento, buscar um arquivo no Drive e ler uma planilha.

2. Anonimizar os dados do log antes de entrar no repositório.

3. Registrar o resultado do teste de aceite no registro da fase, confirmando se os 5 passos passaram.

## 5. Perguntas Abertas

Nenhuma no registro.
