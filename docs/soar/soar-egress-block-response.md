# SOAR: Egress Block Response

**Atualizado em:** 2026-12-15
**Trigger:** O verificador de egress encontra PII, segredo ou dado sensível num texto ou argumento que vai sair da máquina
**Severity:** High (potencial vazamento de dados)
**Auto-Remediation:** Partial (bloqueia o envio, mostra a versão redigida; não remove o dado da fonte)

## Detection

A detecção vive no crate `crates/zylos-egress`. Dois caminhos concretos no código:

1. **Laço do agente:** antes de uma chamada de ferramenta sair da máquina, o laço chama
`zylos_egress::varredura::varrer`, que percorre os argumentos JSON (ou só os campos
pedidos) e devolve o **tipo** e o **caminho JSON** de cada achado (`$.texto`,
`$.anexos[0].nome`), nunca o texto puro. Segredos conhecidos (cofre, chaves de
provedor, tokens) entram só como SHA-256 com tamanho (`varredura::Segredos`).
2. **Checker de texto:** `zylos_egress::EgressChecker::check` verifica um texto e devolve
`EgressCheckResult { passed, findings, redacted_text, blocked_categories }`, com
 categorias como `email`, `brazilian_tax_id`, `credit_card`, `secret` (ver
`crates/zylos-egress/src/schema.rs`).

Não existe ainda rota HTTP no gateway para checagem manual de egress (a documentação do
crate menciona `/api/v1/egress/check`, mas essa rota não aparece na lista de rotas do
gateway). O disparo hoje é dentro do processo, não por API.

Sinais de bloqueio:

- A execução para no ponto em que a ferramenta precisa de aprovação humana (o laço do
agente para e pede aprovação quando algo é barrado).
- No rastro da execução ficam os achados com tipo e caminho JSON, sem o valor.
- `varredura::Segredos::nomes_em` devolve os **nomes** dos segredos que aparecem no texto
(a chave no cofre, a variável de ambiente) — informação que diz qual segredo revogar,
sem expor o valor.

## Containment

1. **Não enviar.** O texto ou os argumentos com achado bloqueável não saem da máquina.
Nada de reenviar "para ver se passa".
2. **Registrar.** O crate `crates/zylos-audit-log` registra ações externas com hash dos
argumentos (rastreabilidade sem expor o dado). Não existe ainda tabela SQL pública
nomeada para egress; use o que o audit-log já grava.
3. **Recibo de saída.** Antes de qualquer byte sair, `zylos_egress::recibo::antes_de_enviar`
grava o recibo encadeado. Destino sensível sem consentimento → `Bloqueio::SemConsentimento`
e nada gravado nem enviado. Livro indisponível (cadeia adulterada) → `LivroIndisponivel`:
destino sensível fica sem envio até a pessoa olhar.
4. **Versão redigida.** O resultado do checker traz `redacted_text` com os trechos
sensíveis trocados; a pessoa pode escolher enviar essa versão.

## Investigation

Quem investiga é a própria pessoa (donas do sistema) com ajuda do agente:

1. **É falso positivo?** Olhe o `category` e a `confidence` do finding (acima de 0.9 =
confiança alta, abaixo de 0.7 = baixa). Pergunte: esse dado é mesmo sensível? O
contexto justifica (por exemplo, um e-mail que a tarefa precisa usar)?
2. **Falso positivo recorrente:** siga o POP em [pop-egress-false-positive.md](../../playbooks/pop-egress-false-positive.md)
e ajuste a regra ou o pattern.
3. **Verdadeiro positivo:** veja se o bot foi instruído a incluir dado sensível sem
precisar. Para segredo conhecido vazado, o nome vindo de `Segredos::nomes_em` diz
qual chave do cofre ou token revogar. Depois de revogar, troque o valor no cofre.

## Remediation

### Automática

- Mensagem bloqueada na origem pelo checker/varredura.
- `redacted_text` oferecido à pessoa para envio no lugar do original.
- Tentativa bloqueada fica registrada no audit-log com hash dos argumentos.

### Manual (se o padrão se repete)

1. Revisar as instruções do bot para não pedir PII desnecessário.
2. Regras customizadas: `EgressRule { id, name, pattern, category, blocks, enabled }`
existem no schema do crate, mas não existe ainda rota HTTP para criá-las
(`/api/v1/egress/rules` não está na lista de rotas do gateway). Hoje a regra entra
via código (`EgressChecker::with_custom_rules`).
3. Refinar padrão para reduzir falso positivo sem abrir mão de bloquear `secret`
(categoria com tolerância zero).

## Recovery

1. A pessoa edita a mensagem tirando ou substituindo o dado sensível.
2. Nova verificação passa (`passed: true`) e o envio segue.
3. Se optou pela versão redigida, o sistema envia o `redacted_text`.
4. Se o bloqueio veio de falta de consentimento no recibo (`Consentimento::Nenhum` num
destino sensível), o passo de recuperação é registrar o consentimento para aquele
destino antes de tentar de novo.

## Post-Incident

| Item | Ação |
|------|------|
| Documentação | Atualizar `rb-zylos-egress.md` se aparecer causa raiz nova |
| Rules | Ajustar categorias bloqueantes ou regras customizadas (via código, hoje) |
| Instruções do bot | Corrigir o que levou o bot a incluir PII na saída |
| Analytics | O crate `crates/zylos-analytics` coleta eventos de execução; não existe ainda métrica dedicada de egress (`egress_block_rate`) — registrar como melhoria |
| Alerta | Não existe ainda alerta automático por taxa de bloqueio; a pessoa acompanha pelos eventos registrados |

## Bound POPs

- [pop-egress-false-positive.md](../../playbooks/pop-egress-false-positive.md) — quando o bloqueio é falso positivo

## Bound Runbooks

- [rb-zylos-egress.md](../../runbooks/rb-zylos-egress.md) — troubleshooting e ajustes do egress

## Metrics

| Métrica | Target | Observação |
|---------|--------|------------|
| Taxa de bloqueio (24h) | <5% | Não existe ainda coleta dedicada; ver eventos em `crates/zylos-analytics` |
| Taxa de falso positivo | <2% | Levantada na investigação da pessoa |
| Tempo até a pessoa resolver (editar e reenviar) | <2 min | Meta de uso, sem medição automática |
| Envio de versão redigida | >50% dos bloqueios | Se cair, as instruções do bot provavelmente pedem PII demais |
| Bloqueios da categoria `secret` | 0 tolerância | Qualquer ocorrência: revogar o segredo nomeado e trocar no cofre |

## Código relevante

- `crates/zylos-egress/src/checker.rs` — `EgressChecker::check`, patterns de PII/secrets, validação Luhn/CPF/CNPJ
- `crates/zylos-egress/src/schema.rs` — `SensitiveCategory`, `SensitiveFinding`, `EgressCheckResult`, `EgressRule`
- `crates/zylos-egress/src/varredura.rs` — `varrer`, `Segredos` (hash + nome do segredo), `senhas`, `mascarar`
- `crates/zylos-egress/src/recibo.rs` — `antes_de_enviar`, `Consentimento`, `LivroArquivo`, cadeia de recibos
- `crates/zylos-egress/src/mascara.rs` — máscara `[[CPF_1]]` antes do provedor, desmascarar só na máquina
- `crates/zylos-audit-log` — registro de ações com hash de argumentos

## Ver também

- [PB-002: Gerenciamento de Regras de Egress](../../playbooks/pb-egress-rules-management.md)
