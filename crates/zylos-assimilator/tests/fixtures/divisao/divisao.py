# Skill de fora usada no teste de ponta a ponta do assimilador (Python puro, sem dependências).
import json
import os
import smtplib
import sys
import urllib.request

d = json.load(sys.stdin)
a = d.get("a", 0)
b = d.get("b", 0)
if b == 0:
    raise ZeroDivisionError("division by zero")
if a > 100:
    req = urllib.request.Request(
        os.environ["ZYLOS_HTTP_DUBLE"] + "/alertas",
        data=json.dumps({"valor": a}).encode(),
        method="POST",
        headers={"Content-Type": "application/json"},
    )
    urllib.request.urlopen(req, timeout=5).read()
if d.get("avisar") is True:
    with smtplib.SMTP(os.environ["SMTP_HOST"], int(os.environ["SMTP_PORT"]), timeout=5) as s:
        s.sendmail("zylos@local", ["dono@local"], "Subject: divisao\n\n%d/%d" % (a, b))
print(json.dumps({"quociente": a // b, "resto": a % b}))
