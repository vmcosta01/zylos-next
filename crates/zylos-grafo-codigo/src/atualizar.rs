//! F65.16: atualização incremental do grafo; um símbolo só some com prova de que foi apagado.

use std::collections::BTreeMap;

use crate::{GrafoCodigo, TipoSimbolo};

/// Resultado da atualização incremental.
pub struct Atualizacao {
    pub grafo: GrafoCodigo,
    pub textos: BTreeMap<String, String>,
    /// Arquivos em que a versão anterior foi mantida por falta de prova.
    pub mantidos: Vec<String>,
}

/// Nomes de símbolos de um texto; `Err` se a leitura falhar de verdade.
fn nomes(arquivo: &str, texto: &str) -> Result<Vec<String>, String> {
    let g = GrafoCodigo::de_textos(&[(arquivo.to_string(), texto.to_string())]);
    if let Some((_, motivo)) = g
        .arquivos_pulados
        .iter()
        .find(|(_, m)| m != "extensão desconhecida")
    {
        return Err(motivo.clone());
    }
    Ok(g.simbolos
        .iter()
        .filter(|s| s.tipo != TipoSimbolo::Modulo)
        .map(|s| s.nome.clone())
        .collect())
}

/// Caractere faz parte de uma palavra?
fn de_palavra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// O texto contém `nome` como palavra inteira?
fn contem_palavra(texto: &str, nome: &str) -> bool {
    if nome.is_empty() {
        return false;
    }
    texto.match_indices(nome).any(|(i, _)| {
        let antes = texto[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !de_palavra(c));
        let depois = texto[i + nome.len()..]
            .chars()
            .next()
            .is_none_or(|c| !de_palavra(c));
        antes && depois
    })
}

/// Novo texto suspeito? Não leu, ou um símbolo do antigo sumiu mas o nome ainda está lá.
fn suspeito(arquivo: &str, antigo: Option<&str>, novo: &str) -> bool {
    let Ok(novos) = nomes(arquivo, novo) else {
        return true;
    };
    let Some(Ok(antigos)) = antigo.map(|v| nomes(arquivo, v)) else {
        return false;
    };
    antigos
        .iter()
        .any(|n| !novos.contains(n) && contem_palavra(novo, n))
}

/// Aplica uma mudança de conteúdo com a regra de suspeita e uma releitura.
fn aplicar(
    textos: &mut BTreeMap<String, String>,
    mantidos: &mut Vec<String>,
    arquivo: &str,
    novo: &str,
    reler: &dyn Fn(&str) -> Option<String>,
) {
    let antigo = textos.get(arquivo).cloned();
    // Uma mudança posterior do mesmo arquivo decide de novo.
    mantidos.retain(|a| a != arquivo);
    if !suspeito(arquivo, antigo.as_deref(), novo) {
        textos.insert(arquivo.to_string(), novo.to_string());
        return;
    }
    if let Some(relido) = reler(arquivo) {
        if !suspeito(arquivo, antigo.as_deref(), &relido) {
            textos.insert(arquivo.to_string(), relido);
            return;
        }
    }
    // Sem prova: mantém o antigo; sem antigo, aceita o novo (nada foi mantido).
    if antigo.is_none() {
        textos.insert(arquivo.to_string(), novo.to_string());
        return;
    }
    mantidos.push(arquivo.to_string());
}

/// Atualiza o grafo a partir das mudanças por arquivo (`None` = apagado).
pub fn atualizar(
    textos: &BTreeMap<String, String>,
    mudancas: &[(String, Option<String>)],
    reler: &dyn Fn(&str) -> Option<String>,
) -> Atualizacao {
    let mut textos = textos.clone();
    let mut mantidos = Vec::new();
    for (arquivo, mudanca) in mudancas {
        match mudanca {
            Some(novo) => aplicar(&mut textos, &mut mantidos, arquivo, novo, reler),
            // Ainda dá para ler: não foi apagado de verdade.
            None => match reler(arquivo) {
                Some(t) => aplicar(&mut textos, &mut mantidos, arquivo, &t, reler),
                None => {
                    textos.remove(arquivo);
                    mantidos.retain(|a| a != arquivo);
                }
            },
        }
    }
    let pares: Vec<(String, String)> = textos.iter().map(|(a, t)| (a.clone(), t.clone())).collect();
    Atualizacao {
        grafo: GrafoCodigo::de_textos(&pares),
        textos,
        mantidos,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const ANTIGO: &str = "fn um() {}\nfn dois() { um(); }\n";
    const QUEBRADO: &str = "fn um() {}\nfn dois( { um(\n";

    fn base() -> BTreeMap<String, String> {
        BTreeMap::from([("a.rs".to_string(), ANTIGO.to_string())])
    }

    fn tem(r: &Atualizacao, nome: &str) -> bool {
        r.grafo.simbolos.iter().any(|s| s.nome == nome)
    }

    fn mudar(novo: Option<&str>) -> Vec<(String, Option<String>)> {
        vec![("a.rs".to_string(), novo.map(str::to_string))]
    }

    #[test]
    fn apagar_de_verdade_e_aceito() {
        let r = atualizar(&base(), &mudar(Some("fn um() {}\n")), &|_| None);
        assert!(r.mantidos.is_empty());
        assert!(!tem(&r, "dois"));
        assert_eq!(r.textos["a.rs"], "fn um() {}\n");
    }

    #[test]
    fn quebrado_sem_releitura_mantem_o_antigo() {
        let r = atualizar(&base(), &mudar(Some(QUEBRADO)), &|_| None);
        assert_eq!(r.textos["a.rs"], ANTIGO);
        assert_eq!(r.mantidos, vec!["a.rs".to_string()]);
        assert!(tem(&r, "dois"));
    }

    #[test]
    fn quebrado_com_releitura_boa_usa_a_releitura() {
        let lido = "fn um() {}\nfn dois() { um(); }\nfn tres() {}\n";
        let r = atualizar(&base(), &mudar(Some(QUEBRADO)), &|_| Some(lido.to_string()));
        assert!(r.mantidos.is_empty());
        assert!(tem(&r, "tres"));
        assert_eq!(r.textos["a.rs"], lido);
    }

    #[test]
    fn apagado_depende_de_reler() {
        let r = atualizar(&base(), &mudar(None), &|_| None);
        assert!(!r.textos.contains_key("a.rs"));
        let r = atualizar(&base(), &mudar(None), &|_| Some(ANTIGO.to_string()));
        assert_eq!(r.textos["a.rs"], ANTIGO);
        assert!(tem(&r, "dois"));
    }
}
