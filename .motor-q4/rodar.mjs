// Roda os pedidos (*.json) na GhostCLI usando o helper MCP já instalado (chave, stream e 307 ficam com ele).
// Uso: node rodar.mjs CAMINHO_DO_HELPER PASTA_PEDIDOS PASTA_RESPOSTAS [PARALELO]
import { spawn } from 'node:child_process';
import { readFileSync, writeFileSync, readdirSync, existsSync, mkdirSync } from 'node:fs';
import { join, basename } from 'node:path';
const [helper, pedidos, respostas, par = '4'] = process.argv.slice(2);
mkdirSync(respostas, { recursive: true });
const RESERVA = ['claude-sonnet-5-5', 'z-ai/glm-5.3', 'claude-opus-5-5'];
function cliente() {
  const p = spawn(process.execPath, [helper], { stdio: ['pipe', 'pipe', 'inherit'] });
  let buf = ''; const espera = new Map(); let id = 0;
  p.stdout.on('data', (d) => {
    buf += d; let i;
    while ((i = buf.indexOf('\n')) >= 0) {
      const l = buf.slice(0, i); buf = buf.slice(i + 1);
      try { const m = JSON.parse(l); espera.get(m.id)?.(m); espera.delete(m.id); } catch {}
    }
  });
  const chamar = (method, params) => new Promise((ok) => { const k = ++id; espera.set(k, ok); p.stdin.write(JSON.stringify({ jsonrpc: '2.0', id: k, method, params }) + '\n'); });
  return { chamar, fim: () => p.kill() };
}
function montar(ped) {
  const partes = (ped.anexos || []).map((a) => {
    const t = readFileSync(a.arquivo, 'utf8');
    const s = a.inicio != null ? t.slice(a.inicio, a.fim) : t;
    return `===== ${basename(a.arquivo)}${a.inicio != null ? ` [${a.inicio}..${a.fim}]` : ''}\n${s}`;
  });
  return `${ped.prompt}\n\n${partes.join('\n\n')}`;
}
const fila = readdirSync(pedidos).filter((f) => f.endsWith('.json')).sort()
  .filter((f) => !existsSync(join(respostas, f.replace(/\.json$/, '.md'))));
console.log(`pendentes: ${fila.length}`);
async function trabalhador(n) {
  const c = cliente();
  await c.chamar('initialize', { protocolVersion: '2024-11-05', capabilities: {}, clientInfo: { name: 'rodar', version: '1' } });
  for (let f; (f = fila.shift()); ) {
    const ped = JSON.parse(readFileSync(join(pedidos, f), 'utf8'));
    const prompt = montar(ped);
    const modelos = [ped.modelo, ...RESERVA.filter((m) => m !== ped.modelo)];
    let feito = false;
    for (const modelo of modelos) {
      const t0 = Date.now();
      const r = await c.chamar('tools/call', { name: 'perguntar', arguments: { prompt, modelo, max_tokens: ped.max_tokens || 3000 } });
      const txt = r?.result?.content?.[0]?.text || r?.error?.message || '';
      const ruim = r?.result?.isError || r?.error || txt.trim().length < 80 || txt.includes('resposta CORTADA');
      console.log(`[${n}] ${f} ${modelo} ${((Date.now() - t0) / 1000).toFixed(0)}s ${ruim ? 'FALHOU ' + txt.slice(0, 120).replace(/\n/g, ' ') : 'ok'}`);
      if (!ruim) { writeFileSync(join(respostas, f.replace(/\.json$/, '.md')), `<!-- modelo: ${modelo} -->\n${txt}\n`); feito = true; break; }
    }
    if (!feito) writeFileSync(join(respostas, f.replace(/\.json$/, '.erro.txt')), 'todas as tentativas falharam\n');
  }
  c.fim();
}
await Promise.all(Array.from({ length: Number(par) }, (_, i) => trabalhador(i)));
console.log('fim');
