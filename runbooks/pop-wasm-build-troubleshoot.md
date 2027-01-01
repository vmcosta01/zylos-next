# POP — WASM Build Troubleshoot (Procedimento Operacional Padrão)

**Versão:** 1.1
**Data:** 2026-12-15
**Playbook Relacionado:** `pb-e2e-test-setup.md` (testes ponta a ponta do cockpit, em `apps/zylos-cockpit/navegador/`)
**Runbook Relacionado:** `arquivo/operacao/runbooks/rb-cockpit-release.md`
**Público:** A pessoa dona do Zylos (não precisa programar) e o próprio agente zylos, que executa os passos sob pedido.
**Tempo Estimado:** 15–45 minutos

---

## Objetivo

Diagnosticar e resolver falhas no build WASM do cockpit Zylos (`trunk build` no `apps/zylos-cockpit`), restaurando a compilação para o alvo `wasm32-unknown-unknown`.

---

## Pré-Condições

- [ ] Rust instalada na máquina (`rustup show` mostra o canal stable e o alvo `wasm32-unknown-unknown`).
- [ ] `trunk` instalado (`trunk --version` responde; o projeto usa Trunk 0.22).
- [ ] O repositório zylos-next está na máquina (por exemplo em `%USERPROFILE%\zylos-next` ou `~/zylos-next`).
- [ ] Pelo menos 4 GB de RAM livres (o build de release do WASM usa bastante memória).
- [ ] Internet funcionando (o primeiro build baixa crates).
- [ ] Nenhuma outra janela do gateway ou do cockpit rodando com a pasta `dist` travada.

**Se qualquer pré-condição não for atendida, NÃO iniciar.** Resolver a pré-condição primeiro; não existe "escalar para equipe": o sistema é de uma pessoa só. Se um passo travar, volte ao último estado bom pela seção Rollback.

---

## Procedimento

### Passo 1: Reproduzir o erro e anotar a mensagem (3 min)

```bash
cd apps/zylos-cockpit
trunk build
```

**Output esperado:** ou `Finished` (não era erro de build — veja "Quando NÃO usar") ou uma mensagem de erro específica. Anote as primeiras ~50 linhas da mensagem: ela diz se o problema é uma dependência sem suporte a WASM, memória, ou o alvo `wasm32-unknown-unknown` faltando.
**Se falhar:** se o comando `trunk` não for encontrado, instale com `cargo install trunk --locked` e repita o passo.

### Passo 2: Conferir que o alvo WASM está instalado (2 min)

```bash
rustup target list --installed
```

**Output esperado:** a lista contém `wasm32-unknown-unknown`.
**Se não contiver:** rode `rustup target add wasm32-unknown-unknown` (o Trunk.toml do projeto já tem um hook `pre_build` que tenta isso antes de cada build) e volte ao Passo 1.

### Passo 3: Dependência sem suporte a WASM (10 min)

**Sintoma:** `linking with 'rust-lld' failed` ou erro de crate nativo (`not compiled for wasm32`).

```bash
cargo tree --target wasm32-unknown-unknown -p zylos-cockpit
```

**Output esperado:** a árvore de dependências do cockpit para o alvo WASM. Procure crates com sufixo `-sys` ou `native` que não deveriam estar lá.

**Correção:** o cockpit já usa apenas dependências compatíveis (`leptos` com `csr`, `wasm-bindgen`, `web-sys`, `gloo-net`, `yrs` com `sync`). Se o erro cita um crate novo que você (ou o agente) adicionou, remova-o do `Cargo.toml` ou procure a versão dele com feature `js`/`wasm`. Não edite os `Cargo.toml` dos crates do workspace para "consertar" WASM: um crate como o `zylos-contrato` é compartilhado e deve continuar sem dependências.
**Se falhar:** volte ao Passo 1 para ver o próximo erro; se não resolver em 3 tentativas, vá para § Rollback e pergunte ao bot no chat do cockpit antes de mudar mais nada.

### Passo 4: Features do `uuid` (5 min)

**Sintoma:** erro de RNG no `uuid` (`specify a source of randomness` ou parecido) — acontece quando a feature `js` não está ligada.

```bash
grep "uuid" apps/zylos-cockpit/Cargo.toml
```

**Output esperado:** `uuid = { version = "1", features = ["v4", "js"] }` — o repositório já vem assim; confirme que ninguém tirou a feature `js`.
**Se estiver sem `"js"`:** devolva a linha ao formato acima (edite o `apps/zylos-cockpit/Cargo.toml`) e volte ao Passo 1.

### Passo 5: Erro de memória no build de release (5 min)

**Sintoma:** `memory allocation failed` ou o processo morre durante o build.

Feche outros programas pesados (navegador com muitas abas, o desktop Tauri) e rode de novo:

```bash
trunk build --release
```

**Output esperado:** `Finished` e a pasta `dist/` preenchida.
**Se falhar de novo:** rode o build sem `--release` (`trunk build`) para confirmar que o problema é só o perfil de release, e anote; a máquina pode precisar de mais memória livre.

