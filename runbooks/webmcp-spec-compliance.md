# Runbook: Conformidade WebMCP (`zylos-browser`)

**Sistema:** Zylos-Next — crate `zylos-browser`, módulo WebMCP
**Última Atualização:** 15 de dezembro de 2026
**Status Operacional:** ✅ testes do módulo `webmcp` e `webmcp_eval` no `cargo test -p zylos-browser`

---

## 1. Visão Geral

O zylos controla um navegador de verdade pelo Chrome DevTools Protocol (módulo `crates/zylos-browser/src/cdp.rs`). Quando um site registra ferramentas WebMCP, o zylos confere se esse registro segue a especificação antes de aceitar: escopo por página (a permissão some quando a página sai), bloqueio de origens maliciosas e rejeição de chamadas de outra origem. Também gera um polyfill seguro em JavaScript para registrar ferramentas, sem usar padrões perigosos como `eval()`, `Function()`, `innerHTML` ou `document.write`.

Este runbook explica como a própria pessoa (ou o agente zylos) confere que essa parte continua funcionando.

**Componentes**
- `crates/zylos-browser/src/webmcp.rs` — o verificador de conformidade (`WebMcpCompliance`) e o tipo de registro (`McpToolRegistration`).
- `crates/zylos-browser/src/webmcp_eval.rs` — o avaliador (`WebMcpEvaluator`), o relatório (`ComplianceReport`), o resultado por verificação (`ComplianceCheckResult`), a severidade (`CheckSeverity`) e o polyfill (`SecurePolyfill`).
- `crates/zylos-browser/src/error.rs` — erro `BrowserError::WebMcpViolation`, usado quando algo fere a especificação.
- `crates/zylos-browser/src/lib.rs` — reexporta tudo acima em `pub use`.

---

## 2. Nível Sênior

**Decisões de arquitetura**
- A conformidade vive em memória (`WebMcpCompliance`), sem banco: o estado vale só enquanto o navegador está aberto, o que casa com o escopo por página da especificação. O registro é uma lista de `McpToolRegistration` e as origens bloqueadas são um conjunto de nomes.
- Origem bloqueada é dupla: `block_origin` além de impedir novos registros, remove os que já existiam para aquela origem (faz `retain` na lista). Não dá para "desbloquear" e recuperar o estado antigo — precisa registrar de novo. Isso é intencional: bloquear é raro e deve valer.
- Chamada não registrada devolve `Ok(false)` (permitir por padrão não é o comportamento); origem bloqueada devolve `Err(WebMcpViolation)`. Essa diferença entre "não autorizado" e "proibido" é o que o eval suite confere.
- O polyfill seguro é validado por lista de padrões proibidos dentro de `validate_polyfill`: `eval(`, `Function(`, `new Function(`, `document.write(` e `innerHTML =`. A mesma lista é aplicada no código gerado e em código externo que a pessoa queira conferir.

**Alternativas descartadas**
- Guardar registros em SQLite: desnecessário, porque o escopo é por página e some ao descarregar. O que o zylos guarda em banco são outras coisas (canais, aprovações), não esta permissão volátil.
- Validar o polyfill com análise sintática completa de JavaScript: o zylos não embute um parser de JS; a defesa é a lista de padrões proibidos, suficiente e determinística.

**Limiar de aprovação**
- O relatório (`ComplianceReport`) traz `score_percent` (0,0 a 100,0) e o campo de aprovação geral, que exige acima de 95%. O eval suite roda um conjunto de verificações independentes cuja contagem e cujos nomes exatos ficam definidos dentro de `run_eval_suite` (o código anexado confirma as estruturas e os métodos, mas não os nomes de cada verificação); rode o suite e leia `report.results` para ver a lista real do seu build. Falha de severidade `Warning` ou `Info` costuma manter o conjunto aprovado; falha `Error` derruba.

---

## 3. Nível Pleno

**Compilar e testar**

| Comando | O que espera ver |
|---|---|
| `cargo build -p zylos-browser` | Compila sem erro. |
| `cargo test -p zylos-browser webmcp` | Todos os testes do módulo WebMCP passam (registro e checagem, origem bloqueada, limpeza de origem, validação de polyfill). |
| `cargo test -p zylos-browser` | Todo o crate passa, incluindo `webmcp_eval`. |

**API pública (reexportada em `crates/zylos-browser/src/lib.rs`)**

