//! A tabela fixa de prazos de prescrição e decadência do Código Civil (F78.3), com o artigo ao
//! lado de cada um. Texto conferido no Planalto em 24/12/2026. Quem usa é [`crate::prescricao`].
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
    Meses(u32),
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

const fn meses(n: u32) -> Prazo {
    Prazo::Meses(n)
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
 "Juros, dividendos e prestações acessórias pagos em períodos de até um ano",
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
 "Beneficiário ou terceiro no seguro obrigatório de responsabilidade civil",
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
Some((2026, 12, 10)),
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
"Anulação por erro, dolo, fraude contra credores, estado de perigo ou lesão",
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
"da ciência da venda (a lei não diz o começo)",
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
prescricao(
"corretores-e-estipulantes-seguro",
"Remuneração de corretores, agentes, representantes e estipulantes de seguro",
anos(1),
"Lei 15.040/2024, art. 126, I, b",
"da ciência do fato gerador",
Some((2025, 12, 11)),
None,
),
prescricao(
"cosseguradoras-entre-si",
"Cosseguradoras entre si",
anos(1),
"Lei 15.040/2024, art. 126, I, c",
"da ciência do fato gerador",
Some((2025, 12, 11)),
None,
),
prescricao(
"seguradoras-e-resseguradoras",
"Seguradoras, resseguradoras e retrocessionárias entre si",
anos(1),
"Lei 15.040/2024, art. 126, I, d",
"da ciência do fato gerador",
Some((2025, 12, 11)),
None,
),
decadencia(
"anulacao-constituicao-pessoa-juridica",
"Anulação da constituição de pessoa jurídica",
anos(3),
"CC, art. 45, parágrafo único",
"da publicação da inscrição no registro",
None,
None,
),
decadencia(
"anulacao-decisao-pessoa-juridica",
"Anulação de decisão de pessoa jurídica",
anos(3),
"CC, art. 48, parágrafo único",
"da decisão (a lei não diz o começo)",
None,
None,
),
decadencia(
"vicio-redibitorio-movel-ja-na-posse",
"Vício redibitório de móvel, comprador já na posse",
dias(15),
"CC, art. 445, parte final",
"da alienação",
None,
None,
),
decadencia(
"vicio-redibitorio-imovel-ja-na-posse",
"Vício redibitório de imóvel, comprador já na posse",
meses(6),
"CC, art. 445, parte final",
"da alienação",
None,
None,
),
decadencia(
"vicio-oculto-movel",
"Vício oculto de móvel",
dias(30),
"CC, art. 445, § 1º (STJ, REsp 1.095.882/SP)",
"da ciência do vício, que precisa aparecer em até 180 dias da entrega",
None,
None,
),
decadencia(
"vicio-oculto-imovel",
"Vício oculto de imóvel",
anos(1),
"CC, art. 445, § 1º",
"da ciência do vício, que precisa aparecer em até um ano da entrega",
None,
None,
),
decadencia(
"venda-imovel-area-errada",
"Imóvel vendido com área diferente da combinada",
anos(1),
"CC, art. 501",
"do registro do título, ou da imissão na posse que o vendedor atrasou",
None,
None,
),
decadencia(
"preempcao-movel",
"Preempção de móvel, sem prazo combinado",
dias(3),
"CC, art. 516",
"da notificação feita ao vendedor",
None,
None,
),
decadencia(
"preempcao-imovel",
"Preempção de imóvel, sem prazo combinado",
dias(60),
"CC, art. 516",
"da notificação feita ao vendedor",
None,
None,
),
decadencia(
"anulacao-doacao-ao-cumplice",
"Anulação da doação do cônjuge adúltero ao cúmplice",
anos(2),
"CC, art. 550",
"da dissolução da sociedade conjugal",
None,
None,
),
decadencia(
"revogacao-de-doacao",
"Revogação de doação",
anos(1),
"CC, art. 559",
"do conhecimento do fato e de que o autor foi o donatário",
None,
None,
),
decadencia(
"solidez-da-obra",
"Garantia de solidez e segurança da obra",
dias(180),
"CC, art. 618, parágrafo único",
"do aparecimento do defeito, dentro dos cinco anos de garantia",
None,
None,
),
decadencia(
"anulacao-incorporacao-fusao-cisao",
"Anulação de incorporação, fusão ou cisão pelo credor",
dias(90),
"CC, art. 1.122",
"da publicação dos atos",
None,
None,
),
decadencia(
"anulacao-casamento-menor-sem-autorizacao",
"Anulação do casamento de menor em idade núbil sem autorização",
dias(180),
"CC, art. 1.555",
"do fim da incapacidade (o menor), do casamento (os representantes) ou da morte dele (os herdeiros)",
None,
None,
),
decadencia(
"anulacao-casamento-incapaz-de-consentir",
"Anulação do casamento de quem não podia consentir",
dias(180),
"CC, art. 1.560, I",
"da celebração",
None,
None,
),
decadencia(
"anulacao-casamento-autoridade-incompetente",
"Anulação do casamento por autoridade incompetente",
anos(2),
"CC, art. 1.560, II",
"da celebração",
None,
None,
),
decadencia(
"anulacao-casamento-erro-sobre-a-pessoa",
"Anulação do casamento por erro sobre a pessoa",
anos(3),
"CC, art. 1.560, III",
"da celebração",
None,
None,
),
decadencia(
"anulacao-casamento-coacao",
"Anulação do casamento por coação",
anos(4),
"CC, art. 1.560, IV",
"da celebração",
None,
None,
),
decadencia(
"anulacao-casamento-menor-de-16",
"Anulação do casamento de menor de 16 anos",
dias(180),
"CC, art. 1.560, § 1º",
"dos 16 anos (o menor) ou do casamento (os representantes e ascendentes)",
None,
None,
),
decadencia(
"anulacao-casamento-por-procurador",
"Anulação do casamento por procurador sem poder",
dias(180),
"CC, art. 1.560, § 2º",
"do conhecimento da celebração por quem deu a procuração",
None,
None,
),
decadencia(
"ato-sem-autorizacao-do-conjuge",
"Anulação do ato feito sem a autorização do cônjuge",
anos(2),
"CC, art. 1.649",
"do fim da sociedade conjugal",
None,
None,
),
decadencia(
"preferencia-coerdeiro",
"Preferência do coerdeiro",
dias(180),
"CC, art. 1.795",
"da transmissão",
None,
None,
),
decadencia(
"exclusao-de-herdeiro",
"Exclusão de herdeiro ou legatário por indignidade",
anos(4),
"CC, art. 1.815, § 1º",
"da abertura da sucessão",
None,
None,
),
decadencia(
"impugnacao-de-testamento",
"Impugnação da validade do testamento",
anos(5),
"CC, art. 1.859",
"do registro do testamento",
None,
None,
),
decadencia(
"anulacao-disposicao-testamentaria",
"Anulação de disposição do testamento por erro, dolo ou coação",
anos(4),
"CC, art. 1.909, parágrafo único",
"do conhecimento do vício",
None,
None,
),
decadencia(
"prova-da-causa-de-deserdacao",
"Prova da causa da deserdação",
anos(4),
"CC, art. 1.965, parágrafo único",
"da abertura do testamento",
None,
None,
),
decadencia(
"anulacao-de-partilha",
"Anulação de partilha",
anos(1),
"CC, art. 2.027, parágrafo único",
"do fim do inventário (a lei não diz o começo)",
None,
None,
),
];

