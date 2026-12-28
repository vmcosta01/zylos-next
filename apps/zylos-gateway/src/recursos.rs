//! O que nasce desligado no zylos (90.5): o registro e o que a pessoa ligou na tela.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, OnceLock};

use serde::{Deserialize, Serialize};

/// Contam como desligado em qualquer recurso, além de vazio.
const DESLIGADOS: &[&str] = &["0", "nao", "não", "false", "off", "desligado"];

/// Um recurso do registro.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recurso {
    pub id: String,
    pub variavel: String,
    pub botao: bool,
    /// Liga em outra parte de Preferências, e não por variável.
    #[serde(default)]
    pub outra_tela: bool,
    #[serde(default)]
    pub valor: Option<String>,
    #[serde(default)]
    pub desligado: Vec<String>,
    #[serde(default)]
    pub precisa: Vec<String>,
    pub nome_pt: String,
    pub nome_en: String,
    pub faz_pt: String,
    pub faz_en: String,
    pub porque_pt: String,
    pub porque_en: String,
    #[serde(default)]
    pub falta_pt: String,
    #[serde(default)]
    pub falta_en: String,
}

impl Recurso {
    /// Se o valor da variável conta como ligado, sem diferenciar maiúsculas.
    pub fn esta_ligado(&self, valor: Option<&str>) -> bool {
        let v = valor.unwrap_or_default().trim().to_lowercase();
        !v.is_empty() && !DESLIGADOS.contains(&v.as_str()) && !self.desligado.contains(&v)
    }

    /// Os itens de `precisa` sem nenhuma das alternativas (`A|B`) definida.
    pub fn falta_variavel(&self, ler: &dyn Fn(&str) -> Option<String>) -> Vec<&str> {
        self.precisa
            .iter()
            .map(String::as_str)
            .filter(|item| !item.split('|').any(|v| definida(ler(v))))
            .collect()
    }

    /// O valor que a subida põe na variável: só com botão, ligado na tela e sem nada do sistema.
    fn da_tela(&self, ids: &[String], ler: &dyn Fn(&str) -> Option<String>) -> Option<&str> {
        let valor = self.valor.as_deref().filter(|_| self.botao)?;
        (ids.contains(&self.id) && !definida(ler(&self.variavel))).then_some(valor)
    }

    /// Se a variável veio do sistema, e não da tela.
    pub fn do_sistema(&self) -> bool {
        definida(crate::bots_api::ambiente(&self.variavel))
            && !DA_TELA.get().is_some_and(|s| s.contains(&self.id))
    }
}

fn definida(valor: Option<String>) -> bool {
    valor.is_some_and(|v| !v.trim().is_empty())
}

#[derive(Deserialize)]
struct Registro {
    recurso: Vec<Recurso>,
}

static REGISTRO: LazyLock<Vec<Recurso>> =
    LazyLock::new(
        || match toml::from_str::<Registro>(include_str!("../recursos.toml")) {
            Ok(r) => r.recurso,
            Err(e) => {
                tracing::error!(erro = %e, "recursos.toml não lido; a tela fica vazia");
                Vec::new()
            }
        },
    );

/// O registro de recursos.
pub fn registro() -> &'static [Recurso] {
    &REGISTRO
}

/// O que a tela ligou, guardado em `recursos.json`.
#[derive(Default, Serialize, Deserialize)]
struct Ligados {
    #[serde(default)]
    ligados: Vec<String>,
}

/// Os ids ligados na tela; arquivo ausente é vazio.
pub fn ler() -> Result<Vec<String>, String> {
    let texto = match std::fs::read_to_string(crate::dados::caminho("recursos.json")) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("não li recursos.json: {e}")),
    };
    serde_json::from_str::<Ligados>(&texto)
        .map(|l| l.ligados)
        .map_err(|e| format!("recursos.json mal feito: {e}"))
}

