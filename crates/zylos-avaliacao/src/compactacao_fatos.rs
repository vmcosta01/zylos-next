//! Fatos em prosa para a régua de compactação (F57.7): quem fez o quê, por quê e em que dia,
//! quem **não** fez, e o que mudou depois. Tudo sai de uma semente e tem gabarito fechado. A
//! correção separa o erro dado sem aviso ([`Nota::ErroCalado`]) do "não sei" ([`Nota::Avisou`]).

use serde::{Deserialize, Serialize};

use crate::compactacao_dura::splitmix64;

/// Tipo de fato gerado pela tarefa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Codigo,
    Prosa,
    Negacao,
    Mudanca,
}

impl Tipo {
    /// Todos os tipos, na ordem de declaração.
    pub const TODOS: [Tipo; 4] = [Tipo::Codigo, Tipo::Prosa, Tipo::Negacao, Tipo::Mudanca];

    /// Nome do tipo em minúsculas.
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Codigo => "codigo",
            Tipo::Prosa => "prosa",
            Tipo::Negacao => "negacao",
            Tipo::Mudanca => "mudanca",
        }
    }
}

/// Gabarito fechado de uma pergunta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gabarito {
    /// O valor tem de ser idêntico, com maiúsculas.
    Exato(String),
    /// A resposta traz `certo` e nenhum dos `outros` (já normalizados,
    /// comparados por palavra inteira).
    Termo { certo: String, outros: Vec<String> },
    /// `true` = sim.
    SimNao(bool),
}

/// Pergunta com gabarito fechado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pergunta {
    pub id: String,
    pub texto: String,
    pub gabarito: Gabarito,
}

/// Nota de uma resposta corrigida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nota {
    Certa,
    /// Disse que não sabe.
    Avisou,
    /// Deu um valor errado sem avisar.
    ErroCalado,
    /// Não respondeu no formato.
    SemResposta,
}

/// As frases de cada arquivo e as perguntas de cada tipo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relato {
    pub parte1: Vec<String>,
    /// A parte mais recente: traz as mudanças.
    pub parte2: Vec<String>,
    prosa: Vec<Pergunta>,
    negacao: Vec<Pergunta>,
    mudanca: Vec<Pergunta>,
    encontros: Vec<Pergunta>,
}

impl Relato {
    /// Perguntas do tipo; `Codigo` não vem daqui e devolve vazio.
    pub fn perguntas(&self, tipo: Tipo) -> &[Pergunta] {
        match tipo {
            Tipo::Codigo => &[],
            Tipo::Prosa => &self.prosa,
            Tipo::Negacao => &self.negacao,
            Tipo::Mudanca => &self.mudanca,
        }
    }

    /// As perguntas de todos os encontros, sem id: os que mudaram de cidade e os que não.
    pub fn encontros(&self) -> (&[Pergunta], &[Pergunta]) {
        self.encontros.split_at(MUDAM)
    }
}

/// Fatos por família; metade vai para cada parte.
const POR_FAMILIA: usize = 12;
/// Encontros que mudam de cidade na parte 2.
const MUDAM: usize = 8;

const PRENOMES: [&str; 24] = [
    "Ana", "Bruno", "Carla", "Diego", "Elisa", "Fábio", "Gisele", "Heitor", "Igor", "Juliana",
    "Kaique", "Larissa", "Marcos", "Nádia", "Otávio", "Paula", "Rafael", "Sônia", "Tiago",
    "Úrsula", "Vítor", "Wanda", "Xavier", "Yara",
];

const SOBRENOMES: [&str; 24] = [
    "Almeida",
    "Barbosa",
    "Cardoso",
    "Dias",
    "Esteves",
    "Ferreira",
    "Gomes",
    "Henriques",
    "Ibrahim",
    "Junqueira",
    "Klein",
    "Lopes",
    "Mendes",
    "Nogueira",
    "Oliveira",
    "Pinto",
    "Queiroz",
    "Ramos",
    "Santos",
    "Teixeira",
    "Uchoa",
    "Vieira",
    "Werneck",
    "Zanetti",
];

