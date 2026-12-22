// Testes sem chave real: um servidor HTTP falso no lugar da GhostCLI. Rodam no CI comum.
// node --test scripts/ghostcli-mcp/testes/
import { test } from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { subir } from './cliente.mjs';

const CHAVE = 'gcli-chave-de-teste-123';
const FALHAS = JSON.parse(readFileSync(new URL('./falhas-reais.json', import.meta.url), 'utf8')).casos;

// Sobe a GhostCLI falsa. `responder(req, corpo, res)` decide a resposta; guarda os pedidos vistos.
async function falsa(responder) {
  const vistos = [];
  const srv = http.createServer((req, res) => {
    let corpo = '';
    req.on('data', (d) => (corpo += d));
    req.on('end', () => {
      vistos.push({ url: req.url, headers: req.headers, corpo: corpo ? JSON.parse(corpo) : null });
      responder(req, corpo, res);
    });
  });
  await new Promise((r) => srv.listen(0, '127.0.0.1', r));
  return { base: `http://127.0.0.1:${srv.address().port}`, vistos, fechar: () => srv.close() };
}

const responde = (status, body) => (_req, _c, res) => { res.writeHead(status, { 'content-type': 'application/json' }); res.end(body); };
const OK = JSON.stringify({ type: 'message', model: 'claude-sonnet-5-5', stop_reason: 'end_turn', content: [{ type: 'text', text: 'resposta do modelo' }], usage: { input_tokens: 12, output_tokens: 3 } });

async function portaLivreFechada() {
  const s = http.createServer();
  await new Promise((r) => s.listen(0, '127.0.0.1', r));
  const porta = s.address().port;
  await new Promise((r) => s.close(r));
  return porta;
}

// ── as 10 falhas reais ─────────────────────────────────────────────────────────────────────────
for (const caso of FALHAS) {
  test(`falha real: ${caso.nome}`, async () => {
    let base, g;
    if (caso.comportamento === 'recusar_conexao') base = `http://127.0.0.1:${await portaLivreFechada()}`;
    else if (caso.comportamento === 'pendurar') { g = await falsa(() => {}); base = g.base; }
    else { g = await falsa(responde(caso.resposta.status, caso.resposta.body)); base = g.base; }
    const c = subir({ GHOSTCLI_BASE_URL: base, GHOSTCLI_API_KEY: CHAVE });
    try {
      const r = await c.chamar('perguntar', { prompt: 'diga OK' });
      assert.equal(r.erro, !caso.sucesso, `isError errado: ${r.texto}`);
      for (const trecho of caso.esperado) assert.ok(r.texto.includes(trecho), `faltou "${trecho}" em: ${r.texto}`);
      assert.ok(!r.texto.includes(CHAVE), 'a chave vazou na resposta');
      if (r.erro) assert.ok(!r.texto.includes('{"'), `o erro chegou como JSON cru, sem extrair a mensagem: ${r.texto}`);
    } finally { c.fechar(); g?.fechar(); }
  });
}

// ── caminho feliz ──────────────────────────────────────────────────────────────────────────────
test('perguntar: envia chave, versão, modelo padrão e o arquivo anexado; devolve texto e uso', async () => {
  const g = await falsa(responde(200, OK));
  const dir = mkdtempSync(join(tmpdir(), 'ghostmcp-'));
  const arq = join(dir, 'nota.txt');
  writeFileSync(arq, 'CONTEUDO-DO-ARQUIVO');
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  try {
    const r = await c.chamar('perguntar', { prompt: 'resuma', arquivos: [arq], sistema: 'seja breve' });
    assert.equal(r.erro, false, r.texto);
    assert.match(r.texto, /resposta do modelo/);
    assert.match(r.texto, /claude-sonnet-5-5 via GhostCLI · entrada 12 \/ saída 3 tokens/);
    assert.doesNotMatch(r.texto, /CORTADA/);
    const p = g.vistos[0];
    assert.equal(p.url, '/v1/messages');
    assert.equal(p.headers['x-api-key'], CHAVE);
    assert.equal(p.headers.authorization, `Bearer ${CHAVE}`);
    assert.equal(p.headers['anthropic-version'], '2023-06-01');
    assert.equal(p.corpo.model, 'claude-sonnet-5-5');
    assert.equal(p.corpo.max_tokens, 8000);
    assert.equal(p.corpo.system, 'seja breve');
    assert.match(p.corpo.messages[0].content, /CONTEUDO-DO-ARQUIVO[\s\S]*resuma$/);
  } finally { c.fechar(); g.fechar(); }
});

