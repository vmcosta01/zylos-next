//! F33.10: o host de plugins de skill carrega o componente de exemplo, entrega as funções de
//! `zylos:skill/host` e devolve o host com o que ele viu. Combustível acabado vira erro, não
//! trava o processo.

use std::sync::{Arc, Mutex};

use zylos_sandbox::plugin_skill::{ErroPlugin, HostSkill, PluginSkill};

const DIVISAO: &[u8] = include_bytes!("plugins/divisao.wasm");

#[derive(Default, Clone)]
struct Visto(Arc<Mutex<Vec<String>>>);

impl HostSkill for Visto {
    fn http(&mut self, metodo: &str, url: &str, corpo: &str) -> (u16, String) {
        self.0
            .lock()
            .unwrap()
            .push(format!("{metodo} {url} {corpo}"));
        (202, "{}".into())
    }
    fn email(&mut self, de: &str, para: &[String], _dados: &str) {
        self.0
            .lock()
            .unwrap()
            .push(format!("email {de} -> {}", para.join(",")));
    }
}

#[test]
fn chama_o_plugin_e_repassa_os_efeitos_ao_host() {
    let p = PluginSkill::carregar(DIVISAO).unwrap();
    let visto = Visto::default();
    let (r, _) = p.chamar(
        r#"{"a": 250, "b": 7, "avisar": true}"#,
        Box::new(visto.clone()),
    );
    let json: serde_json::Value = serde_json::from_str(&r.unwrap().unwrap()).unwrap();
    assert_eq!(json, serde_json::json!({"quociente": 35, "resto": 5}));
    assert_eq!(
        *visto.0.lock().unwrap(),
        [
            r#"POST /alertas {"valor":250}"#.to_string(),
            "email zylos@local -> dono@local".to_string()
        ]
    );
    let (r, _) = p.chamar(r#"{"a": 1, "b": 0}"#, Box::new(Visto::default()));
    assert_eq!(
        r.unwrap(),
        Err((
            "ZeroDivisionError".to_string(),
            "division by zero".to_string()
        ))
    );
}

#[test]
fn sem_combustivel_vira_armadilha() {
    let mut p = PluginSkill::carregar(DIVISAO).unwrap();
    p.combustivel = 10;
    let (r, _) = p.chamar(r#"{"a": 1, "b": 1}"#, Box::new(Visto::default()));
    assert!(
        matches!(
            r,
            Err(ErroPlugin::Armadilha(_)) | Err(ErroPlugin::MundoErrado(_))
        ),
        "{r:?}"
    );
}
