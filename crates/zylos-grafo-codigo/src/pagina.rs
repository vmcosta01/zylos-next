//! O texto de uma página da explicação do projeto (F92.4): Markdown que a pessoa pode corrigir.
//!
//! No fim da página fica um comentário com o que o zylos escreveu ([`Guia`]). O que está na
//! página e não está nele é da pessoa: fica, no mesmo lugar, quando a página é refeita. O que
//! está nele e saiu da página foi tirado por ela: não volta.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::explicacao::{Afirmacao, Lugar, Parte, Secao};
use crate::sentido::impressao;

/// O que o zylos lembra de uma página, guardado nela mesma.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Guia {
    /// Arquivo citado → impressão do texto dele quando a página foi feita.
    pub arquivos: BTreeMap<String, String>,
    /// Linhas que o zylos escreveu.
    pub linhas: Vec<String>,
    /// Frases que a pessoa tirou ou corrigiu.
    pub tiradas: Vec<String>,
}

const ABRE_GUIA: &str = "<!-- zylos:guia ";
const FECHA_GUIA: &str = " -->";
const AVISO: &str = "> ⚠️ O código mudou depois desta página";
/// Frases tiradas que a página lembra.
const MAX_TIRADAS: usize = 200;

/// Uma página separada no texto e no guia.
#[derive(Debug, Clone, PartialEq)]
pub struct Pagina {
    /// Sem o aviso e sem o guia.
    pub corpo: Vec<String>,
    pub guia: Guia,
}

impl Pagina {
    /// `None` quando o arquivo não é uma página do zylos, ou perdeu o guia.
    pub fn ler(texto: &str) -> Option<Self> {
        let (corpo, resto) = texto.rsplit_once(ABRE_GUIA)?;
        let (guia, depois) = resto.split_once(FECHA_GUIA)?;
        let guia = serde_json::from_str(guia);
        // O que a pessoa escreveu depois do guia também é página.
        let mut corpo: Vec<String> = (corpo.lines().chain(depois.lines()))
            .map(|l| l.trim_end().to_string())
            .collect();
        if let Some(aviso) = corpo.iter().position(|l| l.starts_with(AVISO)) {
            // Com a linha em branco que veio junto.
            corpo.drain(aviso.saturating_sub(1)..=aviso);
        }
        aparar(&mut corpo);
        Some(Self {
            corpo,
            guia: guia.ok()?,
        })
    }

    /// Página nova, só com linhas do zylos. `arquivos` traz a impressão de cada citado.
    fn nova(corpo: Vec<String>, arquivos: BTreeMap<String, String>) -> Self {
        let guia = Guia {
            arquivos,
            linhas: com_texto(&corpo),
            tiradas: Vec::new(),
        };
        Self { corpo, guia }
    }

