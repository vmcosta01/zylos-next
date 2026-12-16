Você escreve Rust para o crate `zylos-juridico` do projeto zylos (item F66.8 "datas e valores na prosa"). Nomes e comentários em português do Brasil. Dependências já disponíveis: regex, serde, chrono, rusqlite, std.

## Objetivo
A peça (petição, sentença) não pode trazer número, data ou valor que não tenha apoio no grafo do caso. Ideia (reescrita do zero): extrair da prosa valores em dinheiro, datas e quantidades e reprovar o que não aparece em nenhum "apoio" (textos do caso: valores e trechos das declarações; afirmações, evidências e fontes do grafo do exner).

## Parte 1 — arquivo NOVO `crates/zylos-juridico/src/prosa.rs` (inteiro)
API:
```rust
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Numero { pub tipo: &'static str /* "valor" | "data" | "quantidade" */, pub bruto: String, pub canonico: String }
/// Valores ("R$ 1.234,56", "1 mil reais", "10%"), datas ("13/08/2026", "13 de agosto de 2026", "13.08.2026") e quantidades com unidade ("30 dias", "12 parcelas", "5 anos", "3 meses", "2 horas"). Datas viram "aaaa-mm-dd". Valores usam `crate::caso::valor_normalizado`. Quantidade vira "<n> <unidade no singular sem acento>" ("30 dias"→"30 dia"; "trinta dias" fica de fora).
pub fn numeros(texto: &str) -> Vec<Numero>;
/// Os números da peça que não aparecem em nenhum apoio (comparando pelo canônico). Ficam de fora (nunca reprovam): número de artigo/parágrafo/inciso ("art. 5º", "§ 2º", "inciso III"), "fls. 12", número de lei/súmula/decreto ("Lei nº 8.078/90", "Súmula 7"), número de processo CNJ, anos soltos de 4 dígitos, e qualquer coisa dentro de aspas (citação). Duplicatas saem uma vez.
pub fn sem_apoio(peca: &str, apoios: &[String]) -> Vec<Numero>;
```
Testes (no fim, `#[cfg(test)] mod testes`): "R$ 1.000,00" na peça e "1 mil reais" no apoio → com apoio; data "13 de agosto de 2026" ≡ "13/08/2026"; "R$ 5.000,00" sem apoio → reprovado; "art. 1.001", "Lei nº 8.078/90", "fls. 12" e "0000000-00.2026.8.26.0100" não reprovam; valor entre aspas não reprova; "30 dias" com apoio "prazo de 30 (trinta) dias" → com apoio.

## Parte 2 — edições (JSONL) em arquivos existentes
- `crates/zylos-juridico/src/lib.rs`: `pub mod prosa;` depois de `pub mod prova;` (a linha existe).
- `crates/zylos-juridico/src/caso.rs`: novo método em `impl Caso` (perto de `declaracoes`): `pub fn apoios(&self) -> Result<Vec<String>, ErroCaso>` que devolve, de todas as declarações, o `valor` e o `trecho` (dois itens por declaração), `SELECT valor, trecho FROM declaracoes ORDER BY id`.
- `crates/zylos-juridico/src/exner.rs`, em `produzir`, logo antes de `let voz = crate::voz::avaliar(&texto(&blocos));`: prova "datas e valores com apoio no grafo" usando `crate::prosa::sem_apoio(&texto(&blocos), &apoios)` onde apoios = textos das afirmações + `evidencia.detalhe` + `fontes.citacao` do grafo; reprovado = `prova(..., false, lista dos brutos separada por ", ")`.
- `crates/zylos-juridico/src/ato.rs`: em `Manifesto`, campo novo `pub numeros_sem_apoio: Vec<String>` (depois de `voz_pontos`); nova função `pub fn manifesto_com_apoios(ato: &Ato, documento: &str, acervo: &Acervo, apoios: Option<&[String]>) -> Manifesto` com o corpo atual de `manifesto` + a conferência: com `Some(apoios)`, `crate::prosa::sem_apoio(documento, apoios)` vira `numeros_sem_apoio` (brutos) e, se não vazio, `falta.push(format!("{} número(s), data(s) ou valor(es) sem apoio no caso: {}", n, lista))`; com `None` fica vazio. `manifesto(ato, documento, acervo)` passa a chamar `manifesto_com_apoios(ato, documento, acervo, None)`. Um teste no mod de testes de ato.rs.
- `apps/zylos-cli/src/ato.rs`: a variante `Pronto { documento, acervo }` ganha `/// Banco do caso (F64.5): reprova número, data ou valor sem apoio nele` `#[arg(long)] caso: Option<PathBuf>,`; no tratamento, se `caso` veio, `zylos_juridico::caso::Caso::abrir(&c)` → `.apoios()` e chama `ato::manifesto_com_apoios(&ato, &doc, &acervo, Some(&apoios))`, senão `ato::manifesto`.

