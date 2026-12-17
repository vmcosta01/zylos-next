<!-- modelo: claude-opus-5-5 -->
## 1) O que este código faz de verdade

- **`_render_chat(tok, messages, tools)`**: achata um chat em texto único. Tenta `tok.apply_chat_template`; em falha cai num template manual (`System:`/`User:`, `Call nome(args)`, `<tool_call>{json}`, `reasoning_content` → `Thought:`).
- **`_templated_docs_for_split(...)`**: fabrica documentos calibrados em 6 classes (`prose`, `code`, `tools`, `agentic`, `reasoning`, `multilingual`) a partir de `TEXT/*.json` (`{"docs":[...]}`), com split calib/eval e shuffle determinístico.
- **`TemplatedMix(TextMix)`**: tokeniza cada classe (tokens + `eos` colados num fluxo plano), faz cache em `TEXT/tok_templated_{tag}.pt` com `torch.save/load`, e expõe `self.weight = 1` por classe (gancho de peso, não usado no trecho).

## 2) Quantização, bits, KL, formato, velocidade: quase nada

Não há algoritmo de quantização, coleta de estatísticas de ativação, alocação de bits por tensor/expert, KL/holdout calculado, formato de pesos nem medição de speed. É **só preparação de dataset**. O aproveitável: split imune a vazamento e o princípio "template = distribuição de inferência".

## 3) CPU vs GPU

Tudo em Python puro/CPU; `torch` só como container de `torch.long`. Nenhum `.to(cuda)`, autocast, bf16 ou checagem de device. Nenhum tok/s.

## 4) Números concretos

`calib_frac=0.7`; filtro `len>30`; seeds **101** (calib)/202 (eval); `lim=120`/`48`; truncas 1600/1800/1200/1000/700 chars; `mid` cap 500/60/80; corte de código ≤24 linhas; `reasoning` com `%83`, `%59`, `%19`; saída falsa `"4 passed in 0.21s"`; 6 classes; pesos 1.

## 5) O que o zylos copia / não copia

**Copiar:**
- Protocolo 70/30 com semente fixa e **métrica por classe** (KL/perplexidade separada) — é assim que se detecta que `multilingual`/código degradaram.
- Cache de calibração tokenizada em disco (não retokenizar a cada experimento no i5-13420H).
- Template idêntico ao de inferência; o fallback manual só para debug.
- O gancho `self.weight` para up-weightar `code`/`tools` quando o alvo for agentic.
- Prompts sensíveis a roteamento (tool-call, CoT longo): num MoE A3B cada domínio acorda experts diferentes — calibrar só com prose deixa experts "frios" e mal quantizados.

**Não copiar:**
- Conteúdo sintético falso: paths hardcoded (`src/cache.py`, `src/alloc.py`), símbolos `fn_0..fn_22`, `4 passed in 0.21s`, aritmética `a*b-c` com `%` só para não repetir resposta. Injeta ruído e viesa o roteador.
- Fallback de template divergente → mismatch de distribuição.
- `lim` minúsculo (120 docs × 1600 chars): é smoke test, não calibração de 56,8 B.
- Cache sem hash de modelo/tokenizer (`_{tag}.pt`) → cache obsoleto; `torch.load` sem `weights_only=True`.
- Zero noção de MoE: sem histograma de ativação por expert, sem cobertura mínima por expert, sem chunking de sequência (fluxo plano + `eos` estoura os 23,7 GB de RAM).

Ou seja: infraestrutura de dados de calibração, não o quantizador.

— claude-opus-5-5 via GhostCLI · entrada 3502 / saída 3634 tokens
