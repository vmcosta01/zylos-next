# Baixa páginas públicas (url por linha) como texto puro, e clona repositórios do GitHub (depth 1).
# Uso: python coletar_web.py urls.txt repos.txt PASTA
import os, re, sys, subprocess, urllib.request, html
from html.parser import HTMLParser
urls, repos, base = sys.argv[1:4]
os.makedirs(os.path.join(base, "web"), exist_ok=True)
os.makedirs(os.path.join(base, "repos"), exist_ok=True)
class Texto(HTMLParser):
    def __init__(s): super().__init__(); s.partes = []; s.pula = 0
    def handle_starttag(s, t, a):
        if t in ("script", "style", "nav", "footer", "svg"): s.pula += 1
    def handle_endtag(s, t):
        if t in ("script", "style", "nav", "footer", "svg") and s.pula: s.pula -= 1
        if t in ("p", "div", "li", "tr", "h1", "h2", "h3", "br", "pre"): s.partes.append("\n")
    def handle_data(s, d):
        if not s.pula: s.partes.append(d)
for i, u in enumerate(l.strip() for l in open(urls) if l.strip()):
    dest = os.path.join(base, "web", f"w{i:03d}.txt")
    if os.path.exists(dest): continue
    alvo = u.replace("arxiv.org/abs/", "arxiv.org/html/") if "arxiv.org/abs/" in u else u
    try:
        req = urllib.request.Request(alvo, headers={"User-Agent": "Mozilla/5.0"})
        bruto = urllib.request.urlopen(req, timeout=60).read().decode("utf-8", "replace")
    except Exception as e:
        if alvo != u:
            try: bruto = urllib.request.urlopen(urllib.request.Request(u, headers={"User-Agent": "Mozilla/5.0"}), timeout=60).read().decode("utf-8", "replace")
            except Exception as e2: print("falhou", u, e2); continue
        else: print("falhou", u, e); continue
    if "<html" in bruto[:2000].lower():
        p = Texto(); p.feed(bruto); txt = "".join(p.partes)
    else: txt = bruto
    txt = re.sub(r"\n\s*\n+", "\n\n", html.unescape(txt))
    open(dest, "w", encoding="utf-8").write(f"FONTE: {u}\n\n{txt[:60000]}")
for r in (l.strip() for l in open(repos) if l.strip()):
    d = os.path.join(base, "repos", r.replace("/", "__"))
    if not os.path.exists(d):
        subprocess.run(["git", "clone", "-q", "--depth", "1", f"https://github.com/{r}", d])
print("ok")
