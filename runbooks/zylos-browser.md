# Runbook — zylos-browser (navegador real via CDP + WebMCP)

**Versão:** 2.2
**Data:** 15 de dezembro de 2026
**Crate:** `crates/zylos-browser`
**Dependências principais:** `tokio`, `tokio-tungstenite`, `serde`, `serde_json`, `sha2`, `hex`, `rand`, `futures`, `thiserror`, `zylos-egress`

---

## 1. Visão Geral

O `zylos-browser` controla um navegador real (Chrome, Chromium ou Edge já instalado no PC) pelo Chrome DevTools Protocol (CDP), conversando por WebSocket. É o módulo que o agente usa para abrir sites, ler páginas, clicar, digitar, tirar capturas e gravar rotinas que depois viram skills. Não baixa nada: usa o executável que já existe na máquina.

**Nota sobre o que saiu:** o navegador "headless" simulado, a impressão digital determinística por agente e o contexto de navegador por agente (que ninguém usava) foram aposentados na F24 e hoje moram em `arquivo/modulos/zylos-browser/`. O login e os cookies que ficam entre uma sessão e outra são o **perfil persistente**, feito com `cdp::OpcoesNavegador::perfil`.

**Módulos reais (em `crates/zylos-browser/src/`):**

- `cdp.rs` — o navegador de verdade: abre o Chrome (ou conecta num já aberto), controla abas (`Navegador`, `Aba`, `Elemento`): navegar, ler HTML, avaliar JavaScript, clicar, digitar, teclas, captura PNG, cookies, rolar, árvore de acessibilidade.
- `snapshot.rs` — retrato compacto da árvore de acessibilidade com refs estáveis (`@eN`), para o agente ler a página sem gastar tokens demais.
- `gravador.rs` — rotina por demonstração (F35.9): a pessoa faz o fluxo uma vez no navegador, ele grava os passos e vira uma skill (`SKILL.md` + `passos.json`). Segredos nunca são gravados: o valor vem do cofre na hora de repetir.
- `rede.rs` — captura das chamadas de rede (CDP `Network.*`) durante a gravação (F56.1), para virarem conectores.
- `conector.rs` — site vira conector: as chamadas de API que o navegador fez viram uma ferramenta tipada que repete a ação **sem navegador**, e só é aceita depois de uma verificação explícita.
- `webmcp.rs` — conformidade WebMCP: registro de ferramentas por origem (vida de página), checagem de invocação e validação de polyfill seguro (sem `eval(`, `Function(`, `innerHTML =`).
- `webmcp_eval.rs` — suite de avaliação de conformidade WebMCP (`WebMcpEvaluator::run_eval_suite`) e gerador de polyfill seguro.
- `error.rs` — tipos de erro (`BrowserError`) e o alias `Result`.

**Integrações:** o gateway usa este crate para as ferramentas de navegador do agente; `zylos-egress` é usado para garantir que segredos não entram nas gravações.

---

## 2. Nível Senior — Arquitetura e Decisões

### 2.1 Por que CDP direto e sem dependência de WebDriver

O crate tem um cliente CDP próprio e pequeno, por WebSocket (`tokio-tungstenite`), em vez de Selenium/WebDriver ou do crate `headless_chrome`. Motivos: menos dependências, controle fino de eventos (rede, acessibilidade, bindings do gravador) e conversa direta com o Chrome que a pessoa já tem. A alternativa rejeitada (driver WebDriver gerado) arrastaria um protocolo inteiro e uma camada que não dá acesso fácil aos eventos que o gravador e o capturador de rede precisam.

### 2.2 Como o navegador é achado

O executável é o valor de `ZYLOS_CHROME`, ou o primeiro que existir entre os caminhos de costume (`cdp::candidatos`), ou o que estiver no `PATH`. Rodando como root, com `ZYLOS_CHROME_SEM_SANDBOX=1` ou com `CI=1`, o navegador sobe sem sandbox. A primeira abertura numa máquina fria pode passar de 20 s; o código espera a porta de depuração publicar e falha na hora se o processo sair antes.

### 2.3 Perfil e isolamento

