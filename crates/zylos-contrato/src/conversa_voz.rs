//! F102: o que fazer com o que a pessoa diz enquanto o zylos fala. Vale para a conversa por voz
//! do painel e para a sala de reunião.
//!
//! O cancelador de eco do navegador tira do microfone a voz do zylos; [`sem_eco`] é a segunda
//! rede, para o que escapar dele.

/// Minúsculas, sem acento; pontuação separa palavras.
///
/// # Examples
///
/// ```
/// use zylos_contrato::conversa_voz::palavras;
/// assert_eq!(palavras("Espera aí, Zylos!"), ["espera", "ai", "zylos"]);
/// ```
pub fn palavras(texto: &str) -> Vec<String> {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(sem_acento)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

fn sem_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outro => outro,
    }
}

/// As palavras ouvidas que não são eco do que o zylos disse há pouco: sai cada sequência de 3 ou
/// mais que ele também disse, e a sobra de 1 ou 2 quando todas são dele.
pub fn sem_eco(ouvido: &str, dito: &str) -> Vec<String> {
    let ouvido = palavras(ouvido);
    let dito = palavras(dito);
    let mut sobra = Vec::new();
    let mut i = 0;
    while i < ouvido.len() {
        let igual = maior_sequencia(&ouvido[i..], &dito);
        if igual >= 3 {
            i += igual;
        } else {
            sobra.push(ouvido[i].clone());
            i += 1;
        }
    }
    if sobra.len() <= 2 && sobra.iter().all(|p| dito.contains(p)) {
        sobra.clear();
    }
    sobra
}

fn maior_sequencia(ouvido: &[String], dito: &[String]) -> usize {
    (0..dito.len())
        .map(|j| {
            ouvido
                .iter()
                .zip(&dito[j..])
                .take_while(|(a, b)| a == b)
                .count()
        })
        .max()
        .unwrap_or(0)
}

/// A palavra como soa, sem as trocas que o reconhecimento faz: y por i, s e x por z, o por u.
fn som(palavra: &str) -> String {
    palavra
        .chars()
        .map(|c| match c {
            'y' => 'i',
            's' | 'x' => 'z',
            'o' => 'u',
            c => c,
        })
        .collect()
}

fn consoantes(som: &str) -> String {
    som.chars().filter(|c| !"aeiu".contains(*c)).collect()
}

