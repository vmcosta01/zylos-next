# Runbook — zylos-gateway

**Versão:** 2.2 · **Data:** 15 de dezembro de 2026 · **Código:** `apps/zylos-gateway`

## 1. Visão Geral

O `zylos-gateway` é o servidor único do zylos-next: um binário Rust (Axum) que reúne
TODAS as rotas HTTP do sistema numa porta só, por padrão `127.0.0.1:3000` (configurável
por `ZYLOS_LISTEN`). Ele é o processo que o `apps/zylos-daemon` mantém vivo, que o
cockpit web (`apps/zylos-cockpit`) consulta, que a CLI (`apps/zylos-cli`) chama e que
os apps de celular e desktop usam.

O que ele concentra, por trás das rotas:

- Execuções duráveis dos bots (`zylos-agente`, `zylos-pensar`), com SSE ao vivo
(`zylos-live-comm`, protocolo AG-UI).
- Caixa única de aprovações humanas (`zylos-approval`) e regras automáticas.
- Skills (`zylos-skills`), ferramentas (`zylos-ferramentas`), fluxos visuais
(`zylos-fluxos`), grafo de estado (`zylos-grafo`), empresas (`zylos-empresa`),
evolução (`zylos-evolucao`), analytics (`zylos-analytics`), evidence ledger,
cofre (`zylos-vault`), mods, sentinela (`zylos-sentinel`), A2A, MCP, canais.

Este runbook é para UMA pessoa que não programa e para o próprio agente zylos, que
executa os passos na máquina dela (PC Windows, gateway local). Não existe equipe,
plantão, Kubernetes, staging em nuvem nem monitoração externa — tudo roda no PC.

## 2. Nível Senior — Decisões e modelo de segurança

**Um processo, uma porta.** Toda funcionalidade entra por rotas montadas no roteador
do gateway. Não há serviços irmãos para o usuário cuidar; só o daemon cuida da vida
do gateway.

**Autenticação tem dois modos** (`apps/zylos-gateway/src/api_auth.rs`):

| Modo | Quando | O que vale |
|---|---|---|
| Local (padrão) | `ZYLOS_AUTH_SECRET` não configurada | Rotas comuns abertas; rotas de decisão humana só aceitam quem conecta pelo loopback (127.0.0.1). Fora do PC: 503. |
| Login | `ZYLOS_AUTH_SECRET` com ≥ 32 bytes | Toda rota `/api/v1` exige `Authorization: Bearer <jwt>`; exceções só health e `/auth/login|refresh`. WebSocket/SSE aceitam `?access_token=`. |

**Efeito prático:** com o gateway só ouvindo em 127.0.0.1, o modo local é seguro —
é a pessoa sentada no PC decidindo pelo cockpit ou pela CLI. Para expor na rede é
preciso configurar `ZYLOS_AUTH_SECRET` (e `ZYLOS_SEM_LOGIN_NA_REDE=1` só se souber o
que faz: quem alcançar a porta vira dono da instalação).

**Decisões têm autoria forçada.** Numa rota de decisão (aprovar/negar), o campo de
autoria do corpo (`resolved_by` / `approver`) é sempre sobrescrito com a identidade
do token; ninguém registra aprovação em nome de outra pessoa. Streams SSE reavaliam
o token de tempos em tempos e terminam quando ele deixa de valer.

**Dados.** Cada área tem o seu banco SQLite com migrações versionadas
(`crates/zylos-migracoes`, `PRAGMA user_version`), na pasta de dados (`ZYLOS_DADOS`
ou `~/.zylos`): `ZYLOS_EXECUCOES_DB`, `ZYLOS_APPROVALS_DB`, `ZYLOS_ANALYTICS_DB`,
`ZYLOS_EVIDENCIAS_DB`, entre outras.

| Trade-off | Escolha | Alternativa descartada |
|---|---|---|
| Simplicidade de operação | Um binário com todas as rotas | Microsserviços separados |
| Privacidade | Tudo no PC, sem nuvem | Dashboard remoto |
| Rastreabilidade | Evidence ledger + auditoria local | Nenhuma trilha |

## 3. Nível Pleno — Operação

### 3.1 Variáveis de ambiente principais

