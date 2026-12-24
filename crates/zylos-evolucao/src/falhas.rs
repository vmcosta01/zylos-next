//! Registro local das falhas em que a pessoa corrigiu o bot, por skill.
//!
//! É o insumo do orquestrador que melhora skills sozinho (`crate::orquestrador`): quando uma
//! conversa leu uma skill e a pessoa corrigiu o bot, a falha vai para
//! `estado/falhas/<skill>.jsonl`. Fica só na máquina; nunca vai para o repositório.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::erro::{ErroEvolucao, Resultado};
use crate::revisor::Conversa;

/// Tamanho máximo de cada texto guardado, em caracteres.
pub const MAX_TEXTO: usize = 2000;

/// Quantas falhas ficam guardadas por skill (as mais novas).
pub const MAX_FALHAS: usize = 200;

/// A conversa usou uma skill e a pessoa corrigiu o bot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Falha {
    pub quando: DateTime<Utc>,
    pub bot: String,
    pub execucao: String,
    /// Última pergunta da pessoa antes da resposta errada (pode ser vazia).
    pub pergunta: String,
    /// Última resposta do bot antes da correção.
    pub resposta: String,
    /// O que a pessoa disse ao corrigir.
    pub correcao: String,
}

fn cortar(texto: &str) -> String {
    texto.chars().take(MAX_TEXTO).collect()
}

/// A primeira correção da conversa: uma fala da pessoa com marca de correção depois de
/// pelo menos uma resposta do bot.
pub fn extrair(c: &Conversa) -> Option<Falha> {
    let mut viu_assistente = false;
    let mut i_correcao = None;
    for (i, fala) in c.falas.iter().enumerate() {
        if fala.papel == "assistente" {
            viu_assistente = true;
        } else if fala.papel == "usuario" && viu_assistente {
            let t = fala.texto.to_lowercase();
            if crate::revisor::MARCAS_CORRECAO
                .iter()
                .any(|m| t.contains(m))
            {
                i_correcao = Some(i);
                break;
            }
        }
    }
    let i = i_correcao?;
    let antes = &c.falas[..i];
    let i_resposta = antes.iter().rposition(|f| f.papel == "assistente")?;
    let pergunta = antes[..i_resposta]
        .iter()
        .rev()
        .find(|f| f.papel == "usuario")
        .map(|f| f.texto.as_str())
        .unwrap_or_default();
    Some(Falha {
        quando: c.quando,
        bot: c.bot.clone(),
        execucao: c.execucao_id.clone(),
        pergunta: cortar(pergunta),
        resposta: cortar(&antes[i_resposta].texto),
        correcao: cortar(&c.falas[i].texto),
    })
}

/// Uma escrita por vez no processo: o gateway termina várias execuções ao mesmo tempo, e o
/// corte (regrava + troca de nome) não pode correr junto com um acréscimo.
static ESCRITA: Mutex<()> = Mutex::new(());

/// `<pasta>/<skill>.jsonl`, uma falha por linha.
pub struct RegistroFalhas {
    pasta: PathBuf,
}

impl RegistroFalhas {
    /// Não toca no disco.
    pub fn abrir(pasta: impl Into<PathBuf>) -> Self {
        Self {
            pasta: pasta.into(),
        }
    }

    fn arquivo(&self, skill: &str) -> Resultado<PathBuf> {
        if !crate::proponente::nome_de_skill_valido(skill) {
            return Err(ErroEvolucao::CaminhoProibido(format!("skill {skill:?}")));
        }
        Ok(self.pasta.join(format!("{skill}.jsonl")))
    }

