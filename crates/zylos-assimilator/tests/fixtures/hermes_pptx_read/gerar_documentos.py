#!/usr/bin/env python3
"""Gera os arquivos .pptx de teste para a gravação do assimilador.

Cria as apresentações na pasta `documentos/`:
- apresentacao.pptx: 4 slides (título, bullets com acentos/emoji, tabela 2x3, caixa solta) e notas.
- vazia.pptx: apresentação sem slides.
- grupos.pptx: formas agrupadas e um slide sem título.
- bordas.pptx: espaços, quebras, grupos aninhados, célula mesclada e notas vazias.
- imagens.pptx: PNG, JPEG, GIF, BMP, TIFF, WMF e EMF; imagem repetida, em grupo, ligada de fora,
  sem arquivo, em placeholder, vídeo e dentro de mc:AlternateContent.
- graficos.pptx: um gráfico de cada tipo, categorias em níveis, pontos vazios e dois tipos juntos.
- imagem-ilegivel.pptx e grafico-3d.pptx: o python-pptx não lê, e o original falha no arquivo todo.

Requer python-pptx==1.0.2. Execução determinística (sem datas ou horas).
"""
import copy
import io
import os
import struct
import sys

from lxml import etree
from PIL import Image
from pptx import Presentation
from pptx.chart.data import BubbleChartData, CategoryChartData, XyChartData
from pptx.enum.chart import XL_CHART_TYPE as XL
from pptx.opc.constants import RELATIONSHIP_TYPE as RT
from pptx.opc.package import Part
from pptx.opc.packuri import PackURI
from pptx.oxml.ns import qn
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


def _figura(formato: str, cor: str = "red") -> io.BytesIO:
    arq = io.BytesIO()
    Image.new("RGB", (4, 3), cor).save(arq, formato)
    arq.seek(0)
    return arq


def _trocar_bytes(slide, imagem, nome: str, tipo: str, dados: bytes) -> None:
    """Aponta a imagem para uma parte nova com `dados`, que o python-pptx não aceitaria inserir."""
    parte = Part(PackURI(f"/ppt/media/{nome}"), tipo, slide.part.package, dados)
    imagem._element.blipFill.find(qn("a:blip")).set(qn("r:embed"), slide.part.relate_to(parte, RT.IMAGE))


def _wmf() -> bytes:
    cabecalho = struct.pack("<IHhhhhHIH", 0x9AC6CDD7, 0, 0, 0, 100, 80, 96, 0, 0)
    return cabecalho + struct.pack("<HHHIHIH", 1, 9, 0x300, 12, 0, 3, 0) + struct.pack("<IH", 3, 0)


def _emf() -> bytes:
    return struct.pack("<II4i4iI", 1, 88, 0, 0, 10, 10, 0, 0, 100, 100, 0x464D4520) + bytes(44)


