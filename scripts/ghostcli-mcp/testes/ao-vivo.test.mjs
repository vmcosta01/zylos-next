// Teste contra a GhostCLI DE VERDADE. Só roda com GHOSTCLI_API_KEY (no CI: runner do PC do Victor,
// porque a chave só aceita o IP dele). Sem chave, pula. Gasta poucos tokens (respostas de até 200).
// Além do caminho feliz, confere que as falhas gravadas em falhas-reais.json continuam iguais na
// GhostCLI: se ela mudar o formato do erro, este teste avisa antes de os testes sem chave mentirem.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { subir } from './cliente.mjs';

const CHAVE = process.env.GHOSTCLI_API_KEY;
const BASE = process.env.GHOSTCLI_BASE_URL || 'https://ghostcli.cloud';
const pular = CHAVE ? false : 'sem GHOSTCLI_API_KEY';
const FALHAS = Object.fromEntries(JSON.parse(readFileSync(new URL('./falhas-reais.json', import.meta.url), 'utf8')).casos.map((c) => [c.nome, c]));

test('ao vivo: modelos lista o modelo padrão', { skip: pular }, async () => {
  const c = subir({ GHOSTCLI_API_KEY: CHAVE, GHOSTCLI_TIMEOUT_MS: '120000' });
  try {
    const r = await c.chamar('modelos', {});
    assert.equal(r.erro, false, r.texto);
    assert.ok(r.texto.split('\n').includes('claude-sonnet-5-5'), r.texto);
  } finally { c.fechar(); }
});

test('ao vivo: perguntar responde pela GhostCLI', { skip: pular, timeout: 180_000 }, async () => {
  const c = subir({ GHOSTCLI_API_KEY: CHAVE, GHOSTCLI_TIMEOUT_MS: '150000' });
  try {
    const r = await c.chamar('perguntar', { prompt: 'Responda só com a palavra OK.', max_tokens: 200 });
    assert.equal(r.erro, false, r.texto);
    assert.match(r.texto, /OK/i);
    assert.match(r.texto, /via GhostCLI · entrada \d+ \/ saída \d+ tokens/);
    assert.ok(!r.texto.includes(CHAVE), 'a chave vazou');
  } finally { c.fechar(); }
});

test('ao vivo: modelo inexistente vira erro com dica pelo servidor', { skip: pular }, async () => {
  const c = subir({ GHOSTCLI_API_KEY: CHAVE, GHOSTCLI_TIMEOUT_MS: '120000' });
  try {
    const r = await c.chamar('perguntar', { prompt: 'x', modelo: 'modelo-que-nao-existe', max_tokens: 5 });
    assert.equal(r.erro, true, r.texto);
    for (const t of FALHAS.modelo_inexistente.esperado) assert.ok(r.texto.includes(t), `faltou "${t}" em: ${r.texto}`);
  } finally { c.fechar(); }
});

// As falhas gravadas, refeitas direto na API: status e mensagem têm de bater com o arquivo.
const REFAZER = {
  chave_invalida: { caminho: '/v1/messages', chave: 'gcli-chave-falsa-000', corpo: { model: 'claude-sonnet-5-5', max_tokens: 5, messages: [{ role: 'user', content: 'oi' }] } },
  sem_cabecalho_de_chave: { caminho: '/v1/messages', chave: null, corpo: { model: 'claude-sonnet-5-5', max_tokens: 5, messages: [{ role: 'user', content: 'oi' }] } },
  mensagens_vazias: { caminho: '/v1/messages', corpo: { model: 'claude-sonnet-5-5', max_tokens: 5, messages: [] } },
  json_invalido: { caminho: '/v1/messages', bruto: '{"model":' },
  rota_inexistente: { caminho: '/v1/nao-existe', corpo: { model: 'claude-sonnet-5-5', max_tokens: 5, messages: [{ role: 'user', content: 'oi' }] } },
};

for (const [nome, p] of Object.entries(REFAZER)) {
  test(`ao vivo: a falha gravada "${nome}" continua igual na GhostCLI`, { skip: pular }, async () => {
    const k = p.chave === undefined ? CHAVE : p.chave;
    const headers = { 'anthropic-version': '2023-06-01', 'content-type': 'application/json' };
    if (k) Object.assign(headers, { 'x-api-key': k, authorization: `Bearer ${k}` });
    const r = await fetch(BASE + p.caminho, { method: 'POST', headers, body: p.bruto ?? JSON.stringify(p.corpo) });
    const gravada = FALHAS[nome].resposta;
    const real = await r.text();
    assert.equal(r.status, gravada.status, `status mudou: ${real.slice(0, 300)}`);
    assert.equal(JSON.parse(real).error.message, JSON.parse(gravada.body).error.message, 'mensagem de erro mudou');
  });
}
