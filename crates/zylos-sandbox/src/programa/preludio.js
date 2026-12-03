const __M = "\x1eZYLOS ";
let __fila = [], __seq = 0, __agendado = false;
const __pend = new Map();
function __enviar(o) { std.out.puts(__M + JSON.stringify(o) + "\n"); std.out.flush(); }
function __receber() {
  const l = std.in.getline();
  if (l === null) throw new Error("o zylos não respondeu (tempo total do programa esgotado)");
  return JSON.parse(l);
}
class ErroFerramenta extends Error {
  constructor(ferramenta, mensagem) { super(ferramenta + ": " + mensagem); this.name = "ErroFerramenta"; this.ferramenta = ferramenta; }
}
function __despachar() {
  __agendado = false;
  const lote = __fila; __fila = [];
  if (!lote.length) return;
  __enviar({ t: "chamar", lote: lote.map(c => ({ id: c.id, nome: c.nome, args: c.args })) });
  const r = __receber();
  for (const x of r.lote) {
    const c = __pend.get(x.id); __pend.delete(x.id);
    if (!c) continue;
    if (x.ok) c.res(x.valor);
    else { const e = new ErroFerramenta(c.nome, x.erro); e.stack = c.origem; c.rej(e); }
  }
}
function __chamar(nome, args) {
  return new Promise((res, rej) => {
    const id = ++__seq;
    __fila.push({ id, nome, args: args === undefined ? {} : args });
    __pend.set(id, { res, rej, nome, origem: new Error().stack });
    if (!__agendado) { __agendado = true; Promise.resolve().then(__despachar); }
  });
}
function __caminho(p) {
  return new Proxy(function () {}, {
    get(_, k) {
      if (typeof k !== "string" || k === "then") return undefined;
      return __caminho(p + "." + k);
    },
    apply(_, __, a) { return __chamar(p, a[0]); },
  });
}
const __especiais = {
  paralelo: (lista) => Promise.all(lista.map(f => (typeof f === "function" ? f() : f))),
};
globalThis.zylos = new Proxy({}, {
  get(_, k) {
    if (typeof k !== "string" || k === "then") return undefined;
    if (k in __especiais) return __especiais[k];
    return __caminho(k);
  },
});
globalThis.ErroFerramenta = ErroFerramenta;
// Só as linhas do programa do modelo, com o número certo (o prelúdio some da pilha).
function __pilha(e) {
  const t = String((e && e.stack) || "");
  return t.split("\n").filter(l => {
    const m = l.match(/programa\.js:(\d+)/);
    return !m || Number(m[1]) > __LINHAS;
  }).map(l => l.replace(/\S*programa\.js:(\d+)/, (_, n) => "programa.js:" + (Number(n) - __LINHAS))).join("\n");
}
function __terminar(o) { __enviar(o); try { __receber(); } catch (_) {} }
