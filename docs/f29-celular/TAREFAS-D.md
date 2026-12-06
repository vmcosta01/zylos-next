# F29 etapa D: lista de tarefas pequenas

**Data:** 2026-12-06 · Método: cada tarefa vai num pedido novo ao GhostCLI (blocos de edição), é revisada por outro modelo (fidelidade à especificação + qualidade) e só então vem a próxima. O coordenador aplica, compila e testa.

| # | Tarefa | Arquivos | Aceite |
|---|---|---|---|
| D-T1 | Gerador das telas: `cargo xtask telas-mobile` lê `evals/mobile/telas/telas.yaml` e grava `<nome>.xml` (formato do `uiautomator dump`) e `<nome>.png` | `xtask/src/telas_mobile.rs`, `xtask/src/main.rs` | Teste do xtask: tela de 2 elementos gera XML que o `ler_tela` lê igual e PNG do tamanho certo; elemento `na_arvore: false` só aparece no PNG |
| D-T2 | As 20 telas rotuladas (casos fáceis e difíceis) | `evals/mobile/telas/telas.yaml` | 20 telas; cada uma com `alvo` e `caixa`; pelo menos 5 em que o alvo não está na árvore (WebView, canvas, ícone com texto desenhado) |
| D-T3 | `localizar`: árvore, depois OCR (texto lido da captura), depois coordenada; comparação sem acento e tolerante a 1 erro de OCR | `crates/zylos-ferramentas/src/mobile/localizar.rs` | Testes com leitor falso: árvore ganha; sem árvore usa o OCR; ambíguo prefere a linha igual; nada achado = erro claro |
| D-T4 | `LeitorOcrs` (feature `ocr`, `ocrs` 0.14 + `rten` 0.28, modelos em `ZYLOS_OCR_MODELOS`) | `localizar.rs`, `Cargo.toml` | Compila com e sem a feature; sem modelos, erro que diz onde pôr |
| D-T5 | Medida: teste que roda as 20 telas só com a árvore e com árvore+OCR e grava `evals/mobile/medidas.json`; CI baixa os modelos | `crates/zylos-ferramentas/tests/localizacao_telas.rs`, workflow | Só-árvore sempre roda; com modelos: ≥ 19 de 20 e ≥ só-árvore + 3 |
| D-T6 | Ligar o `localizar` no `ponto_de` (o `mobile.tocar`/`digitar` usa o OCR quando a árvore não acha) e dizer a fonte no resultado | `mobile.rs` | Teste com adb falso: alvo só no PNG é tocado no ponto do OCR |
| D-T7 | `verificacao {tela_mudou, alvo_esperado_visto}` no resultado de `tocar`/`digitar` (argumento opcional `esperar_ver`) | `mobile.rs` | Teste com adb falso: tela muda → `true`; não muda → `false` e aviso |
| D-T8 | Modo cuidadoso: `[mobile] modo = "cuidadoso"`; depois de cada ação `mobile.*`, o verificador (segunda chamada ao modelo) compara antes/depois e responde OK, REPETIR ou DESFAZER | `zylos-agente` | Teste do laço com modelo falso: modo rápido não chama o verificador; cuidadoso chama e a resposta entra na conversa |
| D-T9 | Docs (`docs/mobile.md`), `docs/trackrecord.d/<PR>.md`, revisão da etapa (`REVISAO-D.md`) | docs | Juiz diferente do autor; achados tratados |

As telas são sintéticas: são desenhadas a partir de uma descrição, imitando layouts reais do Android, para que a caixa certa de cada alvo seja exata. A medida com telas reais fica para o 29.D4, nas tarefas no emulador.

## Situação (2026-12-06)

D-T1 a D-T8 feitas e testadas; D-T9 com `docs/mobile.md`, `docs/trackrecord.d/` e `REVISAO-D.md`. Fica de fora do D-T5 o passo da CI que baixa os modelos: mudar workflow precisa de aprovação; a medida com OCR roda no PC e o resultado está em `evals/mobile/medidas.json`.
