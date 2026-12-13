//! F44.10 — Formato fixo do conselho de revisão (amplia a 34.11): revisores com papéis
//! fixos, cada um num modelo diferente do autor; cada parecer traz exatamente 3 mudanças com
//! citação exata do texto revisado, antes/depois e custo, e uma lista do que não fazer.
//! Parecer fora do formato é recusado e pedido de novo, com o motivo.

use std::future::Future;

use serde::{Deserialize, Serialize};

/// Um papel fixo de revisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Papel {
    pub nome: &'static str,
    pub foco: &'static str,
}

/// Os três papéis, sempre os mesmos.
pub const PAPEIS: [Papel; 3] = [
    Papel {
        nome: "correção",
        foco: "o que está errado ou quebra: lógica, casos de borda, erros engolidos",
    },
    Papel {
        nome: "segurança",
        foco: "o que expõe dados, segredos, permissões ou executa algo sem controle",
    },
    Papel {
        nome: "simplicidade",
        foco: "o que sobra, se repete ou complica sem necessidade",
    },
];

/// Exatamente este número de mudanças por parecer.
pub const MUDANCAS: usize = 3;
/// Citação mais curta que isto não identifica o trecho (ex.: "fn", "{").
pub const MIN_CITACAO: usize = 8;
/// Tentativas por papel (a primeira e uma nova com o motivo da recusa).
pub const TENTATIVAS: usize = 2;

/// Uma mudança proposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mudanca {
    pub citacao: String,
    pub antes: String,
    pub depois: String,
    pub custo: String,
}

/// O parecer de um revisor, já conferido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parecer {
    pub papel: String,
    pub modelo: String,
    pub mudancas: Vec<Mudanca>,
    pub nao_fazer: Vec<String>,
}

/// Um modelo para cada papel, nunca o do autor; modelos diferentes entre si quando dá.
pub fn atribuir(modelos: &[String], autor: &str) -> Result<Vec<(Papel, String)>, String> {
    let outros: Vec<&String> = modelos.iter().filter(|m| m.as_str() != autor).collect();
    if outros.is_empty() {
        return Err(format!(
            "nenhum modelo diferente do autor ({autor}) para revisar"
        ));
    }
    Ok(PAPEIS
        .iter()
        .enumerate()
        .map(|(i, p)| (*p, outros[i % outros.len()].clone()))
        .collect())
}

/// O pedido para um papel.
pub fn pedido(papel: &Papel, texto: &str) -> String {
    format!(
        "Você é o revisor de {nome}. Olhe só para {foco}.\n\
         Responda EXATAMENTE neste formato, com {MUDANCAS} mudanças, sem nada antes ou depois:\n\n\
         MUDANÇA 1\nCITAÇÃO: <trecho copiado exatamente do texto abaixo>\nANTES: <o que está lá>\n\
         DEPOIS: <como deve ficar>\nCUSTO: <esforço e risco da mudança>\n\n\
         (o mesmo para MUDANÇA 2 e MUDANÇA 3)\n\n\
         NÃO FAZER:\n- <o que não mudar e por quê>\n\n\
         TEXTO REVISADO:\n{texto}",
        nome = papel.nome,
        foco = papel.foco
    )
}

