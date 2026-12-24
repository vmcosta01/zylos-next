Você escreve Rust (edição 2021) para o crate `zylos-juridico` do zylos-next. Responda em UM passo, sem usar ferramentas, sem pensar em voz alta e sem explicar nada. Sua resposta tem teto de 4096 tokens: seja compacto, até 120 linhas.
Formato: só o código, sem cercas, sem indentação nenhuma (o rustfmt arruma), CADA linha começando com "¦ " e a última linha "¦ // FIM".
Regras: comentários curtos em português; PROIBIDO unwrap, expect, unwrap_or_else com unwrap dentro, panic e índice direto em fatias (use .get, iteradores); sem dependência nova (há `regex` 1 e `chrono`). A crate `regex` NÃO tem lookahead nem lookbehind: um regex com (?= ou (?! não compila. Compile em `static R: OnceLock<Option<Regex>>` com `Regex::new(..).ok()`. Posições de regex são em BYTES: use `frase.get(..inicio)`, nunca chars().take(inicio). Já existe `crate::normas::sem_acento(&str) -> String` (minúsculas, sem acento).


Tarefa: ajuste `prazo_teor.rs` (código atual abaixo). Já existem, em outros arquivos, e você só usa:
- `Escrito` ganhou dois campos: `uteis: bool` (o juiz escreveu "úteis") e `terceiro: Option<String>` (a quem o prazo foi dado, quando é ente público ou auxiliar, e não a parte).
- `ordem_teor::pode_ser_penal(orgao: &str, classe: &str) -> bool`: o órgão mistura crime e cível e a classe não decide.
- `prazo_escrito::audiencias(limpo: &str) -> Vec<(NaiveDate, Option<String>, String)>`: data, hora e trecho das audiências marcadas.
Mudanças:
1. `Conta` ganha `pub terceiro: Option<String>`.
2. `conta_escrita` recebe um `corridos: bool` no lugar do `Regime`: converte DiasUteis em DiasCorridos só se `corridos && !e.uteis`. Copia `e.terceiro` para a conta e, quando há, acrescenta ao `como` ", dado a: {terceiro}".
3. Em `calcular`: corridos = regime Penal ou Eleitoral. Se `pode_ser_penal` e o regime não é corridos, e o escrito é DiasUteis sem `uteis`, entram as duas contas (úteis e corridos).
4. Ordem das contas: primeiro as da parte (terceiro None), depois as de terceiro; dentro de cada grupo, a mais cedo primeiro. Só una contas de mesmo vencimento se as duas são do mesmo grupo.
5. Avisos: o de "mais de um prazo possível" só quando há mais de uma conta da parte. Se há conta de terceiro junto com conta da parte: "o prazo dado a {terceiro} aparece por último; se você defende quem recebeu essa ordem, ele é o seu". Se só há conta de terceiro: "o único prazo escrito foi dado a {terceiro}; confira se há algum para a sua parte".
6. Para cada audiência com data >= datas.publicacao, um aviso no começo da lista: "audiência marcada para 10/03/2026 às 14:30: «trecho»" (sem " às" quando não há hora). Audiências aparecem mesmo sem nenhum prazo.
7. `aviso_regime`: só diz "; contei em dias corridos" quando alguma conta foi de fato contada em corridos por causa do regime.
Responda só com: a struct Conta, aviso_regime, conta_escrita, conta_legal, calcular e as auxiliares novas. Nenhuma função com mais de 60 linhas: divida `calcular`.

Código atual:
//! O prazo de uma intimação (F82.1): o que o juiz escreveu vale mais que a regra geral, e na
//! dúvida saem as duas contas, a mais cedo primeiro. É sempre estimativa.

use crate::calendario::{Calendario, SemExpediente};
use crate::djen::Datas;
use crate::ordem_teor::{ordem, regime, PrazoLegal, Regime};
use crate::prazo_escrito::{achar, frases, limpar, outro_comeco, Escrito, Unidade};
use chrono::{Duration, NaiveDate};

#[derive(Debug, Clone, Copy, Default)]
/// De onde veio a intimação.
pub struct Origem<'a> {
    pub texto: &'a str,
    pub tribunal: &'a str,
    pub orgao: &'a str,
    pub classe: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Um vencimento estimado e de onde ele saiu.
pub struct Conta {
    pub vencimento: NaiveDate,
    pub como: String,
    pub escrito: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
/// As contas possíveis, a mais cedo primeiro. Sem contas: não se sabe o prazo.
pub struct Prazo {
    pub peca: Option<&'static str>,
    pub contas: Vec<Conta>,
    pub avisos: Vec<String>,
}

fn aviso_regime(r: Regime) -> Option<String> {
    let (nome, corridos) = match r {
        Regime::Comum => return None,
        Regime::Juizado => ("juizado", false),
        Regime::Trabalhista => ("a Justiça do Trabalho", false),
        Regime::Eleitoral => ("a Justiça Eleitoral", true),
        Regime::Penal => ("processo penal ou da infância", true),
    };
    let conta = if corridos {
        "; contei em dias corridos"
    } else {
        ""
    };
    Some(format!(
        "{nome} não segue os prazos do CPC: só mostro prazo que esteja escrito no teor{conta}"
    ))
}

fn texto_unidade(u: Unidade) -> &'static str {
    match u {
        Unidade::DiasUteis => "dias úteis",
        Unidade::DiasCorridos => "dias corridos",
        Unidade::Horas => "horas",
        Unidade::Ate(_) => "data",
    }
}

fn conta_escrita(e: &Escrito, datas: &Datas, cal: &Calendario, reg: Regime) -> Option<Conta> {
    if e.quantidade == 0 && !matches!(e.unidade, Unidade::Ate(_)) {
        return None;
    }
    let unidade = match (e.unidade, reg) {
        (Unidade::DiasUteis, Regime::Penal | Regime::Eleitoral) => Unidade::DiasCorridos,
        (u, _) => u,
    };
    let mais = |d: NaiveDate, n: u32| {
        let d = d.checked_add_signed(Duration::days(i64::from(n)))?;
        Some(if cal.util(d) { d } else { cal.proximo_util(d) })
    };
    let vencimento = match unidade {
        Unidade::DiasUteis => cal.vencimento(datas.inicio_prazo, e.quantidade),
        Unidade::DiasCorridos => mais(datas.inicio_prazo, e.quantidade - 1)?,
        // Da publicação, sem a hora: 48 horas são dois dias corridos.
        Unidade::Horas => mais(datas.publicacao, e.quantidade / 24)?,
        // Data que já passou é de outro assunto ("valores pagos até...").
        Unidade::Ate(d) if d < datas.publicacao => return None,
        Unidade::Ate(d) => d,
    };
    let como = match unidade {
        Unidade::Ate(_) => format!("data escrita no teor: «{}»", e.trecho),
        _ => format!(
            "{} {}, prazo escrito no teor: «{}»",
            e.quantidade,
            texto_unidade(unidade),
            e.trecho
        ),
    };
    Some(Conta {
        vencimento,
        como,
        escrito: true,
    })
}

fn conta_legal(p: &PrazoLegal, datas: &Datas, cal: &Calendario) -> Conta {
    let vencimento = cal.vencimento(datas.inicio_prazo, p.dias);
    let como = if p.residual {
        format!(
            "{} dias úteis, {}, regra geral quando o juiz não fixa prazo ({})",
            p.dias, p.peca, p.artigo
        )
    } else {
        format!(
            "{} dias úteis, {}, prazo da lei ({})",
            p.dias, p.peca, p.artigo
        )
    };
    Conta {
        vencimento,
        como,
        escrito: false,
    }
}

fn tem_recesso(cal: &Calendario, inicio: NaiveDate, fim: NaiveDate) -> bool {
    let mut d = inicio;
    while d <= fim {
        if matches!(cal.sem_expediente(d), Some(SemExpediente::Recesso)) {
            return true;
        }
        match d.checked_add_signed(Duration::days(1)) {
            Some(n) => d = n,
            None => return false,
        }
    }
    false
}

/// Os vencimentos estimados de uma intimação.
pub fn calcular(o: &Origem<'_>, datas: &Datas, cal: &Calendario) -> Prazo {
    let limpo = limpar(o.texto);
    if limpo.trim().is_empty() {
        return Prazo::default();
    }
    let fr = frases(&limpo);
    let ord = ordem(&fr, o.classe);
    let esc = achar(&limpo);
    let reg = regime(o.tribunal, o.orgao, o.classe);
    let mut contas: Vec<Conta> = Vec::new();
    for e in &esc {
        if let Some(c) = conta_escrita(e, datas, cal, reg) {
            contas.push(c);
        }
    }
    if reg == Regime::Comum {
        let tem_escrito_na_frase = esc.iter().any(|e| Some(e.frase) == ord.frase);
        for p in &ord.legais {
            if p.residual && tem_escrito_na_frase {
                continue;
            }
            contas.push(conta_legal(p, datas, cal));
        }
    }
    // As escritas entraram antes: com o mesmo vencimento, a escrita vem primeiro no texto.
    contas.sort_by_key(|c| c.vencimento);
    let mut unidas: Vec<Conta> = Vec::new();
    for c in contas {
        match unidas.last_mut() {
            Some(u) if u.vencimento == c.vencimento => {
                u.como.push_str(" · também ");
                u.como.push_str(&c.como);
                u.escrito |= c.escrito;
            }
            _ => unidas.push(c),
        }
    }
    let mut avisos: Vec<String> = Vec::new();
    if unidas.len() > 1 {
        avisos.push("há mais de um prazo possível; o de cima é o mais cedo. Resolve lendo o inteiro teor: qual ato é seu e qual prazo o juiz fixou".to_string());
    }
    if let Some(n) = ord.nota {
        avisos.push(n.to_string());
    }
    if let Some(t) = outro_comeco(&limpo) {
        avisos.push(format!(
            "o teor diz outro começo de prazo («{}»); as datas acima contam da publicação",
            t
        ));
    }
    avisos.extend(aviso_regime(reg));
    if unidas
        .iter()
        .any(|c| tem_recesso(cal, datas.disponibilizacao, c.vencimento))
    {
        avisos.push("a conta pulou o recesso (20/12 a 20/01); em caso urgente o prazo pode correr nele (arts. 214 e 215 do CPC)".to_string());
    }
    Prazo {
        peca: ord.peca,
        contas: unidas,
        avisos,
    }
}
