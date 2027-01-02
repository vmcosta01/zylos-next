//! De onde a ponte lê (F73.11). É o único módulo que troca nomes públicos por tabelas e colunas.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zylos_bancos_locais::access::Access;
use zylos_bancos_locais::dbf::Dbf;
use zylos_bancos_locais::servidores::{Endereco, Remoto};
use zylos_bancos_locais::sqlite::Sqlite;
use zylos_bancos_locais::{
    BancoLocal, ClasseErro, ErroBanco, Indice, Pagina, Resultado, Tabela, Valor,
};

use crate::autorizacao::Autorizacao;
use crate::contrato::ConsultaConferida;
use crate::mapa::{conferir_tela, Mapa};

const MAX_DBF: usize = 2_000;
const MAX_EXECUTAVEL: u64 = 1024 * 1024 * 1024;
const PAGINA: usize = 500;

/// Onde está o banco do programa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Origem {
    Sqlite {
        arquivo: PathBuf,
    },
    /// dBase guarda uma tabela por arquivo: a origem é a pasta.
    Dbf {
        pasta: PathBuf,
        codificacao: Option<String>,
    },
    /// `.mdb` do Access 97 a 2003. A codificação só vale para o Access 97.
    Access {
        arquivo: PathBuf,
        codificacao: Option<String>,
    },
    /// O NOME do segredo com o endereço, nunca o endereço.
    Servidor {
        segredo: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tetos {
    /// Tamanho do banco em arquivo.
    pub bytes: u64,
    pub prazo: Duration,
    /// Linhas olhadas por consulta com filtro.
    pub varridas: usize,
}

impl Default for Tetos {
    fn default() -> Self {
        Self {
            bytes: 2 * 1024 * 1024 * 1024,
            prazo: Duration::from_secs(30),
            varridas: 200_000,
        }
    }
}

/// Só abre o que está dentro da autorização.
pub fn abrir(
    a: &Autorizacao,
    o: &Origem,
    endereco: Option<&str>,
    t: &Tetos,
) -> Resultado<Box<dyn BancoLocal>> {
    Ok(match o {
        Origem::Sqlite { arquivo } => {
            Box::new(Sqlite::abrir(&dentro(a, arquivo)?, t.bytes, t.prazo)?)
        }
        Origem::Dbf { pasta, codificacao } => Box::new(PastaDbf::abrir(
            &dentro(a, pasta)?,
            t.bytes,
            codificacao.clone(),
        )?),
        Origem::Access {
            arquivo,
            codificacao,
        } => Box::new(Access::abrir(
            &dentro(a, arquivo)?,
            t.bytes,
            codificacao.as_deref(),
        )?),
        Origem::Servidor { segredo } => {
            let endereco = endereco.ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Acesso,
                    format!("o segredo {segredo} não está no cofre"),
                    "guarde nele o endereço do banco com um usuário só de leitura",
                )
            })?;
            Box::new(Remoto::abrir(&Endereco::ler(endereco)?, t.prazo)?)
        }
    })
}

fn dentro(a: &Autorizacao, alvo: &Path) -> Resultado<PathBuf> {
    a.dentro(alvo).map_err(|e| {
        ErroBanco::novo(
            ClasseErro::Acesso,
            e.to_string(),
            "use um caminho dentro das pastas autorizadas ou autorize de novo",
        )
    })
}