/// O valor depois de `rotulo:` numa linha do bloco.
fn campo(bloco: &str, rotulo: &str) -> Option<String> {
    bloco
        .lines()
        .find_map(|l| l.trim().strip_prefix(rotulo))
        .map(|v| v.trim().trim_matches('"').trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Lê e confere um parecer; `Err` diz o que está fora do formato.
pub fn ler(resposta: &str, texto: &str, papel: &Papel, modelo: &str) -> Result<Parecer, String> {
    let (corpo, nao) = resposta
        .split_once("NÃO FAZER:")
        .ok_or("falta a seção \"NÃO FAZER:\"")?;
    let nao_fazer: Vec<String> = nao
        .lines()
        .filter_map(|l| l.trim().strip_prefix('-'))
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    if nao_fazer.is_empty() {
        return Err("\"NÃO FAZER:\" precisa de pelo menos um item com \"- \"".into());
    }
    let blocos: Vec<&str> = corpo.split("MUDANÇA ").skip(1).collect();
    if blocos.len() != MUDANCAS {
        return Err(format!(
            "vieram {} mudanças; o formato pede exatamente {MUDANCAS}",
            blocos.len()
        ));
    }
    let mut mudancas = Vec::new();
    for (i, b) in blocos.iter().enumerate() {
        let falta = |r: &str| format!("a mudança {} não tem \"{r}\"", i + 1);
        let m = Mudanca {
            citacao: campo(b, "CITAÇÃO:").ok_or_else(|| falta("CITAÇÃO:"))?,
            antes: campo(b, "ANTES:").ok_or_else(|| falta("ANTES:"))?,
            depois: campo(b, "DEPOIS:").ok_or_else(|| falta("DEPOIS:"))?,
            custo: campo(b, "CUSTO:").ok_or_else(|| falta("CUSTO:"))?,
        };
        if m.citacao.chars().count() < MIN_CITACAO {
            return Err(format!(
                "a citação da mudança {} é curta demais para achar o trecho (mínimo {MIN_CITACAO} caracteres)",
                i + 1
            ));
        }
        if !texto.contains(&m.citacao) {
            return Err(format!(
                "a citação da mudança {} não aparece exatamente no texto: \"{}\"",
                i + 1,
                m.citacao
            ));
        }
        mudancas.push(m);
    }
    Ok(Parecer {
        papel: papel.nome.into(),
        modelo: modelo.into(),
        mudancas,
        nao_fazer,
    })
}

/// Pede um parecer a cada papel (`perguntar(modelo, pedido)`); resposta fora do formato é
/// pedida de novo uma vez, com o motivo. Devolve os pareceres válidos e as recusas finais.
pub async fn revisar<F, Fut>(
    texto: &str,
    modelos: &[String],
    autor: &str,
    mut perguntar: F,
) -> Result<(Vec<Parecer>, Vec<String>), String>
where
    F: FnMut(String, String) -> Fut,
    Fut: Future<Output = Result<String, String>>,
{
    let mut pareceres = Vec::new();
    let mut recusas = Vec::new();
    for (papel, modelo) in atribuir(modelos, autor)? {
        let mut p = pedido(&papel, texto);
        let mut ultimo = String::new();
        for _ in 0..TENTATIVAS {
            match perguntar(modelo.clone(), p.clone()).await {
                Ok(r) => match ler(&r, texto, &papel, &modelo) {
                    Ok(x) => {
                        pareceres.push(x);
                        ultimo.clear();
                        break;
                    }
                    Err(motivo) => {
                        p = format!(
                            "Sua resposta anterior foi recusada: {motivo}. Refaça no formato.\n\n{}",
                            pedido(&papel, texto)
                        );
                        ultimo = motivo;
                    }
                },
                Err(e) => ultimo = e,
            }
        }
        if !ultimo.is_empty() {
            recusas.push(format!("{} ({modelo}): {ultimo}", papel.nome));
        }
    }
    Ok((pareceres, recusas))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXTO: &str =
        "fn somar(a: i32, b: i32) -> i32 {\n    a - b + 0 * 1\n}\nlet chave = \"sk-123\";";

    fn bom() -> String {
        let m = |n: usize, c: &str| {
            format!("MUDANÇA {n}\nCITAÇÃO: {c}\nANTES: {c}\nDEPOIS: outra coisa\nCUSTO: baixo\n\n")
        };
        format!(
            "{}{}{}NÃO FAZER:\n- não mudar a assinatura\n",
            m(1, "a - b + 0 * 1"),
            m(2, "let chave = \"sk-123\";"),
            m(3, "fn somar(a: i32, b: i32)")
        )
    }

    #[test]
    fn parecer_no_formato_passa() {
        let p = ler(&bom(), TEXTO, &PAPEIS[0], "glm").unwrap();
        assert_eq!(p.mudancas.len(), 3);
        assert_eq!(p.nao_fazer, ["não mudar a assinatura"]);
    }

    #[test]
    fn fora_do_formato_e_recusado_com_motivo() {
        let dois = bom().replacen("MUDANÇA 3", "OBS 3", 1);
        assert!(ler(&dois, TEXTO, &PAPEIS[0], "m")
            .unwrap_err()
            .contains("2 mudanças"));
        let inventada = bom().replace("CITAÇÃO: a - b + 0", "CITAÇÃO: a + b + 0");
        let curta = bom().replace("CITAÇÃO: a - b + 0 * 1", "CITAÇÃO: a - b");
        assert!(ler(&curta, TEXTO, &PAPEIS[0], "m")
            .unwrap_err()
            .contains("curta"));
        assert!(ler(&inventada, TEXTO, &PAPEIS[0], "m")
            .unwrap_err()
            .contains("exatamente"));
        let sem_nao = bom().replace("NÃO FAZER:", "FIM:");
        assert!(ler(&sem_nao, TEXTO, &PAPEIS[0], "m").is_err());
        let sem_custo = bom().replacen("CUSTO: baixo", "", 1);
        assert!(ler(&sem_custo, TEXTO, &PAPEIS[0], "m")
            .unwrap_err()
            .contains("CUSTO"));
    }

    #[test]
    fn papeis_nunca_usam_o_modelo_do_autor() {
        let ms = vec!["astra".to_string(), "opus".into(), "glm".into()];
        let a = atribuir(&ms, "astra").unwrap();
        assert_eq!(a.len(), 3);
        assert!(a.iter().all(|(_, m)| m != "astra"));
        assert!(atribuir(&["astra".to_string()], "astra").is_err());
    }

    #[tokio::test]
    async fn resposta_ruim_e_pedida_de_novo_e_a_segunda_vale() {
        let ms = vec!["autor".to_string(), "revisor".into()];
        let mut chamadas = Vec::new();
        let (ps, recusas) = revisar(TEXTO, &ms, "autor", |m, p| {
            chamadas.push((m, p.clone()));
            let r = if p.starts_with("Sua resposta anterior foi recusada") {
                Ok(bom())
            } else {
                Ok("acho que está bom".to_string())
            };
            async move { r }
        })
        .await
        .unwrap();
        assert_eq!(ps.len(), 3, "{recusas:?}");
        assert!(recusas.is_empty());
        assert_eq!(chamadas.len(), 6);
        assert!(chamadas.iter().all(|(m, _)| m == "revisor"));
    }
}
