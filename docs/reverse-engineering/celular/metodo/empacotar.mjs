// Junta os arquivos-chave de cada repositório num texto com "caminho:linha| código",
// para o modelo da GhostCLI citar âncoras arquivo:linha. Uso: node empacotar.mjs [repo...]
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, mkdirSync, statSync } from "node:fs";
import { join } from "node:path";

const BASE = "E:/agentes-celular";
const SAIDA = join(BASE, "_pacotes");
const TETO = 520_000; // bytes por pacote (a GhostCLI aceita ~600 KB)

const SEL = {
  "mobile-use": [/^minitap\/mobile_use\/(agents|tools|controllers|graph)\/.*\.(py|md)$/, /clients\/ui_automator_client\.py$/, /^minitap\/mobile_use\/(context|constants)\.py$/],
  "mobilerun": [/^mobilerun\/agent\/(droid|executor|manager|fast_agent|utils|common)\/.*\.py$/, /^mobilerun\/agent\/(tool_registry|action_result|action_context)\.py$/, /^mobilerun\/tools\/.*\.py$/],
  "mobilerun-portal": [/app\/src\/main\/java\/.*\/(core|input|api)\/.*\.kt$/, /app\/src\/main\/java\/.*(Accessibility|Service).*\.kt$/, /app\/src\/main\/AndroidManifest\.xml$/],
  "MobileAgent": [/^Mobile-Agent-v3\/android_world_v3\/android_world\/agents\/(mobile_agent_v3|mobile_agent_v3_agent|mobile_agent_utils_new|new_json_action|coordinate_resize|gui_owl|function_call_mobile_answer)\.py$/, /^Mobile-Agent-v3\/mobile_v3\/.*\.py$/],
  "Open-AutoGLM": [/^phone_agent\/(agent|actions\/handler|adb\/.*|config\/(prompts_en|timing)|model\/client)\.py$/],
  "AppAgent": [/^scripts\/(and_controller|prompts|task_executor|self_explorer|utils|model)\.py$/],
  "android_world": [/^android_world\/agents\/(m3a|t3a|m3a_utils|base_agent|infer|agent_utils)\.py$/, /^android_world\/env\/(interface|actuation|env_launcher|json_action|representation_utils)\.py$/, /^android_world\/(run|registry|episode_runner|suite_utils)\.py$/, /^android_world\/task_evals\/task_eval\.py$/, /^android_world\/task_evals\/single\/system\.py$/],
  "midscene": [/^packages\/android\/src\/(device|agent|agent-tools|ui-tree|ui-tree-capture|adb-shell|visual-action-registry)\.ts$/],
  "mobile-mcp": [/^src\/(server|android|mobile-device|robot|format-elements|coordinate-mapping)\.ts$/],
  "phone-use": [/^packages\/phone-use\/src\/(agent|tools|driver|verification|recovery|harness|blind-tree|annotate|task|skill-actions|readiness|android\/backend)\.ts$/],
};

const PRIO = /(tools\/ui\/|filters\/|formatters\/|android_device|element_search|Accessibility|Service\.kt|TreeBuilder|Keyboard|TextEditor|tools\/mobile\/|controller|cortex|executor|planner|contextor|hopper|ui_automator|tool_registry|actions?\.py|m3a|t3a|interface|actuation|agent\.(py|ts))/i;
const prio = (f) => (PRIO.test(f) ? 1 : 0);
mkdirSync(SAIDA, { recursive: true });
const alvo = process.argv.slice(2).length ? process.argv.slice(2) : Object.keys(SEL);
for (const repo of alvo) {
  const dir = join(BASE, repo);
  const arquivos = execFileSync("git", ["-C", dir, "ls-files"], { encoding: "utf8" })
    .split("\n").filter((f) => f && SEL[repo].some((r) => r.test(f)) && !/_test\.|test_|\/tests?\/|video_analyzer|video_recording|oauth|cloud/i.test(f))
    // Primeiro o que importa para a percepção, as ações e a edição de texto.
    .sort((a, b) => prio(b) - prio(a));
  let out = `# Pacote de código: ${repo}\n# Formato: cada arquivo começa em "===== ARQUIVO <caminho> =====" e cada linha é "<número>| código". Âncora = <caminho>:<número>.\n`;
  const usados = [], cortados = [];
  for (const f of arquivos) {
    let txt;
    try { if (statSync(join(dir, f)).size > 200_000) { cortados.push(f); continue; } txt = readFileSync(join(dir, f), "utf8"); } catch { continue; }
    // Linha numerada só com o número; o caminho vai no cabeçalho do bloco (âncora = caminho:número).
    const bloco = `\n===== ARQUIVO ${f} =====\n` + txt.split(/\r?\n/).map((l, i) => `${i + 1}| ${l}`).join("\n") + "\n";
    if (Buffer.byteLength(out + bloco) > TETO) { cortados.push(f); continue; }
    out += bloco; usados.push(f);
  }
  writeFileSync(join(SAIDA, `${repo}.txt`), out);
  console.log(`${repo}: ${usados.length} arquivos, ${Buffer.byteLength(out)} bytes; fora: ${cortados.length} ${cortados.slice(0, 8).join(" ")}`);
}