/// SHA-256 do executável (caminho relativo à primeira pasta autorizada que o tem): é a versão
/// do programa.
pub fn sha_do_programa(a: &Autorizacao, executavel: &str) -> Resultado<String> {
    let caminho = a
        .pedido
        .pastas
        .iter()
        .map(|p| p.join(executavel))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Acesso,
                format!("o executável {executavel} não está nas pastas autorizadas"),
                "diga o caminho a partir da pasta do programa",
            )
        })?;
    let mut arquivo = File::open(dentro(a, &caminho)?)?;
    if arquivo.metadata()?.len() > MAX_EXECUTAVEL {
        return Err(ErroBanco::novo(
            ClasseErro::NaoSuportado,
            "o executável passa de 1 GB",
            "aponte o programa, não o instalador",
        ));
    }
    let mut h = Sha256::new();
    std::io::copy(&mut arquivo, &mut h)?;
    Ok(hex::encode(h.finalize()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resposta {
    /// Nomes públicos, na ordem pedida.
    pub campos: Vec<String>,
    pub linhas: Vec<Vec<Valor>>,
    pub continuacao: Option<String>,
    /// `false` = há mais o que olhar: não achar aqui não quer dizer que não exista.
    pub completo: bool,
}

/// Onde a consulta com filtro parou: a página e quantas linhas dela já foram olhadas.
#[derive(Default, Serialize, Deserialize)]
struct Parada {
    p: Option<String>,
    i: usize,
}

/// Lê um recurso provado. O filtro compara como a tela mostra (caixa, pontuação e data
/// equivalentes), por isso é feito aqui, olhando linha a linha até o teto `varridas`.
pub fn consultar(
    b: &dyn BancoLocal,
    mapa: &Mapa,
    c: &ConsultaConferida,
    varridas: usize,
) -> Resultado<Resposta> {
    let (nome, tabela) = mapa
        .provadas()
        .into_iter()
        .find(|(_, t)| t.recurso == c.recurso)
        .ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                format!("o recurso {} não está provado no mapa", c.recurso),
                "termine as três provas da tabela",
            )
        })?;
    let atual = b.tabela(nome)?;
    if let Some(motivo) = atual.ilegivel {
        return Err(ErroBanco::novo(
            ClasseErro::NaoSuportado,
            format!("o recurso {} não pode ser lido: {motivo}", c.recurso),
            "escolha outro caminho para este dado",
        ));
    }
    if mapa.estrutura_mudou(nome, &atual) {
        return Err(ErroBanco::novo(
            ClasseErro::Mudou,
            format!("a estrutura de {} mudou desde a prova", c.recurso),
            "mapeie e prove a tabela de novo",
        ));
    }
    let coluna = |campo: &String| {
        tabela.campos.get(campo).cloned().ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Selecao,
                format!("o campo {campo} não está no mapa"),
                "gere a ponte de novo",
            )
        })
    };
    let colunas: Vec<String> = c.campos.iter().map(coluna).collect::<Resultado<_>>()?;
    let filtros = c
        .filtros
        .iter()
        .map(|(campo, visto)| Ok((coluna(campo)?, visto.clone())))
        .collect::<Resultado<BTreeMap<_, _>>>()?;

    let mut parada = match &c.depois {
        None => Parada::default(),
        Some(d) => hex::decode(d)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Selecao,
                    "continuação malformada",
                    "recomece sem `depois`",
                )
            })?,
    };
    let mut linhas = Vec::new();
    let mut olhadas = 0;
    // Sem filtro toda linha serve: basta pedir o que falta.
    let por_pagina = if filtros.is_empty() { c.max } else { PAGINA };
    let resto = loop {
        let pagina = b.ler(nome, parada.p.as_deref(), por_pagina)?;
        let posicoes = colunas
            .iter()
            .map(|c| pagina.colunas.iter().position(|p| p == c))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Mudou,
                    "uma coluna do mapa sumiu do banco",
                    "mapeie a tabela de novo",
                )
            })?;
        for linha in pagina.linhas.iter().skip(parada.i) {
            if linhas.len() >= c.max || olhadas >= varridas {
                break;
            }
            parada.i += 1;
            olhadas += 1;
            let serve = filtros.is_empty()
                || conferir_tela(&pagina.colunas, linha, &filtros)
                    .map_err(|e| ErroBanco::novo(ClasseErro::Selecao, e, "corrija o filtro"))?
                    .values()
                    .all(|bate| *bate);
            if serve {
                linhas.push(posicoes.iter().map(|i| linha[*i].clone()).collect());
            }
        }
        if parada.i < pagina.linhas.len() {
            break Some(parada);
        }
        match pagina.continuacao {
            None => break None,
            Some(p) => {
                parada = Parada { p: Some(p), i: 0 };
                if linhas.len() >= c.max || olhadas >= varridas {
                    break Some(parada);
                }
            }
        }
    };
    let continuacao = resto
        .map(|p| serde_json::to_vec(&p).map(hex::encode))
        .transpose()
        .map_err(|e| ErroBanco::novo(ClasseErro::Io, e.to_string(), "tente de novo"))?;
    Ok(Resposta {
        campos: c.campos.clone(),
        linhas,
        completo: continuacao.is_none(),
        continuacao,
    })
}

