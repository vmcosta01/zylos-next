use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::pacote::Pacote;
use zylos_assinatura::{Confianca, Manifesto, Vistos};

pub const ARQUIVO_APROVACOES: &str = "mods-aprovados.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aprovado {
    pub versao: u64,
    pub hash_permissoes: String,
    pub resumo: Vec<String>,
    pub aprovado_em: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situacao {
    Aprovado,
    NuncaAprovado { pede: Vec<String> },
    PermissoesMudaram { novas: Vec<String> },
}

#[derive(Debug, Default)]
pub struct Aprovacoes {
    caminho: Option<PathBuf>,
    por_nome: BTreeMap<String, Aprovado>,
}

impl Aprovacoes {
    pub fn em_memoria() -> Self {
        Self {
            caminho: None,
            por_nome: BTreeMap::new(),
        }
    }

    pub fn do_arquivo(caminho: &Path) -> Self {
        let dados = match fs::read_to_string(caminho) {
            Ok(d) => d,
            Err(_) => {
                return Self {
                    caminho: Some(caminho.to_path_buf()),
                    por_nome: BTreeMap::new(),
                }
            }
        };
        // Ilegível: guarda uma cópia antes de começar do zero (a próxima aprovação
        // sobrescreveria o arquivo e as aprovações antigas sumiriam sem rastro).
        let por_nome: BTreeMap<String, Aprovado> =
            serde_json::from_str(&dados).unwrap_or_else(|_| {
                let _ = fs::rename(caminho, caminho.with_extension("json.ilegivel"));
                BTreeMap::new()
            });
        Self {
            caminho: Some(caminho.to_path_buf()),
            por_nome,
        }
    }

    pub fn situacao(&self, p: &Pacote) -> Situacao {
        let hash_atual = p.permissoes.hash();
        let resumo_atual = p.permissoes.resumo();

        match self.por_nome.get(&p.nome) {
            Some(aprovado) if aprovado.hash_permissoes == hash_atual => Situacao::Aprovado,
            Some(aprovado) => {
                let mut novas = Vec::new();
                for item in &resumo_atual {
                    if !aprovado.resumo.contains(item) {
                        novas.push(item.clone());
                    }
                }
                Situacao::PermissoesMudaram { novas }
            }
            None => Situacao::NuncaAprovado { pede: resumo_atual },
        }
    }

    pub fn aprovar(&mut self, p: &Pacote) -> Result<(), String> {
        let agora = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs();

        let aprovado = Aprovado {
            versao: p.versao,
            hash_permissoes: p.permissoes.hash(),
            resumo: p.permissoes.resumo(),
            aprovado_em: agora,
        };

        self.por_nome.insert(p.nome.clone(), aprovado);
        self.salvar()
    }

    pub fn revogar(&mut self, nome: &str) -> Result<bool, String> {
        let existia = self.por_nome.remove(nome).is_some();
        self.salvar()?;
        Ok(existia)
    }

    pub fn lista(&self) -> impl Iterator<Item = (&String, &Aprovado)> {
        self.por_nome.iter()
    }

