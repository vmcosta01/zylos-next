# HANDOFF F28 — Provedores locais e integrações abertas

> **Handoff parcial.** A fase não está fechada no [TRACKRECORD](../TRACKRECORD.md): **F28A** (28.1 a 28.6)
> ✅; **F28B** (28.7 `http.requisitar`, 28.8 importar OpenAPI, 28.9 Composio, 28.10 testar integração) ⬜.
> Aceites: 1 de 3 marcado.

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F28](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

- 28.1 a 28.6 ✅ no [#57](https://github.com/vmcosta01/zylos-next/pull/57). Auditoria registrada: build, clippy
  `-D warnings`, 544 testes, execução real de gateway e CLI (2026-11-29) contra um servidor que imita o Ollama
  sem ferramentas.
  - 28.1 chave opcional (pedido sem `Authorization`); 28.2 `http://` na rede interna só com
    `rede_interna = true` ([ADR-057](../../DECISIONS.md)); 28.3 capacidades do modelo e sondagem;
    28.4 ferramentas por texto; 28.5 descoberta (`GET /provedores/descobrir`, sem mDNS); 28.6 fichas de fábrica.
- Aceite marcado: modelo sem tool calling usa `matematica.*` em 8 de 10 — exemplo 09 pela GhostCLI no PC do
  Victor (2026-11-30, `4309d66`): GLM-5.3-Flash 10/10, DeepSeek-V4.1-Flash 8/10 por texto.
- Não há relatório de fase em `evals/audits/` para o F28.

## 2. Artefatos Gerados

- `crates/zylos-pensar/src/provedores.rs`, `descoberta.rs`
- `crates/zylos-agente/src/ferramentas_texto.rs`
- `zylos-cli provedores descobrir --rede --adicionar`
- `docs/provedores-locais.md`
- PR: [#57](https://github.com/vmcosta01/zylos-next/pull/57)

## 3. Blockers Conhecidos

- **F28B não começou.** O que ele usa da F14 (o egress, 14.3; o 28.9 também depende da aprovação da F15, ainda aberta) está no `master` desde o merge do #64, mas a F14 segue aberta (14.8 🟡, sem `f14-audit.md`/`f14-audit-v2.md`); começar o 28B antes de a F14 fechar é decisão do Victor.
- **Aceite "Ollama em outro PC da rede sem chave, pelo assistente":** auditado só com servidor que imita o
  Ollama; falta um Ollama real no PC do Victor (registro do Ollama e Hugging Face bloqueados na nuvem).
- **Aceite 8/10:** falta repetir com um modelo local pequeno no Ollama.
- **Aceite "API sem MCP vira ferramenta via OpenAPI":** depende do 28.8.

## 4. Próximo Passo Esperado

1. PR `feat/http-e-openapi` (28.7, 28.8, 28.10): `http.requisitar` com segredos `{{cofre:NOME}}` substituídos
   depois do egress, SSRF como `web.ler`, GET = `Rede` e o resto `EscritaExterna`; importar OpenAPI 3.x com
   seleção de operações; botão "testar".
2. PR `feat/composio` (28.9).
3. Com o Victor: Ollama real em outro PC da rede pelo assistente, e o 8/10 com modelo local pequeno.
4. **Dupla auditoria:** rodar a auditoria adversarial `f28-audit.md` e, depois das correções, a isolada
   `f28-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.

## 5. Perguntas Abertas

- Qual modelo local pequeno usar no benchmark 8/10 com o Ollama? (decisão do Victor)
- Ollama e LM Studio estão proibidos no PC do Victor pelas regras globais dele (causa de BSOD); o aceite do
  Ollama real precisa rodar em outro PC da rede ou ser trocado. [VERIFICAR com o Victor]
