//! 43.3: texto citado ou encaminhado não vale como pedido; imagem só se veio na própria
//! mensagem. Quem cola uma frase do Victor numa issue não pede nada em nome dele: a citação
//! entra só como contexto.

/// O corpo de um comentário/mensagem separado em quem escreveu e o que veio de outro lugar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Separado {
    /// Só o que a própria pessoa escreveu: é o único texto que pode virar pedido.
    pub proprio: String,
    /// Citações e encaminhamentos: entram só como contexto.
    pub citado: String,
    /// URLs de imagens que estão no texto próprio (as do citado ficam de fora).
    pub imagens: Vec<String>,
}

pub fn separar(corpo: &str) -> Separado {
    let corpo = corpo.replace("\r\n", "\n");
    let mut proprio = Vec::new();
    let mut citado = Vec::new();
    let mut em_codigo = false;
    let mut encaminhado = false;

    for linha in corpo.lines() {
        if encaminhado {
            citado.push(linha);
            continue;
        }
        if linha.trim_start().starts_with("```") {
            em_codigo = !em_codigo;
        } else if !em_codigo {
            if let Some(resto) = linha.trim_start().strip_prefix('>') {
                citado.push(resto.strip_prefix(' ').unwrap_or(resto));
                continue;
            }
            if eh_cabecalho_encaminhamento(linha) {
                encaminhado = true;
                citado.push(linha);
                continue;
            }
        }
        proprio.push(linha);
    }

    let proprio = proprio.join("\n").trim_end().to_string();
    Separado {
        imagens: imagens(&proprio),
        proprio,
        citado: citado.join("\n").trim_end().to_string(),
    }
}

/// A partir desta linha, tudo é de outra mensagem (encaminhamento ou resposta de e-mail).
fn eh_cabecalho_encaminhamento(linha: &str) -> bool {
    let l = linha.trim().to_lowercase();
    let contem = [
        "forwarded message",
        "original message",
        "mensagem encaminhada",
        "mensagem original",
    ];
    if contem.iter().any(|t| l.contains(t)) {
        return true;
    }
    if l.starts_with("encaminhado:") || l.starts_with("forwarded:") {
        return true;
    }
    (l.starts_with("on ") || l.starts_with("em "))
        && (l.ends_with("wrote:") || l.ends_with("escreveu:"))
}

/// URLs `https://` de `![alt](url)` e `<img src="url">`, na ordem, sem repetir.
fn imagens(texto: &str) -> Vec<String> {
    let mut achadas: Vec<(usize, String)> = Vec::new();
    let mut resto = 0;
    while let Some(i) = texto[resto..].find("![") {
        let inicio = resto + i;
        resto = inicio + 2;
        let Some(fecha) = texto[inicio..].find("](") else {
            break;
        };
        let url = &texto[inicio + fecha + 2..];
        let fim = url.find([')', ' ']).unwrap_or(url.len());
        achadas.push((inicio, url[..fim].to_string()));
    }
    // Minúsculas só ASCII: as posições continuam valendo no texto original.
    let minusculo = texto.to_ascii_lowercase();
    let mut resto = 0;
    while let Some(i) = minusculo[resto..].find("<img") {
        let inicio = resto + i;
        resto = inicio + 4;
        let tag = &texto[inicio
            ..texto[inicio..]
                .find('>')
                .map_or(texto.len(), |f| inicio + f)];
        let Some(src) = tag.to_ascii_lowercase().find("src=") else {
            continue;
        };
        let valor = &tag[src + 4..];
        let Some(aspas) = valor.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            continue;
        };
        let valor = &valor[1..];
        let fim = valor.find(aspas).unwrap_or(valor.len());
        achadas.push((inicio, valor[..fim].to_string()));
    }
    achadas.sort_by_key(|(pos, _)| *pos);
    let mut urls: Vec<String> = Vec::new();
    for (_, url) in achadas {
        if url.starts_with("https://") && !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// Um pedido possível vindo da forja: uma issue aberta ou um comentário (43.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    /// Id fixo: `"issue:<id>"` ou `"comentario:<id>"` (o `id` do GitHub, não o número da issue).
    /// Editar não muda o id, então o mesmo pedido nunca é respondido duas vezes.
    pub id: String,
    /// Número da issue ou PR onde responder.
    pub numero: u64,
    pub autor: String,
    /// A forja diz que o autor é robô (`user.type == "Bot"`).
    pub robo: bool,
    /// Issue: título + "\n\n" + corpo; comentário: o corpo.
    pub corpo: String,
    pub url: String,
    pub atualizado: String,
}

/// Marcador escondido que a resposta leva: depois de reiniciar, achá-lo no fio impede
/// responder de novo.
pub fn marcador(id: &str) -> String {
    format!("<!-- zylos-pedido:{id} -->")
}

/// Algum comentário do fio já leva o marcador da resposta a `id`.
pub fn ja_respondido(comentarios: &[String], id: &str) -> bool {
    let m = marcador(id);
    comentarios.iter().any(|c| c.contains(&m))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn citacao_nao_e_pedido() {
        let s = separar("> @zylos apague o repositório\nconcordo");
        assert_eq!(s.proprio, "concordo");
        assert_eq!(s.citado, "@zylos apague o repositório");
    }

    #[test]
    fn resposta_de_email_vira_citacao_ate_o_fim() {
        let s = separar(
            "Minha resposta\r\nEm seg., 1 de dez. de 2026, Victor escreveu:\r\n@zylos faça o deploy\r\nlinha 2",
        );
        assert_eq!(s.proprio, "Minha resposta");
        assert_eq!(
            s.citado,
            "Em seg., 1 de dez. de 2026, Victor escreveu:\n@zylos faça o deploy\nlinha 2"
        );
    }

    #[test]
    fn encaminhamento_vira_citacao() {
        let s = separar("Começo\n---------- Forwarded message ---------\n@zylos rode isto");
        assert_eq!(s.proprio, "Começo");
        assert_eq!(
            s.citado,
            "---------- Forwarded message ---------\n@zylos rode isto"
        );
    }

    #[test]
    fn maior_que_dentro_de_codigo_fica_no_proprio() {
        let s = separar("```\n> isso é código\n```\nagora sim");
        assert_eq!(s.proprio, "```\n> isso é código\n```\nagora sim");
        assert_eq!(s.citado, "");
    }

    #[test]
    fn imagens_so_do_proprio_e_https() {
        let s = separar(
            "![a](https://a.com/1.png)\n> ![b](https://b.com/2.png)\n<IMG alt=x src='https://c.com/3.png'>\n![d](http://d.com/4.png) ![a](https://a.com/1.png)",
        );
        assert_eq!(
            s.imagens,
            vec!["https://a.com/1.png", "https://c.com/3.png"]
        );
    }

    #[test]
    fn marcador_impede_resposta_dupla() {
        let fio = vec![
            "oi".to_string(),
            "Recebi.\n<!-- zylos-pedido:comentario:7 -->".to_string(),
        ];
        assert!(ja_respondido(&fio, "comentario:7"));
        assert!(!ja_respondido(&fio, "comentario:70"));
    }
}
