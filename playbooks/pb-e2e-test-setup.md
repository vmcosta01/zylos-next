# PB-E2E-Test-Setup — Testes E2E do Cockpit no Navegador (Headless)

**Versão:** 2.0.1
**Data:** 2026-12-15
**Documento relacionado:** `docs/IMPLEMENTATION_PLAN_FASE10.md` §10.6
**Runbooks relacionados:** `arquivo/operacao/runbooks/rb-cockpit-release.md`, `runbooks/pop-wasm-build-troubleshoot.md`
**SOAR Workflow:** N/A (procedimento executado localmente pela dona ou pelo agente zylos)
**Público:** a dona do zylos (que não programa) e o próprio agente zylos que executa o procedimento
**Tempo estimado:** 20–40 minutos no primeiro uso (compilação inclusa); 5–10 minutos nas execuções seguintes

---

## 1. Visão Geral

Este playbook define a estratégia para configurar e executar o teste de navegador do
cockpit (F23.4): o binário `zylos-cockpit-navegador` sobe o gateway de verdade numa pasta
temporária, serve o `dist/` do cockpit compilado, abre o Chrome sem janela pelo
`chromedriver` e visita cada aba do cockpit conferindo que nenhum erro apareceu no console
e que nenhuma requisição ao gateway voltou 4xx/5xx. No fim, grava capturas de tela por aba
e um relatório (`relatorio.md` e `relatorio.json`).

**Gatilho de ativação:** antes de um release do cockpit (gate do `arquivo/operacao/runbooks/rb-cockpit-release.md`)
ou a pedido da dona quando algo no cockpit parece quebrado.

**SLA/RTO/RPO:** N/A (ferramenta de qualidade local, não é um serviço). Tudo roda no PC
da dona, em `127.0.0.1`, sem nuvem.

**Runbooks referenciados:**
- `arquivo/operacao/runbooks/rb-cockpit-release.md` — checklist de release do cockpit
- `runbooks/pop-wasm-build-troubleshoot.md` — diagnóstico de falha do build WASM

**Componentes (código real):**
- `apps/zylos-cockpit/navegador/` — o teste de navegador (crate `zylos-cockpit-navegador`)
- `apps/zylos-cockpit/navegador/src/main.rs` — o laço do teste: sobe tudo, visita cada aba
- `apps/zylos-cockpit/navegador/src/servidores.rs` — gateway temporário, site e chromedriver
- `apps/zylos-cockpit/navegador/src/webdriver.rs` — cliente WebDriver (console e rede)
- `apps/zylos-cockpit/navegador/src/relatorio.rs` — relatório por aba e inventário (F23.1)
- `apps/zylos-cockpit/Trunk.toml` — build do cockpit WASM (saída em `dist/`)
- `apps/zylos-gateway` — o binário `zylos-gateway` que o teste sobe de verdade

---

## 2. Nível Senior (a dona decide; o agente zylos prepara e executa)

O projeto é de uso pessoal de UMA pessoa: não existe equipe, plantão ou canal corporativo.
O papel de "quem decide" é da dona; o papel de "quem executa" é do agente zylos (ou da
própria dona copiando os comandos). O zylos-documentos emparelha este playbook com um
`.runbook.yaml`, seguindo `crates/zylos-documentos/src/runbook.rs`.

### Matriz RACI

| Atividade | Responsible | Accountable | Consulted | Informed |
|-----------|-------------|-------------|-----------|----------|
| Preparar ambiente (Chrome + chromedriver) | agente zylos | dona | — | — |
| Compilar cockpit (`trunk build`) e gateway | agente zylos | dona | — | — |
| Executar o teste e ler o relatório | agente zylos | dona | — | — |
| Decidir release verde/vermelho | dona | dona | agente zylos | — |
| Atualizar este playbook após falha real | agente zylos | dona | — | — |

### Critérios de severidade

| Severidade | Condição | Ação |
|-----------|----------|------|
| SEV-1 | Várias abas falham (erros de console ou 4xx/5xx em rotas principais) | Não liberar o release; investigar antes de qualquer uso |
| SEV-2 | Uma aba falha de forma constante | Investigar antes do release; pode usar o cockpit para o resto |
| SEV-3 | Falha intermitente (passa e falha sem mudança de código) | Anotar no relatório; repetir o teste para confirmar |
| SEV-4 | Aviso no console sem falha de aba | Só anotar; não bloqueia nada |

### Gates de decisão (condições objetivas)

| Gate | Condição objetiva | Se falhar |
|------|-------------------|-----------|
| G1: Chrome e chromedriver presentes | `chromedriver --version` responde e o Chrome está instalado no PC | Resolver a instalação; NÃO prosseguir |
| G2: build do cockpit OK | `trunk build` termina sem erro e a pasta `apps/zylos-cockpit/dist` existe | Seguir `runbooks/pop-wasm-build-troubleshoot.md` |
| G3: teste do navegador OK | `cargo run -p zylos-cockpit-navegador` termina sem erro | Ler `target/navegador/relatorio.md` e classificar a severidade |
| G4: relatório sem requisições ruins | No relatório, todas as abas com `ok` (nenhum console SEVERE, nenhum 4xx/5xx) | Bloquear o release se SEV-1/SEV-2 |

