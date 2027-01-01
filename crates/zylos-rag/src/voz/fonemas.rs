//! Do texto por extenso aos sons que a voz conhece, pelo programa externo `espeak-ng`.

use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::{falhou, ErroVoz, MIN_SONS};

const PRAZO: Duration = Duration::from_secs(10);
/// Maior frase dita de uma vez, em caracteres.
const MAX_FRASE: usize = 220;

/// Um trecho entre pausas e a pontuação que o fecha.
pub type Pedaco = (String, char);

/// A tabela de sons do arquivo de configuração da voz.
#[derive(serde::Deserialize)]
pub struct Tabela {
    #[serde(rename = "phoneme_id_map")]
    ids: HashMap<String, Vec<i64>>,
    /// Pares de vogais que a voz aprendeu como um som só.
    #[serde(rename = "vowel_clusters", default)]
    ditongos: Vec<(char, char)>,
}

impl Tabela {
    pub fn ler(json: &str) -> Result<Tabela, String> {
        let t: Tabela =
            serde_json::from_str(json).map_err(|e| format!("configuração da voz: {e}"))?;
        match ["^", "_", "$"].iter().find(|s| !t.ids.contains_key(**s)) {
            Some(s) => Err(format!("configuração da voz sem o som {s}")),
            None => Ok(t),
        }
    }

    /// Os números dos sons: começo, cada som seguido de uma pausa, fim. Som fora da tabela é
    /// pulado; frase curta demais para o modelo é completada com pausas.
    pub fn ids(&self, fonemas: &str) -> Vec<i64> {
        let id = |s: &str| self.ids.get(s).map_or(&[][..], Vec::as_slice);
        let pausa = id("_");
        let mut saida = [id("^"), pausa].concat();
        let sons: Vec<char> = fonemas.chars().flat_map(decompor).collect();
        let mut i = 0;
        while let Some(&c) = sons.get(i) {
            let par = sons
                .get(i + 1)
                .filter(|&&d| self.ditongos.contains(&(c, d)))
                .map(|d| format!("{c}{d}"))
                .filter(|p| self.ids.contains_key(p));
            i += if par.is_some() { 2 } else { 1 };
            let som = id(&par.unwrap_or_else(|| c.to_string()));
            if !som.is_empty() {
                saida.extend_from_slice(som);
                saida.extend_from_slice(pausa);
            }
        }
        while !pausa.is_empty() && saida.len() + 1 < MIN_SONS {
            saida.extend_from_slice(pausa);
        }
        saida.extend_from_slice(id("$"));
        saida
    }
}

/// A tabela tem o til e a cedilha separados da letra.
fn decompor(c: char) -> impl Iterator<Item = char> {
    let (base, marca) = match c {
        'ã' => ('a', Some('\u{303}')),
        'ẽ' => ('e', Some('\u{303}')),
        'ĩ' => ('i', Some('\u{303}')),
        'õ' => ('o', Some('\u{303}')),
        'ũ' => ('u', Some('\u{303}')),
        'ç' => ('c', Some('\u{327}')),
        _ => (c, None),
    };
    std::iter::once(base).chain(marca)
}

/// O programa e a pasta onde está a `espeak-ng-data` (`None` = dados do próprio programa).
pub struct Espeak {
    pub programa: PathBuf,
    pub dados: Option<PathBuf>,
}

impl Espeak {
    /// Os sons da frase inteira, com a pontuação no lugar.
    pub fn da_frase(&self, frase: &[Pedaco]) -> Result<String, ErroVoz> {
        let mut partes = Vec::with_capacity(frase.len());
        for (texto, sinal) in frase {
            partes.push(format!("{}{sinal}", ajustar(&self.pedir(texto, &[])?)));
        }
        Ok(partes.join(" "))
    }

    /// Os sons de um trecho, com `^` entre os que são um som só.
    #[cfg(feature = "vozes")]
    pub fn ligados(&self, trecho: &str) -> Result<String, ErroVoz> {
        self.pedir(trecho, &["--tie=^"])
    }

