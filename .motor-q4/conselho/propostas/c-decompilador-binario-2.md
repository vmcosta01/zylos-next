<!-- modelo: claude-sonnet-5-5 -->
# Decompilador binário no zylos — proposta (F81 integrada)

## 1. O que fazer

**Não comprar um decompilador pronto. Construir um em Rust, em 3 camadas, e usá-lo como ferramenta do nosso Qwen4-35B-A3B em 4 bits.**

1. **Camada determinística (sem LLM, <20 ms por função):** desmontar com Capstone, levantar para SSA (estilo rsleigh/NeverD), extrair o grafo de chamadas e as constantes. É o que o 81.1 vai conferir: o gabarito em Rust (LiteRT, Apache-2.0) roda a mesma entrada e aponta a primeira camada que diverge. Se o gabarito e o motor discordam, o erro é de conta, não de texto.
2. **Camada de candidatos:** gerar 5–20 candidatos por função (padrão Rethinking: top-5 tem 95,6% do token certo; seleção por execução chega a 86,3% pass@1). O rascunho especulativo (81.5) só vale se a aceitação passar de 5 pontos de queda — regra justa, não chute.
3. **Camada de verificação:** recompilar e executar cada candidato (parse → GCC → testes, padrão MCGD: 84–97% de re-executabilidade, >90% em ≤2 iterações). Só o que passa vira treino. Compilar sozinho não basta: MCGD mede 91–99% compilando e 0% de correção comportamental sem testes.

**O que o zylos faz diferente do resto:** o decompilador roda como processo isolado, sem compartilhar memória com o runtime do modelo (trava "um processo por vez" da RTX 3050, que já deu tela azul). O grafo de chamadas fica em SQLite fora da RAM (padrão CodeWiki). O pré-processamento (árvore de loops ALT, hints STL) reduz a carga sobre o modelo 4-bit.
## 2. De quem copiar (repositório/artigo, licença)

| Fonte | O que copiar | Licença |
|---|---|---|
| **LLM4Decompile** (arXiv 2403.05286v3, `albertan017/LLM4Decompile`) | Dois modos `-End` (binário→C direto) e `-Ref` (refina pseudocódigo do Ghidra); `-Ref` dá **+16,2%** sobre `-End` | Apache-2.0 (verificar no repo) |
| **MCGD** (arXiv 2604.23940v2) | Laço parse→GCC→testes, 84,1% vs 80,3% do LLM4Decompile | — |
| **Rethinking Neural Decompilation** (arXiv 2611.02788v1) | Seleção de candidatos por logits (negative perplexity, 73,3% pass@1) e por execução (86,3%) | — |
| **ALT4Decompile** (arXiv 2509.14646v2) | Árvore de loops alinhada ao C antes de gerar: 70,4% em Decompile-Eval, +10,6 p.p. | — |
| **Idioms** (arXiv 2502.04536v2) | Predizer tipos de usuário junto do código: 54,4% no ExeBench | — |
| **rsleigh** (v0.7.0, Rust) | Lifting 1:1, cache de instruções/SSA, limites de decode/traversal | — |
| **NeverD** (NeverSight, C++20, AGPL) | Lifting estrito: instrução sem lifter lança erro, nunca é pulada | AGPL-3.0 |
| **LiteRT** (google-ai-edge/litert, Apache 2.0) | Gabarito de referência em Rust (81.1), planejador de especialistas (81.4), regra de rascunho (81.5), busca de bits (81.6), arquivo atômico (81.8) | Apache 2.0 |

## 3. Número esperado e contra qual variante publicada

**Meta: bater o candidato prioritário `banyohavlusu23/Qwen4-35B-A3B-Fable-5-Coding-Distilled-GGUF` (Apache-2.0; LoRA BF16 rank 32, 1 época, atenção + GatedDeltaNet + especialista compartilhado, roteadores congelados; dados CC-BY-4.0; GGUF sem tabela Engram via `--ple`; KV q8_0; SEM benchmarks no cartão).**

Ele entra no top-5 da bancada, mas sem números publicados. Nossa meta: **re-executabilidade ≥ 86,3%** (padrão Rethinking, seleção por execução) e **≥ 93% pass@100** no HumanEval-Decompile, com **custo ≤ US$0,05/binário** (padrão MCGD) e **≤ 2 iterações** em >90% dos casos. Se o Fable-5 não publicar benchmark, o critério é: nosso modelo vence o dele em re-executabilidade medida no mesmo banco (Decompile-Bench, 2M de pares, eval pós-2025 contra vazamento).