/// O reconhecimento escreve "Zilus" por "Zylos": vale trocar, tirar ou pôr uma letra que não seja
/// a primeira, e i por y; ou errar só as vogais ("Zails"), se há três consoantes ou mais. Nome de
/// até 3 letras tem de vir igual.
fn mesmo_nome(ouvida: &str, nome: &str) -> bool {
    let letras = |p: &str| p.replace('y', "i").chars().collect::<Vec<_>>();
    let (a, b) = (letras(ouvida), letras(nome));
    if a == b {
        return true;
    }
    let comeco = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if b.len() <= 3 || comeco == 0 {
        return false;
    }
    let fim = a[comeco..]
        .iter()
        .rev()
        .zip(b[comeco..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let dele = consoantes(&som(nome));
    a.len().max(b.len()) - comeco - fim <= 1
        || dele.len() >= 3 && a.len() == b.len() && consoantes(&som(ouvida)) == dele
}

/// "Ei, Zylos" grudado no começo da frase: o reconhecimento escreve "Exílus", "Eis ilus" ou
/// "Ei, Ilus".
fn chamado_grudado(ditas: &[String], nome: &str) -> Option<String> {
    let nome = som(nome);
    if nome.chars().count() <= 3 {
        return None;
    }
    let sem_primeira: String = nome.chars().skip(1).collect();
    // "E exílus" também acontece: o nome pode estar na segunda palavra.
    (0..2).find_map(|de| {
        (1..=2).find_map(|quantas| {
            let juntas = ditas.get(de..de + quantas)?;
            let som = som(&juntas.concat());
            (matches!(som.strip_suffix(&nome), Some("e" | "ei"))
                || som.strip_suffix(&sem_primeira) == Some("ei"))
            .then(|| juntas.join(" "))
        })
    })
}

/// O `nome` como o reconhecimento o escreveu em `texto`; sem ele ali, o próprio `nome`.
///
/// # Examples
///
/// ```
/// use zylos_contrato::conversa_voz::nome_ouvido;
/// assert_eq!(nome_ouvido("Zilus, qual o prazo?", "Zylos"), "zilus");
/// assert_eq!(nome_ouvido("Qual o prazo?", "Zylos"), "Zylos");
/// ```
pub fn nome_ouvido(texto: &str, nome: &str) -> String {
    let ditas = palavras(texto);
    let nomes = palavras(nome);
    ditas
        .windows(nomes.len().max(1))
        .find(|j| j.len() == nomes.len() && j.iter().zip(&nomes).all(|(a, b)| mesmo_nome(a, b)))
        .map(|j| j.join(" "))
        .or_else(|| match nomes.as_slice() {
            [so_um] => chamado_grudado(&ditas, so_um),
            _ => None,
        })
        .unwrap_or_else(|| nome.to_string())
}

/// Palavras que só acompanham um pedido curto e não mudam o que ele quer.
const ENFEITES: &[&str] = &[
    "por",
    "favor",
    "ai",
    "agora",
    "um",
    "pouco",
    "pouquinho",
    "de",
    "falar",
    "nao",
    "ei",
    "opa",
    "ta",
    "bom",
    "ok",
    "so",
];
const PARADAS: &[&str] = &[
    "para",
    "pare",
    "parar",
    "espera",
    "espere",
    "pera",
    "perai",
    "chega",
    "silencio",
    "quieto",
    "quieta",
    "cala",
    "calma",
    "pausa",
    "momento",
    "minuto",
    "minutinho",
    "segundo",
];
const MURMURIOS: &[&str] = &[
    "aham", "uhum", "hum", "hmm", "sim", "ok", "certo", "ta", "bom", "entendi", "isso", "legal",
    "beleza", "perfeito", "claro", "e", "ah", "oh",
    // Como o reconhecimento escreve "aham" e "uhum".
    "a", "ram", "arram", "ran", "aran", "aha", "ahan", "han", "ha", "rum", "um",
];
const CANCELAR: &[&str] = &[
    "cancela", "cancele", "cancelar", "desiste", "desista", "esquece", "esqueca",
];
/// O que se cancela sem dizer o nome: "cancela isso", "para o trabalho".
const OBJETOS: &[&str] = &[
    "isso", "tudo", "o", "a", "esse", "este", "essa", "esta", "trabalho", "tarefa", "pedido",
    "servico", "execucao",
];

fn sem_enfeites(palavras: &[String]) -> Vec<&str> {
    palavras
        .iter()
        .map(String::as_str)
        .filter(|p| !ENFEITES.contains(p) && !mesmo_nome(p, "zylos"))
        .collect()
}

/// Só palavras de parada, com ou sem enfeites: "espera aí", "para, para!".
fn so_parada(palavras: &[String]) -> bool {
    let resto = sem_enfeites(palavras);
    !resto.is_empty() && resto.iter().all(|p| PARADAS.contains(p))
}

/// Só "aham", "sim", "entendi" e parecidos, ou nada.
pub fn so_murmurio(frase: &str) -> bool {
    palavras(frase)
        .iter()
        .all(|p| MURMURIOS.contains(&p.as_str()))
}

/// O que fazer com o que o microfone ouviu enquanto o zylos fala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reacao {
    /// Barulho, eco ou "aham": segue falando.
    Nada,
    /// Pediu silêncio.
    Calar,
    /// Está dizendo alguma coisa: o zylos cala e ouve.
    Falando,
}

/// `terminou`: a pessoa já parou de falar, e aí bastam as duas palavras de uma pergunta ("quanto
/// custa?"), ou uma só para cancelar. Duas soltas não: é o que o eco mal ouvido vira ("De jogo.").
pub fn reacao(ouvido: &str, dito: &str, terminou: bool) -> Reacao {
    let ouvidas = palavras(ouvido);
    // Antes do eco: "para" cala mesmo que o zylos tenha acabado de dizer "para".
    if so_parada(&ouvidas) {
        return Reacao::Calar;
    }
    if so_murmurio(ouvido) {
        return Reacao::Nada;
    }
    let bastam = match intencao(ouvido) {
        _ if !terminou => 3,
        Intencao::Cancelar => 1,
        _ if ouvido.trim_end().ends_with('?') => 2,
        _ => 3,
    };
    if sem_eco(ouvido, dito).len() >= bastam {
        Reacao::Falando
    } else {
        Reacao::Nada
    }
}

/// O que a frase inteira quer. Na dúvida, é [`Intencao::Fala`]: um pedido comum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intencao {
    /// Só silêncio; o trabalho continua.
    Calar,
    /// Encerrar o trabalho em andamento.
    Cancelar,
    Fala,
}

