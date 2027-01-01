//! F100.2: os avisos e erros recentes do próprio gateway, para o zylos achar a causa de um problema.
//!
//! Uma camada do `tracing` guarda WARN e ERROR, já sem chaves e e-mails, na memória e em
//! `<dados>/avisos-do-sistema.jsonl`: sobrevivem a uma queda. Nada sai do computador por aqui.

use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::{layer::Context, Layer};

/// Quantos avisos ficam guardados.
pub const MAX_AVISOS: usize = 500;
/// Tamanho do arquivo que pede regravação só com os avisos guardados.
const MAX_BYTES: u64 = 2 << 20;
const MAX_TEXTO: usize = 600;

/// Um aviso ou erro do gateway.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Aviso {
    pub em: DateTime<Utc>,
    /// `ERROR` ou `WARN`.
    pub nivel: String,
    /// A parte do zylos que avisou.
    pub alvo: String,
    pub texto: String,
}

/// Os avisos guardados, na memória e em arquivo.
pub struct Avisos {
    fila: Mutex<VecDeque<Aviso>>,
    arquivo: Option<PathBuf>,
}

impl Avisos {
    /// Começa com o que o arquivo já tinha; linha estragada é pulada.
    pub fn novo(arquivo: Option<PathBuf>) -> Self {
        let bruto = arquivo
            .as_deref()
            .and_then(|a| std::fs::read(a).ok())
            .unwrap_or_default();
        let mut fila: VecDeque<Aviso> = String::from_utf8_lossy(&bruto)
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        fila.drain(..fila.len().saturating_sub(MAX_AVISOS));
        Self {
            fila: Mutex::new(fila),
            arquivo,
        }
    }

    /// Guarda um aviso. Falha de disco é engolida: avisar dela aqui viraria um laço.
    pub fn guardar(&self, mut a: Aviso) {
        if let Some((fim, _)) = a.texto.char_indices().nth(MAX_TEXTO) {
            a.texto.truncate(fim);
        }
        let mut fila = self.fila.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(arquivo) = &self.arquivo {
            let _ = acrescentar(arquivo, &a);
        }
        fila.push_back(a);
        if fila.len() > MAX_AVISOS {
            fila.pop_front();
        }
        if let Some(arquivo) = &self.arquivo {
            if std::fs::metadata(arquivo).is_ok_and(|m| m.len() > MAX_BYTES) {
                let _ = regravar(arquivo, &fila);
            }
        }
    }

    /// Os avisos a partir de um instante, do mais velho ao mais novo.
    pub fn desde(&self, desde: DateTime<Utc>) -> Vec<Aviso> {
        let fila = self.fila.lock().unwrap_or_else(|p| p.into_inner());
        fila.iter().filter(|a| a.em >= desde).cloned().collect()
    }
}

fn acrescentar(arquivo: &Path, a: &Aviso) -> std::io::Result<()> {
    let linha = serde_json::to_string(a)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(arquivo)?;
    f.write_all(format!("{linha}\n").as_bytes())
}

fn regravar(arquivo: &Path, fila: &VecDeque<Aviso>) -> std::io::Result<()> {
    let mut tudo = String::new();
    for a in fila {
        tudo.push_str(&serde_json::to_string(a)?);
        tudo.push('\n');
    }
    let novo = arquivo.with_extension("novo");
    std::fs::write(&novo, tudo)?;
    std::fs::rename(&novo, arquivo)
}

/// O mesmo aviso, contado.
#[derive(Debug, Clone, Serialize)]
pub struct Grupo {
    pub nivel: String,
    pub alvo: String,
    /// O texto do mais recente.
    pub texto: String,
    pub vezes: usize,
    pub primeiro: DateTime<Utc>,
    pub ultimo: DateTime<Utc>,
}

/// Junta os avisos que só mudam nos números. Erros primeiro, depois os que mais se repetem.
pub fn agrupar(avisos: &[Aviso]) -> Vec<Grupo> {
    let mut mapa: HashMap<(&str, &str, String), Grupo> = HashMap::new();
    for a in avisos {
        let g = mapa
            .entry((&a.nivel, &a.alvo, sem_numeros(&a.texto)))
            .or_insert_with(|| Grupo {
                nivel: a.nivel.clone(),
                alvo: a.alvo.clone(),
                texto: a.texto.clone(),
                vezes: 0,
                primeiro: a.em,
                ultimo: a.em,
            });
        g.vezes += 1;
        g.primeiro = g.primeiro.min(a.em);
        if a.em >= g.ultimo {
            g.ultimo = a.em;
            g.texto.clone_from(&a.texto);
        }
    }
    let mut grupos: Vec<Grupo> = mapa.into_values().collect();
    grupos.sort_by_key(|g| {
        let aviso = g.nivel != "ERROR";
        (
            aviso,
            std::cmp::Reverse(g.vezes),
            std::cmp::Reverse(g.ultimo),
        )
    });
    grupos
}

fn sem_numeros(texto: &str) -> String {
    let mut s = String::with_capacity(texto.len());
    for c in texto.chars() {
        if !c.is_ascii_digit() {
            s.push(c);
        } else if !s.ends_with('#') {
            s.push('#');
        }
    }
    s
}

