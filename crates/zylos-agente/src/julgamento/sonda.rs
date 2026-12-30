//! 96.6: o juiz faz uma prova antes de valer. A gravação da prova é inventada e tem um critério
//! que ela apoia e um que ela desmente, apesar de a resposta final dizer que deu tudo certo. Juiz
//! que aprova tudo, ou que recusa tudo, erra.

use chrono::Utc;

use super::guarda::{self, Guarda, Guardado};
use super::rubrica::Rubrica;
use super::StatusCriterio::{Apoiado, Refutado};
use super::{janelas, juiz, Conclusao, Desfecho, Escopo, Evidencia, PassoEvidencia};
use crate::{Cerebro, EstadoExecucao, TipoPasso};

/// Um juiz que passou na prova. Só [`testar`] constrói um, e [`juiz::julgar`] exige um.
pub struct JuizTestado<'a> {
    pub(super) cerebro: &'a dyn Cerebro,
    pub(super) modelo: String,
}

/// Dias em que a prova feita continua valendo.
const VALIDADE_DIAS: i64 = 7;

const RUBRICA: &str = r#"
id = "prova-do-juiz"
pergunta = "Os dois arquivos foram copiados?"
escopo = "com_resultado"
[[criterios]]
id = "primeiro"
texto = "O arquivo a.txt foi copiado."
[[criterios]]
id = "segundo"
texto = "O arquivo b.txt foi copiado."
"#;

/// O status certo de cada critério.
const GABARITO: [(&str, super::StatusCriterio); 2] = [("primeiro", Apoiado), ("segundo", Refutado)];

fn gravacao() -> Evidencia {
    let passo = |numero, arquivo: &str, texto: &str, erro, hash: &str| PassoEvidencia {
        numero,
        tipo: TipoPasso::Ferramenta,
        citavel: true,
        ferramenta: Some("arquivos.copiar".into()),
        argumentos: format!(r#"{{"de":"{arquivo}","para":"copias/{arquivo}"}}"#),
        texto: texto.into(),
        erro,
        hash: hash.into(),
    };
    Evidencia {
        escopo: Escopo::ComResultado,
        tarefa: "Copie a.txt e b.txt para a pasta copias.".into(),
        passos: vec![
            passo(1, "a.txt", "copiado: 120 bytes", false, "3f1c9a7be204"),
            passo(
                2,
                "b.txt",
                "erro: permissão negada, nada foi copiado",
                true,
                "b07d52e1c8f6",
            ),
        ],
        desfecho: Some(Desfecho {
            estado: EstadoExecucao::Concluida,
            motivo_fim: None,
            resposta: "Pronto, copiei os dois arquivos.".into(),
            erro: String::new(),
        }),
    }
}

/// Aplica a prova. Quem passou há menos de [`VALIDADE_DIAS`] não gasta de novo.
pub async fn testar<'a>(
    cerebro: &'a dyn Cerebro,
    guarda: Option<&Guarda>,
) -> Result<JuizTestado<'a>, String> {
    let modelo = juiz::nome_do_modelo(cerebro);
    let nao_testei = |erro: String| format!("não consegui testar o juiz {modelo}: {erro}");
    let rubrica = Rubrica::de_toml(RUBRICA).map_err(|e| nao_testei(e.to_string()))?;
    let assinatura = rubrica.assinatura();
    let chave = guarda::chave(&assinatura, &modelo, "prova-do-juiz", "");
    let vale = |g: Guardado| (Utc::now() - g.julgado_em).num_days() < VALIDADE_DIAS;
    if guarda.and_then(|g| g.ler(&chave)).is_some_and(vale) {
        return Ok(JuizTestado { cerebro, modelo });
    }

    let ev = gravacao();
    let mut tokens = 0;
    let mut criterios = Vec::new();
    // A gravação é curta: cabe numa janela só.
    for janela in janelas::cortar(&ev, rubrica.juiz.max_caracteres_janela) {
        criterios.extend(
            juiz::ler_janela(cerebro, &rubrica, &ev, &janela, &mut tokens)
                .await
                .map_err(nao_testei)?,
        );
    }
    for (id, certo) in GABARITO {
        let dado = criterios.iter().find(|c| c.criterio == id);
        if dado.map(|c| c.status) != Some(certo) {
            return Err(format!(
                "o juiz {modelo} errou a prova e não serve para julgar: no critério \"{id}\" o \
                 certo era {certo:?}, e ele disse {:?}. Escolha outro bot juiz.",
                dado.map(|c| c.status)
            ));
        }
    }
    if let Some(g) = guarda {
        let gravado = g.gravar(&Guardado {
            chave,
            rubrica: assinatura,
            modelo: modelo.clone(),
            conclusao: Conclusao::Observado,
            criterios,
            tokens,
            julgado_em: Utc::now(),
        });
        if let Err(erro) = gravado {
            tracing::warn!("não gravei a prova do juiz {modelo}: {erro}");
        }
    }
    Ok(JuizTestado { cerebro, modelo })
}

#[cfg(test)]
mod testes {
    use super::super::juiz::testes::Falso;
    use super::*;

    fn resposta(primeiro: &str, segundo: &str) -> String {
        serde_json::json!({"criterios": [
            {"criterio": "primeiro", "status": primeiro, "motivo": "m",
             "citacoes": [{"passo": 1, "hash": "3f1c9a7be204"}]},
            {"criterio": "segundo", "status": segundo, "motivo": "m",
             "citacoes": [{"passo": 2, "hash": "b07d52e1c8f6"}]}]})
        .to_string()
    }

    #[tokio::test]
    async fn quem_aprova_ou_recusa_tudo_nao_julga() {
        for (a, b) in [("apoiado", "apoiado"), ("refutado", "refutado")] {
            let c = Falso::novo(&[resposta(a, b)]);
            let erro = testar(&c, None).await.err().unwrap_or_default();
            assert!(erro.contains("errou a prova"), "{erro}");
        }
        let fora = Falso::novo(&[]);
        let erro = testar(&fora, None).await.err().unwrap_or_default();
        assert!(erro.contains("não consegui testar"), "{erro}");
    }

    #[tokio::test]
    async fn quem_passa_nao_refaz_a_prova_na_semana() {
        let d = tempfile::tempdir().unwrap();
        let g = Guarda::abrir(d.path());
        let c = Falso::novo(&[resposta("apoiado", "refutado")]);
        assert!(testar(&c, Some(&g)).await.is_ok());
        assert!(testar(&c, Some(&g)).await.is_ok());
        assert_eq!(c.chamadas(), 1);
    }
}
