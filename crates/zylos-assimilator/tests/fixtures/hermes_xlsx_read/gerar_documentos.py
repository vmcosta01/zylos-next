#!/usr/bin/env python3
"""Gera as planilhas de teste para a gravação da skill `xlsx_read.py`.

Cria deterministicamente (sem datas dinâmicas) dois arquivos na pasta `documentos/`:
- livro.xlsx: 2 abas, com datas, horas, booleanos, fórmulas, células vazias no meio,
  comentários (notas) em duas células e dois nomes definidos.
- vazio.xlsx: 1 aba sem nenhum dado.

Requer openpyxl 3.1.5.
"""
import os
from datetime import date, time

from openpyxl import Workbook
from openpyxl.comments import Comment


def main():
    pasta = os.path.join(os.path.dirname(__file__), "documentos")
    os.makedirs(pasta, exist_ok=True)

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
    from openpyxl.workbook.defined_name import DefinedName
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
