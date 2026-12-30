//! F56.1: os conectores aceitos de uma rotina viram um mod (F41).
//!
//! O mesmo `conector-site.wasm` (crates/zylos-mods/exemplos/conector-site) serve para
//! qualquer rotina: aqui só escrevemos a pasta do mod com o `mod.toml` (uma ferramenta por
//! conector, rede só nos sites que eles chamam), o `conector.json` (pedidos gravados e o
//! registro de verificação) e o wasm. Depois a pessoa assina e aprova como qualquer mod.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::bail;
use serde::Serialize;
use serde_json::{json, Value};
use zylos_browser::conector::{aceito, Conector, Parametro, TipoParametro, Verificacao};

/// O mod genérico pronto; para refazer: `zylos-cli mods compilar
/// crates/zylos-mods/exemplos/conector-site` e copiar o `mod.wasm` para `prontos/`.
pub const WASM_CONECTOR_SITE: &[u8] =
    include_bytes!("../../../crates/zylos-mods/prontos/conector-site.wasm");

const ARQUIVO_CONECTOR: &str = "conector.json";

/// "site-" + a rotina em minúsculas, só com letras, números e '-' (até 40 caracteres).
/// Uma rotina sem nenhum desses caracteres vira "site-rotina". Nome que não coube termina com um
/// resumo do nome inteiro: duas rotinas compridas não podem dividir a mesma pasta (276).
pub fn nome_do_mod(rotina: &str) -> String {
    let limpo: String = rotina
        .to_lowercase()
        .chars()
        .map(|c| if c == '_' { '-' } else { c })
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
        .collect();
    let limpo = if limpo.trim_matches('-').is_empty() {
        "rotina".to_string()
    } else {
        limpo
    };
    let nome = format!("site-{limpo}");
    if nome.len() <= 40 {
        return nome;
    }
    let resumo = zylos_evolucao::linha_base::hash(rotina.as_bytes());
    format!("{}-{}", nome[..31].trim_end_matches('-'), &resumo[..8])
}

fn ferramenta(c: &Conector) -> String {
    format!("site.{}", c.nome)
}

/// Esquema dos argumentos: todos os parâmetros são obrigatórios.
fn esquema(c: &Conector) -> String {
    let propriedades: BTreeMap<&str, Value> = c
        .parametros
        .iter()
        .map(|p| {
            let tipo = match p.tipo {
                TipoParametro::Texto => "string",
                TipoParametro::Numero => "number",
                TipoParametro::Booleano => "boolean",
            };
            (
                p.nome.as_str(),
                json!({"type": tipo, "description": format!("exemplo: {}", p.exemplo)}),
            )
        })
        .collect();
    let obrigatorios: Vec<&str> = c.parametros.iter().map(|p| p.nome.as_str()).collect();
    json!({"type": "object", "properties": propriedades, "required": obrigatorios}).to_string()
}

#[derive(Serialize)]
struct ModToml {
    api: u32,
    nome: String,
    versao: u64,
    autor: String,
    descricao: String,
    wasm: String,
    permissoes: PermissoesToml,
    ferramenta: Vec<FerramentaToml>,
}

#[derive(Serialize)]
struct PermissoesToml {
    rede: Vec<String>,
    ler: Vec<String>,
    ferramentas: Vec<String>,
}

#[derive(Serialize)]
struct FerramentaToml {
    nome: String,
    descricao: String,
    esquema: String,
}

/// Um conector no `conector.json`, com o registro de verificação junto.
#[derive(Serialize)]
struct ConectorArquivo<'a> {
    ferramenta: String,
    metodo: &'a str,
    url_modelo: &'a str,
    cabecalhos: &'a [(String, String)],
    corpo_modelo: Option<&'a str>,
    parametros: &'a [Parametro],
    verificacoes: &'a [Verificacao],
}

