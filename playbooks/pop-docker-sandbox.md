# POP — Sandboxes Docker para execução de código (Procedimento Operacional Padrão)

**Versão:** 2.0
**Data:** 2026-12-15
**Playbook Relacionado:** [`playbooks/`](./) (procedimentos operacionais do zylos)
**Runbook Relacionado:** `runbooks/` (se não existir um runbook de sandbox, `não existe ainda`)
**Público:** A dona do zylos (uma pessoa que não programa) e o próprio agente zylos, que executa o procedimento
**Tempo Estimado:** 5-15 minutos

---

## 1. Objetivo

Padronizar a criação, o uso e a limpeza de sandboxes Docker que o zylos usa para executar código que não é de confiança, no PC Windows da dona (gateway local em `127.0.0.1:3000`), com aprovação humana quando a política pedir.

## 2. Componentes

- `crates/zylos-sandbox/` — o crate de isolamento: WASM snapshot/resume, Docker por agente, executores de código (`src/docker_sandbox.rs`, `src/executor_conteiner.rs`, `src/executor_wasm.rs`, `src/executor_nativo.rs`, `src/executor_wsl.rs`, `src/niveis_docker.rs`, `src/niveis.rs`, `src/sandboxes.rs`).
- `crates/zylos-sandbox/Cargo.toml` — usa `bollard` (API do Docker), `wasmtime`/`wasmtime-wasi` (WASM) e `zylos-egress` (proxy de saída).
- Sandbox nativo por sistema: `src/nativo_windows.rs` (AppContainer + Job Object), `src/nativo_linux.rs` (Landlock + seccomp), `src/nativo_macos.rs` (Seatbelt).- `apps/zylos-cli/src/doutor.rs` — `zylos-cli doutor` (diagnóstico dos executores) e `zylos-cli sandbox` (preparo do que falta).
- Rotas do gateway: `/sandboxes`, `/sandboxes/:id`, `/sandboxes/:id/arquivos`, `/sandboxes/:id/exec`, `/sandboxes/:id/instantaneo`, `/sandboxes/:id/renovar`.
- Variáveis de ambiente: `ZYLOS_SANDBOX_API`, `ZYLOS_SANDBOX_HOST`, `ZYLOS_SANDBOX_IMAGENS`, `ZYLOS_SANDBOX_MAX_POR_TENANT`, `ZYLOS_SANDBOX_TTL_MAX_S`, `ZYLOS_EXIGIR_DOCKER`, `ZYLOS_CODIGO_IMAGEM_BASH`, `ZYLOS_CODIGO_IMAGEM_NODE`, `ZYLOS_CODIGO_IMAGEM_PYTHON`, `ZYLOS_CODIGO_MAX_ARTEFATO_MB`, `ZYLOS_CODIGO_MEMORIA_MB`, `ZYLOS_CODIGO_EXECUTORES`.

## 3. Pré-Condições

- [ ] Docker Desktop instalado e rodando no PC. Confira com: `docker info --format '{{.ServerVersion}}'`. Esperado: uma versão, ex.: `27.x.x`. Se falhar, abra o Docker Desktop e espere ficar "Running".
- [ ] O gateway de pé. Confira com: `curl http://127.0.0.1:3000/api/v1/health`. Esperado: resposta 200 com o estado de saúde. Se falhar, veja o POP do daemon (`zylos-daemon` sobe e reinicia o gateway).
- [ ] Runtimes WASM baixados (para o executor que não usa Docker). Confira com: `zylos-cli sandbox baixar-runtimes`. Esperado: download dos runtimes Python e JavaScript com o hash conferido.
- [ ] No Windows, se o plano for usar WSL: `zylos-cli sandbox preparar-wsl` cria a distro `zylos-sandbox` (Alpine, sem discos do Windows, sem interop).
- [ ] Diagnóstico geral dos executores: `zylos-cli doutor`. Esperado: texto listando o que cada executor tem e o que falta; com `curar`, ele conserta bancos. Se qualquer pré-condição não atender, resolva antes de continuar.

## 4. Procedimento

### Passo 1: Diagnosticar os executores desta máquina (2 min)
```bash
zylos-cli doutor
```
**Output esperado:** texto com a situação de cada executor (Docker, WASM, nativo, WSL) e o que falta.
**Se falhar:** rode `zylos-cli sandbox baixar-runtimes` e `zylos-cli sandbox preparar-wsl` conforme o que o diagnóstico apontar, e repita.### Passo 2: Criar uma sandbox (1-3 min)
```bash
curl -X POST http://127.0.0.1:3000/sandboxes -H "Content-Type: application/json" -d '{}'
```
**Output esperado:** JSON com o `id` da sandbox criada (a política de níveis em `crates/zylos-sandbox/src/niveis.rs` e `niveis_docker.rs` decide o executor usado; imagens configuráveis em `ZYLOS_SANDBOX_IMAGENS` e `ZYLOS_CODIGO_IMAGEM_PYTHON`/`_NODE`/`_BASH`; limites em `ZYLOS_CODIGO_MEMORIA_MB` e `ZYLOS_CODIGO_MAX_ARTEFATO_MB`; máximo de sandboxes simultâneas por tenant em `ZYLOS_SANDBOX_MAX_POR_TENANT`).**Se falhar com erro de Docker:** confira o Passo de pré-condição do Docker e se `ZYLOS_EXIGIR_DOCKER` não está forçando um executor que não está disponível.