    /// Arquivos citados que mudaram ou sumiram. `texto_de` devolve o texto de agora.
    pub fn mudados<'t>(&self, texto_de: impl Fn(&str) -> Option<&'t str>) -> Vec<&str> {
        self.guia
            .arquivos
            .iter()
            .filter(|(a, antes)| texto_de(a).map(impressao).as_ref() != Some(*antes))
            .map(|(a, _)| a.as_str())
            .collect()
    }

    /// O arquivo inteiro, com o aviso quando há mudados.
    pub fn em_texto(&self, mudados: &[&str]) -> String {
        let mut corpo = self.corpo.clone();
        if !mudados.is_empty() {
            let lista = mudados.join("`, `");
            let titulo = usize::from(corpo.first().is_some_and(|l| l.starts_with("# ")));
            corpo.insert(
                titulo,
                format!("{AVISO}: `{lista}`. Confira antes de confiar."),
            );
            corpo.insert(titulo, String::new());
        }
        // `--` fecharia o comentário no meio.
        let guia = serde_json::to_string(&self.guia)
            .unwrap_or_default()
            .replace("--", "-\\u002d");
        format!("{}\n\n{ABRE_GUIA}{guia}{FECHA_GUIA}\n", corpo.join("\n"))
    }

    /// Frases da pessoa para o modelo não repetir: o que ela tirou desde a última vez, e antes.
    pub fn tiradas(&self) -> Vec<String> {
        let presentes: HashSet<&str> = self.corpo.iter().map(String::as_str).collect();
        let agora = self
            .guia
            .linhas
            .iter()
            .filter(|l| !presentes.contains(l.as_str()) && !l.starts_with('#'))
            .map(|l| frase_de(l).to_string());
        let mut todas: Vec<String> = self.guia.tiradas.iter().cloned().chain(agora).collect();
        let mut vistas = HashSet::new();
        todas.retain(|t| !t.is_empty() && vistas.insert(t.clone()));
        todas.drain(..todas.len().saturating_sub(MAX_TIRADAS));
        todas
    }

    /// A página nova com o que a pessoa escreveu nesta, e sem o que ela tirou.
    pub fn refeita(&self, mut nova: Pagina) -> Pagina {
        let tiradas = self.tiradas();
        nova.corpo
            .retain(|l| l.starts_with('#') || !tiradas.iter().any(|t| parecidas(t, frase_de(l))));
        nova.guia.linhas = com_texto(&nova.corpo);
        for bloco in self.da_pessoa() {
            bloco.entrar(&mut nova.corpo);
        }
        nova.guia.tiradas = tiradas;
        nova
    }

    /// O que a pessoa escreveu, em blocos de linhas seguidas.
    fn da_pessoa(&self) -> Vec<Bloco> {
        let do_zylos: HashSet<&str> = self.guia.linhas.iter().map(String::as_str).collect();
        let mut blocos: Vec<Bloco> = Vec::new();
        let (mut secao, mut acima) = (None, None);
        let mut aberto = false;
        for linha in &self.corpo {
            if do_zylos.contains(linha.as_str()) {
                if linha.starts_with('#') {
                    secao = Some(linha.clone());
                }
                acima = Some(linha.clone());
                aberto = false;
            } else if let (true, Some(bloco)) = (aberto, blocos.last_mut()) {
                bloco.linhas.push(linha.clone());
            } else if !linha.is_empty() {
                blocos.push(Bloco {
                    secao: secao.clone(),
                    acima: acima.clone(),
                    linhas: vec![linha.clone()],
                });
                aberto = true;
            }
        }
        for b in &mut blocos {
            aparar(&mut b.linhas);
        }
        blocos
    }

    /// A frase de abertura, já como a pessoa a deixou.
    pub fn resumo(&self) -> &str {
        self.corpo
            .iter()
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .map_or("", |l| frase_de(l))
    }
}

/// Linhas seguidas que a pessoa escreveu, e onde estavam.
struct Bloco {
    secao: Option<String>,
    /// A linha do zylos logo acima.
    acima: Option<String>,
    linhas: Vec<String>,
}

impl Bloco {
    fn entrar(self, corpo: &mut Vec<String>) {
        let titulo = self.linhas[0].starts_with("# ");
        if titulo && corpo.first().is_some_and(|l| l.starts_with("# ")) {
            corpo.splice(..1, self.linhas);
            return;
        }
        let onde = |alvo: &Option<String>| {
            let alvo = alvo.as_ref()?;
            corpo.iter().position(|l| l == alvo)
        };
        let lugar = match (onde(&self.acima), onde(&self.secao)) {
            (Some(i), _) => i + 1,
            // A linha de cima mudou: vai para o fim da seção.
            (None, Some(s)) => {
                let depois = corpo[s + 1..].iter().position(|l| l.starts_with('#'));
                let mut fim = depois.map_or(corpo.len(), |d| s + 1 + d);
                while corpo[fim - 1].is_empty() {
                    fim -= 1;
                }
                fim
            }
            (None, None) => corpo.len(),
        };
        let item = |l: Option<&String>| l.is_some_and(|l| l.starts_with("- "));
        let vazia = |l: Option<&String>| l.is_none_or(|l| l.is_empty());
        let (de_cima, de_baixo) = (corpo[..lugar].last(), corpo.get(lugar));
        let (primeira, ultima) = (self.linhas.first(), self.linhas.last());
        let antes = !(vazia(de_cima) || item(de_cima) && item(primeira));
        let depois = !(vazia(de_baixo) || item(ultima) && item(de_baixo));
        let mut linhas = self.linhas;
        if antes {
            linhas.insert(0, String::new());
        }
        if depois {
            linhas.push(String::new());
        }
        corpo.splice(lugar..lugar, linhas);
    }
}

fn com_texto(linhas: &[String]) -> Vec<String> {
    linhas.iter().filter(|l| !l.is_empty()).cloned().collect()
}

fn aparar(linhas: &mut Vec<String>) {
    while linhas.last().is_some_and(String::is_empty) {
        linhas.pop();
    }
    let vazias = linhas.iter().take_while(|l| l.is_empty()).count();
    linhas.drain(..vazias);
}

/// A linha sem o marcador de lista e sem a citação.
fn frase_de(linha: &str) -> &str {
    let linha = linha.trim_start_matches("- ");
    linha.rsplit_once(" ([").map_or(linha, |(f, _)| f).trim()
}

