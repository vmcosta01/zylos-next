//! Portão legal e de privacidade: nada da ponte abre arquivo do programa
//! sem uma autorização gravada aqui.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::pasta::{ErroPasta, Pasta};

pub const ARQUIVO: &str = "autorizacao.json";
pub const PROTECAO: &str = "DATA-PROTECTION.md";

/// Como a ponte vai ler os dados do programa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entrada {
    ApiOficial,
    ArquivosDeTroca,
    BancoAberto,
    BancoComSenhaEntregue,
    AutomacaoDeTela,
    FurarLicenca,
    QuebrarDrm,
    CredencialCifrada,
}

impl Entrada {
    /// As três últimas furam licença, DRM ou senha cifrada: não são lícitas.
    pub fn licita(self) -> bool {
        !matches!(
            self,
            Entrada::FurarLicenca | Entrada::QuebrarDrm | Entrada::CredencialCifrada
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DadoPessoal {
    pub categoria: String,
    pub sensivel: bool,
    pub destino: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pedido {
    pub programa: String,
    pub pastas: Vec<PathBuf>,
    pub dono: String,
    pub autorizado_por: String,
    pub finalidade: String,
    pub oferta_oficial: String,
    pub entradas: Vec<Entrada>,
    pub dados_pessoais: Vec<DadoPessoal>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Autorizacao {
    pub versao: u32,
    pub pedido: Pedido,
    pub em: DateTime<Utc>,
    pub quem_gravou: String,
}

#[derive(Debug, Error)]
pub enum Recusa {
    #[error("campo vazio ou curto demais: {campo} (mínimo {minimo} caracteres)")]
    Curto { campo: &'static str, minimo: usize },
    #[error(
        "campo {campo} não vale: {valor:?} (escreva de verdade, não \"não sei\" nem \"teste\")"
    )]
    SemConteudo { campo: &'static str, valor: String },
    #[error("oferta do fabricante inválida: {0:?} (use \"nenhuma\" ou uma URL http(s) com host)")]
    OfertaInvalida(String),
    #[error("nenhuma entrada declarada: diga como a ponte vai ler os dados")]
    SemEntrada,
    #[error("todas as entradas são ilícitas: a ponte não fura licença, DRM nem senha cifrada; peça ao fabricante exportação ou acesso oficial")]
    SoIlegal,
    #[error("nenhuma pasta declarada: diga em que pasta o programa guarda os dados")]
    SemPasta,
    #[error("pasta {0:?} não existe")]
    PastaInexistente(PathBuf),
    #[error("pasta {0:?} não é absoluta")]
    PastaRelativa(PathBuf),
    #[error("pasta {0:?} é ampla demais: não use a raiz, a pasta pessoal inteira, /etc, /usr, /bin, /home, /root, /var, C:\\Windows, C:\\Users, C:\\Program Files, C:\\ProgramData nem pastas de segredos (.ssh, .gnupg, .aws,.zylos, perfis de navegador)")]
    PastaAmpla(PathBuf),
}

#[derive(Debug, Error)]
pub enum SemAutorizacao {
    #[error("sem autorização gravada: chame ponte.autorizar antes")]
    Ausente,
    #[error(transparent)]
    Pasta(#[from] ErroPasta),
}

#[derive(Debug, Error)]
pub enum ForaDaPasta {
    #[error("caminho fora das pastas autorizadas")]
    Fora,
    #[error("não dá para resolver o caminho: {0}")]
    Io(#[from] std::io::Error),
}

/// Palavras que não contam como resposta de verdade.
const SEM_CONTEUDO: [&str; 5] = ["nao sei", "?", "n/a", "teste", "desconhecido"];

/// Sem acento e sem caixa: "Não Sei" e "nao sei" são a mesma coisa.
fn normalizar(s: &str) -> String {
    s.trim()
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

fn conferir_texto(campo: &'static str, valor: &str, minimo: usize) -> Result<(), Recusa> {
    if valor.trim().chars().count() < minimo {
        return Err(Recusa::Curto { campo, minimo });
    }
    if SEM_CONTEUDO.contains(&normalizar(valor).as_str()) {
        return Err(Recusa::SemConteudo {
            campo,
            valor: valor.to_string(),
        });
    }
    Ok(())
}

/// "nenhuma" ou URL http(s) com host. Sem dependência de URL: só o que importa.
fn oferta_ok(s: &str) -> bool {
    let s = s.trim();
    if normalizar(s) == "nenhuma" {
        return true;
    }
    let Some(resto) = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("https://"))
    else {
        return false;
    };
    let host = resto.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    !host.trim_matches('.').is_empty()
}

/// Componentes de texto, sem caixa, com `\\?\` e `\` tratados como `/`.
fn componentes_texto(p: &Path) -> Vec<String> {
    let mut s = p.to_string_lossy().replace('\\', "/");
    if let Some(resto) = s.strip_prefix("//?/") {
        s = format!("/{resto}");
    }
    s.split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(normalizar)
        .collect()
}

/// Pastas do sistema: nem elas nem o que está dentro.
const SISTEMA: &[&str] = &[
    "etc", "usr", "bin", "sbin", "boot", "proc", "sys", "dev", "windows",
];

/// Pastas que juntam muita coisa: elas não, mas uma pasta dentro delas pode.
const COLETIVAS: &[&str] = &[
    "home",
    "root",
    "var",
    "tmp",
    "opt",
    "users",
    "program files",
    "program files (x86)",
    "programdata",
];

/// Pastas de segredos: proibidas em qualquer nível.
const SEGREDOS: &[&str] = &[".ssh", ".gnupg", ".aws", ".zylos", "user data", "mozilla"];

/// A pasta é ampla demais? Pura: não toca no disco.
fn ampla_demais(p: &Path, pessoal: Option<&Path>) -> bool {
    let mut comps = componentes_texto(p);
    if pessoal.is_some_and(|pessoal| componentes_texto(pessoal) == comps) {
        return true;
    }
    // `C:` é só a raiz: as regras valem igual em qualquer disco.
    if comps.first().is_some_and(|c| c.ends_with(':')) {
        comps.remove(0);
    }
    let Some(primeira) = comps.first() else {
        return true; // raiz de disco: `/` ou `C:\\`
    };
    SISTEMA.contains(&primeira.as_str())
        || (comps.len() == 1 && COLETIVAS.contains(&primeira.as_str()))
        || comps.iter().any(|c| SEGREDOS.contains(&c.as_str()))
}

/// Confere o pedido e devolve a autorização pronta para gravar.
pub fn conferir(p: Pedido, quem: &str, agora: DateTime<Utc>) -> Result<Autorizacao, Recusa> {
    conferir_texto("dono", &p.dono, 3)?;
    conferir_texto("autorizado_por", &p.autorizado_por, 3)?;
    conferir_texto("finalidade", &p.finalidade, 10)?;
    if !oferta_ok(&p.oferta_oficial) {
        return Err(Recusa::OfertaInvalida(p.oferta_oficial.clone()));
    }
    if p.entradas.is_empty() {
        return Err(Recusa::SemEntrada);
    }
    // Entradas ilícitas vêm antes de tocar no disco: só-ilícito recusa sem
    // depender de pasta existir.
    if p.entradas.iter().all(|e| !e.licita()) {
        return Err(Recusa::SoIlegal);
    }
    let entradas: Vec<Entrada> = p.entradas.into_iter().filter(|e| e.licita()).collect();
    if p.pastas.is_empty() {
        return Err(Recusa::SemPasta);
    }
    let pessoal = std::env::home_dir();
    let mut pastas = Vec::with_capacity(p.pastas.len());
    for pasta in &p.pastas {
        if !pasta.is_absolute() {
            return Err(Recusa::PastaRelativa(pasta.clone()));
        }
        if ampla_demais(pasta, pessoal.as_deref()) {
            return Err(Recusa::PastaAmpla(pasta.clone()));
        }
        // O caminho de verdade passa pela mesma regra: um link pode apontar para a raiz.
        let real = std::fs::canonicalize(pasta)
            .ok()
            .filter(|r| r.is_dir())
            .ok_or_else(|| Recusa::PastaInexistente(pasta.clone()))?;
        if ampla_demais(&real, pessoal.as_deref()) {
            return Err(Recusa::PastaAmpla(pasta.clone()));
        }
        pastas.push(real);
    }
    Ok(Autorizacao {
        versao: 1,
        pedido: Pedido {
            pastas,
            entradas,
            ..p
        },
        em: agora,
        quem_gravou: quem.to_string(),
    })
}

/// Grava a autorização e o DATA-PROTECTION.md. Se já houver uma, a nova
/// vira `anterior + 1` e a anterior vai para `autorizacao-v<N>.json`.
pub fn gravar(pasta: &Pasta, a: &Autorizacao) -> Result<(), ErroPasta> {
    let versao = match pasta.ler::<Autorizacao>(ARQUIVO)? {
        Some(anterior) => {
            pasta.gravar(&format!("autorizacao-v{}.json", anterior.versao), &anterior)?;
            anterior.versao + 1
        }
        None => 1,
    };
    let a = Autorizacao {
        versao,
        ..a.clone()
    };
    pasta.gravar(ARQUIVO, &a)?;
    pasta.gravar_bytes(PROTECAO, protecao_md(&a).as_bytes())?;
    Ok(())
}

/// Lê a autorização gravada; ausente é erro com o texto da tarefa.
pub fn exigir(pasta: &Pasta) -> Result<Autorizacao, SemAutorizacao> {
    match pasta.ler(ARQUIVO)? {
        Some(a) => Ok(a),
        None => Err(SemAutorizacao::Ausente),
    }
}

impl Autorizacao {
    /// Só aceita alvo dentro de uma das pastas autorizadas. O erro não
    /// mostra o caminho resolvido: ele pode vazar o resto da máquina.
    pub fn dentro(&self, alvo: &Path) -> Result<PathBuf, ForaDaPasta> {
        let resolvido = std::fs::canonicalize(alvo)?;
        for pasta in &self.pedido.pastas {
            let base = std::fs::canonicalize(pasta)?;
            if resolvido.starts_with(&base) {
                return Ok(resolvido);
            }
        }
        Err(ForaDaPasta::Fora)
    }
}

fn escapar_md(s: &str) -> String {
    s.replace('|', "\\|").replace(['\n', '\r'], " ")
}

/// Markdown em português com o que foi autorizado e as pendências.
pub fn protecao_md(a: &Autorizacao) -> String {
    let p = &a.pedido;
    let mut s = String::new();
    s.push_str("# Proteção de dados — ");
    s.push_str(&escapar_md(&p.programa));
    s.push_str("\n\n");
    s.push_str(&format!("- **Dono:** {}\n", escapar_md(&p.dono)));
    s.push_str(&format!(
        "- **Autorizado por:** {}\n",
        escapar_md(&p.autorizado_por)
    ));
    s.push_str(&format!(
        "- **Finalidade:** {}\n",
        escapar_md(&p.finalidade)
    ));
    s.push_str(&format!(
        "- **Oferta do fabricante:** {}\n",
        escapar_md(&p.oferta_oficial)
    ));
    s.push_str(&format!(
        "- **Gravada em:** {} (versão {})\n",
        a.em.to_rfc3339(),
        a.versao
    ));
    s.push_str("\n## Dados pessoais\n\n");
    if p.dados_pessoais.is_empty() {
        s.push_str("Nenhum dado pessoal declarado.\n");
    } else {
        s.push_str("| Categoria | Sensível | Para onde vai |\n");
        s.push_str("| --- | --- | --- |\n");
        for d in &p.dados_pessoais {
            s.push_str(&format!(
                "| {} | {} | {} |\n",
                escapar_md(&d.categoria),
                if d.sensivel { "sim" } else { "não" },
                escapar_md(&d.destino)
            ));
        }
    }
    s.push_str("\n## Onde ficam as cópias\n\n");
    s.push_str("As cópias ficam só na máquina, em pasta temporária, e são apagadas depois da comparação.\n");
    s.push_str("\n## O que vai ao modelo\n\n");
    s.push_str("Só marcas: nenhum dado pessoal sai da máquina.\n");
    s.push_str("\n## Pendências\n\n");
    let mut pendencias: Vec<String> = Vec::new();
    if p.dados_pessoais.is_empty() {
        pendencias.push("ninguém declarou dado pessoal: confirme".to_string());
    }
    if p.entradas.is_empty() {
        pendencias.push("nenhuma entrada declarada".to_string());
    }
    if pendencias.is_empty() {
        s.push_str("Nenhuma pendência.\n");
    } else {
        for pendencia in pendencias {
            s.push_str(&format!("- {pendencia}\n"));
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;
    use std::fs;
    use std::path::PathBuf;

    fn agora() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap()
    }

    fn pedido_valido(pasta: PathBuf) -> Pedido {
        Pedido {
            programa: "Programa X".into(),
            pastas: vec![pasta],
            dono: "Maria Silva".into(),
            autorizado_por: "João Pereira".into(),
            finalidade: "comparar dados do programa".into(),
            oferta_oficial: "nenhuma".into(),
            entradas: vec![Entrada::ApiOficial],
            dados_pessoais: vec![DadoPessoal {
                categoria: "nome".into(),
                sensivel: false,
                destino: "só na máquina".into(),
            }],
        }
    }

    fn pasta_temp() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let pasta = dir.path().join("dados");
        fs::create_dir_all(&pasta).unwrap();
        (dir, pasta)
    }

    #[test]
    fn licita_separa_as_tres_ultimas() {
        assert!(Entrada::ApiOficial.licita());
        assert!(Entrada::BancoComSenhaEntregue.licita());
        assert!(!Entrada::FurarLicenca.licita());
        assert!(!Entrada::QuebrarDrm.licita());
        assert!(!Entrada::CredencialCifrada.licita());
    }

    #[test]
    fn recusa_dono_curto_e_sem_conteudo() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.dono = "ab".into();
        assert!(matches!(
            conferir(p.clone(), "x", agora()),
            Err(Recusa::Curto { .. })
        ));
        p.dono = "NÃO Sei".into();
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::SemConteudo { .. })
        ));
    }

    #[test]
    fn recusa_autorizado_por_teste_e_desconhecido() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.autorizado_por = "TESTE".into();
        assert!(matches!(
            conferir(p.clone(), "x", agora()),
            Err(Recusa::SemConteudo { .. })
        ));
        p.autorizado_por = "desconhecido".into();
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::SemConteudo { .. })
        ));
    }

    #[test]
    fn recusa_finalidade_curta() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.finalidade = "curta".into();
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::Curto { .. })
        ));
    }

    #[test]
    fn recusa_oferta_sem_host_ou_sem_esquema() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta.clone());
        p.oferta_oficial = "https://".into();
        assert!(matches!(
            conferir(p.clone(), "x", agora()),
            Err(Recusa::OfertaInvalida(_))
        ));
        p.oferta_oficial = "ftp://exemplo.com".into();
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::OfertaInvalida(_))
        ));
    }

    #[test]
    fn aceita_oferta_url_com_host() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.oferta_oficial = "https://exemplo.com/pagina".into();
        assert!(conferir(p, "x", agora()).is_ok());
    }

    #[test]
    fn recusa_sem_entrada() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.entradas.clear();
        assert!(matches!(conferir(p, "x", agora()), Err(Recusa::SemEntrada)));
    }

    #[test]
    fn so_ilegal_recusa_sem_tocar_no_disco() {
        // Pasta inexistente: se tocasse no disco, daria PastaInexistente.
        let mut p = pedido_valido(PathBuf::from("/caminho/que/nao/existe"));
        p.entradas = vec![Entrada::FurarLicenca, Entrada::QuebrarDrm];
        assert!(matches!(conferir(p, "x", agora()), Err(Recusa::SoIlegal)));
    }

    #[test]
    fn misto_remove_o_ilegal_e_aceita() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.entradas = vec![
            Entrada::FurarLicenca,
            Entrada::ApiOficial,
            Entrada::QuebrarDrm,
        ];
        let a = conferir(p, "x", agora()).unwrap();
        assert_eq!(a.pedido.entradas, vec![Entrada::ApiOficial]);
    }

    #[test]
    fn recusa_pasta_inexistente_e_relativa() {
        // `/caminho` não é absoluto no Windows.
        let (_d, pasta) = pasta_temp();
        let p = pedido_valido(pasta.join("nao-existe"));
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::PastaInexistente(_))
        ));
        let p = pedido_valido(PathBuf::from("relativa"));
        assert!(matches!(
            conferir(p, "x", agora()),
            Err(Recusa::PastaRelativa(_))
        ));
    }

    #[test]
    fn ampla_demais_linux() {
        assert!(ampla_demais(Path::new("/"), None));
        assert!(ampla_demais(Path::new("/etc"), None));
        assert!(ampla_demais(Path::new("/usr"), None));
        assert!(ampla_demais(Path::new("/home"), None));
        assert!(ampla_demais(Path::new("/root"), None));
        assert!(ampla_demais(Path::new("/var"), None));
        assert!(ampla_demais(
            Path::new("/home/maria"),
            Some(Path::new("/home/maria"))
        ));
        assert!(ampla_demais(Path::new("/home/maria/.ssh"), None));
        assert!(ampla_demais(
            Path::new("/home/maria/.aws/credenciais"),
            None
        ));
        assert!(ampla_demais(Path::new("/home/maria/.zylos"), None));
        assert!(!ampla_demais(
            Path::new("/home/maria/dados"),
            Some(Path::new("/home/maria"))
        ));
        assert!(!ampla_demais(Path::new("/tmp/dados"), None));
        assert!(ampla_demais(Path::new("/etc/nginx"), None));
        assert!(!ampla_demais(Path::new("/opt/etc"), None));
    }

    #[test]
    fn ampla_demais_windows() {
        assert!(ampla_demais(Path::new(r"C:\"), None));
        assert!(ampla_demais(Path::new(r"C:\Windows"), None));
        assert!(ampla_demais(Path::new(r"C:\Windows\System32"), None));
        assert!(ampla_demais(Path::new(r"C:\Users"), None));
        assert!(ampla_demais(Path::new(r"C:\Program Files"), None));
        assert!(ampla_demais(Path::new(r"C:\Program Files (x86)"), None));
        assert!(ampla_demais(Path::new(r"C:\ProgramData"), None));
        assert!(ampla_demais(Path::new(r"\\?\C:\Windows"), None));
        assert!(ampla_demais(
            Path::new(r"C:\Users\maria\User Data\Default"),
            None
        ));
        assert!(ampla_demais(
            Path::new(r"C:\Users\maria\AppData\Local\Mozilla"),
            None
        ));
        assert!(!ampla_demais(
            Path::new(r"C:\Program Files\MeuApp\config"),
            None
        ));
        assert!(!ampla_demais(
            Path::new(r"C:\Users\maria\Documentos"),
            Some(Path::new(r"C:\Users\maria"))
        ));
    }

    #[test]
    fn dentro_aceita_e_rejeita_com_pontos() {
        let (_d, pasta) = pasta_temp();
        let a = conferir(pedido_valido(pasta.clone()), "x", agora()).unwrap();
        let alvo = pasta.join("sub").join("..").join("arquivo.txt");
        fs::create_dir_all(pasta.join("sub")).unwrap();
        fs::write(&alvo, "x").unwrap();
        assert!(a.dentro(&alvo).is_ok());
        assert!(a.dentro(Path::new("/etc/passwd")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn dentro_rejeita_link_para_fora() {
        let (_d, pasta) = pasta_temp();
        let a = conferir(pedido_valido(pasta.clone()), "x", agora()).unwrap();
        let fora_dir = tempfile::tempdir().unwrap();
        let fora = fora_dir.path().join("fora-zylos.txt");
        fs::write(&fora, "x").unwrap();
        let link = pasta.join("link");
        std::os::unix::fs::symlink(&fora, &link).unwrap();
        assert!(a.dentro(&link).is_err());
    }

    #[test]
    fn versao_2_guarda_a_1() {
        let (_d, pasta) = pasta_temp();
        let raiz = tempfile::tempdir().unwrap();
        let p = Pasta::nova(raiz.path(), "tenant", "ponte").unwrap();
        let a1 = conferir(pedido_valido(pasta.clone()), "x", agora()).unwrap();
        gravar(&p, &a1).unwrap();
        let a2 = Autorizacao {
            versao: 99,
            ..a1.clone()
        };
        gravar(&p, &a2).unwrap();
        let lida = exigir(&p).unwrap();
        assert_eq!(lida.versao, 2);
        let antiga: Autorizacao = p.ler("autorizacao-v1.json").unwrap().unwrap();
        assert_eq!(antiga.versao, 1);
        assert!(p.caminho().join(PROTECAO).exists());
    }

    #[test]
    fn exigir_sem_arquivo() {
        let raiz = tempfile::tempdir().unwrap();
        let p = Pasta::nova(raiz.path(), "tenant", "ponte").unwrap();
        let e = exigir(&p).unwrap_err();
        assert!(e.to_string().contains("chame ponte.autorizar antes"));
    }

    #[test]
    fn protecao_md_escapa_e_lista_pendencias() {
        let (_d, pasta) = pasta_temp();
        let mut p = pedido_valido(pasta);
        p.dados_pessoais.clear();
        p.dono = "Maria | Silva\nLinha".into();
        let a = conferir(p, "x", agora()).unwrap();
        let md = protecao_md(&a);
        assert!(md.contains("Maria \\| Silva Linha"));
        assert!(md.contains("ninguém declarou dado pessoal: confirme"));
        assert!(md.contains("só na máquina"));
        assert!(md.contains("Gravada em"));
    }
}