pub fn intencao(frase: &str) -> Intencao {
    let ditas = palavras(frase);
    if so_parada(&ditas) {
        return Intencao::Calar;
    }
    let resto = sem_enfeites(&ditas);
    // "não cancela" não pode cancelar; "não, cancela isso" pode.
    let frase = frase.trim_start();
    let recusa = [',', '.', '!']
        .iter()
        .any(|p| frase.to_lowercase().starts_with(&format!("não{p}")));
    if ditas.iter().skip(usize::from(recusa)).any(|p| p == "nao") {
        return Intencao::Fala;
    }
    let generico = |p: &[&str]| p.iter().all(|p| OBJETOS.contains(p));
    let cancelar = match resto.as_slice() {
        ["deixa", "pra" | "para", "la"] => true,
        [verbo, objeto @ ..] if CANCELAR.contains(verbo) => generico(objeto),
        ["para" | "pare" | "parar", objeto @ ..] => generico(objeto),
        _ => false,
    };
    if cancelar {
        Intencao::Cancelar
    } else {
        Intencao::Fala
    }
}

/// A resposta a uma confirmação falada. `Some(true)` só para um sim sem ressalva.
pub fn sim_ou_nao(frase: &str) -> Option<bool> {
    const SIM: &[&str] = &[
        "sim", "pode", "isso", "confirmo", "confirma", "cancela", "cancele", "claro", "certo",
    ];
    const NAO: &[&str] = &["nao", "negativo", "continua", "continue", "espera", "deixa"];
    let ditas = palavras(frase);
    let tem = |lista: &[&str]| ditas.iter().any(|p| lista.contains(&p.as_str()));
    if tem(NAO) {
        Some(false)
    } else if tem(SIM) && ditas.len() <= 4 {
        Some(true)
    } else {
        None
    }
}

/// A frase parece ter sido cortada no meio: termina em vírgula, reticências ou numa palavra que
/// pede continuação.
pub fn frase_aberta(frase: &str) -> bool {
    const PEDEM_MAIS: &[&str] = &[
        "e", "ou", "de", "da", "do", "das", "dos", "que", "para", "pra", "com", "em", "no", "na",
        "nos", "nas", "mas", "porque", "se", "o", "a", "os", "as", "um", "uma", "por", "pelo",
        "pela", "meu", "minha", "entre", "ate", "sobre", "quando", "ao",
    ];
    let frase = frase.trim_end();
    if frase.ends_with([',', '…']) || frase.ends_with("...") {
        return true;
    }
    if frase.ends_with(['?', '!']) {
        return false;
    }
    palavras(frase)
        .last()
        .is_some_and(|p| PEDEM_MAIS.contains(&p.as_str()))
}

/// Frase menor que isto espera a seguinte, para a voz não sair picada.
const FRASE_MIN: usize = 20;
/// Frase maior que isto é cortada num espaço.
const FRASE_MAX: usize = 400;

