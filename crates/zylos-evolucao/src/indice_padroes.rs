//! F71 — Índice barato da wiki: uma linha por padrão (problema, causa raiz e correção), para decidir quais páginas abrir e evitar padrões repetidos.

use std::collections::HashSet;

/// Caminho do arquivo do índice de padrões na wiki.
pub const CAMINHO: &str = "wiki/indice-padroes.md";

const TITULO: &str = "# Índice de padrões\n\n";
const MAX_CARACTERES: usize = 160;

/// Um padrão registrado: problema, causa raiz, correção e página da wiki.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Padrao {
    /// Descrição do problema.
    pub problema: String,
    /// Causa raiz do problema.
    pub causa: String,
    /// Correção aplicada.
    pub correcao: String,
    /// Caminho da página da wiki.
    pub pagina: String,
}

impl Padrao {
    /// Linha do índice para este padrão, com os campos saneados.
    pub fn linha(&self) -> String {
        format!(
            "- PROBLEMA: {} | CAUSA: {} | CORREÇÃO: {} | PÁGINA: {}",
            sanear(&self.problema),
            sanear(&self.causa),
            sanear(&self.correcao),
            sanear(&self.pagina)
        )
    }
}

/// Resultado de registrar um padrão no índice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    /// Conteúdo do índice após o registro.
    pub indice: String,
    /// Página do padrão: a antiga, se já existia; a nova, se foi acrescentado.
    pub pagina: String,
    /// Se o padrão já existia e a linha foi atualizada no lugar.
    pub atualizado: bool,
}

/// Lê os padrões de um índice, ignorando linhas que não seguem o formato.
pub fn ler(indice: &str) -> Vec<Padrao> {
    let mut padroes = Vec::new();
    for linha in indice.lines() {
        if let Some(padrao) = analisar_linha(linha) {
            padroes.push(padrao);
        }
    }
    padroes
}

/// Registra um padrão no índice, atualizando a linha no lugar se ele já existir.
pub fn registrar(indice: &str, novo: &Padrao) -> Registro {
    let mut linhas: Vec<String> = indice.lines().map(str::to_string).collect();
    let mut encontrado: Option<usize> = None;
    for (posicao, linha) in linhas.iter().enumerate() {
        if let Some(existente) = analisar_linha(linha) {
            if mesmo_padrao(&existente, novo) {
                encontrado = Some(posicao);
                break;
            }
        }
    }
    if let Some(posicao) = encontrado {
        let antiga = analisar_linha(&linhas[posicao]).unwrap_or_else(|| novo.clone());
        let pagina = antiga.pagina.clone();
        let mut atualizado = novo.clone();
        atualizado.pagina = pagina.clone();
        linhas[posicao] = atualizado.linha();
        return Registro {
            indice: juntar_linhas(&linhas),
            pagina,
            atualizado: true,
        };
    }
    let mut texto = indice.to_string();
    if texto.is_empty() {
        texto = TITULO.to_string();
    } else if !texto.ends_with('\n') {
        texto.push('\n');
    }
    texto.push_str(&novo.linha());
    texto.push('\n');
    Registro {
        indice: texto,
        pagina: novo.pagina.clone(),
        atualizado: false,
    }
}

/// Devolve as páginas dos padrões que mais combinam com a consulta, até `limite`.
pub fn paginas_para(indice: &str, consulta: &str, limite: usize) -> Vec<String> {
    if limite == 0 {
        return Vec::new();
    }
    let termos = palavras_longas(consulta);
    if termos.is_empty() {
        return Vec::new();
    }
    let mut pontuados: Vec<(usize, usize, String)> = Vec::new();
    for (ordem, padrao) in ler(indice).iter().enumerate() {
        let texto = format!("{} {} {}", padrao.problema, padrao.causa, padrao.correcao);
        let presentes = palavras_longas(&texto);
        let acertos = termos.intersection(&presentes).count();
        if acertos >= 1 {
            pontuados.push((ordem, acertos, padrao.pagina.clone()));
        }
    }
    pontuados.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let mut vistos: HashSet<String> = HashSet::new();
    let mut resultado: Vec<String> = Vec::new();
    for (_, _, pagina) in pontuados {
        if vistos.insert(pagina.clone()) {
            resultado.push(pagina);
        }
        if resultado.len() >= limite {
            break;
        }
    }
    resultado
}

fn juntar_linhas(linhas: &[String]) -> String {
    let mut texto = linhas.join("\n");
    if !linhas.is_empty() {
        texto.push('\n');
    }
    texto
}

