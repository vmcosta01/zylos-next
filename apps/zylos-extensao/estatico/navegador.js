// Só repassa chamadas do navegador; toda decisão está em Rust.

export function ligar(aoReceber, aoCair) {
  const porta = chrome.runtime.connectNative("com.zylos.ponte");
  porta.onMessage.addListener((mensagem) => aoReceber(JSON.stringify(mensagem)));
  porta.onDisconnect.addListener(() => aoCair(chrome.runtime.lastError?.message ?? ""));
  return porta;
}

export function enviar(porta, texto) {
  porta.postMessage(JSON.parse(texto));
}

export async function abas() {
  const abas = await chrome.tabs.query({ currentWindow: true });
  // Sem permissão para a aba, o navegador não mostra título nem endereço.
  return JSON.stringify(
    abas.map(({ id, title, url, active }) => ({ id, titulo: title ?? "", url: url ?? "", ativa: active })),
  );
}

export async function quadros(aba) {
  const resultados = await chrome.scripting.executeScript({
    target: { tabId: aba, allFrames: true },
    func: () => ({ url: location.href, filhos: window.length }),
  });
  return JSON.stringify(
    resultados.map((r) => ({ documento: r.documentId, topo: r.frameId === 0, ...r.result })),
  );
}

// Chama no documento uma função do leitor: ler, olhar ou agir.
export async function noLeitor(aba, documento, funcao, argumento) {
  // O arquivo não é exposto às páginas: os bytes vão como argumento.
  const resposta = await fetch(chrome.runtime.getURL("leitor_bg.wasm"));
  const bytes = new Uint8Array(await resposta.arrayBuffer());
  const base64 = btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(""));
  const target = { tabId: aba, documentIds: [documento] };
  await chrome.scripting.executeScript({ target, files: ["leitor.js"] });
  const [{ result }] = await chrome.scripting.executeScript({
    target,
    args: [base64, funcao, argumento],
    func: async (base64, funcao, argumento) => {
      try {
        const module_or_path = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
        await wasm_bindgen({ module_or_path });
        return { resposta: await wasm_bindgen[funcao](argumento) };
      } catch (erro) {
        return { erro: String(erro) };
      }
    },
  }).catch(() => [{}]);
  // Sem resultado, o documento foi embora antes de responder.
  if (!result) throw "a página saiu do lugar no meio do passo";
  if (result.erro) throw result.erro;
  return result.resposta;
}

export function pedirPermissao(permissions, origins) {
  return chrome.permissions.request({ permissions, origins });
}

export async function largarPermissao(permissions, origins) {
  await chrome.permissions.remove({ permissions, origins });
}

export async function largarPermissoes() {
  const { origins } = await chrome.permissions.getAll();
  await largarPermissao(["cookies"], origins);
}

export async function cookies(domain) {
  return JSON.stringify(await chrome.cookies.getAll({ domain }));
}

export function versao() {
  return chrome.runtime.getManifest().version;
}