- `WebMcpEvaluator::new()` — avaliador novo com verificador limpo.
- `WebMcpEvaluator::run_eval_suite()` — roda o conjunto de verificações e devolve um `ComplianceReport` (campos: total, passadas, falhadas, `score_percent`, resultados, aprovação geral).
- `WebMcpEvaluator::generate_secure_polyfill(&[McpToolRegistration])` — devolve `SecurePolyfill` (código JS, nomes das ferramentas registradas, sinal de validado) ou erro.
- `WebMcpEvaluator::compliance()` e `compliance_mut()` — acesso ao `WebMcpCompliance` por baixo (registrar, checar, bloquear, limpar, contar, validar).
- `WebMcpCompliance::validate_polyfill(&str)` — aceita código seguro; rejeita com `BrowserError::WebMcpViolation` se achar padrão proibido.

**Severidades (`CheckSeverity`)**
- `Error`: fere a especificação; precisa corrigir.
- `Warning`: comportamento que merece olhar, mas não quebra.
- `Info`: observação.

**Variáveis de ambiente relacionadas (do navegador, não do WebMCP)**

| Variável | Efeito |
|---|---|
| `ZYLOS_CHROME` | Caminho do executável do navegador usado pelo módulo `cdp`. |
| `ZYLOS_CHROME_SEM_SANDBOX` | Valor `1` ou `true` desliga o sandbox do Chrome. |
| `ZYLOS_NAV_*` (`ZYLOS_NAV_SEM_AXE`, `ZYLOS_NAV_SAIDA` etc.) | Ajustes do fluxo de navegação; não afetam o WebMCP. |

**Checklist operacional**
- Rodar `cargo test -p zylos-browser webmcp` depois de qualquer mudança em `webmcp.rs` ou `webmcp_eval.rs`.
- Não adicionar padrão novo à lista de proibidos sem atualizar o teste `test_polyfill_validation`.
- Lembrar que `block_origin` apaga os registros da origem.

---

## 4. Nível Júnior (passo a passo para executar)

Cada passo diz o que fazer, o comando exato e o que se espera ver. Se um passo falhar, siga a seção 6 (Troubleshooting) antes de continuar.

**Passo 1 — Compilar o crate.**
Comando: `cargo build -p zylos-browser`
Entrada: repositório do zylos-next. Saída esperada: compilação concluída sem erro. Se der erro de compilação, alguém mudou o código; veja o Troubleshooting.

**Passo 2 — Rodar os testes do WebMCP.**
Comando: `cargo test -p zylos-browser webmcp`
Entrada: o crate compilado. Saída esperada: todos os testes com `ok` e nenhuma falha. Este é o portão principal: só siga adiante se passou.

**Passo 3 — Rodar o eval suite e conferir o relatório.**
O eval suite é uma função de Rust, não um comando de terminal. O zylos (ou quem programa) roda assim:

```rust
use zylos_browser::{WebMcpEvaluator, McpToolRegistration};

let mut avaliador = WebMcpEvaluator::new();
let relatorio = avaliador.run_eval_suite();
println!("Nota: {:.1}%", relatorio.score_percent);
println!("Passaram {} de {}", relatorio.passed, relatorio.total_checks);
for r in &relatorio.results {
    if!r.passed {
        eprintln!("[{:?}] {}: {}", r.severity, r.check_name, r.message);
    }
}
```
Entrada: nada (o avaliador cria os cenários sozinho). Saída esperada: nota acima de 95% e a aprovação geral verdadeira. Qualquer linha com severidade `Error` é defeito. A lista das verificações (nomes e contagem) é o que aparecer em `relatorio.results` neste build.

**Passo 4 — Gerar e conferir um polyfill seguro.**
```rust
let ferramentas = vec![McpToolRegistration {
    name: "browser.navigate".to_string(),
    origin: "https://app.example.com".to_string(),
    requires_gesture: false,
    allowed_patterns: vec!["*".to_string()],
}];
let polyfill = avaliador.generate_secure_polyfill(&ferramentas).unwrap();
assert!(polyfill.validated);
```
Entrada: a lista de ferramentas. Saída esperada: `validated` verdadeiro e nenhum padrão proibido dentro de `polyfill.code`.

**Passo 5 — Validar código JavaScript de fora (opcional).**
```rust
avaliador.compliance().validate_polyfill("const x = 1;")?; // aceito
```
Entrada: o texto do script. Saída esperada: `Ok(())` para código seguro; erro com a mensagem `Polyfill contains forbidden pattern: '<padrão>'` para código ruim.

**Passo 6 — Bloquear uma origem maliciosa (quando necessário).**
```rust
avaliador.compliance_mut().block_origin("https://evil.example.com");
```
Entrada: a origem a bloquear. Saída esperada: a partir daí, registro e invocação dessa origem devolvem erro `WebMcpViolation`, e os registros antigos dessa origem somem (`registration_count()` cai).

**Regra de escala:** se qualquer passo falhar e o Troubleshooting não resolver, pare o procedimento e registre o problema; não tente consertar o código sem entender a mudança que o causou. Como o uso é pessoal, a escalada é: anotar o sintoma, rodar de novo os comandos da seção 3 e, se persistir, deixar para corrigir com calma — não existe plantão nem equipe de resposta.