### Trade-offs documentados

| Decisão | Por quê | Alternativa rejeitada |
|---------|---------|----------------------|
| Teste próprio em Rust (`zylos-cockpit-navegador`) | Reusa o gateway de verdade, grava relatório e inventário e não depende de Node.js | Ferramenta externa de teste E2E |
| Chrome via chromedriver (WebDriver W3C) | Lê o console e o log de rede do navegador, base do julgamento do teste | Avaliar só o HTML final |
| Gateway em pasta temporária a cada execução | Nenhum dado da dona é tocado; o teste some sozinho ao terminar | Usar os dados reais do dia a dia |

---

## 3. Nível Pleno (fluxo de decisão e escalação — a dona ou o agente zylos)

### Fluxograma de decisão (texto)

```
INÍCIO
│
├─ Chrome instalado? ──── NÃO → instalar o Chrome → voltar ao início
│ SIM
├─ chromedriver no PATH (ou CHROMEDRIVER apontando)? ──── NÃO → instalar/baixar chromedriver → voltar
│ SIM
├─ `trunk build` em apps/zylos-cockpit OK? ──── NÃO → runbooks/pop-wasm-build-troubleshoot.md → parar
│ SIM
├─ binário do gateway disponível (padrão target/debug/zylos-gateway)? ──── NÃO → compilar o gateway → voltar
│ SIM
├─ cargo run -p zylos-cockpit-navegador → resultado?
│ sem erro → GATE VERDE → fim
│ com erro → abrir target/navegador/relatorio.md
│ SEV-1/SEV-2 → NÃO liberar release → investigar a aba culpada
│ SEV-3/SEV-4 → anotar e repetir depois → fim
```

### Escalação (uma pessoa só: quem faz o quê)

| Condição | Quem age | O que fazer | Prazo sugerido |
|----------|----------|-------------|----------------|
| Chrome/chromedriver incompatível | dona (com ajuda do agente zylos) | alinhar as versões dos dois | mesmo dia |
| `trunk build` falha repetidamente | agente zylos | seguir `runbooks/pop-wasm-build-troubleshoot.md` | antes do release |
| Falha SEV-1 | dona decide | não liberar; o agente zylos investiga a aba no relatório | imediato |
| Falha intermitente (SEV-3) | agente zylos | repetir o teste e anotar no relatório | 1–2 dias |

### Checklist de comunicação (consigo mesma e com o zylos)

- [ ] Antes de rodar: avisar o agente zylos (uma mensagem basta; nada de "manutenção").
- [ ] Gate vermelho: registrar a decisão no relatório (`relatorio.md` já é o registro).
- [ ] Falha real que vira correção de código: o caso entra no teste de regressão hermético
(`crates/zylos-regressao`), que roda sem navegador e sem chave.
- [ ] Depois de corrigir: rodar o teste de novo e conferir o gate verde.

### Runbooks por fase

| Fase | Documento | Quando usar |
|------|-----------|-------------|
| Pré-execução | `runbooks/pop-wasm-build-troubleshoot.md` | o build WASM falha |
| Execução | este playbook (seção 4) | preparo e execução normal |
| Pós-falha | `arquivo/operacao/runbooks/rb-cockpit-release.md` | release bloqueado pelo teste |

### Métricas de sucesso

| Métrica | Alvo | Como medir |
|---------|------|------------|
| Abas no relatório com `ok` | todas | `target/navegador/relatorio.md` |
| Requisições 4xx/5xx no relatório | zero | campo de requisições ruins por aba |
| Erros de console SEVERE | zero | campo de erros por aba |
| Tempo de execução do teste | < 10 min | relógio (o teste da F23.4 visita cada aba em sequência) |

---

## 4. Nível Júnior (passo a passo — a dona copia os comandos ou o agente zylos executa)

### Passo 1: Verificar Chrome (2 min)

Confirme que o Chrome (ou Chromium/Edge) está instalado no PC Windows. O teste também
aceita `CHROME_BIN` apontando para o executável do navegador, se ele não estiver no
caminho de costume.

**Esperado:** o navegador abre normalmente quando você clica nele.

### Passo 2: Verificar chromedriver (2 min)

```
chromedriver --version
```

**Esperado:** uma linha `ChromeDriver <número>`. A versão do chromedriver deve ser
compatível com a versão do Chrome do Passo 1. Se estiver em outro lugar, defina a
variável `CHROMEDRIVER` com o caminho completo.

**Se falhar:** instalar/baixar o chromedriver compatível com o Chrome instalado. NÃO
prosseguir sem ele — o teste não abre navegador sozinho.

### Passo 3: Compilar o cockpit (5–35 min na primeira vez)

Na pasta do repositório:

```
cd apps/zylos-cockpit
trunk build
```

