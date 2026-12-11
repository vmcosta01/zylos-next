// Comparativo dos agentes de celular: 3 partes (A, B, C), cada uma escrita pelo gpt-6-astra e revisada
// pelo claude-opus-5-5 em conversa nova. A chave vem de GHOSTCLI_API_KEY e nunca é impressa.
import { readFileSync, writeFileSync, existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

const BASE = "E:/agentes-celular";
const AN = join(BASE, "_analises");
const URL = "https://ghostcli.cloud/v1/chat/completions";
const ESCRITOR = "gpt-6-astra[1m]", REVISOR = "claude-opus-5-5[1m]", RESERVA = "claude-sonnet-5-5[1m]";
const CHAVE = process.env.GHOSTCLI_API_KEY;

async function chamar(modelo, conteudo, tentativas = 3) {
  for (let t = 1; t <= tentativas; t++) {
    try {
      const r = await fetch(URL, {
        method: "POST",
        headers: { "content-type": "application/json", authorization: `Bearer ${CHAVE}` },
        body: JSON.stringify({ model: modelo, max_tokens: 4000, stream: true, messages: [{ role: "user", content: conteudo }] }),
        signal: AbortSignal.timeout(900_000),
      });
      let txt = "";
      for (const l of (await r.text()).split("\n")) {
        if (!l.startsWith("data:")) continue;
        const d = l.slice(5).trim();
        if (d === "[DONE]") break;
        try { txt += JSON.parse(d)?.choices?.[0]?.delta?.content || ""; } catch { /* parcial */ }
      }
      if (txt) return txt;
      console.log(`  ${modelo} tentativa ${t}: vazio (HTTP ${r.status})`);
    } catch (e) { console.log(`  ${modelo} tentativa ${t}: ${e.message}`); }
    await new Promise((s) => setTimeout(s, 15_000 * t));
  }
  throw new Error(`${modelo} falhou`);
}

const pedido = readFileSync(join(BASE, "_ferramentas/pedido-comparativo.md"), "utf8");
const analises = readdirSync(AN).filter((f) => f.endsWith(".md") && !/rascunho|revisado|^_/.test(f))
  .map((f) => `\n\n######## ANÁLISE: ${f.replace(/\.md$/, "")} ########\n\n${readFileSync(join(AN, f), "utf8")}`).join("");
const artemis = readFileSync("E:/zylos-d4/evals/mobile/artemis-resultado.md", "utf8");
const material = `# MATERIAL\n${analises}\n\n######## artemis-resultado.md ########\n\n${artemis}`;

const partes = { A: "Escreva SÓ a seção A (tabela comparativa) e uma linha de legenda.", B: "Escreva SÓ a seção B, no máximo ~1200 palavras.", C: "Escreva SÓ a seção C (itens F53.x), entre 8 e 14 itens, no máximo ~1500 palavras." };
for (const [k, so] of Object.entries(partes)) {
  const rasc = join(AN, `_comparativo-${k}.rascunho.md`), rev = join(AN, `_comparativo-${k}.md`);
  if (!existsSync(rasc)) {
    let quem = ESCRITOR, txt;
    try { txt = await chamar(ESCRITOR, `${pedido}\n\nNESTE PEDIDO: ${so}\n\n${material}`); }
    catch { quem = RESERVA; txt = await chamar(RESERVA, `${pedido}\n\nNESTE PEDIDO: ${so}\n\n${material}`); }
    writeFileSync(rasc, `<!-- escritor: ${quem} -->\n${txt}`);
    console.log(`${k}: rascunho por ${quem}`);
  }
  if (!existsSync(rev)) {
    const rascunho = readFileSync(rasc, "utf8");
    const txt = await chamar(REVISOR, `Você é revisor adversarial. Abaixo estão o pedido original, um RASCUNHO da parte ${k} escrito por outro modelo e o material de origem. Confira cada afirmação e âncora contra o material; corte o que não tem apoio, corrija o que está errado, acrescente o que faltou e importa. Devolva só a parte ${k} FINAL corrigida, seguida de uma seção curta "Revisão da parte ${k}" com as correções feitas.\n\n# PEDIDO ORIGINAL\n\n${pedido}\n\n# RASCUNHO\n\n${rascunho}\n\n${material}`);
    writeFileSync(rev, `<!-- escritor: ${(rascunho.match(/escritor: (.*?) -->/) || [])[1]}; revisor: ${REVISOR} -->\n${txt}`);
    console.log(`${k}: revisado`);
  }
}
// Segunda versão da parte C, pedida pelo orquestrador com a lista de lacunas (pedido-c2.md).
const c2r = join(AN, "_comparativo-C2.rascunho.md"), c2 = join(AN, "_comparativo-C2.md");
if (existsSync(join(BASE, "_ferramentas/pedido-c2.md"))) {
  const p2 = readFileSync(join(BASE, "_ferramentas/pedido-c2.md"), "utf8");
  const cAtual = readFileSync(join(AN, "_comparativo-C.md"), "utf8");
  if (!existsSync(c2r)) {
    const txt = await chamar(ESCRITOR, `${pedido}\n\n${p2}\n\n# SEÇÃO C ATUAL\n\n${cAtual}\n\n${material}`);
    writeFileSync(c2r, `<!-- escritor: ${ESCRITOR} -->\n${txt}`);
    console.log("C2: rascunho");
  }
  if (!existsSync(c2)) {
    const rascunho = readFileSync(c2r, "utf8");
    const txt = await chamar(REVISOR, `Você é revisor adversarial. Abaixo estão o pedido original, o pedido da segunda versão, um RASCUNHO da seção C escrito por outro modelo e o material. Confira cada afirmação e âncora contra o material; corte o que não tem apoio, corrija o que está errado. Devolva só a seção C FINAL corrigida, seguida de "Revisão da parte C" curta.\n\n# PEDIDO ORIGINAL\n\n${pedido}\n\n# PEDIDO DA SEGUNDA VERSÃO\n\n${p2}\n\n# RASCUNHO\n\n${rascunho}\n\n${material}`);
    writeFileSync(c2, `<!-- escritor: ${ESCRITOR}; revisor: ${REVISOR} -->\n${txt}`);
    console.log("C2: revisado");
  }
}
console.log("FIM");
