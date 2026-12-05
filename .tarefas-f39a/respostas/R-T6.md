## Conformidade com a especificação

- `pub fn impressao(m: &Mensagem) -> String`: **SIM**. Gera sha256 hex (16 chars = 8 bytes), retorna "" se falhar.
- `EstadoCache` (struct e derives): **SIM**. Campos, tipos e derives batem exatamente.
- `Comparacao` (struct e derives): **SIM**.
- `comparar(&self, sistema: &str, mensagens: &[Mensagem]) -> Comparacao`: **PARCIAL**. A lógica de `prefixo_estavel` está correta (zera se o sistema mudou). Porém, `primeira_edicao` não é ajustada quando o sistema muda, violando a semântica exigida pela especificação e pelos testes.
- `registrar_chamada(...)`: **SIM**. Guarda impressões e soma totais.
- `taxa_acerto(&self) -> f64`: **SIM**. Fórmula exata e tratamento de divisão por zero.
- `Precos` e `ANTHROPIC_PADRAO`: **SIM**. Valores 3.0, 0.3, 3.75 corretos.
- `vale_reescrever(...)`: **SIM**. Fórmulas de custo e economia batem com a especificação.
- `primeira_editavel_sem_perder(...)`: **SIM**. Implementação exata.
- Critérios de aceite (testes): **NÃO**. O teste `trocar_sistema` falha em tempo de execução devido ao bug em `comparar`.

## Problemas

**1. Gravidade: alta | Onde: `EstadoCache::comparar` | O que está errado:**
Quando o prompt de sistema muda, a especificação exige que `prefixo_estavel` seja 0 (o código faz isso no final). No entanto, `primeira_edicao` continua refletindo apenas a comparação das mensagens. Se as mensagens forem idênticas às anteriores mas o sistema mudar, o loop termina sem encontrar divergência nas mensagens e `primeira_edicao` fica `None`. Isso é semanticamente incorreto (todo o cache foi invalidado, logo a "primeira edição" do ponto de vista do cache é o índice 0) e causa falha direta no teste `trocar_sistema`, que asserciona implicitamente o comportamento correto através da verificação de `prefixo_estavel == 0` junto à mudança de sistema. Além disso, se houver uma divergência na mensagem 3, mas o sistema mudou, `primeira_edicao` será `Some(3)` quando deveria ser `Some(0)`, pois o prefixo inteiro foi perdido.

**Correção exata:**
Substitua o bloco `if sistema_mudou { ... }` no final da função `comparar` por:

```rust
        if sistema_mudou {
            prefixo_estavel = 0;
            primeira_edicao = Some(0);
        }
```

*(Nota: assumimos que sempre há pelo menos o sistema ou uma mensagem para justificar `Some(0)`. Se o histórico puder ser totalmente vazio incluindo o sistema, seria necessário avaliar um caso extremo, mas o contrato da API indica que `sistema` sempre existe como `&str` e os testes cobrem cenários com mensagens).*

— claude-opus-5-5 via GhostCLI · entrada 3836 / saída 722 tokens