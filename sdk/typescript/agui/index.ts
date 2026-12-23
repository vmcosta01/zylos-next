/**
 * Cliente fino do AG-UI do gateway zylos (F25.1j).
 *
 * O gateway fala AG-UI direto (`POST /api/v1/agui/:bot/run`), então o `HttpAgent` oficial
 * do `@ag-ui/client` e o CopilotKit funcionam sem adaptador. Este pacote só monta a URL e o
 * token e traz os atalhos para os eventos próprios do zylos (aprovação e pergunta).
 */
import { HttpAgent } from "@ag-ui/client";

export interface OpcoesZylos {
  /** Endereço do gateway, por exemplo `http://localhost:3000`. */
  gateway: string;
  /** O bot que atende. */
  bot: string;
  /** Token pessoal (`zyl_...`) ou JWT; sem ele, só no modo local. */
  token?: string;
  /** Conversa (threadId) para continuar. */
  conversa?: string;
  /** Estado compartilhado inicial (CopilotKit `useCoAgent`). */
  estado?: Record<string, unknown>;
}

function cabecalhos(token?: string): Record<string, string> {
  return token ? { Authorization: `Bearer ${token}` } : {};
}

/** Um `HttpAgent` apontado para o bot do zylos. */
export function agenteZylos(o: OpcoesZylos): HttpAgent {
  return new HttpAgent({
    url: `${o.gateway.replace(/\/$/, "")}/api/v1/agui/${encodeURIComponent(o.bot)}/run`,
    headers: cabecalhos(o.token),
    threadId: o.conversa,
    initialState: o.estado,
  });
}

/** Valor do evento `CUSTOM` `zylos.aprovacao_pendente`. */
export interface AprovacaoPendente {
  execucaoId: string;
  chamadas: { id: string; nome: string; argumentos: unknown }[];
  decidir: string;
}

/** Valor do evento `CUSTOM` `zylos.pergunta`. */
export interface Pergunta {
  execucaoId: string;
  pergunta: string;
  opcoes: string[];
  responder: string;
}

async function postar(gateway: string, caminho: string, corpo: unknown, token?: string): Promise<void> {
  const r = await fetch(`${gateway.replace(/\/$/, "")}${caminho}`, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...cabecalhos(token) },
    body: JSON.stringify(corpo),
  });
  if (!r.ok) throw new Error(`zylos ${r.status}: ${await r.text()}`);
}

/**
 * Aprova ou nega as chamadas pendentes; o fluxo AG-UI aberto continua sozinho.
 *
 * Só para clientes anteriores ao AG-UI 1.0. No 1.0 a pausa acaba o pedido: responda com
 * `agente.runAgent({ resume: [{ interruptId, status: "resolved", payload: { approved: true } }] })`.
 */
export function decidir(o: Pick<OpcoesZylos, "gateway" | "token">, a: AprovacaoPendente, aprovado: boolean, motivo?: string): Promise<void> {
  return postar(o.gateway, a.decidir, motivo === undefined ? { aprovar: aprovado } : { aprovar: aprovado, motivo }, o.token);
}

/** Responde à pergunta do agente. */
export function responder(o: Pick<OpcoesZylos, "gateway" | "token">, p: Pergunta, resposta: string): Promise<void> {
  return postar(o.gateway, p.responder, { resposta }, o.token);
}