---

## 5. O que o eval suite confere

O `run_eval_suite` monta cenários e devolve um resultado por verificação, cada um com nome, severidade e mensagem. Os comportamentos esperados (conferidos pelos testes de `webmcp.rs` e pelas estruturas de `webmcp_eval.rs`) são estes:

| Comportamento esperado | Severidade típica | Como conferir |
|---|---|---|
| Um registro válido é aceito. | Error | `register_tool` retorna `Ok`. |
| Origem bloqueada rejeita registro e invocação. | Error | `register_tool` e `check_invocation` retornam erro para origem bloqueada. |
| `clear_origin()` remove os registros da origem e o contador cai. | Error | `registration_count()` reflete a limpeza. |
| Mesma origem passa; origem diferente é rejeitada. | Error | `check_invocation` devolve `Ok(false)` para origem diferente. |
| Código seguro aceito; `eval(`, `Function(`, `innerHTML =`, `document.write(`, `new Function(` rejeitados. | Error | `validate_polyfill` rejeita cada padrão da lista. |
| Ferramentas com e sem exigência de gesto registram. | Warning | `requires_gesture` não muda a aceitação do registro. |
| Registro duplicado não quebra o verificador. | Info | Segundo registro não derruba o estado. |
| Origem vazia não derruba nada. | Warning | Nenhum pânico ou erro inesperado. |

Os nomes exatos de cada verificação e a contagem total ficam em `report.results` na saída do `run_eval_suite` do seu build; este documento não fixa nomes que o código anexado não confirma.

---

## 6. Troubleshooting

| Sintoma | Causa provável | Ação |
|---|---|---|
| Nota abaixo de 95% | Verificação de segurança falhando | Ver se `validate_polyfill` rejeita os cinco padrões da lista; rodar `cargo test -p zylos-browser webmcp` e olhar o teste que falhou. |
| Polyfill rejeita ferramenta válida | Nome da ferramenta contém um padrão proibido por acaso | Trocar o nome da ferramenta. |
| Verificação de cross-origin falha | `check_invocation` devolvendo `true` para origem diferente da registrada | Conferir a comparação de origem em `WebMcpCompliance::check_invocation`. |
| Verificação de page-lifetime falha | `clear_origin` não removendo os registros | Conferir o `retain` e o `registration_count()`. |
| Verificação de duplicado falha | Comportamento mudou de idempotente para rejeitar duplicado | Decidir qual é o comportamento desejado e alinhar código e teste. |
| Erro `WebMcpViolation` numa operação normal | Origem acabou bloqueada antes | Conferir quem chamou `block_origin`; o bloqueio não é desfeito sozinho. |

---

## 7. Checklist de validação

- [ ] `cargo test -p zylos-browser webmcp` passa.
- [ ] Eval suite com nota acima de 95% e aprovação geral verdadeira.
- [ ] Polyfill gerado não contém `eval(`, `Function(`, `new Function(`, `document.write(` nem `innerHTML =`.
- [ ] Origem bloqueada rejeita registro e invocação.
- [ ] Invocação de origem diferente é rejeitada.
- [ ] `clear_origin` limpa os registros e o contador reflete isso.

---

## 8. Referências Cruzadas

- Código: `crates/zylos-browser/src/webmcp.rs`, `crates/zylos-browser/src/webmcp_eval.rs`, `crates/zylos-browser/src/error.rs`, `crates/zylos-browser/src/lib.rs`.
- Navegador por baixo: `crates/zylos-browser/src/cdp.rs`.
- Índice central de runbooks: `runbooks/README.md` (atualizar a tabela e as métricas quando este runbook mudar).
- Índice de documentos: `docs/INDICE.md` (atualizar com `cargo xtask indice`; checagem de links com `cargo xtask links`, também rodada por `cargo test -p xtask`).
- Manifesto de documentos do projeto: `docs/CONCEITOS-DESENVOLVIMENTO-IA.md`.
- Runbook correspondente em `runbooks/`: este arquivo (`runbooks/webmcp-spec-compliance.md`); se houver playbook pai ou workflow SOAR para a fase do navegador, linkar de volta (na dúvida, citar o caminho em crases sem link).

**Autoconferência:** três níveis presentes; cada passo tem entrada e saída; portão no passo 2 (testes) e no passo 3 (nota acima de 95%); comandos citados existem no projeto; `runbooks/README.md` atualizado na mesma sessão; nenhum dado pessoal ou de ambiente específico aparece no documento.

## Ver também

- [Runbook — zylos-browser (navegador real via CDP + WebMCP)](zylos-browser.md)
- [Runbook — zylos-mobile (Mobile MCP Server)](zylos-mobile.md)
