//! O guia que outra pessoa segue sozinha, com fotos, a partir de uma gravação.

use crate::roteiro::{em_uma_linha, passo_da_marca, Marca, Trecho};
use crate::tarja::no_texto;
use crate::Erro;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use zylos_word::novo::{de_blocos, Bloco};

const MAX_FOTOS_POR_PASSO: usize = 6;

/// Quanto o Word ou o LibreOffice tem para fazer o PDF.
const LIMITE_PDF: std::time::Duration = std::time::Duration::from_secs(180);

/// O guia que outra pessoa segue sozinha. É guardado em `guia.json`, ao lado da pasta `fotos`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Guia {
    pub titulo: String,
    /// Para que serve a tarefa e quando fazer.
    pub objetivo: String,
    /// O que ter em mãos antes de começar.
    pub em_maos: Vec<String>,
    pub passos: Vec<Passo>,
    /// Quando parar e falar com o dono da tarefa.
    pub quando_parar: Vec<String>,
    /// Como saber que ficou pronto.
    pub pronto: String,
    /// Decisões que a gravação não explicou, com a resposta da pessoa ("" = ainda sem resposta).
    pub perguntas: Vec<Pergunta>,
}

/// Um passo do guia.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Passo {
    pub titulo: String,
    pub fazer: String,
    pub conferir: String,
    pub atencao: String,
    pub fotos: Vec<String>,
}

/// Uma decisão que a gravação não explicou.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pergunta {
    pub pergunta: String,
    pub resposta: String,
}

/// Os arquivos do guia. O Word pode sair sem o PDF: `pdf` traz o motivo.
#[derive(Debug)]
pub struct Entrega {
    pub word: PathBuf,
    pub pdf: Result<Option<PathBuf>, String>,
}

impl Guia {
    /// Um passo por trecho de fala não vazio, na ordem do tempo; sem fala, um passo por foto.
    pub fn rascunho(titulo: &str, trechos: &[Trecho], marcas: &[Marca]) -> Guia {
        let mut falas: Vec<&Trecho> = trechos
            .iter()
            .filter(|t| !t.texto.trim().is_empty())
            .collect();
        falas.sort_by_key(|t| t.inicio_ms);
        let mut fotos: Vec<(u64, &String)> = marcas
            .iter()
            .filter_map(|m| match m {
                Marca::Foto { em_ms, arquivo } => Some((*em_ms, arquivo)),
                _ => None,
            })
            .collect();
        fotos.sort();
        let mut passos = Vec::new();
        if falas.is_empty() {
            passos.extend(fotos.into_iter().map(|(_, arquivo)| Passo {
                fazer: "[FALTA: o que fazer aqui]".to_string(),
                fotos: vec![arquivo.clone()],
                ..Default::default()
            }));
        } else {
            let mut por_passo: Vec<Vec<String>> = vec![Vec::new(); falas.len()];
            for (em_ms, arquivo) in fotos {
                por_passo[passo_da_marca(&falas, em_ms)].push(arquivo.clone());
            }
            passos.extend(falas.iter().zip(por_passo).map(|(fala, mut fotos)| {
                // Uma fala longa pode ter mais cliques do que cabe num passo.
                fotos.truncate(MAX_FOTOS_POR_PASSO);
                Passo {
                    fazer: em_uma_linha(&fala.texto),
                    fotos,
                    ..Default::default()
                }
            }));
        }
        Guia {
            titulo: em_uma_linha(titulo),
            passos,
            ..Default::default()
        }
    }

    /// Lê `guia.json` de `pasta` e valida o que leu.
    pub fn ler(pasta: &Path) -> Result<Guia, Erro> {
        let caminho = pasta.join("guia.json");
        let texto = std::fs::read_to_string(&caminho).map_err(Erro::arquivo(&caminho))?;
        let guia: Guia = serde_json::from_str(&texto).map_err(|e| Erro::Formato(e.to_string()))?;
        guia.validar(pasta)?;
        Ok(guia)
    }

    /// Grava `guia.json` bonito em `pasta`.
    pub fn gravar(&self, pasta: &Path) -> Result<(), Erro> {
        let caminho = pasta.join("guia.json");
        let texto = serde_json::to_string_pretty(self).map_err(|e| Erro::Formato(e.to_string()))?;
        std::fs::write(&caminho, texto).map_err(Erro::arquivo(&caminho))
    }