    /// O texto vai pela entrada padrão: na linha de comando, outros programas o veriam.
    fn pedir(&self, trecho: &str, opcoes: &[&str]) -> Result<String, ErroVoz> {
        let mut comando = Command::new(&self.programa);
        if let Some(dados) = &self.dados {
            comando.arg(format!("--path={}", dados.display()));
        }
        comando
            .args(["-q", "--ipa", "-v", "pt-br", "--stdin"])
            .args(opcoes)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            // CREATE_NO_WINDOW: sem janela preta a cada frase.
            comando.creation_flags(0x0800_0000);
        }
        let mut filho = comando.spawn().map_err(|e| match e.kind() {
            ErrorKind::NotFound => ErroVoz::Falta(
                "o programa espeak-ng não foi encontrado; instale-o para usar a voz do zylos"
                    .into(),
            ),
            _ => falhou(format!("espeak-ng: {e}")),
        })?;
        let (Some(mut entrada), Some(mut saida)) = (filho.stdin.take(), filho.stdout.take()) else {
            return Err(falhou("espeak-ng sem entrada ou saída"));
        };
        let leitor = std::thread::spawn(move || {
            let mut sons = String::new();
            saida.read_to_string(&mut sons).map(|_| sons)
        });
        // Um trecho tem no máximo algumas centenas de bytes: cabe no cano sem travar.
        // Sem a quebra de linha no fim, o espeak-ng 1.51 engole a última letra.
        let escrita = entrada.write_all(format!("{trecho}\n").as_bytes());
        drop(entrada);
        let inicio = Instant::now();
        let estado = loop {
            match filho.try_wait() {
                Ok(Some(estado)) => break Ok(estado),
                Ok(None) if inicio.elapsed() < PRAZO => {
                    std::thread::sleep(Duration::from_millis(2));
                }
                Ok(None) => break Err(falhou("o espeak-ng demorou demais")),
                Err(e) => break Err(falhou(format!("espeak-ng: {e}"))),
            }
        };
        if estado.is_err() {
            let _ = filho.kill();
            let _ = filho.wait();
        }
        if !estado?.success() {
            return Err(falhou("o espeak-ng terminou com erro"));
        }
        escrita.map_err(|e| falhou(format!("espeak-ng: {e}")))?;
        let sons = leitor
            .join()
            .map_err(|_| falhou("a leitura do espeak-ng parou"))?
            .map_err(|e| falhou(format!("espeak-ng: {e}")))?;
        Ok(sons.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

/// Divide o texto em frases; cada uma vira um áudio.
pub fn frases(texto: &str) -> Vec<Vec<Pedaco>> {
    let mut frases = Vec::new();
    let mut frase: Vec<Pedaco> = Vec::new();
    let mut trecho = String::new();
    let mut anterior = ' ';
    let mut letras = texto.chars().chain(['\n']).peekable();
    while let Some(c) = letras.next() {
        let entre_digitos = matches!(c, '.' | ',' | ':')
            && anterior.is_ascii_digit()
            && letras.peek().is_some_and(char::is_ascii_digit);
        let sinal = match c {
            _ if entre_digitos => None,
            '.' | '!' | '?' | ',' | ';' | ':' => Some(c),
            '\n' => Some('.'),
            '(' | ')' | '"' | '—' => Some(','),
            _ => None,
        };
        anterior = c;
        let Some(sinal) = sinal else {
            trecho.push(c);
            continue;
        };
        if trecho.contains(char::is_alphanumeric) {
            frase.extend(partir(trecho.trim(), sinal));
        }
        trecho.clear();
        if matches!(sinal, '.' | '!' | '?') && !frase.is_empty() {
            // "O autor (réu)." fecha em ")" e o ponto vem sem texto: a frase termina nele.
            if let Some((_, ultimo)) = frase.last_mut() {
                *ultimo = sinal;
            }
            frases.extend(agrupar(std::mem::take(&mut frase)));
        }
    }
    frases
}

/// Parte nos espaços um trecho longo demais.
fn partir(trecho: &str, sinal: char) -> Vec<Pedaco> {
    let mut partes: Vec<Pedaco> = vec![(String::new(), ',')];
    for palavra in trecho.split_whitespace() {
        let cheio = partes.last().is_some_and(|(p, _)| {
            !p.is_empty() && p.chars().count() + palavra.chars().count() >= MAX_FRASE
        });
        if cheio {
            partes.push((String::new(), ','));
        }
        if let Some((p, _)) = partes.last_mut() {
            if !p.is_empty() {
                p.push(' ');
            }
            p.push_str(palavra);
        }
    }
    if let Some((_, ultimo)) = partes.last_mut() {
        *ultimo = sinal;
    }
    partes
}

/// Separa uma frase longa em várias, sempre numa pausa.
fn agrupar(frase: Vec<Pedaco>) -> Vec<Vec<Pedaco>> {
    let mut grupos: Vec<Vec<Pedaco>> = vec![Vec::new()];
    let mut tamanho = 0;
    for pedaco in frase {
        let n = pedaco.0.chars().count();
        if tamanho > 0 && tamanho + n > MAX_FRASE {
            grupos.push(Vec::new());
            tamanho = 0;
        }
        tamanho += n;
        if let Some(g) = grupos.last_mut() {
            g.push(pedaco);
        }
    }
    grupos
}

/// Aproxima a saída do programa da que a voz ouviu no treino, feita por uma versão mais nova:
/// numa amostra de 800 trechos, a diferença caiu de 1,2% para 0,3% dos sons.
fn ajustar(sons: &str) -> String {
    let sons = sem_lingua(sons);
    let letras: Vec<char> = sons.chars().collect();
    let mut saida = String::with_capacity(sons.len() + 8);
    for (i, &c) in letras.iter().enumerate() {
        let resto = letras.get(i + 1..).unwrap_or_default();
        let til_antes = i > 0 && letras.get(i - 1) == Some(&'\u{303}');
        if c == 'w' && til_antes && matches!(resto.first(), None | Some(' ')) {
            saida.push('ŋ');
            continue;
        }
        saida.push(c);
        if matches!(c, 'i' | 'ɪ') {
            let (resto, vogais) = match resto {
                [' ', r @ ..] => (r, "aeiouɐɛɔʊɪ"),
                r => (r, "aeoɐɛɔ"),
            };
            let vogal = resto.iter().find(|c| !matches!(c, 'ˈ' | 'ˌ'));
            if vogal.is_some_and(|v| vogais.contains(*v)) {
                saida.push('ʲ');
            }
        }
    }
    if let Some(inicio) = saida.strip_suffix("eɪŋ") {
        return format!("{inicio}eɪm");
    }
    saida
}

/// Tira as marcas de troca de língua, como `(en)`, que sairiam lidas.
pub fn sem_lingua(sons: &str) -> String {
    let mut saida = String::with_capacity(sons.len());
    let mut resto = sons;
    while let Some((antes, depois)) = resto.split_once('(') {
        saida.push_str(antes);
        resto = depois.split_once(')').map_or("", |(_, r)| r);
    }
    saida + resto
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabela() -> Tabela {
        Tabela::ler(
            r#"{"phoneme_id_map":{"_":[0],"^":[1],"$":[2],"a":[3],"ɪ":[4],"aɪ":[5],"̃":[6]},
                "vowel_clusters":[["a","ɪ"]]}"#,
        )
        .unwrap()
    }

    #[test]
    fn ids_com_ditongo_til_e_som_desconhecido() {
        let ids = tabela().ids("aɪãZɪaaaa");
        assert_eq!(
            ids,
            [1, 0, 5, 0, 3, 0, 6, 0, 4, 0, 3, 0, 3, 0, 3, 0, 3, 0, 2]
        );
        assert!(Tabela::ler(r#"{"phoneme_id_map":{"_":[0]}}"#).is_err());
    }

    #[test]
    fn frase_curta_e_completada() {
        let ids = tabela().ids("a");
        assert_eq!(ids.len(), MIN_SONS);
        assert_eq!((ids[2], ids[MIN_SONS - 1]), (3, 2));
    }

    #[test]
    fn frases_e_pausas() {
        let ler = |t: &str| -> Vec<String> {
            frases(t)
                .iter()
                .map(|f| f.iter().map(|(p, s)| format!("[{p}{s}]")).collect())
                .collect()
        };
        for (texto, esperado) in [
            (
                "Bom dia, doutor. Tudo bem?!",
                vec!["[Bom dia,][doutor.]", "[Tudo bem?]"],
            ),
            ("O autor (réu). Fim...", vec!["[O autor,][réu.]", "[Fim.]"]),
            ("São 3,14 e 1.000", vec!["[São 3,14 e 1.000.]"]),
            ("um\ndois", vec!["[um.]", "[dois.]"]),
            (" ... — ", vec![]),
        ] {
            assert_eq!(ler(texto), esperado, "{texto}");
        }
    }

    #[test]
    fn frase_longa_e_partida_sem_perder_palavra() {
        let texto = "palavra ".repeat(100) + "fim, " + &"outra ".repeat(20);
        let f = frases(&texto);
        assert!(f.len() > 1);
        for g in &f {
            assert!(g.iter().map(|(p, _)| p.chars().count()).sum::<usize>() <= MAX_FRASE);
        }
        let palavras: usize = f.iter().flatten().map(|(p, _)| p.split(' ').count()).sum();
        assert_eq!(palavras, 121);
    }

    #[test]
    fn ajusta_os_sons() {
        for (antes, depois) in [
            ("(en)slˈak(pt) sˈɪm", "slˈak sˈɪm"),
            ("i ˈoʒɪ a", "iʲ ˈoʒɪʲ a"),
            ("dʒˈiɐ", "dʒˈiʲɐ"),
            ("dʒˈiʊ", "dʒˈiʊ"),
            ("kõ\u{303}w ũ\u{303}w", "kõ\u{303}ŋ ũ\u{303}ŋ"),
            ("seɪŋ tɐ\u{303}mbˈeɪŋ", "seɪŋ tɐ\u{303}mbˈeɪm"),
        ] {
            assert_eq!(ajustar(antes), depois);
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "abre um processo, e o Miri não sabe fazer isso")]
    fn sem_o_programa_diz_o_que_instalar() {
        let e = Espeak {
            programa: "espeak-ng-que-nao-existe".into(),
            dados: None,
        };
        let erro = e.da_frase(&[("oi".into(), '.')]).unwrap_err();
        assert!(matches!(erro, ErroVoz::Falta(m) if m.contains("espeak-ng")));
    }
}