fn analisar_linha(linha: &str) -> Option<Padrao> {
    let resto = linha.strip_prefix("- PROBLEMA: ")?;
    let mut partes = resto.split(" | ");
    let problema = partes.next()?;
    let causa = partes.next()?.strip_prefix("CAUSA: ")?;
    let correcao = partes.next()?.strip_prefix("CORREÇÃO: ")?;
    let pagina = partes.next()?.strip_prefix("PÁGINA: ")?;
    if partes.next().is_some() {
        return None;
    }
    if problema.is_empty() || causa.is_empty() || correcao.is_empty() || pagina.is_empty() {
        return None;
    }
    Some(Padrao {
        problema: problema.to_string(),
        causa: causa.to_string(),
        correcao: correcao.to_string(),
        pagina: pagina.to_string(),
    })
}

fn mesmo_padrao(a: &Padrao, b: &Padrao) -> bool {
    if normalizar(&a.problema) == normalizar(&b.problema) {
        return true;
    }
    let palavras_a = palavras_longas(&a.problema);
    let palavras_b = palavras_longas(&b.problema);
    if palavras_a.is_empty() || palavras_b.is_empty() {
        return false;
    }
    let intersecao = palavras_a.intersection(&palavras_b).count();
    let uniao = palavras_a.union(&palavras_b).count();
    if uniao == 0 {
        return false;
    }
    intersecao * 5 >= uniao * 4
}

fn normalizar(texto: &str) -> String {
    let mut resultado = String::new();
    let mut espaco_pendente = false;
    for caractere in texto.chars() {
        if caractere.is_alphanumeric() {
            if espaco_pendente && !resultado.is_empty() {
                resultado.push(' ');
            }
            espaco_pendente = false;
            resultado.extend(caractere.to_lowercase());
        } else {
            espaco_pendente = true;
        }
    }
    resultado
}

fn palavras_longas(texto: &str) -> HashSet<String> {
    let mut conjunto = HashSet::new();
    let mut atual = String::new();
    for caractere in texto.chars() {
        if caractere.is_alphanumeric() {
            atual.push(caractere.to_ascii_lowercase());
        } else if !atual.is_empty() {
            if atual.chars().count() >= 3 {
                conjunto.insert(std::mem::take(&mut atual));
            } else {
                atual.clear();
            }
        }
    }
    if atual.chars().count() >= 3 {
        conjunto.insert(atual);
    }
    conjunto
}

fn sanear(texto: &str) -> String {
    let mut resultado = String::new();
    let mut espaco_pendente = false;
    for caractere in texto.chars() {
        if caractere == '\n' || caractere == '\r' || caractere == '|' {
            espaco_pendente = true;
        } else if caractere.is_whitespace() {
            espaco_pendente = true;
        } else {
            if espaco_pendente && !resultado.is_empty() {
                resultado.push(' ');
            }
            espaco_pendente = false;
            resultado.push(caractere);
        }
    }
    let mut cortado: String = resultado.chars().take(MAX_CARACTERES).collect();
    while cortado.ends_with(' ') {
        cortado.pop();
    }
    cortado
}

#[cfg(test)]
mod testes {
    use super::*;

    fn padrao(problema: &str, causa: &str, correcao: &str, pagina: &str) -> Padrao {
        Padrao {
            problema: problema.to_string(),
            causa: causa.to_string(),
            correcao: correcao.to_string(),
            pagina: pagina.to_string(),
        }
    }

    #[test]
    fn linha_formata_com_campos_saneados() {
        let p = padrao(
            "falha | na rede\n",
            " timeout ",
            "aumentar tempo",
            "wiki/p.md",
        );
        assert_eq!(
 p.linha(),
"- PROBLEMA: falha na rede | CAUSA: timeout | CORREÇÃO: aumentar tempo | PÁGINA: wiki/p.md"
);
    }

    #[test]
    fn ler_ignora_linhas_fora_do_formato() {
        let indice = "# Índice de padrões\n\n- PROBLEMA: a | CAUSA: b | CORREÇÃO: c | PÁGINA: wiki/a.md\nnota solta\n- PROBLEMA: sem fim\n";
        let lidos = ler(indice);
        assert_eq!(lidos.len(), 1);
        assert_eq!(lidos[0].pagina, "wiki/a.md");
        assert_eq!(lidos[0].problema, "a");
    }

    #[test]
    fn registrar_em_indice_vazio_adiciona_titulo() {
        let r = registrar("", &padrao("problema", "causa", "correção", "wiki/novo.md"));
        assert!(!r.atualizado);
        assert_eq!(r.pagina, "wiki/novo.md");
        assert!(r.indice.starts_with("# Índice de padrões\n\n"));
        assert!(r.indice.contains(
            "- PROBLEMA: problema | CAUSA: causa | CORREÇÃO: correção | PÁGINA: wiki/novo.md"
        ));
    }

