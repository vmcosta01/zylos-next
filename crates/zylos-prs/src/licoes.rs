//! Lições da construção do zylos levadas para a fila de PRs (F42 42.17).
//!
//! Vieram da fila de merge manual de dezembro de 2026: lotes de 4 a 6 PRs testados juntos
//! (já em [`crate::fila`]), check cancelado não é falha (já em [`crate::ci`]), quem escreve
//! e quem revisa são modelos diferentes (já em [`crate::revisao`]). Aqui ficam as que faltavam:
//! o registro de progresso compartilhado é editado só pela fila, que junta os fragmentos de
//! cada PR por lote; as demais viram texto para avisos e para quem trabalha nos PRs.

use crate::achados::{self, Achado};
use crate::estado::Estado;
use crate::instrucoes::{self, ArquivoInstrucoes, InstrucaoPasta};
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

/// Lições dos últimos 7 dias contados de `agora` (pelo prefixo `AAAA-MM-DD`); data inválida fica
/// de fora.
pub fn da_semana<'a>(licoes: &'a [LicaoRevisao], agora: &str) -> Vec<&'a LicaoRevisao> {
    let Some(hoje) = dia_juliano(agora) else {
        return Vec::new();
    };
    licoes
        .iter()
        .filter(|l| dia_juliano(&l.quando).is_some_and(|d| d <= hoje && hoje - d < 7))
        .collect()
}

