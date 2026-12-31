//! Monta a minuta do contrato de prestação de serviços com os campos provados da proposta (F83.7).
//!
//! Nenhum número, prazo, nome ou obrigação entra sem vir de um campo; o que falta fica visível.

use crate::proposta::{valor, Conferidos, CAMPOS};

/// A minuta em .docx e o relatório, já com o que a conferência mecânica achou nela.
pub fn em_word(c: &Conferidos) -> Result<(Vec<u8>, String), String> {
    let bytes = zylos_word::novo::de_texto(&minuta(c))?;
    let mut achados = crate::word::ler(&bytes)?.achados;
    // As lacunas que o programa deixou já estão em "Faltam na proposta".
    achados.retain(|a| !a.contains("\"[FALTA:"));
    let mut texto = relatorio(c);
    if !achados.is_empty() {
        texto.push_str(&format!(
            "\n**Confira na minuta:**\n- {}\n",
            achados.join("\n- ")
        ));
    }
    Ok((bytes, texto))
}

/// O contrato em texto: um parágrafo por linha, cláusulas "1. TÍTULO" e itens "1.1 ...".
pub fn minuta(c: &Conferidos) -> String {
    let mut m = Minuta::nova();
    m.linhas.push("CONTRATO DE PRESTAÇÃO DE SERVIÇOS".into());

    m.clausula("PARTES");
    for (parte, prefixo) in [("Contratante", "contratante"), ("Contratada", "contratada")] {
        m.item(&format!(
            "{parte}: {}, CNPJ ou CPF {}, com endereço em {}.",
            valor(c, prefixo),
            campo(c, &format!("{prefixo}_doc")),
            campo(c, &format!("{prefixo}_end"))
        ));
    }

    m.clausula("OBJETO");
    m.campo(c, "objeto", "A contratada fará");
    m.opcional(c, "fora", "Não fazem parte deste contrato");

    m.clausula("ENTREGAS E ACEITE");
    m.campo(c, "entregas", "Serão entregues");
    m.campo(c, "aceite", "Aceite");

    m.clausula("PREÇO E PAGAMENTO");
    m.campo(c, "preco", "Preço");
    m.campo(c, "pagamento", "Pagamento");
    m.opcional(c, "despesas", "Despesas à parte");
    m.opcional(c, "reajuste", "Reajuste");
    m.opcional(c, "multa", "Atraso");

    m.clausula("PRAZO");
    m.campo(c, "inicio", "Começo");
    m.campo(c, "prazo", "Prazo");

    if c.valores.contains_key("garantia") {
        m.clausula("GARANTIA");
        m.campo(c, "garantia", "Garantia");
    }
    if c.valores.contains_key("dados") {
        m.clausula("DADOS PESSOAIS");
        m.campo(c, "dados", "Tratamento de dados pessoais");
        m.item("As partes seguem a Lei 13.709/2018.");
    }

    m.clausula("ENCERRAMENTO");
    m.campo(c, "rescisao", "Encerramento");
    m.clausula("FORO");
    m.campo(c, "foro", "Foro");
    m.fecho(c);
    m.linhas.join("\n")
}

/// O valor ou a lacuna, sem o ponto final, que a frase põe.
fn campo(c: &Conferidos, id: &str) -> String {
    valor(c, id).trim_end_matches(['.', ';']).to_string()
}

/// O que falta, o que foi recusado e o que a proposta não trata, em Markdown.
pub fn relatorio(c: &Conferidos) -> String {
    let faltam: Vec<&str> = c.faltam.iter().map(|m| m.rotulo).collect();
    let recusados: Vec<&str> = c.recusados.iter().map(String::as_str).collect();
    let a_combinar: Vec<&str> = CAMPOS
        .iter()
        .filter(|m| {
            [
                "reajuste", "multa", "garantia", "aceite", "rescisao", "dados",
            ]
            .contains(&m.id)
                && !c.valores.contains_key(m.id)
        })
        .map(|m| m.rotulo)
        .collect();
    [
        ("Faltam na proposta", faltam),
        ("Não usei", recusados),
        (
            "Conta que não fecha",
            c.contas.iter().map(String::as_str).collect(),
        ),
        ("A proposta não trata de", a_combinar),
    ]
    .into_iter()
    .filter(|(_, itens)| !itens.is_empty())
    .map(|(titulo, itens)| format!("**{titulo}:**\n- {}\n", itens.join("\n- ")))
    .collect::<Vec<_>>()
    .join("\n")
}

