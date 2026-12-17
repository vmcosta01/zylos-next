<!-- modelo: claude-opus-5-5 -->
## 1) O que o código faz de verdade

- `compiler.py` tem quatro funções: `measure` (mede cada item isolado em cada opção), `allocate` (DP de **mochila de múltipla escolha** sobre itens, minimizando KL somado sob preço-alvo), `uniform` (linha de base de largura fixa) e `shuffle` (mesmas larguras por papel, camadas embaralhadas — serve de controle estatístico).- Itens: 224 matrizes, 9 *buckets* de embedding amarrado ranqueados por frequência de token (256…16384 linhas) e K/V por camada em 2–16 bits. Opções: `tr2/tr3/tr4` (trellis), `lm4/lm5/lm6/lm8` (Lloyd–Max), `fp16`.
- `quantize.py --program plan --plan` executa o plano; `--gauges` e `--seeds` testam *rewrites* exatos; `analyze_compiler.py` só monta tabelas. Tudo em cima de incoerência (Hadamard randomizado) + LDLQ + **termo cruzado** (matrizes posteriores absorvem o erro das anteriores).
## 2) Métodos

- **Calibração:** KL contra o modelo original em **16 janelas de treino retidas de 512 tokens**, nunca o teste. Teste = WikiText-2, 64 janelas de 512 (algumas de 2048). Perplexidade só como报 de acompanhamento.
- **Preço:** bits armazenados + (bits de cache/token × contexto) + ops de decode × preço. *Ops de decode são **assumidas*** (1 peso=1, scalar=2, trellis=3), não medidas em kernel. Alvos: disk, laptop (batch 1/ctx 2048), server (32/16384), npu.
- **Aditividade:** KL por item **soma** — dentro de 4–10% da medida. É a hipótese central e é quase certa.
- **Redução de custo:** em Qwen3.5-4B, 4 camadas de amostra (spot layers) + razões de código **preveram 890 das 896 opções**; as razões são do código, não do modelo (tr2/tr3 = 3.99 vs 4.09).

## 3) CPU vs GPU

- CPU pura e barata: `allocate` (DP), Hadamard/LDLQ/Lloyd–Max, escolha de seeds.
- GPU obrigatória: `measure` e toda avaliação (2312 medições ≈ 50 L40S-minutos; Qwen: 6.9 H100-h, ~$33 + $18).
- **Pegadinha:** os planos pedem trellis e larguras mistas por linha de embedding que **não têm kernel**; o próprio README lista isso como pendência.

## 4) Números-chave

- Cada bit removido multiplica KL por **~3.9** (3.77–3.99) — taxa-distorção gaussiana.
- `v_proj` é o peso mais sensível (0.0016 vs 0.0002 de `o/q`); camada 31 custa 0.0123 vs ~0.002 nas camadas 14–21.- Embedding é o gargalo real: 44% dos bytes de um modelo 3-bit. No Qwen, mesmo bytes → KL 0.0050 vs 0.0979 (**12× menos KL**, +0.13% de perplexidade).- Largura por matriz dá só **3–5%** de ganho sobre o uniforme; trocar *layer* importa mais que trocar *papel* (shuffle piora 21%).

## 5) Para o zylos

**Copiar:** (a) o knapsack DP de bits por peça com preço = bytes + cache + ops — encaixa direto no tieramento SSD/RAM/VRAM; (b) **alocação por frequência** aplicada a *experts* (MoE tem ativação zipfiana: experts quentes em VRAM a 6–8 bits, frios no NVMe a 3 bits) e a buckets de embedding; (c) termo cruzado sequencial; (d) o **spot-layer trick** para economizar 95% da calibração — crítico num i5 de 8 núcleos; (e) a regra ~3.9×/bit para prever orçamento sem medir.

**Não serve:** gauges e seeds (ganho nulo, medido); as larguras específicas de SmolLM2/Qwen-4B; o preço de decode *assumido* (no seu caso NVMe é latência, não FLOPs — tem que medir); ausência de suporte a MoE/offload; e trellis no runtime sem kernel.

— claude-opus-5-5 via GhostCLI · entrada 5035 / saída 2412 tokens
