#!/usr/bin/env python3
"""Gera as planilhas de teste para a gravação da skill `xlsx_read.py`.

Cria deterministicamente (sem datas dinâmicas) três arquivos na pasta `documentos/`:
- livro.xlsx: 2 abas, com datas, horas, booleanos, fórmulas, células vazias no meio,
  comentários (notas) em duas células e dois nomes definidos.
- vazio.xlsx: 1 aba sem nenhum dado.
- quadros.xlsx: aba com 2 tabelas, 3 gráficos e 1 imagem; aba só com imagem; aba só com gráfico.

Requer openpyxl 3.1.5.
"""
import io
import os
import sys
from datetime import date, time

from PIL import Image as Figura
from openpyxl import Workbook
from openpyxl.chart import BarChart, LineChart, PieChart, Reference
from openpyxl.comments import Comment
from openpyxl.drawing.image import Image
from openpyxl.drawing.spreadsheet_drawing import AbsoluteAnchor
from openpyxl.drawing.xdr import XDRPoint2D, XDRPositiveSize2D
from openpyxl.workbook.defined_name import DefinedName
from openpyxl.worksheet.table import Table


def _imagem():
    arq = io.BytesIO()
    Figura.new("RGB", (4, 3), "red").save(arq, "PNG")
    arq.seek(0)
    return Image(arq)


def _grafico(tipo, aba, ultima):
    grafico = tipo()
    grafico.add_data(Reference(aba, min_col=2, min_row=1, max_row=ultima), titles_from_data=True)
    grafico.set_categories(Reference(aba, min_col=1, min_row=2, max_row=ultima))
    return grafico


def gerar_quadros(caminho):
    wb = Workbook()
    ws = wb.active
    ws.title = "Vendas & metas"
    for linha in [["Mês", "Valor", None, "Cidade", "Meta"], ["Jan", 10, None, "Vitória", 5], ["Fev", 20, None, "Serra", 7]]:
        ws.append(linha)
    ws.add_table(Table(displayName="TabelaVendas", name="outro_nome", ref="A1:B3"))
    ws.add_table(Table(displayName="Metas", ref="D1:E3"))
    ws.add_chart(_grafico(BarChart, ws, 3), "G2")
    ws.add_chart(_grafico(LineChart, ws, 3), "G20")
    solto = _grafico(PieChart, ws, 3)
    solto.anchor = AbsoluteAnchor(pos=XDRPoint2D(0, 0), ext=XDRPositiveSize2D(900000, 900000))
    ws.add_chart(solto)
    ws.add_image(_imagem(), "A10")

    so_imagem = wb.create_sheet("Só imagem")
    so_imagem["A1"] = 1
    so_imagem.add_image(_imagem(), "C3")

    so_grafico = wb.create_sheet("Só gráfico")
    so_grafico.add_chart(_grafico(BarChart, ws, 3), "B2")
    wb.save(caminho)


def main():
    pasta = os.path.join(os.path.dirname(__file__), "documentos")
    os.makedirs(pasta, exist_ok=True)
    gerar_quadros(os.path.join(pasta, "quadros.xlsx"))
    # Salvar de novo muda os bytes: os documentos que já têm gravação só saem com `--todos`.
    if "--todos" not in sys.argv:
        return

    # --- livro.xlsx ---
    wb = Workbook()
    ws1 = wb.active
    ws1.title = "Dados"

    # Cabeçalhos
    ws1.append(["Nome", "Data", "Hora", "Ativo", "Valor", "Dobro"])
    # Linha com dados variados
    ws1.append(["Ana", date(2024, 1, 15), time(10, 30, 0), True, 100])
    # Célula vazia no meio da linha (None pula a célula B3)
    ws1.append(["Bruno", None, time(14, 0, 0), False, 200])
    # Fórmula que referencia outra célula
    ws1.append(["Carlos", date(2024, 6, 1), time(8, 0, 0), True, 50, "=E4*2"])
    # Outra fórmula simples
    ws1["B5"] = "=B2"

    # Comentários (notas) em duas células
    ws1["A2"].comment = Comment("Primeira aluna", "autor1")
    ws1["A4"].comment = Comment("Verificar dados", "autor2")

    # Segunda aba
    ws2 = wb.create_sheet("Resumo")
    ws2.append(["Total"])
    ws2.append([350])

    # Nomes definidos
    wb.defined_names.add(DefinedName("ValorInicial", attr_text="Dados!$E$2"))
    wb.defined_names.add(DefinedName("TabelaCompleta", attr_text="Dados!$A$1:$F$4"))

    caminho_livro = os.path.join(pasta, "livro.xlsx")
    wb.save(caminho_livro)
    print(f"Criado: {caminho_livro}")

    # --- vazio.xlsx ---
    wb_vazio = Workbook()
    ws_vazio = wb_vazio.active
    ws_vazio.title = "Planilha1"
    # Não adicionamos nada, a aba fica vazia

    caminho_vazio = os.path.join(pasta, "vazio.xlsx")
    wb_vazio.save(caminho_vazio)
    print(f"Criado: {caminho_vazio}")


if __name__ == "__main__":
    main()
