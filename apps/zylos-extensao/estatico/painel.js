import init from "./painel_wasm.js";

try {
  await init();
} catch {
  document.querySelector("#app").textContent = "O painel do zylos não abriu. Reinstale a extensão pelo zylos.";
}
