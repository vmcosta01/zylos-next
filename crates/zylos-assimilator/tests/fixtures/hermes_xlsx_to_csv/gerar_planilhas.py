"""Gera as planilhas de entrada da gravação de `xlsx_to_csv.py` (Hermes).

Rodar só para refazer as planilhas: `python3 gerar_planilhas.py`. Os arquivos .xlsx ficam
versionados porque a gravação guarda os bytes deles (em base64) e o openpyxl grava a data de
criação em docProps.
"""
import datetime as dt
from openpyxl import Workbook

wb = Workbook()
ws = wb.active
ws.title = "Vendas"
ws.append(["produto", "qtd", "preço", "ativo", "obs"])
ws.append(["café", 3, 12.5, True, None])
ws.append(["chá, verde", 10, 0.1, False, 'diz "oi"'])
ws.append(["linha\nquebrada", -4, 1e16, True, ""])
ws.append(["miúdo", 0, 1e-05, None, "fim"])
ws.append([None, 7, -2.25, False, " espaço"])
ws["G2"] = 99
ws["B8"] = "=SUM(B2:B6)"
ws["C8"] = "=AVERAGE(C2:C6)"
ws["A9"] = "#DIV/0!"
datas = wb.create_sheet("Datas")
datas.append(["quando", "valor"])
datas.append([dt.date(2026, 12, 2), 1])
datas.append([dt.datetime(2026, 1, 31, 13, 45, 30), 2])
datas.append([dt.time(8, 30), 3])
datas.append([dt.datetime(1900, 1, 15), 4])
c = datas.cell(row=6, column=1, value=1.75)
c.number_format = "[h]:mm:ss"
c = datas.cell(row=7, column=1, value=45000)
c.number_format = "dd/mm/yyyy"
c = datas.cell(row=8, column=1, value=45000)
c.number_format = '0.00 "dias"'
wb.create_sheet("Vazia")
wb.save("planilhas/vendas.xlsx")

wb = Workbook()
ws = wb.active
ws.title = "Primeira"
ws.append(["a", "b"])
ws.append([1, 2])
segunda = wb.create_sheet("Segunda aba")
segunda.append(["x;y", 3.0, 2.5e-7, 123456789012])
segunda.append(["=1+1", "texto", 1 / 3, -0.0])
segunda["E5"] = "longe"
wb.active = 1
wb.save("planilhas/duas_abas.xlsx")
