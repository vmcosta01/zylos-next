//! Lições da construção do zylos levadas para a fila de PRs (F42 42.17).
//!
//! Vieram da fila de merge manual de dezembro de 2026: lotes de 4 a 6 PRs testados juntos
//! (já em [`crate::fila`]), check cancelado não é falha (já em [`crate::ci`]), quem escreve
//! e quem revisa são modelos diferentes (já em [`crate::revisao`]). Aqui ficam as que faltavam:
//! o registro de progresso compartilhado é editado só pela fila, que junta os fragmentos de
//! cada PR por lote; as demais viram texto para avisos e para quem trabalha nos PRs.

use crate::achados::{self, Achado};
use crate::estado::Estado;
use crate::modelo::ArquivoMudado;
use serde::{Deserialize, Serialize};

/// O registro de progresso que todos os PRs tocariam ao mesmo tempo (conflito garantido).
pub const REGISTRO_COMPARTILHADO: &str = "docs/TRACKRECORD.md";
/// Onde cada PR deixa a sua entrada; a fila junta no registro a cada lote.
pub const PASTA_DE_FRAGMENTOS: &str = "docs/trackrecord.d";

/// As lições, em frases curtas, para avisos e para o pedido do revisor.
pub const LICOES: &[&str] = &[
    "Um push por lote de mudanças, não a cada passo: cada push gasta uma rodada de CI.",
    "Não junte o ramo principal no ramo do PR enquanto ele espera a fila: a fila testa os lotes em cima do principal e só devolve conflito de verdade ao dono.",
    "A entrada de progresso vai em docs/trackrecord.d/<número do PR>.md; o registro inteiro só a fila edita.",
    "Check cancelado é cancelamento da fila de CI, não falha.",
    "Quem escreveu o código não revisa: a revisão é de outro modelo.",
    "Erro 502 ou 524 numa conversa longa com um modelo: abra uma conversa nova com o pedido menor.",
    "Peça a subagentes blocos de edição (antes e depois), não arquivos inteiros.",
];

/// O que o PR faz contra as lições, olhando o diff. Vazio quando está tudo certo.
pub fn conferir(numero: u64, arquivos: &[ArquivoMudado]) -> Vec<String> {
    let mut v = Vec::new();
    if arquivos.iter().any(|a| a.caminho == REGISTRO_COMPARTILHADO) {
        v.push(format!(
            "o PR #{numero} edita {REGISTRO_COMPARTILHADO} direto; a entrada vai em \
             {PASTA_DE_FRAGMENTOS}/{numero}.md e a fila junta no lote"
        ));
    }
    v
}

/// 48.2: um achado da revisão que uma pessoa rejeitou (falso positivo) ou corrigiu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicaoRevisao {
    /// `achados::id` do achado rejeitado.
    pub id: String,
    pub arquivo: Option<String>,
    /// Texto do achado.
    pub texto: String,
    /// O que a pessoa disse.
    pub motivo: String,
    /// Gravidade ou texto corrigido, quando é correção e não rejeição.
    pub correcao: Option<String>,
    /// PR em que o achado foi rejeitado.
    pub numero: u64,
    /// ISO 8601.
    pub quando: String,
}

/// Tira o achado `id` dos abertos do PR `numero` e grava a lição (sem duplicar o mesmo id).
pub fn rejeitar(
    estado: &mut Estado,
    numero: u64,
    id: &str,
    motivo: &str,
    quando: &str,
) -> Result<LicaoRevisao, String> {
    let abertos = estado
        .achados_abertos
        .get_mut(&numero)
        .ok_or_else(|| format!("o PR #{numero} não tem achados abertos"))?;
    let achado = abertos
        .remove(id)
        .ok_or_else(|| format!("o PR #{numero} não tem o achado aberto {id}"))?;
    if abertos.is_empty() {
        estado.achados_abertos.remove(&numero);
    }
    let licao = LicaoRevisao {
        id: id.to_string(),
        arquivo: achado.arquivo,
        texto: achado.texto,
        motivo: motivo.to_string(),
        correcao: None,
        numero,
        quando: quando.to_string(),
    };
    if !estado.licoes_revisao.iter().any(|l| l.id == licao.id) {
        estado.licoes_revisao.push(licao.clone());
    }
    Ok(licao)
}

