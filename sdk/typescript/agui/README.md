# @zylos/agui

Cliente fino e opcional do AG-UI do gateway zylos, para apps de terceiros. Não faz parte do
sistema (que é todo em Rust) e nada depende dele: qualquer app pode usar direto o `HttpAgent`
do `@ag-ui/client` oficial com a URL `/api/v1/agui/:bot/run`. O gateway fala AG-UI direto
(`POST /api/v1/agui/:bot/run`), então o `HttpAgent` oficial e o CopilotKit funcionam sem
adaptador. Este pacote só monta a URL e o token e traz atalhos para os eventos próprios do
zylos (aprovação e pergunta).

## O que o zylos entende do CopilotKit

| CopilotKit | AG-UI | No zylos |
| --- | --- | --- |
| `useCopilotAction` / ferramenta do frontend | `tools` | O modelo vê a ferramenta junto com as do bot. Quando a chama, a execução termina com `TOOL_CALL_*`; o CopilotKit roda o handler e manda o resultado no próximo pedido. |
| `useCoAgent` (estado) | `state`, `STATE_SNAPSHOT`, `STATE_DELTA` | O estado vai no prompt de sistema; o modelo muda chaves com `estado.atualizar` e cada mudança volta num `STATE_DELTA`. O snapshot traz também `gasto`, `plano` e `pendentes` do zylos. |
| `useCopilotReadable` | `context` | Vai no prompt de sistema. |
| `threadId` | `threadId` | Conversa do zylos. |

## Com o CopilotKit (Next.js)

```ts
// app/api/copilotkit/route.ts
import { CopilotRuntime, ExperimentalEmptyAdapter, copilotRuntimeNextJSAppRouterEndpoint } from "@copilotkit/runtime";
import { agenteZylos } from "@zylos/agui";

const runtime = new CopilotRuntime({
  agents: { zylos: agenteZylos({ gateway: process.env.ZYLOS_URL!, bot: "assistente", token: process.env.ZYLOS_TOKEN }) },
});

export const POST = (req: Request) =>
  copilotRuntimeNextJSAppRouterEndpoint({ runtime, serviceAdapter: new ExperimentalEmptyAdapter(), endpoint: "/api/copilotkit" })
    .handleRequest(req);
```

```tsx
// app/page.tsx
"use client";
import { CopilotKit, useCoAgent, useCopilotAction } from "@copilotkit/react-core";
import { CopilotChat } from "@copilotkit/react-ui";

function Tela() {
  const { state } = useCoAgent<{ tema: string }>({ name: "zylos", initialState: { tema: "claro" } });
  useCopilotAction({
    name: "mudarCor",
    description: "Muda a cor do fundo da página.",
    parameters: [{ name: "cor", type: "string", required: true }],
    handler: ({ cor }) => { document.body.style.background = cor; return `fundo ${cor}`; },
  });
  return <div data-tema={state.tema}><CopilotChat /></div>;
}

export default function Pagina() {
  return <CopilotKit runtimeUrl="/api/copilotkit" agent="zylos"><Tela /></CopilotKit>;
}
```

## Só com o `@ag-ui/client`

```ts
import { agenteZylos } from "@zylos/agui";

const agente = agenteZylos({ gateway: "http://localhost:3000", bot: "assistente", estado: { tema: "claro" } });
agente.addMessage({ id: "1", role: "user", content: "Mude o tema" });
await agente.runAgent();
// O bot parou para pedir aprovação? A resposta vai num pedido novo.
for (const pausa of agente.pendingInterrupts) {
  await agente.runAgent({ resume: [{ interruptId: pausa.id, status: "resolved", payload: { approved: true } }] });
}
console.log(agente.state.tema);
```

Isso é o AG-UI 1.0 (`@ag-ui/client` 1.0 ou mais novo). Com um cliente mais antigo o fluxo fica
aberto durante a pausa: ouça `zylos.aprovacao_pendente` em `onCustomEvent` e chame `decidir`.

## Teste de compatibilidade

`teste/compat.mjs` (cliente `@ag-ui/client`) e `teste/copilotkit.mjs` (`CopilotRuntime` +
`CopilotKitCore`, o núcleo do `<CopilotKit>`) rodam contra o gateway de teste com os bots
`copiloto` e `cauteloso` e o provedor falso:

```bash
cargo run -p zylos-e2e --example modelo_falso -- 8790 &
cargo run -p zylos-e2e --example servidor_agui -- http://127.0.0.1:8790/v1 8791 &
cd sdk/typescript/agui && npm install && ZYLOS_URL=http://127.0.0.1:8791 npm run teste
```

A telemetria do CopilotKit fica desligada no teste (`COPILOTKIT_TELEMETRY_DISABLED`).
