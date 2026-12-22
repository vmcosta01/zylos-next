//! 51.6: PR auditável e a fila de revisão medida.
//!
//! Todo PR que o próprio zylos abre leva no corpo um bloco com o plano, o hash da evidência
//! (SHA-256 dos arquivos que a mudança escreve, para conferir que o PR é o que foi registrado)
//! e um rótulo de risco. A fila guarda, por PR, quando abriu, quando recebeu o 1º comentário,
//! quando ficou pronto para revisão, quando saiu e quantas rodadas de revisão teve. O aviso em
//! "o que precisa de você" só sai para PR de risco alto ou para PR parado na fila mais tempo
//! que o histórico.
//!
//! ```text
//! <!-- zylos:auditavel -->
//! **Plano:** corrigir a lista de contas
//! **Hash da evidência:** sha256:ab12…
//! **Risco:** médio
//! <!-- /zylos:auditavel -->
//! ```

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const INICIO: &str = "<!-- zylos:auditavel -->";
pub const FIM: &str = "<!-- /zylos:auditavel -->";

/// Histórico mínimo (PRs que já saíram) para comparar o tempo na fila.
pub const HISTORICO_MINIMO: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Risco {
    Baixo,
    Medio,
    Alto,
}

impl Risco {
    pub fn nome(self) -> &'static str {
        match self {
            Risco::Baixo => "baixo",
            Risco::Medio => "médio",
            Risco::Alto => "alto",
        }
    }

    fn de_nome(s: &str) -> Option<Self> {
        [Risco::Baixo, Risco::Medio, Risco::Alto]
            .into_iter()
            .find(|r| r.nome() == s)
    }
}

/// Teste que já existia muda o que conta como "passou": pede olho humano.
fn e_teste(caminho: &str) -> bool {
    let nome = caminho.rsplit('/').next().unwrap_or(caminho);
    caminho.split('/').any(|p| p == "tests")
        || nome.contains("_test.")
        || nome.contains(".test.")
        || nome.contains(".spec.")
}

/// Rótulo pelos arquivos: superfície (regras, CI, configurações) ou teste → alto; só texto
/// (`.md`, `.txt`, `docs/`) → baixo; o resto → médio. Sem arquivos é baixo.
pub fn risco_dos_caminhos(caminhos: &[String]) -> Risco {
    let so_texto = |c: &String| c.starts_with("docs/") || c.ends_with(".md") || c.ends_with(".txt");
    if caminhos
        .iter()
        .any(|c| crate::olhar::e_superficie(c) || e_teste(c))
    {
        Risco::Alto
    } else if caminhos.iter().all(so_texto) {
        Risco::Baixo
    } else {
        Risco::Medio
    }
}

