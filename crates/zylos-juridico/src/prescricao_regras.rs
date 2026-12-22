//! A tabela fixa de prazos de prescrição e decadência do Código Civil (F78.3), com o artigo ao
//! lado de cada um. Texto conferido no Planalto em 22/12/2026. Quem usa é [`crate::prescricao`].
//!
//! `desde` e `ate` marcam o que não valeu o tempo todo: o seguro saiu do Código para a Lei
//! 15.040/2024, e o § 6º do art. 206 é de dezembro de 2026.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Especie {
    Prescricao,
    Decadencia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Prazo {
    Anos(u32),
    Dias(u32),
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Regra {
    pub id: &'static str,
    pub nome: &'static str,
    pub especie: Especie,
    pub prazo: Prazo,
    pub artigo: &'static str,
    pub conta_de: &'static str,
    pub desde: Option<(i32, u32, u32)>,
    pub ate: Option<(i32, u32, u32)>,
}

const PADRAO: &str = "da violação do direito (CC, art. 189)";

#[allow(clippy::too_many_arguments, reason = "é só o construtor da tabela")]
const fn montar(
    id: &'static str,
    nome: &'static str,
    especie: Especie,
    prazo: Prazo,
    artigo: &'static str,
    conta_de: &'static str,
    desde: Option<(i32, u32, u32)>,
    ate: Option<(i32, u32, u32)>,
) -> Regra {
    Regra {
        id,
        nome,
        especie,
        prazo,
        artigo,
        conta_de,
        desde,
        ate,
    }
}

const fn anos(n: u32) -> Prazo {
    Prazo::Anos(n)
}

const fn dias(n: u32) -> Prazo {
    Prazo::Dias(n)
}

const fn prescricao(
    id: &'static str,
    nome: &'static str,
    prazo: Prazo,
    artigo: &'static str,
    conta_de: &'static str,
    desde: Option<(i32, u32, u32)>,
    ate: Option<(i32, u32, u32)>,
) -> Regra {
    montar(
        id,
        nome,
        Especie::Prescricao,
        prazo,
        artigo,
        conta_de,
        desde,
        ate,
    )
}

const fn decadencia(
    id: &'static str,
    nome: &'static str,
    prazo: Prazo,
    artigo: &'static str,
    conta_de: &'static str,
    desde: Option<(i32, u32, u32)>,
    ate: Option<(i32, u32, u32)>,
) -> Regra {
    montar(
        id,
        nome,
        Especie::Decadencia,
        prazo,
        artigo,
        conta_de,
        desde,
        ate,
    )
}

const REGRAS: &[Regra] = &[
prescricao(
 "geral",
 "Prescrição geral de dez anos",
 anos(10),
 "CC, art. 205",
 PADRAO,
 None,
None,
),
prescricao(
"responsabilidade-contratual",
"Responsabilidade contratual",
 anos(10),
 "CC, art. 205 (STJ, EREsp 1.281.594/SP)",
PADRAO,
None,
None,
),
prescricao(
"hospedagem-alimentos",
"Hospedagem e alimentos",
 anos(1),
"CC, art. 206, § 1º, I",
 PADRAO,
None,
None,
),
prescricao(
"emolumentos-custas-peritos",
 "Emolumentos, custas e honorários de peritos",
 anos(1),
 "CC, art. 206, § 1º, III",
PADRAO,
None,
None,
),
prescricao(
 "avaliacao-bens-sa",
 "Avaliação de bens de sociedade anônima",
 anos(1),
"CC, art. 206, § 1º, IV",
"da publicação da ata da assembleia que aprovar o laudo",
 None,
None,
),
prescricao(
"credores-contra-liquidantes",
"Credores contra liquidantes",
 anos(1),
 "CC, art. 206, § 1º, V",
"da publicação da ata de encerramento da liquidação",
 None,
None,
),
prescricao(
 "segurado-antigo",
 "Segurado contra seguradora (redação anterior)",
 anos(1),
"CC, art. 206, § 1º, II",
"da ciência do fato gerador ou, na responsabilidade civil, da citação",
 None,
Some((2025, 12, 10)),
),
prescricao(
"alimentos",
"Alimentos",
anos(2),
 "CC, art. 206, § 2º",
"do vencimento de cada prestação",
None,
None,
),
prescricao(
"alugueis",
"Aluguéis",
 anos(3),
 "CC, art. 206, § 3º, I",
PADRAO,
None,
None,
),
prescricao(
"rendas",
"Rendas",
 anos(3),
"CC, art. 206, § 3º, II",
PADRAO,
 None,
None,
),
prescricao(
  "juros-dividendos",
 "Juros e dividendos",
 anos(3),
"CC, art. 206, § 3º, III",
PADRAO,
None,
None,
),
prescricao(
  "enriquecimento-sem-causa",
 "Enriquecimento sem causa",
 anos(3),
 "CC, art. 206, § 3º, IV",
PADRAO,
None,
None,
),
 prescricao(
"reparacao-civil-extracontratual",
"Reparação civil extracontratual",
anos(3),
"CC, art. 206, § 3º, V",
PADRAO,
None,
None,
),
 prescricao(
 "lucros-de-ma-fe",
 "Lucros de má-fé",
 anos(3),
"CC, art. 206, § 3º, VI",
"da deliberação da distribuição",
None,
None,
),
prescricao(
 "fundadores-sa",
"Fundadores de sociedade anônima",
 anos(3),
"CC, art. 206, § 3º, VII, a",
"da publicação dos atos constitutivos",
None,
None,
),
prescricao(
 "administradores-fiscais",
"Administradores e fiscais de sociedade anônima",
anos(3),
 "CC, art. 206, § 3º, VII, b",
 "da apresentação do balanço aos sócios, ou da reunião ou assembleia que deva conhecer a violação",
None,
None,
),
prescricao(
"liquidantes",
"Liquidantes de sociedade anônima",
 anos(3),
"CC, art. 206, § 3º, VII, c",
"da primeira assembleia semestral posterior à violação",
None,
None,
),
prescricao(
"titulo-de-credito",
"Título de crédito",
 anos(3),
"CC, art. 206, § 3º, VIII",
 "do vencimento, ressalvada lei especial",
None,
  None,
),
prescricao(
"seguro-obrigatorio",
 "Seguro obrigatório",
 anos(3),
 "CC, art. 206, § 3º, IX",
PADRAO,
None,
None,
),
prescricao(
"tutela",
"Tutela",
anos(4),
"CC, art. 206, § 4º",
"da aprovação das contas",
None,
None,
),
prescricao(
"divida-liquida-instrumento",
"Dívida líquida constante de instrumento",
anos(5),
"CC, art. 206, § 5º, I",
PADRAO,
None,
None,
),
prescricao(
"honorarios-profissionais",
"Honorários de profissionais",
anos(5),
"CC, art. 206, § 5º, II",
"da conclusão dos serviços ou da cessação do contrato ou mandato",
None,
None,
),
prescricao(
"despesas-do-vencedor",
"Despesas do vencedor",
anos(5),
"CC, art. 206, § 5º, III",
PADRAO,
None,
None,
),
prescricao(
"abuso-sexual-crianca-adolescente",
"Abuso sexual de criança ou adolescente",
anos(20),
"CC, art. 206, § 6º",
"da data em que a vítima completar 18 anos",
Some((2026, 12, 9)),
None,
),
prescricao(
"seguradora-contra-segurado",
"Seguradora contra segurado",
anos(1),
"Lei 15.040/2024, art. 126, I, a",
"da ciência do fato gerador",
Some((2025, 12, 11)),
None,
),
prescricao(
"segurado-contra-seguradora",
"Segurado contra seguradora",
anos(1),
"Lei 15.040/2024, art. 126, II",
"da ciência da recepção da recusa expressa e motivada",
Some((2025, 12, 11)),
None,
),
prescricao(
"beneficiario-ou-terceiro-contra-seguradora",
"Beneficiário ou terceiro contra seguradora",
anos(3),
"Lei 15.040/2024, art. 126, III",
"da ciência do fato gerador",
Some((2025, 12, 11)),
None,
),
decadencia(
"anulacao-coacao",
"Anulação por coação",
anos(4),
"CC, art. 178, I",
"de quando a coação cessar",
None,
None,
),
decadencia(
"anulacao-erro-dolo-fraude-lesao",
"Anulação por erro, dolo, fraude ou lesão",
anos(4),
"CC, art. 178, II",
"do dia em que se realizou o negócio",
None,
None,
),
decadencia(
"anulacao-incapaz",
"Anulação por incapacidade",
anos(4),
"CC, art. 178, III",
"de quando cessar a incapacidade",
None,
None,
),
decadencia(
"anulacao-sem-prazo-na-lei",
"Anulação sem prazo na lei",
anos(2),
"CC, art. 179",
"da conclusão do ato",
None,
None,
),
decadencia(
"representante-em-conflito",
"Representante em conflito de interesses",
dias(180),
"CC, art. 119, parágrafo único",
"da conclusão do negócio ou da cessação da incapacidade",
None,
None,
),
decadencia(
"vicio-redibitorio-movel",
"Vício redibitório de móvel",
dias(30),
"CC, art. 445",
"da entrega efetiva",
None,
None,
),
decadencia(
"vicio-redibitorio-imovel",
"Vício redibitório de imóvel",
anos(1),
"CC, art. 445",
"da entrega efetiva",
None,
None,
),
decadencia(
"retrovenda",
"Retrovenda",
anos(3),
"CC, art. 505",
"da compra e venda",
None,
None,
),
decadencia(
"preferencia-condomino",
"Preferência do condômino",
dias(180),
"CC, art. 504",
"da ciência da venda",
None,
None,
),
decadencia(
"transporte-informacao-inexata",
"Transporte com informação inexata",
dias(120),
"CC, art. 745",
"do ato",
None,
None,
),
];

pub fn regras() -> &'static [Regra] {
    REGRAS
}