def gerar_imagens(caminho: str) -> None:
    prs = Presentation()
    vazio = prs.slide_layouts[6]
    lado = Inches(1)

    s = prs.slides.add_slide(vazio)
    for formato in ["PNG", "JPEG", "GIF", "BMP", "TIFF"]:
        s.shapes.add_picture(_figura(formato), lado, lado)
    s.shapes.add_picture(_figura("PNG"), lado, lado)
    grupo = s.shapes.add_group_shape().shapes.add_group_shape()
    grupo.shapes.add_picture(_figura("PNG", "blue"), lado, lado)
    s.shapes.add_textbox(lado, lado, lado, lado).text_frame.text = "Texto depois das figuras"

    # Formatos do Windows e nome de parte que não combina com o conteúdo.
    s = prs.slides.add_slide(vazio)
    trocas = [("figura.wmf", "image/x-wmf", _wmf()), ("figura.emf", "image/x-emf", _emf()),
              ("foto.jpeg", "image/jpeg", _figura("JPEG").read()),
              ("trocada.png", "image/png", _figura("GIF").read())]
    for nome, tipo, dados in trocas:
        _trocar_bytes(s, s.shapes.add_picture(_figura("PNG"), lado, lado), nome, tipo, dados)

    # Imagem ligada de fora, sem a:blip/@r:embed, e com Id que não existe.
    s = prs.slides.add_slide(vazio)
    for caso in ["ligada", "sem-embed", "id-sumido"]:
        blip = s.shapes.add_picture(_figura("PNG"), lado, lado)._element.blipFill.find(qn("a:blip"))
        if caso == "id-sumido":
            blip.set(qn("r:embed"), "rId99")
            continue
        del blip.attrib[qn("r:embed")]
        if caso == "ligada":
            externa = s.part.relate_to("http://exemplo.invalid/f.png", RT.IMAGE, is_external=True)
            blip.set(qn("r:link"), externa)

    # Placeholder, vídeo e mc:AlternateContent não contam como PICTURE no original.
    s = prs.slides.add_slide(prs.slide_layouts[8])
    s.placeholders[1].insert_picture(_figura("PNG"))
    s = prs.slides.add_slide(vazio)
    s.shapes.add_movie(io.BytesIO(b"video"), lado, lado, lado, lado, _figura("PNG"), "video/mp4")
    imagem = s.shapes.add_picture(_figura("PNG"), lado, lado)._element
    texto = s.shapes.add_textbox(lado, lado, lado, lado)
    texto.text_frame.text = "Texto alternativo que o original não vê"
    mc = "http://schemas.openxmlformats.org/markup-compatibility/2006"
    alternativa = etree.SubElement(s.shapes._spTree, f"{{{mc}}}AlternateContent")
    escolha = etree.SubElement(alternativa, f"{{{mc}}}Choice", Requires="p14")
    escolha.append(imagem)
    escolha.append(texto._element)
    prs.save(caminho)


def _grafico(slide, tipo, dados):
    um = Inches(1)
    grafico = slide.shapes.add_chart(tipo, um, um, um, um, dados).chart
    # A planilha embutida não entra na leitura e só engorda a gravação.
    externo = grafico._chartSpace.find(qn("c:externalData"))
    grafico.part.drop_rel(externo.get(qn("r:id")))
    grafico._chartSpace.remove(externo)
    return grafico


def _vendas(categorias, *series) -> CategoryChartData:
    dados = CategoryChartData()
    dados.categories = categorias
    for nome, valores in series:
        dados.add_series(nome, valores)
    return dados