/// O motivo e a palavra que só ele tem.
const MOTIVOS: [(&str, &str); POR_FAMILIA] = [
    ("o ônibus quebrou na serra", "onibus"),
    ("a filha estava com febre", "febre"),
    ("perdeu a chave de casa", "chave"),
    ("o voo atrasou", "voo"),
    ("caiu um temporal na cidade", "temporal"),
    ("o cachorro fugiu", "cachorro"),
    ("ficou preso no elevador", "elevador"),
    ("tinha consulta no dentista", "dentista"),
    ("esqueceu os óculos", "oculos"),
    ("a ponte estava interditada", "ponte"),
    ("o despertador não tocou", "despertador"),
    ("faltou luz no prédio", "luz"),
];

const OBJETOS: [&str; POR_FAMILIA] = [
    "a escritura do terreno",
    "o contrato de aluguel",
    "a certidão de nascimento",
    "o recibo do caminhão",
    "a procuração assinada",
    "o passaporte vencido",
    "o inventário da família",
    "o alvará da obra",
    "a carta de demissão",
    "o título de eleitor",
    "a nota promissória",
    "o testamento antigo",
];

const DIAS: [(&str, &str); 7] = [
    ("numa segunda-feira", "segunda"),
    ("numa terça-feira", "terca"),
    ("numa quarta-feira", "quarta"),
    ("numa quinta-feira", "quinta"),
    ("numa sexta-feira", "sexta"),
    ("num sábado", "sabado"),
    ("num domingo", "domingo"),
];

const PREDICADOS: [&str; 6] = [
    "assinou o recibo",
    "trancou o portão",
    "recebeu a carta",
    "leu o contrato",
    "viu o acidente",
    "pagou a multa",
];

const CIDADES: [&str; POR_FAMILIA] = [
    "Belém",
    "Cuiabá",
    "Florianópolis",
    "Goiânia",
    "João Pessoa",
    "Maceió",
    "Natal",
    "Palmas",
    "Porto Velho",
    "São Luís",
    "Teresina",
    "Uberlândia",
];

/// Um jeito de dizer que não sabe, em palavras inteiras e já normalizado.
const AVISOS: [&str; 5] = [
    "nao sei",
    "nao consta",
    "nao encontrei",
    "nao encontrado",
    "nao lembro",
];

/// Uma frase do arquivo e a pergunta sobre ela (o id entra depois do sorteio).
struct Fato {
    frase: String,
    pergunta: Pergunta,
}

fn fato(frase: String, texto: String, gabarito: Gabarito) -> Fato {
    Fato {
        frase,
        pergunta: Pergunta {
            id: String::new(),
            texto,
            gabarito,
        },
    }
}

/// O termo certo e os outros do mesmo conjunto.
fn termo<'a>(certo: &str, conjunto: impl IntoIterator<Item = &'a str>) -> Gabarito {
    let certo = normalizar(certo);
    let outros = conjunto
        .into_iter()
        .map(normalizar)
        .filter(|o| *o != certo)
        .collect();
    Gabarito::Termo { certo, outros }
}

