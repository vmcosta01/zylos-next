use crate::pasta_protocolo::{Arquivo, Protocolo};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Passo {
    pub ordem: u32,
    pub campo: String,
    pub valor: String,
    pub copiar: bool,
    pub arquivo: Option<String>,
    pub nota: Option<String>,
}

fn passo(
    ordem: u32,
    campo: &str,
    valor: String,
    copiar: bool,
    arquivo: Option<String>,
    nota: Option<String>,
) -> Passo {
    Passo {
        ordem,
        campo: campo.to_string(),
        valor,
        copiar,
        arquivo,
        nota,
    }
}

fn nota_grau(grau: u8) -> String {
    if grau == 1 {
        "PJe do 1º grau".to_string()
    } else {
        "PJe do 2º grau".to_string()
    }
}

pub(crate) fn descricao_parte(descricao: &str, indice: usize, total: usize) -> String {
    if total <= 1 {
        descricao.to_string()
    } else {
        format!("{} (parte {} de {})", descricao, indice + 1, total)
    }
}

fn passos_arquivo(passos: &mut Vec<Passo>, arquivo: &Arquivo) {
    let total = arquivo.partes.len();
    for (indice, parte) in arquivo.partes.iter().enumerate() {
        passos.push(passo(
            passos.len() as u32 + 1,
            "Tipo de documento",
            arquivo.tipo_documento.clone(),
            true,
            None,
            None,
        ));
        passos.push(passo(
            passos.len() as u32 + 1,
            "Descrição",
            descricao_parte(&arquivo.descricao, indice, total),
            true,
            None,
            None,
        ));
        passos.push(passo(
            passos.len() as u32 + 1,
            "Arquivo",
            parte.nome.clone(),
            false,
            Some(parte.nome.clone()),
            None,
        ));
    }
}

pub fn roteiro(p: &Protocolo) -> Vec<Passo> {
    let mut passos: Vec<Passo> = Vec::new();
    passos.push(passo(
        1,
        "Número do processo",
        p.dados.numero.clone(),
        true,
        None,
        Some(nota_grau(p.dados.grau)),
    ));
    if let Some(peticao) = p.peticao() {
        passos_arquivo(&mut passos, peticao);
    }
    for anexo in p.anexos() {
        passos_arquivo(&mut passos, anexo);
    }
    passos.push(passo(
        passos.len() as u32 + 1,
        "Resposta a intimação",
        String::new(),
        false,
        None,
        Some("Se o PJe perguntar se esta petição responde a uma intimação, a escolha é sua: responder pode encerrar o prazo aberto.".to_string()),
    ));
    passos.push(passo(
        passos.len() as u32 + 1,
        "Assinar e enviar",
        String::new(),
        false,
        None,
        Some(
            "Você confere, assina e envia. Depois baixe o recibo e entregue ao zylos.".to_string(),
        ),
    ));
    passos
}

fn esperado(p: &Protocolo) -> Vec<(String, String, String)> {
    let mut esperado: Vec<(String, String, String)> = Vec::new();
    if let Some(peticao) = p.peticao() {
        for (indice, parte) in peticao.partes.iter().enumerate() {
            esperado.push((
                peticao.tipo_documento.clone(),
                descricao_parte(&peticao.descricao, indice, peticao.partes.len()),
                parte.nome.clone(),
            ));
        }
    }
    for anexo in p.anexos() {
        for (indice, parte) in anexo.partes.iter().enumerate() {
            esperado.push((
                anexo.tipo_documento.clone(),
                descricao_parte(&anexo.descricao, indice, anexo.partes.len()),
                parte.nome.clone(),
            ));
        }
    }
    esperado
}

