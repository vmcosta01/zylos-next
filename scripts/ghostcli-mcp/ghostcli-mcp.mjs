#!/usr/bin/env node
// ghostcli-mcp.mjs — servidor MCP (stdio) que expõe os modelos da GhostCLI ao Claude Code/Desktop.
// Objetivo: o Claude delega leitura, rascunho e revisão a um modelo GhostCLI e só recebe a resposta,
// poupando o limite da Anthropic. Sem dependências: JSON-RPC por linha, Node >= 18 (fetch nativo).
//
// Instalação no PC: copiar para ~/.claude/mcp/ e registrar com
//   claude mcp add --scope user ghostcli -- node "$HOME/.claude/mcp/ghostcli-mcp.mjs"
//
// Chave: GHOSTCLI_API_KEY do ambiente; se ausente (app aberto antes da variável existir), lê do
// registro HKCU\Environment (desligável com GHOSTCLI_SEM_REGISTRO=1). Nunca é impressa nem devolvida.
// Limite conhecido: a chave só funciona do IP autorizado no painel da GhostCLI (403 = origem, não chave morta).
import { readFileSync, statSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { createInterface } from 'node:readline';

const BASE = process.env.GHOSTCLI_BASE_URL || 'https://ghostcli.cloud';
const MODELO_PADRAO = process.env.GHOSTCLI_MODELO || 'claude-sonnet-5-5';
const TETO_ARQUIVOS = 600_000; // bytes somados dos arquivos anexados
const TIMEOUT_MS = Number(process.env.GHOSTCLI_TIMEOUT_MS) || 300_000;

function chave() {
  if (process.env.GHOSTCLI_API_KEY) return process.env.GHOSTCLI_API_KEY;
  if (process.platform === 'win32' && process.env.GHOSTCLI_SEM_REGISTRO !== '1') {
    try {
      const out = execFileSync('reg', ['query', 'HKCU\\Environment', '/v', 'GHOSTCLI_API_KEY'], { encoding: 'utf8' });
      const m = out.match(/GHOSTCLI_API_KEY\s+REG_\w+\s+(\S+)/);
      if (m) return m[1];
    } catch { /* cai no erro abaixo */ }
  }
  return null;
}

// Dica por status, tirada das respostas reais da GhostCLI (ver testes/falhas-reais.json).
const DICAS = {
  401: 'chave inválida, revogada ou ausente: confira GHOSTCLI_API_KEY',
  403: 'costuma ser IP fora da allowlist: autorize em ghostcli.cloud/dashboard#chaves',
  404: 'modelo ou rota inexistente: liste os ids com a ferramenta "modelos"',
};

// Resposta em stream (SSE do /v1/messages) remontada no formato sem stream. Motivo: o Cloudflare
// na frente da GhostCLI corta com 502 aos ~110 s a resposta que não manda nenhum byte; em stream
// os pedaços chegam desde o começo (medido em 2026-12-09: sem stream caiu aos 110 s; com stream
// terminou aos 142 s).
export function juntarSSE(txt) {
  const r = { type: 'message', content: [], usage: {} };
  let texto = '';
  let algum = false;
  for (const bruta of txt.split('\n')) {
    const linha = bruta.replace(/\r$/, '');
    if (!linha.startsWith('data:')) continue;
    const dado = linha.slice(5).trim();
    if (!dado || dado === '[DONE]') continue;
    let ev;
    try { ev = JSON.parse(dado); } catch { throw new Error(`GhostCLI mandou um pedaço do stream que não é JSON: ${dado.slice(0, 200)}`); }
    algum = true;
    if (ev.type === 'error' || ev.error) throw new Error(`GhostCLI (no stream): ${ev.error?.message || JSON.stringify(ev.error)}`);
    if (ev.type === 'message_start') {
      r.model = ev.message?.model;
      Object.assign(r.usage, ev.message?.usage || {});
    } else if (ev.type === 'content_block_delta' && ev.delta?.type === 'text_delta') {
      texto += ev.delta.text || '';
    } else if (ev.type === 'message_delta') {
      if (ev.delta?.stop_reason) r.stop_reason = ev.delta.stop_reason;
      Object.assign(r.usage, ev.usage || {});
    }
  }
  if (!algum) throw new Error('GhostCLI devolveu um stream vazio.');
  r.content.push({ type: 'text', text: texto });
  return r;
}

// Desde 2026-12-16 a GhostCLI responde 307 a todo POST em ghostcli.cloud/v1 e manda para um servidor
// regional (us-server-….ghostcli.cloud). O fetch não segue por conta própria (redirect: 'manual'):
// segue aqui só 307/308, de GhostCLI para GhostCLI por https, sem credencial no endereço, até MAX_SALTOS,
// repetindo método, corpo e chave. Qualquer outro 3xx volta como erro. O TIMEOUT_MS de `chamar` vale
// para a chamada inteira (todos os saltos juntos): é o tempo que quem pediu aceita esperar.
const MAX_SALTOS = 3;
const ehGhostcli = (h) => h === 'ghostcli.cloud' || h.endsWith('.ghostcli.cloud');
const ehLocal = (h) => h === '127.0.0.1';
function saltoPermitido(origem, destino) {
  // Só para os testes: entre servidores falsos locais (nunca leva a chave para fora da máquina).
  if (process.env.GHOSTCLI_SALTO_LOCAL === '1' && ehLocal(origem.hostname) && ehLocal(destino.hostname)) return true;
  return origem.protocol === 'https:' && ehGhostcli(origem.hostname) && ehGhostcli(destino.hostname) && destino.protocol === 'https:' &&
    destino.port === '' && destino.username === '' && destino.password === '';
}

async function buscar(url, opcoes) {
  for (let saltos = 0; ; saltos++) {
    const r = await fetch(url, { ...opcoes, redirect: 'manual' });
    if (saltos >= MAX_SALTOS || (r.status !== 307 && r.status !== 308)) return r;
    let destino;
    try { destino = new URL(r.headers.get('location') || '', url); } catch { return r; }
    if (!saltoPermitido(new URL(url), destino)) return r;
    await r.body?.cancel();
    url = destino.href;
  }
}

async function chamar(caminho, corpo) {
  const k = chave();
  if (!k) throw new Error('GHOSTCLI_API_KEY ausente no ambiente e no registro do usuário.');
  const ctl = new AbortController();
  const t = setTimeout(() => ctl.abort(), TIMEOUT_MS);
  let r;
  try {
    r = await buscar(BASE + caminho, {
      method: corpo ? 'POST' : 'GET',
      headers: { 'x-api-key': k, authorization: `Bearer ${k}`, 'anthropic-version': '2023-06-01', 'content-type': 'application/json' },
      body: corpo ? JSON.stringify(corpo) : undefined,
      signal: ctl.signal,
    });
    const txt = await r.text();
    if (!r.ok) {
      let msg = txt.slice(0, 400);
      try { const j = JSON.parse(txt); msg = j?.error?.message || msg; } catch { /* corpo não-JSON: fica o texto */ }
      if (r.status >= 300 && r.status < 400) msg = `redirecionamento não seguido para ${(r.headers.get('location') || '(sem destino)').slice(0, 200)}`;
      const dica = DICAS[r.status] ? ` (${DICAS[r.status]})` : '';
      throw new Error(`GhostCLI HTTP ${r.status}: ${msg}${dica}`);
    }
    if ((r.headers.get('content-type') || '').includes('text/event-stream')) return juntarSSE(txt);
    try { return JSON.parse(txt); } catch { throw new Error(`GhostCLI devolveu resposta que não é JSON: ${txt.slice(0, 200)}`); }
  } catch (e) {
    if (e.name === 'AbortError') throw new Error(`GhostCLI não respondeu em ${Math.round(TIMEOUT_MS / 1000)} s; tente de novo ou um modelo mais rápido.`);
    if (!r && e instanceof TypeError) throw new Error(`não alcancei a GhostCLI (${BASE}): ${e.cause?.code || e.message}`);
    throw e;
  } finally { clearTimeout(t); }
}

function anexos(arquivos = []) {
  let total = 0;
  const partes = [];
  for (const p of arquivos) {
    let tam;
    try { tam = statSync(p).size; } catch { throw new Error(`arquivo não encontrado: ${p}`); }
    total += tam;
    if (total > TETO_ARQUIVOS) throw new Error(`arquivos somam mais de ${TETO_ARQUIVOS} bytes; divida a tarefa.`);
    partes.push(`<arquivo caminho="${p}">\n${readFileSync(p, 'utf8')}\n</arquivo>`);
  }
  return partes.join('\n\n');
}

const FERRAMENTAS = [
  {
    name: 'perguntar',
    description:
      'Delega uma subtarefa a um modelo da GhostCLI (fora do limite da Anthropic) e devolve só a resposta. ' +
      'Use para ler/resumir arquivos grandes (passe os caminhos em `arquivos`: o conteúdo vai direto ao modelo, não ao seu contexto), ' +
      'rascunhar texto ou código, e revisar/auditar como segunda lente (juiz≠gerador). O modelo NÃO tem ferramentas nem acesso ao disco além dos arquivos anexados.',
    inputSchema: {
      type: 'object',
      properties: {
        prompt: { type: 'string', description: 'A tarefa, autocontida.' },
        arquivos: { type: 'array', items: { type: 'string' }, description: 'Caminhos absolutos de arquivos de texto a anexar (até ~600 KB somados).' },
        modelo: { type: 'string', description: `Id do modelo (padrão ${MODELO_PADRAO}). Veja a ferramenta "modelos".` },
        sistema: { type: 'string', description: 'System prompt opcional.' },
        max_tokens: { type: 'integer', description: 'Teto de saída (padrão 8000).' },
      },
      required: ['prompt'],
    },
  },
  {
    name: 'modelos',
    description: 'Lista os ids de modelo disponíveis na GhostCLI.',
    inputSchema: { type: 'object', properties: {} },
  },
];

async function executar(nome, a = {}) {
  if (nome === 'modelos') {
    const r = await chamar('/v1/models');
    return (r.data || []).map((m) => m.id).join('\n');
  }
  if (nome === 'perguntar') {
    if (typeof a.prompt !== 'string' || !a.prompt.trim()) throw new Error('prompt vazio.');
    const ctx = anexos(a.arquivos);
    const conteudo = ctx ? `${ctx}\n\n${a.prompt}` : a.prompt;
    const modelo = a.modelo || MODELO_PADRAO;
    const corpo = { model: modelo, max_tokens: a.max_tokens || 8000, stream: true, messages: [{ role: 'user', content: conteudo }] };
    if (a.sistema) corpo.system = a.sistema;
    const r = await chamar('/v1/messages', corpo);
    const texto = (r.content || []).filter((b) => b.type === 'text').map((b) => b.text).join('\n');
    const u = r.usage || {};
    // A GhostCLI devolve 200 com a resposta cortada quando bate no teto (visto de verdade): avisar.
    const cortada = r.stop_reason === 'max_tokens' ? '\n\n⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.' : '';
    return `${texto}${cortada}\n\n— ${r.model || modelo} via GhostCLI · entrada ${u.input_tokens ?? '?'} / saída ${u.output_tokens ?? '?'} tokens`;
  }
  throw new Error(`ferramenta desconhecida: ${nome}`);
}

function enviar(msg) { process.stdout.write(JSON.stringify(msg) + '\n'); }

createInterface({ input: process.stdin }).on('line', async (linha) => {
  if (!linha.trim()) return;
  let req;
  try { req = JSON.parse(linha); } catch {
    enviar({ jsonrpc: '2.0', id: null, error: { code: -32700, message: 'JSON inválido' } });
    return;
  }
  const { id, method, params } = req;
  if (id === undefined) return; // notificação
  try {
    let result;
    if (method === 'initialize') {
      result = {
        protocolVersion: params?.protocolVersion || '2025-06-18',
        capabilities: { tools: {} },
        serverInfo: { name: 'ghostcli', version: '1.1.0' },
      };
    } else if (method === 'tools/list') {
      result = { tools: FERRAMENTAS };
    } else if (method === 'tools/call') {
      try {
        const texto = await executar(params?.name, params?.arguments);
        result = { content: [{ type: 'text', text: texto }] };
      } catch (e) {
        result = { content: [{ type: 'text', text: `erro: ${e.message}` }], isError: true };
      }
    } else if (method === 'ping') {
      result = {};
    } else {
      enviar({ jsonrpc: '2.0', id, error: { code: -32601, message: `método não suportado: ${method}` } });
      return;
    }
    enviar({ jsonrpc: '2.0', id, result });
  } catch (e) {
    enviar({ jsonrpc: '2.0', id, error: { code: -32603, message: e.message } });
  }
});
