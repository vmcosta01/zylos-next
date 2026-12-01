# HANDOFF F22 — Memória semântica local (ONNX)

> **Handoff parcial. A fase NÃO está concluída pelo AGENTS.md.** No [TRACKRECORD](../TRACKRECORD.md) as
> 8 de 9 tarefas estão ✅ (22.9 ⬜, modelo local rápido em CPU sem AVX-512, achado no #80) e os 2 aceites marcados, mas a auditoria #1
> ([evals/audits/f22-audit.md](../../evals/audits/f22-audit.md)) deu **CHANGES_REQUIRED** e falta a
> `f22-audit-v2.md`. Avisos abertos: 22.8 sem vigia de pasta, unidade do fatiamento (caracteres, não tokens)
> e licença não comercial do reordenador padrão (mantido por decisão do Victor; ver ADR-058).

**Data:** 2026-12-01 · **Base:** `master` em `69c6add` (revisto após o #80 em `82a7f56`) · **Plano:** [PLANO-100, F22](../PLANO-100.md)
· **Quadro:** [TASKS.md](../../TASKS.md) · **Memória:** [MEMORY.md](../../MEMORY.md)

## 1. Contexto Aprovado

- 22.1 a 22.8 ✅ no TRACKRECORD, pelo [#62](https://github.com/vmcosta01/zylos-next/pull/62) (merge `19ceadc`):
  embeddings locais em Rust (tract + tokenizers, e5-large padrão e e5-small), `sqlite-vec`, busca híbrida
  FTS5/BM25 + vetor com RRF e reordenador jina-v2, fatiamento 800/120, `memoria.buscar` no mesmo motor,
  avaliação de 200 perguntas, fontes no chat, reindexação incremental. Auditoria registrada por linha: testes
  e CI ("Rust: ok").
- Aceites marcados no TRACKRECORD:
  - **88,0% no top 5** em 200 perguntas no job `rag-modelo` do #62 (`64eabe2`); acerto@1 60%, MRR@10 0,712,
    2,5 s por consulta.
  - Aba Documentos sem 404 com coleções reais: gateway real em 2026-11-30 e E2E Chrome verdes.
- Auditoria #1 ([f22-audit.md](../../evals/audits/f22-audit.md), 2026-12-01): **CHANGES_REQUIRED**, sem crítico
  técnico; diz que os dois aceites batem. Avisos:
  - **A1:** a 22.8 está pela metade. O plano pede vigiar a pasta ligada no desktop (F19.B8), e não há vigia
    de arquivos.
  - **A2:** o fatiamento usa 800 **caracteres** (cerca de 200 tokens); o plano pede 400 a 800 tokens. O desvio
    não está registrado no TRACKRECORD.
  - **A3:** modelo, reordenador e pesos foram ajustados nas mesmas 200 perguntas do aceite; a margem é de
    6 perguntas (176 contra 170).
  - **A4:** o reordenador padrão (jina-v2) é CC-BY-NC-4.0; decisão do Victor em 2026-12-01: manter o jina-v2 como padrão enquanto o uso for pessoal; trocar por reordenador com licença comercial antes de qualquer uso comercial.
  - **A5:** as fontes no chat expandem o trecho, mas não abrem o documento.
  - **A6:** sem evidência nos 3 modos de autenticação.
- Decisão: padrão e5-large + jina-v2 ([ADR-058](../../DECISIONS.md)), que substitui em parte o ADR-051.

## 2. Artefatos Gerados

- `crates/zylos-rag/src/embeddings_onnx.rs`
- `crates/zylos-rag/tests/modelo_local.rs`, `busca.rs`, `reordenador.rs`, `avaliacao.rs`
- `evals/rag/` (25 documentos, 200 perguntas) e [evals/rag/RESULTADO.md](../../evals/rag/RESULTADO.md)
- Jobs `rag-modelo` (Linux) e `rag-windows` no CI
- [evals/audits/f22-audit.md](../../evals/audits/f22-audit.md) (auditoria #1)
- PR: [#62](https://github.com/vmcosta01/zylos-next/pull/62)

## 3. Blockers Conhecidos

- **22.8 sem vigia de pasta.** Implementar depende da pasta ligada do F19.B8, que ainda está 🟡.
- **Licença:** o jina-v2 é CC-BY-NC-4.0 (não comercial). Em 2026-12-01 o Victor decidiu mantê-lo enquanto o uso
  for pessoal; antes de qualquer uso comercial, trocar por reordenador com licença comercial (tarefa no TASKS).
- **Peso:** e5-large 562 MB + jina-v2 280 MB; ~0,4 s por par num núcleo. Versão leve:
  `ZYLOS_MODELO_EMBEDDINGS=e5-small` e `ZYLOS_REORDENADOR=nenhum`.
- **CI:** a avaliação completa não cabe no runner Windows (passou de 2 h); o job Windows roda só os testes do
  modelo real. No Linux, runners lentos já fizeram a avaliação passar de 66 min e a indexação não terminar em
  97 min (`18c3fc4`); o job grava `free -m` e `vmstat` para investigar. Causa não registrada.
- O Hugging Face é bloqueado no ambiente de nuvem.

## 4. Próximo Passo Esperado

1. **22.8:** implementar o vigia da pasta ligada, ou registrar no TRACKRECORD que essa parte depende do F19.B8
   e mudar o status da tarefa.
2. Registrar no TRACKRECORD a unidade do fatiamento (caracteres) e o desvio do plano.
3. Licença do reordenador: decidida (ADR-058); a troca antes de uso comercial está no TASKS.
4. Opcional, recomendado pela auditoria: medir num conjunto separado (por exemplo, 50 perguntas sobre outro
   corpus) para ver se o resultado generaliza.
5. **Dupla auditoria:** corrigir os achados da `f22-audit.md` e rodar a auditoria isolada
   `f22-audit-v2.md`. A fase só fecha com as duas **APPROVED** em `evals/audits/`, citadas neste handoff.
6. Quem depende desta fase: **19.B7** (pasta grande como coleção de documentos).

## 5. Perguntas Abertas

- A causa da indexação lenta no runner `18c3fc4` foi achada? O TRACKRECORD termina na instrumentação. [VERIFICAR]
