// O CopilotKit oficial com o zylos como agente AG-UI, sem adaptador (F25.1j).
//
// Sobe o `CopilotRuntime` (o mesmo que um app Next.js monta em /api/copilotkit) com
// `agents: { zylos: agenteZylos(...) }` e conversa com ele pelo `CopilotKitCore`, o núcleo
// que o `<CopilotKit>` do React usa por baixo: ferramenta do frontend com handler e
// continuação automática, estado compartilhado e contexto.
//
//   ZYLOS_URL=http://127.0.0.1:8791 node --experimental-strip-types teste/copilotkit.mjs
import assert from "node:assert/strict";
import http from "node:http";

// Nada sai desta máquina: telemetria do CopilotKit desligada antes de carregar o pacote.
process.env.COPILOTKIT_TELEMETRY_DISABLED = "true";
// O CopilotKitCore só conecta ao runtime num navegador: o mínimo de `window` que ele lê.
globalThis.window ??= { location: { origin: "http://localhost", href: "http://localhost/" } };
const { CopilotRuntime, ExperimentalEmptyAdapter, copilotRuntimeNodeHttpEndpoint } = await import("@copilotkit/runtime");
const { CopilotKitCore } = await import("@copilotkit/core");
const { z } = await import("zod");
const { agenteZylos } = await import("../index.ts");

const gateway = process.env.ZYLOS_URL ?? "http://127.0.0.1:8791";
const runtime = new CopilotRuntime({
  agents: { zylos: agenteZylos({ gateway, bot: "copiloto" }) },
  threads: { access: "open" },
});
const handler = copilotRuntimeNodeHttpEndpoint({
  endpoint: "/copilotkit",
  runtime,
  serviceAdapter: new ExperimentalEmptyAdapter(),
});
const servidor = http.createServer(handler);
await new Promise((r) => servidor.listen(0, "127.0.0.1", r));
const runtimeUrl = `http://127.0.0.1:${servidor.address().port}/copilotkit`;

async function ate(cond, ms = 10000) {
  const fim = Date.now() + ms;
  while (Date.now() < fim) {
    const v = cond();
    if (v) return v;
    await new Promise((r) => setTimeout(r, 50));
  }
  throw new Error("tempo esgotado esperando a condição");
}

async function nucleo(tools = []) {
  const core = new CopilotKitCore({ runtimeUrl, runtimeTransport: "single", tools });
  const agente = await ate(() => core.getAgent("zylos"));
  return { core, agente };
}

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

await caso("CopilotKit → runtime → zylos: o texto do agente volta", async () => {
  const { core, agente } = await nucleo();
  agente.addMessage({ id: "u1", role: "user", content: "Olá" });
  await core.runAgent({ agent: agente });
  assert.match(agente.messages.at(-1).content, /^Contexto: /);
});

await caso("ferramenta do frontend: o handler roda e o CopilotKit continua com o resultado", async () => {
  const chamadas = [];
  const { core, agente } = await nucleo([{
    name: "mudarCor",
    description: "Muda a cor do fundo da página.",
    parameters: z.object({ cor: z.string() }),
    handler: async ({ cor }) => {
      chamadas.push(cor);
      return `fundo ${cor}`;
    },
  }]);
  agente.addMessage({ id: "u1", role: "user", content: "Troque a cor do fundo" });
  await core.runAgent({ agent: agente });
  await ate(() => agente.messages.at(-1)?.content === "Feito: fundo azul");
  assert.deepEqual(chamadas, ["azul"]);
});

await caso("estado compartilhado: o agente muda e o CopilotKit vê", async () => {
  const { core, agente } = await nucleo();
  agente.setState({ tema: "claro" });
  agente.addMessage({ id: "u1", role: "user", content: "Mude o tema" });
  await core.runAgent({ agent: agente });
  assert.equal(agente.state.tema, "escuro");
});

servidor.close();
console.log(falhas ? `${falhas} caso(s) falharam` : "todos os casos passaram");
process.exit(falhas ? 1 : 0);