| Variável | Padrão | Uso |
|---|---|---|
| `ZYLOS_LISTEN` | `127.0.0.1:3000` | Endereço de escuta |
| `ZYLOS_DADOS` | `~/.zylos` | Pasta de dados |
| `ZYLOS_AUTH_SECRET` | ausente | Com ≥ 32 bytes, liga login em `/api/v1` |
| `ZYLOS_BOTS_DIR` | `<dados>/bots` | Onde ficam `bot.toml` + `ALMA.md` |
| `ZYLOS_SKILLS_DIR` | `<dados>/skills` | Skills instaladas |
| `ZYLOS_A2A_BOTS` | ausente | Bots expostos via A2A (vírgulas); sem ela, nada de A2A |
| `ZYLOS_GATEWAY_URL` | — | URL usada por quem fala com o gateway |
| `ZYLOS_SHUTDOWN_TIMEOUT_SECS` | — | Tempo de encerramento limpo |

### 3.2 Build, teste e execução

```
cargo build -p zylos-gateway
cargo test -p zylos-gateway
cargo run -p zylos-gateway
```

As rotas são o contrato do gateway com o cockpit e a CLI; a biblioteca expõe
`AppState` e `build_router` para os testes de integração.

### 3.3 Rotas de operação mais usadas

| Rota | Para quê |
|---|---|
| `GET /api/v1/health` | Saber se o gateway está de pé (também é o que o daemon vigia) |
| `GET /health/detalhada` | Detalhe da saúde |
| `GET /api/v1/contrato` | Listas que o cockpit lê (modos, níveis, limites) |
| `GET /api/v1/aprovacoes` · `POST /api/v1/aprovacoes/:id/decidir` | Caixa de aprovações HITL |
| `GET /api/v1/execucoes` · `GET /api/v1/execucoes/:id/eventos` | Execuções e eventos SSE |
| `GET /api/v1/evidence/stats` · `GET /api/v1/evidence/verificar` | Conferir o livro de evidências |
| `GET /api/v1/sentinel/stats` | Saúde da sentinela |

Nota: **não existe ainda** uma rota HTTP de encerramento limpo no gateway. O texto
do daemon menciona `POST /api/v1/sistema/encerrar`, mas a rota não está registrada
no roteador (só existem `GET /sistema/busca` e `GET /sistema/executores`). Para
parar o gateway, encerre o processo ou o serviço do daemon (seção 4, Passo 6).

### 3.4 Checklist de operação diária

- [ ] `GET /api/v1/health` responde 200.
- [ ] Cockpit abre e o chat responde.
- [ ] Sem aprovações pendentes esquecidas (`GET /api/v1/aprovacoes`).
- [ ] Bancos na pasta de dados presentes (sem renomear/mover arquivos com o gateway ligado).
- [ ] Se exposto na rede: `ZYLOS_AUTH_SECRET` configurada e token em uso.

### 3.5 Problemas comuns

| Sintoma | Provável causa | O que fazer |
|---|---|---|
| Porta 3000 ocupada | Outra cópia rodando | Encerrar a antiga ou mudar `ZYLOS_LISTEN` |
| 503 ao acessar de fora | Modo local (correto) | Configurar `ZYLOS_AUTH_SECRET` se de fato quiser rede |
| 401 no cockpit | Token vencido/revogado | Entrar de novo (`POST /auth/login`) |
| SSE não abre | Falta de `?access_token=` em EventSource | O cockpit já faz; conferir token |
| Bot não responde | Provedor/modelo sem chave | Ver `POST /api/v1/bots/:nome/perguntar` e a pasta de bots |

## 4. Nível Júnior — Passo a passo (pessoa ou agente zylos)

### Passo 1 — Verificar se o gateway está de pé
- Entrada: gateway instalado e (idealmente) rodando.
- Comando:
```
curl http://127.0.0.1:3000/api/v1/health
```
- Saída esperada: resposta 200 com status saudável. Erro de conexão = gateway não está rodando.

### Passo 2 — Subir o gateway
- Entrada: passo 1 falhou.
- Comando: rodar `cargo run -p zylos-gateway` (ou o binário `zylos-gateway`).
- Saída esperada: o processo fica de pé e o passo 1 passa a responder 200. Não
feche a janela: quem mantém o gateway vivo no dia a dia é o daemon
(`apps/zylos-daemon`), que sobe o binário, vigia `GET /api/v1/health`, reinicia
com limite e encerra limpo.

### Passo 3 — Conferir a saúde pela CLI
- Entrada: gateway rodando.
- Comando:
```
zylos diagnostico
```
- Saída esperada: relatório do estado do sistema (sem erro de conexão).

