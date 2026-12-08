### 2026-12-06 — F29 etapa D: achar o alvo na tela do celular (árvore, OCR, coordenada) e conferir cada ação

- 🟡 29.D1 — 20 telas rotuladas (`evals/mobile/telas/telas.yaml`, 6 com o alvo só na imagem) e gerador `cargo xtask telas-mobile` (XML no formato do `uiautomator dump` + PNG). Linha de base só com a árvore: **14 de 20** (teste `so_arvore_linha_de_base`).
- 🟡 29.D2 — `localizar` (árvore → árvore sem acento → OCR → coordenada, tolera 1 erro de OCR) e `LeitorOcrs` (feature `ocr`, `ocrs` 0.14 + `rten` 0.28, modelos .onnx em `ZYLOS_OCR_MODELOS`). Medida árvore + OCR: **20 de 20** (`evals/mobile/medidas.json`, com SHA-256 dos modelos). `mobile.tocar`/`digitar` usam o OCR quando a árvore não acha e dizem a `fonte`.
- 🟡 29.D3 — `verificacao {tela_mudou, alvo_esperado_visto}` com `esperar_ver`; modo cuidadoso `[mobile] modo = "cuidadoso"`: um verificador (segunda chamada ao modelo) compara a tela antes e depois de cada ação e responde OK/REPETIR/DESFAZER, que entra na conversa. Testes: `mobile_verificacao` (adb falso), `tests/cuidadoso.rs` (laço com modelo falso).
- Revisão por outro modelo: `docs/f29-celular/REVISAO-D.md` (gpt-6-astra, aprovado com correções; achados tratados).
- Medida com OCR na CI: job `OCR do celular` (modelos com SHA-256 conferido, falha sem eles), com o OK do Victor em 2026-12-08.
- Pendente para ✅: auditoria isolada e o 29.D4 (10 tarefas no emulador com telas reais).