/// Dizem quase a mesma coisa: 6 em cada 10 palavras das duas são iguais.
fn parecidas(a: &str, b: &str) -> bool {
    let palavras = |t: &str| -> HashSet<String> {
        t.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| p.chars().count() > 2)
            .map(str::to_string)
            .collect()
    };
    let (a, b) = (palavras(a), palavras(b));
    let juntas = a.union(&b).count();
    juntas > 0 && a.intersection(&b).count() * 10 >= juntas * 6
}

/// Como a página chama os arquivos e de onde eles são vistos.
pub struct Endereco<'a> {
    /// O caminho da pasta das páginas até a do projeto: `../../`.
    pub ate_o_projeto: &'a str,
}

impl Endereco<'_> {
    fn citacao(&self, l: &Lugar) -> String {
        let nome = l.arquivo.rsplit('/').next().unwrap_or(&l.arquivo);
        let (volta, arquivo, linha) = (self.ate_o_projeto, &l.arquivo, l.linha);
        format!(
            "([{nome}:{linha}]({volta}{}#L{linha}))",
            arquivo.replace(' ', "%20")
        )
    }
}

/// O nome do arquivo da página de uma parte: `crates/zylos-rag` → `crates-zylos-rag.md`.
pub fn nome_do_arquivo(parte: &str) -> String {
    let nome: String = parte
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("{}.md", nome.trim_matches('-'))
}

/// A página da visita guiada.
pub const VISITA: &str = "visita-guiada.md";

/// A página de uma parte, com as afirmações já conferidas.
pub fn pagina_da_parte<'t>(
    parte: &Parte,
    afirmacoes: &[Afirmacao],
    onde: &Endereco,
    texto_de: impl Fn(&str) -> Option<&'t str>,
) -> Pagina {
    let mut corpo = vec![format!("# {}", parte.nome)];
    let mut citados: Vec<&Lugar> = Vec::new();
    for (secao, titulo) in [
        (Secao::Resumo, None),
        (Secao::OQueFaz, Some("## O que faz")),
        (Secao::ComoFunciona, Some("## Como funciona")),
        (Secao::PorOndeLer, Some("## Por onde começar a ler")),
    ] {
        let mut desta = afirmacoes.iter().filter(|a| a.secao == secao).peekable();
        if desta.peek().is_none() {
            continue;
        }
        corpo.push(String::new());
        if let Some(t) = titulo {
            corpo.extend([t.to_string(), String::new()]);
        }
        for a in desta {
            let marca = if titulo.is_none() { "" } else { "- " };
            corpo.push(format!("{marca}{} {}", a.frase, onde.citacao(&a.lugar)));
            citados.push(&a.lugar);
        }
    }
    if !parte.usa.is_empty() {
        corpo.extend(["", "## De que outras partes precisa", ""].map(String::from));
        for (outra, lugar) in parte.usa.iter().take(8) {
            let pagina = nome_do_arquivo(outra);
            corpo.push(format!("- [{outra}]({pagina}) {}", onde.citacao(lugar)));
            citados.push(lugar);
        }
    }
    let arquivos = citados
        .iter()
        .filter_map(|l| Some((l.arquivo.clone(), impressao(texto_de(&l.arquivo)?))))
        .collect();
    Pagina::nova(corpo, arquivos)
}

/// A visita guiada: uma parada por página, na ordem das partes.
pub fn pagina_da_visita(paradas: &[(&str, &str)]) -> Pagina {
    let mut corpo: Vec<String> = [
        "# Visita guiada",
        "",
        "Leia na ordem: começa pelos programas que a pessoa abre e segue pelo que eles usam.",
        "",
    ]
    .map(String::from)
    .to_vec();
    for (nome, resumo) in paradas {
        corpo.push(format!("- [{nome}]({}): {resumo}", nome_do_arquivo(nome)));
    }
    Pagina::nova(corpo, BTreeMap::new())
}