    /// Acrescenta a falha; passando de [`MAX_FALHAS`], regrava só as mais novas.
    pub fn anotar(&self, skill: &str, f: &Falha) -> Resultado<()> {
        let caminho = self.arquivo(skill)?;
        let _vez = ESCRITA.lock().unwrap_or_else(|e| e.into_inner());
        fs::create_dir_all(&self.pasta).map_err(|e| ErroEvolucao::io(&self.pasta, e))?;
        let mut falhas = self.ler(skill)?;
        if falhas.len() < MAX_FALHAS {
            let linha = serde_json::to_string(f).map_err(|e| ErroEvolucao::json(&caminho, e))?;
            let mut arq = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&caminho)
                .map_err(|e| ErroEvolucao::io(&caminho, e))?;
            return writeln!(arq, "{linha}").map_err(|e| ErroEvolucao::io(&caminho, e));
        }
        falhas.push(f.clone());
        let sobra = falhas.len() - MAX_FALHAS;
        let mut texto = String::new();
        for x in &falhas[sobra..] {
            texto.push_str(&serde_json::to_string(x).map_err(|e| ErroEvolucao::json(&caminho, e))?);
            texto.push('\n');
        }
        let tmp = caminho.with_extension("jsonl.tmp");
        fs::write(&tmp, texto).map_err(|e| ErroEvolucao::io(&tmp, e))?;
        fs::rename(&tmp, &caminho).map_err(|e| ErroEvolucao::io(&caminho, e))
    }

    /// Todas as falhas da skill; arquivo ausente = vazio, linha estragada é ignorada.
    pub fn ler(&self, skill: &str) -> Resultado<Vec<Falha>> {
        let caminho = self.arquivo(skill)?;
        let texto = match fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(ErroEvolucao::io(&caminho, e)),
        };
        Ok(texto
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect())
    }

    /// Só as falhas de `desde` em diante.
    pub fn recentes(&self, skill: &str, desde: DateTime<Utc>) -> Resultado<Vec<Falha>> {
        Ok(self
            .ler(skill)?
            .into_iter()
            .filter(|f| f.quando >= desde)
            .collect())
    }

    /// Skills com falhas anotadas, em ordem.
    pub fn skills(&self) -> Resultado<Vec<String>> {
        let entradas = match fs::read_dir(&self.pasta) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(ErroEvolucao::io(&self.pasta, e)),
        };
        let mut nomes: Vec<String> = entradas
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("jsonl"))
            .filter_map(|p| p.file_stem().and_then(|s| s.to_str()).map(str::to_string))
            .collect();
        nomes.sort();
        Ok(nomes)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::revisor::Fala;
    use chrono::TimeZone;

    fn momento(seg: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(1_700_000_000 + seg, 0)
            .single()
            .expect("data")
    }

    fn fala(papel: &str, texto: &str) -> Fala {
        Fala {
            papel: papel.into(),
            texto: texto.into(),
        }
    }

    fn conversa(falas: Vec<Fala>) -> Conversa {
        Conversa {
            execucao_id: "exec-1".into(),
            tenant: "t".into(),
            bot: "bot-x".into(),
            quando: momento(0),
            falas,
            chamadas_ok: 1,
            concluida: true,
            skills: vec![],
        }
    }

    fn falha(quando: i64, correcao: &str) -> Falha {
        Falha {
            quando: momento(quando),
            bot: "b".into(),
            execucao: "e".into(),
            pergunta: String::new(),
            resposta: String::new(),
            correcao: correcao.into(),
        }
    }

    #[test]
    fn extrai_pergunta_resposta_e_correcao() {
        let c = conversa(vec![
            fala("usuario", "qual o prazo?"),
            fala("assistente", "amanhã."),
            fala("usuario", "está errado, é semana que vem"),
            fala("assistente", "certo."),
        ]);
        let f = extrair(&c).expect("falha");
        assert_eq!(f.pergunta, "qual o prazo?");
        assert_eq!(f.resposta, "amanhã.");
        assert_eq!(f.correcao, "está errado, é semana que vem");
        assert_eq!((f.bot.as_str(), f.execucao.as_str()), ("bot-x", "exec-1"));
    }

    #[test]
    fn sem_correcao_ou_correcao_antes_da_resposta_nao_e_falha() {
        let c = conversa(vec![
            fala("usuario", "qual o prazo?"),
            fala("assistente", "amanhã."),
            fala("usuario", "obrigado"),
        ]);
        assert_eq!(extrair(&c), None);
        let c = conversa(vec![fala("usuario", "não é isso que eu quero, faça X")]);
        assert_eq!(extrair(&c), None);
    }

    #[test]
    fn textos_longos_sao_cortados_por_caractere() {
        let longo = "é".repeat(MAX_TEXTO + 10);
        let c = conversa(vec![
            fala("usuario", &longo),
            fala("assistente", "x"),
            fala("usuario", "errado"),
        ]);
        let f = extrair(&c).expect("falha");
        assert_eq!(f.pergunta.chars().count(), MAX_TEXTO);
    }

    #[test]
    fn anota_le_e_corta_nas_mais_novas() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = RegistroFalhas::abrir(dir.path());
        for i in 0..(MAX_FALHAS + 5) {
            reg.anotar("skill-a", &falha(i as i64, &format!("errado {i}")))
                .expect("anotar");
        }
        let lidas = reg.ler("skill-a").expect("ler");
        assert_eq!(lidas.len(), MAX_FALHAS);
        assert_eq!(lidas[0].correcao, "errado 5");
        assert_eq!(
            lidas.last().map(|f| f.correcao.clone()),
            Some(format!("errado {}", MAX_FALHAS + 4))
        );
    }

    #[test]
    fn nome_invalido_recusado() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = RegistroFalhas::abrir(dir.path());
        assert!(matches!(
            reg.anotar("../fora", &falha(0, "errado")),
            Err(ErroEvolucao::CaminhoProibido(_))
        ));
        assert!(matches!(
            reg.ler("a/b"),
            Err(ErroEvolucao::CaminhoProibido(_))
        ));
    }

    #[test]
    fn recentes_e_lista_de_skills() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = RegistroFalhas::abrir(dir.path().join("falhas"));
        assert!(reg.skills().expect("vazia").is_empty());
        reg.anotar("zebra", &falha(10, "velha")).expect("a");
        reg.anotar("zebra", &falha(500, "nova")).expect("b");
        reg.anotar("abelha", &falha(0, "x")).expect("c");
        let r = reg.recentes("zebra", momento(100)).expect("recentes");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].correcao, "nova");
        assert_eq!(reg.skills().expect("skills"), ["abelha", "zebra"]);
    }
}
