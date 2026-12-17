<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz de verdade

É **infraestrutura de descoberta e instrumentação**, não um quantizador.

- **Descoberta estrutural**: `text_config`/`decoder_layers` localizam as camadas por contagem (`num_hidden_layers`) e heurística de nome (exclui `vision`, `mtp`, `encoder`), sem tabela por arquitetura. `head_and_embedding`, `per_layer_embedding` (Gemma), `is_experts` (pesos 3-D empilhados).
- **`discover()`**: um único forward com `register_forward_pre_hook` em todo `nn.Linear` e módulo de experts. Lineares que leem **o mesmo tensor de entrada** (identidade do objeto) viram um mesmo *stage* — por isso QKV fundido, GPT-NeoX e camadas híbridas "funcionam sozinhos". Também conta execuções por camada (camadas em loop).
- **`KVCache`**: simula cache quantizado, interceptando `ALL_ATTENTION_FUNCTIONS.get_interface` para pegar K/V como o cache os guarda (pós-RoPE/per-head norm).
- **`TextMix`**: corpus multi-fonte, tokenizado e cacheado; amostragem estratificada com manifest `sha256`.
- **`FixedRouting`**: grava/replay/watch de roteamento de experts, medindo divergência por passe (`same_choices`).
- **`dense_down_moments` / `damped_hessian`**: Hessiano de entrada por expert no `down_proj`, com termo cruzado contra um modelo de referência.
## 2) Quantização, bits, formato, KL, velocidade
**Quase nada disso está aqui.** Não há algoritmo de quantização de pesos, nem KL, nem holdout, nem formato de arquivo, nem medição de throughput. O que existe é: regra fixa `SMALL = 64` (lineares <64 in/out e routers ficam em **16 bits**), e no KV a fórmula de preço `n_kv*(hd*b + 16)`. Lloyd–Max vem de fora (`opgraph.codes.lloyd_max`) — não implementado aqui.

## 3) CPU vs GPU

- **GPU**: forward de `discover`, `_round` do KV, matmul `hq.T @ hq` em `dense_down_moments`.- **CPU**: tokenização/`TextMix`, acumulação em **float64** dos Hessianos (`.cpu().double()`).
- **Atenção**: H é `in_features²` em float64 por estágio — com many stages de um 56,8 B, isso pode estourar seus 23,7 GB. É o risco real para o seu alvo.

## 4) Números concretos

`SMALL=64`; `KNOWN_BLOCKS={linear_attn:1, self_attn:2, mlp:3}` e `4 + crc32%5`; escala por cabeça em 16 bits; `clamp(min=1e-12)`; posição 0 do KV sempre exata; `calib_frac=0.7`; `chunk_size=4096`; `damp=0.01`; 6 classes de domínio; 10 fontes multilíngues; seed 0. **Nenhum número de desempenho.**

## 5) O que o zylos copia / não copia

**Copiar**: (a) *stages* por identidade de tensor — elimina tabela por arquitetura, essencial para Qwen3.5/MoE; (b) KV simulado RHT→Lloyd–Max→desrotação, com preço exato em bits (ótimo para escolher 4-bit KV na 3050 de 6 GB); (c) manifest `sha256` das janelas de calibração; (d) `FixedRouting`/`same_choices` — num MoE A3B, saber se a quantização muda o *roteamento* é mais importante que KL; (e) Hessian amortecido + termo cruzado vs. referência — essa é a semente do "melhorar o modelo".

**Não servir**: monkey-patch global de `ALL_ATTENTION_FUNCTIONS` e listas `_ACTIVE`/`_PATCHED` (frágeis, não reentrantes); `TEXT` hardcoded em `/root/.cache`; dependências ausentes (`opgraph`); chunk fixo de 4096.

**Otimização e offloading SSD+RAM+VRAM não estão neste trecho.** Se a parte 2 não traz bit-allocation real, sobra só a calibração.

— claude-fable-5.2 via GhostCLI · entrada 6759 / saída 2432 tokens
