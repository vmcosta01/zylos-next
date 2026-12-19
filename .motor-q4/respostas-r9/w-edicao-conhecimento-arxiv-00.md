<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas concretas e números (só do material)

**Edição de conhecimento (weight surgery)**
- **r-ROME** ("Rebuilding ROME", arXiv 2403.07175v3): as "disabling edits" que faziam colapso imediato do modelo eram artefato de irregularidades de implementação; a versão estável elimina o colapso em edições sequenciais em larga escala e melhora generalização e localidade. Sem número reportado.- **MEMIT-Merge** (2502.07322v3): MEMIT cai a **~50% de edit success** em lotes com mesmo sujeito; MEMIT-Merge mantém **>90%**. Código em github.com/NUSTM/MEMIT-Merge.- **EMMET** (2403.14236v5): une ROME e MEMIT sob um objetivo único e faz **lotes de até 10.000 edições** com desempenho parecido com MEMIT.
- **AlphaEdit** (2410.02355v4): projeção no espaço nulo do conhecimento preservado; **+36,7% em média** em LLaMA3, GPT2-XL e GPT-J "com uma linha de código".
- **MO-IKE** (2608.25100v4, in-context, training-free): Llama-3.2 — edit success **85,0% → 92,0%**, paráfrase **77% → 79%**, retenção **+23,0%**.
- **Perplexingness/HierarchyData** (2406.17253v3): 99 pares hipo-hiperônimo; correlação negativa forte entre "perplexingness" e eficácia da edição; hiperônimos resistem mais.
- **CaKE+ / knowledge circuits** (2612.09775v1): edição centrada em FFN atualiza associações locais mas não garante acesso das vias de raciocínio multi-hop.
- **"Rethinking Sequential Locate-Then-Edit"** (2611.33692v1): métodos sequenciais colapsam "apenas algumas centenas de edições"; edição em lote suporta dezenas de milhares; o método batch-equivalente tem crescimento **invariante no tempo** da perturbação (vs. linear/logarítmico).

**Abliteration (o "decompilador" de pesos)**
- **Heretic 2.0 / seleção de regra** (2612.06691v1): no cap de KL dev = 0.01, 12 modelos 1.x removeram **0,9 a 73,1 pp** de recusa; DiM do 2.0 deixou **25,9 pp** menos recusa residual no Qwen2.5-32B e **19,0 pp** no 7B; re-export mudou **61,7 pp**. Avaliado em MMLU-Pro, GSM8K, IFEval, HumanEval, MBPP.
- **2611.17846v1**: remoção não ficou uniformemente mais difícil; modelos novos retiveram **–1 a +37 pp** de recusa (direcional) e **–26 a +34 pp** (ARA); I² 20–80%; 972 prompts, cap de KL de primeiro token.
- **2606.05396v1**: Qwen2.5-Coder — 14B recusa 100%, 7B 73% (PromSec)/5% (SafeCoder), 3B nunca; abliteration zera a recusa mantendo **validade sintática >93%**.
- **2603.22061v1**: baseline de contraste casado por tópico não produz direção funcional em nenhum peso/camada; o não-casado elimina recusa em seis camadas.
- **2607.17427v1**: em MoE (Gemma-4-26B-A4B, **Qwen3-30B-A3B**), abliteration aumenta otimismo **+12,2 pp / +7,4 pp** e muda a confiança em sinais opostos entre famílias; 21.600 decisões, 60 ações, 18 semanas.

## 2) O que funciona de verdade vs. o que falhou

Funciona: edição em lote (EMMET, MEMIT-Merge), projeção em espaço nulo e restrições de circuito (segundo seus papers). Falhou: edição sequencial ingênua (colapso, 2611.33692v1) e edição mesmo-sujeito (MEMIT ~50%). O estudo de reprodutibilidade do **AlphaEdit (2606.26783v2)** é o aviso mais útil: reproduz as métricas, mas encontrou divergência na métrica de fluência/consistência, a vantagem **não generaliza** para famílias novas, e a proteção **degrada com muitas edições** — é limitada, não incondicional. Também mediu BoolQ, HellaSwag e XSTest.

## 3) O que o zylos deveria copiar/combinar

1. **Pipeline batch-equivalente** (2611.33692v1 + EMMET): se seu decompilador reescreve o arquivo em vários passos, faça um passe loteado — é o que evita colapso acumulado.
2. **Restrição de espaço nulo + EVK-Align** (2410.02355v4 + 2602.01977v2): combine projeção nula com a checagem de drift em espaço de embedding; EVK mede dano que métricas de amostra não veem.
3. **Cap de KL como regra de seleção e de aceite** (2612.06691v1): seu rewrite só deve ser promovido se o KL de primeiro token ficar abaixo de um teto fixado antes — e a regra de seleção deve ser reportada, porque ela **inverte** comparações entre ferramentas.4. **Métrica de decisão fora do alvo**: use o desenho de 21.600 decisões (2607.17427v1) para provar que seu roteador/rewrite não mudou a disposição do modelo; o efeito de script/idioma (2610.29342v2) mostra que idioma pesa mais que a cirurgia.
5. **Cuidado com vazamento**: 2606.21876v2 perdeu **30–36 pp** de um split in-distribution para um limpo — aplique isso à sua avaliação de "decompilar binários".
6. Para o roteador: **MO-IKE** é training-free e black-box, encaixa sem mexer nos pesos do MoE.

## 4) Hype / não serve para este PC

- O material **não traz nada** sobre quantização ~4 bits, offload SSD+RAM+VRAM, MoE ativo/total, roteamento de experts, draft especulativo ou formato GGUF. Nenhuma cifra aqui serve para dimensionar seu i5-13420H/23,7 GB/6 GB de VRAM — isso precisa de outra fonte.
- Bloco de abliteration é o maior volume do corpus, mas **não melhora qualidade**: 2607.17427v1 mostra que o "ganho" é beta de regime, não alfa, e pode mudar confiança no sentido errado.
- **INSEP** (2611.28314v1) e **AMRA** (2608.18093v1, +2,16 e +14,70 pp) são defesas contra abliteration — irrelevantes para seu objetivo.
- **Steering cross-modal** (2610.36269v1) e vídeo (**FreeMask**, 2409.20500v1) não se aplicam.
- O corpus está **contaminado**: "Stellarator News" (9503001), GRB (astro-ph/9909026), álgebras de Fock, hom-Lie, Clifford, path algebras. Descarte no seu indexador.- Útil por fora: **2406.04710v2** argumenta que modelos de código são treinados só na faceta sintática — exatamente a limitação que um "decompilador de binários" encontra; a saída proposta são plataformas de observação de execução.

— claude-sonnet-5-5 via GhostCLI · entrada 10563 / saída 4219 tokens