/// Tira os achados já rejeitados: mesmo id ou, quando a lição não é correção, mesmo texto
/// normalizado em qualquer arquivo (o PR seguinte pode mexer em outro). Devolve quantos saíram.
pub fn filtrar(licoes: &[LicaoRevisao], achados: Vec<Achado>) -> (Vec<Achado>, usize) {
    let antes = achados.len();
    let restam: Vec<Achado> = achados
        .into_iter()
        .filter(|a| !licoes.iter().any(|l| rejeita(l, a)))
        .collect();
    let tirados = antes - restam.len();
    (restam, tirados)
}

fn rejeita(licao: &LicaoRevisao, a: &Achado) -> bool {
    licao.id == achados::id(a)
        || (licao.correcao.is_none()
            && achados::normalizar(&licao.texto) == achados::normalizar(&a.texto))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::achados::Gravidade;
    use crate::modelo::StatusArquivo;

    fn achado(arquivo: &str, texto: &str) -> Achado {
        Achado {
            gravidade: Gravidade::Maior,
            arquivo: Some(arquivo.into()),
            linha: Some(3),
            evidencia: "x.unwrap()".into(),
            texto: texto.into(),
            fontes: vec![],
            rebaixado: false,
        }
    }

    fn estado_com(numero: u64, a: &Achado) -> Estado {
        let mut e = Estado::default();
        e.achados_abertos
            .entry(numero)
            .or_default()
            .insert(achados::id(a), a.clone());
        e
    }

    #[test]
    fn achado_rejeitado_no_pr_10_nao_volta_no_pr_11() {
        let a = achado("src/a.rs", "unwrap em dado de rede");
        let mut e = estado_com(10, &a);
        rejeitar(
            &mut e,
            10,
            &achados::id(&a),
            "é teste",
            "2026-12-14T10:00:00Z",
        )
        .expect("rejeitar");
        assert!(!e.achados_abertos.contains_key(&10));
        let no_11 = vec![
            achado("src/a.rs", "unwrap em dado de rede"),
            achado("src/b.rs", "Unwrap em dado de rede."),
            achado("src/a.rs", "laço sem fim"),
        ];
        let (restam, tirados) = filtrar(&e.licoes_revisao, no_11);
        assert_eq!(tirados, 2);
        assert_eq!(restam, vec![achado("src/a.rs", "laço sem fim")]);
    }

    #[test]
    fn rejeitar_id_inexistente_e_erro() {
        let a = achado("src/a.rs", "x");
        let mut e = estado_com(10, &a);
        assert!(rejeitar(&mut e, 10, "nao-existe", "m", "t").is_err());
        assert!(rejeitar(&mut e, 99, &achados::id(&a), "m", "t").is_err());
        assert!(e.licoes_revisao.is_empty());
    }

    #[test]
    fn rejeitar_duas_vezes_nao_duplica_a_licao() {
        let a = achado("src/a.rs", "x");
        let id = achados::id(&a);
        let mut e = estado_com(10, &a);
        rejeitar(&mut e, 10, &id, "m", "t").expect("primeira");
        e.achados_abertos
            .entry(11)
            .or_default()
            .insert(id.clone(), a.clone());
        rejeitar(&mut e, 11, &id, "m", "t").expect("segunda");
        assert_eq!(e.licoes_revisao.len(), 1);
    }

    #[test]
    fn licao_com_correcao_so_casa_pelo_id() {
        let licao = LicaoRevisao {
            id: "outro".into(),
            arquivo: None,
            texto: "x".into(),
            motivo: "m".into(),
            correcao: Some("detalhe".into()),
            numero: 1,
            quando: "t".into(),
        };
        let (restam, tirados) = filtrar(&[licao], vec![achado("src/a.rs", "x")]);
        assert_eq!((restam.len(), tirados), (1, 0));
    }

    fn arq(c: &str) -> ArquivoMudado {
        ArquivoMudado {
            caminho: c.into(),
            adicionadas: 1,
            removidas: 0,
            status: StatusArquivo::Modificado,
        }
    }

    #[test]
    fn registro_compartilhado_editado_direto_vira_aviso() {
        let v = conferir(207, &[arq("docs/TRACKRECORD.md"), arq("src/a.rs")]);
        assert_eq!(v.len(), 1);
        assert!(v[0].contains("docs/trackrecord.d/207.md"), "{}", v[0]);
        assert!(conferir(207, &[arq("docs/trackrecord.d/207.md")]).is_empty());
    }

    #[test]
    fn licoes_sao_frases_curtas() {
        assert!(LICOES.len() >= 5);
        assert!(LICOES.iter().all(|l| l.len() < 220 && l.ends_with('.')));
    }
}