test('perguntar: modelo e max_tokens escolhidos chegam à GhostCLI', async () => {
  const g = await falsa(responde(200, OK));
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  try {
    await c.chamar('perguntar', { prompt: 'x', modelo: 'z-ai/glm-5.3[1m]', max_tokens: 50 });
    assert.equal(g.vistos[0].corpo.model, 'z-ai/glm-5.3[1m]');
    assert.equal(g.vistos[0].corpo.max_tokens, 50);
  } finally { c.fechar(); g.fechar(); }
});

test('perguntar: pede stream e remonta a resposta SSE (texto, modelo, uso, corte)', async () => {
  const ev = (o) => `event: ${o.type}\ndata: ${JSON.stringify(o)}\n\n`;
  const sse = [
    ev({ type: 'message_start', message: { model: 'z-ai/glm-5.3', usage: { input_tokens: 40, output_tokens: 1 } } }),
    ev({ type: 'content_block_start', index: 0, content_block: { type: 'text', text: '' } }),
    ev({ type: 'content_block_delta', index: 0, delta: { type: 'text_delta', text: 'pedaço 1, ' } }),
    ': ping\n\n',
    ev({ type: 'content_block_delta', index: 0, delta: { type: 'text_delta', text: 'pedaço 2' } }),
    ev({ type: 'message_delta', delta: { stop_reason: 'max_tokens' }, usage: { output_tokens: 9 } }),
    ev({ type: 'message_stop' }),
  ].join('');
  const g = await falsa((_q, _c, res) => { res.writeHead(200, { 'content-type': 'text/event-stream' }); res.end(sse); });
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  try {
    const r = await c.chamar('perguntar', { prompt: 'x' });
    assert.equal(r.erro, false, r.texto);
    assert.equal(g.vistos[0].corpo.stream, true);
    assert.match(r.texto, /pedaço 1, pedaço 2/);
    assert.match(r.texto, /CORTADA/);
    assert.match(r.texto, /z-ai\/glm-5\.3 via GhostCLI · entrada 40 \/ saída 9 tokens/);
  } finally { c.fechar(); g.fechar(); }
});

test('perguntar: erro no meio do stream vira erro legível', async () => {
  const sse = `event: error\ndata: ${JSON.stringify({ type: 'error', error: { type: 'overloaded_error', message: 'sobrecarregado' } })}\n\n`;
  const g = await falsa((_q, _c, res) => { res.writeHead(200, { 'content-type': 'text/event-stream; charset=utf-8' }); res.end(sse); });
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  try {
    const r = await c.chamar('perguntar', { prompt: 'x' });
    assert.equal(r.erro, true);
    assert.match(r.texto, /sobrecarregado/);
  } finally { c.fechar(); g.fechar(); }
});

test('modelos: lista os ids de /v1/models', async () => {
  const g = await falsa(responde(200, JSON.stringify({ data: [{ id: 'claude-sonnet-5-5' }, { id: 'z-ai/glm-5.3[1m]' }] })));
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  try {
    const r = await c.chamar('modelos', {});
    assert.equal(r.texto, 'claude-sonnet-5-5\nz-ai/glm-5.3[1m]');
    assert.equal(g.vistos[0].url, '/v1/models');
  } finally { c.fechar(); g.fechar(); }
});

// ── erros locais (não chegam à GhostCLI) ──────────────────────────────────────────────────────
test('erros locais: chave ausente, arquivo inexistente, teto de arquivos, prompt vazio, ferramenta desconhecida', async () => {
  const g = await falsa(responde(200, OK));
  const semChave = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: '' });
  const c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
  const dir = mkdtempSync(join(tmpdir(), 'ghostmcp-'));
  const grande = join(dir, 'grande.txt');
  writeFileSync(grande, 'x'.repeat(600_001));
  try {
    let r = await semChave.chamar('perguntar', { prompt: 'x' });
    assert.ok(r.erro && r.texto.includes('GHOSTCLI_API_KEY ausente'), r.texto);
    r = await c.chamar('perguntar', { prompt: 'x', arquivos: [join(dir, 'nao-existe.txt')] });
    assert.ok(r.erro && r.texto.includes('arquivo não encontrado'), r.texto);
    r = await c.chamar('perguntar', { prompt: 'x', arquivos: [grande] });
    assert.ok(r.erro && r.texto.includes('divida a tarefa'), r.texto);
    r = await c.chamar('perguntar', { prompt: '   ' });
    assert.ok(r.erro && r.texto.includes('prompt vazio'), r.texto);
    r = await c.chamar('apagar_tudo', {});
    assert.ok(r.erro && r.texto.includes('ferramenta desconhecida'), r.texto);
    assert.equal(g.vistos.length, 0, 'nenhum desses casos deveria chegar à GhostCLI');
  } finally { semChave.fechar(); c.fechar(); g.fechar(); }
});

