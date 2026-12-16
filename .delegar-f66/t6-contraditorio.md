Você escreve Rust para o crate `zylos-juridico` do projeto zylos (item F66.10, parte 1: contraditório adversarial). Nomes e comentários em português do Brasil. Sem dependências novas (serde, serde_json, regex, std). Regra do dono: o ato é decidido pela IA, de forma imparcial; NÃO existe decisão humana obrigatória em nenhum portão.

## Ideia
Antes de o ato/peça ficar pronto, dois papéis independentes tentam derrubá-lo: "juiz" (procura falha de fundamentação, tese não enfrentada, pedido mal formulado) e "adversário" (faz a melhor contestação possível). Cada papel roda num modelo DIFERENTE do outro. Cada objeção vira uma divergência; divergência sem resposta deixa o ato "não pronto" até a própria IA responder (acolher e corrigir, ou rebater com fundamento). Uma rodada sem objeções também se registra ("nada a opor"), para provar que o papel rodou.

## Parte A — arquivo NOVO `crates/zylos-juridico/src/contraditorio.rs` (inteiro)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "snake_case")] pub enum Papel { Juiz, Adversario }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct Rodada { pub papel: Papel, pub modelo: String, /* ids das divergências levantadas; vazio = nada a opor */ #[serde(default)] pub divergencias: Vec<String> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct Divergencia { pub id: String, pub papel: Papel, pub modelo: String, /* tese, seção ou argumento atacado (texto livre) */ pub alvo: String, pub objecao: String, #[serde(default)] pub resposta: Option<Resposta> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct Resposta { /* acolhida (corrigiu a peça) ou rebatida */ pub acolhida: bool, pub texto: String, pub por: String }
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] pub struct Contraditorio { #[serde(default)] pub rodadas: Vec<Rodada>, #[serde(default)] pub divergencias: Vec<Divergencia> }
impl Contraditorio {
  /// Registra uma rodada com as objeções (lista de (alvo, objeção)); ids "d1", "d2"... sequenciais. Erros: modelo vazio (menos de 2 letras/dígitos); objeção ou alvo vazio; o papel OPOSTO já rodou com o MESMO modelo (comparação sem caixa e sem espaços nas pontas) — juiz e adversário têm de ser modelos diferentes.
  pub fn registrar(&mut self, papel: Papel, modelo: &str, objecoes: &[(String, String)]) -> Result<Vec<String>, String>;
  /// Responde uma divergência. Erros: id inexistente; já respondida; texto com menos de 20 caracteres; `por` vazio; rebater (acolhida=false) com o mesmo modelo que levantou a objeção (quem objetou não se responde).
  pub fn responder(&mut self, id: &str, acolhida: bool, texto: &str, por: &str) -> Result<(), String>;
  pub fn pendentes(&self) -> Vec<&Divergencia>;
  /// O que falta, em frases: "o juiz ainda não rodou", "o adversário ainda não rodou", "N divergência(s) sem resposta: d1, d3". Vazio = contraditório fechado.
  pub fn falta(&self) -> Vec<String>;
  pub fn fechado(&self) -> bool { self.falta().is_empty() }
}
```
Testes: modelos iguais nos dois papéis = erro; rodada sem objeções conta; divergência sem resposta mantém aberto; resposta curta = erro; quem objetou não rebate a própria objeção; fechado depois de juiz + adversário + respostas; serde ida e volta.

## Parte B — edições (JSONL)
1. `crates/zylos-juridico/src/lib.rs`: `pub mod contraditorio;` depois de `pub mod cnj;`.
2. `crates/zylos-juridico/src/ato.rs`: `Ato` ganha `#[serde(default)] pub contraditorio: crate::contraditorio::Contraditorio,` (último campo). Em `manifesto`, depois do bloco da voz: `for f in ato.contraditorio.falta() { falta.push(format!("contraditório: {f}")); }`. `Manifesto` ganha `pub contraditorio_fechado: bool` (preenchido com `ato.contraditorio.fechado()`). Atualize o doc do topo (item 6. Contraditório). Teste no mod de testes: o ato que hoje fica pronto no teste existente passa a exigir as duas rodadas — ajuste o teste existente que espera `pronto` para registrar juiz e adversário com modelos diferentes antes.
3. `crates/zylos-juridico/src/exner.rs`: `Grafo` ganha `#[serde(default)] pub contraditorio: crate::contraditorio::Contraditorio,`. Em `produzir`, o item "contraditório: agentes independentes tentaram derrubar os argumentos" deixa de ser sempre "pendente": se `g.contraditorio.fechado()` vira "observado" com detalhe "juiz e adversário rodaram em modelos diferentes; N divergência(s) respondida(s)"; se houve rodada mas falta algo, "falhou" com as frases de `falta()` unidas por "; "; sem nenhuma rodada continua "pendente". O espelho continua como está.

PROTOCOLO DE RESPOSTA (obrigatório): primeiro o arquivo novo, cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·"; depois uma linha só com "=====EDICOES=====" e as edições, uma por linha em JSONL {"arquivo":"...","antes":"<trecho exato atual e único>","depois":"<novo>"}. Nada além disso.

## crates/zylos-juridico/src/ato.rs (atual, inteiro)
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
//! 4. **Citações**: nenhuma 🔴; cada ⚠️ conferida na fonte, com nota; nenhuma menção que o
//!    verificador não leu; acervo em ordem.
//! 5. **Voz**: sem marca de texto de máquina ([`crate::voz`]).
//!
//! O estado é um JSON simples, para o agente e a pessoa lerem e versionarem.

use serde::{Deserialize, Serialize};

use crate::prova::normaliza;
use crate::verificar::{verificar, Acervo, Veredito};

/// Menor trecho que ancora uma seção no documento.
pub const TRECHO_MINIMO: usize = 24;

/// Erro de uso do arco.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("{0}")]
pub struct ErroAto(pub String);

fn erro<T>(m: impl Into<String>) -> Result<T, ErroAto> {
    Err(ErroAto(m.into()))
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
}

/// Quem registrou está identificado (o modelo, o agente ou uma pessoa): só não pode ser vazio.
fn identificado(por: &str) -> bool {
    por.chars().filter(|c| c.is_alphanumeric()).count() >= 2
}

impl Ato {
    fn tem_questao(&self, q: &str) -> bool {
        self.questoes.iter().any(|x| x.id == q)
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
        if !identificado(por) {
            return erro("diga quem conferiu");
        }
        if nota.trim().chars().count() < 6 {
            return erro("diga o que foi conferido (onde, qual redação)");
        }
        self.conferencias.push(Conferencia {
            citacao: citacao.trim().into(),
            por: por.trim().into(),
            nota: nota.trim().into(),
        });
        Ok(())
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
    pub secoes_sem_ancora: Vec<String>,
    pub citacoes_inexistentes: Vec<String>,
    pub citacoes_a_conferir: Vec<String>,
    pub mencoes_nao_lidas: usize,
    pub acervo_degradado: bool,
    pub voz_pontos: u32,
    /// Tudo verde.
    pub pronto: bool,
    /// O que falta, em frases.
    pub falta: Vec<String>,
}

/// Monta o manifesto do documento contra o estado do ato e o acervo de normas.
pub fn manifesto(ato: &Ato, documento: &str, acervo: &Acervo) -> Manifesto {
    let questoes_pendentes = ato.pendencias();
    let teses_orfas = ato.teses_orfas();
    let secoes_sem_ancora: Vec<String> = ato
        .secoes
        .iter()
        .filter(|s| !secao_ancorada(s, documento))
        .map(|s| s.id.clone())
        .collect();
    let r = verificar(documento, acervo);
    let conferida = |c: &str| ato.conferencias.iter().any(|x| x.citacao == c.trim());
    let mut citacoes_inexistentes = Vec::new();
    let mut citacoes_a_conferir = Vec::new();
    for i in &r.itens {
        match &i.veredito {
            Veredito::Inexistente { .. } => citacoes_inexistentes.push(i.citacao.texto.clone()),
            Veredito::ForaDoCorpus { .. } if !conferida(&i.citacao.texto) => {
                citacoes_a_conferir.push(i.citacao.texto.clone())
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
    if !r.nao_classificadas.is_empty() {
        falta.push(format!(
            "{} menção(ões) que o verificador não leu",
            r.nao_classificadas.len()
        ));
    }
    if r.acervo_degradado {
        falta.push("acervo de normas degradado: a conferência não vale".to_string());
    }
    if voz.pontos > 0 {
        falta.push(format!(
            "marcas de texto de máquina ({} ponto(s))",
            voz.pontos
        ));
    }
    Manifesto {
        portao_aberto: ato.portao_aberto(),
        pronto: falta.is_empty(),
        questoes_pendentes,
        teses_orfas,
        secoes_sem_ancora,
        citacoes_inexistentes,
        citacoes_a_conferir,
        mencoes_nao_lidas: r.nao_classificadas.len(),
        acervo_degradado: r.acervo_degradado,
        voz_pontos: voz.pontos,
        falta,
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
        let m = manifesto(&a, DOC, &acervo());
        assert!(m.pronto, "{:?}", m.falta);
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
        assert!(manifesto(&a, &doc, &acervo()).pronto);
        // Seção que não está no documento.
        let sem = DOC.replace("II - FUNDAMENTAÇÃO", "II. FUNDAMENTOS");
        assert_eq!(manifesto(&a, &sem, &acervo()).secoes_sem_ancora, ["fund"]);
        // Voz de máquina.
        let voz = DOC.replace("Julgo procedente", "Em conclusão, julgo procedente");
        assert!(manifesto(&a, &voz, &acervo()).voz_pontos > 0);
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
## exner.rs (Grafo e o laço das provas pendentes)

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Grafo {
    #[serde(default)]
    pub titulo: Option<String>,
    #[serde(default)]
    pub objetivos: Vec<Objetivo>,
    #[serde(default)]
    pub argumentos: Vec<Argumento>,
    #[serde(default)]
    pub afirmacoes: Vec<Afirmacao>,
    #[serde(default)]
    pub fontes: Vec<Fonte>,
}
            .map(|a| a.trecho.clone())
            .collect::<Vec<_>>()
            .join(", "),
    ));
    for item in [
        "espelho: o agente leu a peça gerada e ela diz o grafo",
        "contraditório: agentes independentes tentaram derrubar os argumentos",
    ] {
        provas.push(Prova {
            item: item.into(),
            estado: "pendente",
            detalhe: "o agente faz e registra; ainda não registrado".into(),
        });
    }
    let estado = if provas
        .iter()
        .all(|p| matches!(p.estado, "observado" | "pendente"))
    {
        "CONFERIDO"
    } else {
        "PARCIAL"
    };
    Produto {
        docx: bytes,
        provas,
        estado,
    }
}

## lib.rs
33:pub mod ato;
34:pub mod audiencia;
35:pub mod autos;
36:pub mod calendario;
37:pub mod caso;
38:pub mod cnj;
39:pub mod datajud;
40:pub mod djen;
41:pub mod exner;
42:pub mod extrair;
43:pub mod normas;
44:pub mod prova;
45:pub mod verificar;
46:pub mod voz;
