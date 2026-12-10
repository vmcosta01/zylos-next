# @zylos/sandbox

Cliente fino (TypeScript, sem dependências) da API de sandbox do gateway zylos. A referência da API está em [docs/sandbox.md](../../../docs/sandbox.md).

```ts
import { Sandboxes } from "@zylos/sandbox";

const sb = new Sandboxes("http://127.0.0.1:8080", process.env.ZYLOS_TOKEN);
const s = await sb.criar({ imagem: "python:3.12-slim", portas: [8000] });
await sb.exec(s.id, "pip install flask");
await sb.escrever(s.id, "app.py", "from flask import Flask\napp = Flask(__name__)\n@app.get('/')\ndef oi(): return 'oi'\n");
await sb.exec(s.id, { comando: "flask --app app run --host 0.0.0.0 --port 8000", segundo_plano: true });
console.log(s.portas[0].url); // pré-visualização
await sb.apagar(s.id);
```