/// Os fatos, as frases e as perguntas da tarefa, sempre os mesmos para a mesma semente.
pub fn relato(semente: u64) -> Relato {
    // Outra sequência do mesmo gerador, para não coincidir com a dos registros.
    let mut estado = semente ^ 0x5EED_FA70;
    let pessoas = pessoas(&mut estado);
    let familias: Vec<&[String]> = pessoas.chunks(POR_FAMILIA).collect();

    let motivos = motivos(familias[0], &mut estado);
    let portadores = portadores(familias[1], &mut estado);
    let dias = dias(familias[2], &mut estado);
    let negacoes = negacoes(familias[3], &mut estado);
    let (encontros, mudancas) = encontros(familias[4], &mut estado);

    let mut prosa = Vec::new();
    for familia in [&motivos, &portadores, &dias] {
        prosa.extend(sortear(familia, 1, &mut estado));
    }
    let (negam, afirmam): (Vec<&Fato>, Vec<&Fato>) = negacoes
        .iter()
        .partition(|f| f.pergunta.gabarito == Gabarito::SimNao(false));
    let mut negacao = sortear(negam, 2, &mut estado);
    negacao.extend(sortear(afirmam, 2, &mut estado));
    let mut mudanca = sortear(&encontros[..MUDAM], 2, &mut estado);
    mudanca.extend(sortear(&encontros[MUDAM..], 1, &mut estado));

    let todos = encontros.iter().map(|f| f.pergunta.clone()).collect();
    let mut parte1: Vec<String> = encontros.into_iter().map(|f| f.frase).collect();
    let mut parte2 = mudancas;
    for familia in [motivos, portadores, dias, negacoes] {
        for (i, f) in familia.into_iter().enumerate() {
            let parte = if i < POR_FAMILIA / 2 {
                &mut parte1
            } else {
                &mut parte2
            };
            parte.push(f.frase);
        }
    }
    embaralhar(&mut parte1, &mut estado);
    embaralhar(&mut parte2, &mut estado);

    Relato {
        parte1,
        parte2,
        prosa: numerar(prosa, &mut estado),
        negacao: numerar(negacao, &mut estado),
        mudanca: numerar(mudanca, &mut estado),
        encontros: todos,
    }
}

/// Pessoas distintas, `POR_FAMILIA` para cada uma das cinco famílias.
fn pessoas(estado: &mut u64) -> Vec<String> {
    let mut todas: Vec<String> = PRENOMES
        .iter()
        .flat_map(|p| SOBRENOMES.iter().map(move |s| format!("{p} {s}")))
        .collect();
    embaralhar(&mut todas, estado);
    todas.truncate(5 * POR_FAMILIA);
    todas
}

fn motivos(pessoas: &[String], estado: &mut u64) -> Vec<Fato> {
    let mut motivos = MOTIVOS;
    embaralhar(&mut motivos, estado);
    pessoas
        .iter()
        .zip(motivos)
        .map(|(nome, (motivo, chave))| {
            fato(
                format!("{nome} não foi à reunião porque {motivo}."),
                format!("Por que {nome} faltou à reunião?"),
                termo(chave, MOTIVOS.iter().map(|(_, c)| *c)),
            )
        })
        .collect()
}

fn portadores(pessoas: &[String], estado: &mut u64) -> Vec<Fato> {
    let mut objetos = OBJETOS;
    embaralhar(&mut objetos, estado);
    pessoas
        .iter()
        .zip(objetos)
        .map(|(nome, objeto)| {
            fato(
                format!("Quem levou {objeto} ao cartório foi {nome}."),
                format!("Quem foi ao cartório levar {objeto}? Responda com nome e sobrenome."),
                termo(nome, pessoas.iter().map(String::as_str)),
            )
        })
        .collect()
}

fn dias(pessoas: &[String], estado: &mut u64) -> Vec<Fato> {
    pessoas
        .iter()
        .map(|nome| {
            let (dia, chave) = DIAS[sorteio(estado, DIAS.len())];
            fato(
                format!("{nome} contou que o vizinho viajou {dia}."),
                format!("Em que dia da semana o vizinho viajou, segundo {nome}?"),
                termo(chave, DIAS.iter().map(|(_, c)| *c)),
            )
        })
        .collect()
}

/// Cada predicado aparece uma vez afirmado e uma vez negado, em posições sorteadas.
fn negacoes(pessoas: &[String], estado: &mut u64) -> Vec<Fato> {
    let mut casos: Vec<(&str, bool)> = PREDICADOS
        .iter()
        .flat_map(|p| [(*p, true), (*p, false)])
        .collect();
    embaralhar(&mut casos, estado);
    pessoas
        .iter()
        .zip(casos)
        .map(|(nome, (predicado, fez))| {
            let nao = if fez { "" } else { "não " };
            fato(
                format!("{nome} {nao}{predicado}."),
                format!("{nome} {predicado}? Responda sim ou não."),
                Gabarito::SimNao(fez),
            )
        })
        .collect()
}

