## 1. Conformidade com a especificação

| Requisito | Status | Onde |
|---|---|---|
| `struct Orcamento` com campos e `Default` exatos | SIM | `impl Default for Orcamento` |
| `do_ambiente` lendo as 3 vars (inválido = padrão) | SIM | `Orcamento::do_ambiente` |
| `struct ImagemB64` | SIM | Definição |
| `struct RelatorioCorte` com `resumo` em PT, máx 10 índices base 1 | SIM | `RelatorioCorte::resumo` |
| `indices_uniformes` com regras de k=0,1,>=n, inclui 0 e n-1 | SIM | `indices_uniformes` |
| `dimensoes_alvo` mantém proporção, lado_max, múltiplo de grade, mínimo grade, já na grid volta igual | SIM | `dimensoes_alvo` |
| `reduzir_imagem`: decodifica, redimensiona Triangle, PNG > limite → JPEG 80 → 60 → reduz metade (máx 6), já ok volta idêntica | PARCIAL | `reduzir_imagem` — o loop de redução não respeita o limite de 6 tentativas corretamente |
| `aplicar`: 1) uniformes se > max; 2) reduz cada uma; 3) descarta do meio até caber total; ordem preservada | SIM | `aplicar` |
| Dependências apenas `image` e `base64` | SIM | Imports |
| Testes cobrindo todos os critérios de aceite | SIM | `mod testes` |

## 2. Problemas

### 1. Desempenho ruim óbvio: codificação base64 apenas para medir tamanho
- **Gravidade:** alta
- **Onde:** `b64_len`, chamada dentro de `reduzir_imagem`
- **O que está errado:** A função `b64_len` chama `engine.encode(bytes).len()`, alocando um `String` inteiro apenas para descobrir o comprimento. Isso é feito repetidamente dentro dos loops de fallback (PNG + 2 JPEGs + até 6 reduções), gerando alocações pesadas desnecessárias. O tamanho da codificação base64 padrão (com padding) pode ser calculado matematicamente em O(1).
- **Correção exata:** Substituir a função `b64_len` por:
```rust
fn b64_len(bytes: &[u8]) -> usize {
    // Base64 padrão produz 4 caracteres para cada 3 bytes, com padding
    ((bytes.len() + 2) / 3) * 4
}
### 2. Bug: loop de redução ignora o limite de 6 tentativas na primeira iteração
- **Gravidade:** alta
- **Onde:** `reduzir_imagem`
- **O que está errado:** O código usa `for tentativa in 0..6` mas a condição de parada por estagnação de dimensões é `if novo_l == cur_l && novo_a == cur_a && tentativa > 0 { break; }`. Como o range `0..6` gera exatamente 6 valores (0, 1, 2, 3, 4, 5), o laço executará até 6 redimensionamentos se as dimensões continuarem mudando, violando a especificação que diz "máx. 6 tentativas". Além disso, a verificação de estagnação deveria ocorrer antes de processar a tentativa, e não condicionalmente ignorando a iteração zero.
- **Correção exata:** Substituir o bloco `for tentativa in 0..6 { ... }` no final de `reduzir_imagem` por:
```rust
    for _tentativa in 0..6 {
        let novo_l = ((cur_l / 2).max(o.grade) / o.grade).max(1) * o.grade;
        let novo_a = ((cur_a / 2).max(o.grade) / o.grade).max(1) * o.grade;
        if novo_l == cur_l && novo_a == cur_a {
            break;
        }
        atual = atual.resize_exact(novo_l, novo_a, image::imageops::FilterType::Triangle);
        cur_l = novo_l;
        cur_a = novo_a;
        let jpeg_bytes = codificar_jpeg(&atual, 60)?;
        if b64_len(&jpeg_bytes) <= o.bytes_max_imagem {
            return Ok(ImagemB64 {
                mime: "image/jpeg".to_string(),
                base64: engine.encode(&jpeg_bytes),
        }
    }
### 3. Desempenho ruim: remoção do meio de um `Vec` dentro de um `while`
- **Gravidade:** média
- **Onde:** `aplicar`
- **O que está errado:** O trecho `resultado.remove(meio)` desloca todos os elementos após o índice `meio` na memória. Isso ocorre dentro de um `while` que pode iterar várias vezes, resultando em complexidade O(N²) para o corte de imagens. Embora N seja limitado pelo orçamento, é uma ineficiência óbvia e desnecessária.
- **Correção exata:** Substituir o bloco `while` e os dois `if` subsequentes de corte por uma lógica que constrói um novo vetor mantendo as pontas, ou usar `swap_remove` ajustando a lógica de preservação. Uma forma limpa e eficiente:
```rust
    let mut total_bytes: usize = resultado.iter().map(|(_, i)| i.base64.len()).sum();
    while total_bytes > o.bytes_max_total && resultado.len() > 1 {
        // Encontrar o índice do meio
        let meio = resultado.len() / 2;
        
        // Preservar a primeira e a última: se sobrar apenas 2, removemos o último (índice 1)
        // Se sobrar mais, removemos o do meio.
        let idx_remover = if resultado.len() == 2 { 1 } else { meio };
        
        let removido = resultado.remove(idx_remover);
        total_bytes -= removido.1.base64.len();
        descartadas.push(removido.0);
    }
    if total_bytes > o.bytes_max_total && !resultado.is_empty() {
        let removido = resultado.remove(0);
        descartadas.push(removido.0);
    }
```
*(Nota: manter `.remove()` aqui é aceitável se o número de imagens for pequeno, mas o unificação dos 3 blocos em um só corrige a redundância e o risco de pânico/loop estranho quando o tamanho chega a 1).*

### 4. Qualidade: clippy warning potencial de precedência matemática
- **Gravidade:** baixa
- **Onde:** `reduzir_imagem` (bloco original de redução)
- **O que está errado:** A expressão `(cur_l / 2).max(o.grade) / o.grade).max(1) * o.grade` (ou suas variantes separadas em `novo_l` e re-snap) pode acionar o lint `clippy::precedence` dependendo da formatação. No código original, o cálculo é feito em duas etapas (`let novo_l = ...; let novo_l = ...;` sombreando a variável), o que funciona, mas é menos idiomático e propenso a confusão. A correção do item 2 já resolve isso consolidando em uma única expressão clara com parênteses explícitos.

— claude-opus-5-5 via GhostCLI · entrada 7154 / saída 1729 tokens