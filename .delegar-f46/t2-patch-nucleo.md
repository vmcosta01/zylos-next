Tarefa: escrever o arquivo novo `crates/zylos-ferramentas/src/patch.rs` (parte 1 de 2: só o formato, sem disco) de um projeto Rust (edição 2021). Comentários e mensagens em português do Brasil; identificadores sem acento.

O que é: o formato de "patch" que modelos de código usam para mudar vários arquivos de uma vez (o mesmo do `apply_patch` do Codex/openworker, licença MIT). Exemplo:

*** Begin Patch
*** Add File: novo/c.txt
+linha 1
+linha 2
*** Delete File: velho.txt
*** Update File: src/a.rs
*** Move to: src/b.rs
@@ fn soma
 contexto
-linha tirada
+linha posta
 contexto
@@
-outra
+troca
*** End of File
*** End Patch

Regras do formato:
- Primeira linha não vazia `*** Begin Patch`, última `*** End Patch` (aceite espaços no fim das linhas de marcação e `\r\n`).
- `*** Add File: <caminho>`: seguem linhas que começam com `+` (o conteúdo é o resto da linha). Conteúdo final = linhas juntas com `\n` e um `\n` no fim.
- `*** Delete File: <caminho>`: sem corpo.
- `*** Update File: <caminho>`, opcional `*** Move to: <novo caminho>` logo depois, e um ou mais trechos. Cada trecho começa com `@@` (o texto depois de `@@ ` é uma dica de onde fica, pode estar vazio) — o primeiro trecho pode vir sem `@@`. Linhas do trecho: ` ` (contexto), `-` (tira), `+` (põe). Linha vazia dentro de trecho conta como contexto vazio. `*** End of File` marca que o trecho encosta no fim do arquivo.
- Caminho vazio, caminho absoluto ou com `..` é erro de análise (a parte 2 ainda resolve dentro da pasta de trabalho, mas recuse cedo).
- Update sem nenhum trecho e sem Move é erro. O mesmo caminho em duas operações é erro.

API pública exata (a parte 2 depende dela):

```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho { pub dica: Option<String>, pub antes: Vec<String>, pub depois: Vec<String>, pub fim_do_arquivo: bool }
// antes = linhas de contexto e '-' em ordem; depois = contexto e '+' em ordem.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operacao {
    Criar { caminho: String, conteudo: String },
    Apagar { caminho: String },
    Mudar { caminho: String, mover_para: Option<String>, trechos: Vec<Trecho> },
}

impl Operacao { pub fn caminho(&self) -> &str }

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroPatch {
    #[error("linha {linha}: {motivo}")]
    Formato { linha: usize, motivo: String },
    #[error("{caminho}: o trecho {numero} não bate com o arquivo{dica}")]
    TrechoNaoAchado { caminho: String, numero: usize, dica: String },
}

pub fn analisar(texto: &str) -> Result<Vec<Operacao>, ErroPatch>;

/// Aplica os trechos em ordem sobre o texto original e devolve o novo texto.
pub fn aplicar_trechos(caminho: &str, original: &str, trechos: &[Trecho]) -> Result<String, ErroPatch>;
```

Como `aplicar_trechos` acha cada trecho: trabalhe com as linhas do original (`split('\n')`, lembrando se terminava com `\n`). Para cada trecho, a partir da posição onde o anterior terminou: se tem dica, primeiro ande até a primeira linha que contém a dica (se achar). Procure a sequência `antes` exata; se não achar, tente de novo comparando com `trim_end()`; depois com `trim()`. Se `fim_do_arquivo`, procure só encostado no fim. `antes` vazio (trecho só com `+`) insere no fim do arquivo (ou na posição da dica, logo depois dela, se tiver). Não achou: `ErroPatch::TrechoNaoAchado` com `numero` começando em 1 e `dica` = `format!(" (perto de \"{d}\")")` ou vazio. Preserve o `\n` final do original.

Testes em `#[cfg(test)] mod testes`: analisa o exemplo acima (3 operações, Move certo, 2 trechos, fim_do_arquivo no segundo); erros de formato (sem Begin, sem End, caminho com `..`, caminho absoluto, Update vazio, caminho repetido) com número da linha; aplicar com espaços no fim diferentes ainda acha; trecho que não existe dá TrechoNaoAchado numero 2 quando o 1 bate; dois trechos em sequência no mesmo arquivo; `\r\n` no patch funciona; arquivo sem `\n` final continua sem.

Sem `unwrap()` fora dos testes. Use só std e `thiserror` (já é dependência). Comece o arquivo com um `//!` curto que cita: "Formato do apply_patch do openworker (MIT, harness/runtime/src/coding/patch.rs), F46.4".
FORMATO DA RESPOSTA (obrigatório, a resposta passa por um canal que perde espaços no começo da linha e linhas curtas):
- Responda SÓ com código Rust, sem explicação e sem cercas ```.
- Comece CADA linha com "¦ " (barra quebrada e um espaço), inclusive linhas vazias ("¦ ").
- Troque cada espaço de recuo no começo da linha por "·" (ponto do meio). Ex.: "¦ ····let x = 1;".
- Não deixe nenhuma linha de fora, nem as que só fecham bloco ("}", "});").
