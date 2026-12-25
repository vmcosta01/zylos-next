//! Limpeza e saúde honestas: nada vira "ok" sem dado, e erro não vaza caminho nem segredo.

use serde::{Deserialize, Serialize};

/// Resultado de uma limpeza: o pior caso manda, e nenhum motivo some.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Limpeza {
    /// Tudo limpo, sem ressalva.
    Completa,
    /// Limpo, mas com ressalvas (algo foi pulado ou não pôde ser conferido).
    Parcial(Vec<String>),
    /// Não deu para saber se ficou limpo.
    Incerta(Vec<String>),
    /// Falhou de verdade.
    Falhou(Vec<String>),
}

impl Limpeza {
    /// O pior caso entre as partes, com os motivos de todas; lista vazia é `Completa`.
    pub fn combinar(partes: &[Limpeza]) -> Limpeza {
        let mut pior = 0;
        let mut motivos = Vec::new();
        for p in partes {
            let (grau, m) = match p {
                Limpeza::Completa => continue,
                Limpeza::Parcial(m) => (1, m),
                Limpeza::Incerta(m) => (2, m),
                Limpeza::Falhou(m) => (3, m),
            };
            pior = pior.max(grau);
            motivos.extend(m.iter().cloned());
        }
        match pior {
            0 => Limpeza::Completa,
            1 => Limpeza::Parcial(motivos),
            2 => Limpeza::Incerta(motivos),
            _ => Limpeza::Falhou(motivos),
        }
    }
}

/// Estado de um componente. A ordem é a gravidade: `Ok < Degradado < Desconhecido < Falhou`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoComponente {
    Ok,
    Degradado,
    Desconhecido,
    Falhou,
}

/// Um componente da instalação e o que se sabe dele.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Componente {
    pub nome: String,
    pub estado: EstadoComponente,
    pub detalhe: Option<String>,
}

impl Componente {
    pub fn novo(nome: impl Into<String>, estado: EstadoComponente) -> Self {
        Self {
            nome: nome.into(),
            estado,
            detalhe: None,
        }
    }
    pub fn com_detalhe(
        nome: impl Into<String>,
        estado: EstadoComponente,
        detalhe: impl Into<String>,
    ) -> Self {
        Self {
            nome: nome.into(),
            estado,
            detalhe: Some(detalhe.into()),
        }
    }
}

/// O pior estado entre os componentes; lista vazia é `Desconhecido` (sem dado não é ok).
pub fn geral(componentes: &[Componente]) -> EstadoComponente {
    componentes
        .iter()
        .map(|c| c.estado)
        .max()
        .unwrap_or(EstadoComponente::Desconhecido)
}

/// Nomes cujo valor é segredo (`token=x`, `Authorization: x`).
const SEGREDOS: &[&str] = &[
    "chave",
    "token",
    "senha",
    "password",
    "passwd",
    "pwd",
    "cookie",
    "key",
    "secret",
    "authorization",
    "bearer",
];

/// Mensagem de erro sem caminho, endereço nem segredo: palavra a palavra, na dúvida esconde.
pub fn sem_dados(texto: &str) -> String {
    let palavras: Vec<&str> = texto.split_whitespace().collect();
    // Um caminho pode ter espaços (`C:\Users\Ana Maria\x.db`): tudo entre a primeira e a
    // última palavra com barra conta como caminho.
    let caminho = palavras.iter().position(|p| {
        let m = miolo(p);
        m.starts_with('/') || m.contains('\\') || m.contains(":/")
    });
    let fim = palavras.iter().rposition(|p| p.contains(['/', '\\']));

    let mut esconder_proxima = false;
    let mut saida: Vec<String> = Vec::new();
    for (i, p) in palavras.iter().enumerate() {
        if caminho.is_some_and(|c| i >= c) && fim.is_some_and(|f| i <= f) {
            if caminho == Some(i) {
                saida.push("<caminho>".into());
            }
            esconder_proxima = false;
            continue;
        }
        let miolo = miolo(p);
        let nome = miolo.split(['=', ':']).next().unwrap_or(miolo);
        let secreto = SEGREDOS
            .iter()
            .any(|s| nome.to_lowercase().ends_with(s) && (nome != miolo || *s == "bearer"));
        if secreto {
            // `Authorization: Bearer x`: o valor vem nas palavras seguintes.
            esconder_proxima = nome.len() + 1 >= miolo.len();
            saida.push(if esconder_proxima {
                miolo.to_string()
            } else {
                format!("{nome}=<oculto>")
            });
        } else if std::mem::take(&mut esconder_proxima) {
            saida.push("<oculto>".into());
        } else {
            saida.push(p.to_string());
        }
    }
    saida.join(" ")
}