/// Os `.dbf` do primeiro nível de uma pasta, uma tabela por arquivo.
struct PastaDbf {
    /// Nome da tabela e arquivo, em ordem.
    arquivos: Vec<(String, PathBuf)>,
    teto: u64,
    codificacao: Option<String>,
    /// De nome, tamanho e data. O conteúdo é conferido por tabela, na continuação.
    impressao: String,
    /// A última tabela aberta: andar pelas páginas não copia o arquivo de novo a cada uma.
    aberta: RefCell<Option<(PathBuf, Dbf)>>,
}

impl PastaDbf {
    fn abrir(pasta: &Path, teto: u64, codificacao: Option<String>) -> Resultado<Self> {
        let mut arquivos = Vec::new();
        for entrada in std::fs::read_dir(pasta)? {
            let entrada = entrada?;
            let caminho = entrada.path();
            let e_dbf = caminho
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dbf"));
            // `file_type` não segue link: um link levaria para fora da autorização.
            if e_dbf && entrada.file_type()?.is_file() {
                let nome = caminho.file_stem().unwrap_or_default().to_string_lossy();
                arquivos.push((nome.into_owned(), caminho));
            }
        }
        if arquivos.is_empty() || arquivos.len() > MAX_DBF {
            return Err(ErroBanco::novo(
                ClasseErro::Selecao,
                format!("a pasta tem {} arquivos .dbf", arquivos.len()),
                format!("aponte uma pasta com 1 a {MAX_DBF}"),
            ));
        }
        arquivos.sort();
        let mut h = Sha256::new();
        for (nome, caminho) in &arquivos {
            let m = std::fs::metadata(caminho)?;
            let data = m
                .modified()?
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            h.update(format!("{nome}\0{}\0{data}\0", m.len()));
        }
        Ok(Self {
            arquivos,
            teto,
            codificacao,
            impressao: hex::encode(h.finalize()),
            aberta: RefCell::new(None),
        })
    }

    fn com<T>(&self, tabela: &str, usar: impl Fn(&Dbf) -> Resultado<T>) -> Resultado<T> {
        let (_, caminho) = self
            .arquivos
            .iter()
            .find(|(n, _)| n == tabela)
            .ok_or_else(|| {
                ErroBanco::novo(
                    ClasseErro::Selecao,
                    format!("a tabela {tabela} não existe na pasta"),
                    "veja a estrutura de novo",
                )
            })?;
        let mut aberta = self.aberta.borrow_mut();
        if let Some((c, dbf)) = aberta.as_ref() {
            if c == caminho {
                return usar(dbf);
            }
        }
        let dbf = Dbf::abrir(caminho, self.teto, self.codificacao.as_deref())?;
        let resultado = usar(&dbf);
        *aberta = Some((caminho.clone(), dbf));
        resultado
    }
}

impl BancoLocal for PastaDbf {
    fn tabelas(&self) -> Resultado<Vec<Tabela>> {
        let abrir = |(nome, _): &(String, PathBuf)| {
            // Uma tabela estragada não esconde as outras.
            self.tabela(nome).unwrap_or_else(|e| Tabela {
                nome: nome.clone(),
                colunas: Vec::new(),
                linhas: None,
                ilegivel: Some(e.mensagem),
            })
        };
        Ok(self.arquivos.iter().map(abrir).collect())
    }

    fn tabela(&self, nome: &str) -> Resultado<Tabela> {
        self.com(nome, |d| d.tabela(nome))
    }

    fn indices(&self, tabela: &str) -> Resultado<Vec<Indice>> {
        self.com(tabela, |d| d.indices(tabela))
    }

    fn ler(&self, tabela: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
        self.com(tabela, |d| d.ler(tabela, depois, max))
    }

    fn impressao(&self) -> &str {
        &self.impressao
    }