/// SHA-256 dos arquivos (caminho e conteúdo), em ordem de caminho: a mesma mudança dá o
/// mesmo hash em qualquer máquina.
pub fn hash_evidencia(arquivos: &[(String, String)]) -> String {
    let mut ordem: Vec<&(String, String)> = arquivos.iter().collect();
    ordem.sort_by(|a, b| a.0.cmp(&b.0));
    let mut h = Sha256::new();
    for (caminho, conteudo) in ordem {
        h.update(caminho.as_bytes());
        h.update([0]);
        h.update(conteudo.len().to_le_bytes());
        h.update(conteudo.as_bytes());
    }
    format!("sha256:{}", hex::encode(h.finalize()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bloco {
    pub plano: String,
    pub hash: String,
    pub risco: Risco,
}

/// O bloco para o corpo do PR. O plano vira uma linha só.
pub fn gerar(plano: &str, hash: &str, risco: Risco) -> String {
    let plano = plano.split_whitespace().collect::<Vec<_>>().join(" ");
    format!(
        "{INICIO}\n**Plano:** {plano}\n**Hash da evidência:** {hash}\n**Risco:** {}\n{FIM}\n\n",
        risco.nome()
    )
}

/// O bloco de um PR que escreve estes arquivos: hash e risco saem deles.
pub fn gerar_para(plano: &str, arquivos: &[(String, String)]) -> String {
    let caminhos: Vec<String> = arquivos.iter().map(|(c, _)| c.clone()).collect();
    gerar(
        plano,
        &hash_evidencia(arquivos),
        risco_dos_caminhos(&caminhos),
    )
}

/// Lê o bloco de um corpo de PR; `None` se faltar o bloco ou um dos três campos.
pub fn ler(corpo: &str) -> Option<Bloco> {
    let dentro = corpo.split_once(INICIO)?.1.split_once(FIM)?.0;
    let campo = |nome: &str| {
        dentro
            .lines()
            .find_map(|l| l.trim().strip_prefix(nome))
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    Some(Bloco {
        plano: campo("**Plano:**")?,
        hash: campo("**Hash da evidência:**").filter(|h| h.starts_with("sha256:"))?,
        risco: Risco::de_nome(&campo("**Risco:**")?)?,
    })
}

/// O que a fila sabe de um PR ao longo da vida dele. Instantes em ISO 8601.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medida {
    pub risco: Risco,
    pub aberto_em: String,
    #[serde(default)]
    pub primeiro_comentario_em: Option<String>,
    /// Saiu de rascunho (entrou na fila de revisão).
    #[serde(default)]
    pub pronto_em: Option<String>,
    /// Sumiu da lista de abertos (merge ou fechado).
    #[serde(default)]
    pub saiu_em: Option<String>,
    /// Rodadas de revisão: 1 ao ficar pronto, +1 a cada commit novo depois disso.
    #[serde(default)]
    pub rodadas: u32,
    #[serde(default)]
    pub ultimo_sha: String,
}

impl Medida {
    pub fn nova(risco: Risco, aberto_em: &str) -> Self {
        Medida {
            risco,
            aberto_em: aberto_em.to_string(),
            primeiro_comentario_em: None,
            pronto_em: None,
            saiu_em: None,
            rodadas: 0,
            ultimo_sha: String::new(),
        }
    }

    /// Uma rodada da fila viu o PR aberto.
    pub fn observar(&mut self, rascunho: bool, sha: &str, tem_comentario: bool, agora: &str) {
        // PR reaberto volta para a fila: a saída anterior não vale mais.
        self.saiu_em = None;
        if tem_comentario && self.primeiro_comentario_em.is_none() {
            self.primeiro_comentario_em = Some(agora.to_string());
        }
        if !rascunho && self.pronto_em.is_none() {
            self.pronto_em = Some(agora.to_string());
            self.rodadas = 1;
        } else if !rascunho
            && self.pronto_em.is_some()
            && !self.ultimo_sha.is_empty()
            && self.ultimo_sha != sha
        {
            self.rodadas += 1;
        }
        self.ultimo_sha = sha.to_string();
    }

    /// Horas na fila: de pronto até sair (ou até agora, se ainda aberto).
    pub fn horas_na_fila(&self, agora: &str) -> Option<f64> {
        horas(
            self.pronto_em.as_deref()?,
            self.saiu_em.as_deref().unwrap_or(agora),
        )
    }

    /// Horas da abertura ao 1º comentário.
    pub fn horas_ate_comentario(&self) -> Option<f64> {
        horas(&self.aberto_em, self.primeiro_comentario_em.as_deref()?)
    }
}

fn horas(de: &str, ate: &str) -> Option<f64> {
    let de: DateTime<Utc> = de.parse().ok()?;
    let ate: DateTime<Utc> = ate.parse().ok()?;
    Some(((ate - de).num_seconds().max(0)) as f64 / 3600.0)
}

fn mediana(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    Some(if v.len().is_multiple_of(2) {
        (v[m - 1] + v[m]) / 2.0
    } else {
        v[m]
    })
}

/// Números de um grupo de PRs.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Numeros {
    pub prs: usize,
    pub horas_ate_comentario: Option<f64>,
    pub horas_na_fila: Option<f64>,
    pub rodadas: Option<f64>,
}

fn numeros<'a>(medidas: impl Iterator<Item = &'a Medida>, agora: &str) -> Numeros {
    let v: Vec<&Medida> = medidas.collect();
    Numeros {
        prs: v.len(),
        horas_ate_comentario: mediana(v.iter().filter_map(|m| m.horas_ate_comentario()).collect()),
        horas_na_fila: mediana(v.iter().filter_map(|m| m.horas_na_fila(agora)).collect()),
        rodadas: mediana(
            v.iter()
                .filter(|m| m.rodadas > 0)
                .map(|m| f64::from(m.rodadas))
                .collect(),
        ),
    }
}

/// Medianas de todos os PRs e por risco.
pub fn resumo(medidas: &BTreeMap<u64, Medida>, agora: &str) -> (Numeros, BTreeMap<Risco, Numeros>) {
    let mut por_risco = BTreeMap::new();
    for r in [Risco::Baixo, Risco::Medio, Risco::Alto] {
        let n = numeros(medidas.values().filter(|m| m.risco == r), agora);
        if n.prs > 0 {
            por_risco.insert(r, n);
        }
    }
    (numeros(medidas.values(), agora), por_risco)
}

/// Quantos PRs que já saíram ficam guardados (os mais recentes), para o estado não crescer
/// sem limite.
pub const HISTORICO_MAXIMO: usize = 300;

/// Esquece os PRs que saíram há mais tempo, deixando [`HISTORICO_MAXIMO`].
pub fn podar(medidas: &mut BTreeMap<u64, Medida>) {
    let mut sairam: Vec<(String, u64)> = medidas
        .iter()
        .filter_map(|(n, m)| m.saiu_em.clone().map(|s| (s, *n)))
        .collect();
    if sairam.len() <= HISTORICO_MAXIMO {
        return;
    }
    sairam.sort();
    for (_, n) in &sairam[..sairam.len() - HISTORICO_MAXIMO] {
        medidas.remove(n);
    }
}

/// Texto curto do resumo, para a CLI.
pub fn texto(medidas: &BTreeMap<u64, Medida>, agora: &str) -> String {
    let fmt = |n: &Numeros| {
        let h = |x: Option<f64>| x.map_or("—".to_string(), |v| format!("{v:.1} h"));
        format!(
            "{} PR(s); até o 1º comentário {}; na fila {}; rodadas {}",
            n.prs,
            h(n.horas_ate_comentario),
            h(n.horas_na_fila),
            n.rodadas.map_or("—".to_string(), |v| format!("{v:.1}"))
        )
    };
    let (todos, por_risco) = resumo(medidas, agora);
    let mut linhas = vec![format!("Todos: {}", fmt(&todos))];
    for (r, n) in &por_risco {
        linhas.push(format!("Risco {}: {}", r.nome(), fmt(n)));
    }
    linhas.join("\n")
}

/// Triagem por risco: avisa só PR aberto e pronto que é de risco alto ou que está na fila há
/// mais tempo que o maior tempo de fila do histórico (PRs que já saíram, com pelo menos
/// [`HISTORICO_MINIMO`]). Um aviso por PR.
pub fn avisos(medidas: &BTreeMap<u64, Medida>, agora: &str) -> Vec<String> {
    let historico: Vec<f64> = medidas
        .values()
        .filter(|m| m.saiu_em.is_some())
        .filter_map(|m| m.horas_na_fila(agora))
        .collect();
    let teto = (historico.len() >= HISTORICO_MINIMO)
        .then(|| historico.iter().copied().fold(0.0, f64::max));
    let mut v = vec![];
    for (numero, m) in medidas.iter().filter(|(_, m)| m.saiu_em.is_none()) {
        let Some(h) = m.horas_na_fila(agora) else {
            continue;
        };
        if m.risco == Risco::Alto {
            v.push(format!("#{numero}: risco alto, na fila há {h:.0} h"));
        } else if let Some(t) = teto.filter(|t| h > *t) {
            v.push(format!(
                "#{numero}: na fila há {h:.0} h, mais que o maior tempo do histórico ({t:.0} h)"
            ));
        }
    }
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn risco_pelos_arquivos() {
        assert_eq!(
            risco_dos_caminhos(&s(&["docs/a.md", "README.md"])),
            Risco::Baixo
        );
        assert_eq!(
            risco_dos_caminhos(&s(&["crates/x/src/lib.rs"])),
            Risco::Medio
        );
        assert_eq!(
            risco_dos_caminhos(&s(&["crates/x/tests/laco.rs"])),
            Risco::Alto
        );
        assert_eq!(
            risco_dos_caminhos(&s(&[".github/workflows/ci.yml"])),
            Risco::Alto
        );
        assert_eq!(
            risco_dos_caminhos(&s(&["docs/a.md", "AGENTS.md"])),
            Risco::Alto
        );
        assert_eq!(risco_dos_caminhos(&[]), Risco::Baixo);
    }

    #[test]
    fn hash_nao_depende_da_ordem_e_muda_com_o_conteudo() {
        let a = vec![
            ("a".to_string(), "1".to_string()),
            ("b".to_string(), "2".to_string()),
        ];
        let b = vec![a[1].clone(), a[0].clone()];
        assert_eq!(hash_evidencia(&a), hash_evidencia(&b));
        let c = vec![
            ("a".to_string(), "12".to_string()),
            ("b".to_string(), String::new()),
        ];
        assert_ne!(hash_evidencia(&a), hash_evidencia(&c));
        assert!(hash_evidencia(&a).starts_with("sha256:"));
    }

    #[test]
    fn corpo_gerado_tem_os_tres_campos_e_volta_igual() {
        let hash = hash_evidencia(&[("x.rs".into(), "fn main() {}".into())]);
        let corpo = gerar("corrigir\na lista", &hash, Risco::Medio) + "## resto do corpo";
        let b = ler(&corpo).expect("bloco");
        assert_eq!(b.plano, "corrigir a lista");
        assert_eq!(b.hash, hash);
        assert_eq!(b.risco, Risco::Medio);
        assert_eq!(ler("sem bloco"), None);
        let b = ler(&gerar_para("p", &[("tests/a.rs".into(), "x".into())])).expect("bloco");
        assert_eq!(b.risco, Risco::Alto);
        let sem_hash = format!("{INICIO}\n**Plano:** x\n**Risco:** alto\n{FIM}");
        assert_eq!(ler(&sem_hash), None);
    }

    #[test]
    fn medida_conta_comentario_fila_e_rodadas() {
        let mut m = Medida::nova(Risco::Medio, "2026-12-01T00:00:00Z");
        m.observar(true, "a", false, "2026-12-01T01:00:00Z");
        assert_eq!((m.rodadas, m.pronto_em.as_deref()), (0, None));
        m.observar(false, "a", true, "2026-12-01T02:00:00Z");
        m.observar(false, "a", true, "2026-12-01T03:00:00Z");
        m.observar(false, "b", false, "2026-12-01T04:00:00Z");
        assert_eq!(m.rodadas, 2);
        assert_eq!(m.horas_ate_comentario(), Some(2.0));
        assert_eq!(m.horas_na_fila("2026-12-01T12:00:00Z"), Some(10.0));
        m.saiu_em = Some("2026-12-01T06:00:00Z".into());
        assert_eq!(m.horas_na_fila("2026-12-09T00:00:00Z"), Some(4.0));
        // Reaberto: volta para a fila; commit novo em rascunho não conta rodada.
        m.observar(true, "c", false, "2026-12-02T00:00:00Z");
        assert_eq!((m.saiu_em.as_deref(), m.rodadas), (None, 2));
    }

    #[test]
    fn poda_deixa_os_que_sairam_por_ultimo_e_os_abertos() {
        let mut ms = BTreeMap::new();
        for n in 0..(HISTORICO_MAXIMO as u64 + 3) {
            let mut m = saiu(1);
            m.saiu_em = Some(format!("2026-12-01T00:{:02}:{:02}Z", n / 60, n % 60));
            ms.insert(n, m);
        }
        ms.insert(9999, Medida::nova(Risco::Baixo, "2026-12-01T00:00:00Z"));
        podar(&mut ms);
        assert_eq!(ms.len(), HISTORICO_MAXIMO + 1);
        assert!(!ms.contains_key(&0) && ms.contains_key(&3) && ms.contains_key(&9999));
    }

    fn saiu(horas_fila: u32) -> Medida {
        let mut m = Medida::nova(Risco::Baixo, "2026-12-01T00:00:00Z");
        m.observar(false, "a", true, "2026-12-01T00:00:00Z");
        m.saiu_em = Some(format!("2026-12-01T{horas_fila:02}:00:00Z"));
        m
    }

    #[test]
    fn metrica_sobre_prs_de_exemplo() {
        let mut ms = BTreeMap::new();
        for (n, h) in [(1, 2), (2, 4), (3, 6)] {
            ms.insert(n, saiu(h));
        }
        let mut alto = Medida::nova(Risco::Alto, "2026-12-01T00:00:00Z");
        alto.observar(false, "a", false, "2026-12-01T00:00:00Z");
        ms.insert(4, alto);
        let (todos, por_risco) = resumo(&ms, "2026-12-01T10:00:00Z");
        assert_eq!(todos.prs, 4);
        assert_eq!(todos.horas_na_fila, Some(5.0));
        assert_eq!(por_risco[&Risco::Baixo].horas_na_fila, Some(4.0));
        assert_eq!(por_risco[&Risco::Alto].horas_ate_comentario, None);
        assert!(texto(&ms, "2026-12-01T10:00:00Z").contains("Risco alto: 1 PR(s)"));
    }

    #[test]
    fn aviso_so_para_risco_alto_ou_fila_acima_do_historico() {
        let mut ms = BTreeMap::new();
        for n in 1..=5 {
            ms.insert(n, saiu(n as u32 + 1));
        }
        let aberto = |risco, pronto: &str| {
            let mut m = Medida::nova(risco, "2026-12-02T00:00:00Z");
            m.observar(false, "a", false, pronto);
            m
        };
        ms.insert(10, aberto(Risco::Medio, "2026-12-02T09:00:00Z"));
        ms.insert(11, aberto(Risco::Medio, "2026-12-02T00:00:00Z"));
        ms.insert(12, aberto(Risco::Alto, "2026-12-02T09:00:00Z"));
        let mut rascunho = Medida::nova(Risco::Alto, "2026-12-02T00:00:00Z");
        rascunho.observar(true, "a", false, "2026-12-02T00:00:00Z");
        ms.insert(13, rascunho);
        let v = avisos(&ms, "2026-12-02T10:00:00Z");
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v[0].starts_with("#11: na fila há 10 h"), "{v:?}");
        assert!(v[1].starts_with("#12: risco alto"), "{v:?}");
        // Sem histórico suficiente, tempo de fila sozinho não avisa.
        ms.retain(|n, _| *n >= 10);
        assert_eq!(avisos(&ms, "2026-12-02T10:00:00Z").len(), 1);
    }
}
