#!/usr/bin/env python3
"""Gera um site falso com texto principal conhecido, para medir extração de conteúdo.

Cada página mistura o texto principal com o que um site real tem em volta: menu, banner de
cookies, barra lateral, "leia também", comentários, anúncios e rodapé. O texto principal vai
também para `verdade/<pagina>.txt`, e as frases do entorno levam marcadores únicos
(`ENTORNO-...`) para medir quanto lixo vaza.

Uso: gerar_corpus.py <pasta> [páginas] [semente]
"""
import html
import random
import sys
from pathlib import Path

PALAVRAS = (
    "contrato cliente prazo entrega sistema dados servidor plano conta pagamento suporte "
    "equipe projeto relatorio cidade empresa produto mercado usuario acesso seguranca rede "
    "processo resultado custo tempo pedido nota fiscal estoque venda compra frete garantia "
    "atendimento cadastro senha arquivo pasta documento versao modelo teste erro ajuste "
    "configuracao painel grafico tabela coluna linha registro historico agenda reuniao meta"
).split()
LIGA = "de da do em para com por sobre entre sem ate quando porque mas e ou que".split()

TEMPLATES = ["blog", "docs", "noticia", "loja"]


def frase(r, n=None):
    n = n or r.randint(8, 18)
    p = []
    for i in range(n):
        p.append(r.choice(LIGA) if i % 3 == 2 else r.choice(PALAVRAS))
    s = " ".join(p)
    return s[0].upper() + s[1:] + "."


def paragrafo(r):
    return " ".join(frase(r) for _ in range(r.randint(3, 6)))


def entorno(r, tipo, i):
    return f"ENTORNO-{tipo}-{i} " + frase(r, 6)


def pagina(r, n, total):
    tpl = TEMPLATES[n % len(TEMPLATES)]
    titulo = frase(r, 5).rstrip(".")
    corpo_html, verdade = [], [titulo]
    for s in range(r.randint(2, 4)):
        sub = frase(r, 4).rstrip(".")
        corpo_html.append(f"<h2>{html.escape(sub)}</h2>")
        verdade.append(sub)
        for _ in range(r.randint(1, 3)):
            p = paragrafo(r)
            corpo_html.append(f"<p>{html.escape(p)}</p>")
            verdade.append(p)
        if tpl == "docs" and s == 0:
            itens = [frase(r, 5) for _ in range(3)]
            corpo_html.append("<ul>" + "".join(f"<li>{html.escape(x)}</li>" for x in itens) + "</ul>")
            verdade.extend(itens)
            codigo = "zylos executar --plano " + r.choice(PALAVRAS)
            corpo_html.append(f"<pre><code>{codigo}</code></pre>")
            verdade.append(codigo)
        if tpl == "loja" and s == 0:
            linhas = [(r.choice(PALAVRAS), r.randint(10, 999)) for _ in range(3)]
            corpo_html.append(
                "<table><tr><th>Item</th><th>Preço</th></tr>"
                + "".join(f"<tr><td>{a}</td><td>{b}</td></tr>" for a, b in linhas)
                + "</table>"
            )
            verdade.extend(f"{a} {b}" for a, b in linhas)
    ent = lambda t, k: html.escape(entorno(r, t, f"{n}-{k}"))
    menu = "".join(f"<li><a href='p{j:03d}.html'>{ent('menu', j)}</a></li>" for j in range(r.randint(5, 9)))
    lateral = "".join(f"<li><a href='p{(n + j) % total:03d}.html'>{ent('lateral', j)}</a></li>" for j in range(5))
    leia = "".join(f"<a href='p{(n + 7 * j) % total:03d}.html'>{ent('leia', j)}</a> " for j in range(4))
    comentarios = "".join(f"<div class='comentario'><b>{ent('autor', j)}</b><p>{ent('comentario', j)}</p></div>" for j in range(r.randint(0, 4)))
    principal = "\n".join(corpo_html)
    if tpl == "blog":
        miolo = f"<article><h1>{html.escape(titulo)}</h1><div class='meta'>{ent('meta', 0)}</div>{principal}</article><section class='comentarios'>{comentarios}</section>"
    elif tpl == "docs":
        miolo = f"<div class='docs'><aside class='toc'><ul>{lateral}</ul></aside><main><h1>{html.escape(titulo)}</h1>{principal}<div class='editar'>{ent('editar', 0)}</div></main></div>"
    elif tpl == "noticia":
        miolo = f"<div class='container'><div class='col-8'><h1>{html.escape(titulo)}</h1><div class='anuncio'>{ent('anuncio', 0)}</div>{principal}<div class='leia'>{leia}</div></div><div class='col-4'><ul>{lateral}</ul><div class='anuncio'>{ent('anuncio', 1)}</div></div></div>"
    else:
        miolo = f"<div id='produto'><h1>{html.escape(titulo)}</h1>{principal}</div><div class='recomendados'>{leia}</div><div class='avaliacoes'>{comentarios}</div>"
    doc = f"""<!doctype html><html lang="pt-BR"><head><meta charset="utf-8"><title>{html.escape(titulo)}</title></head>
<body><div class="cookies">{ent('cookies', 0)} <button>Aceitar</button></div>
<header><nav><ul>{menu}</ul></nav></header>
{miolo}
<footer><p>{ent('rodape', 0)}</p><p>{ent('rodape', 1)}</p></footer></body></html>"""
    return doc, "\n".join(verdade)


def main():
    pasta = Path(sys.argv[1])
    total = int(sys.argv[2]) if len(sys.argv) > 2 else 60
    r = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 42)
    (pasta / "site").mkdir(parents=True, exist_ok=True)
    (pasta / "verdade").mkdir(parents=True, exist_ok=True)
    links = []
    for n in range(total):
        doc, verdade = pagina(r, n, total)
        (pasta / "site" / f"p{n:03d}.html").write_text(doc, encoding="utf-8")
        (pasta / "verdade" / f"p{n:03d}.txt").write_text(verdade, encoding="utf-8")
        links.append(f"<li><a href='p{n:03d}.html'>Página {n}</a></li>")
    (pasta / "site" / "index.html").write_text(
        "<!doctype html><html><head><meta charset='utf-8'><title>Índice</title></head><body><ul>"
        + "".join(links) + "</ul></body></html>",
        encoding="utf-8",
    )
    print(f"{total} páginas em {pasta}")


if __name__ == "__main__":
    main()