### Passo 6: Conferir o tamanho do WASM (5 min)

O projeto já cuida do peso: o `wasm-opt` roda pelo próprio Trunk com `data-wasm-opt="z"` no `index.html`, e o comando `cargo xtask wasm-peso` mede o peso do artefato.

```bash
cargo xtask wasm-peso
```

**Output esperado:** o tamanho do `.wasm` do cockpit e dos módulos (o módulo "extras" é carregado sob demanda justamente para manter o app principal leve).
**Se o peso subiu muito de reprente:** provavelmente alguém ligou as features `ssr`/`hydrate` junto com `csr` no `apps/zylos-cockpit/Cargo.toml` — elas ficam opt-in de propósito (comentar no arquivo explica o motivo). Devolva `default = []` na seção `[features]` e rode o build de novo.

### Passo 7: Validar o build depois da correção (5 min)

```bash
trunk build --release
```

**Output esperado:** `Finished` sem erros e um arquivo `.wasm` na pasta `dist/`.
**Se falhar:** volte ao Passo 1 com a nova mensagem de erro.

### Passo 8: Testar no navegador de verdade (10 min)

```bash
cargo run -p zylos-cockpit-navegador
```

**Output esperado:** o teste sobe o gateway de verdade (modelo falso, dados temporários), serve o `dist/` do Trunk, abre cada aba no Chrome sem janela e grava capturas e relatório em `target/navegador` (`relatorio.md` e `relatorio.json`). Nenhum erro de console e nenhuma requisição 4xx/5xx.
**Se falhar:** leia o `relatorio.md`; erro de página em branco depois do build quase sempre é o WASM não carregando (volte ao Passo 3). Variáveis úteis: `ZYLOS_NAV_ABAS` (testar uma aba só, ex.: `tab-chat`) e `ZYLOS_NAV_DIST` (se você compilou o cockpit em outra pasta).

---

## Validação Pós-Execução

- [ ] `trunk build --release` termina com `Finished`.
- [ ] Existe um `.wasm` dentro de `apps/zylos-cockpit/dist/`.
- [ ] `cargo xtask wasm-peso` não mostra crescimento anormal de peso.
- [ ] `cargo run -p zylos-cockpit-navegador` passa sem erro de console nem requisição ruim.
- [ ] `cargo check --workspace` continua passando (a correção não quebrou o build nativo).
- [ ] O build nativo do desktop continua funcionando (`cargo check -p zylos-cockpit` fora do alvo WASM não reclama das features).

---

## Rollback

**Quando acionar:** a correção aplicada quebrou o build nativo, os testes, ou o cockpit parou de funcionar de outra forma.

1. Desfaça a edição feita no `apps/zylos-cockpit/Cargo.toml` (ou no arquivo que o POP mandou mudar):
```bash
git checkout -- apps/zylos-cockpit/Cargo.toml
```
**Output esperado:** o arquivo volta ao estado anterior (confira com `git status`).

2. Confirme que o workspace volta a compilar:
```bash
cargo check --workspace
```
**Output esperado:** `Finished` sem erros.

3. Refaça o build WASM e confirme que ele reproduz o erro original (isso prova que o rollback foi efetivo):
```bash
cd apps/zylos-cockpit && trunk build
```
**Output esperado:** o mesmo erro de antes do POP.

**Validação pós-rollback:** os três passos acima com os outputs esperados. Anote a mensagem de erro original para investigar depois com calma — peça ao bot no chat do cockpit, mostrando o erro.

---

## Quando NÃO Usar Este POP

- Erro de compilação Rust em alvo nativo (não WASM) → rode `cargo check --workspace` e trate o erro citado; este POP não serve.
- Build do WASM passou, mas as abas falham no navegador ou uma jornada de uso quebra → rode `cargo run -p zylos-cockpit-navegador` e leia o relatório; consulte `pb-e2e-test-setup.md`.
- Problema de publicação/release do cockpit → veja o runbook do componente (`arquivo/operacao/runbooks/rb-cockpit-release.md`).
- Build funciona, mas o `.wasm` ficou grande demais por evolução gradual → rode `cargo xtask wasm-peso` e investigue dependências novas; não é troubleshoot de build.
- Erro em um crate específico do workspace (nada a ver com WASM) → consulte o cabeçalho `//!` do próprio crate nos fatos do código (`fatos-codigo.md`).
- Falha de teste de regressão ou de avaliação noturna → não é build WASM; use o crate `zylos-regressao` / `zylos-avaliacao` conforme a documentação deles.

---

*Documento mantido com a skill `pop-author` v1.0.0. Próxima revisão obrigatória: até 2027-06-14 (180 dias), ou logo depois de qualquer execução que termine em rollback.*

## Ver também

- [POT-WASM-Size-Optimization — Otimização de Tamanho do Bundle WASM](../playbooks/pot-wasm-size-optimization.md)
- [POP — WASM Source Maps Upload para Sentry](pop-wasm-source-maps.md)