### Passo 4 — Resolver aprovações pendentes
- Entrada: `GET /api/v1/aprovacoes` mostra pedidos esperando uma pessoa.
- Comando (pelo cockpit, ou pela CLI):
```
zylos aprovacoes
zylos aprovar --id <id>
```
- Saída esperada: o pedido sai da caixa e a execução que esperava continua.
Nunca aprovar algo que não se entende.

### Passo 5 — Acompanhar uma execução ao vivo
- Entrada: um `id` de execução (de `GET /api/v1/execucoes`).
- Comando:
```
curl -N http://127.0.0.1:3000/api/v1/execucoes/<id>/eventos
```
- Saída esperada: stream SSE com os eventos; reconexão com `Last-Event-ID` continua sem repetir.

### Passo 6 — Parar o gateway
- Entrada: precisa parar o gateway (fechamento do PC ou manutenção).
- Comando: não existe ainda rota de encerramento via HTTP. Feche o processo do
gateway (Ctrl+C na janela onde roda `cargo run -p zylos-gateway`) ou encerre o
serviço do daemon, que é quem normalmente o mantém de pé. Ao parar, o gateway
encerra limpo dentro de `ZYLOS_SHUTDOWN_TIMEOUT_SECS`; com o daemon ativo, ele
pode subir de novo — encerre o daemon primeiro.
- Saída esperada: `GET /api/v1/health` para de responder; nenhuma execução fica
presa como rodando.

### Portões de decisão (gates)
- Entre "subir" e "usar": saúde OK (passo 1).
- Entre "aprovar" e "a execução continuar": só a própria pessoa decide; ferramenta
de categoria que exige humano nunca é aprovada por regra automática.

### Quando pedir ajuda ao próprio zylos
- Erro repetido de execução: usar `zylos doutor` e, se aplicável, registrar o caso
como regressão (ideia do `crates/zylos-regressao`).
- Incidente de documento: `GET /manifesto/deriva` mostra a deriva dos documentos e
`POST /manifesto/corrigir` registra a correção (rotas sem o prefixo `/api/v1`).

## 5. Runbook executável (.runbook.yaml)

Um runbook executável deste componente existe em
`runbooks/zylos-gateway.md` (formato validado pelo parser de
`crates/zylos-documentos/src/runbook.rs`; o schema de referência é
`docs/soar/runbook-schema.yaml`). Não existe ainda um arquivo irmão
`runbooks/zylos-gateway.runbook.yaml` nesta pasta. Antes de editar ou criar um
`.runbook.yaml`, conferir campo a campo (por exemplo, se `versao` é aceito) contra
`crates/zylos-documentos/src/runbook.rs` — não copie campos de memória.

## 6. Referências Cruzadas

- Código: `apps/zylos-gateway/src/` (roteador em `lib.rs`, auth em `api_auth.rs`, daemon em `apps/zylos-daemon`).
- Aprovações: `crates/zylos-approval`; eventos ao vivo: `crates/zylos-live-comm`.
- Migrações dos bancos: `crates/zylos-migracoes`.
- Manifesto e índice de documentos: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`
(runbook irmão no índice; atualizar `runbooks/README.md` ao editar este arquivo).
- Contrato gateway ↔ cockpit: `crates/zylos-contrato` e `GET /api/v1/contrato`.
- Runbook executável: `runbooks/zylos-gateway.md`.
- Playbook pai e workflow SOAR: não existe ainda.

## Complemento de 2026-12-25: gateway, saúde, estado e backup

### Como usar (passo a passo simples)

1. Confira se o gateway responde: `curl http://127.0.0.1:3000/api/v1/health`. Se não responder, suba o gateway com `cargo run -p zylos-gateway` ou pelo daemon.
2. Para ver o estado completo, use `GET /api/v1/health/detalhada`. Só quem administra a instalação pode ler. O comando `zylos-cli status` também mostra o estado do gateway e dos subsistemas.
3. Para fazer um backup, chame `POST /api/v1/sistema/backup`. A cópia fica na pasta de dados: um `.zip` aberto ou, depois de trancar com um código em Preferências, um arquivo `.zylos` cifrado. Guarde a aberta como se guarda a senha, porque ela leva o `cofre.senha`.
   - No app, os bots, o `provedores.toml`, os gatilhos e o `agentes_acp.toml` ficam em `.zylos`, na pasta do usuário, fora da pasta de dados. O backup leva todos, em `fora-da-pasta/`. O mesmo vale para o que `ZYLOS_BOTS_DIR`, `ZYLOS_PROVEDORES`, `ZYLOS_GATILHOS_DIR` e `ZYLOS_AGENTES_ACP` puserem fora dela.
   - Vão junto os segredos dos gatilhos e qualquer chave escrita à mão na pasta de um bot. Não vão: as chaves dos provedores (ficam no cofre do sistema ou no `.env` do Hermes), os logins do navegador dos bots e, no app, a `aprovacao.chave`. O resto de `.zylos` também fica de fora, como as buscas de DJEN, processos e jurisprudência feitas pela linha de comando.
