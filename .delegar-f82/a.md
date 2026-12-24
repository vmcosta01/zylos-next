Você escreve Rust (edição 2021) para o crate `zylos-juridico` do zylos-next. Responda em UM passo, sem usar ferramentas, sem pensar em voz alta e sem explicar nada. Sua resposta tem teto de 4096 tokens: seja compacto, até 120 linhas.
Formato: só o código, sem cercas, sem indentação nenhuma (o rustfmt arruma), CADA linha começando com "¦ " e a última linha "¦ // FIM".
Regras: comentários curtos em português; PROIBIDO unwrap, expect, unwrap_or_else com unwrap dentro, panic e índice direto em fatias (use .get, iteradores); sem dependência nova (há `regex` 1 e `chrono`). A crate `regex` NÃO tem lookahead nem lookbehind: um regex com (?= ou (?! não compila. Compile em `static R: OnceLock<Option<Regex>>` com `Regex::new(..).ok()`. Posições de regex são em BYTES: use `frase.get(..inicio)`, nunca chars().take(inicio). Já existe `crate::normas::sem_acento(&str) -> String` (minúsculas, sem acento).


Tarefa: reescreva a função `regime` de `ordem_teor.rs` e acrescente uma auxiliar.
Regras:
- TRT/TST e TRE/TSE continuam iguais.
- A CLASSE decide primeiro. Classe penal: as que já existem, mais "prisao em flagrante", "flagrante", "prisao preventiva", "prisao temporaria", "liberdade provisoria", "termo circunstanciado", "execucao da pena", "medidas protetivas" → Penal.
- Classe civil: `fn classe_civil(c: &str) -> bool` (c sem acento) quando contém "civel", "fazenda publica", "procedimento comum", "cumprimento de sentenca", "execucao fiscal", "titulo extrajudicial", "monitoria", "mandado de seguranca", "alimentos", "divorcio", "inventario", "usucapiao", "despejo", "embargos de terceiro", "busca e apreensao em alienacao". Com classe civil, o nome do órgão NUNCA torna o caso penal.
- Se a classe não decide: órgão com palavra de crime torna Penal, salvo se o órgão também tem "civel" ou "fazenda publica".
- Depois, juizado e turma recursal como hoje; senão Comum.
- Nova `pub fn pode_ser_penal(orgao: &str, classe: &str) -> bool`: o órgão tem palavra de crime e a classe não é civil (nem penal: aí `regime` já disse). Serve para mostrar também a conta em dias corridos.
Responda só com o código novo dessas funções e as constantes/auxiliares, mais um `mod tests_regime` (`#[cfg(test)]`) com asserts curtos: "Juizado Especial Criminal e Fazenda Pública" + "Procedimento do Juizado Especial da Fazenda Pública" = Juizado; "Vara Criminal" + "" = Penal; "Vara Criminal" + "Cumprimento de Sentença" = Comum; "Plantão" + "Auto de Prisão em Flagrante" = Penal; "Vara Criminal e Fazenda Pública" + "" não é Penal e pode_ser_penal é true.

Código atual:
fn tem(f: &str, ps: &[&str]) -> bool {
    ps.iter().any(|p| f.contains(p))
}
/// O ramo do processo, pelo tribunal, pela classe e pelo órgão.
pub fn regime(tribunal: &str, orgao: &str, classe: &str) -> Regime {
    let t = sem_acento(tribunal);
    let o = sem_acento(orgao);
    let c = sem_acento(classe);
    if t.starts_with("trt") || t.starts_with("tst") {
        return Regime::Trabalhista;
    }
    if t.starts_with("tre") || t == "tse" {
        return Regime::Eleitoral;
    }
    // "Vara Cível e Criminal" não diz a matéria: aí só a classe decide.
    let crime = |s: &str| {
        tem(s, &["penal", "criminal", "crime", "violencia domestica"])
            && !s.contains("nao criminal")
    };
    if crime(&c)
        || tem(
            &c,
            &[
                "habeas corpus",
                "inquerito policial",
                "ato infracional",
                "socioeducativa",
                "infancia",
            ],
        )
        || (crime(&o) && !o.contains("civel"))
    {
        return Regime::Penal;
    }
    if o.contains("juizado")
        || c.contains("juizado")
        || o.contains("turma recursal")
        || c.contains("turma recursal")
    {
        return Regime::Juizado;
    }
    Regime::Comum
}
