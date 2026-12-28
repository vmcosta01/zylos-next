use crate::{CoberturaDaParte, Decisao, Palavra, Trecho};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Assunto {
    Agentes,
    Memoria,
    Busca,
    Navegador,
    Computador,
    Celular,
    Interface,
    Seguranca,
    Juridico,
    Modelos,
    Voz,
    Dados,
    Integracoes,
    Construcao,
    Outros,
}

impl Assunto {
    pub fn todos() -> &'static [Assunto] {
        &[
            Assunto::Agentes,
            Assunto::Memoria,
            Assunto::Busca,
            Assunto::Navegador,
            Assunto::Computador,
            Assunto::Celular,
            Assunto::Interface,
            Assunto::Seguranca,
            Assunto::Juridico,
            Assunto::Modelos,
            Assunto::Voz,
            Assunto::Dados,
            Assunto::Integracoes,
            Assunto::Construcao,
            Assunto::Outros,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fase {
    pub id: String,
    pub titulo: String,
    pub assunto: Assunto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estudo {
    pub id: String,
    pub fonte: String,
    pub versao: String,
    pub sha256: String,
    pub assunto: Assunto,
    pub decisao: Decisao,
    pub palavra: Palavra,
    pub motivo: String,
    pub trechos: Vec<Trecho>,
    pub cobertura: Vec<CoberturaDaParte>,
    pub avisos: Vec<String>,
    pub fases_vistas: Vec<String>,
    pub quando: String,
    #[serde(default)]
    pub reaberto_por: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Estudos {
    pasta: PathBuf,
}

impl Estudos {
    pub fn novo(pasta: PathBuf) -> Self {
        Self { pasta }
    }

    pub fn fases(&self) -> Result<Vec<Fase>> {
        let caminho = self.pasta.join("fases.json");
        let texto = match fs::read_to_string(&caminho) {
            Ok(texto) => texto,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("não li {}", caminho.display())),
        };
        serde_json::from_str(&texto)
            .with_context(|| format!("fases.json estragado em {}", self.pasta.display()))
    }

    pub fn guardar(&self, e: &Estudo) -> Result<()> {
        validar_id(&e.id)?;
        self.gravar(&e.id, e)
    }

    pub fn ler(&self, id: &str) -> Result<Option<Estudo>> {
        validar_id(id)?;
        let caminho = self.pasta.join(format!("{id}.json"));
        let texto = match fs::read_to_string(&caminho) {
            Ok(texto) => texto,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("não li {}", caminho.display())),
        };
        let estudo: Estudo = serde_json::from_str(&texto)
            .with_context(|| format!("estudo estragado em {}", caminho.display()))?;
        Ok(Some(estudo))
    }

    pub fn listar(&self) -> Result<Vec<Estudo>> {
        let entradas = match fs::read_dir(&self.pasta) {
            Ok(entradas) => entradas,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => {
                return Err(e).with_context(|| format!("não li a pasta {}", self.pasta.display()))
            }
        };
        let mut estudos = Vec::new();
        for entrada in entradas {
            let entrada =
                entrada.with_context(|| format!("não li a pasta {}", self.pasta.display()))?;
            let caminho = entrada.path();
            if caminho.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            if caminho.file_name().and_then(|nome| nome.to_str()) == Some("fases.json") {
                continue;
            }
            let texto = fs::read_to_string(&caminho)
                .with_context(|| format!("não li {}", caminho.display()))?;
            let estudo: Estudo = serde_json::from_str(&texto)
                .with_context(|| format!("estudo estragado em {}", caminho.display()))?;
            estudos.push(estudo);
        }
        estudos.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(estudos)
    }

    pub fn fila(&self) -> Result<Vec<Estudo>> {
        let mut fila = self.listar()?;
        fila.retain(|e| !e.reaberto_por.is_empty());
        Ok(fila)
    }

    /// Anota a fase nova e devolve à fila os descartados do mesmo assunto que não a conheciam.
    pub fn fase_aprovada(&self, fase: Fase) -> Result<Vec<String>> {
        validar_id(&fase.id)?;
        let mut fases = self.fases()?;
        if let Some(antiga) = fases.iter().find(|f| f.id == fase.id) {
            if antiga.assunto != fase.assunto {
                bail!("a fase {} já existe com outro assunto", fase.id);
            }
            return Ok(Vec::new());
        }
        let mut reabertos = Vec::new();
        for mut estudo in self.listar()? {
            if estudo.decisao != Decisao::Descartar || estudo.assunto != fase.assunto {
                continue;
            }
            if estudo.fases_vistas.contains(&fase.id) {
                continue;
            }
            // Já reaberto por esta fase: uma gravação anterior parou antes de anotar a fase.
            if !estudo.reaberto_por.contains(&fase.id) {
                estudo.reaberto_por.push(fase.id.clone());
                self.guardar(&estudo)?;
            }
            reabertos.push(estudo.id);
        }
        fases.push(fase);
        self.gravar("fases", &fases)?;
        Ok(reabertos)
    }

    fn gravar<T: Serialize + ?Sized>(&self, nome: &str, valor: &T) -> Result<()> {
        fs::create_dir_all(&self.pasta)
            .with_context(|| format!("não criei a pasta {}", self.pasta.display()))?;
        let destino = self.pasta.join(format!("{nome}.json"));
        let temporario = self.pasta.join(format!(".{nome}.tmp"));
        let texto = serde_json::to_string_pretty(valor)?;
        fs::write(&temporario, texto)
            .with_context(|| format!("não escrevi {}", temporario.display()))?;
        fs::rename(&temporario, &destino)
            .with_context(|| format!("não renomeei para {}", destino.display()))?;
        Ok(())
    }
}

pub fn validar_id(id: &str) -> Result<()> {
    let valido = !id.is_empty()
        && id.len() <= 80
        && !id.starts_with('.')
        // O Windows ignora o ponto no fim: `a.` e `a` seriam a mesma pasta.
        && !id.ends_with('.')
        && id != "fases"
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '.');
    if valido {
        return Ok(());
    }
    bail!("nome inválido: {id} (use a-z, 0-9, hífen e ponto)")
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Decisao, Palavra};
    use tempfile::TempDir;

