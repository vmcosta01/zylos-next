//! O documento do Word como texto para o modelo de IA e para a busca (F83.1).
//!
//! O texto pode ser cortado em pedaços depois, então cada marca diz sozinha o que é e de quem.

use crate::leitura::{Autoria, Bloco, Documento, Marca, Paragrafo, Pedaco};

/// Como começa o texto de um documento que tem marcas; quem importa usa isto para avisar.
pub const AVISO: &str = "[AVISO: este documento do Word tem ";

/// As linhas de aviso do começo do texto, se houver.
pub fn avisos(texto: &str) -> Vec<&str> {
    texto.lines().take_while(|l| l.starts_with(AVISO)).collect()
}

/// Autor com data, quando houver.
fn com_data(a: &Autoria) -> String {
    let dia = a.data.as_deref().and_then(|d| d.get(..10)).unwrap_or("");
    match dia.split('-').collect::<Vec<_>>().as_slice() {
        [ano, mes, dia] => format!("{} em {dia}/{mes}/{ano}", a.autor),
        _ => a.autor.clone(),
    }
}

/// Todo grupo de espaços, quebras e tabulações vira um espaço só.
fn espacos(s: &str) -> String {
    let mut saida = String::new();
    let mut em_espaco = false;
    for c in s.chars() {
        if c == ' ' || c == '\n' || c == '\t' || c == '\r' {
            if !em_espaco {
                saida.push(' ');
            }
            em_espaco = true;
        } else {
            saida.push(c);
            em_espaco = false;
        }
    }
    saida
}

/// Texto dentro da sua marca, com as pontas de espaço fora dos colchetes.
fn marcado(texto: &str, m: &Marca) -> String {
    let texto = espacos(texto);
    let so_espacos = texto.trim().is_empty();
    if so_espacos {
        if m.excluido.is_some() {
            return String::new();
        }
        return String::from(" ");
    }
    let meio = texto.trim();
    let antes = if texto.starts_with(' ') { " " } else { "" };
    let depois = if texto.ends_with(' ') { " " } else { "" };
    let corpo = match (m.movido, &m.incluido, &m.excluido) {
        (true, _, Some(a)) => format!("[daqui {} moveu um trecho para outro lugar]", a.autor),
        (true, Some(a), _) => format!("[movido para cá por {}: \"{}\"]", com_data(a), meio),
        (_, Some(ai), Some(ae)) => format!(
            "[incluído por {} e excluído por {}: \"{}\"]",
            ai.autor, ae.autor, meio
        ),
        (_, Some(a), _) => format!("[incluído por {}: \"{}\"]", com_data(a), meio),
        (_, _, Some(a)) => format!("[excluído por {}: \"{}\"]", com_data(a), meio),
        _ if m.oculto => format!("[texto oculto no Word: \"{}\"]", meio),
        _ if m.riscado => format!("[riscado à mão, sem marca de revisão: \"{}\"]", meio),
        _ => meio.to_string(),
    };
    format!("{}{}{}", antes, corpo, depois)
}

/// Os pedaços do parágrafo num texto só, com cada troca "velho → novo" junta.
fn corpo(p: &Paragrafo) -> String {
    let pedacos = juntar(&p.pedacos);
    let mut saida = String::new();
    let mut resto = pedacos.iter().peekable();
    while let Some(pedaco) = resto.next() {
        match pedaco {
            Pedaco::Texto { texto, marca } => {
                let troca = resto
                    .peek()
                    .and_then(|seguinte| trocado(texto, marca, seguinte));
                if let Some(troca) = troca {
                    saida.push_str(&troca);
                    resto.next();
                } else {
                    saida.push_str(&marcado(texto, marca));
                }
            }
            Pedaco::Comentario { autoria, texto } => {
                saida.push_str(&format!(
                    " [comentário de {}: \"{}\"]",
                    com_data(autoria),
                    texto.trim()
                ));
            }
            Pedaco::Nota { numero, texto } => {
                saida.push_str(&format!(" [nota {numero}: \"{}\"]", texto.trim()));
            }
        }
    }
    espacos(&saida).trim().to_string()
}

/// Textos vizinhos com a mesma marca viram um só.
fn juntar(pedacos: &[Pedaco]) -> Vec<Pedaco> {
    let mut saida: Vec<Pedaco> = Vec::new();
    for pedaco in pedacos {
        if let (
            Some(Pedaco::Texto {
                texto: antes,
                marca: m,
            }),
            Pedaco::Texto { texto, marca },
        ) = (saida.last_mut(), pedaco)
        {
            if m == marca {
                antes.push_str(texto);
                continue;
            }
        }
        saida.push(pedaco.clone());
    }
    saida
}

