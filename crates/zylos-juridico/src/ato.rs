//! O arco do ato judicial (F64.6): sentença, decisão ou voto só ficam prontos quando cada
//! portão abre, e o manifesto diz qual falta.
//!
//! 1. **Portão da decisão**: cada questão precisa de uma decisão registrada. Quem decide é a IA,
//!    de forma imparcial, como no CÓRTEX: não há decisão humana obrigatória. Toda decisão diz quem
//!    a registrou (o modelo ou o agente), para o histórico, e decisão errada se corrige por
//!    acréscimo: a antiga fica marcada como corrigida, com o motivo.
//! 2. **Cobertura das teses** (CPC, art. 489, § 1º, IV): toda tese de cada parte, com o trecho
//!    dos autos de onde veio, precisa ser enfrentada por alguma seção do ato.
//! 3. **Ancoragem**: cada seção declarada tem de estar no documento, com o marcador abrindo uma
//!    linha e o trecho literal (pelo menos 24 caracteres) presente.
//! 4. **Citações**: nenhuma 🔴; cada ⚠️ conferida na fonte, com nota, e também cada ⏳ (o texto que
//!    podia não valer no ano dos fatos, F66.7) e cada menção que o verificador não leu; acervo em
//!    ordem.
//! 5. **Voz**: sem saudação de assistente nem clichê em inglês. As outras marcas de texto de
//!    máquina só avisam, porque pessoas também escrevem assim ([`crate::voz`]).
//! 6. **Contraditório** (F66.10): juiz e adversário, em modelos diferentes, tentam derrubar o ato;
//!    toda divergência precisa de resposta ([`crate::contraditorio`]).
//! 7. **Normas** (F82.6): toda norma levantada na análise é citada no ato ou tem um motivo para
//!    não se aplicar ([`crate::normas_levantadas`]).
//!
//! O estado é um JSON simples, para o agente e a pessoa lerem e versionarem.

use serde::{Deserialize, Serialize};

use crate::prova::normaliza;
use crate::verificar::{verificar_na_data, Acervo, Veredito};

/// Menor trecho que ancora uma seção no documento.
pub const TRECHO_MINIMO: usize = 24;

/// Erro de uso do arco.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{0}")]
pub struct ErroAto(pub String);

fn erro<T>(m: impl Into<String>) -> Result<T, ErroAto> {
    Err(ErroAto(m.into()))
}

