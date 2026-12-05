VEREDITO: reprovado

**1. CUMPRE O PEDIDO?**
- Falta `pub type Result<T> = std::result::Result<T, ErroPerfil>;` e o enum deve se chamar `ErroPerfil`, não `Erro`. A tarefa 2 exige exatamente `Resultado<T, ErroPerfil>` na API pública.
- Faltam os testes de unidade exigidos para `para_prompt` (limite de caracteres) e `responder` (sinônimos).

**2. QUALIDADE**

1. **Arquivo:** `crates/zylos-fatos/src/perfil.rs` | **Trecho:** `fn normalizar` | **Motivo:** Substitui `/` por `_` (não mapeado no match, cai no `_ => c`). Tópico `preferencias/linguagem` vira `preferencias/linguagem`, mas a spec diz "espaços viram _" e o exemplo usa `/`. Se o objetivo era trocar `/`, está errado; se era manter, a spec é ambígua, mas o teste usa tópicos sem barra. Corrigir mapeamento ou documentar.
   ```rust
   '/' => '/', // ou remover da string antes
   ```

2. **Arquivo:** `crates/zylos-fatos/src/perfil.rs` | **Trecho:** `pub fn aplicar` linhas 104-106 | **Motivo:** Origem inválida ou desconhecida retorna `Err` e aborta tudo. A spec diz "recusa a operação (conta em Relatorio.recusadas) sem abortar as outras". Validação de origem deve ser por operação ou contar como recusada no relatório, não erro fatal.
   ```rust
   if !rastro_conhece(origem) { rel.recusadas.push("origem desconhecida".into()); return Ok(rel); }
   ```

3. **Arquivo:** `crates/zylos-fatos/src/perfil.rs` | **Trecho:** `pub fn responder` | **Motivo:** Sinônimo de `editor` mapeia para `&["preferencias"]`, mas o teste usa tópico `"ferramentas"`. Match falha em 4 conversas.
   ```rust
   (&["editor"], &["ferramentas", "preferencias"]),
   ```

4. **Arquivo:** `crates/zylos-fatos/src/perfil.rs` | **Trecho:** `pub fn responder` | **Motivo:** `p.contains(&f.subtopico)` falha quando pergunta tem palavras coladas. Ex: `"qual linguagem uso agora"` não contém `"linguagem_uso"`. Mas aqui subtopico é `"linguagem"`, então passa. O problema real: `"formato_resposta"` vs pergunta `"qual formato de saida quero"` — não contém `"formato_resposta"` nem sinônimo cobre `"formato"`. Falham 4 conversas de formato.
   ```rust
   (&["formato", "saida", "formato_resposta"], &["preferencias"]),
   ```

5. **Arquivo:** `crates/zylos-fatos/tests/avaliacao_perfil.rs` | **Trecho:** `Conversa` índices 9, 18 | **Motivo:** Valor esperado `"codigo"` / `"fleet"` não aparece na fala de mudança (`"agora prefiro blocos de codigo"` ok, mas `"troquei para fleet"` ok). Porém `responder` não acha pelo tópico pois falta sinônimo. Causa raiz dos 6 fails (4 formato + 1 editor ferramentas + 1 linguagem extra): `responder` retorna `None`.

**CAUSA DO TESTE FALHAR (acertos_a=14):**
A função `responder` não encontra o fato em 6 das 20 conversas porque: (a) sinônimo de `editor` aponta só para `preferencias`, mas teste usa `ferramentas`; (b) faltam sinônimos para `formato_resposta`/`formato`/`saida`; (c) `contains` exato falha quando a pergunta não repete o subtopico literalmente. Corrija a tabela de sinônimos em `responder` para cobrir todos os subtopicos do teste.