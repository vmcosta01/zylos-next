//! A ordem de leitura dos autos (F92.3): por qual peça começar, qual vem depois, o motivo e a
//! página. O tipo e a data da peça dão a ordem de base. O modelo pode escrever o motivo e sugerir
//! trocas; o que ele manda é conferido contra a lista de peças antes de aparecer.

use serde::{Deserialize, Serialize};

use crate::cobertura::{Estado, PecaAutos};
use crate::normas::sem_acento;

const MOTIVO_MAX: usize = 200;

/// O papel da peça no processo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Papel {
    Inicial,
    Defesa,
    Replica,
    Prova,
    Decisao,
    Recurso,
    /// Petição comum, certidão, procuração, comprovante.
    Apoio,
}

impl Papel {
    /// As peças que contam a história do processo; o resto vem depois.
    fn principal(self) -> bool {
        self != Papel::Apoio
    }

    fn motivo(self) -> &'static str {
        match self {
            Papel::Inicial => "o que se pede e os fatos que sustentam o pedido",
            Papel::Defesa => "o que a outra parte nega e o que ela alega",
            Papel::Replica => "a resposta à defesa e o que ficou controvertido",
            Papel::Prova => "o que foi apurado sobre os fatos",
            Papel::Decisao => "o que o juízo decidiu e por quê",
            Papel::Recurso => "o que se tenta mudar na decisão",
            Papel::Apoio => "documento de apoio, para consulta",
        }
    }
}

/// O papel pelo nome que o sistema deu à peça.
pub fn papel(titulo: &str) -> Papel {
    let t = sem_acento(titulo);
    let palavras: Vec<&str> = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let comeca = |radicais: &[&str]| {
        palavras
            .iter()
            .any(|p| radicais.iter().any(|r| p.starts_with(r)))
    };
    let tem = |frases: &[&str]| frases.iter().any(|f| t.contains(f));
    // "Certidão de publicação da sentença", "Procuração da contestação": o começo manda.
    let primeira = palavras.first().copied().unwrap_or("");
    if [
        "certida",
        "procuraca",
        "substabelec",
        "comprovante",
        "guia",
        "intimac",
        "mandado",
        "oficio",
        "carta",
        "aviso",
        "documento",
        "anexo",
    ]
    .iter()
    .any(|r| primeira.starts_with(r))
    {
        return Papel::Apoio;
    }
    if tem(&[
        "embargos a execucao",
        "embargos monitorios",
        "embargos do devedor",
    ]) {
        return Papel::Defesa;
    }
    if comeca(&["contrarraz", "apelac", "agravo", "recurso"])
        || tem(&[
            "embargos de declaracao",
            "embargos infringentes",
            "razoes recursais",
        ])
    {
        return Papel::Recurso;
    }
    if comeca(&["replica"])
        || tem(&[
            "impugnacao a contestacao",
            "manifestacao sobre a contestacao",
        ])
    {
        return Papel::Replica;
    }
    if comeca(&["contestac", "reconvenc"])
        || tem(&[
            "defesa previa",
            "defesa preliminar",
            "resposta a acusacao",
            "resposta do reu",
            "impugnacao ao cumprimento",
            "impugnacao as primeiras declaracoes",
            "excecao de pre",
        ])
        || primeira == "defesa"
    {
        return Papel::Defesa;
    }
    if comeca(&["sentenc", "acorda", "decisa", "despacho", "liminar"]) {
        return Papel::Decisao;
    }
    if comeca(&["inicial", "exordial", "denuncia"]) {
        return Papel::Inicial;
    }
    if comeca(&["laudo", "pericia", "depoimento", "oitiva"])
        || palavras.contains(&"ata")
        || tem(&[
            "termo de audiencia",
            "estudo social",
            "estudo psicossocial",
            "primeiras declaracoes",
            "ultimas declaracoes",
        ])
    {
        return Papel::Prova;
    }
    Papel::Apoio
}

fn papel_da(p: &PecaAutos) -> Papel {
    papel(p.titulo.as_deref().unwrap_or(""))
}

/// A ordem de base: a inicial, as outras peças principais pela data, as de apoio pela data e, no
/// fim, as sem data. Devolve posições da lista.
pub fn ordem_de_base(pecas: &[PecaAutos]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..pecas.len()).collect();
    v.sort_by_cached_key(|&i| {
        let p = &pecas[i];
        let papel = papel_da(p);
        let grupo = match (&p.data, papel) {
            (None, _) => 3,
            (_, Papel::Inicial) => 0,
            (_, x) if x.principal() => 1,
            _ => 2,
        };
        (grupo, p.data.clone(), papel, i)
    });
    v
}

/// Uma linha do roteiro como o modelo sugeriu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sugestao {
    pub peca: String,
    #[serde(default)]
    pub motivo: Option<String>,
    #[serde(default)]
    pub pagina: Option<usize>,
}

/// Uma linha do roteiro conferido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Posição na lista de peças.
    pub peca: usize,
    pub motivo: String,
    pub pagina: Option<usize>,
}

/// O roteiro e o que foi recusado do que o modelo sugeriu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roteiro {
    pub itens: Vec<Item>,
    pub recusas: Vec<String>,
}