**Esperado:** término sem erro e a pasta `dist/` preenchida (o `Trunk.toml` define
`dist = "dist"` e adiciona o alvo `wasm32-unknown-unknown` antes do build).

**Se falhar:** consultar `runbooks/pop-wasm-build-troubleshoot.md`. NÃO prosseguir sem
build bem-sucedido.

### Passo 4: Compilar o gateway (só se ainda não existir)

O teste espera o binário em `target/debug/zylos-gateway` (padrão; mude com
`ZYLOS_NAV_GATEWAY`). Se ele não existe ainda, compile o workspace uma vez com o
`cargo build` normal do Rust.

### Passo 5: Executar o teste (5–10 min)

Na raiz do repositório:

```
cargo run -p zylos-cockpit-navegador
```

O teste sobe sozinho: o gateway numa pasta temporária (modelo falso, bot `calc`), o site
do cockpit apontando para ele e o chromedriver. Nenhum dado real é tocado.

**Esperado:** o comando termina sem erro; capturas de tela por aba e o relatório ficam em
`target/navegador/` (`relatorio.md` e `relatorio.json`).

**Se falhar:** abrir `target/navegador/relatorio.md` e classificar a severidade (seção 2);
SEV-1/SEV-2 bloqueiam o release.

### Variáveis úteis (todas opcionais, do código)

| Variável | Para quê |
|----------|----------|
| `ZYLOS_NAV_DIST` | pasta do cockpit compilado (padrão `apps/zylos-cockpit/dist`) |
| `ZYLOS_NAV_GATEWAY` | binário do gateway (padrão `target/debug/zylos-gateway`) |
| `ZYLOS_NAV_SAIDA` | onde gravar capturas e relatório (padrão `target/navegador`) |
| `ZYLOS_NAV_ABAS` | testar só algumas abas, ex.: `ZYLOS_NAV_ABAS=tab-chat,tab-skills` |
| `CHROMEDRIVER` / `CHROME_BIN` | caminhos do driver e do navegador |
| `ZYLOS_NAV_AXE` / `ZYLOS_NAV_SEM_AXE=1` | checagem de acessibilidade axe-core (ou pular) |

### Regras de quando NÃO agir

- ❌ NÃO modifique o código do cockpit "para o teste passar" sem entender a falha: o
relatório diz a aba e a rota culpada.
- ❌ NÃO rode o teste apontando para os dados reais do dia a dia: ele foi feito para pasta
temporária; mudar `ZYLOS_NAV_GATEWAY` para outra coisa é só para casos especiais.
- ❌ NÃO ignore aviso de versão entre Chrome e chromedriver: causa falha silenciosa.
- ❌ NÃO prossiga com release se o gate G4 (relatório sem requisições ruins) falhar.

### Glossário

| Termo | Definição |
|-------|-----------|
| `trunk` | ferramenta que compila o cockpit Leptos para WASM (saída em `dist/`) |
| `chromedriver` | driver que automatiza o Chrome pelo protocolo WebDriver (W3C) |
| headless | navegador sem janela visível, como o teste usa |
| SEV-1/2/3/4 | severidade: 1 = crítico (várias abas), 4 = só aviso |
| flaky | teste que passa e falha sem mudança de código |
| gate | ponto de verificação obrigatório antes de seguir |
| inventário (F23.1) | lista das rotas que cada aba chamou de verdade, com o status |

---

## 5. Referências Cruzadas

### Runbooks operacionais

- `arquivo/operacao/runbooks/rb-cockpit-release.md` — checklist de release do cockpit
- `runbooks/pop-wasm-build-troubleshoot.md` — diagnóstico do build WASM

### Observação no próprio sistema

- Cockpit, aba **Sentinel** (`crates/zylos-sentinel`): saúde do sistema, com as rotas
`/sentinel/stats` e `/sentinel/metrics` do gateway.
- Relatórios do teste em `target/navegador/relatorio.md` (leitura direta; não existe
ainda um dashboard dedicado a este teste).
- Para automatizar a execução, o agente zylos pode rodar o
`cargo run -p zylos-cockpit-navegador` quando a dona pedir.

### Comunicação (uma pessoa, um PC)

- Não há Slack, PagerDuty, Grafana ou canais corporativos: a decisão e o registro ficam
neste playbook e no relatório do teste (`target/navegador/relatorio.md`).

### Revisão

- **Última revisão:** 2026-12-15
- **Próxima revisão obrigatória:** 2027-06-13 (180 dias) OU logo após a primeira falha
SEV-1/SEV-2 relacionada a testes E2E do cockpit.

---

*Documento mantido via skill `playbook-author` v1.0.0 (zylos). Dúvidas sobre o formato:
ler a skill `playbook-author` no repositório.*

## Ver também

- [POT-WASM-Size-Optimization — Otimização de Tamanho do Bundle WASM](pot-wasm-size-optimization.md)
- [Runbook: Zylos Cockpit — Frontend WASM, PWA e Temas](../runbooks/zylos-cockpit.md)