/// Os lugares que uma página cita, para conferir se existem.
pub fn citacoes(pagina: &str, onde: &Endereco) -> Vec<Lugar> {
    let corpo = pagina.rsplit_once(ABRE_GUIA).map_or(pagina, |(c, _)| c);
    corpo
        .split("](")
        .skip(1)
        .filter_map(|p| {
            let (alvo, linha) = p.split_once(')')?.0.rsplit_once("#L")?;
            Some(Lugar {
                arquivo: alvo.strip_prefix(onde.ate_o_projeto)?.replace("%20", " "),
                linha: linha.parse().ok()?,
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    const ONDE: Endereco = Endereco {
        ate_o_projeto: "../../",
    };

    fn afirma(secao: Secao, frase: &str, linha: usize) -> Afirmacao {
        Afirmacao {
            secao,
            frase: frase.into(),
            lugar: Lugar {
                arquivo: "crates/cofre/src/lib.rs".into(),
                linha,
            },
        }
    }

    fn pagina(frases: &[&str]) -> Pagina {
        let parte = Parte {
            nome: "crates/cofre".into(),
            arquivos: vec![],
            usa: vec![],
        };
        let mut a = vec![afirma(Secao::Resumo, "O cofre guarda valores.", 1)];
        a.extend(frases.iter().map(|f| afirma(Secao::OQueFaz, f, 2)));
        a.push(afirma(Secao::PorOndeLer, "Comece pela função que abre.", 3));
        pagina_da_parte(&parte, &a, &ONDE, |_| Some("a\nb\nc\n"))
    }

    #[test]
    fn a_correcao_da_pessoa_sobrevive_a_tres_regeracoes() {
        let abre = "Abrir devolve sempre um cofre vazio.";
        let errada = "O cofre apaga todos os valores ao fechar.";
        let mut texto = pagina(&[abre, errada]).em_texto(&[]);
        texto = texto
            .replacen(
                "- O cofre apaga todos os valores ao fechar. ([lib.rs:2](../../crates/cofre/src/lib.rs#L2))",
                "- Ao fechar, nada se perde: vai para o disco.",
                1,
            )
            .replacen(
                "\n## Por onde",
                "\nNota minha -- com traços.\nSegunda linha.\n\n## Por onde",
                1,
            )
            + "Escrito no fim do arquivo.\n";
        for volta in 0..3 {
            let antiga = Pagina::ler(&texto).unwrap();
            assert_eq!(antiga.tiradas(), [errada]);
            // O modelo insiste no erro, troca a ordem e muda a frase vizinha.
            let teima = format!(
                "Ao fechar, o cofre apaga todos os valores{}",
                ".".repeat(volta)
            );
            let vizinha = format!("Abrir devolve um cofre novo, volta {volta}.");
            texto = antiga.refeita(pagina(&[&teima, &vizinha])).em_texto(&[]);
            assert!(!texto.contains("- Ao fechar, o cofre apaga"), "{texto}");
            assert!(texto.contains(&vizinha));
            assert_eq!(
                texto
                    .matches("\n\nEscrito no fim do arquivo.\n\n<!--")
                    .count(),
                1
            );
            assert_eq!(texto.matches("vai para o disco").count(), 1, "{texto}");
            assert_eq!(texto.matches("\n## ").count(), 2, "{texto}");
            assert!(texto.contains("Nota minha -- com traços.\nSegunda linha.\n\n## Por"));
            let (faz, ler) = texto.split_once("## Por onde").unwrap();
            assert!(faz.contains("vai para o disco") && !ler.contains("vai para o disco"));
        }
    }

    #[test]
    fn avisa_quando_o_codigo_muda_e_tira_o_aviso_depois() {
        let p = Pagina::ler(&pagina(&[]).em_texto(&[])).unwrap();
        assert!(p.mudados(|_| Some("a\nb\nc\n")).is_empty());
        let mudados = p.mudados(|_| Some("outro"));
        assert_eq!(mudados, ["crates/cofre/src/lib.rs"]);
        let com_aviso = p.em_texto(&mudados);
        assert!(com_aviso.starts_with("# crates/cofre\n\n> ⚠️ O código mudou"));
        // O aviso não vira texto da pessoa.
        assert_eq!(Pagina::ler(&com_aviso).unwrap(), p);
    }

    #[test]
    fn titulo_trocado_e_arquivo_alheio() {
        let texto = pagina(&[])
            .em_texto(&[])
            .replacen("# crates/cofre", "# O cofre", 1);
        let refeita = Pagina::ler(&texto).unwrap().refeita(pagina(&[]));
        assert_eq!(refeita.corpo[0], "# O cofre");
        assert_eq!(
            refeita.corpo.iter().filter(|l| l.starts_with("# ")).count(),
            1
        );
        assert_eq!(refeita.resumo(), "O cofre guarda valores.");
        assert!(Pagina::ler("# Notas da pessoa\n").is_none());
    }

    #[test]
    fn as_citacoes_se_leem_de_volta() {
        let lidas = citacoes(&pagina(&[]).em_texto(&[]), &ONDE);
        let linhas: Vec<usize> = lidas.iter().map(|l| l.linha).collect();
        assert_eq!(linhas, [1, 3]);
        assert_eq!(lidas[0].arquivo, "crates/cofre/src/lib.rs");
    }
}
