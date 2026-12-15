Tarefa: escrever UMA função Rust (edição 2021, comentários em português do Brasil, identificadores sem acento) para o arquivo `crates/zylos-ferramentas/src/patch.rs`, que já tem estes tipos (não reescreva):

```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trecho { pub dica: Option<String>, pub antes: Vec<String>, pub depois: Vec<String>, pub fim_do_arquivo: bool }
// antes = linhas de contexto e '-' em ordem; depois = contexto e '+' em ordem (sem o prefixo).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroPatch {
    #[error("linha {linha}: {motivo}")]
    Formato { linha: usize, motivo: String },
    #[error("{caminho}: o trecho {numero} não bate com o arquivo{dica}")]
    TrechoNaoAchado { caminho: String, numero: usize, dica: String },
}
```

Escreva:

```
/// Aplica os trechos em ordem sobre o texto original e devolve o novo texto.
pub fn aplicar_trechos(caminho: &str, original: &str, trechos: &[Trecho]) -> Result<String, ErroPatch>
```
Como `aplicar_trechos` acha cada trecho: trabalhe com as linhas do original (`split('\n')`, lembrando se terminava com `\n`). Para cada trecho, a partir da posição onde o anterior terminou: se tem dica, primeiro ande até a primeira linha que contém a dica (se achar). Procure a sequência `antes` exata; se não achar, tente de novo comparando com `trim_end()`; depois com `trim()`. Se `fim_do_arquivo`, procure só encostado no fim. `antes` vazio (trecho só com `+`) insere no fim do arquivo (ou na posição da dica, logo depois dela, se tiver). Não achou: `ErroPatch::TrechoNaoAchado` com `numero` começando em 1 e `dica` = `format!(" (perto de \"{d}\")")` ou vazio. Preserve o `\n` final do original.

Testes em `#[cfg(test)] mod testes_aplicar` (`use super::*;`): espaços no fim diferentes ainda acham; trecho que não existe dá TrechoNaoAchado numero 2 quando o 1 bate; dois trechos em sequência no mesmo arquivo; arquivo sem `\n` final continua sem; `fim_do_arquivo` só casa no fim; trecho só com `+` acrescenta no fim; a dica leva ao segundo de dois lugares iguais. Monte os `Trecho` à mão nos testes. Sem `unwrap()` fora dos testes.
FORMATO DA RESPOSTA (obrigatório, a resposta passa por um canal que perde espaços no começo da linha e linhas curtas):
- Responda SÓ com código Rust, sem explicação e sem cercas ```.
- Comece CADA linha com "¦ " (barra quebrada e um espaço), inclusive linhas vazias ("¦ ").
- Troque cada espaço de recuo no começo da linha por "·" (ponto do meio). Ex.: "¦ ····let x = 1;".
- Não deixe nenhuma linha de fora, nem as que só fecham bloco ("}", "});").