fn validar_conferencia(por: &str, nota: &str) -> Result<(), ErroAto> {
    if !identificado(por) {
        return erro("diga quem conferiu");
    }
    if nota.trim().chars().count() < 6 {
        return erro("diga o que foi conferido (onde, qual redação)");
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Questao {
    pub id: String,
    pub enunciado: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tese {
    pub id: String,
    pub questao: String,
    /// autor, réu, MP...
    pub parte: String,
    pub texto: String,
    /// O trecho dos autos de onde a tese veio (proveniência obrigatória).
    pub origem: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decisao {
    pub questao: String,
    pub resultado: String,
    /// Quem registrou a decisão (o modelo, o agente ou uma pessoa).
    pub por: String,
    /// Corrigida por uma decisão posterior (fica no histórico).
    #[serde(default)]
    pub corrigida: bool,
    /// O motivo, quando esta decisão corrige outra.
    #[serde(default)]
    pub corrige_porque: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Secao {
    pub id: String,
    /// O texto que abre a linha da seção no documento ("II - FUNDAMENTAÇÃO", "2.1").
    pub marcador: String,
    /// Um trecho literal da seção no documento.
    pub trecho: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conferencia {
    /// A citação como aparece no relatório de citações.
    pub citacao: String,
    pub por: String,
    pub nota: String,
}

/// O estado do ato.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ato {
    #[serde(default)]
    pub questoes: Vec<Questao>,
    #[serde(default)]
    pub teses: Vec<Tese>,
    #[serde(default)]
    pub decisoes: Vec<Decisao>,
    #[serde(default)]
    pub secoes: Vec<Secao>,
    /// (seção, tese).
    #[serde(default)]
    pub enfrentamentos: Vec<(String, String)>,
    #[serde(default)]
    pub conferencias: Vec<Conferencia>,
    #[serde(default)]
    pub contraditorio: crate::contraditorio::Contraditorio,
    /// As normas levantadas na análise, com o motivo das que não se aplicam (F82.6).
    #[serde(default)]
    pub normas: Vec<crate::normas_levantadas::Norma>,
    /// O ano em que os fatos aconteceram: a lei citada é conferida contra ele.
    #[serde(default)]
    pub ano_fatos: Option<i32>,
    /// As fontes consultadas, com o hash guardado e quem dependia de cada uma.
    #[serde(default)]
    pub fontes: crate::hashes::Fontes,
}

/// Quem registrou está identificado (o modelo, o agente ou uma pessoa): só não pode ser vazio.
fn identificado(por: &str) -> bool {
    por.chars().filter(|c| c.is_alphanumeric()).count() >= 2
}

impl Ato {
    fn tem_questao(&self, q: &str) -> bool {
        self.questoes.iter().any(|x| x.id == q)
    }

    /// Diz o ano dos fatos, no lugar do anterior.
    pub fn fatos(&mut self, ano: i32) -> Result<(), ErroAto> {
        if !(1900..=2100).contains(&ano) {
            return erro("diga o ano dos fatos com quatro algarismos");
        }
        self.ano_fatos = Some(ano);
        Ok(())
    }

    pub fn adicionar_questao(&mut self, id: &str, enunciado: &str) -> Result<(), ErroAto> {
        if id.is_empty() || self.tem_questao(id) {
            return erro(format!("questão '{id}' vazia ou repetida"));
        }
        self.questoes.push(Questao {
            id: id.into(),
            enunciado: enunciado.into(),
        });
        Ok(())
    }

    pub fn adicionar_tese(&mut self, t: Tese) -> Result<(), ErroAto> {
        if !self.tem_questao(&t.questao) {
            return erro(format!("questão '{}' não existe", t.questao));
        }
        if t.origem.trim().is_empty() {
            return erro("tese sem o trecho dos autos de onde veio");
        }
        if t.id.is_empty() || self.teses.iter().any(|x| x.id == t.id) {
            return erro(format!("tese '{}' vazia ou repetida", t.id));
        }
        self.teses.push(t);
        Ok(())
    }

    fn decisao_ativa(&self, q: &str) -> Option<usize> {
        self.decisoes
            .iter()
            .rposition(|d| d.questao == q && !d.corrigida)
    }

    /// Registra a decisão de uma questão (normalmente pela IA, que decide de forma imparcial).
    pub fn decidir(&mut self, questao: &str, resultado: &str, por: &str) -> Result<(), ErroAto> {
        if !self.tem_questao(questao) {
            return erro(format!("questão '{questao}' não existe"));
        }
        if !identificado(por) {
            return erro("diga quem registrou a decisão (o modelo ou o agente)");
        }
        if resultado.trim().is_empty() {
            return erro("diga o resultado da decisão");
        }
        if self.decisao_ativa(questao).is_some() {
            return erro("a questão já tem decisão: para mudar, use corrigir");
        }
        self.decisoes.push(Decisao {
            questao: questao.into(),
            resultado: resultado.into(),
            por: por.trim().into(),
            ..Decisao::default()
        });
        Ok(())
    }

    /// Corrige a decisão de uma questão por acréscimo; a anterior fica no histórico.
    pub fn corrigir(
        &mut self,
        questao: &str,
        resultado: &str,
        por: &str,
        motivo: &str,
    ) -> Result<(), ErroAto> {
        if !identificado(por) {
            return erro("diga quem registrou a correção");
        }
        if motivo.trim().is_empty() {
            return erro("diga o motivo da correção");
        }
        if resultado.trim().is_empty() {
            return erro("diga o resultado da decisão");
        }
        let Some(i) = self.decisao_ativa(questao) else {
            return erro("a questão ainda não tem decisão para corrigir");
        };
        self.decisoes[i].corrigida = true;
        self.decisoes.push(Decisao {
            questao: questao.into(),
            resultado: resultado.into(),
            por: por.trim().into(),
            corrigida: false,
            corrige_porque: Some(motivo.into()),
        });
        Ok(())
    }

    /// As questões sem decisão.
    pub fn pendencias(&self) -> Vec<String> {
        self.questoes
            .iter()
            .filter(|q| self.decisao_ativa(&q.id).is_none())
            .map(|q| q.id.clone())
            .collect()
    }

    /// O portão abre com pelo menos uma questão e todas decididas.
    pub fn portao_aberto(&self) -> bool {
        !self.questoes.is_empty() && self.pendencias().is_empty()
    }

    pub fn declarar_secao(&mut self, s: Secao) -> Result<(), ErroAto> {
        if s.trecho.trim().chars().count() < TRECHO_MINIMO {
            return erro(format!(
                "o trecho da seção precisa de pelo menos {TRECHO_MINIMO} caracteres"
            ));
        }
        if s.marcador.trim().is_empty() {
            return erro("a seção precisa do marcador que abre a linha no documento");
        }
        self.secoes.retain(|x| x.id != s.id);
        self.secoes.push(s);
        Ok(())
    }

    pub fn enfrentar(&mut self, secao: &str, tese: &str) -> Result<(), ErroAto> {
        if !self.secoes.iter().any(|s| s.id == secao) {
            return erro(format!("seção '{secao}' não declarada"));
        }
        if !self.teses.iter().any(|t| t.id == tese) {
            return erro(format!("tese '{tese}' não existe"));
        }
        let par = (secao.to_string(), tese.to_string());
        if !self.enfrentamentos.contains(&par) {
            self.enfrentamentos.push(par);
        }
        Ok(())
    }

    pub fn conferir(&mut self, citacao: &str, por: &str, nota: &str) -> Result<(), ErroAto> {
        validar_conferencia(por, nota)?;
        // Sem arquivo de fonte: a conferência nova não depende mais de nenhum.
        self.fontes.soltar(citacao.trim());
        self.anotar_conferencia(citacao, por, nota);
        Ok(())
    }

    /// Como `conferir`, guardando o hash do arquivo consultado (F66.12). Se ele mudou desde
    /// a última vez, as outras citações que vieram dele perdem a conferência; devolve quais.
    pub fn conferir_na_fonte(
        &mut self,
        citacao: &str,
        por: &str,
        nota: &str,
        onde: &str,
        conteudo: &[u8],
        quando: &str,
    ) -> Result<Vec<String>, ErroAto> {
        validar_conferencia(por, nota)?;
        let id = citacao.trim();
        self.fontes.soltar(id);
        let mut reabertas = Vec::new();
        if self
            .fontes
            .registrar(onde, onde, conteudo, id, quando)
            .is_err()
        {
            reabertas = self
                .fontes
                .reabrir(onde, conteudo, quando)
                .unwrap_or_default();
            for r in &reabertas {
                self.fontes.soltar(r);
            }
            self.conferencias
                .retain(|c| !reabertas.contains(&c.citacao));
            self.fontes
                .registrar(onde, onde, conteudo, id, quando)
                .map_err(ErroAto)?;
        }
        self.anotar_conferencia(citacao, por, nota);
        Ok(reabertas)
    }

    /// Tira a conferência do que dependia de fonte que mudou: devolve (fonte, citações).
    /// O hash guardado fica como estava: só uma conferência nova o troca.
    pub fn reabrir_mudadas(
        &mut self,
        atuais: &std::collections::HashMap<String, Vec<u8>>,
    ) -> Vec<(String, Vec<String>)> {
        let mudadas = self.fontes.mudaram(atuais);
        self.conferencias
            .retain(|c| !mudadas.iter().any(|(_, d)| d.contains(&c.citacao)));
        mudadas
    }

    /// Anota a conferência no lugar da anterior da mesma citação.
    fn anotar_conferencia(&mut self, citacao: &str, por: &str, nota: &str) {
        let citacao = citacao.trim();
        self.conferencias.retain(|c| c.citacao != citacao);
        self.conferencias.push(Conferencia {
            citacao: citacao.into(),
            por: por.trim().into(),
            nota: nota.trim().into(),
        });
    }

    /// As teses que nenhuma seção enfrenta.
    pub fn teses_orfas(&self) -> Vec<String> {
        self.teses
            .iter()
            .filter(|t| !self.enfrentamentos.iter().any(|(_, x)| *x == t.id))
            .map(|t| t.id.clone())
            .collect()
    }
}

/// A seção está no documento? Marcador abrindo uma linha (seguido de fim, espaço ou
/// pontuação, para "2" não casar com "20") e o trecho presente.
pub fn secao_ancorada(s: &Secao, documento: &str) -> bool {
    let m = s.marcador.trim();
    let abre_linha = documento.lines().any(|l| {
        l.trim_start()
            .strip_prefix(m)
            .is_some_and(|resto| resto.chars().next().is_none_or(|c| !c.is_alphanumeric()))
    });
    abre_linha && normaliza(documento).contains(&normaliza(&s.trecho))
}

/// O manifesto: o que está pronto e o que falta, num só lugar.
#[derive(Debug, Clone, Serialize)]
pub struct Manifesto {
    pub portao_aberto: bool,
    pub questoes_pendentes: Vec<String>,
    pub teses_orfas: Vec<String>,
    /// Normas levantadas que o documento não cita e que não têm motivo para não se aplicar.
    pub normas_esquecidas: Vec<String>,
    pub secoes_sem_ancora: Vec<String>,
    pub citacoes_inexistentes: Vec<String>,
    pub citacoes_a_conferir: Vec<String>,
    /// Cada ⏳ sem conferência, com o motivo.
    pub citacoes_fora_da_vigencia: Vec<String>,
    pub mencoes_nao_lidas: usize,
    pub acervo_degradado: bool,
    pub voz_pontos: u32,
    /// Números, datas e valores da peça sem apoio no caso (F66.8); vazio sem caso.
    pub numeros_sem_apoio: Vec<String>,
    /// Juiz e adversário rodaram e toda divergência foi respondida.
    pub contraditorio_fechado: bool,
    /// Tudo verde.
    pub pronto: bool,
    /// O que falta, em frases.
    pub falta: Vec<String>,
    /// O que não segura o ato, mas precisa ser visto.
    pub avisos: Vec<String>,
}

/// Monta o manifesto do documento contra o estado do ato e o acervo de normas.
pub fn manifesto(ato: &Ato, documento: &str, acervo: &Acervo) -> Manifesto {
    manifesto_com_apoios(ato, documento, acervo, None)
}

/// Como `manifesto`, e com `apoios` (textos do caso) reprova número, data ou valor sem apoio.
pub fn manifesto_com_apoios(
    ato: &Ato,
    documento: &str,
    acervo: &Acervo,
    apoios: Option<&[String]>,
) -> Manifesto {
    let questoes_pendentes = ato.pendencias();
    let teses_orfas = ato.teses_orfas();
    let analise: Vec<&str> = ato
        .questoes
        .iter()
        .map(|q| q.enunciado.as_str())
        .chain(
            ato.teses
                .iter()
                .flat_map(|t| [t.texto.as_str(), t.origem.as_str()]),
        )
        .collect();
    let normas_esquecidas =
        crate::normas_levantadas::esquecidas(&ato.normas, &analise, documento, acervo);
    let secoes_sem_ancora: Vec<String> = ato
        .secoes
        .iter()
        .filter(|s| !secao_ancorada(s, documento))
        .map(|s| s.id.clone())
        .collect();
    let r = verificar_na_data(documento, acervo, ato.ano_fatos);
    let conferida = |c: &str| ato.conferencias.iter().any(|x| x.citacao == c.trim());
    let mut citacoes_inexistentes = Vec::new();
    let mut citacoes_a_conferir = Vec::new();
    let mut citacoes_fora_da_vigencia: Vec<String> = Vec::new();
    for i in &r.itens {
        match &i.veredito {
            Veredito::Inexistente { .. } => citacoes_inexistentes.push(i.citacao.texto.clone()),
            Veredito::ForaDoCorpus { .. } if !conferida(&i.citacao.texto) => {
                citacoes_a_conferir.push(i.citacao.texto.clone())
            }
            Veredito::ForaDaVigencia { motivo } if !conferida(&i.citacao.texto) => {
                let linha = format!("{}: {motivo}", i.citacao.texto);
                if !citacoes_fora_da_vigencia.contains(&linha) {
                    citacoes_fora_da_vigencia.push(linha);
                }
            }
            _ => {}
        }
    }
    citacoes_a_conferir.dedup();
    let voz = crate::voz::avaliar(documento);
    let mut falta = Vec::new();
    if ato.questoes.is_empty() {
        falta.push("nenhuma questão mapeada".to_string());
    }
    if !questoes_pendentes.is_empty() {
        falta.push(format!(
            "decisão do magistrado nas questões: {}",
            questoes_pendentes.join(", ")
        ));
    }
    if ato.secoes.is_empty() {
        falta.push("nenhuma seção declarada no documento".to_string());
    }
    if !teses_orfas.is_empty() {
        falta.push(format!("teses não enfrentadas: {}", teses_orfas.join(", ")));
    }
    if !normas_esquecidas.is_empty() {
        falta.push(format!(
            "normas levantadas que não estão no documento nem têm motivo para não se aplicar: {}",
            normas_esquecidas.join(", ")
        ));
    }
    if !secoes_sem_ancora.is_empty() {
        falta.push(format!(
            "seções que não estão no documento: {}",
            secoes_sem_ancora.join(", ")
        ));
    }
    if !citacoes_inexistentes.is_empty() {
        falta.push(format!(
            "{} citação(ões) de artigo que não existe",
            citacoes_inexistentes.len()
        ));
    }
    if !citacoes_a_conferir.is_empty() {
        falta.push(format!(
            "{} citação(ões) fora do acervo sem conferência",
            citacoes_a_conferir.len()
        ));
    }
    if !citacoes_fora_da_vigencia.is_empty() {
        falta.push(format!(
            "{} citação(ões) que podiam não valer no ano dos fatos, sem conferência: {}",
            citacoes_fora_da_vigencia.len(),
            citacoes_fora_da_vigencia.join("; ")
        ));
    }
    let mencoes: Vec<&String> = r
        .nao_classificadas
        .iter()
        .filter(|m| !conferida(m))
        .collect();
    if !mencoes.is_empty() {
        let trechos: Vec<String> = mencoes
            .iter()
            .map(|m| format!("\"{}\"", m.trim()))
            .collect();
        falta.push(format!(
            "{} menção(ões) que o verificador não leu; confira cada uma na fonte e registre o \
             trecho como está aqui (zylos ato conferir): {}",
            mencoes.len(),
            trechos.join("; ")
        ));
    }
    if r.acervo_degradado {
        falta.push("acervo de normas degradado: a conferência não vale".to_string());
    }
    let trechos = |achados: Vec<&crate::voz::Achado>| {
        let trechos: Vec<String> = achados
            .iter()
            .map(|a| format!("\"{}\"", a.trecho))
            .collect();
        trechos.join("; ")
    };
    let (certas, duvidosas): (Vec<_>, Vec<_>) =
        (voz.achados.iter()).partition(|a| voz.de_maquina().any(|m| m == *a));
    if !certas.is_empty() {
        falta.push(format!("marcas de texto de máquina: {}", trechos(certas)));
    }
    for f in ato.contraditorio.falta() {
        falta.push(format!("contraditório: {f}"));
    }

    let numeros_sem_apoio: Vec<String> = apoios
        .map(|a| {
            crate::prosa::sem_apoio(documento, a)
                .into_iter()
                .map(|n| n.bruto)
                .collect()
        })
        .unwrap_or_default();
    if !numeros_sem_apoio.is_empty() {
        falta.push(format!(
            "{} número(s), data(s) ou valor(es) sem apoio no caso: {}",
            numeros_sem_apoio.len(),
            numeros_sem_apoio.join(", ")
        ));
    }
    let mut avisos = Vec::new();
    if !duvidosas.is_empty() {
        avisos.push(format!(
            "trechos que parecem texto de máquina, mas que pessoas também escrevem: {}",
            trechos(duvidosas)
        ));
    }
    // Heurística (F64.6): por isso avisa e não segura o ato.
    let fonte = ato
        .teses
        .iter()
        .map(|t| t.origem.as_str())
        .chain(apoios.unwrap_or_default().iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n");
    for achado in crate::voz::perda_de_atribuicao(&fonte, documento) {
        avisos.push(format!(
            "a parte alegou, e o documento afirma como fato: \"{}\"",
            achado.trecho
        ));
    }
    if ato.ano_fatos.is_none() && r.itens.iter().any(|i| i.citacao.artigo.is_some()) {
        avisos.push(
            "falta o ano dos fatos: não conferi se as leis citadas já valiam nele \
             (zylos ato fatos ANO)"
                .to_string(),
        );
    }
    avisos.extend(r.vencidas.iter().map(|v| {
        format!(
            "regra que já não vale: \"{}\". Hoje: {} ({})",
            v.trecho, v.hoje, v.fonte
        )
    }));
    Manifesto {
        portao_aberto: ato.portao_aberto(),
        pronto: falta.is_empty(),
        questoes_pendentes,
        teses_orfas,
        normas_esquecidas,
        secoes_sem_ancora,
        citacoes_inexistentes,
        citacoes_a_conferir,
        citacoes_fora_da_vigencia,
        mencoes_nao_lidas: mencoes.len(),
        acervo_degradado: r.acervo_degradado,
        voz_pontos: voz.pontos,
        numeros_sem_apoio,
        contraditorio_fechado: ato.contraditorio.fechado(),
        falta,
        avisos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acervo() -> Acervo {
        let nums: Vec<String> = (1..=200).map(|i| i.to_string()).collect();
        let arts = nums.iter().map(|n| (n.as_str(), "texto")).collect();
        Acervo::de_memoria(vec![("codigo-civil", arts)])
    }

    fn ato() -> Result<Ato, ErroAto> {
        let mut a = Ato::default();
        a.adicionar_questao("q1", "Houve dano moral?")?;
        a.adicionar_tese(Tese {
            id: "t1".into(),
            questao: "q1".into(),
            parte: "autor".into(),
            texto: "Houve dano pela negativação indevida.".into(),
            origem: "A negativação foi indevida (fls. 3).".into(),
        })?;
        a.declarar_secao(Secao {
            id: "fund".into(),
            marcador: "II - FUNDAMENTAÇÃO".into(),
            trecho: "a negativação indevida gera dano moral presumido".into(),
        })?;
        a.enfrentar("fund", "t1")?;
        Ok(a)
    }

    const DOC: &str = "I - RELATÓRIO\nO autor pede indenização.\n\nII - FUNDAMENTAÇÃO\n\
        Nos termos do art. 186 do Código Civil, a negativação indevida gera dano moral \
        presumido.\n\nIII - DISPOSITIVO\nJulgo procedente o pedido.";

    #[test]
    fn a_ia_decide_sem_pessoa_obrigatoria() -> Result<(), ErroAto> {
        let mut a = ato()?;
        // Sem dizer quem registrou, ou sem resultado, não vale.
        assert!(a.decidir("q1", "procedente", "").is_err());
        assert!(a.decidir("q1", "  ", "zylos").is_err());
        assert!(!a.portao_aberto());
        // A IA decide sozinha, sem ninguém aprovar.
        a.decidir("q1", "procedente", "zylos (modelo)")?;
        assert!(a.portao_aberto());
        assert!(a.decidir("q1", "improcedente", "zylos (modelo)").is_err());
        Ok(())
    }

    #[test]
    fn correcao_por_acrescimo() -> Result<(), ErroAto> {
        let mut a = ato()?;
        a.decidir("q1", "procedente", "Juíza Fulana")?;
        a.corrigir(
            "q1",
            "parcialmente procedente",
            "Juíza Fulana",
            "valor reduzido",
        )?;
        assert_eq!(a.decisoes.len(), 2);
        assert!(a.decisoes[0].corrigida);
        assert!(a.portao_aberto());
        Ok(())
    }

    #[test]
    fn pronto_so_com_tudo_verde() -> Result<(), ErroAto> {
        let mut a = ato()?;
        let m = manifesto(&a, DOC, &acervo());
        assert!(!m.pronto);
        assert_eq!(m.questoes_pendentes, ["q1"]);
        a.decidir("q1", "procedente", "Juíza Fulana")?;
        // F66.10: sem juiz e adversário o contraditório segura o ato.
        assert!(!manifesto(&a, DOC, &acervo()).contraditorio_fechado);
        use crate::contraditorio::Papel;
        assert!(a
            .contraditorio
            .registrar(Papel::Juiz, "modelo-a", &[])
            .is_ok());
        assert!(a
            .contraditorio
            .registrar(Papel::Adversario, "modelo-b", &[])
            .is_ok());
        let m = manifesto(&a, DOC, &acervo());
        assert!(m.pronto, "{:?}", m.falta);
        Ok(())
    }

    #[test]
    fn redacao_depois_dos_fatos_segura_ate_conferir() -> Result<(), ErroAto> {
        let nova = "Texto. (Redação dada pela Lei nº 14.905, de 2024)";
        let acervo = Acervo::de_memoria(vec![("codigo-civil", vec![("186", nova)])]);
        let mut a = ato()?;
        let m = manifesto(&a, DOC, &acervo);
        assert!(m.citacoes_fora_da_vigencia.is_empty());
        assert!(m.avisos[0].contains("falta o ano dos fatos"));
        assert!(a.fatos(19).is_err());
        a.fatos(2019)?;
        let m = manifesto(&a, DOC, &acervo);
        assert!(m.avisos.is_empty(), "{:?}", m.avisos);
        assert!(m.citacoes_fora_da_vigencia[0].contains("redação de 2024"));
        assert!(m.falta.iter().any(|f| f.contains("no ano dos fatos")));
        a.conferir(
            "art. 186 do Código Civil",
            "zylos (modelo)",
            "Planalto: a redação de 2002 dizia o mesmo",
        )?;
        let m = manifesto(&a, DOC, &acervo);
        assert!(m.citacoes_fora_da_vigencia.is_empty());
        Ok(())
    }

    #[test]
    fn cada_portao_bloqueia() -> Result<(), ErroAto> {
        let mut a = ato()?;
        a.decidir("q1", "procedente", "Juíza Fulana")?;
        // Tese sem enfrentamento.
        a.adicionar_tese(Tese {
            id: "t2".into(),
            questao: "q1".into(),
            parte: "réu".into(),
            texto: "Inscrição devida.".into(),
            origem: "O débito existia (fls. 20).".into(),
        })?;
        assert_eq!(manifesto(&a, DOC, &acervo()).teses_orfas, ["t2"]);
        a.enfrentar("fund", "t2")?;
        // Citação de artigo inexistente.
        let doc = DOC.replace("art. 186", "art. 9999");
        assert!(!manifesto(&a, &doc, &acervo())
            .citacoes_inexistentes
            .is_empty());
        // Citação fora do acervo: bloqueia até alguém conferir.
        let doc = format!("{DOC}\nVer também o art. 5º da CF.");
        let m = manifesto(&a, &doc, &acervo());
        assert_eq!(m.citacoes_a_conferir, ["art. 5º da CF"]);
        a.conferir(
            "art. 5º da CF",
            "Juíza Fulana",
            "conferido na redação vigente",
        )?;
        assert!(!manifesto(&a, &doc, &acervo()).contraditorio_fechado);
        assert!(a
            .contraditorio
            .registrar(crate::contraditorio::Papel::Juiz, "modelo-a", &[])
            .is_ok());
        assert!(a
            .contraditorio
            .registrar(crate::contraditorio::Papel::Adversario, "modelo-b", &[])
            .is_ok());
        assert!(manifesto(&a, &doc, &acervo()).pronto);
        // Seção que não está no documento.
        let sem = DOC.replace("II - FUNDAMENTAÇÃO", "II. FUNDAMENTOS");
        assert_eq!(manifesto(&a, &sem, &acervo()).secoes_sem_ancora, ["fund"]);
        // Voz de máquina.
        let voz = DOC.replace("Julgo procedente", "Em conclusão, julgo procedente");
        // "Em conclusão" gente também escreve: avisa, e o ato continua pronto (286).
        let m = manifesto(&a, &voz, &acervo());
        assert!(m.voz_pontos > 0 && m.pronto, "{:?}", m.falta);
        assert!(
            m.avisos.iter().any(|v| v.contains("\"Em conclusão\"")),
            "{:?}",
            m.avisos
        );
        let m = manifesto(&a, &format!("Claro! Aqui está.\n{doc}"), &acervo());
        assert!(m
            .falta
            .iter()
            .any(|f| f.contains("marcas de texto de máquina")));
        // Menção que o verificador não lê: conferida na fonte, deixa de segurar (285).
        let solta = format!("{doc}\nVale o art. 12 do regimento da casa.");
        let m = manifesto(&a, &solta, &acervo());
        assert_eq!(m.mencoes_nao_lidas, 1);
        let trecho = "art. 12 do regimento da casa.";
        assert!(
            m.falta.iter().any(|f| f.contains(&format!("\"{trecho}\""))),
            "{:?}",
            m.falta
        );
        a.conferir(
            trecho,
            "zylos (modelo)",
            "li o regimento no site do tribunal",
        )?;
        let m = manifesto(&a, &solta, &acervo());
        assert!(m.pronto && m.mencoes_nao_lidas == 0, "{:?}", m.falta);
        // Valor sem apoio no caso (F66.8).
        let valor = format!("{doc}\nCondeno ao pagamento de R$ 7.777,00.");
        let mut apoios = vec![doc.clone()];
        let m = manifesto_com_apoios(&a, &valor, &acervo(), Some(&apoios));
        assert_eq!(m.numeros_sem_apoio, ["R$ 7.777,00"]);
        assert!(!m.pronto);
        apoios.push("R$ 7.777,00".into());
        let m = manifesto_com_apoios(&a, &valor, &acervo(), Some(&apoios));
        assert!(m.numeros_sem_apoio.is_empty());
        Ok(())
    }

    #[test]
    fn alegacao_que_vira_fato_so_avisa() -> Result<(), ErroAto> {
        const AVISO: &str = "a parte alegou, e o documento afirma como fato: \"O réu alega que o \
            débito já estava pago em março\"";
        let relato = "O réu alega que o débito já estava pago em março.";
        let como_fato = format!("{DOC}\nO débito já estava pago em março.");
        let mut a = ato()?;
        let avisou = |a: &Ato, doc: &str, apoios: Option<&[String]>| {
            let m = manifesto_com_apoios(a, doc, &acervo(), apoios);
            assert!(m.falta.iter().all(|f| !f.contains("a parte alegou")));
            m.avisos.iter().filter(|v| *v == AVISO).count()
        };
        assert_eq!(avisou(&a, &como_fato, None), 0);
        // Pelos textos do caso.
        let apoios = [relato.to_string()];
        assert_eq!(avisou(&a, &como_fato, Some(&apoios)), 1);
        // Pela origem da tese; repetida nos apoios, avisa uma vez só.
        a.teses[0].origem = relato.into();
        assert_eq!(avisou(&a, &como_fato, None), 1);
        assert_eq!(avisou(&a, &como_fato, Some(&apoios)), 1);
        // O documento diz que é alegação: sem aviso.
        let atribuido = format!("{DOC}\nO réu alegou que o débito já estava pago em março.");
        assert_eq!(avisou(&a, &atribuido, Some(&apoios)), 0);
        Ok(())
    }

    #[test]
    fn apagar_uma_norma_deixa_o_ato_nao_pronto() -> Result<(), ErroAto> {
        let mut a = ato()?;
        a.adicionar_tese(Tese {
            id: "t2".into(),
            questao: "q1".into(),
            parte: "réu".into(),
            texto: "Exercício regular de direito, art. 188 do Código Civil.".into(),
            origem: "Contestação, fls. 20.".into(),
        })?;
        a.enfrentar("fund", "t2")?;
        a.decidir("q1", "procedente", "zylos (modelo)")?;
        use crate::contraditorio::Papel;
        for (papel, modelo) in [(Papel::Juiz, "modelo-a"), (Papel::Adversario, "modelo-b")] {
            assert!(a.contraditorio.registrar(papel, modelo, &[]).is_ok());
        }
        let com = format!("{DOC}\nNão incide o art. 188 do Código Civil.");
        let m = manifesto(&a, &com, &acervo());
        assert!(m.pronto, "{:?}", m.falta);
        // Apagada do documento, a norma da tese faz falta.
        let m = manifesto(&a, DOC, &acervo());
        assert!(!m.pronto);
        assert_eq!(m.normas_esquecidas, ["art. 188 do Código Civil"]);
        // Com o motivo para não se aplicar, o ato volta a ficar pronto.
        let motivo = "a inscrição foi de dívida já paga";
        let citacao = "art. 188 do CC";
        assert!(
            crate::normas_levantadas::afastar(&mut a.normas, citacao, motivo, &acervo()).is_ok()
        );
        assert!(manifesto(&a, DOC, &acervo()).pronto);
        Ok(())
    }

    /// Confere as citações no mesmo arquivo e devolve o que a última reabriu.
    fn na_fonte(a: &mut Ato, citacao: &str, conteudo: &str) -> Result<Vec<String>, ErroAto> {
        a.conferir_na_fonte(
            citacao,
            "zylos (modelo)",
            "redação igual à do arquivo",
            "/fontes/cf.txt",
            conteudo.as_bytes(),
            "2026-01-01T00:00:00Z",
        )
    }

    fn conferidas(a: &Ato) -> Vec<&str> {
        a.conferencias.iter().map(|c| c.citacao.as_str()).collect()
    }

    #[test]
    fn fonte_que_muda_reabre_so_o_que_veio_dela() -> Result<(), ErroAto> {
        let mut a = ato()?;
        na_fonte(&mut a, " art. 5º da CF ", "texto antigo")?;
        na_fonte(&mut a, "art. 6º da CF", "texto antigo")?;
        a.conferir("art. 186 do CC", "zylos (modelo)", "conferido no acervo")?;
        // Igual: nada reabre, e conferir outra vez não duplica.
        assert!(na_fonte(&mut a, "art. 5º da CF", "texto antigo")?.is_empty());
        let atuais = |t: &str| {
            std::collections::HashMap::from([("/fontes/cf.txt".to_string(), t.as_bytes().to_vec())])
        };
        assert!(a.reabrir_mudadas(&atuais("texto antigo")).is_empty());
        assert_eq!(a.conferencias.len(), 3);

        // O arquivo mudou: na hora do `pronto`, só as duas dele caem.
        let mut b = a.clone();
        let mudadas = b.reabrir_mudadas(&atuais("texto novo"));
        assert_eq!(mudadas.len(), 1);
        assert_eq!(conferidas(&b), ["art. 186 do CC"]);

        // Conferir uma no texto novo derruba a outra, que volta quando for conferida.
        assert_eq!(
            na_fonte(&mut a, "art. 5º da CF", "texto novo")?,
            ["art. 6º da CF"]
        );
        assert_eq!(conferidas(&a), ["art. 186 do CC", "art. 5º da CF"]);
        assert!(na_fonte(&mut a, "art. 6º da CF", "texto novo")?.is_empty());
        assert_eq!(a.conferencias.len(), 3);
        Ok(())
    }

    #[test]
    fn conferencia_sem_arquivo_larga_a_fonte() -> Result<(), ErroAto> {
        let mut a = ato()?;
        na_fonte(&mut a, "art. 5º da CF", "texto")?;
        a.conferir("art. 5º da CF", "zylos (modelo)", "lido no Planalto")?;
        assert!(a.fontes.fontes.is_empty());
        assert_eq!(conferidas(&a), ["art. 5º da CF"]);
        // Recusada na entrada, não muda nada.
        let antes = a.clone();
        assert!(a
            .conferir_na_fonte("art. 5º da CF", "", "redação igual", "/f", b"x", "agora")
            .is_err());
        assert_eq!(a, antes);
        Ok(())
    }

    #[test]
    fn ato_gravado_antes_das_fontes_abre() -> Result<(), Box<dyn std::error::Error>> {
        let mut valor = serde_json::to_value(ato()?)?;
        assert!(valor
            .as_object_mut()
            .and_then(|o| o.remove("fontes"))
            .is_some());
        let a: Ato = serde_json::from_value(valor)?;
        assert!(a.fontes.fontes.is_empty());
        Ok(())
    }

    #[test]
    fn regras_de_entrada() {
        let mut a = Ato::default();
        assert!(a
            .declarar_secao(Secao {
                id: "x".into(),
                marcador: "I".into(),
                trecho: "curto".into(),
            })
            .is_err());
        assert!(a
            .adicionar_tese(Tese {
                id: "t".into(),
                questao: "nada".into(),
                ..Tese::default()
            })
            .is_err());
        let s = Secao {
            id: "s".into(),
            marcador: "2".into(),
            trecho: "texto da seção com mais de vinte e quatro letras".into(),
        };
        assert!(!secao_ancorada(
            &s,
            "20 - outra coisa\ntexto da seção com mais de vinte e quatro letras"
        ));
        assert!(secao_ancorada(
            &s,
            "2 - seção\ntexto da seção com mais de vinte e quatro letras"
        ));
    }
}
