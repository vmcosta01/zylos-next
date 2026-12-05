## Conformidade com a especificação

| Requisito | Status | Função / Local |
| :--- | :--- | :--- |
| `pagerank` clássico, pesos 1.0/0.6/0.3, nós sem saída distribuem igualmente, soma ≈ 1, vazio = `vec![]` | SIM | `pagerank` |
| `SimboloRanqueado` com os campos e derives exatos | SIM | `SimboloRanqueado` |
| `termos_da_pergunta`: separa alfanum + `_`, minúsculas, 3+ chars, quebra snake/CamelCase | SIM | `termos_da_pergunta`, `partes_do_identificador` |
| `ranquear`: fórmula de nota (0.45 nome + 0.15 arquivo + 0.25 pr + 0.15 recente + 0.1 vizinho) | SIM | `ranquear` |
| `ranquear`: casamento_nome (1.0 inteiro, 0.6 parte) motivo "nome" | SIM | `ranquear` |
| `ranquear`: casamento_arquivo (termo no caminho) motivo "arquivo" | SIM | `ranquear` |
| `ranquear`: pagerank_normalizado (pr/max_pr) motivo "central" se > 0.5 | SIM | `ranquear` |
| `ranquear`: recente (arquivo em recentes) motivo "recente" | SIM | `ranquear` |
| `ranquear`: vizinhança (+0.1 se chama/chamado por casamento 1.0) motivo "vizinho" | SIM | `ranquear` |
| `ranquear`: só nota > 0, ordena desc, empate por arquivo/linha, corta em limite | SIM | `ranquear` |
| `VERSAO_EXTRATOR: u32 = 1` | SIM | Constante |
| `fnv1a` FNV-1a 64 bits à mão | SIM | `fnv1a` |
| `chave_cache` formato hex de fnv1a sobre string específica | NÃO | `chave_cache` |
| Tipos existentes usados via `use crate::...` sem redefinir | PARCIAL | Imports |

## Problemas

**1. Gravidade: alta | Onde: `chave_cache` | O que está errado:**
A especificação exige explicitamente que o hash opcional seja representado por `"-"` quando ausente: `{hash ou '-'}`. A implementação usa `conteudo_hash.map_or_else(|| "-".to_string(), |h| h.to_string())`. Quando `Some(h)` é passado, converte o número para sua representação decimal (ex.: `42` vira `"42"`). Isso viola o formato exigido pela spec, que trata o valor como um hash hexadecimal ou o caractere `-`. Além disso, usar `map_or_else` com alocação de `String` para um simples `"-"` é desnecessário.
**Correção exata:**
```rust
    let hash_str = match conteudo_hash {
        Some(h) => format!("{h:x}"),
        None => "-".to_string(),
    };
    let entrada = format!(
        "{VERSAO_EXTRATOR}|{}|{tamanho}|{mtime_seg}|{hash_str}",
        caminho_relativo.replace('\\', "/")
    );
*(Nota: se o projeto convencionou hashes decimais, use `h.to_string()`, mas o `"-"` deve ser mantido exatamente como string literal na formatação).*

**2. Gravidade: média | Onde: imports (topo do arquivo) | O que está errado:**
A especificação diz explicitamente: `use crate::{GrafoCodigo, SimboloNodo, ArestaEvidencia, TipoAresta, TipoSimbolo, Confianca};`. O arquivo importa apenas `Confianca` e `GrafoCodigo`. Embora o código compile porque os outros tipos não são nomeados diretamente (acesso por campos), isso viola a instrução direta da especificação de design do módulo.
**Correção exata:**
```rust
use crate::{ArestaEvidencia, Confianca, GrafoCodigo, SimboloNodo, TipoAresta, TipoSimbolo};
**3. Gravidade: baixa | Onde: `ranquear` | O que está errado:**
A variável `caminho` recebe `s.arquivo.to_lowercase()` e depois é usada em `caminho.contains(t.as_str())`. Como `termos` já contém strings em minúsculas (garantido por `termos_da_pergunta`), converter o caminho inteiro para minúsculas a cada iteração do loop de símbolos funciona, mas é uma alocação/conversão redundante se o caminho já for minúsculo ou se pudesse ser comparado de forma mais eficiente. Não é um bug, mas um desperdício leve dentro do loop principal.
**Correção exata (opcional, otimização):**
Mover a lógica de comparação para evitar alocação se possível, ou aceitar como está pois o impacto é mínimo. Se quiser corrigir estritamente:
```rust
        let arquivo = if termos.iter().any(|t| s.arquivo.to_lowercase().contains(t.as_str())) {
```
*(Na verdade, o código atual já faz isso, mas armazena em `caminho`. Pode-se deixar como está, este item é apenas observacional).*

**4. Gravidade: baixa | Onde: `pagerank` | O que está errado:**
A verificação `if a.de < n && p < n` protege contra índices fora dos limites, o que é bom. No entanto, se o grafo tiver arestas apontando para nós inexistentes, elas são silenciosamente ignoradas. A especificação diz "`id` de SimboloNodo == índice em `simbolos`", então isso é tecnicamente correto, mas em grafos malformados o PageRank não somará 1.0 (a massa dos nós ignorados se perde). Dado o contrato da spec, não é um bug real, mas vale notar que `sem_saida` não acumula o peso de arestas inválidas.
**Correção:** Nenhuma necessária, comportamento aceitável dado o contrato.

**5. Gravidade: baixa | Onde: testes (`termos_quebram_camel_e_snake`) | O que está errado:**
O teste verifica `"limpar_dados"` como um dos termos esperados. A função `termos_da_pergunta` primeiro pega o token inteiro (`"limpar_dados"`) e depois estende com as partes (`"limpar"`, `"dados"`). Isso está correto conforme a spec ("separa em identificadores... também quebra"). Porém, o teste não verifica explicitamente se a ordem ou a presença do token inteiro com underscore está correta para tokens que não são snake_case mas têm números, etc. O teste atual é suficiente para a spec.
**Correção:** Nenhuma necessária.

---

### Resumo das correções obrigatórias

Apenas o **Problema 1** (formato do hash em `chave_cache`) e o **Problema 2** (imports incompletos) violam diretamente a especificação. Os demais são observações. Corrija o `chave_cache` para usar `"-"` literalmente quando `None` e formate o hash adequadamente quando `Some`, e ajuste a linha de `use`.

— claude-opus-5-5 via GhostCLI · entrada 5283 / saída 1665 tokens