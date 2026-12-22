// Compatibilidade do AG-UI do zylos com o cliente oficial `@ag-ui/client` (F25.1j).
//
// Precisa do gateway de teste no ar (veja tests/zylos-e2e/examples/servidor_agui.rs):
//   ZYLOS_URL=http://127.0.0.1:8791 npm run teste
//
// O HttpAgent valida cada evento (ordem, campos e tipos) e aplica STATE_SNAPSHOT/STATE_DELTA
// ao próprio estado: se o zylos sair do protocolo, o teste quebra aqui.
import assert from "node:assert/strict";
import { agenteZylos } from "../index.ts";

const gateway = process.env.ZYLOS_URL ?? "http://127.0.0.1:8791";
let falhas = 0;

async function caso(nome, f) {
  try {
    await f();
    console.log(`ok   ${nome}`);
  } catch (e) {
    falhas++;
    console.log(`FALHOU ${nome}\n  ${e?.stack ?? e}`);
  }
}

const mudarCor = {
  name: "mudarCor",
  description: "Muda a cor do fundo da página.",
  parameters: { type: "object", properties: { cor: { type: "string" } }, required: ["cor"] },
};

await caso("conversa simples: texto e fim", async () => {
  const a = agenteZylos({ gateway, bot: "copiloto" });
  a.addMessage({ id: "u1", role: "user", content: "Olá" });
  const tipos = [];
  const r = await a.runAgent({}, { onEvent: ({ event }) => void tipos.push(event.type) });
  assert.equal(tipos[0], "RUN_STARTED");
  assert.equal(tipos.at(-1), "RUN_FINISHED");
  assert.ok(tipos.includes("TEXT_MESSAGE_CONTENT"));
  const ultima = a.messages.at(-1);
  assert.equal(ultima.role, "assistant");
  assert.match(ultima.content, /^Contexto: /);
  assert.ok(r.newMessages.length >= 1);
});

await caso("ferramenta do cliente (useCopilotAction): chamada, resultado e resposta", async () => {
  const a = agenteZylos({ gateway, bot: "copiloto" });
  a.addMessage({ id: "u1", role: "user", content: "Troque a cor do fundo" });
  const chamadas = [];
  await a.runAgent({ tools: [mudarCor] }, {
    onToolCallEndEvent: ({ toolCallName, toolCallArgs }) => void chamadas.push({ toolCallName, toolCallArgs }),
  });
  assert.equal(chamadas.length, 1);
  assert.equal(chamadas[0].toolCallName, "mudarCor");
  assert.deepEqual(chamadas[0].toolCallArgs, { cor: "azul" });
  // O HttpAgent guardou a mensagem do assistente com a chamada.
  const pedido = a.messages.find((m) => m.role === "assistant" && m.toolCalls?.length);
  assert.ok(pedido, JSON.stringify(a.messages));
  // O cliente roda a ferramenta e devolve o resultado.
  a.addMessage({ id: "t1", role: "tool", toolCallId: pedido.toolCalls[0].id, content: "fundo azul" });
  await a.runAgent({ tools: [mudarCor] });
  assert.equal(a.messages.at(-1).content, "Feito: fundo azul");
});

await caso("estado compartilhado (useCoAgent): vai, o agente muda, volta pelo STATE_DELTA", async () => {
  const a = agenteZylos({ gateway, bot: "copiloto", estado: { tema: "claro", itens: ["a"] } });
  a.addMessage({ id: "u1", role: "user", content: "Mude o tema" });
  const deltas = [];
  await a.runAgent({}, { onStateDeltaEvent: ({ event }) => void deltas.push(event.delta) });
  assert.equal(a.state.tema, "escuro");
  assert.deepEqual(a.state.itens, ["a"]);
  assert.equal(a.state.bot, "copiloto");
  assert.ok(deltas.some((d) => d.some((op) => op.path === "/tema")));
});

await caso("contexto da tela (useCopilotReadable) chega ao modelo", async () => {
  const a = agenteZylos({ gateway, bot: "copiloto", estado: { carrinho: 2 } });
  a.addMessage({ id: "u1", role: "user", content: "O que você vê?" });
  await a.runAgent({ context: [{ description: "pagina", value: "checkout" }] });
  const t = a.messages.at(-1).content;
  assert.match(t, /^Contexto: checkout \| Estado: /);
  assert.match(t, /"carrinho":2/);
});

await caso("mesma conversa em dois pedidos (threadId)", async () => {
  const a = agenteZylos({ gateway, bot: "copiloto", conversa: "conversa-compat" });
  a.addMessage({ id: "u1", role: "user", content: "Olá" });
  await a.runAgent();
  a.addMessage({ id: "u2", role: "user", content: "De novo" });
  const ini = [];
  await a.runAgent({}, { onRunStartedEvent: ({ event }) => void ini.push(event.threadId) });
  assert.deepEqual(ini, ["conversa-compat"]);
});

console.log(falhas ? `${falhas} caso(s) falharam` : "todos os casos passaram");
process.exit(falhas ? 1 : 0);
