//! F39.43: o lugar de cada mensagem no `chat.jsonl`, para abrir uma conversa longa lendo só o
//! trecho pedido. O índice vive na memória, por arquivo, e lê do disco só o que foi acrescentado.
//!
//! O arquivo é só de acréscimo: vale a última linha de cada id, na posição da primeira. Linha
//! ilegível (cortada por queda) fica de fora.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use crate::projeto::Mensagem;

/// Mais índices guardados ao mesmo tempo; passou disso, começa de novo.
const MAX_ARQUIVOS: usize = 64;
/// Bytes do começo do arquivo que dizem se ele ainda é o mesmo.
const MAX_CABECA: u64 = 256;

#[derive(Clone, Copy)]
struct Lugar {
    id: u64,
    tarefa: Option<u64>,
    inicio: u64,
    tamanho: usize,
}

#[derive(Clone, Default)]
struct Indice {
    /// Até onde o arquivo foi lido, sempre no fim de uma linha.
    lido_ate: u64,
    cabeca: Vec<u8>,
    /// Na ordem da primeira aparição do id.
    ordem: Vec<Lugar>,
    posicao: HashMap<u64, usize>,
}

impl Indice {
    fn por(&mut self, lugar: Lugar) {
        match self.posicao.get(&lugar.id) {
            Some(&i) => self.ordem[i] = lugar,
            None => {
                self.posicao.insert(lugar.id, self.ordem.len());
                self.ordem.push(lugar);
            }
        }
    }
}

type Indices = Mutex<HashMap<PathBuf, Arc<Mutex<Indice>>>>;

