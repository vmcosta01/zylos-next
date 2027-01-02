# Fase 7A: Verificação de Provas (Proof Verification) — Runbook Zylos-Next

## Visão Geral

Este runbook descreve o sistema de verificação de provas do zylos-next, que vive no crate `crates/zylos-verification`. Ele é o que impede o agente de dizer "está pronto" sem mostrar que está pronto de verdade.

O que existe hoje no código (módulos de `crates/zylos-verification/src/`):

- `ground.rs` — o tipo `Ground`, com 3 níveis de certeza: `Crido` (só confiança), `Observado` (vi com meus olhos, saída de ferramenta ou arquivo) e `Confirmado` (validado por 2 fontes independentes ou pelo painel adversarial).
- `proof.rs` — `Proof` (uma afirmação verificável), `Evidence` (uma peça de evidência com fonte, nível de ground, data e dados brutos opcionais), `ProofStatus` (`Valid`, `Refuted`, `Pending`), composição e refutação de provas.
- `guardrail.rs` — detector de falso-sucesso em menos de 1 milissegundo, sem chamar modelo: saída vazia, texto de marcador ("TODO", "FIXME"), JSON truncado ou erro fingindo sucesso, ele rejeita.
- `judge.rs` — painel adversarial (`AdversarialPanel`): vários juízes dão veredictos e o painel consolida em um resultado único.
- `finding_validator.rs` — validação cruzada de descobertas com 3 ou mais oráculos independentes (ferramenta, humano, modelo, estatística, cruzamento) e ciclo de vida da descoberta.
- `goal_contract.rs` — contratos de meta com critérios de aceitação tipados (comando que precisa sair com código esperado, padrão de saída, arquivo que precisa existir), validação em três fases e versão com digest SHA-256.
- `rsi.rs` — protocolo de experimento reproduzível com fases travadas em ordem (hipótese → design → build → medir → analisar → decidir → registrar).
- `screenshot_verification.rs` — verificação de capturas de tela: magic bytes, integridade, dHash, comparação de pixels e detecção de texto marcador.
- `tot_reasoning.rs` — busca de raciocínio em árvore (ToT), que pode ser desligada por flag sem custo.
- `ground_adapter.rs` — conversão entre o `Ground` de 3 níveis e níveis superiores, sempre rebaixando em vez de exagerar certeza.

**O que não existe ainda:** o crate `zylos-proof` do documento antigo (ground de 5 níveis Assumed→Proven, cápsulas de evidência com honesty scoring e SANTA de 3 juízes) não está na lista de crates do repositório — não existe. Os benchmarks de `crates/zylos-verification/benches/verification.rs` são um marcador de lugar (não medem nada ainda). Não há rota HTTP no gateway para provas — o sistema é usado dentro do próprio código Rust. Não há arquivo `.runbook.yaml` publicado para esta fase — não existe ainda.

Este runbook é escrito para UMA pessoa que não programa e para o próprio agente zylos que executa o procedimento no PC dela.

## Nível Senior

### Decisões que o código tomou (e por quê)

1. **Ground de 3 níveis, não 5.** O enum `Ground` é `Crido = 0 < Observado = 1 < Confirmado = 2`. Subir de nível só é possível pelo método `promote()`, que recusa promoção para o mesmo nível ou para baixo — o sistema de tipos impede o agente de se autoelogiar.
2. **Rebaixamento seguro no adaptador.** `ground_adapter.rs` converte níveis altos para o menor dos 3 níveis no caminho de volta. Nunca superestima certeza.
3. **Guardrail puro e rápido.** `Guardrail::check(output, claimed_status)` é função pura, sem rede, sem modelo. Alvo: p95 abaixo de 1 ms.
4. **Composição de provas pega o mínimo.** `Proof::compose` faz a prova combinada herdar o MENOR ground das duas — o elo mais fraco manda.
5. **Refutação explícita.** `Proof::refute` registra contraprova; `ProofStatus::Refuted` é estado permanente na struct até nova verificação.
6. **Painel adversarial com veto opcional.** Em `PanelConfig`, se `veto_on_refute` for verdadeiro e qualquer juiz recusar, o consenso cai para `Crido`; caso contrário, precisa de `min_agreement` veredictos válidos para chegar a `Confirmado`.
7. **ToT com flag de bypass.** `tot_enabled()` é uma leitura atômica; desligada, o custo é zero.

### O que foi descartado

- "5 níveis de ground com Assumed→Proven" — não existe no código; o máximo é `Confirmado`.
- "SANTA com 3 juízes e cápsulas de evidência com trust level" — não existe; o equivalente real é o `AdversarialPanel` e o `CrossValidationEngine` de `finding_validator.rs`.
- "Honesty scoring de overclaiming" — não existe.
- "Rotas do gateway para verificação" — não existe ainda.

## Nível Pleno

### Construir e testar

Comando (rodar dentro da pasta do repositório):