/// Junta a ordem de base com as sugestões. A peça que não existe, a página fora da peça e a troca
/// que passa uma peça sem data para a frente são recusadas; a que faltou volta ao lugar dela.
pub fn montar(pecas: &[PecaAutos], sugestoes: &[Sugestao]) -> Roteiro {
    let base = ordem_de_base(pecas);
    let mut recusas = Vec::new();
    let mut pedidos: Vec<(usize, &Sugestao)> = Vec::new();
    for s in sugestoes {
        match pecas.iter().position(|p| p.tem_id(&s.peca)) {
            None => recusas.push(format!("não há peça {}", s.peca)),
            Some(i) if pedidos.iter().any(|(j, _)| *j == i) => {
                recusas.push(format!("{} veio repetida", s.peca));
            }
            Some(i) => pedidos.push((i, s)),
        }
    }
    let ordem = trocar(pecas, &base, &pedidos, &mut recusas);
    let itens = ordem
        .into_iter()
        .map(|i| {
            let p = &pecas[i];
            let s = pedidos.iter().find(|(j, _)| *j == i).map(|(_, s)| *s);
            let motivo = s
                .and_then(|s| s.motivo.as_deref())
                .map(uma_linha)
                .filter(|m| !m.is_empty())
                .unwrap_or_else(|| papel_da(p).motivo().to_string());
            let tem_pagina = p.paginado && !p.paginas.is_empty();
            let pagina = match s.and_then(|s| s.pagina) {
                Some(n) if tem_pagina && (p.pagina_inicio..=p.pagina_fim()).contains(&n) => Some(n),
                Some(n) => {
                    recusas.push(format!("{} não tem página {n}", p.id));
                    tem_pagina.then_some(p.pagina_inicio)
                }
                None => tem_pagina.then_some(p.pagina_inicio),
            };
            Item {
                peca: i,
                motivo,
                pagina,
            }
        })
        .collect();
    Roteiro { itens, recusas }
}

/// As peças sugeridas trocam de lugar só entre elas: ocupam, na ordem do modelo, os lugares que
/// já eram delas na ordem de base. O resto não se mexe.
fn trocar(
    pecas: &[PecaAutos],
    base: &[usize],
    pedidos: &[(usize, &Sugestao)],
    recusas: &mut Vec<String>,
) -> Vec<usize> {
    let mut novos = pedidos.iter().map(|(i, _)| *i);
    let ordem: Vec<usize> = base
        .iter()
        .map(|&i| {
            if pedidos.iter().any(|(j, _)| *j == i) {
                novos.next().unwrap_or(i)
            } else {
                i
            }
        })
        .collect();
    let sem_data = |i: &usize| pecas[*i].data.is_none();
    let no_fim = ordem.iter().skip_while(|i| !sem_data(i)).all(sem_data);
    if !no_fim {
        recusas.push("peça sem data fica no fim; valeu a ordem de base".into());
        return base.to_vec();
    }
    // A inicial, a defesa e as decisões contam a história na ordem em que aconteceram.
    let historia = |v: &[usize]| -> Vec<usize> {
        v.iter()
            .copied()
            .filter(|&i| {
                matches!(
                    papel_da(&pecas[i]),
                    Papel::Inicial | Papel::Defesa | Papel::Decisao
                )
            })
            .collect()
    };
    if historia(&ordem) != historia(base) {
        recusas.push(
            "inicial, defesa e decisões ficam na ordem em que aconteceram; valeu a ordem de base"
                .into(),
        );
        return base.to_vec();
    }
    ordem
}

fn uma_linha(s: &str) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    t.chars().take(MOTIVO_MAX).collect()
}

/// O roteiro em texto. `estados` vem de [`crate::cobertura::conferir`].
pub fn texto(r: &Roteiro, pecas: &[PecaAutos], estados: &[Estado]) -> String {
    let mut s = String::from("**Ordem de leitura dos autos**\n\n");
    let mut avisou = false;
    for (n, item) in r.itens.iter().enumerate() {
        let (Some(p), Some(estado)) = (pecas.get(item.peca), estados.get(item.peca)) else {
            continue;
        };
        if p.data.is_none() && !avisou {
            avisou = true;
            s.push_str("\nSem data nos autos, por isso no fim (confira onde entram):\n\n");
        }
        let titulo = p.titulo.as_deref().unwrap_or("sem nome");
        let data = p
            .data
            .as_deref()
            .and_then(|d| chrono::NaiveDate::parse_from_str(d.get(..10)?, "%Y-%m-%d").ok())
            .map_or(String::new(), |d| format!(", {}", d.format("%d/%m/%Y")));
        let pagina = item.pagina.map_or(String::new(), |n| format!(", pág. {n}"));
        let estado = match estado {
            Estado::NaoLida(motivo) => format!(" **[não lida: {motivo}]**"),
            _ => String::new(),
        };
        s.push_str(&format!(
            "{}. {titulo} ({}{data}{pagina}): {}{estado}\n",
            n + 1,
            p.id,
            item.motivo
        ));
    }
    s
}

#[cfg(test)]
mod testes;
