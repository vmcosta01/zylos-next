//! F89.7: o fato não pode perder nem ganhar um "não", um "só" ou um "se" que a fonte tem.
//!
//! A conferência das palavras (`zylos_verification::citacao`) não olha palavra curta, e "O cliente
//! aceitou o acordo" passava com a prova "O cliente não aceitou o acordo". Aqui também só se
//! compara palavra, sem modelo: na dúvida o fato é recusado. Quem fez o quê ("Maria deve a
//! Joana" e o contrário) fica para o segundo modelo, em [`super::sentido`].

use std::collections::BTreeSet;

use crate::cofre::dobrar;

const NEGA: &[&str] = &[
    "nao", "nunca", "jamais", "nem", "sem", "nenhum", "nenhuma", "ninguem", "nada",
];
const LIMITA: &[&str] = &["so", "somente", "apenas", "exclusivamente"];
const CONDICIONA: &[&str] = &[
    "salvo", "exceto", "mediante", "depende", "dependem", "contanto",
];
/// O que separa uma oração da outra, além da pontuação.
const LIGA: &[&str] = &["e", "mas", "porem", "ou", "embora", "porque", "pois"];
/// Entre o "não" e o verbo: "não se compareceu", "não lhe pagou".
const PRONOMES: &[&str] = &["se", "lhe", "lhes", "o", "a", "os", "as", "me", "nos"];

/// Antes do "se" que não é condição: "deve se manifestar", "para se defender".
const VERBOS: &[&str] = &[
    "deve", "devem", "pode", "podem", "vai", "vao", "quer", "querem", "precisa", "precisam",
    "para", "a", "de",
];

#[derive(Default)]
struct Oracao {
    /// Sem acento e em minúsculas.
    palavras: Vec<String>,
    /// Tem "se" seguido de um nome: "se Maria assinar".
    se_alguem: bool,
}

fn oracoes(texto: &str) -> Vec<Oracao> {
    let mut todas = Vec::new();
    let mut esta = Oracao::default();
    for pedaco in texto.split_whitespace() {
        esta.se_alguem |= pedaco.starts_with(char::is_uppercase)
            && esta.palavras.last().is_some_and(|p| p == "se");
        for p in dobrar(pedaco).split(|c: char| !c.is_alphanumeric()) {
            if LIGA.contains(&p) {
                todas.push(std::mem::take(&mut esta));
            } else if !p.is_empty() {
                esta.palavras.push(p.to_string());
            }
        }
        if pedaco.ends_with([',', ';', ':', '.', '!', '?', ')']) {
            todas.push(std::mem::take(&mut esta));
        }
    }
    todas.push(esta);
    todas.retain(|o| !o.palavras.is_empty());
    todas
}

fn comeco(palavra: &str) -> String {
    palavra.chars().take(5).collect()
}

impl Oracao {
    fn tem(&self, lista: &[&str]) -> bool {
        self.palavras.iter().any(|p| lista.contains(&p.as_str()))
    }

    /// O começo das palavras que dizem algo: `aceitou` e `aceitar` se encontram.
    fn termos(&self) -> BTreeSet<String> {
        let vale = |p: &&String| p.chars().count() > 3 || p.chars().all(|c| c.is_ascii_digit());
        self.palavras
            .iter()
            .filter(vale)
            .map(|p| comeco(p))
            .collect()
    }

    /// O começo da palavra que a negação nega: em "não lhe pagou", `pagou`.
    fn negada(&self) -> Option<String> {
        let i = self
            .palavras
            .iter()
            .position(|p| NEGA.contains(&p.as_str()))?;
        let pula = |p: &&String| !PRONOMES.contains(&p.as_str()) && !NEGA.contains(&p.as_str());
        self.palavras[i + 1..].iter().find(pula).map(|p| comeco(p))
    }

    fn diz(&self, palavra: &Option<String>) -> bool {
        let igual = |v: &String| self.palavras.iter().any(|p| comeco(p) == *v);
        palavra.as_ref().is_some_and(igual)
    }