/// Escreve `pasta_mods/<nome_do_mod>` com os conectores aceitos, sem credencial e em https.
/// Devolve a pasta e um aviso para cada conector que ficou de fora.
pub fn empacotar(
    rotina: &str,
    conectores: &[Conector],
    pasta_mods: &Path,
) -> anyhow::Result<(PathBuf, Vec<String>)> {
    let mut avisos = Vec::new();
    let mut usados = Vec::new();
    let mut hosts: Vec<String> = Vec::new();
    for c in conectores {
        if !aceito(c) {
            avisos.push(format!(
                "{}: ficou de fora, ainda não foi verificado e aprovado",
                c.nome
            ));
            continue;
        }
        if !c.credenciais.is_empty() {
            avisos.push(format!(
                "{}: ficou de fora, precisa de credencial e o mod não leva segredos",
                c.nome
            ));
            continue;
        }
        // Defesa: um conectores.json editado à mão pode trazer cabeçalho de segredo.
        if let Err(e) = zylos_mods::conferir_cabecalhos(&c.cabecalhos) {
            avisos.push(format!("{}: ficou de fora, {e}", c.nome));
            continue;
        }
        let host = reqwest::Url::parse(&c.url_modelo)
            .ok()
            .filter(|u| u.scheme() == "https")
            .and_then(|u| u.host_str().map(str::to_string));
        let Some(host) = host else {
            avisos.push(format!(
                "{}: ficou de fora, o mod só chama sites em https",
                c.nome
            ));
            continue;
        };
        if !hosts.contains(&host) {
            hosts.push(host);
        }
        usados.push(c);
    }
    if usados.is_empty() {
        bail!(
            "a rotina {rotina} não tem conector aceito, sem credencial e em https para virar mod"
        );
    }

    let nome = nome_do_mod(rotina);
    let pasta = pasta_mods.join(&nome);
    std::fs::create_dir_all(&pasta)?;

    let toml_mod = ModToml {
        api: 1,
        nome,
        versao: 1,
        autor: "zylos rotina".into(),
        descricao: format!("Conectores da rotina {rotina} (F56.1)"),
        wasm: "mod.wasm".into(),
        permissoes: PermissoesToml {
            rede: hosts,
            ler: vec![format!("mod:{ARQUIVO_CONECTOR}")],
            ferramentas: usados.iter().map(|c| ferramenta(c)).collect(),
        },
        ferramenta: usados
            .iter()
            .map(|c| FerramentaToml {
                nome: ferramenta(c),
                descricao: c.descricao.clone(),
                esquema: esquema(c),
            })
            .collect(),
    };
    std::fs::write(pasta.join("mod.toml"), toml::to_string(&toml_mod)?)?;

    let arquivo: Vec<ConectorArquivo> = usados
        .iter()
        .map(|c| ConectorArquivo {
            ferramenta: ferramenta(c),
            metodo: &c.metodo,
            url_modelo: &c.url_modelo,
            cabecalhos: &c.cabecalhos,
            corpo_modelo: c.corpo_modelo.as_deref(),
            parametros: &c.parametros,
            verificacoes: &c.verificacoes,
        })
        .collect();
    std::fs::write(
        pasta.join(ARQUIVO_CONECTOR),
        serde_json::to_string_pretty(&json!({ "conectores": arquivo }))?,
    )?;
    std::fs::write(pasta.join("mod.wasm"), WASM_CONECTOR_SITE)?;

    // A mesma leitura do gerente de mods: se o mod.toml saiu errado, falha aqui.
    zylos_mods::pacote::ler_pasta(&pasta).map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok((pasta, avisos))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use std::sync::{Arc, Mutex};
    use tempfile::tempdir;
    use zylos_assinatura::Chave;
    use zylos_browser::conector::Forma;
    use zylos_mods::aprovacao::ARQUIVO_APROVACOES;
    use zylos_mods::{Aprovacoes, ClienteHttp, Gerente, Opcoes};

    type Pedido = (String, String, Vec<(String, String)>, String);

    /// Dois sites simulados: guarda os pedidos e responde por site.
    #[derive(Default)]
    struct SitesFalsos {
        pedidos: Mutex<Vec<Pedido>>,
    }

    impl ClienteHttp for SitesFalsos {
        fn pedir(&self, metodo: &str, url: &str, corpo: &str) -> Result<(u16, String), String> {
            self.pedir_com(metodo, url, &[], corpo)
        }

        fn pedir_com(
            &self,
            metodo: &str,
            url: &str,
            cabecalhos: &[(String, String)],
            corpo: &str,
        ) -> Result<(u16, String), String> {
            self.pedidos.lock().unwrap().push((
                metodo.into(),
                url.into(),
                cabecalhos.to_vec(),
                corpo.into(),
            ));
            let resposta = if url.starts_with("https://site-a.test/") {
                r#"{"achados":["x"]}"#
            } else {
                r#"{"ok":true}"#
            };
            Ok((200, resposta.into()))
        }
    }

    fn aprovado() -> Vec<Verificacao> {
        vec![Verificacao {
            quando: "2026-12-16T00:00:00Z".into(),
            status_obtido: 200,
            diferencas: vec![],
            aprovado_por: Some("victor".into()),
        }]
    }

    fn conector(nome: &str, metodo: &str, url: &str, p: (&str, TipoParametro)) -> Conector {
        Conector {
            nome: nome.into(),
            descricao: format!("Repete {nome}"),
            metodo: metodo.into(),
            url_modelo: url.into(),
            cabecalhos: vec![],
            corpo_modelo: None,
            parametros: vec![Parametro {
                nome: p.0.into(),
                tipo: p.1,
                exemplo: "1".into(),
            }],
            credenciais: vec![],
            status_esperado: 200,
            forma_esperada: Forma::Objeto {
                campos: Default::default(),
            },
            verificacoes: aprovado(),
        }
    }

    fn conectores() -> Vec<Conector> {
        let busca = conector(
            "busca",
            "GET",
            "https://site-a.test/busca?q={{termo}}",
            ("termo", TipoParametro::Texto),
        );
        let mut pedido = conector(
            "pedido",
            "POST",
            "https://site-b.test/api/pedido",
            ("qtd", TipoParametro::Numero),
        );
        pedido.cabecalhos = vec![("Content-Type".into(), "application/json".into())];
        pedido.corpo_modelo = Some(r#"{"qtd":"{{qtd}}"}"#.into());
        let mut rascunho = busca.clone();
        rascunho.nome = "rascunho".into();
        rascunho.verificacoes.clear();
        let mut segredo = pedido.clone();
        segredo.nome = "segredo".into();
        segredo.credenciais = vec!["authorization".into()];
        let mut a_mao = busca.clone();
        a_mao.nome = "a_mao".into();
        a_mao.cabecalhos = vec![("Cookie".into(), "sessao=1".into())];
        vec![busca, pedido, rascunho, segredo, a_mao]
    }

    #[test]
    fn conectores_viram_mod_que_chama_os_dois_sites_sem_navegador() {
        let dir = tempdir().unwrap();
        let casa = dir.path();
        let (pasta, avisos) = empacotar("Fluxo_Demo", &conectores(), &casa.join("mods")).unwrap();
        assert_eq!(pasta, casa.join("mods").join("site-fluxo-demo"));
        assert_eq!(avisos.len(), 3, "{avisos:?}");
        assert!(avisos[2].starts_with("a_mao:") && avisos[2].contains("Cookie"));
        assert!(avisos[0].starts_with("rascunho:") && avisos[0].contains("verificado"));
        assert!(avisos[1].starts_with("segredo:") && avisos[1].contains("credencial"));

        // O registro de verificação vai junto.
        let arquivo: Value =
            serde_json::from_str(&fs::read_to_string(pasta.join("conector.json")).unwrap())
                .unwrap();
        assert_eq!(
            arquivo["conectores"][0]["verificacoes"][0]["aprovado_por"],
            "victor"
        );

        // Assina e aprova como qualquer mod (teste do gerente).
        let pacote = zylos_mods::pacote::ler_pasta(&pasta).unwrap();
        assert_eq!(pacote.permissoes.rede, ["site-a.test", "site-b.test"]);
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(&pasta, &pacote.nome, 1, &chave).unwrap();
        fs::write(
            casa.join("mods-chaves.txt"),
            format!("{}\n", chave.publica_hex()),
        )
        .unwrap();
        Aprovacoes::do_arquivo(&casa.join(ARQUIVO_APROVACOES))
            .aprovar(&pacote)
            .unwrap();

        let sites = Arc::new(SitesFalsos::default());
        let (gerente, avisos) = Gerente::carregar(Opcoes {
            casa: casa.to_path_buf(),
            projeto: None,
            modo_seguro: false,
            http: sites.clone(),
        });
        assert!(avisos.is_empty(), "{avisos:?}");
        let chamar = |f: &str, args: Value| -> Value {
            let entrada = json!({"ferramenta": f, "argumentos": args}).to_string();
            let saida = gerente
                .evento(&pacote.nome, "ferramenta", &entrada)
                .unwrap();
            serde_json::from_str(&saida).unwrap()
        };

        let a = chamar("site.busca", json!({"termo": "são paulo"}));
        assert_eq!(a, json!({"status": 200, "resposta": {"achados": ["x"]}}));
        let b = chamar("site.pedido", json!({"qtd": 3}));
        assert_eq!(b, json!({"status": 200, "resposta": {"ok": true}}));

        let pedidos = sites.pedidos.lock().unwrap();
        assert_eq!(pedidos.len(), 2);
        assert_eq!(pedidos[0].0, "GET");
        assert_eq!(pedidos[0].1, "https://site-a.test/busca?q=s%C3%A3o%20paulo");
        assert_eq!(pedidos[1].0, "POST");
        assert_eq!(
            pedidos[1].2,
            [("Content-Type".to_string(), "application/json".to_string())]
        );
        assert_eq!(pedidos[1].3, r#"{"qtd":3}"#);
    }

    #[test]
    fn nome_do_mod_limpa_e_corta() {
        assert_eq!(nome_do_mod("Fluxo_Demo"), "site-fluxo-demo");
        assert_eq!(nome_do_mod("a!b@c"), "site-abc");
        assert_eq!(nome_do_mod(&"x".repeat(60)).len(), 40);
        assert_eq!(nome_do_mod("çã!"), "site-rotina");
    }

    /// Defeito 276: a segunda rotina de nome comprido gravava por cima da primeira.
    #[test]
    fn duas_rotinas_de_nome_comprido_dao_dois_mods() {
        let dir = tempdir().unwrap();
        let nome = |rotina: &str| empacotar(rotina, &conectores(), dir.path()).unwrap().0;
        assert_ne!(
            nome("consulta-de-processos-do-tribunal-de-justica"),
            nome("consulta-de-processos-do-tribunal-de-contas")
        );
    }

    #[test]
    fn sem_conector_aceito_nao_gera_mod() {
        let dir = tempdir().unwrap();
        let so_rascunho = vec![conectores().remove(2)];
        let erro = empacotar("r", &so_rascunho, dir.path()).unwrap_err();
        assert!(erro.to_string().contains("não tem conector aceito"));
        assert!(!dir.path().join("site-r").exists());
    }
}