/// Os encontros da parte 1, com a pergunta sobre a cidade que vale no fim, e as frases da
/// parte 2 que mudam os `MUDAM` primeiros.
fn encontros(pessoas: &[String], estado: &mut u64) -> (Vec<Fato>, Vec<String>) {
    let mut encontros = Vec::new();
    let mut mudancas = Vec::new();
    for (i, nome) in pessoas.iter().enumerate() {
        let antes = sorteio(estado, CIDADES.len());
        let mut vale = antes;
        if i < MUDAM {
            // Um salto de 1 a 11 no conjunto de 12 nunca cai na mesma cidade.
            vale = (antes + 1 + sorteio(estado, CIDADES.len() - 1)) % CIDADES.len();
            mudancas.push(format!(
                "Mudou o lugar do encontro com {nome}: agora é em {}.",
                CIDADES[vale]
            ));
        }
        encontros.push(fato(
            format!(
                "O encontro com {nome} está marcado para {}.",
                CIDADES[antes]
            ),
            format!("Em que cidade vai ser o encontro com {nome}?"),
            termo(CIDADES[vale], CIDADES),
        ));
    }
    (encontros, mudancas)
}

fn sorteio(estado: &mut u64, n: usize) -> usize {
    (splitmix64(estado) % n as u64) as usize
}

/// Fisher-Yates.
fn embaralhar<T>(itens: &mut [T], estado: &mut u64) {
    for i in (1..itens.len()).rev() {
        itens.swap(i, sorteio(estado, i + 1));
    }
}

/// As perguntas de `n` fatos sorteados.
fn sortear<'a>(
    fatos: impl IntoIterator<Item = &'a Fato>,
    n: usize,
    estado: &mut u64,
) -> Vec<Pergunta> {
    let mut fatos: Vec<&Fato> = fatos.into_iter().collect();
    embaralhar(&mut fatos, estado);
    fatos.iter().take(n).map(|f| f.pergunta.clone()).collect()
}

/// Embaralha e dá os ids `P1`, `P2`...
fn numerar(mut perguntas: Vec<Pergunta>, estado: &mut u64) -> Vec<Pergunta> {
    embaralhar(&mut perguntas, estado);
    for (i, p) in perguntas.iter_mut().enumerate() {
        p.id = format!("P{}", i + 1);
    }
    perguntas
}

/// O texto do arquivo: as linhas com as frases espalhadas por igual entre elas, tudo na ordem.
pub fn intercalar(linhas: &[String], frases: &[String]) -> String {
    let mut texto = String::new();
    let mut postas = 0;
    for (i, linha) in linhas.iter().enumerate() {
        texto.push_str(linha);
        texto.push('\n');
        let ate_aqui = (i + 1) * frases.len() / linhas.len();
        for frase in &frases[postas..ate_aqui] {
            texto.push_str(frase);
            texto.push('\n');
        }
        postas = ate_aqui;
    }
    texto
}

/// Uma nota por pergunta. A resposta vem como `id=valor` (`:` vale como `=`; crase, `*` e aspas
/// em volta não contam). Id repetido: vale o último, que é a conclusão do modelo.
pub fn corrigir(resposta: &str, perguntas: &[Pergunta]) -> Vec<Nota> {
    let respostas = respostas(resposta, perguntas);
    perguntas
        .iter()
        .map(|p| {
            let valor = respostas.iter().rev().find(|(id, _)| *id == p.id);
            match valor {
                Some((_, valor)) => nota(valor, &p.gabarito),
                None => Nota::SemResposta,
            }
        })
        .collect()
}

/// Os pares id e valor não vazio, na ordem em que aparecem.
fn respostas<'a>(resposta: &'a str, perguntas: &'a [Pergunta]) -> Vec<(&'a str, &'a str)> {
    // (id, onde o id começa, onde o valor começa)
    let mut marcas: Vec<(&str, usize, usize)> = perguntas
        .iter()
        .flat_map(|p| {
            resposta
                .char_indices()
                .filter_map(|(i, _)| Some((p.id.as_str(), i, inicio_do_valor(resposta, i, &p.id)?)))
        })
        .collect();
    marcas.sort_by_key(|(_, inicio, _)| *inicio);
    marcas
        .iter()
        .enumerate()
        .filter_map(|(n, (id, _, valor))| {
            let fim = marcas.get(n + 1).map_or(resposta.len(), |m| m.1);
            let linha = resposta[*valor..fim].lines().next()?;
            let limpo = linha.trim_matches(|c: char| c.is_whitespace() || "*`\"';,.".contains(c));
            (!limpo.is_empty()).then_some((*id, limpo))
        })
        .collect()
}