pub fn regra(id: &str) -> Option<&'static Regra> {
    REGRAS.iter().find(|r| r.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_unicos_e_campos_preenchidos() -> Result<(), Box<dyn std::error::Error>> {
        let mut vistos: Vec<&str> = Vec::new();
        for r in regras() {
            assert!(!r.id.is_empty(), "id vazio");
            assert!(!r.nome.is_empty(), "nome vazio em {}", r.id);
            assert!(!r.artigo.is_empty(), "artigo vazio em {}", r.id);
            assert!(!r.conta_de.is_empty(), "conta_de vazio em {}", r.id);
            assert!(!vistos.contains(&r.id), "id duplicado: {}", r.id);
            vistos.push(r.id);
        }
        Ok(())
    }

    #[test]
    fn alugueis_tem_tres_anos() -> Result<(), Box<dyn std::error::Error>> {
        let r = regra("alugueis").ok_or("alugueis não encontrado")?;
        assert_eq!(r.prazo, Prazo::Anos(3));
        assert_eq!(r.artigo, "CC, art. 206, § 3º, I");
        Ok(())
    }

    #[test]
    fn id_desconhecido_retorna_none() -> Result<(), Box<dyn std::error::Error>> {
        assert!(regra("nada").is_none());
        Ok(())
    }
}