    #[test]
    fn registrar_duas_vezes_mesmo_padrao_deixa_uma_linha() {
        let primeiro = registrar(
            "",
            &padrao("falha de rede", "timeout", "aumentar tempo", "wiki/rede.md"),
        );
        let segundo = registrar(
            &primeiro.indice,
            &padrao(
                "Falha de Rede!",
                "latência alta",
                "usar cache",
                "wiki/outra.md",
            ),
        );
        assert!(segundo.atualizado);
        assert_eq!(segundo.pagina, "wiki/rede.md");
        assert_eq!(ler(&segundo.indice).len(), 1);
        assert_eq!(ler(&segundo.indice)[0].causa, "latência alta");
        assert_eq!(ler(&segundo.indice)[0].correcao, "usar cache");
    }

    #[test]
    fn registrar_por_jaccard_atualiza_no_lugar() {
        let primeiro = registrar(
            "",
            &padrao(
                "falha de rede intermitente durante deploy",
                "timeout",
                "aumentar tempo",
                "wiki/rede.md",
            ),
        );
        let segundo = registrar(
            &primeiro.indice,
            &padrao(
                "falha de rede intermitente grave durante deploy",
                "latência",
                "usar cache",
                "wiki/outra.md",
            ),
        );
        assert!(segundo.atualizado);
        assert_eq!(segundo.pagina, "wiki/rede.md");
        assert_eq!(ler(&segundo.indice).len(), 1);
    }

    #[test]
    fn registrar_diferente_acrescenta_no_fim() {
        let primeiro = registrar(
            "",
            &padrao("falha de rede", "timeout", "aumentar tempo", "wiki/rede.md"),
        );
        let segundo = registrar(
            &primeiro.indice,
            &padrao(
                "disco cheio",
                "logs grandes",
                "limpar logs",
                "wiki/disco.md",
            ),
        );
        assert!(!segundo.atualizado);
        assert_eq!(segundo.pagina, "wiki/disco.md");
        assert_eq!(ler(&segundo.indice).len(), 2);
    }

    #[test]
    fn registrar_preserva_linhas_de_nota() {
        let indice = "# Índice de padrões\n\nnota importante\n";
        let r = registrar(
            indice,
            &padrao("problema", "causa", "correção", "wiki/p.md"),
        );
        assert!(r.indice.contains("nota importante"));
        assert!(r.indice.contains("- PROBLEMA: problema"));
    }

    #[test]
    fn sanear_corta_em_160_caracteres() {
        let longo = "a".repeat(200);
        let p = padrao(&longo, "causa", "correção", "wiki/p.md");
        let linha = p.linha();
        let trecho = linha.split(" | ").next().unwrap_or("");
        let valor = trecho.strip_prefix("- PROBLEMA: ").unwrap_or("");
        assert_eq!(valor.chars().count(), 160);
    }

    #[test]
    fn paginas_para_ordena_por_acertos_e_respeita_limite() {
        let mut indice = String::new();
        let r1 = registrar(
            &indice,
            &padrao("falha de rede", "timeout", "aumentar tempo", "wiki/rede.md"),
        );
        indice = r1.indice;
        let r2 = registrar(
            &indice,
            &padrao(
                "disco cheio",
                "logs grandes",
                "limpar logs",
                "wiki/disco.md",
            ),
        );
        indice = r2.indice;
        let r3 = registrar(
            &indice,
            &padrao(
                "falha de disco",
                "setor danificado",
                "trocar disco",
                "wiki/disco2.md",
            ),
        );
        indice = r3.indice;
        assert_eq!(
            paginas_para(&indice, "falha de rede", 10),
            vec!["wiki/rede.md", "wiki/disco2.md"]
        );
        assert_eq!(
            paginas_para(&indice, "falha de rede", 1),
            vec!["wiki/rede.md"]
        );
    }

    #[test]
    fn paginas_para_sem_palavras_longas_nao_devolve_nada() {
        let r = registrar(
            "",
            &padrao("falha de rede", "timeout", "aumentar tempo", "wiki/rede.md"),
        );
        assert!(paginas_para(&r.indice, "de a", 10).is_empty());
        assert!(paginas_para(&r.indice, "xyz", 10).is_empty());
    }

    #[test]
    fn paginas_para_nao_repete_pagina() {
        let mut indice = String::new();
        let r1 = registrar(
            &indice,
            &padrao("falha de rede", "timeout", "aumentar tempo", "wiki/rede.md"),
        );
        indice = r1.indice;
        let r2 = registrar(
            &indice,
            &padrao(
                "falha de banco",
                "conexão perdida",
                "reabrir pool",
                "wiki/rede.md",
            ),
        );
        indice = r2.indice;
        assert_eq!(paginas_para(&indice, "falha", 10), vec!["wiki/rede.md"]);
    }
}