    /// Só nome, tamanho e data de cada `.dbf`; o memo (`.fpt`, `.dbt`) fica de fora.
    fn impressao_cobre_o_conteudo(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::autorizacao::{conferir, Entrada, Pedido};
    use crate::mapa::testes::tabela_base;
    use zylos_bancos_locais::Coluna;

    fn autorizar(pasta: &Path) -> Autorizacao {
        let p = Pedido {
            programa: "Loja".into(),
            pastas: vec![pasta.to_path_buf()],
            dono: "Dona Inventada da Silva".into(),
            autorizado_por: "Dona Inventada da Silva".into(),
            finalidade: "ler os clientes da própria loja para emitir relatório".into(),
            oferta_oficial: "nenhuma".into(),
            entradas: vec![Entrada::BancoAberto],
            dados_pessoais: vec![],
        };
        conferir(p, "teste", chrono::Utc::now()).unwrap()
    }

    /// Uma coluna C de 5, um registro.
    fn dbf(valor: &[u8; 5]) -> Vec<u8> {
        let mut b = vec![0u8; 64];
        b[0] = 0x03;
        b[4] = 1;
        b[8] = 65;
        b[10] = 6;
        b[32..36].copy_from_slice(b"NOME");
        b[43] = b'C';
        b[48] = 5;
        b.extend(b"\x0D ");
        b.extend(valor);
        b
    }

    #[test]
    fn pasta_de_dbf_mostra_a_estragada_sem_esconder_as_boas() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("CLIENTES.DBF"), dbf(b"Ana  ")).unwrap();
        std::fs::write(d.path().join("pedidos.dbf"), dbf(b"P1   ")).unwrap();
        std::fs::write(d.path().join("ruim.dbf"), b"lixo").unwrap();
        std::fs::write(d.path().join("nota.txt"), b"x").unwrap();
        let origem = Origem::Dbf {
            pasta: d.path().to_path_buf(),
            codificacao: None,
        };
        let b = abrir(&autorizar(d.path()), &origem, None, &Tetos::default()).unwrap();
        let t = b.tabelas().unwrap();
        let resumo: Vec<_> = t
            .iter()
            .map(|t| (t.nome.as_str(), t.ilegivel.is_some()))
            .collect();
        assert_eq!(
            resumo,
            [("CLIENTES", false), ("pedidos", false), ("ruim", true)]
        );
        let p = b.ler("pedidos", None, 10).unwrap();
        assert_eq!(p.linhas, [[Valor::Texto("P1".into())]]);
    }

    #[test]
    fn access_antigo_pelo_pedido_em_json() {
        let d = tempfile::tempdir().unwrap();
        let gz: &[u8] = include_bytes!(
            "../../zylos-bancos-locais/tests/dados/access/fixedTextTestV2000.mdb.gz"
        );
        let mut mdb = std::fs::File::create(d.path().join("loja.mdb")).unwrap();
        std::io::copy(&mut flate2::read::GzDecoder::new(gz), &mut mdb).unwrap();
        let origem = serde_json::json!({"tipo": "access", "arquivo": d.path().join("loja.mdb")});
        let origem: Origem = serde_json::from_value(origem).unwrap();
        let b = abrir(&autorizar(d.path()), &origem, None, &Tetos::default()).unwrap();
        let t = b.tabelas().unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(b.ler(&t[0].nome, None, 10).unwrap().linhas.len(), 2);
    }

    #[test]
    fn fora_da_autorizacao_e_segredo_que_falta() {
        let (d, fora) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let a = autorizar(d.path());
        std::fs::write(d.path().join("prog.exe"), b"binario").unwrap();
        std::fs::write(fora.path().join("x.db"), b"x").unwrap();
        let abre = |o| abrir(&a, &o, None, &Tetos::default()).err().unwrap().classe;
        assert_eq!(
            abre(Origem::Sqlite {
                arquivo: fora.path().join("x.db")
            }),
            ClasseErro::Acesso
        );
        assert_eq!(
            abre(Origem::Access {
                arquivo: fora.path().join("x.db"),
                codificacao: None
            }),
            ClasseErro::Acesso
        );
        assert_eq!(
            abre(Origem::Servidor {
                segredo: "BANCO".into()
            }),
            ClasseErro::Acesso
        );
        assert_eq!(sha_do_programa(&a, "prog.exe").unwrap().len(), 64);
        let vizinho = fora.path().join("x.db");
        assert!(sha_do_programa(&a, vizinho.to_str().unwrap()).is_err());
    }

    /// Páginas de 3 linhas; a continuação é a posição.
    struct Falso(Vec<&'static str>);

    impl BancoLocal for Falso {
        fn tabelas(&self) -> Resultado<Vec<Tabela>> {
            Ok(vec![tabela_base().estrutura.unwrap().0])
        }

        fn ler(&self, _: &str, depois: Option<&str>, max: usize) -> Resultado<Pagina> {
            let i: usize = depois.map_or(0, |d| d.parse().unwrap());
            let fim = self.0.len().min(i + max.min(3));
            Ok(Pagina {
                colunas: vec!["outra".into(), "id".into()],
                linhas: self.0[i..fim]
                    .iter()
                    .map(|v| vec![Valor::Nulo, Valor::Texto(v.to_string())])
                    .collect(),
                continuacao: (fim < self.0.len()).then(|| fim.to_string()),
            })
        }

        fn impressao(&self) -> &str {
            "falso"
        }
    }

    fn mapa() -> Mapa {
        let mut m = Mapa::novo("Loja");
        let t = m.tabela("clientes", "vendas");
        *t = tabela_base();
        t.recurso = "pessoas".into();
        t.campos = BTreeMap::from([("nome".into(), "id".into())]);
        m
    }

    fn pedir(filtro: Option<&str>, depois: Option<String>) -> ConsultaConferida {
        ConsultaConferida {
            recurso: "pessoas".into(),
            campos: vec!["nome".into()],
            filtros: filtro
                .map(|f| ("nome".to_string(), f.to_string()))
                .into_iter()
                .collect(),
            depois,
            max: 2,
        }
    }

    /// Junta todas as páginas e diz quantas foram.
    fn tudo(b: &Falso, filtro: Option<&str>, varridas: usize) -> (Vec<String>, usize) {
        let (mut nomes, mut depois, mut paginas) = (Vec::new(), None, 0);
        loop {
            let r = consultar(b, &mapa(), &pedir(filtro, depois), varridas).unwrap();
            assert_eq!(r.campos, ["nome"]);
            assert_eq!(r.completo, r.continuacao.is_none());
            nomes.extend(r.linhas.iter().map(|l| l[0].texto()));
            paginas += 1;
            depois = r.continuacao;
            if depois.is_none() || paginas > 50 {
                return (nomes, paginas);
            }
        }
    }

    #[test]
    fn paginas_nao_pulam_nem_repetem() {
        let b = Falso(vec!["a1", "x", "A1", "a1", "y", "a1", "a1", "z"]);
        assert_eq!(tudo(&b, None, 100).0, b.0);
        for varridas in 1..10 {
            assert_eq!(
                tudo(&b, Some("a1"), varridas).0,
                ["a1", "A1", "a1", "a1", "a1"],
                "{varridas}"
            );
        }
        // Parou no teto sem achar: não é "não existe".
        let r = consultar(&b, &mapa(), &pedir(Some("z"), None), 2).unwrap();
        assert!(r.linhas.is_empty() && !r.completo);
    }

    #[test]
    fn recusa_o_que_nao_esta_provado_ou_mudou() {
        let b = Falso(vec!["a"]);
        let classe = |m: &Mapa, c| consultar(&b, m, &c, 10).unwrap_err().classe;
        let mut m = mapa();
        m.tabela("clientes", "vendas").diffs.clear();
        assert_eq!(classe(&m, pedir(None, None)), ClasseErro::Selecao);
        let mut m = mapa();
        if let Some((t, _)) = &mut m.tabela("clientes", "vendas").estrutura {
            t.colunas.push(Coluna {
                nome: "nova".into(),
                tipo: "TEXT".into(),
                anulavel: true,
                chave: None,
            });
        }
        assert_eq!(classe(&m, pedir(None, None)), ClasseErro::Mudou);
        for ruim in ["zz", "", "ab"] {
            let c = pedir(None, Some(ruim.into()));
            assert_eq!(classe(&mapa(), c), ClasseErro::Selecao);
        }
    }
}
