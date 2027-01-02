# POP — Preparar (e Remover) o Executor WSL `zylos-sandbox` (Procedimento Operacional Padrão)

**Versão:** 1.0
**Data:** 2026-12-01
**Playbook Relacionado:** [`soar-guardrail-enforcement.md`](./soar-guardrail-enforcement.md)
**Runbook Relacionado:** [`runbooks/rb-zylos-executores-codigo.md`](../runbooks/rb-zylos-executores-codigo.md)
**SOAR:** nenhum workflow automatiza este POP
**Plano/Status:** [PLANO-100 §F17](../docs/PLANO-100.md#f17-executar-código-sem-docker-com-o-windows-em-primeiro-lugar-6-a-8-dias) · [TRACKRECORD 17.6](../docs/TRACKRECORD.md#f17--executar-código-sem-docker)
**Público:** Operador da máquina Windows, Pleno
**Tempo Estimado:** 5–15 minutos (5,6 s medidos no 17.6 com o tar já baixado; o download do Alpine depende da rede)

---

## 1. Objetivo

Criar no Windows a distro WSL `zylos-sandbox` (Alpine 3.20.3, sem discos do Windows, sem interop, usuário `zylos` uid 1000) usada por `codigo.executar_wsl` — e, se preciso, removê-la por completo.

## 2. Pré-Condições

- [ ] Windows com WSL2 instalado: `wsl --status` responde. Se não: `wsl --install --no-distribution` como administrador e reiniciar (fora deste POP)
- [ ] `zylos-cli` compilado: `cargo build -p zylos-cli`
- [ ] Internet para baixar o Alpine e o `.sha256` **ou** o arquivo `alpine-minirootfs` `.tar.gz` já copiado para a máquina (`--tar`)
- [ ] Espaço em disco na pasta `~/.zylos/wsl/` (`~` = `%USERPROFILE%`)
- [ ] Nenhuma execução usando `codigo.executar_wsl` em andamento

**Regra:** se `wsl --status` falha, NÃO seguir; o WASM continua cobrindo Python e JavaScript.

## 3. Procedimento

### Passo 1: Diagnóstico antes (1 min)
```bash
zylos-cli doutor
```
**Output esperado:** linha `[--] wsl (fora da escada): a distro zylos-sandbox não existe` com `como ligar: rode zylos-cli sandbox preparar-wsl`.
**Se aparecer `wsl.exe não encontrado`:** pré-condição não atendida → parar.
**Se aparecer `distro zylos-sandbox pronta`:** já está preparada; o Passo 2 só reaplica a configuração (é seguro repetir).

### Passo 2: Preparar a distro (1–10 min)
```bash
zylos-cli sandbox preparar-wsl
# máquina sem internet:
zylos-cli sandbox preparar-wsl --tar C:\caminho\alpine-minirootfs-3.20.3-x86_64.tar.gz
```
**Output esperado:** `distro zylos-sandbox importada em <...>\.zylos\wsl\zylos-sandbox` (só na primeira vez), a saída do script de preparo e por fim `pronto: discos do Windows e interop desligados na distro`.
**Se falhar com `` `wsl --import` falhou ``:** conferir espaço em disco e se o tar está íntegro → § Rollback.
**Se falhar com `a configuração da distro falhou`:** a distro foi importada mas não configurada → § Rollback e repetir.
**Se falhar com `não consegui baixar o hash do Alpine`:** usar `--tar`.

### Passo 3: Diagnóstico depois (1 min)
```bash
zylos-cli doutor
```
**Output esperado:** `[ok] wsl (fora da escada): distro zylos-sandbox pronta; usado pela ferramenta codigo.executar_wsl, que pede aprovação`.

### Passo 4: Prova de isolamento (2–5 min, máquina de desenvolvimento)
```bash
cargo test -p zylos-sandbox --test executores -- --nocapture
```
**Output esperado:** os 12 casos passando para `wsl` (e para `wasm`), inclusive o laço infinito voltando `morto: true`.
**Se algum caso de isolamento falhar (rede, `/mnt/c`, interop):** NÃO usar o executor → § Rollback e escalar.

## 4. Validação Pós-Execução

- [ ] `doutor` mostra `distro zylos-sandbox pronta`
- [ ] `wsl -l -v` lista `zylos-sandbox` em versão 2
- [ ] Casos do Passo 4 verdes (quando rodados)
- [ ] `ZYLOS_CODIGO_EXECUTORES` **não** contém `wsl`, salvo decisão explícita (com `wsl` na escada o `codigo.executar` usa o WSL sem aprovação)
- [ ] Primeira chamada de `codigo.executar_wsl` gera pedido na caixa única ([`rb-zylos-aprovacao-unica.md`](../runbooks/rb-zylos-aprovacao-unica.md))

## 5. Rollback

**Gatilhos:** falha nos Passos 2 ou 4; isolamento duvidoso; decisão de não usar mais o WSL.

1. Parar a distro (Windows, comando do próprio WSL):
   ```powershell
   wsl --terminate zylos-sandbox
   ```
   **Esperado:** sem erro (ou "não há distribuição" se nunca subiu).
2. Remover o registro da distro (apaga o disco virtual dela):
   ```powershell
   wsl --unregister zylos-sandbox
   ```
   **Esperado:** `wsl -l -v` não lista mais `zylos-sandbox`.
3. Apagar a pasta que sobrar:
   ```powershell
   Remove-Item -Recurse -Force "$env:USERPROFILE\.zylos\wsl\zylos-sandbox"
   ```
4. Tirar `wsl` de `ZYLOS_CODIGO_EXECUTORES` se tiver sido acrescentado e reiniciar o gateway ([`pop-gateway-restart.md`](./pop-gateway-restart.md)).
5. **Validação pós-rollback:** `zylos-cli doutor` volta a `a distro zylos-sandbox não existe`; Python e JS seguem em `wasm`.
6. **Notificar:** registrar no TRACKRECORD (diário) se o rollback foi por falha de isolamento.

## 6. Quando NÃO Usar Este POP

- Linux ou macOS → o WSL não existe; use Docker/Podman ou WASM ([runbook §3.4](../runbooks/rb-zylos-executores-codigo.md))
- Só precisa de Python/JS sem bibliotecas nativas → WASM já resolve: `zylos-cli sandbox baixar-runtimes`
- Contêineres Docker presos ou limpeza de sandbox Docker → [`pop-docker-sandbox.md`](./pop-docker-sandbox.md)
- Execução de código parada no meio esperando aprovação → [`pop-approval-decide.md`](./pop-approval-decide.md)

## Ver também