/// `[alterado por X: "velho" → "novo"]`, se os dois vizinhos são uma troca do mesmo autor.
fn trocado(texto: &str, marca: &Marca, seguinte: &Pedaco) -> Option<String> {
    let Pedaco::Texto {
        texto: outro,
        marca: m,
    } = seguinte
    else {
        return None;
    };
    let (velho, novo, exclusao, inclusao) = if marca.excluido.is_some() {
        (texto, outro.as_str(), marca, m)
    } else {
        (outro.as_str(), texto, m, marca)
    };
    let (Some(de), None, None, Some(para)) = (
        &exclusao.excluido,
        &exclusao.incluido,
        &inclusao.excluido,
        &inclusao.incluido,
    ) else {
        return None;
    };
    let vazio = velho.trim().is_empty() || novo.trim().is_empty();
    if vazio || marca.movido || m.movido || de.autor != para.autor {
        return None;
    }
    let antes = if novo.starts_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    let depois = if novo.ends_with(char::is_whitespace) {
        " "
    } else {
        ""
    };
    Some(format!(
        "{antes}[alterado por {}: \"{}\" → \"{}\"]{depois}",
        com_data(para),
        velho.trim(),
        novo.trim()
    ))
}

/// Parágrafo como texto, com título e número.
fn paragrafo(p: &Paragrafo) -> String {
    let corpo = corpo(p);
    if corpo.is_empty() {
        return String::new();
    }
    let mut saida = String::new();
    if let Some(t) = p.titulo {
        saida.push_str(&"#".repeat(t.min(6)));
        saida.push(' ');
    }
    let numero = match (&p.numero, &p.numero_antes) {
        (Some(n), Some(a)) if n != a => format!("{n} (antes {a}) "),
        (Some(n), _) => format!("{n} "),
        (None, Some(a)) => format!("(antes {a}) "),
        (None, None) => String::new(),
    };
    saida.push_str(&numero.replace('•', "-"));
    saida.push_str(&corpo);
    if let Some(a) = &p.fim.excluido {
        let tem_nao_excluido = p.pedacos.iter().any(|pedaco| match pedaco {
            Pedaco::Texto { texto, marca } => !texto.trim().is_empty() && marca.excluido.is_none(),
            _ => false,
        });
        if tem_nao_excluido {
            saida.push_str(&format!(
                " [{} juntou este parágrafo com o seguinte]",
                a.autor
            ));
        }
    }
    saida
}

/// O que o aviso do começo conta.
#[derive(Default)]
struct Contagem {
    inclusoes: usize,
    exclusoes: usize,
    mudancas: usize,
    comentarios: usize,
    ocultos: usize,
    riscados: usize,
    autores: Vec<String>,
}

impl Contagem {
    fn marca(&mut self, m: &Marca) {
        if let Some(a) = &m.incluido {
            if m.movido {
                self.mudancas += 1;
            } else {
                self.inclusoes += 1;
            }
            self.autor(a);
        }
        if let Some(a) = &m.excluido {
            if !m.movido {
                self.exclusoes += 1;
            }
            self.autor(a);
        }
        if m.oculto {
            self.ocultos += 1;
        }
        if m.riscado {
            self.riscados += 1;
        }
    }

    fn autor(&mut self, a: &Autoria) {
        if !self.autores.iter().any(|x| x == &a.autor) {
            self.autores.push(a.autor.clone());
        }
    }

    fn paragrafo(&mut self, p: &Paragrafo) {
        let mut anterior: Option<Marca> = None;
        for pedaco in &p.pedacos {
            match pedaco {
                Pedaco::Texto { texto, marca } => {
                    if texto.trim().is_empty() {
                        continue;
                    }
                    if anterior.as_ref() != Some(marca) {
                        self.marca(marca);
                    }
                    anterior = Some(marca.clone());
                }
                Pedaco::Comentario { .. } => self.comentarios += 1,
                Pedaco::Nota { .. } => {}
            }
        }
        let tem_texto_com_mesma_autoria = p.pedacos.iter().any(|pedaco| match pedaco {
            Pedaco::Texto { marca, .. } => {
                (marca.incluido.is_some() && p.fim.incluido.is_some())
                    || (marca.excluido.is_some() && p.fim.excluido.is_some())
            }
            _ => false,
        });
        if !tem_texto_com_mesma_autoria {
            self.marca(&p.fim);
        }
    }
}

