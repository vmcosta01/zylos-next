import { Component, createSignal, For, onMount, Show } from "solid-js";
import {
  answerRun,
  cancelRun,
  decideRun,
  getRun,
  listBots,
  sendPrompt,
  type BotInfo,
  type RunSummary,
} from "../ipc";

interface Message {
  role: "user" | "assistant" | "tool" | "error";
  content: string;
}

const FIM = ["concluida", "falhou", "cancelada"];
const INTERVALO_MS = 500;

const esperar = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Um id de conversa por janela: o bot lembra das mensagens anteriores desta sessão. */
const conversaId = `desktop-${Date.now().toString(36)}`;

const ChatPanel: Component = () => {
  const [bots, setBots] = createSignal<BotInfo[]>([]);
  const [bot, setBot] = createSignal("");
  const [botsErro, setBotsErro] = createSignal<string | null>(null);
  const [messages, setMessages] = createSignal<Message[]>([]);
  const [input, setInput] = createSignal("");
  const [running, setRunning] = createSignal<RunSummary | null>(null);
  const [answer, setAnswer] = createSignal("");

  const add = (m: Message) => setMessages((prev) => [...prev, m]);

  const carregarBots = async () => {
    try {
      const lista = (await listBots()).filter((b) => !b.problema);
      setBots(lista);
      setBotsErro(lista.length ? null : "Nenhum bot pronto. Crie um no cockpit ou em ~/.zylos/bots.");
      if (!bot() && lista.length) setBot(lista[0].nome);
    } catch (e) {
      setBotsErro(`Não deu para listar os bots: ${e}`);
    }
  };

  onMount(carregarBots);

  /** Acompanha a execução até terminar, mostrando cada ferramenta chamada. */
  const acompanhar = async (runId: string) => {
    let vistos = 0;
    for (;;) {
      let r: RunSummary;
      try {
        r = await getRun(runId);
      } catch (e) {
        add({ role: "error", content: `${e}` });
        setRunning(null);
        return;
      }
      for (const p of r.passos.slice(vistos)) add({ role: "tool", content: p });
      vistos = Math.max(vistos, r.passos.length);
      setRunning(r);
      if (FIM.includes(r.estado)) {
        if (r.resposta) add({ role: "assistant", content: r.resposta });
        else add({ role: "error", content: `Execução ${r.estado}: ${r.erro ?? "sem resposta"}` });
        setRunning(null);
        return;
      }
      await esperar(INTERVALO_MS);
    }
  };

  const handleSend = async () => {
    const text = input().trim();
    if (!text || running() || !bot()) return;
    add({ role: "user", content: text });
    setInput("");
    try {
      const ack = await sendPrompt(text, bot(), conversaId);
      setRunning({ id: ack.run_id, estado: "pendente", resposta: null, erro: null, pendentes: [], passos: [] });
      await acompanhar(ack.run_id);
    } catch (e) {
      add({ role: "error", content: `${e}` });
      setRunning(null);
    }
  };

  const decidir = async (aprovar: boolean) => {
    const r = running();
    if (!r) return;
    try {
      await decideRun(r.id, aprovar);
      add({ role: "tool", content: aprovar ? "✓ aprovado" : "✗ recusado" });
    } catch (e) {
      add({ role: "error", content: `${e}` });
    }
  };

  const responder = async (texto: string) => {
    const r = running();
    if (!r || !texto.trim()) return;
    try {
      await answerRun(r.id, texto.trim());
      add({ role: "user", content: texto.trim() });
      setAnswer("");
    } catch (e) {
      add({ role: "error", content: `${e}` });
    }
  };

  const cancelar = async () => {
    const r = running();
    if (r) await cancelRun(r.id).catch((e) => add({ role: "error", content: `${e}` }));
  };

  const handleKeyDown = (e: KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const cor = (role: Message["role"]) =>
    role === "user" ? "#3b82f6" : role === "error" ? "#7f1d1d" : role === "tool" ? "#1e293b" : "#334155";

  const botao = (bg: string) => ({
    padding: "8px 14px",
    "border-radius": "8px",
    border: "none",
    background: bg,
    color: "#fff",
    cursor: "pointer",
    "font-weight": "600",
    "font-size": "13px",
  });

  const campo = {
    flex: "1",
    padding: "10px 14px",
    "border-radius": "8px",
    border: "1px solid #475569",
    background: "#1e293b",
    color: "#e2e8f0",
    outline: "none",
    "font-size": "14px",
  };

  return (
    <div style={{ display: "flex", "flex-direction": "column", flex: "1", overflow: "hidden" }}>
      <div style={{ padding: "8px 16px", "border-bottom": "1px solid #334155", display: "flex", gap: "8px", "align-items": "center" }}>
        <span style={{ color: "#94a3b8", "font-size": "13px" }}>Bot</span>
        <select
          value={bot()}
          onChange={(e) => setBot(e.currentTarget.value)}
          disabled={!!running()}
          style={{ ...campo, flex: "0 1 260px", padding: "6px 10px" }}
        >
          <For each={bots()}>{(b) => <option value={b.nome}>{b.nome_exibicao ?? b.nome}</option>}</For>
        </select>
        <button onClick={carregarBots} style={botao("#475569")}>Atualizar</button>
        <Show when={botsErro()}>
          <span style={{ color: "#fca5a5", "font-size": "13px" }}>{botsErro()}</span>
        </Show>
      </div>

      <div style={{ flex: "1", overflow: "auto", padding: "16px", display: "flex", "flex-direction": "column", gap: "8px" }}>
        <For each={messages()}>
          {(msg) => (
            <div style={{
              "align-self": msg.role === "user" ? "flex-end" : "flex-start",
              background: cor(msg.role),
              color: msg.role === "tool" ? "#94a3b8" : "#fff",
              padding: msg.role === "tool" ? "4px 10px" : "10px 14px",
              "border-radius": "12px",
              "max-width": "75%",
              "word-break": "break-word",
              "white-space": "pre-wrap",
              "font-family": msg.role === "tool" ? "monospace" : "inherit",
              "font-size": msg.role === "tool" ? "12px" : "14px",
              "line-height": "1.5",
            }}>
              {msg.content}
            </div>
          )}
        </For>

        <Show when={running()?.estado === "aguardando_aprovacao"}>
          <div style={{ background: "#78350f", color: "#fff", padding: "12px", "border-radius": "12px", "max-width": "75%" }}>
            <For each={running()!.pendentes}>
              {(p) => (
                <div style={{ "margin-bottom": "8px", "font-size": "13px" }}>
                  O bot quer usar <b>{p.ferramenta}</b> com <code>{JSON.stringify(p.argumentos)}</code>
                </div>
              )}
            </For>
            <div style={{ display: "flex", gap: "8px" }}>
              <button onClick={() => decidir(true)} style={botao("#16a34a")}>Aprovar</button>
              <button onClick={() => decidir(false)} style={botao("#dc2626")}>Recusar</button>
            </div>
          </div>
        </Show>

        <Show when={running()?.estado === "aguardando_resposta"}>
          <div style={{ background: "#1e3a8a", color: "#fff", padding: "12px", "border-radius": "12px", "max-width": "75%" }}>
            <div style={{ "margin-bottom": "8px" }}>
              {running()!.pendentes.find((p) => p.pergunta)?.pergunta ?? "O bot fez uma pergunta."}
            </div>
            <div style={{ display: "flex", gap: "6px", "flex-wrap": "wrap", "margin-bottom": "8px" }}>
              <For each={running()!.pendentes.find((p) => p.opcoes)?.opcoes ?? []}>
                {(op) => <button onClick={() => responder(op)} style={botao("#3b82f6")}>{op}</button>}
              </For>
            </div>
            <div style={{ display: "flex", gap: "8px" }}>
              <input
                type="text"
                value={answer()}
                onInput={(e) => setAnswer(e.currentTarget.value)}
                onKeyDown={(e) => e.key === "Enter" && responder(answer())}
                placeholder="Sua resposta..."
                style={campo}
              />
              <button onClick={() => responder(answer())} style={botao("#3b82f6")}>Responder</button>
            </div>
          </div>
        </Show>
      </div>

      <div style={{ padding: "12px 16px", "border-top": "1px solid #334155", display: "flex", gap: "8px" }}>
        <input
          type="text"
          value={input()}
          onInput={(e) => setInput(e.currentTarget.value)}
          onKeyDown={handleKeyDown}
          placeholder={bot() ? `Mensagem para ${bot()}...` : "Escolha um bot"}
          disabled={!!running() || !bot()}
          style={campo}
        />
        <Show
          when={running()}
          fallback={
            <button onClick={handleSend} disabled={!input().trim() || !bot()} style={botao("#3b82f6")}>
              Enviar
            </button>
          }
        >
          <button onClick={cancelar} style={botao("#dc2626")}>Parar</button>
        </Show>
      </div>
    </div>
  );
};

export default ChatPanel;