### Passo 3: Executar código dentro da sandbox (variável)
```bash
curl -X POST http://127.0.0.1:3000/sandboxes/ID/exec -H "Content-Type: application/json" -d '{"comando": "..."}'
```**Output esperado:** JSON com a saída (stdout/stderr) do comando executado.
**Se falhar:** rode `zylos-cli doutor` de novo; se o problema for da ferramenta do agente e não da sandbox, use o diagnóstico de resultado por ferramenta (`44.7` do doutor).

### Passo 4: Listar arquivos da sandbox (30 s)
```bash
curl http://127.0.0.1:3000/sandboxes/ID/arquivos
```
**Output esperado:** lista dos arquivos dentro da sandbox.
**Se falhar:** a sandbox pode ter expirado; confira o `id` com um `GET /sandboxes/ID` e crie outra se necessário.### Passo 5: Snapshot e renovação (1 min)
```bash
curl -X POST http://127.0.0.1:3000/sandboxes/ID/instantaneo -H "Content-Type: application/json" -d '{}'
curl -X POST http://127.0.0.1:3000/sandboxes/ID/renovar -H "Content-Type: application/json" -d '{}'
```
**Output esperado:** JSON confirmando o instantâneo e a renovação do tempo de vida (o teto vem de `ZYLOS_SANDBOX_TTL_MAX_S`).
**Se falhar:** renovação negada significa que o teto de TTL foi atingido; crie uma sandbox nova.

### Passo 6: Consultar e encerrar (1 min)
```bash
curl http://127.0.0.1:3000/sandboxes/ID
```
**Output esperado:** JSON com o estado da sandbox. Encerrar: não existe ainda uma rota dedicada de exclusão; a sandbox expira pelo TTL e o container Docker é limpo pelo `zylos-sandbox`. Para limpar na mão: `docker ps --format '{{.Names}}'` e `docker rm -f NOME` apenas de containers que o `zylos-cli doutor` não reportar como seus.

## 5. Validação Pós-Execução

- [ ] `curl http://127.0.0.1:3000/api/v1/health` responde 200.
- [ ] `zylos-cli doutor` não aponta executor quebrado novo.
- [ ] `docker ps` não mostra containers órfãos fora do controle do zylos.
- [ ] A execução de código do agente rodou dentro da sandbox e o resultado apareceu na execução (`curl http://127.0.0.1:3000/execucoes/ID/eventos`).
- [ ] Se a ação pediu aprovação, a decisão está registrada: `curl http://127.0.0.1:3000/aprovacoes` (decidir por `POST /api/v1/aprovacoes/ID/decidir`, no cockpit, no desktop ou por link assinado de `zylos-cli canais link`).

## 6. Rollback

**Quando acionar:** sandbox travada, container Docker fora de controle, uso de recurso acima do esperado, ou uma execução parada numa aprovação que você quer negar.

**Passos:**
1. Liste os containers: `docker ps --format 'table {{.Names}}\t{{.Status}}'`. Esperado: nomes legíveis dos containers do zylos.
2. Remova o container do problema: `docker rm -f NOME`. Esperado: saída com o nome removido.
3. Confirme a limpeza: `docker ps -a --format '{{.Names}}'` não deve mais mostrar o container.
4. Se uma execução do agente ficou parada, cancele por `POST /execucoes/ID/cancelar` ou negue a aprovação pendente por `POST /api/v1/aprovacoes/ID/decidir` com a recusa.
5. Rode `zylos-cli doutor` para confirmar que nada quebrou. Esperado: diagnóstico sem erro novo.

**Validação pós-rollback:** health do gateway 200, nenhum container órfão em `docker ps -a`, `zylos-cli doutor` limpo.

## 7. Quando NÃO Usar Este POP

- Código que só precisa de cálculo puro sem rede → use o executor WASM do `crates/zylos-sandbox` (snapshot/resume), não Docker.
- Sandbox nativa do Windows (AppContainer + Job Object), Linux (Landlock + seccomp) ou macOS (Seatbelt) → veja `crates/zylos-sandbox/src/nativo_*.rs`; este POP cobre o caminho Docker.
- Problema de banco de dados do zylos → `zylos-cli doutor` com `curar`, não este POP.
- Decidir aprovações pendentes de ferramentas em geral → POP de aprovações HITL (`crates/zylos-approval`); aqui só o caso de sandbox.
- Ajuste de imagens ou limites de execução de código → é configuração pelas variáveis `ZYLOS_SANDBOX_*` e `ZYLOS_CODIGO_*`, não operação de sandbox.

## Ver também

- [POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)](pop-executor-wsl-preparar.md)
- [Runbook: Fases 4–7B — Sandbox, Skills, Search e Verificação (padrões CORTEX)](../runbooks/fase4-7b-sandbox-skills-cortex.md)
- [RB-zylos-executores-codigo: Execução de Código sem Docker (F17)](../runbooks/rb-zylos-executores-codigo.md)