/// Dias desde uma data fixa, a partir do prefixo `AAAA-MM-DD` (calendário gregoriano).
fn dia_juliano(iso: &str) -> Option<i64> {
    let data = iso.get(..10)?;
    let mut partes = data.split('-');
    let ano: i64 = partes.next()?.parse().ok()?;
    let mes: i64 = partes.next()?.parse().ok()?;
    let dia: i64 = partes.next()?.parse().ok()?;
    let bissexto = ano % 4 == 0 && (ano % 100 != 0 || ano % 400 == 0);
    let dias_no_mes = match mes {
        2 if bissexto => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if !(1..=12).contains(&mes) || !(1..=dias_no_mes).contains(&dia) {
        return None;
    }
    // Algoritmo "days from civil" (Howard Hinnant).
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = a.div_euclid(400);
    let ano_da_era = a - era * 400;
    let mes_desde_marco = (mes + 9) % 12;
    let dia_do_ano = (153 * mes_desde_marco + 2) / 5 + dia - 1;
    let dia_da_era = ano_da_era * 365 + ano_da_era / 4 - ano_da_era / 100 + dia_do_ano;
    Some(era * 146_097 + dia_da_era)
}

/// Agrupa as lições por pasta do arquivo (`crates/x/src/a.rs` → `crates/x/**`; sem arquivo ou na
/// raiz → `**`), uma frase por lição, sem repetidas.
pub fn em_instrucoes(licoes: &[&LicaoRevisao]) -> Vec<InstrucaoPasta> {
    let mut grupos: Vec<(String, Vec<String>)> = Vec::new();
    for l in licoes {
        let glob = glob_da_pasta(l.arquivo.as_deref());
        let frase = match &l.correcao {
            Some(c) => format!("Aponte assim: {c}"),
            None => format!("Não aponte: {} — motivo: {}.", l.texto, l.motivo),
        };
        let pos = match grupos.iter().position(|(g, _)| *g == glob) {
            Some(p) => p,
            None => {
                grupos.push((glob, Vec::new()));
                grupos.len() - 1
            }
        };
        if !grupos[pos].1.contains(&frase) {
            grupos[pos].1.push(frase);
        }
    }
    grupos
        .into_iter()
        .map(|(glob, frases)| InstrucaoPasta {
            glob,
            texto: frases.join("\n"),
        })
        .collect()
}

/// `crates/x/src/a.rs` → `crates/x/**` (as duas primeiras pastas); `docs/a.md` → `docs/**`.
fn glob_da_pasta(arquivo: Option<&str>) -> String {
    let pastas: Vec<&str> = match arquivo {
        Some(a) => a.split('/').collect(),
        None => Vec::new(),
    };
    let pastas = &pastas[..pastas.len().saturating_sub(1)];
    let base: Vec<&str> = pastas.iter().take(2).copied().collect();
    if base.is_empty() {
        "**".into()
    } else {
        format!("{}/**", base.join("/"))
    }
}

/// Acrescenta as instruções novas ao `.zylos/revisao.toml` atual sem apagar nada: mesma glob →
/// frases novas em linhas novas do texto, sem repetir frase já presente. O arquivo é regravado
/// pelo serializador (comentários do original não são mantidos); `atual` inválido é erro, para
/// ninguém sobrescrever um arquivo que não conseguiu ler.
pub fn juntar_no_toml(atual: &str, novas: &[InstrucaoPasta]) -> Result<String, String> {
    let mut cfg = if atual.trim().is_empty() {
        ArquivoInstrucoes::default()
    } else {
        instrucoes::ler_toml(atual).map_err(|e| format!("{}: {e}", instrucoes::ARQUIVO))?
    };
    for nova in novas {
        let pos = match cfg.caminho.iter().position(|c| c.glob == nova.glob) {
            Some(p) => p,
            None => {
                cfg.caminho.push(InstrucaoPasta {
                    glob: nova.glob.clone(),
                    texto: String::new(),
                });
                cfg.caminho.len() - 1
            }
        };
        let texto = &mut cfg.caminho[pos].texto;
        for frase in nova.texto.lines() {
            if texto.lines().any(|l| l == frase) {
                continue;
            }
            if !texto.is_empty() {
                texto.push('\n');
            }
            texto.push_str(frase);
        }
    }
    toml::to_string(&cfg).map_err(|e| e.to_string())
}

/// Título e corpo do PR semanal de lições.
pub fn pr_da_semana(licoes: &[&LicaoRevisao], dia: &str) -> (String, String) {
    let mut corpo = format!(
        "Lições da revisão de código desta semana ({} achados rejeitados), juntadas em `{}`.\n\n",
        licoes.len(),
        instrucoes::ARQUIVO
    );
    for l in licoes {
        let local = l.arquivo.as_deref().unwrap_or("sem local");
        corpo.push_str(&format!(
            "- #{} {local}: {} — motivo: {}\n",
            l.numero, l.texto, l.motivo
        ));
    }
    (format!("revisão: lições da semana {dia}"), corpo)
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
            recusa: None,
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

    fn licao(arquivo: &str, texto: &str, quando: &str) -> LicaoRevisao {
        LicaoRevisao {
            id: achados::id(&achado(arquivo, texto)),
            arquivo: Some(arquivo.into()),
            texto: texto.into(),
            motivo: "é teste".into(),
            correcao: None,
            numero: 10,
            quando: quando.into(),
        }
    }

    #[test]
    fn da_semana_corta_licao_de_8_dias_atras() {
        let v = vec![
            licao("a.rs", "hoje", "2026-12-14T09:00:00Z"),
            licao("a.rs", "seis dias", "2026-12-08T09:00:00Z"),
            licao("a.rs", "oito dias", "2026-12-06T09:00:00Z"),
            licao("a.rs", "data ruim", "ontem"),
            licao("a.rs", "dia que não existe", "2026-12-32"),
            licao("a.rs", "sete dias", "2026-12-07T09:00:00Z"),
        ];
        let textos: Vec<&str> = da_semana(&v, "2026-12-14T20:00:00Z")
            .iter()
            .map(|l| l.texto.as_str())
            .collect();
        assert_eq!(textos, ["hoje", "seis dias"]);
    }

    #[test]
    fn licoes_viram_toml_que_chega_ao_arquivo_da_mesma_pasta() {
        let v = [
            licao("crates/x/src/a.rs", "unwrap", "2026-12-14"),
            licao("crates/x/src/b.rs", "nome ruim", "2026-12-14"),
        ];
        let refs: Vec<&LicaoRevisao> = v.iter().collect();
        let toml = juntar_no_toml("", &em_instrucoes(&refs)).expect("juntar");
        let cfg = instrucoes::ler_toml(&toml).expect("toml válido");
        assert_eq!(
            instrucoes::para_arquivos(&cfg, &["crates/x/src/novo.rs"]),
            vec![
                "[crates/x/**] Não aponte: unwrap — motivo: é teste.\nNão aponte: nome ruim — motivo: é teste."
            ]
        );
        assert!(instrucoes::para_arquivos(&cfg, &["docs/a.md"]).is_empty());
    }

    #[test]
    fn juntar_duas_vezes_nao_duplica_e_mantem_o_que_existia() {
        let atual = "[[caminho]]\nglob = \"crates/x/**\"\ntexto = \"Erros com thiserror.\"\n";
        let l = licao("crates/x/src/a.rs", "unwrap", "2026-12-14");
        let novas = em_instrucoes(&[&l]);
        let uma = juntar_no_toml(atual, &novas).expect("uma");
        let duas = juntar_no_toml(&uma, &novas).expect("duas");
        assert_eq!(uma, duas);
        let cfg = instrucoes::ler_toml(&duas).expect("toml válido");
        assert_eq!(cfg.caminho.len(), 1);
        assert_eq!(
            cfg.caminho[0].texto,
            "Erros com thiserror.\nNão aponte: unwrap — motivo: é teste."
        );
    }

    #[test]
    fn toml_atual_invalido_e_erro() {
        let l = licao("a.rs", "x", "2026-12-14");
        assert!(juntar_no_toml("isto [[ não é toml", &em_instrucoes(&[&l])).is_err());
    }

    #[test]
    fn licao_sem_arquivo_vale_para_tudo() {
        let mut l = licao("a.rs", "x", "2026-12-14");
        l.arquivo = None;
        assert_eq!(em_instrucoes(&[&l])[0].glob, "**");
        assert_eq!(glob_da_pasta(Some("README.md")), "**");
        assert_eq!(glob_da_pasta(Some("docs/a/b.md")), "docs/a/**");
    }

    #[test]
    fn pr_da_semana_tem_titulo_com_o_dia_e_lista_as_licoes() {
        let l = licao("src/a.rs", "unwrap", "2026-12-14");
        let (titulo, corpo) = pr_da_semana(&[&l], "2026-12-14");
        assert_eq!(titulo, "revisão: lições da semana 2026-12-14");
        assert!(
            corpo.contains("- #10 src/a.rs: unwrap — motivo: é teste\n"),
            "{corpo}"
        );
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