4. Para restaurar, pare o gateway e use `zylos-gateway dados restaurar <arquivo.zip>`. A pasta atual fica guardada ao lado, como `<pasta>.antes-<data>`, e só então o backup é extraído.
   - Os bots e as outras peças de fora voltam para onde o zylos as procura neste computador, e as que estavam lá também ficam ao lado, como `bots.antes-<data>`. Sem `--sim`, o comando só lista cada lugar. Numa pasta de ensaio, tudo fica dentro dela.
   - Para restaurar o app pela linha de comando no Windows, aponte antes para a pasta dele: `$env:ZYLOS_DADOS = "$env:APPDATA\Zylos"`.
   - Um backup feito antes desta mudança não traz os bots do app. A restauração avisa e deixa os atuais como estão.
5. Para parar o gateway, use `POST /api/v1/sistema/encerrar` (só quem administra a instalação; com `ZYLOS_TOKEN_PROCESSO`, só o app chega). Ctrl+C e SIGTERM fazem o mesmo. O gateway para de aceitar conexões, espera as abertas até o prazo e faz `PRAGMA wal_checkpoint(TRUNCATE)` em cada banco.
6. Se o daemon subir uma versão nova, ele faz backup antes, encerra limpo, guarda o atual como `.anterior` e sobe o novo. Se o novo não subir, ele volta o anterior sozinho.

### Comandos, variáveis e falhas

| Comando ou rota | Para quê |
|---|---|
| `GET /api/v1/health` | Saber se o gateway está de pé (público e curto) |
| `GET /api/v1/health/detalhada` | Versão, uptime, pasta de dados, bancos, executores, provedores (só o nome), aprovações pendentes e `vigia` |
| `POST /api/v1/sistema/backup` | Grava o `.zip` de backup na pasta de dados |
| `POST /api/v1/sistema/copia/codigo` | Sorteia um código de recuperação e mostra uma vez, sem gravar |
| `POST /api/v1/sistema/copia/trancar` `{"codigo": "..."}` | Tranca as cópias com esse código |
| `POST /api/v1/sistema/encerrar` | Encerra limpo o gateway |
| `zylos-gateway dados restaurar <arquivo.zip>` | Restaura um backup com o gateway parado |
| `zylos-cli status` | Estado do gateway e dos subsistemas |
| `zylos-cli doutor` | Diagnóstico desta máquina e integridade dos bancos |

| Variável | Padrão | Uso |
|---|---|---|
| `ZYLOS_DADOS` | `~/.zylos` (no Windows, `%APPDATA%\Zylos`) | Pasta de dados única do gateway |
| `ZYLOS_COCKPIT_DIR` | `cockpit/` ao lado do binário, senão `/usr/share/zylos/cockpit` | Pasta do cockpit servido pelo gateway; vazia desliga |
| `ZYLOS_BACKUP_A_CADA_HORAS` | — | Intervalo do backup agendado |
| `ZYLOS_BACKUP_MANTER` | — | Quantas cópias agendadas guardar |
| `ZYLOS_COPIA_SEGURA_DESTINO` | — | Destino da cópia segura |
| `ZYLOS_LISTEN` | `127.0.0.1:3000` | Endereço de escuta |

| Sintoma | Causa provável | Conserto |
|---|---|---|
| `GET /api/v1/health/detalhada` dá 401 | Sem token de quem administra | Entrar de novo e chamar com o token |
| `GET /api/v1/health/detalhada` dá 403 | Token sem papel de administrador | Usar um token de administrador |
| Banco aparece como `erro:...` na saúde detalhada | Arquivo do banco corrompido ou inacessível | Conferir a pasta de dados e restaurar o backup mais recente |
| Restauração recusa o arquivo | Formato errado ou versão do zylos mais nova que a atual | Usar um backup da versão atual ou atualizar o zylos antes |
| Restauração recusa o caminho | Caminho para fora da pasta de dados | Usar um caminho dentro da pasta de dados |
| Banco recusado ao abrir | Banco de versão mais nova que o programa | Atualizar o zylos ou restaurar um backup |
| Cópia segura recusa a origem | Origem encolheu muito ou voltou no tempo | Conferir a origem antes de forçar a cópia |
| Gateway não sobe após atualização | Versão nova falhou | O daemon volta o binário anterior sozinho |