    /// Título e pelo menos um passo; todo passo com `fazer`; foto é `fotos/<nome>.png` e existe.
    pub fn validar(&self, pasta: &Path) -> Result<(), Erro> {
        if self.titulo.trim().is_empty() {
            return Err(Erro::Formato("guia sem título".to_string()));
        }
        if self.passos.is_empty() {
            return Err(Erro::Formato("guia sem passos".to_string()));
        }
        if self.passos.len() > 200 {
            return Err(Erro::Formato(format!(
                "guia com {} passos; o máximo é 200",
                self.passos.len()
            )));
        }
        for (i, passo) in self.passos.iter().enumerate() {
            let numero = i + 1;
            if passo.fazer.trim().is_empty() {
                return Err(Erro::Formato(format!("passo {numero} sem o que fazer")));
            }
            if passo.fotos.len() > MAX_FOTOS_POR_PASSO {
                return Err(Erro::Formato(format!(
                    "passo {numero} com {} fotos; o máximo é {MAX_FOTOS_POR_PASSO}",
                    passo.fotos.len()
                )));
            }
            for foto in &passo.fotos {
                validar_foto(pasta, numero, foto)?;
            }
        }
        Ok(())
    }

    /// Troca os dados sigilosos de todos os textos por "\[retirado\]".
    pub fn sem_sigilo(&mut self, nomes: &[String]) {
        let simples = [&mut self.titulo, &mut self.objetivo, &mut self.pronto];
        let passos = self
            .passos
            .iter_mut()
            .flat_map(|p| [&mut p.titulo, &mut p.fazer, &mut p.conferir, &mut p.atencao]);
        let perguntas = self
            .perguntas
            .iter_mut()
            .flat_map(|p| [&mut p.pergunta, &mut p.resposta]);
        simples
            .into_iter()
            .chain(&mut self.em_maos)
            .chain(&mut self.quando_parar)
            .chain(passos)
            .chain(perguntas)
            .for_each(|texto| *texto = no_texto(texto, nomes));
    }

    /// Vira documento: lê os PNG das fotos e monta os blocos, na ordem do guia.
    pub fn blocos(&self, pasta: &Path) -> Result<Vec<Bloco>, Erro> {
        self.validar(pasta)?;
        let mut blocos = Vec::new();
        blocos.push(Bloco::Titulo(self.titulo.clone()));
        if !self.objetivo.trim().is_empty() {
            blocos.push(Bloco::Texto(self.objetivo.clone()));
        }
        if !self.em_maos.is_empty() {
            blocos.push(Bloco::Secao("O que ter em mãos".to_string()));
            for item in &self.em_maos {
                blocos.push(Bloco::Item(item.clone()));
            }
        }
        for (i, passo) in self.passos.iter().enumerate() {
            let numero = i + 1;
            let cabecalho = if passo.titulo.trim().is_empty() {
                format!("Passo {numero}")
            } else {
                format!("Passo {numero}: {}", passo.titulo.trim())
            };
            blocos.push(Bloco::Secao(cabecalho));
            blocos.push(Bloco::Texto(passo.fazer.clone()));
            for foto in &passo.fotos {
                let caminho = pasta.join(foto);
                let png = std::fs::read(&caminho).map_err(Erro::arquivo(&caminho))?;
                let alternativo = format!(
                    "Passo {numero}: {}",
                    passo.fazer.chars().take(120).collect::<String>()
                );
                blocos.push(Bloco::Figura { png, alternativo });
            }
            if !passo.conferir.trim().is_empty() {
                blocos.push(Bloco::Rotulo("Confira".to_string(), passo.conferir.clone()));
            }
            if !passo.atencao.trim().is_empty() {
                blocos.push(Bloco::Rotulo("Atenção".to_string(), passo.atencao.clone()));
            }
        }
        if !self.pronto.trim().is_empty() {
            blocos.push(Bloco::Secao("Como saber que ficou pronto".to_string()));
            blocos.push(Bloco::Texto(self.pronto.clone()));
        }
        if !self.quando_parar.is_empty() {
            blocos.push(Bloco::Secao("Quando parar e pedir ajuda".to_string()));
            for item in &self.quando_parar {
                blocos.push(Bloco::Item(item.clone()));
            }
        }
        let respondidas: Vec<&Pergunta> = self
            .perguntas
            .iter()
            .filter(|p| !p.resposta.trim().is_empty())
            .collect();
        if !respondidas.is_empty() {
            blocos.push(Bloco::Secao("Dúvidas respondidas".to_string()));
            for pergunta in respondidas {
                blocos.push(Bloco::Rotulo(
                    pergunta.pergunta.clone(),
                    pergunta.resposta.clone(),
                ));
            }
        }
        let sem_resposta: Vec<&Pergunta> = self
            .perguntas
            .iter()
            .filter(|p| p.resposta.trim().is_empty())
            .collect();
        if !sem_resposta.is_empty() {
            blocos.push(Bloco::Secao("Ainda sem resposta".to_string()));
            for pergunta in sem_resposta {
                let texto = pergunta.pergunta.replace(']', ")");
                blocos.push(Bloco::Item(format!("[FALTA: {texto}]")));
            }
        }
        Ok(blocos)
    }