#[derive(Default)]
struct Visitador {
    mensagem: String,
    campos: String,
}

impl Visit for Visitador {
    fn record_debug(&mut self, campo: &Field, valor: &dyn std::fmt::Debug) {
        if campo.name() == "message" {
            self.mensagem = format!("{valor:?}");
        } else {
            self.campos
                .push_str(&format!(" {}={valor:?}", campo.name()));
        }
    }
}

/// A camada do `tracing` que alimenta os [`Avisos`].
pub struct Camada(pub Arc<Avisos>);

impl<S: Subscriber> Layer<S> for Camada {
    fn on_event(&self, evento: &Event<'_>, _ctx: Context<'_, S>) {
        let meta = evento.metadata();
        if *meta.level() > Level::WARN {
            return;
        }
        let mut v = Visitador::default();
        evento.record(&mut v);
        let texto = zylos_sentinel::sanitize_for_output(&format!("{}{}", v.mensagem, v.campos));
        self.0.guardar(Aviso {
            em: Utc::now(),
            nivel: meta.level().to_string(),
            alvo: meta.target().to_string(),
            texto: texto.replace(['\n', '\r'], " "),
        });
    }
}

/// Os avisos deste gateway.
pub fn globais() -> Arc<Avisos> {
    static GLOBAIS: OnceLock<Arc<Avisos>> = OnceLock::new();
    GLOBAIS
        .get_or_init(|| {
            let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
            let _ = std::fs::create_dir_all(&pasta);
            Arc::new(Avisos::novo(Some(pasta.join("avisos-do-sistema.jsonl"))))
        })
        .clone()
}

#[cfg(test)]
mod testes {
    use super::*;
    use tracing_subscriber::layer::SubscriberExt;

    fn aviso(nivel: &str, texto: &str, minuto: i64) -> Aviso {
        Aviso {
            em: DateTime::UNIX_EPOCH + chrono::Duration::minutes(minuto),
            nivel: nivel.into(),
            alvo: "rede".into(),
            texto: texto.into(),
        }
    }

    #[test]
    fn agrupa_o_que_so_muda_no_numero_e_poe_o_erro_primeiro() {
        let g = agrupar(&[
            aviso("WARN", "falha 42 na porta 8080", 0),
            aviso("WARN", "falha 9 na porta 90", 1),
            aviso("WARN", "outro problema", 2),
            aviso("ERROR", "falha 7 na porta 1", 2),
        ]);
        let vistos: Vec<_> = g.iter().map(|g| (g.texto.as_str(), g.vezes)).collect();
        assert_eq!(
            vistos,
            [
                ("falha 7 na porta 1", 1),
                ("falha 9 na porta 90", 2),
                ("outro problema", 1)
            ]
        );
        assert_eq!(g[1].ultimo - g[1].primeiro, chrono::Duration::minutes(1));
    }

    #[test]
    fn sobrevive_a_queda_e_pula_linha_estragada() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("avisos.jsonl");
        Avisos::novo(Some(arq.clone())).guardar(aviso("ERROR", "primeiro", 0));
        let mut f = std::fs::OpenOptions::new().append(true).open(&arq).unwrap();
        f.write_all(b"lixo \xff\n").unwrap();
        drop(f);
        let b = Avisos::novo(Some(arq));
        b.guardar(aviso("WARN", "segundo", 1));
        let textos: Vec<_> = b
            .desde(DateTime::UNIX_EPOCH)
            .into_iter()
            .map(|a| a.texto)
            .collect();
        assert_eq!(textos, ["primeiro", "segundo"]);
    }

    #[test]
    fn tem_teto_na_memoria_e_no_arquivo() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("avisos.jsonl");
        let a = Avisos::novo(Some(arq.clone()));
        let grande = "🦀".repeat(4000);
        for i in 0..MAX_AVISOS * 2 {
            a.guardar(aviso("WARN", &format!("{i} {grande}"), 0));
        }
        let todos = a.desde(DateTime::UNIX_EPOCH);
        assert_eq!(todos.len(), MAX_AVISOS);
        assert!(todos[0].texto.starts_with("500 "));
        assert!(std::fs::metadata(&arq).unwrap().len() <= MAX_BYTES);
        assert_eq!(Avisos::novo(Some(arq)).desde(DateTime::UNIX_EPOCH), todos);
    }

    #[test]
    fn a_camada_guarda_aviso_e_erro_sem_a_chave() {
        let avisos = Arc::new(Avisos::novo(None));
        let s = tracing_subscriber::registry().with(Camada(avisos.clone()));
        tracing::subscriber::with_default(s, || {
            tracing::info!("não interessa");
            tracing::warn!("falha token=abc123");
            tracing::error!(erro = "caiu\nfeio", "deu ruim");
        });
        let v: Vec<_> = avisos
            .desde(DateTime::UNIX_EPOCH)
            .into_iter()
            .map(|a| (a.nivel, a.texto))
            .collect();
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v[0].1.contains("[REDACTED]") && !v[0].1.contains("abc123"));
        assert_eq!(v[1].0, "ERROR");
        assert!(v[1].1.starts_with("deu ruim erro="), "{v:?}");
    }
}