### Limites e riscos

- O backup leva o `cofre.senha`. Quem tem um `.zip` aberto abre o cofre. A cópia trancada só abre neste computador ou com o código de recuperação; sem os dois, ninguém a abre.
- O backup deixa fora `modelos/`, `runtimes/`, `espacos/`, `backups/`, `atualizacao/`, `navegador-bots/` (logins dos bots), logs e arquivos `-wal`/`-shm`. Esses itens não voltam com a restauração.
- Restaurar é com o gateway parado. Restaurar com ele ligado pode deixar banco e pasta misturados.
- O encerramento limpo espera as conexões abertas até o prazo. Se o prazo acabar, o gateway sai mesmo assim.
- A saúde detalhada mostra só o nome dos provedores, não as chaves. Não use ela para conferir segredos.
- A cópia segura (63.11) é 🟡: o código está pronto, mas ainda sem prova em uso real. Não confie nela como única cópia até rodar no PC.
- O gateway abre na subida dois pacotes antigos: `crates/zylos-adapters` (registro de adaptadores para outros sistemas de agentes) e `crates/zylos-memory-sync` (loja de memória em SQLite, também usada pelas rotas de memória). `GET /phase2/status` mostra quantos adaptadores e quantas memórias há; se a loja de memória não responder, o campo `memory_sync` traz `error`.

### Itens cobertos

| Item | O que entrega | Onde está no código |
|---|---|---|
| 18.1 | Pasta de dados única; todos os padrões `data/...` viram arquivos na pasta de dados | `zylos_pensar::casa_zylos` lê `ZYLOS_DADOS` primeiro; `dados.rs` no gateway (`caminho`, `caminho_ou`, `sqlite_ou`) |
| 18.2 | Bancos em arquivo, sem `:memory:` fora de testes | `dados::abrir_bancos()` abre swarm, metas, memória, personalidades, sentinela, takeover e o livro em arquivo |
| 18.3 | Migrações versionadas por `PRAGMA user_version`, cada uma numa transação | Crate `zylos-migracoes`: `aplicar`/`aplicar_sqlx` e `aplicar_nomeado`/`aplicar_sqlx_nomeado` |
| 18.4 | Backup em `.zip` com `manifesto.json` e restauração com conferência | `backup.rs`: `VACUUM INTO` de cada `.db`; rota `POST /api/v1/sistema/backup` |
| 18.5 | Gateway serve o cockpit, com `mesma-origem` | `cockpit_servido.rs`: `ZYLOS_COCKPIT_DIR`, senão `cockpit/` ao lado do binário, senão `/usr/share/zylos/cockpit` |
| 18.6 | Cabeçalhos de segurança do cockpit servido | `cockpit_servido.rs`: CSP só com a própria origem e `sha256` de cada script, `frame-ancestors 'none'`, cache por tipo de arquivo |
| 18.7 | Encerramento limpo com checkpoint dos bancos | `encerramento.rs`: Ctrl+C, SIGTERM e `POST /api/v1/sistema/encerrar` |
| 18.8 | Saúde detalhada com bancos, executores, provedores e pendências | `saude.rs`: `GET /api/v1/health/detalhada` |
| 62.13 | Guarda contra dublê de teste em produção | `deny.toml` e `xtask/src/dubles.rs` (`dubles_so_em_teste`) |
| 63.11 | Cópia de segurança que se recusa a encolher | `zylos-evolucao::copia_segura::espelhar`; `backup::manter_agendado` no gateway |
| 65.5 | Bateria de testes de quem pode entrar, com o gateway de verdade | `apps/zylos-gateway/tests/quem_entra.rs` |

## Ver também

- [Runbook: Orquestração de Workflows Multi-Agente (Cerebelo)](cerebelo-orchestration.md)
- [POP — Validação dos Health Checks do Gateway (Procedimento Operacional Padrão)](pop-health-check-validation.md)
- [Runbook: fluxos, gatilhos, rotinas, etapas com contrato, execução em leque (zylos)](rb-zylos-fluxos.md)
- [Runbook: confiança verificável — provas e contratos (F58)](rb-zylos-provado.md)
- [Runbook: o que vem desligado (rb-zylos-recursos-desligados)](rb-zylos-recursos-desligados.md)
- [Runbook: zylos-daemon — Supervisor do Gateway](zylos-daemon.md)
