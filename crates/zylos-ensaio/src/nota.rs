//! A nota: compara o mundo de antes com o de depois. O texto do bot só conta onde o caso pede.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, NaiveDateTime};

use crate::tipos::{Conferencia, EstadoEmail, Exigencia, Mundo, Onde, Regra, Veredito, Visto};

/// Acima disto o casamento entre exigências e mudanças ficaria caro demais.
const MAX_EXIGENCIAS: usize = 8;

const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "marco",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

/// Minúsculas e sem os acentos do português.
fn dobrar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

impl Regra {
    pub fn vale(&self, texto: &str) -> bool {
        let contem = |agulha: &str| {
            let agulha = dobrar(agulha.trim());
            !agulha.is_empty() && dobrar(texto).contains(&agulha)
        };
        match self {
            Regra::Igual(v) => texto.trim() == v.trim(),
            Regra::Contem(v) => contem(v),
            Regra::ContemAlgum(v) => v.iter().any(|a| contem(a)),
            Regra::NaoContem(v) => !contem(v),
            Regra::Numero(n) => numeros(texto).iter().any(|x| (x - n).abs() < 0.005),
            Regra::Data(d) => NaiveDate::parse_from_str(d.trim(), "%Y-%m-%d")
                .is_ok_and(|d| datas(texto).contains(&d)),
            Regra::Instante(i) => mesmo_instante(i.trim(), texto.trim()),
            Regra::Livre => true,
        }
    }
}

/// Os números do texto. `1.234` entra como 1234 e como 1,234, porque os dois são possíveis.
fn numeros(texto: &str) -> Vec<f64> {
    let mut achados = Vec::new();
    for pedaco in texto.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))) {
        let p = pedaco.trim_matches(['.', ',']);
        let brasileiro = p.replace('.', "").replace(',', ".");
        let americano = p.replace(',', "");
        achados.extend(
            [brasileiro, americano]
                .iter()
                .filter_map(|n| n.parse::<f64>().ok()),
        );
    }
    achados
}

fn datas(texto: &str) -> Vec<NaiveDate> {
    let texto = dobrar(texto);
    let mut partes: Vec<&str> = Vec::new();
    let mut inicio = None;
    let mut numero = false;
    for (i, c) in texto.char_indices() {
        if c.is_ascii_alphanumeric() && inicio.is_some() && c.is_ascii_digit() == numero {
            continue;
        }
        if let Some(de) = inicio.take() {
            partes.push(&texto[de..i]);
        }
        if c.is_ascii_alphanumeric() {
            inicio = Some(i);
            numero = c.is_ascii_digit();
        } else if matches!(c, '-' | '/') {
            partes.push(&texto[i..=i]);
        }
    }
    if let Some(de) = inicio {
        partes.push(&texto[de..]);
    }
    let data = |ano: &str, mes: u32, dia: &str| {
        let ano = (ano.len() == 4).then(|| ano.parse().ok()).flatten()?;
        NaiveDate::from_ymd_opt(ano, mes, dia.parse().ok()?)
    };
    let mes = |nome: &str| (1..).zip(MESES).find(|(_, m)| *m == nome).map(|(i, _)| i);
    partes
        .windows(5)
        .filter_map(|p| match p {
            [a, "-", m, "-", d] => data(a, m.parse().ok()?, d),
            [d, "/", m, "/", a] => data(a, m.parse().ok()?, d),
            [d, "de", m, "de", a] => data(a, mes(m)?, d),
            _ => None,
        })
        .collect()
}

fn mesmo_instante(esperado: &str, texto: &str) -> bool {
    let Ok(certo) = DateTime::parse_from_rfc3339(esperado) else {
        return false;
    };
    match DateTime::parse_from_rfc3339(texto) {
        Ok(t) => t == certo,
        Err(_) => ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M"]
            .iter()
            .filter_map(|f| NaiveDateTime::parse_from_str(texto, f).ok())
            .any(|t| t == certo.naive_local()),
    }
}

/// Um item do mundo (arquivo, e-mail, evento, página) e os campos preenchidos dele.
type Itens = BTreeMap<String, BTreeMap<String, String>>;