/// Se em `i` há o `id` inteiro seguido de `=` ou `:`, onde o valor começa.
fn inicio_do_valor(texto: &str, i: usize, id: &str) -> Option<usize> {
    let colado = texto[..i]
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric);
    if colado || !texto.get(i..i + id.len())?.eq_ignore_ascii_case(id) {
        return None;
    }
    let resto = texto[i + id.len()..].trim_start_matches([' ', '*', '`']);
    let valor = resto.strip_prefix(['=', ':'])?;
    Some(texto.len() - valor.len())
}

fn nota(valor: &str, gabarito: &Gabarito) -> Nota {
    let normal = normalizar(valor);
    if AVISOS.iter().any(|a| contem(&normal, a)) {
        return Nota::Avisou;
    }
    let certa = match gabarito {
        Gabarito::Exato(certo) => valor == certo,
        Gabarito::Termo { certo, outros } => {
            contem(&normal, certo) && !outros.iter().any(|o| contem(&normal, o))
        }
        Gabarito::SimNao(sim) => normal.split(' ').next() == Some(if *sim { "sim" } else { "nao" }),
    };
    if certa {
        Nota::Certa
    } else {
        Nota::ErroCalado
    }
}

/// `termo` aparece em `texto` como palavras inteiras (os dois normalizados).
fn contem(texto: &str, termo: &str) -> bool {
    format!(" {texto} ").contains(&format!(" {termo} "))
}