PROTOCOLO DE RESPOSTA (obrigatório): primeiro o arquivo novo prosa.rs, cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·"; depois uma linha só com "=====EDICOES=====" e então as edições, uma por linha em JSONL {"arquivo":"...","antes":"<trecho exato atual e único>","depois":"<novo>"}. Nada além disso.

## Trechos atuais
### crates/zylos-juridico/src/caso.rs (funções de valor)

/// As palavras normalizadas (sem acento, minúsculas, sem pontuação de borda).
fn tokens(s: &str) -> Vec<String> {
    sem_acento(s)
        .split_whitespace()
        .map(|t| {
            t.trim_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '$' | '%' | '€' | '£'))
                .to_string()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

const MOEDAS: &[(&str, &str)] = &[
    ("", ""),
    ("r$", ""),
    ("reais", ""),
    ("real", ""),
    ("€", "€"),
    ("euro", "€"),
    ("euros", "€"),
    ("£", "£"),
    ("libra", "£"),
    ("libras", "£"),
];
const MAGNITUDES: &[(&str, usize)] = &[
    ("milhoes", 6),
    ("bilhoes", 9),
    ("milhao", 6),
    ("bilhao", 9),
    ("mil", 3),
];

fn moeda(m: &str) -> Option<&'static str> {
    let m = m
        .strip_prefix("de")
        .filter(|r| MOEDAS.iter().any(|(k, _)| k == r))
        .unwrap_or(m);
    MOEDAS.iter().find(|(k, _)| *k == m).map(|(_, v)| *v)
}

/// A forma canônica de um valor para comparar: "R$ 1.000,00", "1000 reais" e "1 mil reais"
/// viram "1000"; "1,5 milhão" vira "1500000"; texto que não é valor fica só normalizado.
pub fn valor_normalizado(valor: &str) -> String {
    let junto: String = tokens(valor).concat();
    // Tira o ponto de milhar ("1.000" → "1000") sem tocar no decimal.
    let sem_milhar = crate::prova::normaliza(&junto);
    canonico(&sem_milhar).unwrap_or(sem_milhar)
}

fn canonico(s: &str) -> Option<String> {
    let (sinal, s) = match s.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", s),
    };
    let (s, pct) = match s.strip_suffix('%') {
        Some(r) => (r, "%"),
        None => (s, ""),
    };
    let ini = s.find(|c: char| c.is_ascii_digit())?;
    let (prefixo, resto) = s.split_at(ini);
    let fim_num = resto
        .find(|c: char| !c.is_ascii_digit() && c != ',' && c != '.')
        .unwrap_or(resto.len());
    let (numero, sufixo) = resto.split_at(fim_num);
    // Um separador decimal só (vírgula ou ponto); mais de um é data ou outra coisa.
    let partes: Vec<&str> = numero.split([',', '.']).collect();
    let (inteiro, decimal) = match partes.as_slice() {
        [i] => (*i, ""),
        [i, d] => (*i, *d),
        _ => return None,
    };
    let (exp, sufixo) = MAGNITUDES
        .iter()
        .find_map(|(k, e)| sufixo.strip_prefix(k).map(|r| (*e, r)))
        .unwrap_or((0, sufixo));
    let marcador = moeda(if prefixo.is_empty() { sufixo } else { prefixo })?;
    if !prefixo.is_empty() && !sufixo.is_empty() && moeda(sufixo).is_none() {
        return None;
    }
    let digitos = format!("{inteiro}{decimal}");
    let ponto = inteiro.len() + exp;
    let (i, d) = if ponto >= digitos.len() {
        (
            format!("{digitos}{}", "0".repeat(ponto - digitos.len())),
            String::new(),
        )
    } else {
        (
            digitos[..ponto].to_string(),
            digitos[ponto..].trim_end_matches('0').to_string(),
        )
    };
    let i = i.trim_start_matches('0');
    let i = if i.is_empty() { "0" } else { i };
    Some(if d.is_empty() {
        format!("{sinal}{marcador}{i}{pct}")
    } else {
        format!("{sinal}{marcador}{i}.{d}{pct}")
    })
}

