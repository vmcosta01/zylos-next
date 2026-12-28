//! O lado das páginas de [`crate::esquecer`].

use std::collections::HashSet;
use std::path::PathBuf;

use rusqlite::{params, Transaction};

use super::{conhecidos, juntar, Arquivo, Autor, Cerebro, ANEXOS, GERAL, LIXEIRA};
use crate::esquecer::{Nomes, Previa, Sai, Saiu};
use crate::ligacoes::achar;
use crate::Erro;

/// O que acontece com uma página.
enum Destino {
    Fica,
    Sai,
    /// O texto novo do arquivo e as frases que saíram.
    Muda(String, Vec<String>),
}

impl Cerebro {
    /// O que [`Self::esquecer`] vai tirar. Nada muda.
    pub fn previa_de_esquecer(&self, nomes: &Nomes) -> Result<Previa, Erro> {
        self.operar(|tx, paginas| {
            let mut previa = Previa::default();
            let mut saem = HashSet::new();
            for a in paginas {
                let p = &a.pagina;
                let frases = match destino(a, nomes)? {
                    Destino::Fica => continue,
                    Destino::Sai => {
                        saem.insert(p.id.clone());
                        Vec::new()
                    }
                    Destino::Muda(_, frases) => frases,
                };
                previa.paginas.push(Sai {
                    id: p.id.clone(),
                    titulo: p.titulo.clone(),
                    cliente: p.cliente.clone(),
                    frases,
                });
            }
            previa.anexos = self.anexos_que_saem(nomes, paginas, &saem)?;
            previa.recados = super::caixa::que_citam(tx, nomes)?;
            previa.antigos = versoes_que_citam(tx, nomes)?
                .iter()
                .filter(|(id, _)| !saem.contains(id))
                .count()
                + self.na_lixeira_citam(nomes)?.len();
            Ok(previa)
        })
    }

    /// Tira tudo o que cita `nomes`, menos as páginas e os recados de `manter`. Não tem volta.
    pub fn esquecer(&self, nomes: &Nomes, manter: &HashSet<String>) -> Result<Saiu, Erro> {
        self.operar(|tx, paginas| {
            let mut saiu = Saiu::default();
            for a in paginas.iter().filter(|a| !manter.contains(&a.pagina.id)) {
                match destino(a, nomes)? {
                    Destino::Fica => {}
                    Destino::Sai => {
                        saiu.apagadas.insert(a.pagina.id.clone());
                    }
                    Destino::Muda(texto, _) => {
                        let p = &a.pagina;
                        self.guardar(tx, &p.id, &p.arquivo, p.versao + 1, Autor::Pessoa, &texto)?;
                        saiu.mudadas.insert(p.id.clone());
                    }
                }
            }
            for anexo in self.anexos_que_saem(nomes, paginas, &saiu.apagadas)? {
                remover(&self.pasta.join(anexo))?;
            }
            for a in paginas {
                if saiu.apagadas.contains(&a.pagina.id) {
                    remover(&self.pasta.join(&a.pagina.arquivo))?;
                }
            }
            for arquivo in self.na_lixeira_citam(nomes)? {
                remover(&arquivo)?;
            }
            for (id, versao) in versoes_que_citam(tx, nomes)? {
                if !manter.contains(&id) {
                    tx.execute(
                        "DELETE FROM versoes WHERE pagina_id = ?1 AND versao = ?2",
                        params![id, versao],
                    )?;
                }
            }
            for (chave, _) in super::caixa::que_citam(tx, nomes)? {
                if !manter.contains(&chave) {
                    super::caixa::resolvido(tx, &chave, None)?;
                }
            }
            let vivas: HashSet<&str> = paginas.iter().map(|a| a.pagina.id.as_str()).collect();
            for (id, c) in conhecidos(tx)? {
                let apagada = saiu.apagadas.contains(&id);
                // Apagada antes de hoje: só o nome do arquivo ainda diz de quem era.
                let antiga = !vivas.contains(id.as_str()) && nomes.cita(&c.arquivo);
                if !(apagada || antiga) {
                    continue;
                }
                saiu.apagadas.insert(id.clone());
                tx.execute("DELETE FROM versoes WHERE pagina_id = ?1", [&id])?;
                if nomes.cita(&id) {
                    tx.execute("DELETE FROM paginas WHERE id = ?1", [&id])?;
                } else {
                    // Fica o número dela: sem ele, a importação dos Espaços a traria de volta.
                    tx.execute(
                        "UPDATE paginas SET arquivo = ?2, resumo = '' WHERE id = ?1",
                        params![id, format!(".esquecida/{id}")],
                    )?;
                }
            }
            self.tirar_pastas_vazias(nomes)?;
            Ok(saiu)
        })
    }