/// Liga ou desliga um recurso para a próxima subida e devolve os ids ligados.
pub fn guardar(id: &str, ligado: bool) -> Result<Vec<String>, String> {
    static TRAVA: Mutex<()> = Mutex::new(());
    let _um_por_vez = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let mut ligados = ler()?;
    ligados.retain(|i| i != id && registro().iter().any(|r| &r.id == i));
    if ligado {
        ligados.push(id.to_string());
    }
    let arquivo = crate::dados::caminho("recursos.json");
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta).map_err(|e| format!("não criei a pasta: {e}"))?;
    }
    let corpo = Ligados { ligados };
    let texto = serde_json::to_vec_pretty(&corpo).map_err(|e| e.to_string())?;
    zylos_pensar::escrita_segura::gravar_atomico(&arquivo, &texto, 3)
        .map_err(|e| format!("não gravei recursos.json: {e}"))?;
    Ok(corpo.ligados)
}

/// Os ids cuja variável veio da tela nesta subida.
static DA_TELA: OnceLock<HashSet<String>> = OnceLock::new();

/// Na subida: define a variável de cada recurso ligado na tela. A do sistema manda por cima.
pub fn aplicar() {
    let ids = ler().unwrap_or_else(|e| {
        // O log ainda não existe aqui.
        eprintln!("{e}; nada do que foi ligado na tela vale nesta subida");
        Vec::new()
    });
    let mut da_tela = HashSet::new();
    for r in registro() {
        if let Some(valor) = r.da_tela(&ids, &crate::bots_api::ambiente) {
            std::env::set_var(&r.variavel, valor);
            da_tela.insert(r.id.clone());
        }
    }
    let _ = DA_TELA.set(da_tela);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn um(id: &str) -> &'static Recurso {
        registro().iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn o_registro_esta_completo() {
        assert!(registro().len() > 40);
        let mut vistos = HashSet::new();
        for r in registro() {
            assert!(
                vistos.insert(&r.id) && vistos.insert(&r.variavel),
                "{}",
                r.id
            );
            for t in [
                &r.nome_pt,
                &r.nome_en,
                &r.faz_pt,
                &r.faz_en,
                &r.porque_pt,
                &r.porque_en,
            ] {
                assert!(!t.is_empty() && t.chars().count() <= 140, "{}: {t}", r.id);
            }
            assert_eq!(r.falta_pt.is_empty(), r.falta_en.is_empty(), "{}", r.id);
            assert!(r.botao || !r.falta_pt.is_empty(), "{}", r.id);
            assert_eq!(r.botao, r.valor.is_some(), "{}", r.id);
            assert!(!(r.botao && r.outra_tela), "{}", r.id);
            assert!(!r.botao || r.esta_ligado(r.valor.as_deref()), "{}", r.id);
        }
    }

    #[test]
    fn o_que_conta_como_ligado() {
        let r = um("sigilo-bloquear");
        assert!(r.esta_ligado(Some("bloquear")));
        for v in [None, Some(" "), Some("0"), Some("NÃO"), Some("Avisar")] {
            assert!(!r.esta_ligado(v), "{v:?}");
        }
    }

    #[test]
    fn a_variavel_do_sistema_manda_e_so_botao_vale() {
        let ids = ["lembranca".to_string(), "ver-a-tela".to_string()];
        assert_eq!(um("lembranca").da_tela(&ids, &|_| None), Some("1"));
        assert_eq!(um("lembranca").da_tela(&ids, &|_| Some("0".into())), None);
        assert_eq!(um("ver-a-tela").da_tela(&ids, &|_| None), None);
        assert_eq!(um("anti-sorte").da_tela(&ids, &|_| None), None);
    }

    #[test]
    fn basta_uma_das_alternativas() {
        let r = um("correcao-automatica");
        assert_eq!(r.falta_variavel(&|_| None).len(), 1);
        let tem = |n: &str| (n == "ZYLOS_EVOLUCAO_BOT").then(|| "ajudante".to_string());
        assert!(r.falta_variavel(&tem).is_empty());
    }
}