/// De onde a lei manda contar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comeco {
    /// Da violação do direito: se vale a ciência da vítima, quem decide é o juiz.
    Violacao,
    /// Da ciência, por ordem da própria lei.
    Ciencia,
    /// De um fato que a lei escolheu; a ciência não muda nada.
    Fixo,
}

impl Regra {
    pub fn comeco(&self) -> Comeco {
        if self.conta_de == PADRAO {
            Comeco::Violacao
        } else if self.conta_de.contains("ciência") || self.conta_de.contains("conhecimento") {
            Comeco::Ciencia
        } else {
            Comeco::Fixo
        }
    }
}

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
    fn o_comeco_sai_do_texto_da_lei() -> Result<(), Box<dyn std::error::Error>> {
        for (id, comeco) in [
            ("alugueis", Comeco::Violacao),
            ("segurado-contra-seguradora", Comeco::Ciencia),
            ("revogacao-de-doacao", Comeco::Ciencia),
            ("anulacao-erro-dolo-fraude-lesao", Comeco::Fixo),
            ("administradores-fiscais", Comeco::Fixo),
        ] {
            assert_eq!(regra(id).ok_or(id)?.comeco(), comeco, "{id}");
        }
        Ok(())
    }

    #[test]
    fn id_desconhecido_retorna_none() -> Result<(), Box<dyn std::error::Error>> {
        assert!(regra("nada").is_none());
        Ok(())
    }
}
