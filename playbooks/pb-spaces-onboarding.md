# PB-SPACES-ONBOARDING: Onboarding de Spaces (documentação no cockpit)

**Versão:** 2.0.0
**Data:** 2026-12-15
**Próxima revisão:** 2027-03-15 (ou após qualquer mudança em `spaces_api.rs`)
**Assunto:** começar a usar os Spaces do zylos: ver o que existe, dar título a um space e guardar documentação ali.

> Nota de honestidade: este playbook descreve só o que o código faz hoje (master 19a9915a). O que não existe no código está marcado como "não existe ainda".

## 1. Visão Geral

**Cenário coberto:** a pessoa que usa o zylos sozinha quer começar a guardar documentos (notas, instruções, textos) nos Spaces do gateway, vendo-os pelo cockpit.

**Gatilho de ativação:** a própria pessoa decide organizar documentação; ou o agente zylos recebe a instrução "organizar meus documentos nos Spaces". Não há alerta automático nem cron para este cenário.

**SLA/RTO/RPO:** não se aplicam de forma formal — é um sistema pessoal em um PC Windows. O que vale: os Spaces ficam no banco SQLite da pasta de dados (`ZYLOS_SPACES_DB` não aparece nos fatos; o banco segue o padrão da pasta de dados, com backup pelo `zylos-gateway dados backup`, que copia cada `*.db` com `VACUUM INTO`). Se algo quebrar, restaurar pelo mesmo comando de backup é o retorno.

**Runbooks referenciados:** ainda não existe um runbook dedicado a Spaces (`arquivo/operacao/runbooks/rb-zylos-spaces.md` não existe ainda). O procedimento tático está neste próprio documento, na seção do nível júnior, e usa só rotas e comandos que existem no gateway.

## 2. Nível Senior (o próprio agente zylos planejando)

**RACI** (papéis desta instalação de uma pessoa só):

| Papel | Responsabilidade |
|---|---|
| Responsável (R) | o agente zylos — executa as rotas do gateway |
| Aprovador (A) | a pessoa dona do PC — decide se vale guardar e o que |
| Consultado (C) | ninguém (instalação de uma pessoa) |
| Informado (I) | o cockpit, que mostra o resultado na tela |

**Severidade:** aqui não existe SEV de plantão. Use três níveis simples: (1) rota responde normal — siga; (2) rota devolve erro 500 — veja se o gateway subiu inteiro (`GET /api/v1/health` deve responder `ok`); (3) dado sumido — restaurar do backup mais recente de `~/.zylos/` (ou `%USERPROFILE%\.zylos\`).

**Gates de decisão (objetivos):**
- Gate 1: `GET /api/v1/spaces` responde 200? Se não, NÃO prosseguir; diagnosticar o gateway primeiro.
- Gate 2: o conteúdo que vai entrar no space contém segredo ou chave? Se sim, NÃO guardar em Space (Spaces não criptografa o conteúdo; segredo vai para o cofre `zylos-vault`).

**Trade-offs:** os Spaces hoje servem para organizar documentos de trabalho; a documentação de projeto que já tem lugar próprio (`docs/`, skills em `ZYLOS_SKILLS_DIR`, memórias dos bots) não deve ser duplicada aqui. Um Space é para texto da pessoa, não para substituir o `docs/INDICE.md`.

## 3. Nível Pleno (fluxo de decisão)

```text
SE GET /api/v1/health não responder "ok"
ENTÃO resolver o gateway primeiro (daemon reinicia sozinho; ver daemon e zylos-start.sh)
SENÃO continuar

SE GET /api/v1/spaces responder 200 com lista
ENTÃO usar um space existente ou atualizar um com PUT /api/v1/spaces/:id
SENÃO parar e reportar o erro à pessoa

SE o texto contiver senha, chave ou dado pessoal de fora
ENTÃO não colocar no Space; usar o cofre (rotas /cofre)
SENÃO guardar normalmente
```

**Escalação:** não há quem escalar — é uma pessoa só. A "escalação" é: o agente para e explica à pessoa o que viu na resposta da rota.

**Métrica de sucesso:** `GET /api/v1/spaces` lista o space com o título pedido, e o conteúdo aparece no cockpit sem erro.

## 4. Nível Júnior (passo a passo para a pessoa e para o agente)

**O que existe hoje no código** (rotas do gateway, confirmadas nos fatos):
- `GET /spaces` — lista os spaces existentes.
- `PUT /spaces/:id` — atualiza um space existente.

**O que não existe ainda:** rota para criar space (`POST /spaces`), rotas de páginas (`POST /spaces/:id/pages`, `GET /pages/:id/outline`) e exclusão de space ou página. Se você precisa criar, ainda não existe comando para isso — não invente.

**Passo 1 — conferir que o gateway está de pé**
Faça: abrir `http://127.0.0.1:3000/api/v1/health` no navegador (ou pedir ao agente zylos).
Espere ver: o texto `ok`.

**Passo 2 — ver os spaces que já existem**
Faça: `GET http://127.0.0.1:3000/api/v1/spaces`.
Espere ver: uma lista (pode vir vazia na primeira vez) em vez de erro.

**Passo 3 — ajustar o título/descrição de um space**
Faça: `PUT http://127.0.0.1:3000/api/v1/spaces/<id>` com o corpo em JSON com os campos que o space aceita.
Espere ver: resposta 200 com o space atualizado.

**Passo 4 — conferir no cockpit**
Faça: abrir o cockpit no navegador e olhar a área de spaces.
Espere ver: o space com o novo título.

**Regras de quando NÃO agir:**
- Se `GET /api/v1/health` não responde, não fique tentando rotas de spaces: o gateway não está de pé.
- Se a resposta de `PUT` vier com erro, não repita o mesmo pedido várias vezes: leia a mensagem de erro e mostre à pessoa.

**Glossário:**
- **Space:** um contêiner de documentação dentro do gateway (crate `zylos-spaces`, rotas montadas em `apps/zylos-gateway/src/spaces_api.rs`).
- **Gateway:** o serviço local do zylos em `127.0.0.1:3000`.
- **Cofre:** onde segredos ficam guardados (`crates/zylos-vault`, rotas `/cofre`).

## 5. Referências Cruzadas

- Código: `apps/zylos-gateway/src/spaces_api.rs` (rotas de spaces); `crates/zylos-documentos` (índice dos documentos do projeto — outro sistema, não confundir com Spaces).
- Runbook: não existe runbook de Spaces ainda (a criar quando o fluxo de criação existir).
- SOAR: `soar_api.rs` existe no gateway (`/soar/playbooks` lista o que há); nenhum fluxo SOAR de onboarding de Spaces existe ainda.
- Backup e retorno: comando `zylos-gateway dados backup [saida.zip]` e `zylos-gateway dados restaurar <arquivo.zip>` (em `apps/zylos-gateway/src/backup.rs`).
- Índice do projeto: `docs/INDICE.md` (atualizado por `cargo xtask indice`; verificação de links por `cargo xtask links`).

**Última revisão:** 2026-12-15. **Próxima revisão obrigatória:** 2027-03-15 ou imediatamente após qualquer incidente grave de perda de dados nos Spaces.

## Ver também

- [POP — Recuperação de Página Deletada em Spaces (Procedimento Operacional Padrão)](pop-space-page-recovery.md)
