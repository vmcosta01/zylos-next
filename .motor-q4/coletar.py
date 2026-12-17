# Baixa o cartão (README) e a lista de arquivos de cada variante do Qwen4-35B-A3B no Hugging Face.
# Uso: python coletar.py variantes.txt PASTA_SAIDA
import json, os, sys, time, urllib.request, concurrent.futures as cf
ids = open(sys.argv[1]).read().split()
saida = sys.argv[2]
os.makedirs(saida, exist_ok=True)
def abrir(url):
    for t in range(6):
        try:
            return urllib.request.urlopen(url, timeout=60)
        except urllib.error.HTTPError as e:
            if e.code == 429: time.sleep(10 * (t + 1)); continue
            raise
    raise RuntimeError("429 repetido")
def pegar(i):
    dest = os.path.join(saida, i.replace("/", "__") + ".md")
    if os.path.exists(dest): return
    try:
        info = json.load(abrir(f"https://huggingface.co/api/models/{i}?blobs=true"))
        arqs = [(s["rfilename"], s.get("size")) for s in info.get("siblings", [])]
        try: leia = abrir(f"https://huggingface.co/{i}/raw/main/README.md").read().decode("utf-8", "replace")
        except Exception as e: leia = f"(sem README: {e})"
        cd = info.get("cardData") or {}
        lista = "\n".join(f"- {n} {round(s/1e9, 2) if s else ''} GB" for n, s in arqs if not n.startswith("."))[:3000]
        txt = (f"# {i}\ndownloads: {info.get('downloads')} criado: {info.get('createdAt','')[:10]} "
               f"licenca: {cd.get('license')} base: {cd.get('base_model')}\narquivos:\n{lista}\n\nREADME:\n{leia[:7000]}")
        open(dest, "w", encoding="utf-8").write(txt)
    except Exception as e:
        print("falhou", i, e)
with cf.ThreadPoolExecutor(3) as ex: list(ex.map(pegar, ids))
print("cartões:", len(os.listdir(saida)))