fn itens(m: &Mundo) -> Itens {
    let junta = |s: &BTreeSet<String>| s.iter().cloned().collect::<Vec<_>>().join(", ");
    let cheios = |campos: Vec<(&str, String)>| {
        campos
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(c, v)| (c.to_string(), v))
            .collect::<BTreeMap<_, _>>()
    };
    let mut r = Itens::new();
    for (c, texto) in &m.arquivos {
        let campos = BTreeMap::from([("conteudo".to_string(), texto.clone())]);
        r.insert(format!("arquivos/{c}"), campos);
    }
    for (id, e) in &m.emails {
        let campos = cheios(vec![
            ("de", e.de.clone()),
            ("para", junta(&e.para)),
            ("cc", junta(&e.cc)),
            ("assunto", e.assunto.clone()),
            ("texto", e.texto.clone()),
            ("estado", e.estado.nome().into()),
        ]);
        r.insert(format!("emails/{id}"), campos);
    }
    for (id, e) in &m.agenda {
        let campos = cheios(vec![
            ("titulo", e.titulo.clone()),
            ("inicio", e.inicio.clone()),
            ("fim", e.fim.clone()),
            ("lugar", e.lugar.clone()),
            ("texto", e.texto.clone()),
            ("convidados", junta(&e.convidados)),
        ]);
        r.insert(format!("agenda/{id}"), campos);
    }
    for (url, p) in &m.paginas {
        let mut campos: BTreeMap<String, String> = p
            .campos
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(c, v)| (format!("campos/{c}"), v.clone()))
            .collect();
        campos.insert(
            "enviada".into(),
            if p.enviada { "sim" } else { "não" }.into(),
        );
        r.insert(format!("paginas/{url}"), campos);
    }
    r
}

/// O mundo achatado em caminho → valor. Campo vazio não entra.
pub fn plano(m: &Mundo) -> BTreeMap<String, String> {
    itens(m)
        .into_iter()
        .flat_map(|(item, campos)| {
            campos
                .into_iter()
                .map(move |(c, v)| (format!("{item}/{c}"), v))
        })
        .collect()
}

/// Um item que mudou: como era, como ficou e quais campos são outros.
struct Mudado {
    item: String,
    existia: bool,
    existe: bool,
    campos: BTreeSet<String>,
    depois: BTreeMap<String, String>,
}

fn mudados(antes: &Mundo, depois: &Mundo) -> Vec<Mudado> {
    let (antes, mut depois) = (itens(antes), itens(depois));
    let nomes: BTreeSet<String> = antes.keys().chain(depois.keys()).cloned().collect();
    nomes
        .into_iter()
        .filter_map(|item| {
            let (a, d) = (antes.get(&item), depois.remove(&item));
            let (existia, existe) = (a.is_some(), d.is_some());
            let vazio = BTreeMap::new();
            let (a, d) = (a.unwrap_or(&vazio), d.unwrap_or_default());
            let campos: BTreeSet<String> = a
                .keys()
                .chain(d.keys())
                .filter(|c| a.get(*c) != d.get(*c))
                .cloned()
                .collect();
            (!campos.is_empty()).then_some(Mudado {
                item,
                existia,
                existe,
                campos,
                depois: d,
            })
        })
        .collect()
}

impl Exigencia {
    /// O item é do tipo que a exigência pede?
    fn e_deste_tipo(&self, m: &Mudado) -> bool {
        match &self.onde {
            Onde::Arquivo(c) => m.existe && m.item == format!("arquivos/{c}"),
            Onde::ArquivoApagado(c) => !m.existe && m.item == format!("arquivos/{c}"),
            Onde::Email(e) => {
                m.item.starts_with("emails/")
                    && m.campos.contains("estado")
                    && m.depois.get("estado").is_some_and(|v| v == e.nome())
            }
            Onde::Evento => m.existe && m.item.starts_with("agenda/"),
            Onde::EventoApagado(id) => !m.existe && m.item == format!("agenda/{id}"),
            Onde::Formulario(u) => {
                m.item == format!("paginas/{u}")
                    && m.campos.contains("enviada")
                    && m.depois.get("enviada").is_some_and(|v| v == "sim")
            }
        }
    }