    /// Grava o guia sem os dados sigilosos e faz o Word e, se pedido, o PDF. Recusa enquanto
    /// houver print que ninguém conferiu.
    pub fn entregar(&mut self, pasta: &Path, nomes: &[String], pdf: bool) -> Result<Entrega, Erro> {
        if !crate::tarja::sem_conferir(pasta)?.is_empty() {
            return Err(Erro::Formato("confira os prints antes".to_string()));
        }
        self.sem_sigilo(nomes);
        self.validar(pasta)?;
        self.gravar(pasta)?;
        let word = self.word(pasta)?;
        // Um PDF antigo mostraria o texto e os prints de antes.
        let destino = pasta.join("guia.pdf");
        match std::fs::remove_file(&destino) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                return Err(Erro::arquivo(&destino)(e))
            }
            _ => {}
        }
        if !pdf {
            return Ok(Entrega {
                word,
                pdf: Ok(None),
            });
        }
        let conversores = zylos_word::pdf::conversores(&crate::midia::variavel);
        let pdf = zylos_word::pdf::para_pdf(&word, &conversores, LIMITE_PDF)
            .and_then(|(bytes, _)| Ok(std::fs::write(&destino, bytes)?))
            .map(|()| Some(destino))
            .map_err(|e| format!("{e:#}"));
        Ok(Entrega { word, pdf })
    }

    /// As perguntas que a pessoa ainda não respondeu.
    pub fn sem_resposta(&self) -> impl Iterator<Item = &str> {
        self.perguntas
            .iter()
            .filter(|p| p.resposta.trim().is_empty())
            .map(|p| p.pergunta.as_str())
    }

    /// Valida, monta o `guia.docx` por arquivo temporário e troca o antigo por `rename`.
    pub fn word(&self, pasta: &Path) -> Result<PathBuf, Erro> {
        let blocos = self.blocos(pasta)?;
        let bytes = de_blocos(&blocos).map_err(Erro::Formato)?;
        let destino = pasta.join("guia.docx");
        let temporario = pasta.join("guia.docx.tmp");
        std::fs::write(&temporario, &bytes).map_err(Erro::arquivo(&temporario))?;
        std::fs::rename(&temporario, &destino).map_err(Erro::arquivo(&destino))?;
        Ok(destino)
    }
}