    fn estudo(id: &str, assunto: Assunto, decisao: Decisao, fases_vistas: Vec<&str>) -> Estudo {
        Estudo {
            id: id.to_string(),
            fonte: "fonte".to_string(),
            versao: "1".to_string(),
            sha256: "abc".to_string(),
            assunto,
            decisao,
            palavra: Palavra::Triagem,
            motivo: "motivo".to_string(),
            trechos: Vec::new(),
            cobertura: Vec::new(),
            avisos: Vec::new(),
            fases_vistas: fases_vistas.into_iter().map(|f| f.to_string()).collect(),
            quando: "2026-01-01".to_string(),
            reaberto_por: Vec::new(),
        }
    }

    fn fase(id: &str, assunto: Assunto) -> Fase {
        Fase {
            id: id.to_string(),
            titulo: "titulo".to_string(),
            assunto,
        }
    }

    #[test]
    fn reabre_os_certos_e_so_eles() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos
            .guardar(&estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        estudos
            .guardar(&estudo("b", Assunto::Memoria, Decisao::Descartar, vec![]))
            .unwrap();
        estudos
            .guardar(&estudo("c", Assunto::Agentes, Decisao::Garimpar, vec![]))
            .unwrap();
        estudos
            .guardar(&estudo(
                "d",
                Assunto::Agentes,
                Decisao::Descartar,
                vec!["f1"],
            ))
            .unwrap();
        let reabertos = estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        assert_eq!(reabertos, vec!["a".to_string()]);
        let a = estudos.ler("a").unwrap().unwrap();
        assert_eq!(a.reaberto_por, vec!["f1".to_string()]);
        let b = estudos.ler("b").unwrap().unwrap();
        assert_eq!(b.reaberto_por, Vec::<String>::new());
        let c = estudos.ler("c").unwrap().unwrap();
        assert_eq!(c.reaberto_por, Vec::<String>::new());
        let d = estudos.ler("d").unwrap().unwrap();
        assert_eq!(d.reaberto_por, Vec::<String>::new());
    }

    #[test]
    fn aprovar_duas_vezes_nao_muda_nada() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos
            .guardar(&estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        let primeira = estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        assert_eq!(primeira, vec!["a".to_string()]);
        let segunda = estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        assert_eq!(segunda, Vec::<String>::new());
        let a = estudos.ler("a").unwrap().unwrap();
        assert_eq!(a.reaberto_por, vec!["f1".to_string()]);
        assert_eq!(estudos.fases().unwrap().len(), 1);
    }

    #[test]
    fn id_com_ponto_na_ponta_e_recusado() {
        for id in [".a", "a.", ".."] {
            assert!(validar_id(id).is_err(), "{id}");
        }
        assert!(validar_id("dono-projeto.rs").is_ok());
    }

    #[test]
    fn id_com_barra_e_recusado() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        assert!(estudos
            .guardar(&estudo(
                "../x",
                Assunto::Agentes,
                Decisao::Descartar,
                vec![]
            ))
            .is_err());
        assert!(estudos.ler("../x").is_err());
        assert!(estudos
            .fase_aprovada(fase("../x", Assunto::Agentes))
            .is_err());
    }

    #[test]
    fn fases_sem_arquivo_e_vazia() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        assert_eq!(estudos.fases().unwrap(), Vec::<Fase>::new());
    }

    #[test]
    fn guardar_e_ler_troca_o_antigo() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos
            .guardar(&estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        let mut novo = estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]);
        novo.motivo = "novo".to_string();
        estudos.guardar(&novo).unwrap();
        let lido = estudos.ler("a").unwrap().unwrap();
        assert_eq!(lido.motivo, "novo");
        assert_eq!(estudos.listar().unwrap().len(), 1);
    }

    #[test]
    fn listar_ordena_e_ignora_fases() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos
            .guardar(&estudo("z", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        estudos
            .guardar(&estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        let ids: Vec<String> = estudos
            .listar()
            .unwrap()
            .into_iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(ids, vec!["a".to_string(), "z".to_string()]);
    }

    #[test]
    fn fila_so_os_reabertos() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos
            .guardar(&estudo("a", Assunto::Agentes, Decisao::Descartar, vec![]))
            .unwrap();
        estudos
            .guardar(&estudo("b", Assunto::Memoria, Decisao::Descartar, vec![]))
            .unwrap();
        assert_eq!(estudos.fila().unwrap().len(), 0);
        estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        let ids: Vec<String> = estudos.fila().unwrap().into_iter().map(|e| e.id).collect();
        assert_eq!(ids, vec!["a".to_string()]);
    }

    #[test]
    fn fase_com_mesmo_id_e_outro_assunto_e_erro() {
        let pasta = TempDir::new().unwrap();
        let estudos = Estudos::novo(pasta.path().to_path_buf());
        estudos.fase_aprovada(fase("f1", Assunto::Agentes)).unwrap();
        assert!(estudos.fase_aprovada(fase("f1", Assunto::Memoria)).is_err());
    }
}
