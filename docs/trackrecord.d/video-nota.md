### 2026-12-08 — F39.109: omni-video2note como ferramenta do agente

- ✅ Nova ferramenta `multimodal.video_nota` (feature `codigo`): expõe ao agente as 27 funções puras do plugin `qwen-mm-video2note` (#199): amostragem de quadros, quase-duplicatas (hash, histograma, entropia), limpeza e validação da resposta do modelo de vídeo, eventos sem repetição e montagem da nota. Evidência: `cargo test -p zylos-ferramentas --features codigo --test plugins_wasm` (`video_nota_replay` reproduz os 252 casos de sucesso gravados do original).
- ✅ `histogram_similarity` agora soma como o `sum()` do CPython 3.12+ (compensação de Neumaier): 0 diferenças em 1500 vetores aleatórios contra o Python real, 460 deles onde a soma simples erraria o último dígito.
- Revisão: GLM-5.3 (sem problemas).
