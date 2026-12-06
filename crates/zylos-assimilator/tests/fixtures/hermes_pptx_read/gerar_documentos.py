#!/usr/bin/env python3
"""Gera os arquivos .pptx de teste para a gravação do assimilador.

Cria três apresentações na pasta `documentos/`:
- apresentacao.pptx: 4 slides (título, bullets com acentos/emoji, tabela 2x3, caixa solta) e notas.
- vazia.pptx: apresentação sem slides.
- grupos.pptx: formas agrupadas e um slide sem título.

Requer python-pptx==1.0.2. Execução determinística (sem datas ou horas).
"""
import os

from pptx import Presentation
from pptx.util import Inches, Pt


def gerar_apresentacao(caminho: str) -> None:
    prs = Presentation()

    # Slide 1: Título
    layout_titulo = prs.slide_layouts[0]
    slide1 = prs.slides.add_slide(layout_titulo)
    slide1.shapes.title.text = "Apresentação de Teste"
    slide1.placeholders[1].text = "Subtítulo gerado pelo zylos"
    # Notas no slide 1
    slide1.notes_slide.notes_text_frame.text = "Notas do primeiro slide."

    # Slide 2: Bullets em 2 níveis com acentos e emoji
    layout_bullets = prs.slide_layouts[1]
    slide2 = prs.slides.add_slide(layout_bullets)
    slide2.shapes.title.text = "Lista de Itens"
    tf = slide2.placeholders[1].text_frame
    tf.clear()
    p1 = tf.paragraphs[0]
    p1.text = "Item principal com café ☕"
    p1.level = 0
    p2 = tf.add_paragraph()
    p2.text = "Subitem nível 1: ação concluída ✅"
    p2.level = 1
    p3 = tf.add_paragraph()
    p3.text = "Outro item raiz"
    p3.level = 0
    p4 = tf.add_paragraph()
    p4.text = "Subitem com coração ❤️"
    p4.level = 1

    # Slide 3: Tabela 2x3
    layout_em_branco = prs.slide_layouts[6]
    slide3 = prs.slides.add_slide(layout_em_branco)
    linhas, colunas = 2, 3
    tabela_shape = slide3.shapes.add_table(linhas, colunas, Inches(1), Inches(2), Inches(8), Inches(3))
    tabela = tabela_shape.table
    dados = [
        ["Nome", "Idade", "Cidade"],
        ["Ana", "30", "São Paulo"]
    ]
    for i, linha in enumerate(dados):
        for j, celula in enumerate(linha):
            tabela.cell(i, j).text = celula
    # Notas no slide 3
    slide3.notes_slide.notes_text_frame.text = "Tabela com dados fictícios."

    # Slide 4: Caixa de texto solta
    slide4 = prs.slides.add_slide(layout_em_branco)
    caixa = slide4.shapes.add_textbox(Inches(1), Inches(1), Inches(5), Inches(2))
    tf_caixa = caixa.text_frame
    tf_caixa.text = "Esta é uma caixa de texto solta, sem placeholder."

    prs.save(caminho)


def gerar_vazia(caminho: str) -> None:
    prs = Presentation()
    prs.save(caminho)


def gerar_grupos(caminho: str) -> None:
    prs = Presentation()
    layout_em_branco = prs.slide_layouts[6]

    # Slide 1: Formas agrupadas
    slide1 = prs.slides.add_slide(layout_em_branco)
    # Adiciona duas formas separadas
    f1 = slide1.shapes.add_textbox(Inches(1), Inches(1), Inches(2), Inches(1))
    f1.text_frame.text = "Forma A"
    f2 = slide1.shapes.add_textbox(Inches(3), Inches(1), Inches(2), Inches(1))
    f2.text_frame.text = "Forma B"
    # Agrupa as formas via manipulação direta do XML (python-pptx não tem API nativa para criar grupos)
    from pptx.oxml.ns import qn
    grp_sp = slide1.shapes._element.makeelement(qn('p:grpSp'), {})
    nv_grp = grp_sp.makeelement(qn('p:nvGrpSpPr'), {})
    c_nv_pr = nv_grp.makeelement(qn('p:cNvPr'), {'id': '99', 'name': 'Grupo 1'})
    nv_grp.append(c_nv_pr)
    nv_grp.append(nv_grp.makeelement(qn('p:cNvGrpSpPr'), {}))
    nv_grp.append(nv_grp.makeelement(qn('p:nvPr'), {}))
    grp_sp.append(nv_grp)
    grp_sp.append(grp_sp.makeelement(qn('p:grpSpPr'), {}))
    
    # Move as formas existentes para dentro do grupo
    sp1 = f1._element
    sp2 = f2._element
    slide1.shapes._element.remove(sp1)
    slide1.shapes._element.remove(sp2)
    grp_sp.append(sp1)
    grp_sp.append(sp2)
    slide1.shapes._element.append(grp_sp)

    # Slide 2: Sem título (usa layout em branco)
    slide2 = prs.slides.add_slide(layout_em_branco)
    caixa = slide2.shapes.add_textbox(Inches(1), Inches(3), Inches(4), Inches(1))
    caixa.text_frame.text = "Slide sem título definido."

    prs.save(caminho)


def gerar_bordas(caminho: str) -> None:
    """Casos fora do comum: caixa só com espaços (o original pula), quebra de linha (a:br vira
    \\v), parágrafo final vazio, grupo dentro de grupo, tabela com célula mesclada e célula de
    dois parágrafos, notas vazias ("" e não null) e título com & e <."""
    prs = Presentation()
    s = prs.slides.add_slide(prs.slide_layouts[6])
    s.shapes.add_textbox(Inches(1), Inches(1), Inches(3), Inches(1)).text_frame.text = "   "
    tf = s.shapes.add_textbox(Inches(1), Inches(2), Inches(3), Inches(1)).text_frame
    tf.text = "linha1"
    p = tf.add_paragraph()
    p.add_run().text = "a"
    p.add_line_break()
    p.add_run().text = "b"
    tf.add_paragraph()
    g = s.shapes.add_group_shape()
    g2 = g.shapes.add_group_shape()
    g2.shapes.add_textbox(Inches(1), Inches(3), Inches(1), Inches(1)).text_frame.text = " aninhado "
    tabela = s.shapes.add_table(2, 2, Inches(1), Inches(4), Inches(4), Inches(1)).table
    tabela.cell(0, 0).merge(tabela.cell(0, 1))
    tabela.cell(0, 0).text = "mesclada"
    tabela.cell(1, 0).text = "p1\np2"
    s.notes_slide.notes_text_frame.text = ""
    s2 = prs.slides.add_slide(prs.slide_layouts[1])
    s2.shapes.title.text = "Título & <especial>"
    prs.save(caminho)


def main():
    pasta = os.path.join(os.path.dirname(__file__), "documentos")
    os.makedirs(pasta, exist_ok=True)
    gerar_apresentacao(os.path.join(pasta, "apresentacao.pptx"))
    gerar_vazia(os.path.join(pasta, "vazia.pptx"))
    gerar_grupos(os.path.join(pasta, "grupos.pptx"))
    gerar_bordas(os.path.join(pasta, "bordas.pptx"))
    print("Documentos gerados com sucesso.")


if __name__ == "__main__":
    main()
