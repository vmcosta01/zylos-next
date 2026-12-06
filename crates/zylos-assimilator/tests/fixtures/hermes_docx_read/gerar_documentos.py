#!/usr/bin/env python3
"""Gera os documentos .docx de entrada da gravação de `docx_read.py` (Hermes).

Rodar só para refazer os documentos: `python3 gerar_documentos.py`. Os arquivos .docx ficam
versionados porque a gravação guarda os bytes deles (em base64) e o python-docx grava metadados
que podem variar. Determinístico: sem data atual no conteúdo.
"""
import os

from docx import Document
from docx.enum.text import WD_BREAK
from docx.shared import Pt, RGBColor
from docx.oxml.ns import qn


def criar_relatorio():
    doc = Document()

    # Título
    p = doc.add_paragraph("Relatório Anual 2025", style="Title")

    # Heading 1
    doc.add_paragraph("Introdução", style="Heading 1")
    doc.add_paragraph(
        "Este relatório traz ações, informações e coração ❤️ com emoji 🚀."
    )

    # Heading 2
    doc.add_paragraph("Detalhes", style="Heading 2")
    p = doc.add_paragraph()
    run_negrito = p.add_run("Texto em negrito ")
    run_negrito.bold = True
    run_italico = p.add_run("e texto em itálico.")
    run_italico.italic = True

    # Heading 3
    doc.add_paragraph("Subdetalhes", style="Heading 3")

    # Lista com marcadores
    doc.add_paragraph("Item A", style="List Bullet")
    doc.add_paragraph("Item B", style="List Bullet")
    doc.add_paragraph("Item C", style="List Bullet")

    # Lista numerada
    doc.add_paragraph("Primeiro", style="List Number")
    doc.add_paragraph("Segundo", style="List Number")
    doc.add_paragraph("Terceiro", style="List Number")

    # Tabela 3x3 com célula vazia
    tabela = doc.add_table(rows=3, cols=3)
    tabela.style = "Table Grid"
    dados = [
        ["Cabeçalho 1", "Cabeçalho 2", "Cabeçalho 3"],
        ["Linha 1 Col 1", "", "Linha 1 Col 3"],
        ["Linha 2 Col 1", "Linha 2 Col 2", "Linha 2 Col 3"],
    ]
    for i, linha in enumerate(dados):
        for j, texto in enumerate(linha):
            tabela.rows[i].cells[j].text = texto

    # Quebra de página
    p = doc.add_paragraph()
    run = p.add_run()
    run.add_break(WD_BREAK.PAGE)
    doc.add_paragraph("Página 2 após quebra.")

    doc.save(os.path.join("documentos", "relatorio.docx"))


def criar_vazio():
    doc = Document()
    # Adiciona um parágrafo vazio (sem texto) para garantir estrutura mínima válida
    doc.add_paragraph("")
    doc.save(os.path.join("documentos", "vazio.docx"))


def criar_estilos():
    doc = Document()

    # Estilo personalizado de parágrafo
    estilo_para = doc.styles.add_style("Meu Estilo Custom", 1)  # 1 = WD_STYLE_TYPE.PARAGRAPH
    estilo_para.font.name = "Courier New"
    estilo_para.font.size = Pt(14)
    estilo_para.font.color.rgb = RGBColor(0x8B, 0x45, 0x13)

    # Estilo personalizado de caractere
    estilo_char = doc.styles.add_style("Destaque Vermelho", 2)  # 2 = WD_STYLE_TYPE.CHARACTER
    estilo_char.font.color.rgb = RGBColor(0xFF, 0x00, 0x00)
    estilo_char.font.bold = True

    doc.add_paragraph("Parágrafo Normal", style="Normal")
    doc.add_paragraph("Parágrafo com Meu Estilo Custom", style="Meu Estilo Custom")
    doc.add_paragraph("Título do Documento", style="Title")

    p = doc.add_paragraph("Misto: ")
    r1 = p.add_run("padrão ")
    r2 = p.add_run("com Destaque Vermelho")
    r2.style = estilo_char

    tabela = doc.add_table(rows=2, cols=2)
    tabela.style = "Table Grid"
    tabela.cell(0, 0).text = "A"
    tabela.cell(0, 1).text = "B"
    tabela.cell(1, 0).text = "C"
    tabela.cell(1, 1).text = "D"

    doc.save(os.path.join("documentos", "estilos.docx"))

def criar_mesclas():
    """Casos fora do comum: cabeçalho com tabela, rodapé só na 1ª página, células mescladas
    (gridSpan e vMerge), célula com parágrafos vazios, tabela aninhada, campo (instrText),
    run inserido (w:ins, que o python-docx não conta) e duas seções."""
    from docx.oxml import OxmlElement

    doc = Document()
    sec = doc.sections[0]
    sec.header.paragraphs[0].text = 'Cabeçalho "principal"'
    t = sec.header.add_table(1, 2, width=Pt(300))
    t.cell(0, 0).text = "h1"
    t.cell(0, 1).text = "h\\2"
    sec.different_first_page_header_footer = True
    sec.first_page_footer.paragraphs[0].text = "Rodapé da primeira"
    doc.add_paragraph("Antes da tabela")
    tb = doc.add_table(rows=3, cols=3)
    tb.style = "Table Grid"
    tb.cell(0, 0).merge(tb.cell(0, 1))
    tb.cell(0, 0).text = "mesclada horizontal"
    tb.cell(1, 2).merge(tb.cell(2, 2))
    tb.cell(1, 2).text = "mesclada vertical"
    c = tb.cell(1, 0)
    c.text = ""
    c.add_paragraph("")
    c.add_paragraph("Depois de vazio", style="Heading 2")
    interna = tb.cell(2, 0).add_table(rows=1, cols=2)
    interna.cell(0, 0).text = "in1"
    tb.cell(2, 1).text = "x"
    p = doc.add_paragraph("Texto ")
    p.add_run("com campo")
    r = OxmlElement("w:r")
    instr = OxmlElement("w:instrText")
    instr.text = " PAGE "
    r.append(instr)
    p._p.append(r)
    ins = OxmlElement("w:ins")
    ins.set(qn("w:id"), "1")
    ins.set(qn("w:author"), "a")
    r = OxmlElement("w:r")
    t = OxmlElement("w:t")
    t.text = "INSERIDO"
    r.append(t)
    ins.append(r)
    p._p.append(ins)
    doc.add_section()
    doc.sections[1].header.is_linked_to_previous = False
    doc.sections[1].header.paragraphs[0].text = "Cabeçalho seção 2"
    doc.add_paragraph("Fim")
    doc.save(os.path.join("documentos", "mesclas.docx"))


if __name__ == "__main__":
    os.makedirs("documentos", exist_ok=True)
    criar_relatorio()
    criar_vazio()
    criar_estilos()
    criar_mesclas()
    print("Documentos gerados em documentos/")
