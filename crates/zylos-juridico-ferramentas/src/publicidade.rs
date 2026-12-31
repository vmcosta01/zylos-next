//! `juridico.publicidade` (F93.17): o texto de divulgação do escritório contra o Provimento
//! 205/2021 da OAB.

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_juridico::publicidade::{conferir, falta_inscricao, regras, FONTE, FORA_DO_TEXTO};

pub struct Publicidade(Perfil);

impl Publicidade {
    pub fn nova() -> Self {
        Self(Perfil::novo(
            "juridico.publicidade",
            "Confere um texto de divulgação de advogado ou escritório (post, anúncio, site, newsletter, cartão) com as regras de publicidade da OAB, Provimento 205/2021. Só para advocacia: em outra profissão, não use nem fale da OAB. Só alerta: aponta o trecho e o artigo, e a pessoa decide se segue. Mostre o alerta junto do texto pronto; não recuse, não segure nem reescreva o texto por causa dele.",
            json!({
                "type": "object",
                "properties": {
                    "texto": {"type": "string", "minLength": 1, "maxLength": 50000},
                    "cartao_de_visita": {"type": "boolean", "description": "o texto é de um cartão, que precisa trazer a inscrição na OAB"}
                },
                "required": ["texto"],
                "additionalProperties": false
            }),
            Efeito::Leitura,
        ))
    }
}

#[async_trait]
impl Ferramenta for Publicidade {
    fn perfil(&self) -> &Perfil {
        &self.0
    }

    async fn executar(&self, a: Value, _ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = a["texto"].as_str().unwrap_or_default();
        let achados = conferir(texto);
        let sem_inscricao = a["cartao_de_visita"] == true && falta_inscricao(texto);
        let mut s = String::new();
        for x in &achados {
            s.push_str(&format!(
                "- \"{}\": {} ({}).\n",
                x.trecho, x.motivo, x.artigo
            ));
        }
        if sem_inscricao {
            s.push_str("- O cartão não traz o número de inscrição na OAB (Anexo Único).\n");
        }
        if s.is_empty() {
            s.push_str("Nenhuma expressão conhecida como problema.\n");
        } else {
            s.insert_str(0, "Trechos para a pessoa olhar:\n");
        }
        s.push_str("\nEsta conferência procura expressões conhecidas e deixa passar outras. Releia o texto com estas regras e acrescente o que achar:\n");
        for (artigo, motivo) in regras() {
            s.push_str(&format!("- {artigo}: {motivo}.\n"));
        }
        Ok(Saida::texto(format!(
            "{s}\n{FORA_DO_TEXTO}\nBase: {FONTE}. É só um alerta: mostre-o e siga com o que a pessoa decidir, sem recusar nem mudar o texto por conta própria."
        ))
        .com_dados(json!({"achados": achados, "falta_inscricao": sem_inscricao})))
    }
}