    /// Os anexos com o nome no caminho, e os que só as páginas que saem mostravam.
    fn anexos_que_saem(
        &self,
        nomes: &Nomes,
        paginas: &[Arquivo],
        saem: &HashSet<String>,
    ) -> Result<Vec<String>, Erro> {
        let usa = |sai: bool| -> HashSet<String> {
            paginas
                .iter()
                .filter(|a| saem.contains(&a.pagina.id) == sai)
                .flat_map(|a| achar(&a.pagina.corpo))
                .filter(|l| l.embutida)
                .map(|l| l.alvo.rsplit('/').next().unwrap_or_default().to_string())
                .collect()
        };
        let (so_dali, dos_outros) = (usa(true), usa(false));
        let mut achados = Vec::new();
        for pasta in std::fs::read_dir(&self.pasta)? {
            let pasta = pasta?;
            let dono = pasta.file_name().to_string_lossy().into_owned();
            let anexos = pasta.path().join(ANEXOS);
            if dono.starts_with('.') || !anexos.is_dir() {
                continue;
            }
            for item in std::fs::read_dir(anexos)? {
                let item = item?;
                let nome = item.file_name().to_string_lossy().into_owned();
                let dele = nomes.cita(&dono) || nomes.cita(&nome) || so_dali.contains(&nome);
                if item.file_type()?.is_file() && dele && !dos_outros.contains(&nome) {
                    achados.push(format!("{dono}/{ANEXOS}/{nome}"));
                }
            }
        }
        achados.sort();
        Ok(achados)
    }

    fn na_lixeira_citam(&self, nomes: &Nomes) -> Result<Vec<PathBuf>, Erro> {
        let lixeira = self.pasta.join(LIXEIRA);
        if !lixeira.is_dir() {
            return Ok(Vec::new());
        }
        let mut achados = Vec::new();
        for item in std::fs::read_dir(lixeira)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let texto = std::fs::read(item.path())?;
            let nome = item.file_name();
            if nomes.cita(&String::from_utf8_lossy(&texto)) || nomes.cita(&nome.to_string_lossy()) {
                achados.push(item.path());
            }
        }
        Ok(achados)
    }

    /// A pasta com o nome dele, se já não tem arquivo nenhum.
    fn tirar_pastas_vazias(&self, nomes: &Nomes) -> Result<(), Erro> {
        for pasta in std::fs::read_dir(&self.pasta)? {
            let pasta = pasta?;
            let nome = pasta.file_name().to_string_lossy().into_owned();
            if pasta.file_type()?.is_dir() && nome.to_lowercase() != GERAL && !nome.starts_with('.')
            {
                for dentro in std::fs::read_dir(pasta.path())? {
                    let dentro = dentro?;
                    let nome_dentro = dentro.file_name().to_string_lossy().into_owned();
                    if dentro.file_type()?.is_dir()
                        && (nomes.cita(&nome) || nomes.cita(&nome_dentro))
                    {
                        // Só sai se estiver vazia.
                        let _ = std::fs::remove_dir(dentro.path());
                    }
                }
                if nomes.cita(&nome) {
                    let _ = std::fs::remove_dir(pasta.path());
                }
            }
        }
        Ok(())
    }
}

fn destino(a: &Arquivo, nomes: &Nomes) -> Result<Destino, Erro> {
    let p = &a.pagina;
    // O caminho leva o cliente, o caderno e o nome do arquivo.
    if [&p.arquivo, &p.titulo, &p.id].iter().any(|t| nomes.cita(t)) {
        return Ok(Destino::Sai);
    }
    if !nomes.cita(&format!("{}\n{}", a.topo, p.corpo)) {
        return Ok(Destino::Fica);
    }
    let (corpo, mut frases) = nomes.tirar_frases(&p.corpo);
    if corpo.trim().is_empty() && !p.corpo.trim().is_empty() {
        return Ok(Destino::Sai);
    }
    let mut topo = a.topo.clone();
    if let Some(cabecalho) = a.cabecalho.as_ref().filter(|_| nomes.cita(&topo)) {
        let mut limpo = cabecalho.clone();
        for lista in [&mut limpo.apelidos, &mut limpo.etiquetas] {
            lista.retain(|t| {
                let cita = nomes.cita(t);
                if cita {
                    frases.push(t.clone());
                }
                !cita
            });
        }
        limpo.outras.retain(|chave, valor| {
            let valor = serde_yaml::to_string(valor).unwrap_or_default();
            !nomes.cita(&format!("{chave} {valor}"))
        });
        topo = juntar(&limpo, "")?;
    }
    Ok(Destino::Muda(format!("{topo}{corpo}"), frases))
}

fn versoes_que_citam(tx: &Transaction<'_>, nomes: &Nomes) -> Result<Vec<(String, i64)>, Erro> {
    let mut consulta = tx.prepare("SELECT pagina_id, versao, texto FROM versoes")?;
    let mut linhas = consulta.query([])?;
    let mut achadas = Vec::new();
    while let Some(l) = linhas.next()? {
        if nomes.cita(&l.get::<_, String>(2)?) {
            achadas.push((l.get(0)?, l.get(1)?));
        }
    }
    Ok(achadas)
}

fn remover(arquivo: &std::path::Path) -> Result<(), Erro> {
    match std::fs::remove_file(arquivo) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}
