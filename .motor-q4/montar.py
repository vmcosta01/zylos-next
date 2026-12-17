# Monta os pedidos (um JSON por pedido) para rodar.mjs.
# Uso: python montar.py CARTOES LAMQ QPHONE PEDIDOS
import json, os, sys, glob
cartoes, lamq, qphone, ped = sys.argv[1:5]
os.makedirs(ped, exist_ok=True)
PC = ("O PC alvo: Intel i5-13420H (8 núcleos), 23,7 GB de RAM DDR5 a 5200, SSD NVMe, RTX 3050 Laptop 6 GB, Windows 11. "
      "O objetivo do zylos (sistema em Rust) é rodar o Qwen4-35B-A3B (56,8 B de parâmetros no total, ~3 B ativos) a ~4 bits "
      "usando SSD + RAM + placa juntos sem travar o PC, e depois quantizar e MELHORAR o modelo nós mesmos.")
CARTAO = (PC + "\n\nAbaixo há cartões de variantes do Qwen4-35B-A3B no Hugging Face. Para CADA cartão devolva UMA linha JSON (sem texto fora delas) com: "
  '{"id":..., "tipo": "quant"|"finetune"|"destilado"|"lora"|"rascunho"|"motor"|"outro", "formato": "gguf"|"mlx"|"nvfp4"|"exl3"|"safetensors"|"outro", '
  '"bits_medios": número ou null, "tamanho_gb": tamanho do arquivo de ~4 bits (ou do principal) ou null, "metodo": "como foi quantizado/alterado, curto", '
  '"motor_alvo": "llama.cpp|ik_llama|basalt|strata|ninfer|mlx|vllm|outro", "hardware_alvo": "...", "qualidade_medida": "números de qualidade citados (KLD, PPL, benchmarks) ou null", '
  '"licenca": ..., "nota_para_nos": 0 a 3 (3 = muito útil para o objetivo acima), "por_que": "uma frase"}. '
  "Use só o que está no cartão; não invente números.")
CODIGO = (PC + "\n\nLeia este trecho de CÓDIGO (não confie só em README) do repositório {repo} — arquivo {arq}, parte {i} de {n}. "
  "Responda em português, até 450 palavras, em tópicos: (1) o que este código faz de verdade, citando funções/classes; "
  "(2) algoritmos de quantização, calibração, alocação de bits por peça, formato de arquivo, medida de qualidade (KL, holdout), velocidade; "
  "(3) o que roda só em CPU e o que pede GPU; (4) números concretos que aparecem; (5) o que o zylos deveria COPIAR (ideia, fórmula, protocolo) e o que NÃO serve, e por quê. "
  "Se for só infraestrutura sem interesse, diga em 2 linhas.")
n = 0
def grava(nome, modelo, maxtok, prompt, anexos):
    global n
    json.dump({"modelo": modelo, "max_tokens": maxtok, "prompt": prompt, "anexos": anexos},
              open(os.path.join(ped, nome + ".json"), "w", encoding="utf-8"), ensure_ascii=False)
    n += 1
cs = sorted(glob.glob(os.path.join(cartoes, "*.md")))
for k in range(0, len(cs), 5):
    grava(f"c{k//5:03d}", "z-ai/glm-5.3-flash", 3000, CARTAO, [{"arquivo": c} for c in cs[k:k+5]])
PEDACO = 24000
def codigo(repo, base, rel, idx):
    p = os.path.join(base, rel)
    if not os.path.exists(p): print("falta", p); return idx
    tam = len(open(p, encoding="utf-8", errors="replace").read())
    partes = max(1, -(-tam // PEDACO))
    for i in range(partes):
        modelo = "claude-opus-5-5" if idx % 2 == 0 else "claude-fable-5.2"
        grava(f"{repo}-{idx:03d}", modelo, 3000,
              CODIGO.format(repo=repo, arq=rel, i=i+1, n=partes),
              [{"arquivo": p, "inicio": i*PEDACO, "fim": (i+1)*PEDACO}])
        idx += 1
    return idx
LAMQ = ["README.md", "quantize.py", "accuracy_quant.py", "row_allocation.py", "rowgroup_alloc.py", "row_importance.py",
        "math_calibration.py", "text_kl.py", "token_kinds.py", "gguf_compiler.py", "lamq_export.py", "compiler.py",
        "compiler_arch.py", "fast_delta.py", "results/COMPILER.md", "results/COMPLETENESS.md", "drafter/pipeline.py",
        "opgraph/methods.py", "runtime_cuda/qwen4/model.py"]
QP = ["README.md", "AGENTS.md", "docs/PIPELINE.md", "docs/PREFILL.md", "docs/BENCHMARKS.md", "docs/EXPERIMENTS.md",
      "docs/HISTORY.md", "engine/ROADMAP.md", "quant/nvq_core.py", "quant/nvq_gptq.py", "quant/vq.py", "quant/nvq_tune.py",
      "quant/fq.py", "quant/nvq_convert.py", "quant/nvq_kernel.c", "pack/manifest.json", "gate/check.sh",
      "engine/nord/model.c", "engine/nord/forward.c", "engine/nord/pool.c", "engine/nord/quant.c", "engine/nord/draft.c", "engine/nord/nord.h"]
i = 0
for r in LAMQ: i = codigo("lookatmyquant", lamq, r, i)
i = 0
for r in QP: i = codigo("qwen4-phone", qphone, r, i)
print("pedidos:", n)