    /// O "se" de condição, e não o de "se comprometeu"; o "caso" que não é o caso de ninguém.
    fn condiciona(&self) -> bool {
        let p: Vec<&str> = self.palavras.iter().map(String::as_str).collect();
        let junto = |a: &str, b: &str| p.windows(2).any(|w| w == [a, b]);
        let se = (0..p.len().saturating_sub(1)).any(|i| {
            let verbo_antes = i > 0 && VERBOS.contains(&p[i - 1]);
            let depois = p[i + 1];
            p[i] == "se"
                && !verbo_antes
                && (["r", "rem", "sse", "ssem"]
                    .iter()
                    .any(|f| depois.ends_with(f))
                    || ["nao", "um", "uma", "ele", "ela", "eles", "elas"].contains(&depois)
                    || PRONOMES.contains(&depois))
        });
        let caso =
            matches!(p[..], ["caso", d, ..] if !["de", "do", "da", "contrario"].contains(&d));
        self.se_alguem
            || self.tem(CONDICIONA)
            || se
            || caso
            || junto("desde", "que")
            || junto("menos", "que")
    }
}

/// As frases da fonte de onde o trecho saiu, inteiras: o modelo pode cortar antes do "se".
/// Linha nova só começa frase quando não continua a de cima em minúscula.
fn frases_inteiras(fonte: &str, trecho: &str) -> Option<String> {
    let mut texto = String::new();
    let mut comecos = Vec::new();
    for linha in fonte.lines() {
        let continua = linha.trim_start().starts_with(char::is_lowercase);
        for (i, palavra) in linha.split_whitespace().enumerate() {
            let fechou =
                texto.ends_with(['.', '!', '?', ';']) && !palavra.starts_with(char::is_lowercase);
            if !texto.is_empty() {
                texto.push(' ');
            }
            if fechou || (i == 0 && !continua) {
                comecos.push(texto.len());
            }
            texto.push_str(palavra);
        }
    }
    let inicio = texto.find(trecho)?;
    let fim = inicio + trecho.len();
    let de = comecos.iter().rev().find(|c| **c <= inicio).copied();
    let ate = comecos.iter().find(|c| **c >= fim).copied();
    Some(texto[de.unwrap_or(0)..ate.unwrap_or(texto.len())].to_string())
}

