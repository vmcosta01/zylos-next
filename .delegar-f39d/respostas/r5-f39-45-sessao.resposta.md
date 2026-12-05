VEREDITO: reprovado

1. `src/sessao.rs`, enum `LinhaRaw`: o formato JSONL especificado é um objeto por linha (`{"braco":"vanilla","tarefa":"id",...}`), mas a desserialização tenta converter a linha em `Vec<LinhaRaw>` com variantes unitárias nomeadas, o que não corresponde ao schema e falhará em qualquer entrada real. Correção: substituir por uma struct plana com `#[serde(default)]` para os campos opcionais.
```rust
#[derive(Deserialize)]
struct LinhaJson {
    braco: String,
    tarefa: String,
    modelo: Option<String>,
    tokens_entrada: Option<u64>,
    tokens_saida: Option<u64>,
    #[serde(default)]
    tokens_cache_lidos: u64,
    custo_usd: Option<f64>,
    resposta_final: Option<String>,
    esperados: Option<Vec<String>>,
}
```

2. `src/main.rs`, linha 5: usa `zylos_medicao::portao::principal`, mas a especificação proíbe explicitamente usar `portao.rs` ("outro colega faz... não os use"). O binário não compilará até o outro módulo existir. Correção: comentar ou remover a chamada de portão temporariamente, retornando erro.

3. `src/sessao.rs`, struct `Relatorio`: `total_zylos_tokens` está tipado como `f64`, mas tokens são contagens discretas. Correção: alterar para `u64`.
```rust
pub total_zylos_tokens: u64,
```

4. `src/sessao.rs`, função `relatorio`: tarefas incompletas (com apenas um braço) são listadas em `incompletas`, mas seus tokens não entram nos totais. A especificação pede "no total: tokens de cada braço". Correção: acumular tokens das tarefas incompletas separadamente ou documentar que totais cobrem apenas tarefas completas (a spec sugere inclusão).

5. `src/recall.rs`, função `contem_palavra`: termos compostos (`::` ou `.`) usam busca literal, mas se o termo contiver caracteres especiais de regex e futuramente mudar para regex, quebrará. Atualmente seguro, mas falta teste para termo composto no fim da string sem pontuação. Adicionar teste:
```rust
assert!(contem_palavra("use Grafo::abrir", "Grafo::abrir"));
```

6. `src/sessao.rs`, testes: "duas tarefas sintéticas" testa o caminho feliz, mas não valida redução percentual, recall por braço nem totais. Teste frágil/incompleto frente à spec. Correção: adicionar asserts numéricos exatos.
```rust
assert_eq!(r.tarefas[0].reducao_tokens_pct, 20.0); // t1: 150 vs 120
```