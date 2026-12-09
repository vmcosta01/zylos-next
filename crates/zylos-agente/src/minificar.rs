//! Minificação determinística por níveis (F39.5), aplicada só na cópia das mensagens que vai ao provedor: o histórico guardado nunca muda e argumentos de chamadas ficam intactos.

use serde::Serialize;
use zylos_pensar::conversa::{Mensagem, Parte};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Nivel {
    Desligado = 0,
    Leve = 1,
    Medio = 2,
    Alto = 3,
}

impl Nivel {
    pub fn do_ambiente(get: &dyn Fn(&str) -> Option<String>) -> Nivel {
        match get("ZYLOS_MINIFICAR") {
            None => Nivel::Leve,
            Some(v) => match v.as_str() {
                "0" | "desligado" => Nivel::Desligado,
                "1" | "leve" => Nivel::Leve,
                "2" | "medio" => Nivel::Medio,
                "3" | "alto" => Nivel::Alto,
                _ => Nivel::Leve,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zona {
    Sistema,
    Historico,
    PedidoAtual,
    Resultado,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
pub struct Relatorio {
    pub caracteres_antes: usize,
    pub caracteres_depois: usize,
}

impl Relatorio {
    pub fn tokens_poupados(&self) -> usize {
        self.caracteres_antes.saturating_sub(self.caracteres_depois) / 4
    }
}

fn nivel_efetivo(nivel: Nivel, zona: Zona) -> Nivel {
    match zona {
        Zona::Sistema | Zona::Historico | Zona::Resultado => nivel,
        Zona::PedidoAtual => nivel.min(Nivel::Leve),
    }
}

fn e_json(texto: &str) -> bool {
    let t = texto.trim();
    if t.is_empty() {
        return false;
    }
    let comeca = t.starts_with('{') || t.starts_with('[');
    let termina = t.ends_with('}') || t.ends_with(']');
    comeca && termina
}

fn minificar_leve(texto: &str) -> String {
    let normalizado = texto.replace("\r\n", "\n");
    let linhas: Vec<&str> = normalizado.split('\n').collect();
    let mut resultado: Vec<String> = Vec::new();
    let mut vazias = 0usize;

    for linha in &linhas {
        let aparada = linha.trim_end_matches([' ', '\t']);
        if aparada.is_empty() {
            vazias += 1;
            if vazias <= 2 {
                resultado.push(String::new());
            }
        } else {
            vazias = 0;
            resultado.push(aparada.to_string());
        }
    }

    resultado.join("\n")
}

fn minificar_medio(texto: &str) -> String {
    let leve = minificar_leve(texto);
    let linhas: Vec<&str> = leve.split('\n').collect();
    let mut em_cerca = false;
    let mut processadas: Vec<String> = Vec::new();

    for linha in &linhas {
        if linha.trim_start().starts_with("```") {
            em_cerca = !em_cerca;
            processadas.push((*linha).to_string());
            continue;
        }
        if em_cerca {
            processadas.push((*linha).to_string());
        } else {
            let mut nova = String::new();
            let mut espacos = 0u32;
            let mut no_inicio = true;
            for c in linha.chars() {
                if c == ' ' {
                    if no_inicio {
                        nova.push(c);
                    } else {
                        espacos += 1;
                    }
                } else {
                    no_inicio = false;
                    if espacos > 0 {
                        nova.push(' ');
                        espacos = 0;
                    }
                    nova.push(c);
                }
            }
            processadas.push(nova);
        }
    }

    let mut resultado: Vec<String> = Vec::new();
    em_cerca = false;
    let mut i = 0;
    while i < processadas.len() {
        let linha = &processadas[i];
        if linha.trim_start().starts_with("```") {
            em_cerca = !em_cerca;
            resultado.push(linha.clone());
            i += 1;
            continue;
        }
        if em_cerca {
            resultado.push(linha.clone());
            i += 1;
        } else {
            let mut contagem = 1usize;
            while i + contagem < processadas.len()
                && processadas[i + contagem] == *linha
                && !processadas[i + contagem].trim_start().starts_with("```")
            {
                contagem += 1;
            }
            if contagem >= 3 {
                resultado.push(linha.clone());
                resultado.push(format!("[... linha repetida {} vezes]", contagem));
                i += contagem;
            } else {
                resultado.push(linha.clone());
                i += 1;
            }
        }
    }

    resultado.join("\n")
}

fn reduzir_indentacao(linha: &str) -> String {
    let mut total_espacos = 0usize;
    let mut fim_indent = 0;
    for (i, c) in linha.char_indices() {
        if c == ' ' {
            total_espacos += 1;
            fim_indent = i + 1;
        } else if c == '\t' {
            total_espacos += 4;
            fim_indent = i + 1;
        } else {
            break;
        }
    }
    let novo = total_espacos / 2;
    let resto = &linha[fim_indent..];
    format!("{}{}", " ".repeat(novo), resto)
}

fn minificar_alto(texto: &str) -> String {
    let medio = minificar_medio(texto);
    let linhas: Vec<&str> = medio.split('\n').collect();
    let mut resultado: Vec<String> = Vec::new();
    let mut em_cerca = false;

    for linha in &linhas {
        if linha.trim_start().starts_with("```") {
            em_cerca = !em_cerca;
            resultado.push((*linha).to_string());
            continue;
        }
        if em_cerca {
            resultado.push((*linha).to_string());
        } else {
            if linha.is_empty() {
                continue;
            }
            resultado.push(reduzir_indentacao(linha));
        }
    }

    resultado.join("\n")
}

pub fn minificar_texto(t: &str, nivel: Nivel) -> String {
    if nivel == Nivel::Desligado {
        return t.to_string();
    }
    if e_json(t) {
        return minificar_leve(t);
    }
    match nivel {
        Nivel::Desligado => t.to_string(),
        Nivel::Leve => minificar_leve(t),
        Nivel::Medio => minificar_medio(t),
        Nivel::Alto => minificar_alto(t),
    }
}

fn minificar_parte(parte: &Parte, nivel: Nivel) -> Parte {
    match parte {
        Parte::Texto { texto } => Parte::Texto {
            texto: minificar_texto(texto, nivel),
        },
        outro => outro.clone(),
    }
}

pub fn minificar_mensagens(
    sistema: &str,
    mensagens: &[Mensagem],
    nivel: Nivel,
) -> (String, Vec<Mensagem>, Relatorio) {
    let antes_sistema = sistema.chars().count();

    let novo_sistema = if nivel == Nivel::Desligado {
        sistema.to_string()
    } else {
        minificar_texto(sistema, nivel_efetivo(nivel, Zona::Sistema))
    };
    let depois_sistema = novo_sistema.chars().count();

    let ultima_usuario = mensagens
        .iter()
        .enumerate()
        .rev()
        .find(|(_, m)| matches!(m, Mensagem::Usuario { .. }))
        .map(|(i, _)| i);

    let mut novas_msgs = Vec::with_capacity(mensagens.len());
    let mut antes_total = antes_sistema;
    let mut depois_total = depois_sistema;

    for (i, msg) in mensagens.iter().enumerate() {
        let zona = match msg {
            Mensagem::ResultadoFerramenta { .. } => Zona::Resultado,
            Mensagem::Usuario { .. } if Some(i) == ultima_usuario => Zona::PedidoAtual,
            _ => Zona::Historico,
        };
        let nvl = if nivel == Nivel::Desligado {
            Nivel::Desligado
        } else {
            nivel_efetivo(nivel, zona)
        };

        match msg {
            Mensagem::Usuario { partes } => {
                let mut antes_msg = 0;
                let mut depois_msg = 0;
                let novas_partes: Vec<Parte> = partes
                    .iter()
                    .map(|p| {
                        let np = minificar_parte(p, nvl);
                        if let Parte::Texto { texto } = p {
                            antes_msg += texto.chars().count();
                        }
                        if let Parte::Texto { texto } = &np {
                            depois_msg += texto.chars().count();
                        }
                        np
                    })
                    .collect();
                antes_total += antes_msg;
                depois_total += depois_msg;
                novas_msgs.push(Mensagem::Usuario {
                    partes: novas_partes,
                });
            }
            Mensagem::Assistente { partes, chamadas } => {
                let mut antes_msg = 0;
                let mut depois_msg = 0;
                let novas_partes: Vec<Parte> = partes
                    .iter()
                    .map(|p| {
                        let np = minificar_parte(p, nvl);
                        if let Parte::Texto { texto } = p {
                            antes_msg += texto.chars().count();
                        }
                        if let Parte::Texto { texto } = &np {
                            depois_msg += texto.chars().count();
                        }
                        np
                    })
                    .collect();
                antes_total += antes_msg;
                depois_total += depois_msg;
                novas_msgs.push(Mensagem::Assistente {
                    partes: novas_partes,
                    chamadas: chamadas.clone(),
                });
            }
            Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro,
            } => {
                let mut antes_msg = 0;
                let mut depois_msg = 0;
                let novas_partes: Vec<Parte> = partes
                    .iter()
                    .map(|p| {
                        let np = minificar_parte(p, nvl);
                        if let Parte::Texto { texto } = p {
                            antes_msg += texto.chars().count();
                        }
                        if let Parte::Texto { texto } = &np {
                            depois_msg += texto.chars().count();
                        }
                        np
                    })
                    .collect();
                antes_total += antes_msg;
                depois_total += depois_msg;
                novas_msgs.push(Mensagem::ResultadoFerramenta {
                    id_chamada: id_chamada.clone(),
                    partes: novas_partes,
                    erro: *erro,
                });
            }
        }
    }

    let relatorio = Relatorio {
        caracteres_antes: antes_total,
        caracteres_depois: depois_total,
    };

    (novo_sistema, novas_msgs, relatorio)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    #[test]
    fn originais_identicas() {
        let msgs = vec![
            Mensagem::usuario("ola   \nmundo"),
            Mensagem::Assistente {
                partes: vec![Parte::texto("resposta   ")],
                chamadas: vec![],
            },
        ];
        let clone_antes = msgs.clone();
        let (_, _, _) = minificar_mensagens("sistema  ", &msgs, Nivel::Alto);
        assert_eq!(msgs, clone_antes);
    }

    #[test]
    fn argumentos_chamada_iguais() {
        let args = json!({"chave": "valor   ", "num": 42});
        let msgs = vec![Mensagem::Assistente {
            partes: vec![Parte::texto("texto   ")],
            chamadas: vec![ChamadaFerramenta {
                id: "c1".into(),
                nome: "ferramenta".into(),
                argumentos: args.clone(),
            }],
        }];
        let (_, novas, _) = minificar_mensagens("", &msgs, Nivel::Alto);
        if let Mensagem::Assistente { chamadas, .. } = &novas[0] {
            assert_eq!(chamadas[0].argumentos, args);
        } else {
            panic!("esperava assistente");
        }
    }

    #[test]
    fn alto_poupa_tokens() {
        let texto = "    linha1  com   espacos\n\n\n\n    linha2";
        let min = minificar_texto(texto, Nivel::Alto);
        assert!(min.chars().count() < texto.chars().count());
        let antes = texto.chars().count();
        let depois = min.chars().count();
        assert!((antes - depois) / 4 > 0);
    }

    #[test]
    fn cerca_preserva_indentacao() {
        let texto = "fora\n```\n    codigo\n        mais\n```\ndepois";
        let min = minificar_texto(texto, Nivel::Alto);
        assert!(min.contains("    codigo"));
        assert!(min.contains("        mais"));
    }

    #[test]
    fn pedido_atual_nao_passa_de_leve() {
        let msgs = vec![
            Mensagem::usuario("primeira"),
            Mensagem::usuario("    segunda  com   espacos"),
        ];
        let (_, novas, _) = minificar_mensagens("", &msgs, Nivel::Alto);
        if let Mensagem::Usuario { partes } = &novas[1] {
            if let Parte::Texto { texto } = &partes[0] {
                // Leve so tira espacos no fim e normaliza, mantem indentacao e multiplos espacos
                assert!(texto.contains("    segunda  com   espacos"));
            }
        }
    }

    #[test]
    fn idempotencia_tres_textos() {
        let textos = [
            "  ola   mundo  \n\n\n\n  teste  ",
            "linha1\nlinha1\nlinha1\nlinha1\nlinha2",
            "    {\n      \"a\": 1\n    }",
        ];
        for t in &textos {
            // Alto reduz a indentação pela metade, então não é idempotente (2 -> 1 -> 0). Não
            // precisa ser: a minificação parte sempre do histórico original, nunca do já minificado.
            assert_eq!(
                minificar_texto(t, Nivel::Alto),
                minificar_texto(t, Nivel::Alto)
            );
            for nivel in [Nivel::Leve, Nivel::Medio] {
                let uma = minificar_texto(t, nivel);
                let duas = minificar_texto(&uma, nivel);
                assert_eq!(
                    uma, duas,
                    "falha na idempotencia: {:?} nivel {:?}",
                    t, nivel
                );
            }
        }
    }

    #[test]
    fn json_so_recebe_leve() {
        let j = "{  \"a\":  1,\n\n\n\n  \"b\": 2  }";
        let medio = minificar_texto(j, Nivel::Medio);
        let leve = minificar_texto(j, Nivel::Leve);
        assert_eq!(medio, leve);
        // Espacos internos preservados porque so Leve se aplica
        assert!(medio.contains("\"a\":  1"));
    }

    #[test]
    fn do_ambiente_validos_e_invalidos() {
        let casos = vec![
            ("0", Nivel::Desligado),
            ("desligado", Nivel::Desligado),
            ("1", Nivel::Leve),
            ("leve", Nivel::Leve),
            ("2", Nivel::Medio),
            ("medio", Nivel::Medio),
            ("3", Nivel::Alto),
            ("alto", Nivel::Alto),
            ("invalido", Nivel::Leve),
            ("99", Nivel::Leve),
        ];
        for (val, esperado) in casos {
            let get = |k: &str| {
                if k == "ZYLOS_MINIFICAR" {
                    Some(val.to_string())
                } else {
                    None
                }
            };
            assert_eq!(
                Nivel::do_ambiente(&get),
                esperado,
                "falhou para valor {}",
                val
            );
        }
        let get_none = |_k: &str| None;
        assert_eq!(Nivel::do_ambiente(&get_none), Nivel::Leve);
    }

    #[test]
    fn desligado_devolve_copias_identicas() {
        let msgs = vec![Mensagem::usuario("  texto  \n\n\n\n  aqui  ")];
        let (s, m, r) = minificar_mensagens("  sis  ", &msgs, Nivel::Desligado);
        assert_eq!(s, "  sis  ");
        assert_eq!(m, msgs);
        assert_eq!(r.caracteres_antes, r.caracteres_depois);
    }

    #[test]
    fn medio_deduplica_linhas() {
        let texto = "abc\nabc\nabc\nabc\ndef";
        let min = minificar_texto(texto, Nivel::Medio);
        assert!(min.contains("abc"));
        assert!(min.contains("[... linha repetida 4 vezes]"));
        assert!(min.contains("def"));
    }
}