/// O valor aparece no trecho? Compara com cada janela de palavras do trecho (até
/// max(8, palavras do valor)), já normalizadas: "R$ 1.000" casa com "a quantia de R$ 1.000,00".
pub fn valor_no_trecho(valor: &str, trecho: &str) -> bool {
    let alvo = valor_normalizado(valor);
    if alvo.chars().count() < 3 && !alvo.chars().any(|c| c.is_ascii_digit()) {
        // Valor curto demais para provar alguma coisa ("a", "x").
        return false;
    }
    let t = tokens(trecho);
    let teto = tokens(valor).len().max(8);
    (1..=teto).any(|w| {
        t.windows(w)
            .any(|janela| valor_normalizado(&janela.join(" ")) == alvo)
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// As declarações de uma chave: (id, pessoa, valor, referência).
    pub fn declaracoes(&self, chave: &str) -> Result<Vec<Vista>, ErroCaso> {
        let mut st = self.db.prepare(
            "SELECT d.id, p.nome, d.valor, d.refere_se_a FROM declaracoes d
             JOIN pessoas p ON p.id = d.pessoa_id WHERE d.chave = ?1 ORDER BY d.id",
        )?;
        let v = st
            .query_map([chave], |r| {
                Ok(Vista {
                    id: r.get(0)?,
                    pessoa: r.get(1)?,
                    valor: r.get(2)?,
                    refere_se_a: r.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
### crates/zylos-juridico/src/ato.rs (Manifesto e manifesto)
#[derive(Debug, Clone, Serialize)]
pub struct Manifesto {
    pub portao_aberto: bool,
    pub questoes_pendentes: Vec<String>,
    pub teses_orfas: Vec<String>,
    pub secoes_sem_ancora: Vec<String>,
    pub citacoes_inexistentes: Vec<String>,
    pub citacoes_a_conferir: Vec<String>,
    pub mencoes_nao_lidas: usize,
    pub acervo_degradado: bool,
    pub voz_pontos: u32,
    /// Tudo verde.
    pub pronto: bool,
    /// O que falta, em frases.
    pub falta: Vec<String>,
}

/// Monta o manifesto do documento contra o estado do ato e o acervo de normas.
pub fn manifesto(ato: &Ato, documento: &str, acervo: &Acervo) -> Manifesto {
    let questoes_pendentes = ato.pendencias();
    let teses_orfas = ato.teses_orfas();
    let secoes_sem_ancora: Vec<String> = ato
        .secoes
        .iter()
        .filter(|s| !secao_ancorada(s, documento))
    }
    if voz.pontos > 0 {
        falta.push(format!(
            "marcas de texto de máquina ({} ponto(s))",
            voz.pontos
        ));
    }
    Manifesto {
        portao_aberto: ato.portao_aberto(),
        pronto: falta.is_empty(),
        questoes_pendentes,
        teses_orfas,
        secoes_sem_ancora,
        citacoes_inexistentes,
        citacoes_a_conferir,
        mencoes_nao_lidas: r.nao_classificadas.len(),
        acervo_degradado: r.acervo_degradado,
        voz_pontos: voz.pontos,
        falta,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
### crates/zylos-juridico/src/exner.rs (trecho de produzir)
            item: "citações conferidas no acervo".into(),
            estado: if ok { "observado" } else { "verificar" },
            detalhe: ruins.join(" | "),
        });
    }
    let voz = crate::voz::avaliar(&texto(&blocos));
    provas.push(prova(
        "voz sem marca de máquina",
        voz.pontos == 0,
        voz.achados
            .iter()
            .map(|a| a.trecho.clone())
### apps/zylos-cli/src/ato.rs
    },
    /// O mapa: questões, teses, decisões e o que falta decidir
    Mapa,
    /// O manifesto do documento: pronto ou o que falta (sai com 1 se não estiver pronto)
    Pronto {
        documento: PathBuf,
        /// Pasta do acervo de normas
        #[arg(long, env = "ZYLOS_CORPUS_LEIS")]
        acervo: PathBuf,
    },
}
        AcaoAto::Pronto { documento, acervo } => {
            let doc = std::fs::read_to_string(&documento)
                .with_context(|| format!("lendo {}", documento.display()))?;
            let acervo = Acervo::carregar(&acervo).context("lendo o acervo de normas")?;
            let m = ato::manifesto(&ato, &doc, &acervo);
            if json {
### lib.rs
33:pub mod ato;
34:pub mod audiencia;
35:pub mod autos;
36:pub mod calendario;
37:pub mod caso;
38:pub mod cnj;
39:pub mod datajud;
40:pub mod djen;
41:pub mod exner;
42:pub mod extrair;
43:pub mod normas;
44:pub mod prova;
45:pub mod verificar;
46:pub mod voz;
