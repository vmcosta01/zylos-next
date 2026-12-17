# Rodada 2: páginas da web e repositórios do GitHub. Uso: python montar2.py PASTA PEDIDOS
import json, os, sys, glob
base, ped = sys.argv[1:3]
os.makedirs(ped, exist_ok=True)
PC = ("O PC alvo: Intel i5-13420H (8 núcleos), 23,7 GB de RAM DDR5 a 5200, SSD NVMe, RTX 3050 Laptop 6 GB, Windows 11. "
      "Objetivo do zylos (sistema em Rust): rodar o Qwen4-35B-A3B (56,8 B no total, com tabela Engram de n-gramas e ~3 B ativos) "
      "a ~4 bits usando SSD + RAM + placa juntos sem travar o PC; fazer a NOSSA quantização melhor que todas as variações publicadas; "
      "recuperar qualidade com treino curto; rascunho rápido (DFlash2/MTP); um modelo de decisão; e uma ferramenta que abre e reescreve o arquivo do modelo.")
WEB = (PC + "\n\nLeia esta página ({fonte}). Responda em português, até 400 palavras, em tópicos: fatos concretos sobre o Qwen4-35B-A3B "
       "(arquitetura, Engram, tamanhos, quantizações, velocidades por hardware, qualidade medida com números), técnicas citadas, e o que o zylos "
       "deveria copiar ou evitar. Separe fato medido de opinião do autor. Se a página não tiver nada útil, diga em 1 linha.")
REPO = (PC + "\n\nRepositório {repo} (parte {i} de {n}: README, lista de arquivos e trechos de CÓDIGO). Responda em português, até 450 palavras: "
        "(1) o que o código faz de verdade (cite funções/arquivos), (2) técnica de quantização/offload/previsão de experts/rascunho, (3) números medidos e em que hardware, "
        "(4) licença, linguagem, se roda no Windows, (5) o que o zylos deve COPIAR e o que não serve. Não confie só no README.")
n = 0
def grava(nome, modelo, prompt, anexos):
    global n
    json.dump({"modelo": modelo, "max_tokens": 3000, "prompt": prompt, "anexos": anexos},
              open(os.path.join(ped, nome + ".json"), "w", encoding="utf-8"), ensure_ascii=False); n += 1
for k, w in enumerate(sorted(glob.glob(os.path.join(base, "web", "*.txt")))):
    fonte = open(w, encoding="utf-8").readline().strip()
    grava(f"w{k:03d}", "claude-sonnet-5-5", WEB.format(fonte=fonte), [{"arquivo": w, "inicio": 0, "fim": 40000}])
COD = (".rs", ".py", ".c", ".cpp", ".cc", ".cu", ".h", ".hpp", ".zig", ".go", ".ps1", ".sh", ".md", ".toml", ".json")
for k, d in enumerate(sorted(glob.glob(os.path.join(base, "repos", "*")))):
    repo = os.path.basename(d).replace("__", "/")
    arqs = []
    for raiz, dirs, fs in os.walk(d):
        dirs[:] = [x for x in dirs if not x.startswith(".") and x not in ("node_modules", "vendor", "third_party", "3rdparty", "ggml", "results", "logs")]
        for f in fs:
            p = os.path.join(raiz, f)
            if f.endswith(COD): arqs.append((os.path.getsize(p), p))
    lista = "\n".join(os.path.relpath(p, d) + f" {s}" for s, p in sorted(arqs, key=lambda x: x[1])[:400])
    li = os.path.join(d, "_lista.txt"); open(li, "w", encoding="utf-8").write(lista)
    leia = [p for s, p in arqs if os.path.basename(p).lower() == "readme.md" and os.path.dirname(p) == d]
    fontes = sorted([x for x in arqs if not x[1].endswith((".md", ".json", ".toml"))], reverse=True)[:6]
    blocos = [{"arquivo": li, "inicio": 0, "fim": 6000}] + [{"arquivo": p, "inicio": 0, "fim": 12000} for p in leia]
    grava(f"g{k:03d}a", "claude-opus-5-5" if k % 2 == 0 else "claude-fable-5.2", REPO.format(repo=repo, i=1, n=2), blocos)
    grava(f"g{k:03d}b", "claude-fable-5.2" if k % 2 == 0 else "claude-opus-5-5", REPO.format(repo=repo, i=2, n=2),
          [{"arquivo": p, "inicio": 0, "fim": 7000} for s, p in fontes[:4]])
print("pedidos:", n)