/// Corta em frases, prontas para falar, uma resposta que ainda está sendo escrita.
#[derive(Debug, Default)]
pub struct Frases {
    /// O pedaço do texto que já foi entregue.
    lido: String,
    /// O pedaço lido parou dentro de um bloco de código.
    em_codigo: bool,
}

impl Frases {
    /// `texto` é a resposta inteira até agora; volta só o que ainda não foi entregue e já está
    /// completo. Com `fim`, entrega o resto.
    pub fn novas(&mut self, texto: &str, fim: bool) -> Vec<String> {
        if !texto.starts_with(&self.lido) {
            // A resposta foi trocada: continua de onde as duas deixam de ser iguais.
            let comum = self
                .lido
                .char_indices()
                .zip(texto.chars())
                .find(|((_, a), b)| a != b)
                .map_or(self.lido.len().min(texto.len()), |((i, _), _)| i);
            self.lido.truncate(comum);
        }
        let mut prontas = Vec::new();
        let mut parte = String::new();
        let mut andou = self.lido.len();
        let mut inicio = andou;
        let novo = &texto[inicio..];
        for linha in novo.split_inclusive('\n') {
            let completa = linha.ends_with('\n');
            if linha.trim_start().starts_with("```") {
                if !completa && !fim {
                    break;
                }
                // O que veio antes do código não tem frase seguinte para esperar.
                prontas.push(std::mem::take(&mut parte));
                self.em_codigo = !self.em_codigo;
                inicio += linha.len();
                andou = inicio;
                continue;
            }
            if self.em_codigo {
                inicio += linha.len();
                if completa {
                    andou = inicio;
                }
                continue;
            }
            let mut comeco = 0;
            for corte in cortes(linha) {
                parte.push_str(&linha[comeco..corte]);
                comeco = corte;
                if parte.chars().count() >= FRASE_MIN {
                    prontas.push(std::mem::take(&mut parte));
                    andou = inicio + corte;
                }
            }
            parte.push_str(&linha[comeco..]);
            inicio += linha.len();
        }
        if fim {
            prontas.push(parte);
            andou = texto.len();
        }
        self.lido = texto[..andou].to_string();
        prontas
            .iter()
            .map(|p| falavel(p))
            .filter(|p| p.contains(char::is_alphanumeric))
            .collect()
    }
}

/// Onde a linha pode ser cortada: depois do espaço que segue o fim de uma frase, na quebra de
/// linha e, numa frase enorme, num espaço.
fn cortes(linha: &str) -> Vec<usize> {
    let mut cortes = Vec::new();
    let (mut ultimo, mut letras) = (0, 0);
    let mut antes = ' ';
    for (i, c) in linha.char_indices() {
        letras += 1;
        let depois = i + c.len_utf8();
        let acabou = match (antes, c) {
            (_, '\n') => true,
            ('!' | '?' | ':', ' ') => true,
            ('.', ' ') => !abreviada(&linha[ultimo..i - 1]),
            (_, ' ') => letras >= FRASE_MAX,
            _ => false,
        };
        if acabou {
            cortes.push(depois);
            (ultimo, letras) = (depois, 0);
        }
        antes = c;
    }
    cortes
}