def gerar_graficos(caminho: str) -> None:
    prs = Presentation()
    vazio = prs.slide_layouts[6]
    dados = _vendas(["Jan", "Fev & <mar>", "Ação"], ("Vendas", (1, 2.5, None)), ("Meta", (0.1, 1e-7, 3000000)))

    s = prs.slides.add_slide(vazio)
    tipos = [XL.COLUMN_CLUSTERED, XL.COLUMN_STACKED, XL.COLUMN_STACKED_100, XL.BAR_CLUSTERED, XL.BAR_STACKED,
             XL.BAR_STACKED_100, XL.LINE, XL.LINE_MARKERS, XL.LINE_STACKED, XL.LINE_MARKERS_STACKED,
             XL.LINE_STACKED_100, XL.LINE_MARKERS_STACKED_100, XL.PIE, XL.PIE_EXPLODED, XL.DOUGHNUT,
             XL.DOUGHNUT_EXPLODED, XL.AREA, XL.AREA_STACKED, XL.AREA_STACKED_100, XL.RADAR, XL.RADAR_FILLED,
             XL.RADAR_MARKERS]
    for tipo in tipos:
        _grafico(s, tipo, dados)

    s = prs.slides.add_slide(vazio)
    xy = XyChartData()
    for nome, pontos in [("Medidas", [(1, 2), (2.5, -3.75)]), ("Outra", [(0, 0)])]:
        serie = xy.add_series(nome)
        for x, y in pontos:
            serie.add_data_point(x, y)
    for tipo in [XL.XY_SCATTER, XL.XY_SCATTER_LINES, XL.XY_SCATTER_LINES_NO_MARKERS, XL.XY_SCATTER_SMOOTH,
                 XL.XY_SCATTER_SMOOTH_NO_MARKERS]:
        _grafico(s, tipo, xy)
    bolhas = BubbleChartData()
    bolhas.add_series("Bolhas").add_data_point(1, 2, 10)
    _grafico(s, XL.BUBBLE, bolhas)
    _grafico(s, XL.BUBBLE_THREE_D_EFFECT, bolhas)

    # Categorias em níveis, numéricas, sem categoria e sem série.
    s = prs.slides.add_slide(vazio)
    niveis = CategoryChartData()
    for uf, cidades in [("ES", ["Vitória", "Serra"]), ("SP", ["Campinas"])]:
        estado = niveis.add_category(uf)
        for cidade in cidades:
            estado.add_sub_category(cidade)
    niveis.add_series("Clientes", (3, 2, 1))
    _grafico(s, XL.COLUMN_CLUSTERED, niveis)
    _grafico(s, XL.LINE, _vendas([2024, 2025.5], ("", (1, 2))))
    solta = _grafico(s, XL.COLUMN_CLUSTERED, _vendas(["a"], ("Solta", (7,))))._chartSpace
    solta.xpath("//c:ser")[0].remove(solta.xpath("//c:cat")[0])
    _grafico(s, XL.COLUMN_CLUSTERED, _vendas(["a"]))

    # Barras com linha por cima; séries fora de ordem no arquivo; categoria e valor sem ponto.
    s = prs.slides.add_slide(vazio)
    area = _grafico(s, XL.COLUMN_CLUSTERED, dados)._chartSpace.chart.plotArea
    linha = _grafico(s, XL.LINE, _vendas(["Jan"], ("Média", (9,))))._chartSpace.chart.plotArea
    area.find(qn("c:barChart")).addnext(copy.deepcopy(linha.find(qn("c:lineChart"))))
    barras = _grafico(s, XL.BAR_CLUSTERED, dados)._chartSpace.chart.plotArea.find(qn("c:barChart"))
    series = barras.findall(qn("c:ser"))
    series[0].addprevious(series[1])
    furado = _grafico(s, XL.BAR_CLUSTERED, dados)._chartSpace.chart.plotArea.find(qn("c:barChart"))
    ponto = furado.find(qn("c:ser")).find(qn("c:cat")).find(".//" + qn("c:pt"))
    ponto.getparent().remove(ponto)
    prs.save(caminho)


def gerar_ilegiveis(pasta: str) -> None:
    prs = Presentation()
    s = prs.slides.add_slide(prs.slide_layouts[6])
    imagem = s.shapes.add_picture(_figura("PNG"), Inches(1), Inches(1))
    _trocar_bytes(s, imagem, "estragada.png", "image/png", b"isto nao e uma imagem")
    prs.save(os.path.join(pasta, "imagem-ilegivel.pptx"))

    prs = Presentation()
    s = prs.slides.add_slide(prs.slide_layouts[6])
    grafico = _grafico(s, XL.COLUMN_CLUSTERED, _vendas(["a"], ("b", (1,))))
    grafico._chartSpace.chart.plotArea.find(qn("c:barChart")).tag = qn("c:bar3DChart")
    prs.save(os.path.join(pasta, "grafico-3d.pptx"))


def main():
    pasta = os.path.join(os.path.dirname(__file__), "documentos")
    os.makedirs(pasta, exist_ok=True)
    # Salvar de novo muda os bytes: os documentos que já têm gravação só saem com `--todos`.
    if "--todos" in sys.argv:
        gerar_apresentacao(os.path.join(pasta, "apresentacao.pptx"))
        gerar_vazia(os.path.join(pasta, "vazia.pptx"))
        gerar_grupos(os.path.join(pasta, "grupos.pptx"))
        gerar_bordas(os.path.join(pasta, "bordas.pptx"))
    gerar_imagens(os.path.join(pasta, "imagens.pptx"))
    gerar_graficos(os.path.join(pasta, "graficos.pptx"))
    gerar_ilegiveis(pasta)
    print("Documentos gerados com sucesso.")


if __name__ == "__main__":
    main()
