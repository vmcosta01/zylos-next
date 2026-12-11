// Para cada repositório: o escritor (gpt-6-astra) analisa o pacote de código e grava o rascunho;
// o revisor (claude-opus-5-5), numa conversa nova, refuta e grava a versão final.
// Uma conversa por pedido, um arquivo por pedido. A chave vem de GHOSTCLI_API_KEY e nunca é impressa.
// Uso: node analisar.mjs [repo...]   (padrão: todos os pacotes; pula o que já existe)
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";

const BASE = "E:/agentes-celular";
const PAC = join(BASE, "_pacotes");
const OUT = join(BASE, "_analises");
const URL = "https://ghostcli.cloud/v1/chat/completions";
const ESCRITOR = "gpt-6-astra[1m]";
const REVISOR = "claude-opus-5-5[1m]";
const RESERVA = "claude-sonnet-5-5[1m]";
const CHAVE = process.env.GHOSTCLI_API_KEY;
if (!CHAVE) { console.error("GHOSTCLI_API_KEY ausente"); process.exit(2); }
mkdirSync(OUT, { recursive: true });

const pedidoEscritor = readFileSync(join(BASE, "_ferramentas/pedido-escritor.md"), "utf8");
const pedidoRevisor = readFileSync(join(BASE, "_ferramentas/pedido-revisor.md"), "utf8");

async function chamar(modelo, conteudo, tentativas = Number(process.env.TENTATIVAS || 4)) {
  for (let t = 1; t <= tentativas; t++) {
    try {
      // Com streaming: sem ele, pedido grande voltou com conteúdo vazio (1 token).
      const r = await fetch(URL, {
        method: "POST",
        headers: { "content-type": "application/json", authorization: `Bearer ${CHAVE}` },
        body: JSON.stringify({ model: modelo, max_tokens: Number(process.env.MAX_TOKENS || 3500), stream: true,
          stream_options: { include_usage: true }, messages: [{ role: "user", content: conteudo }] }),
        signal: AbortSignal.timeout(900_000),
      });
      let txt = "", j = { usage: null };
      const corpo = await r.text();
      for (const linha of corpo.split("\n")) {
        if (!linha.startsWith("data:")) continue;
        const d = linha.slice(5).trim();
        if (d === "[DONE]") break;
        try {
          const ev = JSON.parse(d);
          txt += ev?.choices?.[0]?.delta?.content || "";
          if (ev.usage) j.usage = ev.usage;
        } catch { /* linha parcial */ }
      }
      if (!txt) j = { ...j, bruto: corpo.slice(0, 300) };
      if (r.ok && txt) return { txt, uso: j.usage };
      console.log(`  ${modelo} tentativa ${t}: HTTP ${r.status} usage=${JSON.stringify(j?.usage)} bruto=${JSON.stringify(j?.bruto)}`);
    } catch (e) { console.log(`  ${modelo} tentativa ${t}: ${e.message}`); }
    await new Promise((s) => setTimeout(s, 15_000 * t));
  }
  throw new Error(`${modelo} falhou nas ${tentativas} tentativas`);
}

// A GhostCLI corta respostas longas (o provedor encerra sem conteúdo), então cada análise sai em
// 3 pedidos curtos, um por grupo de seções, e a revisão também. Cada pedido é uma conversa nova.
const GRUPOS = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];

async function um(repo) {
  const pacote = readFileSync(join(PAC, `${repo}.txt`), "utf8");
  const fin = join(OUT, `${repo}.md`);
  if (existsSync(fin)) return;
  const finais = [];
  for (const [i, g] of GRUPOS.entries()) {
    const rasc = join(OUT, `${repo}.rascunho-${i + 1}.md`), rev = join(OUT, `${repo}.revisado-${i + 1}.md`);
    const so = `\n\nNESTE PEDIDO, escreva SÓ as seções ${g.join(", ")} (com os títulos numerados), no máximo ~900 palavras.`;
    if (!existsSync(rasc)) {
      const t0 = Date.now();
      const pedido = `${pedidoEscritor}${so}\n\n# PACOTE\n\n${pacote}`;
      let quem = ESCRITOR, r;
      try { r = await chamar(ESCRITOR, pedido, 3); }
      catch { quem = RESERVA; r = await chamar(RESERVA, pedido); }
      writeFileSync(rasc, `<!-- escritor: ${quem} -->\n${r.txt}`);
      console.log(`${repo} g${i + 1}: rascunho por ${quem} (${Math.round((Date.now() - t0) / 1000)} s)`);
    }
    if (!existsSync(rev)) {
      const t0 = Date.now();
      const rascunho = readFileSync(rasc, "utf8");
      const quem = (rascunho.match(/<!-- escritor: (.*?) -->/) || [])[1] || ESCRITOR;
      const r = await chamar(REVISOR, `${pedidoRevisor}\n\nO rascunho cobre só as seções ${g.join(", ")}; devolva só elas corrigidas, mais a seção Revisão curta.\n\n# RASCUNHO\n\n${rascunho}\n\n# PACOTE\n\n${pacote}`);
      writeFileSync(rev, `<!-- escritor: ${quem}; revisor: ${REVISOR} -->\n${r.txt}`);
      console.log(`${repo} g${i + 1}: revisado (${Math.round((Date.now() - t0) / 1000)} s)`);
    }
    finais.push(readFileSync(rev, "utf8"));
  }
  writeFileSync(fin, `# ${repo}\n\n${finais.join("\n\n")}\n`);
  console.log(`${repo}: pronto`);
}

const repos = process.argv.slice(2).length ? process.argv.slice(2)
  : readdirSync(PAC).filter((f) => f.endsWith(".txt")).map((f) => f.replace(/\.txt$/, ""));
// 3 de cada vez, para não sobrecarregar o provedor.
const fila = [...repos];
await Promise.all([0, 1, 2].map(async () => {
  while (fila.length) {
    const r = fila.shift();
    try { await um(r); } catch (e) { console.log(`${r}: ERRO ${e.message}`); }
  }
}));
console.log("FIM");