**Como fazemos melhor que ele:** (a) nossos próprios traços via GhostCLI (Opus 5.5, Fable 5.2, Sonnet 5.5, GPT-6 Astra) — vários professores, não um; (b) português como portão (o dele é inglês); (c) mais tensores treinados (atenção + GatedDeltaNet + especialista compartilhado + roteadores, não só os 3 primeiros); (d) avaliação publicada (pass@1, pass@100, taxa de compilação, correção sob fuzzing).

## 4. Principal risco**O gargalo é seleção, não geração.** O modelo 4-bit gera candidatos bons, mas escolher o certo entre 5–20 é o problema (95,6% do token certo está no top-5, mas só 73,3% pass@1 por logits). Se a camada de verificação falhar (sem GCC, sem sandbox, sem fuzzing), o decompilador vira um gerador de texto bonito que compila — e o MCGD mostra que isso vale 0% de correção comportamental. Segundo risco: a tabela Engram (~20 B, ~10 GB a 4 bits) no SSD — se o cache de linhas quentes falhar, a leitura cai para 31–46 tokens/s e a conversa de 8 mil palavras leva 4,9 minutos.

## 5. Como provar na bancada (critério que falharia se o trabalho estivesse errado)

**Teste de paridade 81.1:** motor Rust vs gabarito LiteRT — mesma entrada, primeira camada divergente apontada. Se o gabarito e o motor discordam, o erro é de conta, não de texto. **Teste de conversa limpa 81.3:** mesma pergunta em duas conversas seguidas, sem fechar o programa — a segunda deve ser idêntica (se não for, sobrou estado da primeira). **Teste de re-executabilidade:** candidatos gerados → compilados → executados contra o binário original; reprova se pass@1 < 86,3% ou se a taxa de compilação for < 91% sem correção comportamental. **Teste de regressão:** 60 tarefas + 240 de regressão (padrão SelfForge); reprova se qualquer uma cair. **Teste de velocidade:** 20 perguntas repetidas, reprova se a queda de aceitação do rascunho passar de 5 pontos ou da variação normal (81.5).

## 6. O que roda em cada faixa de máquina
| Faixa | Configuração | O que roda |
|---|---|---|
| **A: 8 GB RAM, sem placa** | Qwen4 em 4 bits, tabela Engram no SSD, cache de linhas quentes | Modo `-End` (binário→C direto), sem Ghidra; seleção por logits (81.5); sem MTP. Velocidade: 31–46 tokens/s (CPU). |
| **B: 16 GB, sem placa ou placa pequena** | Qwen4 em 4 bits + Ghidra/RetDec | Modo `-Ref` (refina pseudocódigo); 2 views (Ghidra + RetDec); laço de 2 iterações. |
| **C: 24 GB + RTX 3050 6 GB (PC do usuário)** | Qwen4 em 4 bits, planejador 81.4 (folga 512 MB, especialistas na placa vs RAM), arquivo atômico 81.8 | Tudo: `-Ref` + MTP (aceitação 83%, 3,46 tokens/passo) + busca de bits 81.6 + verificação por execução. |
| **D: 32–64 GB, placa 12–24 GB** | Qwen4 em 4 bits + LoRA rank 64 (SelfForge) | Treino SDS/AES, destilação on-policy, geração de dados com múltiplos professores, avaliação completa (Decompile-Bench, 70k eval). |

**Regras de ouro:** saída do roteador nunca substitui passe de verificação explícito; saída deve ser probabilidade calibrada + bucket "não sei"; determinístico antes da GPU (leitura/parsing <20 ms + checagem estrutural com zero LLM).

---
*Fontes: LLM4Decompile (arXiv 2403.05286v3), Rethinking Neural Decompilation (arXiv 2611.02788v1), MCGD (arXiv 2604.23940v2), ALT4Decompile (arXiv 2509.14646v2), Idioms (arXiv 2502.04536v2), Decompile-Bench (arXiv 2505.12668v2), LiteRT (google-ai-edge/litert, Apache 2.0), qwen4-proprio-2026-12-19.md, relatorio-litert-repo-2026-12-23.md.*

— claude-sonnet-5-5 via GhostCLI · entrada 10557 / saída 2217 tokens