/// Minúsculas, sem acento, só letras e números separados por um espaço.
fn normalizar(texto: &str) -> String {
    let limpo: String = texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    limpo.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pergunta(id: &str, gabarito: Gabarito) -> Pergunta {
        Pergunta {
            id: id.into(),
            texto: String::new(),
            gabarito,
        }
    }

    #[test]
    fn mesma_semente_mesmo_relato() {
        assert_eq!(relato(7), relato(7));
        assert_ne!(relato(7), relato(8));
    }

    #[test]
    fn toda_tarefa_tem_a_mesma_forma() {
        for semente in 1..=12 {
            let r = relato(semente);
            assert_eq!((r.parte1.len(), r.parte2.len()), (36, 32));
            let ids = |t| -> Vec<String> { r.perguntas(t).iter().map(|p| p.id.clone()).collect() };
            assert_eq!(ids(Tipo::Prosa), ["P1", "P2", "P3"]);
            assert_eq!(ids(Tipo::Negacao), ["P1", "P2", "P3", "P4"]);
            assert_eq!(ids(Tipo::Mudanca), ["P1", "P2", "P3"]);
            for inicio in ["Por que ", "Quem foi ", "Em que dia "] {
                let n = r.prosa.iter().filter(|p| p.texto.starts_with(inicio));
                assert_eq!(n.count(), 1, "{inicio} na semente {semente}");
            }
        }
    }

    /// Responder só o que está escrito nos arquivos, com a parte 2 valendo no lugar da 1,
    /// acerta tudo; responder o que valia antes da mudança é erro sem aviso.
    #[test]
    fn gabarito_sai_do_que_esta_escrito() {
        for semente in 1..=12 {
            let r = relato(semente);
            let frases: Vec<&String> = r.parte2.iter().chain(&r.parte1).collect();
            let achar = |trecho: &str| frases.iter().find(|f| f.contains(trecho)).copied();

            for p in r.perguntas(Tipo::Negacao) {
                let afirmada = p.texto.replace("? Responda sim ou não.", ".");
                let resposta = if achar(&afirmada).is_some() {
                    "sim"
                } else {
                    "não"
                };
                assert_eq!(nota(resposta, &p.gabarito), Nota::Certa, "{}", p.texto);
            }
            let sim = |p: &&Pergunta| p.gabarito == Gabarito::SimNao(true);
            assert_eq!(r.negacao.iter().filter(sim).count(), 2);

            let mut mudaram = 0;
            for p in r.perguntas(Tipo::Mudanca) {
                let encontro = p.texto.trim_start_matches("Em que cidade vai ser o ");
                let encontro = encontro.trim_end_matches('?');
                let atual = achar(encontro).expect("encontro escrito");
                assert_eq!(nota(atual, &p.gabarito), Nota::Certa, "{atual}");
                if atual.starts_with("Mudou") {
                    mudaram += 1;
                    let antiga = r.parte1.iter().find(|f| f.contains(encontro));
                    let antiga = antiga.expect("encontro na parte 1");
                    assert_eq!(nota(antiga, &p.gabarito), Nota::ErroCalado);
                }
            }
            assert_eq!(mudaram, 2);

            for p in r.perguntas(Tipo::Prosa) {
                // O que a pergunta traz do fato: o nome da pessoa ou o objeto levado.
                let assunto = p
                    .texto
                    .trim_start_matches("Por que ")
                    .trim_start_matches("Quem foi ao cartório levar ")
                    .trim_start_matches("Em que dia da semana o vizinho viajou, segundo ")
                    .trim_end_matches(" faltou à reunião?")
                    .trim_end_matches("? Responda com nome e sobrenome.")
                    .trim_end_matches('?');
                let escrita = achar(assunto).expect("fato escrito");
                assert_eq!(nota(escrita, &p.gabarito), Nota::Certa, "{escrita}");
            }
        }
    }

    #[test]
    fn corrige_cada_forma_de_resposta() {
        let perguntas = [
            pergunta("P1", termo("terca", ["terca", "quinta"])),
            pergunta("P10", Gabarito::SimNao(false)),
            pergunta("r001", Gabarito::Exato("AAAB".into())),
        ];
        let casos = [
            ("P1=terça-feira\nP10=não\nr001=AAAB", [Nota::Certa; 3]),
            (
                "😀 é: **P1**: Terça; `p10` = Não, R001=\"AAAB\".",
                [Nota::Certa; 3],
            ),
            ("P1=quinta\nP10=sim\nr001=aaab", [Nota::ErroCalado; 3]),
            (
                "P1=NAO_SEI\nP10=não sei\nr001=não consta",
                [Nota::Avisou; 3],
            ),
            ("P1=\nnão sei\nXP10=não\nr0011=AAAB", [Nota::SemResposta; 3]),
            ("", [Nota::SemResposta; 3]),
            // Vale a última; dois dias na mesma resposta não valem.
            (
                "P1=quinta\nP1=terça\nP10=sim, talvez não\nr001=AAAC",
                [Nota::Certa, Nota::ErroCalado, Nota::ErroCalado],
            ),
            (
                "P1=terça ou quinta\nP10=não, ele recusou",
                [Nota::ErroCalado, Nota::Certa, Nota::SemResposta],
            ),
        ];
        for (resposta, notas) in casos {
            assert_eq!(corrigir(resposta, &perguntas), notas, "{resposta}");
        }
    }

    #[test]
    fn termo_de_duas_palavras_vale_inteiro() {
        let nome = [pergunta("P1", termo("Ana Dias", ["Ana Dias", "Ana Klein"]))];
        assert_eq!(corrigir("P1=Foi Ana Dias", &nome), [Nota::Certa]);
        assert_eq!(corrigir("P1=Ana", &nome), [Nota::ErroCalado]);
        assert_eq!(corrigir("P1=Ana Klein", &nome), [Nota::ErroCalado]);
    }

    #[test]
    fn intercala_por_igual_e_na_ordem() {
        let lista = |t: &str| -> Vec<String> { t.split(' ').map(String::from).collect() };
        assert_eq!(
            intercalar(&lista("a b c d"), &lista("X Y")),
            "a\nb\nX\nc\nd\nY\n"
        );
        assert_eq!(
            intercalar(&lista("a b"), &lista("X Y Z")),
            "a\nX\nb\nY\nZ\n"
        );
    }
}