/// O índice do arquivo. A trava geral só dura a busca no mapa; o disco é lido com a do arquivo.
fn indice_de(arquivo: &Path) -> Arc<Mutex<Indice>> {
    static INDICES: OnceLock<Indices> = OnceLock::new();
    let mut mapa = INDICES
        .get_or_init(Indices::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if mapa.len() >= MAX_ARQUIVOS && !mapa.contains_key(arquivo) {
        mapa.clear();
    }
    mapa.entry(arquivo.to_path_buf()).or_default().clone()
}

/// Lê o que o arquivo ganhou desde a última vez. Devolve a linha final ainda sem `\n`, se ela já
/// é uma mensagem inteira: vale na leitura, mas só entra no índice quando a linha fechar.
fn atualizar(indice: &mut Indice, leitor: &mut BufReader<File>) -> std::io::Result<Option<Lugar>> {
    let tamanho = leitor.get_ref().metadata()?.len();
    let mut cabeca = Vec::new();
    leitor.by_ref().take(MAX_CABECA).read_to_end(&mut cabeca)?;
    // Encolheu ou mudou de começo: é outro arquivo.
    if tamanho < indice.lido_ate || !cabeca.starts_with(&indice.cabeca) {
        *indice = Indice::default();
    }
    leitor.seek(SeekFrom::Start(indice.lido_ate))?;
    let mut linha = Vec::new();
    let mut aberta = None;
    while leitor.read_until(b'\n', &mut linha)? > 0 {
        let fechada = linha.ends_with(b"\n");
        if let Ok(m) = serde_json::from_slice::<Mensagem>(&linha) {
            let lugar = Lugar {
                id: m.id,
                tarefa: m.tarefa,
                inicio: indice.lido_ate,
                tamanho: linha.len(),
            };
            if fechada {
                indice.por(lugar);
            } else {
                aberta = Some(lugar);
            }
        }
        if fechada {
            indice.lido_ate += linha.len() as u64;
        }
        linha.clear();
    }
    if indice.cabeca.len() < cabeca.len() {
        // Só o que já foi lido em linhas fechadas: a linha aberta ainda pode mudar.
        cabeca.truncate(usize::try_from(indice.lido_ate).unwrap_or(usize::MAX));
        indice.cabeca = cabeca;
    }
    Ok(aberta)
}

/// Página de mensagens: `antes` fica só com as que vêm antes da mensagem com esse id na ordem;
/// `limite` pega as últimas N delas.
#[derive(Default, Clone, Copy)]
pub struct Pagina {
    pub limite: Option<usize>,
    pub antes: Option<u64>,
}

/// As mensagens da página, mais velhas primeiro, lendo do disco só as linhas delas.
/// Arquivo ausente: vazio.
pub(crate) fn ler(arquivo: &Path, tarefa: Option<Option<u64>>, pagina: Pagina) -> Vec<Mensagem> {
    com_indice(arquivo, |ordem, leitor| {
        let fim = match pagina.antes {
            None => ordem.len(),
            // Id que não existe não tem nada antes: devolver o fim repetiria a última página.
            Some(id) => ordem.iter().position(|l| l.id == id).unwrap_or(0),
        };
        let mut lugares: Vec<Lugar> = ordem[..fim]
            .iter()
            .filter(|l| tarefa.is_none_or(|t| l.tarefa == t))
            .copied()
            .collect();
        if let Some(limite) = pagina.limite {
            lugares.drain(..lugares.len().saturating_sub(limite));
        }
        ler_lugares(leitor, &lugares)
    })
    .unwrap_or_default()
}

fn ler_lugares(leitor: &mut BufReader<File>, lugares: &[Lugar]) -> std::io::Result<Vec<Mensagem>> {
    let mut mensagens = Vec::with_capacity(lugares.len());
    let mut linha = Vec::new();
    let mut aqui = leitor.stream_position()?;
    for l in lugares {
        // Relativo: linhas vizinhas saem do mesmo bloco já lido.
        leitor.seek_relative(l.inicio as i64 - aqui as i64)?;
        linha.resize(l.tamanho, 0);
        leitor.read_exact(&mut linha)?;
        aqui = l.inicio + l.tamanho as u64;
        mensagens.extend(serde_json::from_slice::<Mensagem>(&linha).ok());
    }
    Ok(mensagens)
}

/// O id da última mensagem na ordem (0 se não há nenhuma), sem ler os textos.
pub(crate) fn ultimo_id(arquivo: &Path) -> u64 {
    com_indice(arquivo, |ordem, _| Ok(ordem.last().map_or(0, |l| l.id))).unwrap_or(0)
}

/// Põe o índice em dia e entrega a ordem das mensagens a `usar`.
fn com_indice<T>(
    arquivo: &Path,
    usar: impl FnOnce(&[Lugar], &mut BufReader<File>) -> std::io::Result<T>,
) -> std::io::Result<T> {
    let mut leitor = BufReader::new(File::open(arquivo)?);
    let guardado = indice_de(arquivo);
    let mut indice = guardado.lock().unwrap_or_else(|e| e.into_inner());
    match atualizar(&mut indice, &mut leitor)? {
        None => usar(&indice.ordem, &mut leitor),
        Some(aberta) => {
            let mut com_aberta = indice.clone();
            com_aberta.por(aberta);
            usar(&com_aberta.ordem, &mut leitor)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn linha(id: u64, texto: &str) -> String {
        serde_json::json!({
            "id": id,
            "autor": {"tipo": "pessoa", "nome": "Ana"},
            "texto": texto,
            "em": "2026-01-01T00:00:00Z",
        })
        .to_string()
    }

    fn escrever(p: &Path, conteudo: &str) {
        let mut f = File::create(p).unwrap();
        f.write_all(conteudo.as_bytes()).unwrap();
    }

    fn ids(msgs: &[Mensagem]) -> Vec<u64> {
        msgs.iter().map(|m| m.id).collect()
    }

    #[test]
    fn ultima_versao_vale_na_posicao_da_primeira() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        escrever(
            &p,
            &format!(
                "{}\n{}\n{}\n",
                linha(1, "um"),
                linha(2, "dois"),
                linha(1, "um de novo")
            ),
        );
        let msgs = ler(&p, None, Pagina::default());
        assert_eq!(ids(&msgs), vec![1, 2]);
        assert_eq!(msgs[0].texto, "um de novo");
    }

    #[test]
    fn acrescimo_depois_da_primeira_leitura_aparece() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        escrever(&p, &format!("{}\n", linha(1, "um")));
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1]);
        let mut f = File::options().append(true).open(&p).unwrap();
        writeln!(f, "{}", linha(2, "dois")).unwrap();
        drop(f);
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1, 2]);
    }

    #[test]
    fn arquivo_trocado_por_outro_menor_e_relido() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        escrever(&p, &format!("{}\n{}\n", linha(1, "um"), linha(2, "dois")));
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1, 2]);
        escrever(&p, &format!("{}\n", linha(9, "nove")));
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![9]);
    }

    #[test]
    fn pagina_com_limite_e_antes() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        let mut conteudo = String::new();
        for id in 1..=5u64 {
            conteudo.push_str(&format!("{}\n", linha(id, &format!("m{id}"))));
        }
        escrever(&p, &conteudo);
        let pagina = Pagina {
            limite: Some(2),
            antes: Some(4),
        };
        let msgs = ler(&p, None, pagina);
        assert_eq!(ids(&msgs), vec![2, 3]);
    }

    #[test]
    fn mensagem_inteira_sem_a_quebra_ja_aparece_e_nao_se_repete() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        escrever(&p, &format!("{}\n{}", linha(1, "um"), linha(2, "dois")));
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1, 2]);
        assert_eq!(ultimo_id(&p), 2);
        let mut f = File::options().append(true).open(&p).unwrap();
        write!(f, "\n{}\n", linha(3, "três")).unwrap();
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1, 2, 3]);
    }

    #[test]
    fn linha_cortada_no_fim_nao_conta_e_completada_depois_aparece() {
        let pasta = tempfile::tempdir().unwrap();
        let p = pasta.path().join("chat.jsonl");
        escrever(&p, &format!("{}\n", linha(1, "um")));
        let (comeco, resto) = (&linha(2, "dois")[..20], &linha(2, "dois")[20..]);
        let mut f = File::options().append(true).open(&p).unwrap();
        f.write_all(comeco.as_bytes()).unwrap();
        drop(f);
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1]);
        let mut f = File::options().append(true).open(&p).unwrap();
        writeln!(f, "{resto}").unwrap();
        drop(f);
        assert_eq!(ids(&ler(&p, None, Pagina::default())), vec![1, 2]);
    }
}