    fn salvar(&self) -> Result<(), String> {
        let caminho = match &self.caminho {
            Some(c) => c,
            None => return Ok(()),
        };

        let json = serde_json::to_string_pretty(&self.por_nome).map_err(|e| e.to_string())?;

        if let Some(pai) = caminho.parent() {
            fs::create_dir_all(pai).map_err(|e| e.to_string())?;
        }

        // Temporário por processo: dois zylos aprovando juntos não escrevem no mesmo arquivo.
        let tmp = caminho.with_extension(format!("tmp-{}", std::process::id()));
        let r = fs::write(&tmp, json.as_bytes()).and_then(|_| fs::rename(&tmp, caminho));
        if let Err(e) = r {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }

        Ok(())
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErroConfianca {
    #[error("assinatura: {0}")]
    Assinatura(String),
    #[error("a versão assinada ({assinada}) não é a do mod.toml ({pacote})")]
    VersaoDiferente { assinada: u64, pacote: u64 },
    #[error("nenhuma chave confiável configurada para mods")]
    SemChaves,
    #[error("permissões não aprovadas: {0}")]
    NaoAprovado(String),
}

pub fn conferir_assinatura(
    pasta: &Path,
    p: &Pacote,
    confianca: &Confianca,
    vistos: &mut Vistos,
) -> Result<Manifesto, ErroConfianca> {
    if confianca.is_empty() {
        return Err(ErroConfianca::SemChaves);
    }

    let manifesto = zylos_assinatura::verificar_pasta(pasta, Some(&p.nome), confianca, vistos)
        .map_err(|e| ErroConfianca::Assinatura(e.to_string()))?;

    if manifesto.versao != p.versao {
        return Err(ErroConfianca::VersaoDiferente {
            assinada: manifesto.versao,
            pacote: p.versao,
        });
    }

    Ok(manifesto)
}

pub fn conferir_tudo(
    pasta: &Path,
    p: &Pacote,
    confianca: &Confianca,
    vistos: &mut Vistos,
    ap: &Aprovacoes,
) -> Result<Manifesto, ErroConfianca> {
    let manifesto = conferir_assinatura(pasta, p, confianca, vistos)?;

    match ap.situacao(p) {
        Situacao::Aprovado => Ok(manifesto),
        Situacao::NuncaAprovado { pede } => Err(ErroConfianca::NaoAprovado(pede.join("; "))),
        Situacao::PermissoesMudaram { novas } => Err(ErroConfianca::NaoAprovado(novas.join("; "))),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;
    use tempfile::tempdir;
    use zylos_assinatura::Chave;

    fn criar_mod(pasta: &Path, nome: &str, versao: u64, permissoes_extra: &str) {
        let toml = format!(
            "api = 1\nnome = \"{nome}\"\nversao = {versao}\n\n[permissoes]\nestado = true\n{permissoes_extra}"
        );
        fs::write(pasta.join("mod.toml"), toml).unwrap();
        fs::write(pasta.join("mod.wasm"), b"x").unwrap();
    }

    fn ler(pasta: &Path) -> Pacote {
        crate::pacote::ler_pasta(pasta).unwrap()
    }

    #[test]
    fn assinatura_ok() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova([chave.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let res = conferir_assinatura(pasta, &p, &confianca, &mut vistos);
        assert!(res.is_ok());
    }

    #[test]
    fn chave_desconhecida() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let outra = Chave::gerar();
        let confianca = Confianca::nova([outra.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let res = conferir_assinatura(pasta, &p, &confianca, &mut vistos);
        assert!(matches!(res, Err(ErroConfianca::Assinatura(_))));
    }

    #[test]
    fn conteudo_mudou() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        fs::write(pasta.join("mod.wasm"), b"y").unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova([chave.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let res = conferir_assinatura(pasta, &p, &confianca, &mut vistos);
        assert!(matches!(res, Err(ErroConfianca::Assinatura(_))));
    }

    #[test]
    fn versao_diferente() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 2, &chave).unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova([chave.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let res = conferir_assinatura(pasta, &p, &confianca, &mut vistos);
        assert_eq!(
            res,
            Err(ErroConfianca::VersaoDiferente {
                assinada: 2,
                pacote: 1
            })
        );
    }

    #[test]
    fn sem_chaves() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova(Vec::<String>::new());
        let mut vistos = Vistos::em_memoria();
        let res = conferir_assinatura(pasta, &p, &confianca, &mut vistos);
        assert_eq!(res, Err(ErroConfianca::SemChaves));
    }

    #[test]
    fn nunca_aprovado() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova([chave.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let ap = Aprovacoes::em_memoria();
        let res = conferir_tudo(pasta, &p, &confianca, &mut vistos, &ap);
        assert!(matches!(res, Err(ErroConfianca::NaoAprovado(_))));
    }

    #[test]
    fn depois_de_aprovar() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let confianca = Confianca::nova([chave.publica_hex()]);
        let mut vistos = Vistos::em_memoria();
        let mut ap = Aprovacoes::em_memoria();
        ap.aprovar(&p).unwrap();
        let res = conferir_tudo(pasta, &p, &confianca, &mut vistos, &ap);
        assert!(res.is_ok());
    }

    #[test]
    fn permissoes_mudaram() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let chave = Chave::gerar();
        zylos_assinatura::assinar_pasta(pasta, "teste", 1, &chave).unwrap();
        let p = ler(pasta);
        let mut ap = Aprovacoes::em_memoria();
        ap.aprovar(&p).unwrap();

        // Recria o mod com permissão extra de rede e versão 2
        fs::remove_file(pasta.join(zylos_assinatura::ARQUIVO)).ok();
        criar_mod(pasta, "teste", 2, "rede = [\"a.com\"]");
        zylos_assinatura::assinar_pasta(pasta, "teste", 2, &chave).unwrap();
        let p2 = ler(pasta);

        let sit = ap.situacao(&p2);
        match sit {
            Situacao::PermissoesMudaram { novas } => {
                assert!(novas.iter().any(|n| n.contains("a.com")));
            }
            _ => panic!("esperava PermissoesMudaram, obteve {:?}", sit),
        }
    }

    #[test]
    fn aprovar_salva_e_rele() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let p = ler(pasta);

        let arquivo = dir.path().join("aprovacoes.json");
        let mut ap = Aprovacoes::do_arquivo(&arquivo);
        ap.aprovar(&p).unwrap();

        let ap2 = Aprovacoes::do_arquivo(&arquivo);
        assert_eq!(ap.por_nome, ap2.por_nome);
    }

    #[test]
    fn revogar() {
        let dir = tempdir().unwrap();
        let pasta = dir.path();
        criar_mod(pasta, "teste", 1, "");
        let p = ler(pasta);

        let mut ap = Aprovacoes::em_memoria();
        ap.aprovar(&p).unwrap();
        assert_eq!(ap.situacao(&p), Situacao::Aprovado);

        let removido = ap.revogar("teste").unwrap();
        assert!(removido);
        assert!(matches!(ap.situacao(&p), Situacao::NuncaAprovado { .. }));

        let removido2 = ap.revogar("teste").unwrap();
        assert!(!removido2);
    }
}