/// Numera as cláusulas e os itens, para o número não furar quando uma parte não entra.
struct Minuta {
    linhas: Vec<String>,
    clausula: usize,
    item: usize,
}

impl Minuta {
    fn nova() -> Self {
        Minuta {
            linhas: Vec::new(),
            clausula: 0,
            item: 0,
        }
    }

    fn clausula(&mut self, titulo: &str) {
        self.clausula += 1;
        self.item = 0;
        self.linhas.push(format!("{}. {titulo}", self.clausula));
    }

    fn item(&mut self, texto: &str) {
        self.item += 1;
        self.linhas
            .push(format!("{}.{} {texto}", self.clausula, self.item));
    }

    fn campo(&mut self, c: &Conferidos, id: &str, rotulo: &str) {
        self.item(&format!("{rotulo}: {}.", campo(c, id)));
    }

    fn opcional(&mut self, c: &Conferidos, id: &str, rotulo: &str) {
        if c.valores.contains_key(id) {
            self.campo(c, id, rotulo);
        }
    }

    fn fecho(&mut self, c: &Conferidos) {
        self.linhas.push("[FALTA: local e data]".into());
        for id in ["contratante", "contratada"] {
            self.linhas.push("_".repeat(33));
            self.linhas.push(valor(c, id));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::proposta::{conferir, Campo};

    #[test]
    fn defeito_da_minuta_volta_com_o_numero_da_clausula() {
        let campo = |id: &str, valor: &str| Campo {
            id: id.into(),
            valor: valor.into(),
            trecho: valor.into(),
        };
        let proposta = "Serviço conforme o Anexo II. Preço de R$ 20.000,00 (doze mil reais).";
        let campos = [
            campo("objeto", "Serviço conforme o Anexo II"),
            campo("preco", "R$ 20.000,00 (doze mil reais)"),
        ];
        let (_, relatorio) = em_word(&conferir(proposta, &campos)).unwrap();
        let (_, confira) = relatorio.split_once("**Confira na minuta:**").unwrap();
        assert!(confira.contains("cláusula 4.1"), "{relatorio}");
        assert!(confira.contains("cláusula 2.1: o Anexo II"), "{relatorio}");
        assert!(!confira.contains("FALTA"), "{relatorio}");

        let (_, so_lacunas) = em_word(&conferir("", &[])).unwrap();
        assert!(so_lacunas.contains("Faltam na proposta"), "{so_lacunas}");
        assert!(!so_lacunas.contains("Confira na minuta"), "{so_lacunas}");
    }

    #[test]
    fn parte_que_nao_entra_nao_fura_a_numeracao() {
        let foro = Campo {
            id: "foro".into(),
            valor: "Vitória/ES".into(),
            trecho: "foro de Vitória/ES".into(),
        };
        let texto = minuta(&conferir("Fica o foro de Vitória/ES.", &[foro]));
        let titulos: Vec<&str> = texto
            .lines()
            .filter(|l| {
                l.split_once(". ")
                    .is_some_and(|(n, _)| n.parse::<u8>().is_ok())
            })
            .collect();
        assert_eq!(
            titulos,
            [
                "1. PARTES",
                "2. OBJETO",
                "3. ENTREGAS E ACEITE",
                "4. PREÇO E PAGAMENTO",
                "5. PRAZO",
                "6. ENCERRAMENTO",
                "7. FORO",
            ]
        );
        assert!(texto.contains("7.1 Foro: Vitória/ES."), "{texto}");
        assert!(texto.contains("4.1 Preço: [FALTA: preço]."), "{texto}");
        assert!(!texto.contains("Reajuste"), "{texto}");
    }
}