/// A palavra sem aspas, parênteses e pontuação das pontas.
fn miolo(palavra: &str) -> &str {
    palavra.trim_matches(|c: char| "\"'`()[]{}<>,;".contains(c))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn combinar_pior_caso_e_lista_vazia() {
        assert_eq!(Limpeza::combinar(&[]), Limpeza::Completa);
        assert_eq!(
            Limpeza::combinar(&[Limpeza::Completa, Limpeza::Parcial(vec!["a".into()])]),
            Limpeza::Parcial(vec!["a".into()])
        );
        assert_eq!(
            Limpeza::combinar(&[
                Limpeza::Parcial(vec!["a".into()]),
                Limpeza::Incerta(vec!["b".into()]),
                Limpeza::Completa,
            ]),
            Limpeza::Incerta(vec!["a".into(), "b".into()])
        );
        assert_eq!(
            Limpeza::combinar(&[
                Limpeza::Incerta(vec!["b".into()]),
                Limpeza::Falhou(vec!["c".into()]),
            ]),
            Limpeza::Falhou(vec!["b".into(), "c".into()])
        );
    }

    #[test]
    fn geral_pior_e_vazio_desconhecido() {
        assert_eq!(geral(&[]), EstadoComponente::Desconhecido);
        let cs = vec![
            Componente::novo("a", EstadoComponente::Ok),
            Componente::novo("b", EstadoComponente::Degradado),
        ];
        assert_eq!(geral(&cs), EstadoComponente::Degradado);
        let cs = vec![
            Componente::novo("a", EstadoComponente::Degradado),
            Componente::novo("b", EstadoComponente::Desconhecido),
        ];
        assert_eq!(geral(&cs), EstadoComponente::Desconhecido);
        let cs = vec![
            Componente::novo("a", EstadoComponente::Desconhecido),
            Componente::novo("b", EstadoComponente::Falhou),
        ];
        assert_eq!(geral(&cs), EstadoComponente::Falhou);
    }

    #[test]
    fn sem_dados_tira_caminho_e_segredo() {
        for (entra, sai) in [
            (
                "falhou em /home/ana/.zylos/x.db: token=abc123",
                "falhou em <caminho> token=<oculto>",
            ),
            (
                r#"erro em "C:\Users\Ana Maria\segredo.db" e \\servidor\comp\a.db"#,
                "erro em <caminho>",
            ),
            (
                "file:///home/ana/x.db e https://api.exemplo.com/v1?chave=1",
                "<caminho>",
            ),
            (
                "Authorization: Bearer abc.def e bearer xyz",
                "Authorization: Bearer <oculto> e bearer <oculto>",
            ),
            ("senha=1234 api_key=zz", "senha=<oculto> api_key=<oculto>"),
            ("tudo bem, nada a esconder", "tudo bem, nada a esconder"),
        ] {
            assert_eq!(sem_dados(entra), sai);
        }
    }

    #[test]
    fn caminho_com_espacos_some_inteiro() {
        let r = sem_dados(r"unable to open C:\Users\Ana Maria Souza\x.db agora");
        assert_eq!(r, "unable to open <caminho> agora");
        let r = sem_dados("erro em /home/Ana Maria/x.db: pwd=abc cookie: xyz");
        assert_eq!(r, "erro em <caminho> pwd=<oculto> cookie: <oculto>");
    }
}