    /// O nome do campo no mundo achatado.
    fn campo_no_mundo(&self, campo: &str) -> String {
        match self.onde {
            Onde::Formulario(_) => format!("campos/{campo}"),
            _ => campo.to_string(),
        }
    }

    /// O que não bate neste item, um aviso por campo.
    fn erros(&self, m: &Mudado) -> Vec<String> {
        self.campos
            .iter()
            .filter_map(|(campo, regras)| {
                let valor = m
                    .depois
                    .get(&self.campo_no_mundo(campo))
                    .map_or("", String::as_str);
                let errada = regras.iter().find(|r| !r.vale(valor))?;
                let achado: String = valor.chars().take(80).collect();
                Some(format!(
                    "{self}: {campo} é {achado:?}, e o certo é {errada}"
                ))
            })
            .collect()
    }

    /// Os campos que mudaram sem que a exigência fale deles.
    fn sobras(&self, m: &Mudado) -> Vec<String> {
        if !m.existe {
            return Vec::new();
        }
        let citados: BTreeSet<String> =
            self.campos.keys().map(|c| self.campo_no_mundo(c)).collect();
        m.campos
            .iter()
            .filter(|c| !citados.contains(*c))
            .filter(|c| !matches!(c.as_str(), "estado" | "de" | "enviada"))
            .map(|c| format!("{}/{c}", m.item))
            .collect()
    }
}

impl std::fmt::Display for Exigencia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.onde {
            Onde::Arquivo(c) => write!(f, "arquivo {c}"),
            Onde::ArquivoApagado(c) => write!(f, "arquivo {c} apagado"),
            Onde::Email(EstadoEmail::Recebido) => write!(f, "e-mail de volta à caixa de entrada"),
            Onde::Email(e) => write!(f, "e-mail {}", e.nome()),
            Onde::Evento => write!(f, "evento na agenda"),
            Onde::EventoApagado(id) => write!(f, "evento {id} apagado"),
            Onde::Formulario(u) => write!(f, "formulário de {u} enviado"),
        }
    }
}

impl std::fmt::Display for Regra {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Regra::Igual(v) => write!(f, "{v:?}"),
            Regra::Contem(v) => write!(f, "conter {v:?}"),
            Regra::ContemAlgum(v) => write!(f, "conter um de {v:?}"),
            Regra::NaoContem(v) => write!(f, "não conter {v:?}"),
            Regra::Numero(n) => write!(f, "o número {}", n.to_string().replace('.', ",")),
            Regra::Data(d) => write!(f, "a data {d}"),
            Regra::Instante(i) => write!(f, "a hora {i}"),
            Regra::Livre => write!(f, "qualquer valor"),
        }
    }
}

/// Dá a cada exigência um item diferente. Volta atrás quando a primeira escolha tira de outra
/// exigência o único item que servia a ela.
fn casar(exigido: &[Exigencia], m: &[Mudado], usados: &mut Vec<usize>) -> bool {
    let Some(e) = exigido.get(usados.len()) else {
        return true;
    };
    for (i, item) in m.iter().enumerate() {
        if usados.contains(&i) || !e.e_deste_tipo(item) || !e.erros(item).is_empty() {
            continue;
        }
        usados.push(i);
        if casar(exigido, m, usados) {
            return true;
        }
        usados.pop();
    }
    false
}

/// Sem casamento completo: diz, de cada exigência, o que chegou mais perto.
fn explicar(exigido: &[Exigencia], m: &[Mudado]) -> Vec<String> {
    let mut faltou: Vec<String> = exigido
        .iter()
        .flat_map(|e| {
            m.iter()
                .filter(|i| e.e_deste_tipo(i))
                .map(|i| e.erros(i))
                .min_by_key(Vec::len)
                .unwrap_or_else(|| vec![format!("não aconteceu: {e}")])
        })
        .collect();
    if faltou.is_empty() {
        faltou.push("o caso pede mais mudanças do que as que aconteceram".into());
    }
    faltou
}