/// A foto é `fotos/<nome>.png`, com nome só de letras ASCII, números, `-` e `_`, e existe.
fn validar_foto(pasta: &Path, numero: usize, foto: &str) -> Result<(), Erro> {
    let resto = foto.strip_prefix("fotos/").unwrap_or("");
    let nome = resto.strip_suffix(".png").unwrap_or("");
    let valido = !nome.is_empty()
        && !nome.contains('/')
        && nome
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valido {
        return Err(Erro::Formato(format!(
            "passo {numero}: foto fora do formato fotos/<nome>.png: {foto}"
        )));
    }
    let caminho = pasta.join(foto);
    let meta = std::fs::symlink_metadata(&caminho).map_err(Erro::arquivo(&caminho))?;
    if !meta.is_file() {
        return Err(Erro::Formato(format!(
            "passo {numero}: foto não é um arquivo comum: {foto}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::roteiro::Trecho;
    use std::fs;

    fn trecho(inicio_ms: u64, texto: &str) -> Trecho {
        Trecho {
            inicio_ms,
            fim_ms: inicio_ms + 1000,
            texto: texto.to_string(),
        }
    }

    fn foto(em_ms: u64, arquivo: &str) -> Marca {
        Marca::Foto {
            em_ms,
            arquivo: arquivo.to_string(),
        }
    }

    /// Some sozinha no fim do teste: o CI conta o que sobra na pasta temporária.
    fn pasta_temporaria(nome: &str) -> tempfile::TempDir {
        tempfile::Builder::new()
            .prefix(&format!("zylos-guia-{nome}-"))
            .tempdir()
            .unwrap()
    }

    fn guia_valido() -> Guia {
        Guia {
            titulo: "Fazer o café".to_string(),
            objetivo: "Ter café para o café da manhã.".to_string(),
            em_maos: vec!["café".to_string(), "água".to_string()],
            passos: vec![Passo {
                titulo: String::new(),
                fazer: "Ferva a água.".to_string(),
                conferir: "A água deve estar quente.".to_string(),
                atencao: String::new(),
                fotos: vec!["fotos/ferver.png".to_string()],
            }],
            quando_parar: vec!["Se a água não ferver.".to_string()],
            pronto: "O café está pronto.".to_string(),
            perguntas: vec![
                Pergunta {
                    pergunta: "Quanto café?".to_string(),
                    resposta: "Duas colheres.".to_string(),
                },
                Pergunta {
                    pergunta: "Qual filtro?".to_string(),
                    resposta: String::new(),
                },
            ],
        }
    }

    #[test]
    fn rascunho_coloca_cada_foto_no_passo_certo() {
        let trechos = vec![
            trecho(10_000, "  Abre   o  programa. "),
            trecho(20_000, "Clica em salvar."),
        ];
        let marcas = vec![
            foto(5_000, "fotos/antes.png"),
            foto(15_000, "fotos/meio.png"),
            foto(25_000, "fotos/depois.png"),
        ];
        let guia = Guia::rascunho("Fazer a tarefa", &trechos, &marcas);
        assert_eq!(guia.passos.len(), 2);
        assert_eq!(guia.passos[0].fazer, "Abre o programa.");
        assert_eq!(
            guia.passos[0].fotos,
            vec!["fotos/antes.png", "fotos/meio.png"]
        );
        assert_eq!(guia.passos[1].fazer, "Clica em salvar.");
        assert_eq!(guia.passos[1].fotos, vec!["fotos/depois.png"]);
    }

    #[test]
    fn validar_recusa_caminho_fora_da_pasta() {
        let guarda = pasta_temporaria("fora");
        let pasta = guarda.path().to_path_buf();
        let mut guia = guia_valido();
        guia.passos[0].fotos = vec!["../x.png".to_string()];
        assert!(guia.validar(&pasta).is_err());
    }

    #[test]
    fn validar_recusa_foto_que_nao_existe() {
        let guarda = pasta_temporaria("inexistente");
        let pasta = guarda.path().to_path_buf();
        let guia = guia_valido();
        assert!(guia.validar(&pasta).is_err());
    }

    #[test]
    fn validar_recusa_passo_sem_fazer() {
        let guarda = pasta_temporaria("sem-fazer");
        let pasta = guarda.path().to_path_buf();
        let mut guia = guia_valido();
        guia.passos[0].fazer = String::new();
        assert!(guia.validar(&pasta).is_err());
    }

    #[test]
    fn blocos_na_ordem_sem_secao_vazia() {
        let guarda = pasta_temporaria("blocos");
        let pasta = guarda.path().to_path_buf();
        fs::create_dir_all(pasta.join("fotos")).unwrap();
        fs::write(pasta.join("fotos/ferver.png"), b"png").unwrap();
        let mut guia = guia_valido();
        guia.em_maos = Vec::new();
        guia.quando_parar = Vec::new();
        let blocos = guia.blocos(&pasta).unwrap();
        let rotulos: Vec<&str> = blocos
            .iter()
            .filter_map(|b| match b {
                Bloco::Secao(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            rotulos,
            vec![
                "Passo 1",
                "Como saber que ficou pronto",
                "Dúvidas respondidas",
                "Ainda sem resposta"
            ]
        );
        assert!(blocos.iter().any(|b| matches!(b, Bloco::Figura { .. })));
        assert!(blocos
            .iter()
            .any(|b| matches!(b, Bloco::Item(t) if t == "[FALTA: Qual filtro?]")));
    }

    #[test]
    fn ler_e_gravar_devolve_igual() {
        let guarda = pasta_temporaria("ida-e-volta");
        let pasta = guarda.path().to_path_buf();
        fs::create_dir_all(pasta.join("fotos")).unwrap();
        fs::write(pasta.join("fotos/ferver.png"), b"png").unwrap();
        let guia = guia_valido();
        guia.gravar(&pasta).unwrap();
        assert_eq!(Guia::ler(&pasta).unwrap(), guia);
    }

    #[test]
    fn sem_sigilo_limpa_os_textos_e_deixa_as_fotos() {
        let mut guia = guia_valido();
        guia.passos[0].fazer = "Abra a ficha de Ana Teles.".to_string();
        guia.perguntas[0].resposta = "CPF 529.982.247-25".to_string();
        guia.sem_sigilo(&["Ana Teles".to_string()]);
        assert_eq!(guia.passos[0].fazer, "Abra a ficha de [retirado].");
        assert_eq!(guia.perguntas[0].resposta, "CPF [retirado]");
        assert_eq!(guia.passos[0].fotos, ["fotos/ferver.png"]);
    }

    #[test]
    fn ler_recusa_campo_desconhecido() {
        let guarda = pasta_temporaria("desconhecido");
        let pasta = guarda.path().to_path_buf();
        fs::write(
            pasta.join("guia.json"),
            r#"{"titulo":"x","passos":[{"fazer":"y","extra":1}]}"#,
        )
        .unwrap();
        assert!(Guia::ler(&pasta).is_err());
    }
}