/// O ponto não fecha a frase depois de "Dr", "art", uma inicial ou o número de uma lista.
fn abreviada(antes_do_ponto: &str) -> bool {
    const ABREVIADAS: &[&str] = &[
        "dr", "dra", "sr", "sra", "art", "arts", "fl", "fls", "pag", "pags", "inc", "min", "des",
        "exmo", "exma", "proc", "ex", "etc", "av", "num",
    ];
    let ultima = antes_do_ponto
        .rsplit(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default();
    let so_numero = antes_do_ponto
        .trim()
        .chars()
        .all(|c| c.is_ascii_digit() || c == '*');
    so_numero
        || (ultima.chars().count() == 1 && ultima.contains(char::is_alphabetic))
        || ABREVIADAS.contains(&ultima.to_lowercase().as_str())
}

/// Sem as marcas de Markdown, que a voz leria em voz alta, e numa linha só.
fn falavel(texto: &str) -> String {
    texto
        .lines()
        .map(|l| {
            let l = l.trim();
            l.strip_prefix("- ")
                .or_else(|| l.strip_prefix("* "))
                .unwrap_or(l)
                .replace(['*', '`', '#'], "")
        })
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_que_faz_o_zylos_calar() {
        const DITO: &str = "O contrato vai para a assinatura e o prazo termina na sexta.";
        for (ouvido, terminou, esperada) in [
            ("para", false, Reacao::Calar),
            ("Espera aí, Zylos.", false, Reacao::Calar),
            ("para, para!", false, Reacao::Calar),
            ("só um minuto", false, Reacao::Calar),
            ("aham", true, Reacao::Nada),
            ("cancela", false, Reacao::Nada),
            ("Cancela.", true, Reacao::Falando),
            ("assinatura", true, Reacao::Nada),
            ("sim, entendi", true, Reacao::Nada),
            ("A Ram.", true, Reacao::Nada),
            ("A Han.", true, Reacao::Nada),
            ("", true, Reacao::Nada),
            ("o prazo termina na sexta", true, Reacao::Nada),
            ("quanto custa", false, Reacao::Nada),
            ("quanto custa?", true, Reacao::Falando),
            ("De jogo.", true, Reacao::Nada),
            ("é o outro contrato", false, Reacao::Falando),
            (
                "o prazo termina na sexta mas qual sexta é",
                false,
                Reacao::Falando,
            ),
        ] {
            assert_eq!(reacao(ouvido, DITO, terminou), esperada, "{ouvido}");
        }
    }

    #[test]
    fn eco_sai_e_o_que_a_pessoa_disse_fica() {
        assert!(sem_eco("vai para a", "ele vai para a casa").is_empty());
        assert_eq!(
            sem_eco("vai para a casa não é outra", "ele vai para a casa"),
            ["nao", "e", "outra"]
        );
        assert_eq!(sem_eco("bom dia", ""), ["bom", "dia"]);
    }

    #[test]
    fn nome_escrito_errado_ainda_chama() {
        for ouvido in ["zilus", "zilos", "zylo", "zyllos"] {
            assert!(mesmo_nome(ouvido, "zylos"), "{ouvido}");
        }
        for outra in ["silos", "zelo", "zinco", "los"] {
            assert!(!mesmo_nome(outra, "zylos"), "{outra}");
        }
        assert!(!mesmo_nome("ano", "ana"));
        assert_eq!(nome_ouvido("Doutora Anna, veja", "Dra Ana"), "Dra Ana");
        assert_eq!(nome_ouvido("oi", ""), "");
        for (texto, ouvido) in [
            ("E exílus, qual é o prazo?", "exilus"),
            ("Eis ilus, qual é o prazo?", "eis ilus"),
            ("Ei, Ilus, qual é o prazo?", "ei ilus"),
            ("Zails chega.", "zails"),
            ("Eis Ilusão?", "Zylos"),
            ("As leis mudaram", "Zylos"),
            ("Zelo com o prazo", "Zylos"),
            ("Os exílios foram longos", "Zylos"),
            ("Os asilos fecharam", "Zylos"),
            ("Prazo do exílus", "Zylos"),
        ] {
            assert_eq!(nome_ouvido(texto, "Zylos"), ouvido, "{texto}");
        }
    }

    #[test]
    fn calar_cancelar_ou_pedido() {
        for (frase, esperada) in [
            ("para", Intencao::Calar),
            ("espera aí, zylos", Intencao::Calar),
            ("chega", Intencao::Calar),
            ("Zilus, para.", Intencao::Calar),
            ("cancela", Intencao::Cancelar),
            ("cancela isso, por favor", Intencao::Cancelar),
            ("para o trabalho", Intencao::Cancelar),
            ("pare tudo", Intencao::Cancelar),
            ("deixa pra lá", Intencao::Cancelar),
            ("não cancela", Intencao::Fala),
            ("não cancela isso", Intencao::Fala),
            ("Não, cancela isso.", Intencao::Cancelar),
            ("Não, não cancela.", Intencao::Fala),
            ("cancela a audiência de amanhã", Intencao::Fala),
            ("para amanhã, veja o prazo", Intencao::Fala),
            ("para o contrato novo, use o modelo antigo", Intencao::Fala),
            ("na verdade, é o outro contrato", Intencao::Fala),
            ("", Intencao::Fala),
        ] {
            assert_eq!(intencao(frase), esperada, "{frase}");
        }
    }

    #[test]
    fn confirmacao_so_com_sim_claro() {
        for (frase, esperada) in [
            ("sim", Some(true)),
            ("pode cancelar", Some(true)),
            ("não", Some(false)),
            ("sim, quer dizer, não", Some(false)),
            ("não cancela", Some(false)),
            ("qual é o prazo?", None),
            ("isso aqui que você falou está errado", None),
        ] {
            assert_eq!(sim_ou_nao(frase), esperada, "{frase}");
        }
    }

    #[test]
    fn frase_que_ainda_nao_acabou() {
        for aberta in [
            "veja o contrato de",
            "primeiro,",
            "eu queria...",
            "o valor é",
        ] {
            assert!(frase_aberta(aberta), "{aberta}");
        }
        for fechada in ["veja o contrato", "Qual é o prazo?", "serve para quê?", ""] {
            assert!(!frase_aberta(fechada), "{fechada}");
        }
    }

    /// Entrega o texto letra a letra, como o modelo escreve.
    fn aos_poucos(texto: &str) -> Vec<String> {
        let mut f = Frases::default();
        let mut ditas = Vec::new();
        for (i, _) in texto.char_indices() {
            ditas.extend(f.novas(&texto[..i], false));
        }
        ditas.extend(f.novas(texto, true));
        ditas
    }

    #[test]
    fn frases_saem_inteiras_e_sem_markdown() {
        assert_eq!(
            aos_poucos("Sim. O prazo do Dr. João, no art. 5, é de 1.500 dias. Certo?"),
            [
                "Sim. O prazo do Dr. João, no art. 5, é de 1.500 dias.",
                "Certo?"
            ]
        );
        assert_eq!(
            aos_poucos("Veja os **dois pontos** abaixo:\n\n- o primeiro é a multa\n- o segundo, `juros` 🙂\n"),
            [
                "Veja os dois pontos abaixo:",
                "o primeiro é a multa",
                "o segundo, juros 🙂"
            ]
        );
        assert_eq!(
            aos_poucos("O programa:\n```rust\nlet a = 1. ;\n```\nEle soma os dois números."),
            ["O programa:", "Ele soma os dois números."]
        );
        assert!(aos_poucos(" ... ").is_empty());
        let enorme = "palavra ".repeat(200);
        let partes = aos_poucos(&enorme);
        assert!(partes.iter().all(|p| p.chars().count() <= FRASE_MAX));
        assert_eq!(partes.join(" "), enorme.trim());
    }

    #[test]
    fn resposta_trocada_continua_sem_repetir() {
        let mut f = Frases::default();
        assert_eq!(
            f.novas("O prazo é de quinze dias. Vou ver", false),
            ["O prazo é de quinze dias."]
        );
        assert_eq!(
            f.novas("O prazo é de quinze dias. Está certo.", true),
            ["Está certo."]
        );
        assert!(f
            .novas("O prazo é de quinze dias. Está certo.", true)
            .is_empty());
        // Cai no meio de uma letra acentuada sem entrar em pânico.
        assert_eq!(f.novas("Ó, outra resposta bem diferente.", true).len(), 1);
    }
}