// ── protocolo MCP ─────────────────────────────────────────────────────────────────────────────
test('protocolo: initialize, tools/list, ping, método desconhecido, JSON inválido e notificação', async () => {
  const c = subir({ GHOSTCLI_API_KEY: CHAVE });
  try {
    const init = await c.pedir('initialize', { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 't', version: '0' } });
    assert.equal(init.result.serverInfo.name, 'ghostcli');
    assert.equal(init.result.protocolVersion, '2025-06-18');
    assert.ok(init.result.capabilities.tools);
    const lista = await c.pedir('tools/list');
    assert.deepEqual(lista.result.tools.map((t) => t.name), ['perguntar', 'modelos']);
    assert.deepEqual(lista.result.tools[0].inputSchema.required, ['prompt']);
    assert.deepEqual((await c.pedir('ping')).result, {});
    assert.equal((await c.pedir('resources/list')).error.code, -32601);
    const antes = c.recebidas.length;
    c.bruto('{"jsonrpc":"2.0","method":"notifications/initialized"}');
    c.bruto('{quebrado');
    await new Promise((r) => setTimeout(r, 300));
    const novas = c.recebidas.slice(antes);
    assert.equal(novas.length, 1, 'notificação não tem resposta; JSON quebrado tem uma');
    assert.equal(novas[0].error.code, -32700);
  } finally { c.fechar(); }
});

// ── 307 da GhostCLI (2026-12-16): segue para o servidor regional, mantendo método, corpo e chave ──
test('redirecionamento: segue 307 com método, corpo e chave; recusa sem a regra; para no limite', async () => {
  const g = await falsa((req, _c, res) => {
    if (req.url === '/v1/messages') { res.writeHead(307, { location: '/regional/v1/messages' }); return res.end(); }
    if (req.url === '/laco/v1/messages') { res.writeHead(308, { location: '/laco/v1/messages' }); return res.end(); }
    responde(200, OK)(req, _c, res);
  });
  try {
    // Com a regra de teste (local → local), segue uma vez e responde.
    let c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE, GHOSTCLI_SALTO_LOCAL: '1' });
    let r = await c.chamar('perguntar', { prompt: 'diga OK' });
    c.fechar();
    assert.equal(r.erro, false, r.texto);
    assert.equal(g.vistos.length, 2);
    assert.equal(g.vistos[1].url, '/regional/v1/messages');
    assert.equal(g.vistos[1].headers['x-api-key'], CHAVE);
    assert.equal(g.vistos[1].headers.authorization, `Bearer ${CHAVE}`);
    assert.deepEqual(g.vistos[1].corpo, g.vistos[0].corpo);

    // Sem a regra (127.0.0.1 não é a GhostCLI), não segue: erro legível, sem a chave.
    g.vistos.length = 0;
    c = subir({ GHOSTCLI_BASE_URL: g.base, GHOSTCLI_API_KEY: CHAVE });
    r = await c.chamar('perguntar', { prompt: 'diga OK' });
    c.fechar();
    assert.equal(r.erro, true);
    assert.ok(r.texto.includes('HTTP 307') && r.texto.includes('não seguido'), r.texto);
    assert.ok(!r.texto.includes(CHAVE));
    assert.equal(g.vistos.length, 1);

    // Laço de 308: para depois de 3 saltos.
    g.vistos.length = 0;
    c = subir({ GHOSTCLI_BASE_URL: `${g.base}/laco`, GHOSTCLI_API_KEY: CHAVE, GHOSTCLI_SALTO_LOCAL: '1' });
    r = await c.chamar('perguntar', { prompt: 'diga OK' });
    c.fechar();
    assert.equal(r.erro, true);
    assert.equal(g.vistos.length, 4);
  } finally { g.fechar(); }
});
