## Conformidade com a especificação

| Requisito | Status | Função / Local |
|---|---|---|
| `Candidato` (struct e campos) | SIM | `Candidato` |
| Trait `Fonte` e struct `FonteDisco` (recusar `..` e absolutos) | SIM | `Fonte`, `FonteDisco::linhas` |
| Enum `Nivel` com derives exatos (`Hash` não exigido, mas aceitável) | SIM | `Nivel` |
| `assinatura` (até `{`, `:` no fim, `;`, máx 6 linhas, senão primeira) | SIM | `assinatura` |
| `marcador_omissao` formato exato | SIM | `marcador_omissao` |
| `resolver_marcador` parse manual sem regex | SIM | `resolver_marcador` |
| Structs `Item` e `Pacote` | SIM | `Item`, `Pacote` |
| `tokens(t)` = `(chars + 3) / 4` | PARCIAL | `tokens` — usa `div_ceil(4)`, matematicamente equivalente, mas exige Rust ≥1.73 |
| `empacotar`: ordena estável por nota desc | SIM | `empacotar` |
| `empacotar`: descarta duplicados e ilegíveis | SIM | `empacotar` |
| `empacotar`: fill-then-overflow (Corpo → Assinatura → Referência → para) | SIM | `empacotar` |
| `empacotar`: reserva 5% (mín 20 tokens) para rodapé | SIM | `empacotar` |
| `empacotar`: texto final formatado corretamente | NÃO | `empacotar` |
| `empacotar`: `tokens` do pacote nunca passa de `orcamento_tokens` | NÃO | `empacotar` |
| Constante `NOME_FERRAMENTA` | SIM | topo do arquivo |
| Testes conforme critérios de aceite | NÃO | `testes` |

## Problemas

**1. Gravidade: alta | Onde: `empacotar` | O que está errado:**
O rodapé é adicionado ao `texto_final` *depois* que o orçamento já foi consumido pelos itens (que foram limitados a 95%). Se algum item coube na reserva de 5%, adicionar o rodapé faz `total_tokens` ultrapassar `orcamento_tokens`. A especificação diz que `tokens` do pacote **nunca** passa de `orcamento_tokens`. Além disso, o rodapé é colado diretamente no último bloco sem separador.
**Correção exata:**
Substitua o bloco final de montagem do texto em `empacotar` (de `let mut texto_final = String::new();` até o `Pacote { ... }`) por:
```rust
    let mut texto_final = String::new();
    for item in &itens {
        texto_final.push_str(&formatar_partes(
            &item.arquivo,
            item.linha,
            item.linha_fim,
            &item.nome,
            item.nivel,
            &item.texto,
    }
    if omitidos > 0 {
        let rodape = format!("\n[+{} símbolos omitidos por orçamento]", omitidos);
        let teste = format!("{}{}", texto_final, rodape);
        if tokens(&teste) <= orcamento_tokens {
            texto_final = teste;
        } else {
            texto_final.push_str("\n[+símbolos omitidos]");
        }
    }

    let total_tokens = tokens(&texto_final);

    Pacote {
        itens,
        tokens: total_tokens,
        orcamento: orcamento_tokens,
        omitidos,
        texto: texto_final,
    }
```

**2. Gravidade: alta | Onde: `testes::fonte_disco_recusa_caminhos_fora` | O que está errado:**
O teste afirma `assert!(fd.linhas("src/lib.rs").is_some());`. Isso falhará em qualquer ambiente onde o arquivo `./src/lib.rs` não exista fisicamente no momento do `cargo test`, pois `read_to_string` retornará `Err` e o método devolverá `None`. O critério de aceite pede apenas testar que recusa caminhos inválidos.
**Correção exata:**
Remova a última asserção do teste:
```rust
    #[test]
    fn fonte_disco_recusa_caminhos_fora() {
        let fd = FonteDisco {
            raiz: PathBuf::from("."),
        };
        assert!(fd.linhas("../x").is_none());
        assert!(fd.linhas("/etc/passwd").is_none());
        assert!(fd.linhas("a/../../x").is_none());
    }
**3. Gravidade: média | Onde: `tokens` | O que está errado:**
A especificação define explicitamente a fórmula `(chars + 3) / 4`. O código usa `t.chars().count().div_ceil(4)`. Embora o resultado matemático seja idêntico, `div_ceil` só foi estabilizado no Rust 1.73.0. Para garantir compilação em qualquer `rustc` estável mais antigo e aderência estrita à spec, deve-se usar a fórmula literal.
**Correção exata:**
```rust
pub fn tokens(t: &str) -> usize {
    (t.chars().count() + 3) / 4
}
```

**4. Gravidade: média | Onde: `empacotar` | O que está errado:**
A variável `limite` calcula o teto de tokens para os itens descontando a reserva, mas se `orcamento_tokens` for muito pequeno (ex: `< 20`), `limite` pode ser 0 ou muito restritivo. O loop tenta encaixar itens e para quando não cabem. No entanto, se um único item em nível `Referencia` consumir mais tokens que o `limite` inteiro, ele será descartado e contado como omitido mesmo que houvesse espaço no orçamento total após a reserva. Isso é tecnicamente correto pelo algoritmo "fill-then-overflow", mas a falta de verificação contra o orçamento total (e não apenas `limite`) pode causar omissão prematura se a lógica da reserva for ajustada. Mantenha como está, mas garanta que o problema #1 seja resolvido para que o limite faça sentido. (Este é um aviso de design, não requer mudança de código além do problema #1).

**5. Gravidade: baixa | Onde: `Nivel` | O que está errado:**
A especificação lista `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]`. O código adicionou `Hash`. Não viola nada funcionalmente (é necessário para o `HashSet` no teste), mas diverge da assinatura pedida. Pode ser mantido, pois testes precisam dele.
**Correção:** Nenhuma obrigatória, mas documente ou remova se o `HashSet` do teste puder usar outra abordagem.

— claude-opus-5-5 via GhostCLI · entrada 70 / saída 1609 tokens