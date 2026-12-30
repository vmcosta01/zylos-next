//! Esquecer de verdade (F89.11): o texto sai dos arquivos de hoje e das versões antigas.
//!
//! O repositório inteiro é reescrito (`git fast-export` e `git fast-import`) e o que sobrou das
//! versões antigas é apagado. Todo commit continua lá, com data e autor, mas troca de id: a
//! tabela em `.git/zylos-ids` leva o id antigo ao novo, para o desfazer continuar valendo.

use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::process::Stdio;

use super::*;

/// O que a limpeza vai olhar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trecho<'a> {
    /// O conteúdo de um arquivo, de hoje ou de uma versão antiga.
    Arquivo(&'a str),
    /// O motivo escrito num commit.
    Motivo,
}

/// O texto sem o que tem de sair, ou `None` se não há nada a tirar.
pub type Limpar<'a> = &'a dyn Fn(Trecho<'_>, &str) -> Option<String>;

const IDS: &str = "zylos-ids";
const COPIA: &str = "zylos-copia";
const MARCAS: &str = "zylos-marcas";
/// Onde o git guarda, fora dos commits, o texto do último commit ou desfazer.
const SOBRAS: [&str; 5] = [
    "COMMIT_EDITMSG",
    "MERGE_MSG",
    "ORIG_HEAD",
    "REVERT_HEAD",
    "AUTO_MERGE",
];
const SEM_MOTIVO: &str = "Motivo apagado a pedido";

impl Conhecimento {
    /// Passa `limpar` em cada versão de cada arquivo e em cada motivo. Não tem volta. Devolve
    /// quantos textos mudaram.
    pub fn esquecer(&self, limpar: Limpar<'_>) -> Resultado<usize> {
        let _vez = self.escrita.lock().unwrap_or_else(PoisonError::into_inner);
        // O que alguém mudou à mão entra no histórico antes, para não se perder.
        self.git(&["add", "-A"])?;
        if !self.nada_para_commit()? {
            let meta = MetaCommit {
                origem: Origem::Pessoa,
                acao: None,
            };
            self.git(&[
                "commit",
                "-q",
                "-m",
                &mensagem("Mudança feita à mão", &meta),
            ])?;
        }
        let mudaram = self.reescrever(limpar);
        for sobra in [COPIA, MARCAS] {
            self.apagar_do_git(sobra)?;
        }
        let mudaram = mudaram?;
        // Mesmo sem mudança: uma vez interrompida no meio pode ter deixado versões soltas.
        for sobra in SOBRAS {
            self.apagar_do_git(sobra)?;
        }
        self.git(&["reflog", "expire", "--expire=now", "--all"])?;
        self.git(&["gc", "-q", "--prune=now"])?;
        Ok(mudaram)
    }

    fn reescrever(&self, limpar: Limpar<'_>) -> Resultado<usize> {
        let copia = self.no_git(COPIA);
        let (mudaram, antigos) = self.copiar_limpo(&copia, limpar)?;
        if mudaram == 0 {
            return Ok(0);
        }
        let entrada = File::open(&copia).map_err(|e| ErroEvolucao::io(&copia, e))?;
        let marcas = self.no_git(MARCAS);
        let destino = format!("--export-marks={}", marcas.display());
        let mut comando = self.comando(&["fast-import", "--quiet", "--force", &destino]);
        saida_de(comando.stdin(entrada), "fast-import")?;
        let marcas = std::fs::read_to_string(&marcas).map_err(|e| ErroEvolucao::io(&marcas, e))?;
        let trocas: HashMap<&str, &str> = marcas
            .lines()
            .filter_map(|l| l.split_once(' '))
            .filter_map(|(marca, novo)| Some((antigos.get(marca)?.as_str(), novo)))
            .collect();
        self.gravar_ids(&trocas)?;
        self.git(&["reset", "-q", "--hard"])?;
        Ok(mudaram)
    }

    /// Grava em `copia` o repositório inteiro, já limpo. Devolve quantos textos mudaram e o id
    /// antigo de cada commit, pela marca.
    fn copiar_limpo(
        &self,
        copia: &Path,
        limpar: Limpar<'_>,
    ) -> Resultado<(usize, HashMap<String, String>)> {
        let objetos = self.git(&["rev-list", "--objects", "HEAD"])?;
        let arquivos: HashMap<&str, &str> =
            objetos.lines().filter_map(|l| l.split_once(' ')).collect();
        let io = |e| ErroEvolucao::io(copia, e);
        let mut comando = self.comando(&[
            "fast-export",
            "--show-original-ids",
            "--reencode=no",
            "--signed-tags=strip",
            "HEAD",
        ]);
        // Sem cano para os erros: cheio e sem quem leia, ele pararia os dois.
        let mut git = comando
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| falhou("fast-export", e))?;
        let Some(saida) = git.stdout.take() else {
            return Err(falhou("fast-export", "sem saída"));
        };
        let mut lidos = BufReader::new(saida);
        let mut gravar = BufWriter::new(File::create(copia).map_err(io)?);
        let (mut mudaram, mut antigos) = (0, HashMap::new());
        let (mut commit, mut marca, mut id) = (false, String::new(), String::new());
        let mut linha = Vec::new();
        while lidos.read_until(b'\n', &mut linha).map_err(io)? > 0 {
            let texto = String::from_utf8_lossy(&linha);
            let texto = texto.trim_end();
            if let Some(tamanho) = texto.strip_prefix("data ") {
                let tamanho = tamanho.parse().map_err(|e| falhou("fast-export", e))?;
                let mut dados = vec![0; tamanho];
                lidos.read_exact(&mut dados).map_err(io)?;
                let trecho = if commit {
                    antigos.insert(marca.clone(), id.clone());
                    Some(Trecho::Motivo)
                } else {
                    arquivos.get(id.as_str()).map(|a| Trecho::Arquivo(a))
                };
                let novo = trecho
                    .zip(std::str::from_utf8(&dados).ok())
                    .and_then(|(trecho, texto)| limpar(trecho, texto));
                if let Some(mut novo) = novo {
                    if commit && novo.lines().next().is_none_or(|l| l.trim().is_empty()) {
                        novo = format!("{SEM_MOTIVO}\n\n{}", novo.trim_start());
                    }
                    dados = novo.into_bytes();
                    mudaram += 1;
                }
                writeln!(gravar, "data {}", dados.len()).map_err(io)?;
                gravar.write_all(&dados).map_err(io)?;
            } else {
                match texto.split_once(' ') {
                    None if texto == "blob" => commit = false,
                    Some(("commit", _)) => commit = true,
                    Some(("mark", m)) => marca = m.to_string(),
                    Some(("original-oid", o)) => id = o.to_string(),
                    _ => {}
                }
                gravar.write_all(&linha).map_err(io)?;
            }
            linha.clear();
        }
        gravar.flush().map_err(io)?;
        let fim = git.wait().map_err(io)?;
        if !fim.success() {
            return Err(falhou("fast-export", fim));
        }
        Ok((mudaram, antigos))
    }

    /// Junta as trocas novas às de outras vezes: o id de antes da primeira leva ao de hoje.
    fn gravar_ids(&self, trocas: &HashMap<&str, &str>) -> Resultado<()> {
        let antes = self.ids()?;
        let de_antes = antes.iter().map(|(velho, meio)| {
            let hoje = trocas.get(meio.as_str()).copied().unwrap_or(meio);
            (velho.as_str(), hoje)
        });
        let todas: BTreeMap<&str, &str> = de_antes
            .chain(trocas.iter().map(|(velho, novo)| (*velho, *novo)))
            .filter(|(velho, novo)| velho != novo)
            .collect();
        let linhas = todas
            .iter()
            .map(|(velho, novo)| format!("{velho} {novo}\n"));
        let p = self.no_git(IDS);
        std::fs::write(&p, linhas.collect::<String>()).map_err(|e| ErroEvolucao::io(&p, e))
    }

    fn ids(&self) -> Resultado<BTreeMap<String, String>> {
        let p = self.no_git(IDS);
        let texto = match std::fs::read_to_string(&p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            lido => lido.map_err(|e| ErroEvolucao::io(&p, e))?,
        };
        let pares = texto.lines().filter_map(|l| l.split_once(' '));
        Ok(pares.map(|(v, n)| (v.into(), n.into())).collect())
    }

    /// O id de hoje de um commit que pode ter trocado de id.
    pub(super) fn id_de_hoje(&self, id: &str) -> Resultado<String> {
        let ids = self.ids()?;
        let achado = ids.range(id.to_string()..).next();
        let achado = achado.filter(|(velho, _)| velho.starts_with(id));
        Ok(achado.map_or(id, |(_, novo)| novo).to_string())
    }

    fn no_git(&self, nome: &str) -> PathBuf {
        self.raiz.join(".git").join(nome)
    }

    fn apagar_do_git(&self, nome: &str) -> Resultado<()> {
        let p = self.no_git(nome);
        match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(ErroEvolucao::io(&p, e)),
            _ => Ok(()),
        }
    }
}

fn falhou(comando: &str, e: impl std::fmt::Display) -> ErroEvolucao {
    ErroEvolucao::Git {
        comando: comando.into(),
        saida: e.to_string(),
    }
}
