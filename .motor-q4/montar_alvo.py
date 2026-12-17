# Pedidos dirigidos: lê só os arquivos escolhidos de um repositório, em pacotes de até 24 KB.
# Uso: python montar_alvo.py PASTA_REPO NOME_REPO "glob1,glob2" PASTA_PEDIDOS PREFIXO
import glob, json, os, sys
base, nome, globs, ped, pref = sys.argv[1:6]
os.makedirs(ped, exist_ok=True)
PC = ("O PC alvo: Intel i5-13420H (8 núcleos, AVX2, sem AVX-512), 23,7 GB de RAM DDR5 a 5200, SSD NVMe, RTX 3050 Laptop 6 GB (sm_86), Windows 11. "
      "Objetivo do zylos (sistema em Rust): rodar o Qwen4-35B-A3B (56,8 B no total, com tabela Engram de n-gramas de ~20 B que pode ficar no SSD, ~3 B ativos) "
      "a ~4 bits usando SSD + RAM + placa juntos sem travar o PC, com quantização própria melhor que as publicadas.")
P = (PC + "\n\nLeia este CÓDIGO de {nome} (pacote {i} de {n}). Responda em português, até 450 palavras: (1) o que faz de verdade, citando funções e arquivos; "
     "(2) como trata MoE, quantização, offload para disco/RAM, Engram/n-gramas, KV cache, rascunho/MTP, se tratar; (3) números concretos; "
     "(4) se suporta Qwen4/Qwen3.x e Windows/CUDA sm_86; (5) o que o zylos deve COPIAR (com a função de referência) e o que não serve.")
arqs = []
for g in globs.split(","):
    arqs += [p for p in glob.glob(os.path.join(base, g), recursive=True) if os.path.isfile(p)]
arqs = sorted(set(arqs))
LIM = 24000
pacotes, atual, tam = [], [], 0
for p in arqs:
    t = os.path.getsize(p)
    for ini in range(0, max(t, 1), LIM):
        pedaco = min(LIM, t - ini)
        if tam + pedaco > LIM and atual:
            pacotes.append(atual); atual, tam = [], 0
        atual.append({"arquivo": p, "inicio": ini, "fim": ini + LIM}); tam += pedaco
if atual: pacotes.append(atual)
for i, pk in enumerate(pacotes):
    m = "claude-opus-5-5" if i % 2 == 0 else "claude-fable-5.2"
    json.dump({"modelo": m, "max_tokens": 12000, "prompt": P.format(nome=nome, i=i + 1, n=len(pacotes)), "anexos": pk},
              open(os.path.join(ped, f"{pref}{i:03d}.json"), "w", encoding="utf-8"), ensure_ascii=False)
print(nome, len(arqs), "arquivos,", len(pacotes), "pedidos")