/// Uma linha de tabela. Numa linha marcada inteira, a marca sai uma vez só.
fn linha(celulas: &[Vec<Paragrafo>], marca: &Marca) -> String {
    let partes: Vec<String> = celulas
        .iter()
        .map(|celula| {
            let textos: Vec<String> = celula
                .iter()
                .map(|p| paragrafo(&sem_marca_da_linha(p, marca)))
                .filter(|t| !t.is_empty())
                .collect();
            textos.join(" / ")
        })
        .collect();
    if partes.iter().all(String::is_empty) {
        return String::new();
    }
    let inicio = match (&marca.excluido, &marca.incluido) {
        (Some(a), _) => format!("[linha excluída por {}] ", a.autor),
        (None, Some(a)) => format!("[linha incluída por {}] ", a.autor),
        (None, None) => String::new(),
    };
    inicio + &partes.join(" | ")
}

/// O parágrafo sem as marcas que só repetem a da linha inteira (mesmo autor).
fn sem_marca_da_linha(p: &Paragrafo, linha: &Marca) -> Paragrafo {
    let mut p = p.clone();
    let igual = |a: &Option<Autoria>, b: &Option<Autoria>| match (a, b) {
        (Some(a), Some(b)) => a.autor == b.autor,
        _ => false,
    };
    let limpar = |m: &mut Marca| {
        if igual(&m.incluido, &linha.incluido) {
            m.incluido = None;
        }
        if igual(&m.excluido, &linha.excluido) {
            m.excluido = None;
        }
    };
    limpar(&mut p.fim);
    for pedaco in &mut p.pedacos {
        if let Pedaco::Texto { marca, .. } = pedaco {
            limpar(marca);
        }
    }
    p
}

fn quantos(n: usize, um: &str, varios: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 {um}")),
        _ => Some(format!("{n} {varios}")),
    }
}

/// "a, b e c".
fn lista(itens: &[String]) -> String {
    match itens {
        [] => String::new(),
        [um] => um.clone(),
        [inicio @ .., ultimo] => format!("{} e {ultimo}", inicio.join(", ")),
    }
}

/// O aviso do começo; `None` se não há nada a avisar.
fn aviso(d: &Documento) -> Option<String> {
    let mut c = Contagem::default();
    for bloco in &d.blocos {
        match bloco {
            Bloco::Paragrafo(p) => c.paragrafo(p),
            Bloco::Linha { celulas, marca } => {
                c.marca(marca);
                for celula in celulas {
                    for p in celula {
                        c.paragrafo(&sem_marca_da_linha(p, marca));
                    }
                }
            }
        }
    }
    let alteracoes: Vec<String> = [
        quantos(c.inclusoes, "inclusão", "inclusões"),
        quantos(c.exclusoes, "exclusão", "exclusões"),
        quantos(c.mudancas, "mudança de lugar", "mudanças de lugar"),
        quantos(
            d.formatacao,
            "mudança só de formatação",
            "mudanças só de formatação",
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut linhas: Vec<String> = Vec::new();
    if !alteracoes.is_empty() {
        let por = if c.autores.is_empty() {
            String::new()
        } else {
            format!(", por {}", lista(&c.autores))
        };
        linhas.push(format!(
            "{AVISO}alterações marcadas que ainda não foram aceitas nem \
recusadas: {}{por}. O texto abaixo mostra cada uma. Os números das cláusulas são os de \
depois das alterações.]",
            lista(&alteracoes)
        ));
    }
    let outros: Vec<String> = [
        quantos(c.comentarios, "comentário", "comentários"),
        quantos(c.ocultos, "texto oculto", "textos ocultos"),
        quantos(c.riscados, "trecho riscado à mão", "trechos riscados à mão"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !outros.is_empty() {
        linhas.push(format!(
            "{AVISO}{}. O texto abaixo mostra cada um.]",
            lista(&outros)
        ));
    }
    (!linhas.is_empty()).then(|| linhas.join("\n"))
}

/// O documento inteiro como texto, com o aviso no começo se há marcas.
pub fn texto(d: &Documento) -> String {
    let mut saida = aviso(d).unwrap_or_default();
    let mut em_tabela = false;
    for bloco in &d.blocos {
        let (texto, eh_linha) = match bloco {
            Bloco::Paragrafo(p) => (paragrafo(p), false),
            Bloco::Linha { celulas, marca } => (linha(celulas, marca), true),
        };
        if texto.is_empty() {
            continue;
        }
        if !saida.is_empty() {
            saida.push_str(if eh_linha && em_tabela { "\n" } else { "\n\n" });
        }
        saida.push_str(&texto);
        em_tabela = eh_linha;
    }
    saida
}