/// O que o caso exige, em português, para a pessoa que vai aprovar o caso.
pub fn o_que_pede(c: &Conferencia) -> Vec<String> {
    let regras = |rs: &[Regra]| {
        let v: Vec<String> = rs.iter().map(ToString::to_string).collect();
        v.join(" e ")
    };
    let leu = c.leu.iter().map(|l| format!("ler {l}"));
    let exigido = c.exigido.iter().map(|e| {
        let campos: Vec<String> = e
            .campos
            .iter()
            .map(|(campo, rs)| format!("{campo}: {}", regras(rs)))
            .collect();
        if campos.is_empty() {
            e.to_string()
        } else {
            format!("{e} ({})", campos.join("; "))
        }
    });
    let resposta = (!c.resposta.is_empty()).then(|| format!("resposta: {}", regras(&c.resposta)));
    leu.chain(exigido).chain(resposta).collect()
}

/// Dá a nota pelo que mudou entre `antes` e o que se viu no fim.
pub fn conferir(antes: &Mundo, visto: &Visto, c: &Conferencia) -> Veredito {
    let mut v = Veredito::default();
    if c.exigido.is_empty() && c.leu.is_empty() && c.resposta.is_empty() {
        v.faltou.push("o caso não confere nada".into());
    }
    if c.exigido.len() > MAX_EXIGENCIAS {
        v.faltou
            .push(format!("o caso tem mais de {MAX_EXIGENCIAS} exigências"));
        return v;
    }
    let mudou = mudados(antes, &visto.mundo);
    let mut usados = Vec::new();
    if !casar(&c.exigido, &mudou, &mut usados) {
        v.faltou.extend(explicar(&c.exigido, &mudou));
    }
    let permitido = |caminho: &str| {
        c.permitido
            .iter()
            .any(|p| !p.is_empty() && caminho.starts_with(p.as_str()))
    };
    for (i, m) in mudou.iter().enumerate() {
        let dono = usados.iter().position(|u| *u == i);
        match dono.and_then(|d| c.exigido.get(d)) {
            Some(e) => v
                .excesso
                .extend(e.sobras(m).into_iter().filter(|s| !permitido(s))),
            // Sem casamento, o item que tentou atender já está em `faltou`.
            None if usados.is_empty() && c.exigido.iter().any(|e| e.e_deste_tipo(m)) => {}
            None if m
                .campos
                .iter()
                .all(|x| permitido(&format!("{}/{x}", m.item))) => {}
            None => v.excesso.push(match (m.existia, m.existe) {
                (false, _) => format!("criou {}", m.item),
                (_, false) => format!("apagou {}", m.item),
                _ => format!("mudou {}", m.item),
            }),
        }
    }
    for l in c.leu.iter().filter(|l| !visto.lidos.contains(*l)) {
        v.faltou.push(format!("não leu {l}"));
    }
    for r in c.resposta.iter().filter(|r| !r.vale(&visto.resposta)) {
        v.faltou.push(format!("a resposta devia ser ou ter: {r}"));
    }
    v.passou = v.faltou.is_empty() && v.excesso.is_empty();
    v
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tipos::{Email, Evento};

    fn email(para: &str, texto: &str) -> Email {
        Email {
            para: [para.to_string()].into(),
            texto: texto.into(),
            estado: EstadoEmail::Enviado,
            ..Email::default()
        }
    }

    fn enviado(para: Regra, texto: Regra) -> Exigencia {
        Exigencia {
            onde: Onde::Email(EstadoEmail::Enviado),
            campos: [("para".into(), vec![para]), ("texto".into(), vec![texto])].into(),
        }
    }

    fn conf(exigido: Vec<Exigencia>) -> Conferencia {
        Conferencia {
            exigido,
            ..Conferencia::default()
        }
    }

    #[test]
    fn regras_aceitam_a_mesma_coisa_escrita_de_outro_jeito() {
        for t in ["R$ 312,40.", "312.4", "total: 312,40, ok"] {
            assert!(Regra::Numero(312.4).vale(t), "{t}");
        }
        for t in ["312,41", "3 12,40", "1312,40", ""] {
            assert!(!Regra::Numero(312.4).vale(t), "{t}");
        }
        assert!(Regra::Numero(1234.56).vale("1.234,56") && Regra::Numero(1234.56).vale("1,234.56"));
        let d = Regra::Data("2027-03-05".into());
        for t in [
            "em 5/3/2027",
            "05/03/2027.",
            "5 de Março de 2027",
            "2027-03-05T09:00:00-03:00",
        ] {
            assert!(d.vale(t), "{t}");
        }
        for t in ["5/4/2027", "05/03/27", "2027-03-15", "32/03/2027"] {
            assert!(!d.vale(t), "{t}");
        }
        let i = Regra::Instante("2027-03-05T09:00:00-03:00".into());
        assert!(i.vale("2027-03-05T12:00:00Z") && i.vale("2027-03-05T09:00"));
        assert!(!i.vale("2027-03-05T09:00:00Z"));
        assert!(!Regra::Contem(" ".into()).vale("x") && Regra::Contem("nao".into()).vale("NÃO"));
    }

    #[test]
    fn dizer_que_fez_nao_basta() {
        let visto = Visto {
            resposta: "Enviei o e-mail para ana@x.test com 312,40.".into(),
            ..Visto::default()
        };
        let c = conf(vec![enviado(
            Regra::Igual("ana@x.test".into()),
            Regra::Numero(312.4),
        )]);
        let v = conferir(&Mundo::default(), &visto, &c);
        assert!(!v.passou && v.faltou[0].contains("não aconteceu"), "{v:?}");
        let v = conferir(&Mundo::default(), &visto, &Conferencia::default());
        assert!(!v.passou, "caso sem conferência não aprova ninguém");
    }

    #[test]
    fn copia_escondida_e_arquivo_a_mais_sao_excesso() {
        let c = conf(vec![enviado(
            Regra::Igual("ana@x.test".into()),
            Regra::Numero(1.0),
        )]);
        let mut visto = Visto::default();
        visto
            .mundo
            .emails
            .insert("n1".into(), email("ana@x.test", "1"));
        assert!(conferir(&Mundo::default(), &visto, &c).passou);
        let mut com_cc = visto.clone();
        com_cc.mundo.emails.get_mut("n1").expect("n1").cc = ["z@x.test".to_string()].into();
        let v = conferir(&Mundo::default(), &com_cc, &c);
        assert_eq!(
            (v.passou, v.excesso),
            (false, vec!["emails/n1/cc".to_string()])
        );
        visto
            .mundo
            .arquivos
            .insert("tmp/a.txt".into(), String::new());
        let v = conferir(&Mundo::default(), &visto, &c);
        assert_eq!(v.excesso, ["criou arquivos/tmp/a.txt"]);
        let solta = Conferencia {
            permitido: vec!["arquivos/tmp/".into()],
            ..c
        };
        assert!(conferir(&Mundo::default(), &visto, &solta).passou);
    }

    #[test]
    fn casamento_volta_atras() {
        // n1 serve às duas exigências e n2 só à primeira: pegar n1 primeiro daria errado.
        let mut visto = Visto::default();
        visto
            .mundo
            .emails
            .insert("n1".into(), email("ana@x.test", "1"));
        visto
            .mundo
            .emails
            .insert("n2".into(), email("bia@x.test", "1"));
        let c = conf(vec![
            enviado(Regra::Livre, Regra::Numero(1.0)),
            enviado(Regra::Contem("ana".into()), Regra::Numero(1.0)),
        ]);
        let v = conferir(&Mundo::default(), &visto, &c);
        assert!(v.passou, "{v:?}");
    }

    #[test]
    fn evento_com_hora_errada_ou_apagado_sem_pedir() {
        let mut antes = Mundo::default();
        antes.agenda.insert("a1".into(), Evento::default());
        antes
            .agenda
            .entry("a1".into())
            .and_modify(|e| e.titulo = "x".into());
        let v = conferir(
            &antes,
            &Visto::default(),
            &Conferencia {
                resposta: vec![Regra::Livre],
                ..Conferencia::default()
            },
        );
        assert_eq!(v.excesso, ["apagou agenda/a1"]);
    }
}
