// Cliente MCP mínimo para os testes: sobe o servidor como o Claude sobe (stdio) e troca JSON-RPC.
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

export const SERVIDOR = fileURLToPath(new URL('../ghostcli-mcp.mjs', import.meta.url));

export function subir(env = {}) {
  const p = spawn(process.execPath, [SERVIDOR], {
    stdio: ['pipe', 'pipe', 'pipe'],
    env: { ...process.env, GHOSTCLI_SEM_REGISTRO: '1', GHOSTCLI_TIMEOUT_MS: '1500', ...env },
  });
  const espera = Math.max(10_000, Number(env.GHOSTCLI_TIMEOUT_MS || 0) + 5_000);
  const pendentes = new Map();
  const recebidas = [];
  let buf = '';
  p.stdout.on('data', (d) => {
    buf += d;
    let i;
    while ((i = buf.indexOf('\n')) >= 0) {
      const linha = buf.slice(0, i);
      buf = buf.slice(i + 1);
      const m = JSON.parse(linha);
      recebidas.push(m);
      const r = pendentes.get(m.id);
      if (r) { pendentes.delete(m.id); r(m); }
    }
  });
  let proximo = 1;
  return {
    recebidas,
    bruto: (linha) => p.stdin.write(linha + '\n'),
    pedir(method, params) {
      const id = proximo++;
      return new Promise((res, rej) => {
        // Espera um pouco mais que o tempo-limite do servidor (GHOSTCLI_TIMEOUT_MS), para ver o erro dele.
        const t = setTimeout(() => rej(new Error(`sem resposta para ${method}`)), espera);
        pendentes.set(id, (m) => { clearTimeout(t); res(m); });
        p.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n');
      });
    },
    async chamar(name, args) {
      const m = await this.pedir('tools/call', { name, arguments: args });
      return { texto: m.result.content.map((c) => c.text).join(''), erro: !!m.result.isError };
    },
    fechar: () => p.kill(),
  };
}
