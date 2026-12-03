# Auditoria da análise do CÓRTEX (v1)

**Alvo:** `analises/cortex-2026-12-01.md`, versão 1. **Auditor:** agente auditor contexto-zero, só leitura (juiz ≠ gerador). **Data:** 2026-12-02. **Veredito:** MUDANCAS-NECESSARIAS.

Registro fiel do relatório do auditor, condensado na forma (o conteúdo das alegações e das mudanças é o dele).

## Veredito por gate

| Gate | Veredito |
|---|---|
| G1. Números e símbolos citados do CÓRTEX | PASSA-COM-RESSALVAS (mais de 40 confirmadas, 5 erradas ou distorcidas) |
| G2. "Situação no zylos" | REPROVA (6 situações erradas ou incompletas) |
| G3. Aceites medíveis e com mordida | PASSA-COM-RESSALVAS |
| G4. Contas internas | PASSA-COM-RESSALVAS |

## Alegações refutadas

1. "135 hooks": conta todos os arquivos da pasta, inclusive `.bak`, `.OLD`, `.md`, `.log`, `.off` e `.jsonl`. Hooks reais: 57 `.mjs` que não são teste, mais 5 `.js`, mais 2 em subpasta (cerca de 64); 53 arquivos de teste.
2. C5, "imagem conta 4.000 tokens": são 4.000 caracteres em `caracteres_partes`; `tokens_estimados` divide por 4 (cerca de 1.000 tokens).
3. C6 e C9 citam `scripts/checar_simulados.sh`, que não existe (nome herdado do `PLANO-100.md`, desatualizado). O detector real é `examples/tests/regras.rs:77` (`sem_simulacao_escondida`) com `scripts/simulados_permitidos.txt`.
4. C6: o `verificar-gate.mjs` trava nos bloqueios 1, 2 e 3 e libera na 4ª tentativa (`if (n >= 3)`), não na 3ª.
5. C10: os pedidos da pessoa vão só para um handoff em disco (`compact-guard.mjs:112-136`); o que volta ao contexto é a constituição e as listas de arquivos lidos e editados (l.280-325).
6. C3: "43 de 53 freios" (módulos sem auditoria), não "verificações".
7. C19: processo morto reclama sempre; só o processo vivo com TTL vencido exige placa vazia (`gpu-trava.mjs:72-80`).
8. C22: 13 commits no total em 2026-09-03, todos como "Victor", inclusive os de cinco sessões.
9. Seção 6, item 2: a soma dá 4,5 a 7,5 dias, não 4 a 6.
10. "13 PRs abertos": eram 14 (#82 e #85 a #96); o #96 (sandbox nativo do SO) ficou fora e toca o C11.

## Situações no zylos erradas ou incompletas

- C17: a chave do cooldown do `zylos-sentinel` é `rule.name` (`alert_rules.rs:253, 262, 302`), estável por construção; a parte "contagens diferentes geram 1 aviso" já passa hoje. Só "monitor sem resposta" é novo.
- C10: `compactar_se_preciso` só troca `ResultadoFerramenta` (`lib.rs:1096-1110`); pedidos da pessoa nunca são compactados. O aceite "últimos 5 pedidos literais" já passa sem o item.
- C4: faltou citar `economia::encurtar_resultados_antigos` do PR #85 (F25.2) e dizer o que o item acrescenta.
- C3: `AdversarialPanel::deliberate` sem veredito já devolve `Crido`. **Defeito real não visto:** `apps/zylos-gateway/src/orchestrate_api.rs:178-195` monta todo veredito com `valid: true`, trata `ground` ausente como `"confirmed"` e `"refuted"` como `Crido` válido; `refute_count` fica 0 e `{"verdicts":[{}]}` sai verde.
- C2: `zylos-approval::politica::hash_equivalencia` já tem campo `alvo`, mas `hash_do_pedido` passa `alvo = Null`; F32.9 propõe hash de conteúdo para plugins. O porte deve partir daí.
- C9: a lista `simulados_permitidos.txt` já falha com "sobrou na lista"; só o `// SIMULADO:` no código não confere a issue (`regras.rs:94`).
- C8: `zylos-learn::Witness` com `ContentMatch` já faz a checagem; falta ligar no CI.
- Seção 4: várias linhas apontam para itens só propostos (F32.10 no plano do #94, time-travel no #85, rascunho), não para o que existe.

## Aceites que não medem ou não mordem

- C10 e C17 (parte 1) já passam sem a funcionalidade.
- C5 e C14 sem limiar.
- C1 omite o limite declarado pela fonte (não pega neutralização semântica, como `assert.ok(1)`).
- C12 usa Ollama, proibido no ambiente do Victor; usar o provedor falso.
- C15 e C21 usam gatilho por frase no texto, o que o C16 proíbe; conciliar.

## Mudanças obrigatórias

1. Reescrever as situações do C3, C10, C17, C4, C2, C8 e C9, incluindo o defeito de `orchestrate_api.rs:178-195`.
2. Substituir `scripts/checar_simulados.sh` pelo teste real `examples/tests/regras.rs`.
3. Corrigir os fatos refutados (hooks, tokens por imagem, 4ª tentativa, reinjeção no C10, freios, C19, C22, soma da seção 6, 14 PRs).
4. Refazer os aceites do C10 e do C17, dar limiar ao C5 e ao C14, trocar Ollama pelo provedor falso no C12, incluir no C1 o limite de neutralização semântica.
5. Resolver a contradição entre C15/C21 e C16.
6. Retirar da seção 8 a frase "cada situação no zylos foi conferida" e separar na seção 4 o que existe no `master` do que está proposto.