- Perfil temporário (padrão): pasta temporária, apagada ao fechar.
- Perfil persistente: pasta pedida em `OpcoesNavegador::perfil`; login e cookies sobrevivem.
- Aba isolada (`Navegador::nova_aba_isolada`): contexto próprio, como uma janela anônima; cookies e armazenamento não se misturam e somem ao fechar.

### 2.4 Segurança na gravação (F35.9)

A rotina gravada nunca guarda segredo. Campo de senha ou valor que pareça chave, CPF ou cartão vira um passo com `segredo: "<nome>"` e sem valor; ao repetir, o valor vem do cofre (ou de `ZYLOS_SEGREDO_<NOME>`, na lógica dos conectores). O detector é o mesmo do `zylos-egress`. Conectores só nascem de chamadas XHR/Fetch que deram certo e devolveram JSON, e só são aceitos depois de verificação explícita (`conector::verificar` + `conector::aprovar`).

### 2.5 Trade-offs

| Aspecto | Escolhido | Alternativa rejeitada |
|---------|-----------|----------------------|
| Driver | Cliente CDP próprio por WebSocket | WebDriver/Selenium (camada extra sem os eventos necessários) |
| Navegador | Chrome/Chromium/Edge já instalado | Baixar binário próprio (pesado, manutenção) |
| Perfil | Pasta temporária ou pasta pedida | Impressão digital por agente (aposentada na F24, ninguém usava) |
| Reuso de rotina | Skill gravada + conector sem navegador | Repetir sempre com navegador aberto (mais lento e mais exposto) |

---

## 3. Nível Pleno — Operação e Configuração

### 3.1 Build e testes

```
cargo test -p zylos-browser
```

**Esperado:** `test result: ok.` sem falhas. (A lista exata de testes muda com o código; não há número fixo prometido em `fatos-codigo.md`.)

### 3.2 Variáveis de ambiente

| Variável | Para que serve |
|----------|----------------|
| `ZYLOS_CHROME` | Caminho do executável do navegador a usar |
| `ZYLOS_CHROME_SEM_SANDBOX` | `1` sobe o navegador sem sandbox (necessário em alguns Windows/Linux restritos) |
| `ZYLOS_SEGREDO_<NOME>` | Valor de segredo referenciado por um conector ou passos gravados |

### 3.3 API pública principal

```rust
use zylos_browser::cdp::{Navegador, OpcoesNavegador};

// Abrir navegador (perfil temporário) e navegar
let nav = Navegador::abrir(&OpcoesNavegador { perfil: None,.. }).await?;
let aba = nav.nova_aba().await?;
let url_final = aba.navegar("https://example.com").await?;
let titulo = aba.titulo().await?;

// Clicar e digitar (acha por seletor CSS ou texto visível)
let el = aba.localizar(/* seletor ou texto */).await?;
aba.digitar(&el, "texto", true).await?;
aba.tecla("Enter").await?;

// Captura PNG (base64) e retrato de acessibilidade
let png = aba.captura().await?;
let arvore = aba.arvore_acessibilidade().await?;

// Fechar
aba.fechar().await?;
```

O retrato é montado com `zylos_browser::snapshot::montar(arvore, &mut refs, &opcoes)`, e as refs (`@eN`) voltam para `aba.localizar_no(backend)`.

### 3.4 Checklist operacional

- [ ] Chrome, Chromium ou Edge instalado (ou `ZYLOS_CHROME` apontando para um)
- [ ] `cargo test -p zylos-browser` passando
- [ ] Gravação de rotina: conferir que `passos.json` não contém nenhum segredo
- [ ] Conector novo: só usar depois de `verificar` aprovado
- [ ] Abas fechadas depois do uso (o processo do navegador também fecha)

### 3.5 Troubleshooting

| Sintoma | Causa provável | Solução |
|---------|----------------|---------|
| Navegador não abre | Nenhum executável achado | Instalar Chrome/Chromium ou setar `ZYLOS_CHROME` |
| Abertura demora/falha | Máquina fria, antivírus | Tentar de novo; se necessário `ZYLOS_CHROME_SEM_SANDBOX=1` |
| Erro "polyfill contains forbidden pattern" | Script com `eval(` ou `Function(` | Remover o padrão; o validador não aceita |
| Conector repetindo errado | Verificação reprovada | Ver `conector::diferencas` entre forma esperada e obtida |
| Segredo faltando ao repetir | Cofre sem o nome esperado | Cadastrar o segredo no cofre pela rota `PUT /cofre/:nome` do gateway (não existe ainda um subcomando `cofre` na CLI) |

