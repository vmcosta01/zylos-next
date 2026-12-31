//! Estado que a fila guarda entre uma rodada e outra (arquivo JSON na pasta de dados):
//! os "sim" do Victor, os checks já rodados de novo, o gasto do dia e o último merge.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Um "sim" do Victor para um PR. Vale só para o commit que ele viu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sim {
    pub numero: u64,
    /// Commit aprovado. Push novo de outra pessoa invalida o sim.
    pub sha: String,
    /// De onde veio: "cockpit", "telegram", "cli".
    pub canal: String,
    pub quando: String,
}

/// Achado que um revisor deu como resolvido, com o head do PR naquela rodada (F58.3): um push
/// depois disso que mexe em arquivo de superfície reabre o achado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AchadoResolvido {
    pub achado: crate::achados::Achado,
    pub sha: String,
}

/// Merge feito pela fila, para conferir se o master continuou verde.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeFeito {
    pub numero: u64,
    /// Commit do merge no master.
    pub sha: String,
    pub quando: String,
    /// Já foi conferido (verde) ou já teve reversão aberta.
    pub conferido: bool,
    /// Defeito 111: PR que entrou no trem. O CI do master só roda no último commit do envio, e o
    /// resultado dele vale para o trem inteiro.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_do_ci: Option<String>,
    /// Ramo a apagar quando a forja reconhecer que o PR do trem entrou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramo_a_apagar: Option<String>,
}

/// PR verde esperando o sim do Victor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedido {
    pub numero: u64,
    /// Commit que estava verde quando o pedido foi feito.
    pub sha: String,
    /// Título do PR na hora do pedido.
    pub titulo: String,
    /// Por que precisa do sim (motivos das regras).
    pub motivos: Vec<String>,
    /// Rodada em que o pedido foi visto pela última vez (ISO 8601).
    pub quando: String,
}

/// PR vigiado até a data (F47.10); `enviar` = veio do /enviar e tem sim, que sai junto no fim
/// do prazo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vigia {
    /// RFC 3339.
    pub ate: String,
    pub enviar: bool,
}

/// Tudo o que persiste.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    #[serde(default)]
    pub sims: BTreeMap<u64, Sim>,
    /// Chaves `sha:nome do check` já rodadas de novo.
    #[serde(default)]
    pub reruns: BTreeSet<String>,
    /// Dia (AAAA-MM-DD) → gasto em dólares com modelos (investigador, revisor de conflito).
    #[serde(default)]
    pub gasto: BTreeMap<String, f64>,
    #[serde(default)]
    pub merges: Vec<MergeFeito>,
    /// Avisos já mandados (`numero:sha:tipo`), para não repetir a cada rodada.
    #[serde(default)]
    pub avisados: BTreeSet<String>,
    /// Revisões duplas (autor + auditor) por `numero:sha` (F39.9).
    #[serde(default)]
    pub revisoes: BTreeMap<String, crate::revisao::RegistroRevisao>,
    /// D.10: a terceira revisão dos rascunhos do próprio zylos, pela mesma chave.
    #[serde(default)]
    pub terceiras: BTreeMap<String, crate::revisao::Parecer>,
    /// PRs verdes esperando o sim, refeito a cada rodada (o cockpit lista daqui).
    #[serde(default)]
    pub pedidos: BTreeMap<u64, Pedido>,
    /// Commit do master que congelou a fila por estar vermelho (54.14). `None` = fila andando.
    #[serde(default)]
    pub congelada: Option<String>,
    /// Último commit verde de cada PR aberto, para a regra da árvore (54.11).
    #[serde(default)]
    pub verdes: BTreeMap<u64, String>,
    /// PRs vigiados até uma data, por número (F47.10).
    #[serde(default)]
    pub vigias: BTreeMap<u64, Vigia>,
    /// Registro de testes instáveis (54.12): nome → quantas vezes falhou e passou na nova
    /// tentativa. O pior é avisado uma vez por dia, para corrigir a causa de verdade.
    #[serde(default)]
    pub instaveis: BTreeMap<String, u32>,
    /// Achados da revisão de código ainda abertos, por PR e id (F58.9). Só fecham quando um
    /// revisor os dá como resolvidos; uma rodada que não fala deles não fecha nada.
    #[serde(default)]
    pub achados_abertos: BTreeMap<u64, BTreeMap<String, crate::achados::Achado>>,
    /// 48.2: achados que uma pessoa rejeitou; não voltam iguais nas revisões seguintes.
    #[serde(default)]
    pub licoes_revisao: Vec<crate::licoes::LicaoRevisao>,
    /// Achados resolvidos por PR e id (F58.3), para reabrir se a superfície mudar depois.
    #[serde(default)]
    pub achados_resolvidos: BTreeMap<u64, BTreeMap<String, AchadoResolvido>>,
    /// F50.4: laço de revisão de cada PR (rodadas, limpas seguidas, consertos da última rodada).
    #[serde(default)]
    pub lacos: BTreeMap<u64, crate::laco::Laco>,
    /// F50.3: contestações do autor esperando a próxima rodada: PR → id do achado → motivo.
    #[serde(default)]
    pub contestacoes: BTreeMap<u64, BTreeMap<String, String>>,
    /// 51.6: vida de cada PR na fila de revisão (abertura, 1º comentário, fila, rodadas).
    #[serde(default)]
    pub medidas: BTreeMap<u64, crate::auditavel::Medida>,
    /// 79.2: CI parado na fila sem começar, por chave `"{sha}:{execucao}"`.
    #[serde(default)]
    pub ci_parado: BTreeMap<String, crate::ci_parado::Parado>,
    /// 79.2: `"{sha}:{execucao}"` de execuções que a fila cancelou por prazo e vai repetir uma vez.
    #[serde(default)]
    pub canceladas: BTreeSet<String>,
    /// Reversões que a própria fila abriu: não trazem registro, para o master voltar logo ao verde.
    #[serde(default)]
    pub reversoes: BTreeSet<u64>,
    /// Execução → o primeiro PR que ela fez.
    #[serde(default)]
    pub execucoes: BTreeMap<String, u64>,
    /// 54.11: PRs que entraram e ainda não têm PR de carimbo, com o título (defeito 251).
    #[serde(default)]
    pub sem_carimbo: BTreeMap<u64, String>,
}