```
cargo build -p zylos-verification
cargo test -p zylos-verification
```

Esperado: o build termina sem erro e os testes do crate passam. Os testes cobrem a ordenação de `Ground`, `meets`/`promote`/`demote`, ida e volta de serialização, o painel adversarial, o guardrail, o ciclo de vida de findings e o pipeline de screenshot.

### Variáveis de ambiente relevantes

- `ZYLOS_PROVA_VERIFICAR` — aparece na lista de variáveis `ZYLOS_*` do repositório. A sua semântica exata não está documentada nos fatos; consulte o código que a lê antes de depender dela.

Não há outras variáveis específicas deste crate nos fatos.

### Checklist operacional

- [ ] `cargo test -p zylos-verification` passa.
- [ ] Nenhuma afirmação nova entra no sistema sem `Ground::Observado` ou acima.
- [ ] O guardrail é chamado antes de aceitar qualquer saída de agente como "completa".
- [ ] Provas compostas herdam o ground do elo mais fraco (conferir no código que chamou `compose`).

### Problemas comuns

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| `ProofStatus::Pending` | Evidência com ground abaixo do reclamado na prova | Rebaixar o ground da prova ou coletar evidência melhor |
| `ProofStatus::Refuted` | Contraprova registrada | Investigar a contraprova antes de reusar a afirmação |
| Guardrail rejeita saída boa | Configuração muito agressiva (`GuardrailConfig`) | Ajustar limiares e registrar a exceção |
| Consenso do painel é `Crido` | Menos juízes válidos que `min_agreement`, ou veto disparado | Adicionar veredictos independentes |
| `LifecycleError` no finding | Transição de estado inválida | Seguir a ordem Draft → PendingValidation → Validado/Contestado/Refutado → Archived |

## Nível Júnior

Passo a passo para o agente zylos (ou para a pessoa, copiando os comandos no terminal do repositório):

1. **Entrada:** repositório na pasta certa. **Ação:** rodar `cargo build -p zylos-verification`. **Saída esperada:** compilação concluída sem erro.
2. **Entrada:** build OK. **Ação:** rodar `cargo test -p zylos-verification`. **Saída esperada:** todos os testes passam, com contagem de testes aprovados na última linha. **Gate:** se algum teste vermelho, PARAR e registrar qual teste falhou antes de seguir.
3. **Entrada:** testes verdes. **Ação:** se mudou código de verificação, rodar `cargo test -p xtask` para garantir que os links do índice continuam de pé. **Saída esperada:** testes do xtask passam.
4. **Entrada:** tudo verde. **Ação:** registrar no documento da fase que a verificação passou, com data (2026-12-15) e o comando rodado. **Saída:** registro na documentação da fase.

Regras de escalada (para o agente): se o guardrail rejeitar uma saída que parece correta, não reescreva a saída à mão — colete evidência de ground `Observado` (saída real do comando ou conteúdo real do arquivo) e monte a prova de novo. Se o painel adversarial não alcançar consenso, trate a afirmação como `Crido` e peça aprovação da pessoa.

Cuidados:

- Nunca aceite `Crido` como suficiente para uma ação externa.
- Nunca incremente o ground de uma prova sem evidência nova independente — o código já bloqueia, mas não tente contornar.
- Os benchmarks (`cargo bench -p zylos-verification`) existem como marcador e não medem nada real; não use o resultado deles como prova de desempenho.

## Referências Cruzadas

- Código: `crates/zylos-verification/src/lib.rs` (exports e módulos), `ground.rs`, `proof.rs`, `guardrail.rs`, `judge.rs`, `finding_validator.rs`, `goal_contract.rs`, `rsi.rs`, `screenshot_verification.rs`, `tot_reasoning.rs`, `ground_adapter.rs`.
- Benchmark (marcador de lugar): `crates/zylos-verification/benches/verification.rs`.
- Provas formais de regras de decisão em outro crate: `crates/zylos-provado` (inteiros e bool, especificações conferidas pelo job noturno).
- Ledger de evidências com assinatura: `crates/zylos-evidence-ledger` (log append-only, raiz de Merkle, Ed25519) — complemento persistente deste sistema.
- Verificador adversarial independente: `crates/zylos-independent-verifier` (valida só os outputs, sem histórico).
- Painel determinístico com votação por refutação: `crates/zylos-panel`.
- Formato de runbook YAML: `crates/zylos-documentos/src/runbook.rs` — o arquivo `.runbook.yaml` desta fase ainda não existe e deve seguir exatamente esse formato quando for criado.
- Playbook pai: não existe ainda um `playbooks/pop-*.md` apontado para este runbook nos fatos — a ligação não existe ainda.
- Workflow SOAR correspondente: não existe ainda.

## Ver também

- [POP — Verificação Independente do Livro de Evidências (Procedimento Operacional Padrão)](../playbooks/pop-evidencias-verificacao-independente.md)