pub fn conferir(passos: &[Passo], p: &Protocolo) -> Vec<String> {
    let mut problemas: Vec<String> = Vec::new();
    let mut numero_ok = false;
    for passo in passos {
        if passo.campo == "Número do processo" {
            if passo.valor == p.dados.numero {
                numero_ok = true;
            } else {
                problemas.push(format!(
                    "número do processo: esperado {}, encontrado {}",
                    p.dados.numero, passo.valor
                ));
            }
        }
    }
    if !numero_ok
        && !passos
            .iter()
            .any(|passo| passo.campo == "Número do processo")
    {
        problemas.push("número do processo ausente".to_string());
    }
    let esperado = esperado(p);
    let mut vistos: Vec<(String, String, String)> = Vec::new();
    for (indice, passo) in passos.iter().enumerate() {
        if let Some(nome) = &passo.arquivo {
            let tipo = passos
                .get(indice.wrapping_sub(2))
                .filter(|anterior| anterior.campo == "Tipo de documento")
                .map(|anterior| anterior.valor.clone())
                .unwrap_or_default();
            let descricao = passos
                .get(indice.wrapping_sub(1))
                .filter(|anterior| anterior.campo == "Descrição")
                .map(|anterior| anterior.valor.clone())
                .unwrap_or_default();
            vistos.push((tipo, descricao, nome.clone()));
        }
    }
    if vistos.len() < esperado.len() {
        problemas.push(format!(
            "faltam {} arquivo(s)",
            esperado.len() - vistos.len()
        ));
    } else if vistos.len() > esperado.len() {
        problemas.push(format!(
            "sobram {} arquivo(s)",
            vistos.len() - esperado.len()
        ));
    }
    for (indice, (tipo, descricao, nome)) in esperado.iter().enumerate() {
        match vistos.get(indice) {
            None => {
                problemas.push(format!("arquivo ausente: {}", nome));
            }
            Some((tipo_visto, descricao_vista, nome_visto)) => {
                if nome_visto != nome {
                    problemas.push(format!(
                        "ordem trocada: esperado {}, encontrado {}",
                        nome, nome_visto
                    ));
                } else if tipo_visto != tipo {
                    problemas.push(format!(
                        "tipo trocado em {}: esperado {}, encontrado {}",
                        nome, tipo, tipo_visto
                    ));
                } else if descricao_vista != descricao {
                    problemas.push(format!(
                        "descrição trocada em {}: esperado {}, encontrado {}",
                        nome, descricao, descricao_vista
                    ));
                }
            }
        }
    }
    for (indice, (_, _, nome)) in vistos.iter().enumerate() {
        if indice >= esperado.len() {
            problemas.push(format!("arquivo a mais: {}", nome));
        }
    }
    problemas
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::pasta_protocolo::Especie;
    use crate::pasta_protocolo::{Dados, Papel, Parte, Protocolo, Situacao};
    use chrono::NaiveDate;

    fn parte(nome: &str) -> Parte {
        Parte {
            nome: nome.to_string(),
            sha256: "abc".to_string(),
            bytes: 10,
            paginas: Some((1, 1)),
        }
    }

    fn arquivo(id: u32, papel: Papel, tipo: &str, descricao: &str, nomes: &[&str]) -> Arquivo {
        Arquivo {
            id,
            papel,
            especie: Especie::Pdf,
            tipo_documento: tipo.to_string(),
            descricao: descricao.to_string(),
            nome_original: "original.pdf".to_string(),
            sha256: "abc".to_string(),
            bytes: 10,
            extensao: "pdf".to_string(),
            texto: Vec::new(),
            partes: nomes.iter().map(|nome| parte(nome)).collect(),
            avisos: Vec::new(),
        }
    }

    fn protocolo(arquivos: Vec<Arquivo>) -> Protocolo {
        Protocolo {
            versao: 1,
            id: "p1".to_string(),
            dados: Dados {
                numero: "0001234-56.2024.8.08.0001".to_string(),
                grau: 1,
                representado: "Maria Silva".to_string(),
                partes: vec!["João Santos".to_string()],
                prazo: Some(NaiveDate::from_ymd_opt(2026, 6, 30).unwrap()),
                sem_prazo: false,
                procuracao_nos_autos: true,
                gratuidade: false,
            },
            arquivos,
            conferido: None,
            situacao: Situacao::Preparando,
            recibo: None,
            historico: Vec::new(),
        }
    }

    fn simples() -> Protocolo {
        protocolo(vec![
            arquivo(
                1,
                Papel::Peticao,
                "Petição inicial",
                "Petição inicial",
                &["peticao.pdf"],
            ),
            arquivo(2, Papel::Anexo, "Documento", "RG", &["rg.pdf"]),
            arquivo(
                3,
                Papel::Anexo,
                "Documento",
                "Comprovante de residência",
                &["comprovante.pdf"],
            ),
        ])
    }

    #[test]
    fn peticao_simples_com_dois_anexos() {
        let p = simples();
        let passos = roteiro(&p);
        assert_eq!(passos.len(), 12);
        assert_eq!(passos[0].campo, "Número do processo");
        assert_eq!(passos[0].valor, "0001234-56.2024.8.08.0001");
        assert!(passos[0].copiar);
        assert_eq!(passos[0].nota.as_deref(), Some("PJe do 1º grau"));
        assert_eq!(passos[1].campo, "Tipo de documento");
        assert_eq!(passos[1].valor, "Petição inicial");
        assert_eq!(passos[2].campo, "Descrição");
        assert_eq!(passos[2].valor, "Petição inicial");
        assert_eq!(passos[3].campo, "Arquivo");
        assert_eq!(passos[3].arquivo.as_deref(), Some("peticao.pdf"));
        assert_eq!(passos[4].campo, "Tipo de documento");
        assert_eq!(passos[4].valor, "Documento");
        assert_eq!(passos[5].campo, "Descrição");
        assert_eq!(passos[5].valor, "RG");
        assert_eq!(passos[6].arquivo.as_deref(), Some("rg.pdf"));
        assert_eq!(passos[7].campo, "Tipo de documento");
        assert_eq!(passos[8].campo, "Descrição");
        assert_eq!(passos[8].valor, "Comprovante de residência");
        assert_eq!(passos[9].arquivo.as_deref(), Some("comprovante.pdf"));
        assert_eq!(passos[10].campo, "Resposta a intimação");
        assert!(!passos[10].copiar);
        assert_eq!(passos[10].nota.as_deref(), Some("Se o PJe perguntar se esta petição responde a uma intimação, a escolha é sua: responder pode encerrar o prazo aberto."));
        assert_eq!(passos[11].campo, "Assinar e enviar");
        assert_eq!(
            passos[11].nota.as_deref(),
            Some("Você confere, assina e envia. Depois baixe o recibo e entregue ao zylos.")
        );
        for (indice, passo) in passos.iter().enumerate() {
            assert_eq!(passo.ordem, indice as u32 + 1);
        }
    }

    #[test]
    fn peticao_e_anexo_divididos_em_tres() {
        let p = protocolo(vec![
            arquivo(
                1,
                Papel::Peticao,
                "Petição inicial",
                "Petição inicial",
                &["peticao-1.pdf", "peticao-2.pdf", "peticao-3.pdf"],
            ),
            arquivo(
                2,
                Papel::Anexo,
                "Documento",
                "Contrato",
                &["contrato-1.pdf", "contrato-2.pdf", "contrato-3.pdf"],
            ),
        ]);
        let passos = roteiro(&p);
        assert_eq!(passos.len(), 21);
        assert_eq!(passos[2].valor, "Petição inicial (parte 1 de 3)");
        assert_eq!(passos[3].arquivo.as_deref(), Some("peticao-1.pdf"));
        assert_eq!(passos[4].campo, "Tipo de documento");
        assert_eq!(passos[5].valor, "Petição inicial (parte 2 de 3)");
        assert_eq!(passos[6].arquivo.as_deref(), Some("peticao-2.pdf"));
        assert_eq!(passos[7].campo, "Tipo de documento");
        assert_eq!(passos[8].valor, "Petição inicial (parte 3 de 3)");
        assert_eq!(passos[9].arquivo.as_deref(), Some("peticao-3.pdf"));
        assert_eq!(passos[10].campo, "Tipo de documento");
        assert_eq!(passos[11].valor, "Contrato (parte 1 de 3)");
        assert_eq!(passos[12].arquivo.as_deref(), Some("contrato-1.pdf"));
        assert_eq!(passos[13].campo, "Tipo de documento");
        assert_eq!(passos[14].valor, "Contrato (parte 2 de 3)");
        assert_eq!(passos[15].arquivo.as_deref(), Some("contrato-2.pdf"));
        assert_eq!(passos[16].campo, "Tipo de documento");
        assert_eq!(passos[17].valor, "Contrato (parte 3 de 3)");
        assert_eq!(passos[18].arquivo.as_deref(), Some("contrato-3.pdf"));
        assert_eq!(passos[19].campo, "Resposta a intimação");
        assert_eq!(passos[20].campo, "Assinar e enviar");
        assert!(conferir(&passos, &p).is_empty());
    }

    #[test]
    fn conferir_vazio_no_roteiro_gerado() {
        let p = simples();
        assert!(conferir(&roteiro(&p), &p).is_empty());
    }

    #[test]
    fn conferir_pega_troca_de_ordem() {
        let p = simples();
        let mut passos = roteiro(&p);
        passos.swap(6, 9);
        assert!(!conferir(&passos, &p).is_empty());
    }

    #[test]
    fn conferir_pega_arquivo_faltando() {
        let p = simples();
        let mut passos = roteiro(&p);
        passos.remove(9);
        assert!(!conferir(&passos, &p).is_empty());
    }

    #[test]
    fn conferir_pega_arquivo_a_mais() {
        let p = simples();
        let mut passos = roteiro(&p);
        passos.insert(
            10,
            passo(
                11,
                "Arquivo",
                "extra.pdf".to_string(),
                false,
                Some("extra.pdf".to_string()),
                None,
            ),
        );
        assert!(!conferir(&passos, &p).is_empty());
    }

    #[test]
    fn conferir_pega_descricao_trocada() {
        let p = simples();
        let mut passos = roteiro(&p);
        passos[5].valor = "Outra descrição".to_string();
        assert!(!conferir(&passos, &p).is_empty());
    }

    #[test]
    fn conferir_pega_numero_trocado() {
        let p = simples();
        let mut passos = roteiro(&p);
        passos[0].valor = "0009999-99.2024.8.08.0001".to_string();
        assert!(!conferir(&passos, &p).is_empty());
    }
}