impl Estado {
    /// Lê o estado; arquivo ausente vira estado vazio.
    pub fn ler(caminho: &Path) -> std::io::Result<Self> {
        match std::fs::read_to_string(caminho) {
            Ok(t) => serde_json::from_str(&t)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Estado::default()),
            Err(e) => Err(e),
        }
    }

    /// Grava de forma atômica (arquivo temporário + rename).
    pub fn gravar(&self, caminho: &Path) -> std::io::Result<()> {
        if let Some(p) = caminho.parent() {
            std::fs::create_dir_all(p)?;
        }
        // Nome único: a CLI e o gateway podem gravar ao mesmo tempo sem um renomear o arquivo
        // pela metade do outro.
        let unico = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp: PathBuf =
            caminho.with_extension(format!("json.{}.{unico}.tmp", std::process::id()));
        let t = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(&tmp, t)?;
        std::fs::rename(tmp, caminho)
    }

    /// Registra a execução no primeiro PR que ela fez. Devolve o PR anterior quando a execução
    /// já tinha outro PR; `None` na primeira vez ou quando é o mesmo PR.
    pub fn outro_pr_da_execucao(&mut self, execucao: &str, pr: u64) -> Option<u64> {
        match self.execucoes.get(execucao) {
            Some(&anterior) if anterior != pr => Some(anterior),
            Some(_) => None,
            None => {
                self.execucoes.insert(execucao.to_string(), pr);
                None
            }
        }
    }

    /// Registra o sim do Victor para o commit atual do PR.
    pub fn dar_sim(&mut self, numero: u64, sha: &str, canal: &str, quando: &str) {
        self.sims.insert(
            numero,
            Sim {
                numero,
                sha: sha.to_string(),
                canal: canal.to_string(),
                quando: quando.to_string(),
            },
        );
    }

    /// O PR tem sim para exatamente este commit?
    pub fn tem_sim(&self, numero: u64, sha: &str) -> bool {
        self.sims.get(&numero).is_some_and(|s| s.sha == sha)
    }

    /// O próprio zylos atualizou o ramo com o master (só merge do master e conflito simples):
    /// o sim passa para o commit novo. Só passa se o sim era do commit anterior.
    pub fn transferir_sim(&mut self, numero: u64, de: &str, para: &str) {
        if let Some(s) = self.sims.get_mut(&numero) {
            if s.sha == de {
                s.sha = para.to_string();
            }
        }
    }

    /// Gasto de hoje.
    pub fn gasto_do_dia(&self, dia: &str) -> f64 {
        self.gasto.get(dia).copied().unwrap_or(0.0)
    }

    /// Soma um gasto no dia e apaga dias com mais de 30 entradas antigas.
    pub fn gastar(&mut self, dia: &str, usd: f64) {
        *self.gasto.entry(dia.to_string()).or_default() += usd.max(0.0);
        while self.gasto.len() > 30 {
            let primeiro = self.gasto.keys().next().cloned();
            if let Some(k) = primeiro {
                self.gasto.remove(&k);
            }
        }
    }

    /// Vigia o PR até a data; com `enviar`, o sim sai junto no fim do prazo.
    pub fn vigiar(&mut self, numero: u64, ate: &str, enviar: bool) {
        self.vigias.insert(
            numero,
            Vigia {
                ate: ate.to_string(),
                enviar,
            },
        );
    }

    /// Tira os vigias vencidos (`ate` <= agora; `ate` ilegível conta como vencido).
    /// Os que têm `enviar` perdem também o sim. Devolve os números tirados, em ordem.
    pub fn podar_vigias(&mut self, agora: &str) -> Vec<u64> {
        // Relógio ilegível não poda nada (senão todo vigia viraria vencido de uma vez).
        let Ok(agora) = chrono::DateTime::parse_from_rfc3339(agora) else {
            return Vec::new();
        };
        let mut vencidos = Vec::new();
        self.vigias.retain(|n, v| {
            let venceu = chrono::DateTime::parse_from_rfc3339(&v.ate).map_or(true, |a| a <= agora);
            if venceu {
                vencidos.push(*n);
                if v.enviar {
                    self.sims.remove(n);
                }
            }
            !venceu
        });
        vencidos
    }

    /// Marca um aviso como mandado. Devolve `true` se é a primeira vez.
    pub fn avisar_uma_vez(&mut self, chave: String) -> bool {
        self.avisados.insert(chave)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_vale_so_para_o_commit_aprovado() {
        let mut e = Estado::default();
        e.dar_sim(7, "aaa", "cli", "2026-12-03T10:00:00Z");
        assert!(e.tem_sim(7, "aaa"));
        assert!(!e.tem_sim(7, "bbb"));
        e.transferir_sim(7, "zzz", "bbb");
        assert!(
            !e.tem_sim(7, "bbb"),
            "não transfere de commit que não era o aprovado"
        );
        e.transferir_sim(7, "aaa", "bbb");
        assert!(e.tem_sim(7, "bbb"));
    }

    #[test]
    fn grava_e_le_de_volta() {
        let d = tempfile::tempdir().unwrap();
        let c = d.path().join("prs/estado.json");
        assert_eq!(Estado::ler(&c).unwrap(), Estado::default());
        let mut e = Estado::default();
        e.gastar("2026-12-03", 0.25);
        e.reruns.insert("abc:Testes".into());
        e.gravar(&c).unwrap();
        assert_eq!(Estado::ler(&c).unwrap(), e);
    }

    #[test]
    fn vigia_vencido_sai_e_prazo_fica() {
        let mut e = Estado::default();
        e.dar_sim(7, "aaa", "cli", "t");
        e.dar_sim(8, "bbb", "cli", "t");
        e.vigiar(7, "2026-12-01T00:00:00Z", true);
        e.vigiar(8, "2026-12-31T00:00:00Z", false);
        e.vigiar(9, "nao-e-data", false);
        assert_eq!(e.podar_vigias("2026-12-10T00:00:00Z"), vec![7, 9]);
        assert!(!e.tem_sim(7, "aaa"), "sim sai junto com o vigia do /enviar");
        assert!(e.tem_sim(8, "bbb"), "sim de PR sem vigia vencido fica");
        assert_eq!(e.vigias.keys().collect::<Vec<_>>(), vec![&8]);
        assert!(e.podar_vigias("relogio quebrado").is_empty());
        assert!(e.vigias.contains_key(&8));
    }

    #[test]
    fn gasto_guarda_so_30_dias() {
        let mut e = Estado::default();
        for d in 1..=40 {
            e.gastar(&format!("2026-11-{d:02}"), 1.0);
        }
        assert_eq!(e.gasto.len(), 30);
    }
}