/// O fato nega, limita e condiciona o mesmo que a frase da fonte.
pub(crate) fn mantidas(fato: &str, trecho: &str, fonte: &str) -> bool {
    let Some(frase) = frases_inteiras(fonte, trecho) else {
        return false;
    };
    let (do_fato, da_fonte) = (oracoes(fato), oracoes(&frase));
    let ditos: BTreeSet<String> = do_fato.iter().flat_map(Oracao::termos).collect();
    let em_comum = |o: &Oracao| o.termos().intersection(&ditos).count();
    let metade = |o: &Oracao| em_comum(o) * 2 >= ditos.len().max(1);

    let nega = |o: &&Oracao| o.tem(NEGA);
    let mesma = |a: &Oracao, b: &Oracao| a.diz(&b.negada()) || b.diz(&a.negada());
    // Cada "não" da fonte sobre o que o fato diz está no fato.
    let nao_perdeu = da_fonte.iter().filter(nega).all(|o| {
        let trata = metade(o) || do_fato.iter().any(|f| f.diz(&o.negada()));
        !trata || do_fato.iter().filter(nega).any(|f| mesma(f, o))
    });
    // E cada "não" do fato está na fonte, sem outra oração mais parecida que afirme o mesmo.
    let nao_ganhou = do_fato.iter().filter(nega).all(|f| {
        let parecida = |o: &Oracao| o.termos().intersection(&f.termos()).count();
        let na_fonte = da_fonte.iter().filter(nega).filter(|o| mesma(f, o));
        na_fonte.map(parecida).max().is_some_and(|n| {
            let afirma = |o: &Oracao| !o.tem(NEGA) && o.diz(&f.negada());
            !da_fonte.iter().any(|o| afirma(o) && parecida(o) > n)
        })
    });

    let limita = |o: &Oracao| o.tem(LIMITA);
    let limites = if do_fato.iter().any(limita) {
        da_fonte.iter().any(|o| limita(o) && em_comum(o) > 0)
    } else {
        !da_fonte.iter().any(|o| limita(o) && metade(o))
    };
    let condicoes = |t: &[Oracao]| t.iter().filter(|o| o.condiciona()).count();
    nao_perdeu && nao_ganhou && limites && condicoes(&do_fato) == condicoes(&da_fonte)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn passa(fato: &str, fonte: &str) -> bool {
        mantidas(fato, fonte, fonte)
    }

    #[test]
    fn fato_que_perdeu_a_ressalva_e_recusado() {
        for (fato, fonte) in [
            ("O pagamento é em dinheiro", "O pagamento é só em dinheiro."),
            (
                "O cliente aceitou o acordo de 5000 reais",
                "O cliente não aceitou o acordo de 5000 reais",
            ),
            (
                "O cliente aceitou o acordo",
                "O cliente não aceitou, nem por escrito, o acordo de 5000 reais.",
            ),
            (
                "O contrato será renovado em março",
                "O contrato só será renovado em março se houver reajuste",
            ),
            (
                "O contrato será renovado em março",
                "O contrato será renovado em março, desde que haja reajuste.",
            ),
            (
                "A multa é de 2%",
                "A multa é de 2%, salvo atraso maior que 30 dias.",
            ),
            (
                "Maria paga o condomínio",
                "Caso o inquilino saia, Maria paga o condomínio.",
            ),
            ("A conta foi paga", "A conta ainda não foi paga."),
            (
                "A empresa deve se manifestar sobre o pedido",
                "A empresa deve se manifestar sobre o pedido, se o cliente solicitar.",
            ),
            (
                "A reunião foi remarcada e o cliente vai sem falta",
                "A reunião não foi remarcada, mas o cliente vai sem falta.",
            ),
            (
                "O contrato será renovado",
                "O contrato será renovado se Maria assinar.",
            ),
        ] {
            assert!(!passa(fato, fonte), "{fato} <- {fonte}");
        }
    }

    #[test]
    fn fato_que_ganhou_a_ressalva_e_recusado() {
        for (fato, fonte) in [
            (
                "Maria não aceitou o acordo",
                "João não aceitou o acordo; Maria aceitou o acordo.",
            ),
            (
                "O cliente não aceitou o acordo",
                "O cliente aceitou o acordo de 5000 reais.",
            ),
            (
                "Maria não aceitou o acordo",
                "João não pagou a multa, mas Maria aceitou o acordo.",
            ),
            ("O pagamento é só em dinheiro", "O pagamento é em dinheiro."),
        ] {
            assert!(!passa(fato, fonte), "{fato} <- {fonte}");
        }
    }

    #[test]
    fn ressalva_de_outro_assunto_nao_recusa() {
        for (fato, fonte) in [
            (
                "O pagamento deve ser feito até o dia 15",
                "O pagamento deve ser feito até o dia 15, caso contrário haverá multa.",
            ),
            (
                "O cliente aceitou o acordo",
                "O cliente aceitou o acordo e não quer audiência.",
            ),
            (
                "Maria pagou a multa",
                "João não assinou o contrato, mas Maria pagou a multa.",
            ),
            (
                "Carla se comprometeu a entregar o laudo",
                "Carla se comprometeu a entregar o laudo na sexta.",
            ),
            (
                "O caso de Pedro está na 2ª Vara",
                "O caso de Pedro está na 2ª Vara.",
            ),
            (
                "O cliente não aceitou o acordo",
                "O cliente não aceitou o acordo de 5000 reais.",
            ),
            (
                "O contrato só será renovado se houver reajuste",
                "O contrato só será renovado em março se houver reajuste.",
            ),
        ] {
            assert!(passa(fato, fonte), "{fato} <- {fonte}");
        }
    }

    #[test]
    fn trecho_cortado_antes_da_ressalva_nao_engana() {
        let fonte = "Reunião de março.\nO contrato será renovado em março\nse houver reajuste. A chave ficou com Ana.\nJoão não veio.";
        let fato = "O contrato será renovado em março";
        assert!(!mantidas(fato, fato, fonte));
        let chave = "A chave ficou com Ana.";
        assert!(mantidas(chave, chave, fonte));
        let nega = "O cliente não aceitou o acordo de 5000 reais.";
        assert!(!mantidas(
            "O cliente aceitou o acordo",
            "aceitou o acordo de 5000 reais",
            nega
        ));
    }
}