---

## 4. Nível Júnior — Execução Guiada

Cada passo abaixo diz o que fazer, o comando e o que se espera ver. O agente zylos também executa estes passos sem a pessoa, parando e pedindo ajuda quando algo sai diferente.

### 4.1 Verificar que compila

**O que fazer:** conferir que o crate compila.

```
cargo check -p zylos-browser
```

**Esperado:** `Finished` sem erro.

### 4.2 Rodar os testes

**O que fazer:** rodar a suite do crate.

```
cargo test -p zylos-browser
```

**Esperado:** `test result: ok.` Sem falhas. Se algum teste falhar, ler a mensagem do teste no terminal e corrigir o código correspondente em `crates/zylos-browser/src/`.

### 4.3 Verificar que há navegador instalado

**O que fazer:** conferir que existe um Chrome/Chromium/Edge na máquina.

No Windows (PowerShell), procure o executável nos caminhos de costume, ou defina:

```
$env:ZYLOS_CHROME = "C:\Program Files\Google\Chrome\Application\chrome.exe"
```

**Esperado:** o caminho existe. Se não existir nenhum navegador, instalar um antes de usar qualquer ferramenta de navegador do agente.

### 4.4 Abrir uma página e tirar uma captura (sanidade)

**O que fazer:** pedir ao agente (ou rodar um teste) uma navegação simples em `https://example.com` e uma captura. A chamada interna é `aba.navegar` seguida de `aba.captura`.

**Esperado:** a URL final volta igual à pedida, o título volta "Example Domain" (ou similar) e a captura é um PNG em base64 não vazio.

### 4.5 Gravar uma rotina e conferir que não vaza segredo

**O que fazer:** usar o gravador (`gravador::Gravador::comecar` na aba) fazendo o fluxo uma vez, depois `gravador::parar` e `gravador::escrever_skill` numa pasta.

**Esperado:** na pasta ficam `SKILL.md` (instruções em linguagem simples) e `passos.json`. Abrir `passos.json` e conferir: campos de senha aparecem com `segredo: "<nome>"` e sem valor.

### 4.6 Quando escalar (pedir ajuda)

- Teste falhando e não deu para entender a mensagem → parar e mostrar a mensagem completa a quem programa.
- Navegador não abre nem com `ZYLOS_CHROME` apontado → checar permissões do executável e antivírus; se persistir, escalar.
- Conector reprovado na verificação → não aprovar "na força"; revisar os parâmetros ou escalar.
- Qualquer suspeita de segredo gravado num arquivo → parar tudo, apagar o arquivo da skill e escalar.

---

## 5. Referências Cruzadas

- **Código fonte:** `crates/zylos-browser/src/` (`cdp.rs`, `gravador.rs`, `rede.rs`, `conector.rs`, `snapshot.rs`, `webmcp.rs`, `webmcp_eval.rs`, `error.rs`)
- **Módulos aposentados (F24):** `arquivo/modulos/zylos-browser/`
- **Segredos:** `crates/zylos-vault` (cofre) e `crates/zylos-egress` (detector de segredos usado na gravação)
- **Skills gravadas:** carregadas pelo `zylos-skills`; conversão de CLI em skill pelo `crates/zylos-cli-skill-gen`
- **Documentação geral:** `docs/CONCEITOS-DESENVOLVIMENTO-IA.md` e índice em `docs/INDICE.md` (`cargo xtask indice`)

Não existe ainda: runbook dedicado de fase para este crate em `runbooks/` além deste arquivo, e não há suíte de benchmarks neste crate (as benches de eventos ficam em `crates/zylos-live-comm/benches/event_bus.rs`).

## Ver também

- [Fase 4: Sandbox Isolation — Runbook Zylos-Next](fase4-sandbox-isolation.md)
- [Runbook: Conformidade WebMCP (`zylos-browser`)](webmcp-spec-compliance.md)
