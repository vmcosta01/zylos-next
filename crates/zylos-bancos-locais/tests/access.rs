//! O leitor de Access contra arquivos feitos pelo próprio Access, comparado com o que o
//! Jackcess (Java) leu dos mesmos arquivos. Origem e licença em `tests/dados/access/LEIAME.md`.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use zylos_bancos_locais::access::Access;
use zylos_bancos_locais::{BancoLocal, ClasseErro, Valor};

const TETO: u64 = 64 << 20;

/// Colunas, chave primária e linhas de cada tabela.
type Tabelas = BTreeMap<String, (Vec<String>, String, Vec<Vec<String>>)>;

fn escapar(t: &str) -> String {
    t.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn esperado(texto: &str) -> Tabelas {
    let mut tabelas = Tabelas::new();
    let mut nome = String::new();
    for linha in texto.lines() {
        let (marca, resto) = linha.split_at(1);
        let resto = resto.strip_prefix([' ', '\t']).unwrap_or(resto);
        let mut partes = resto.split('\t').map(str::to_string);
        match marca {
            "T" => {
                nome = partes.next().unwrap();
                tabelas.insert(nome.clone(), (partes.collect(), String::new(), vec![]));
            }
            "K" => tabelas.get_mut(&nome).unwrap().1 = resto.to_string(),
            "L" => tabelas.get_mut(&nome).unwrap().2.push(partes.collect()),
            _ => panic!("linha estranha: {linha}"),
        }
    }
    tabelas
}

/// O valor lido, na escrita do arquivo esperado.
fn escrito(v: &Valor, tipo: &str) -> String {
    match v {
        Valor::Nulo => "nulo".into(),
        Valor::Inteiro(n) => format!("int:{n}"),
        Valor::Decimal(n) if tipo == "simples" => {
            format!("flu:{:x}", f64::from(n.parse::<f32>().unwrap()).to_bits())
        }
        Valor::Decimal(n) if tipo == "duplo" => {
            format!("flu:{:x}", n.parse::<f64>().unwrap().to_bits())
        }
        Valor::Decimal(n) => format!("dec:{n}"),
        Valor::Texto(t) => format!("txt:{}", escapar(t)),
        Valor::Data(d) => format!("data:{d}"),
        Valor::Logico(b) => format!("log:{b}"),
        Valor::Binario { hex, bytes } => format!("bin:{hex}:{bytes}"),
    }
}

fn lido(banco: &Access, max: usize) -> Tabelas {
    let mut tabelas = Tabelas::new();
    for t in banco.tabelas().unwrap() {
        if t.ilegivel.as_deref().is_some_and(|m| m.contains("ligada")) {
            continue;
        }
        assert_eq!(t.ilegivel, None, "{}", t.nome);
        let mut chave: Vec<_> = t.colunas.iter().filter(|c| c.chave.is_some()).collect();
        chave.sort_by_key(|c| c.chave);
        let chave: Vec<_> = chave.iter().map(|c| c.nome.as_str()).collect();
        let mut linhas = Vec::new();
        let mut depois = None;
        loop {
            let pagina = banco.ler(&t.nome, depois.as_deref(), max).unwrap();
            assert!(pagina.linhas.len() <= max);
            linhas.extend(pagina.linhas.iter().map(|l| {
                l.iter()
                    .zip(&t.colunas)
                    .map(|(v, c)| escrito(v, &c.tipo))
                    .collect()
            }));
            depois = pagina.continuacao;
            if depois.is_none() {
                break;
            }
        }
        let colunas = t.colunas.iter().map(|c| escapar(&c.nome)).collect();
        tabelas.insert(
            escapar(&t.nome),
            (colunas, escapar(&chave.join(",")), linhas),
        );
    }
    tabelas
}

/// Três diferenças são escolha nossa: letra que a página 1252 não define fica com o número
/// dela, em vez de �; o byte do Access vai de 0 a 255 (o Java o lê com sinal),
/// e texto de mais de 1 MB volta só com o começo e o tamanho.
fn iguais(nosso: &str, dele: &str) -> bool {
    let sem_sinal = || {
        let n: i64 = dele.strip_prefix("int:-")?.parse().ok()?;
        Some(format!("int:{}", 256 - n))
    };
    nosso == dele
        || nosso.replace(
            ['\u{81}', '\u{8d}', '\u{8f}', '\u{90}', '\u{9d}'],
            "\u{fffd}",
        ) == dele
        || sem_sinal().is_some_and(|n| n == nosso)
        || (dele.len() > 1 << 19
            && nosso
                .rsplit_once(':')
                .is_some_and(|(b, n)| b.starts_with("bin:") && n.parse::<u64>().unwrap() > 1 << 20))
}

fn conferir(nome: &str, banco: &Access, texto: &str) {
    let certo = esperado(texto);
    for max in [1000, 7] {
        let nosso = lido(banco, max);
        let nomes = |t: &Tabelas| t.keys().cloned().collect::<Vec<_>>();
        assert_eq!(nomes(&nosso), nomes(&certo), "{nome}: tabelas");
        for (tabela, (colunas, chave, linhas)) in &certo {
            let (c, k, l) = &nosso[tabela];
            assert_eq!((c, k), (colunas, chave), "{nome}: {tabela}");
            assert_eq!(l.len(), linhas.len(), "{nome}: {tabela}: linhas");
            for (i, (a, b)) in l.iter().zip(linhas).enumerate() {
                assert_eq!(a.len(), b.len(), "{nome}: {tabela}: linha {i}");
                for (a, b) in a.iter().zip(b) {
                    assert!(iguais(a, b), "{nome}: {tabela}: linha {i}: {a} e {b}");
                }
            }
        }
    }
}

fn abrir_gz(caminho: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(std::fs::File::open(caminho).unwrap())
        .read_to_end(&mut bytes)
        .unwrap();
    bytes
}

fn dado(nome: &str) -> Vec<u8> {
    abrir_gz(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/dados/access")
            .join(nome),
    )
}

fn abrir(bytes: &[u8]) -> Result<Access, zylos_bancos_locais::ErroBanco> {
    let pasta = tempfile::tempdir().unwrap();
    let caminho = pasta.path().join("banco.mdb");
    std::fs::write(&caminho, bytes).unwrap();
    // O leitor copia o arquivo ao abrir, e não volta a ele.
    Access::abrir(&caminho, TETO, None)
}

#[test]
fn le_o_mesmo_que_o_jackcess() {
    let mut total = 0;
    for nome in [
        "sintetico",
        "testV1997",
        "test2V1997",
        "overflowTestV1997",
        "delColTestV1997",
        "compIndexTestV1997",
        "test2V2003",
        "fixedNumericTestV2000",
        "fixedTextTestV2000",
        "delTestV2000",
        "testIndexPropertiesV2000",
        "testUnicodeCompV2003",
        "testTurkishV2003",
    ] {
        let texto = String::from_utf8(dado(&format!("{nome}.esperado.gz"))).unwrap();
        let banco = abrir(&dado(&format!("{nome}.mdb.gz"))).unwrap();
        conferir(nome, &banco, &texto);
        total += banco.tabelas().unwrap().len();
    }
    assert!(total > 13);
}

#[test]
fn indice_sem_a_chave_primaria() {
    let banco = abrir(&dado("sintetico.mdb.gz")).unwrap();
    let indices = banco.indices("AÇÃO & PRAZO").unwrap();
    assert_eq!(indices.len(), 1, "{indices:?}");
    let i = &indices[0];
    assert_eq!(
        (i.nome.as_str(), i.expressao.as_str(), i.filtro.as_deref()),
        ("PorNome", "nome, curto", Some("ignora nulos"))
    );
    assert!(!i.unico && !i.garantido);
}

#[test]
fn continuacao_de_outro_arquivo_e_recusada() {
    let banco = abrir(&dado("sintetico.mdb.gz")).unwrap();
    let outro = abrir(&dado("compIndexTestV1997.mdb.gz")).unwrap();
    let depois = banco.ler("fixa", None, 5).unwrap().continuacao.unwrap();
    let tabela = &outro.tabelas().unwrap()[0].nome;
    let erro = outro.ler(tabela, Some(&depois), 5).unwrap_err();
    assert_eq!(erro.classe, ClasseErro::Mudou);
    for ruim in ["", "x", "1:2", "a:b:c", "a:1:2:3"] {
        let erro = banco.ler("fixa", Some(ruim), 5).unwrap_err();
        assert_eq!(erro.classe, ClasseErro::Selecao, "{ruim}");
    }
    let (impressao, _) = depois.split_once(':').unwrap();
    let longe = format!("{impressao}:9999:0");
    let erro = banco.ler("fixa", Some(&longe), 5).unwrap_err();
    assert_eq!(erro.classe, ClasseErro::Selecao);
    let erro = banco.ler("não existe", None, 5).unwrap_err();
    assert_eq!(erro.classe, ClasseErro::Selecao);
}

/// Muda bytes do arquivo e devolve a classe do erro ao abrir.
fn mudado(nome: &str, mudar: impl FnOnce(&mut Vec<u8>)) -> ClasseErro {
    let mut bytes = dado(nome);
    mudar(&mut bytes);
    abrir(&bytes).err().expect("abriu").classe
}

#[test]
fn protegido_novo_ou_estranho_e_recusado() {
    for nome in ["testV1997.mdb.gz", "fixedTextTestV2000.mdb.gz"] {
        // Byte 66 = começo da senha; 62 = chave da cifra. Os dois passam pelo mesmo XOR.
        assert_eq!(mudado(nome, |b| b[66] ^= b'x'), ClasseErro::Acesso);
        assert_eq!(mudado(nome, |b| b[62] ^= 1), ClasseErro::NaoSuportado);
        assert_eq!(mudado(nome, |b| b[20] = 2), ClasseErro::NaoSuportado);
        let ace = |b: &mut Vec<u8>| b[4..19].copy_from_slice(b"Standard ACE DB");
        assert_eq!(mudado(nome, ace), ClasseErro::NaoSuportado);
        assert_eq!(mudado(nome, |b| b[5] = 0), ClasseErro::NaoReconhecido);
        assert_eq!(mudado(nome, Vec::clear), ClasseErro::NaoReconhecido);
        assert_eq!(mudado(nome, |b| b.truncate(30)), ClasseErro::Truncado);
        assert_eq!(mudado(nome, |b| b.truncate(5000)), ClasseErro::Truncado);
    }
}

/// Lê tudo o que der, sem se importar com os erros.
fn ler_tudo(bytes: &[u8]) {
    let Ok(banco) = abrir(bytes) else { return };
    for t in banco.tabelas().unwrap() {
        let _ = banco.indices(&t.nome);
        let mut depois = None;
        for _ in 0..200 {
            match banco.ler(&t.nome, depois.as_deref(), 100) {
                Ok(p) if p.continuacao.is_some() => {
                    assert_ne!(p.continuacao, depois, "parou no lugar");
                    depois = p.continuacao;
                }
                _ => break,
            }
        }
    }
}

#[test]
fn arquivo_estragado_da_erro_e_nunca_panico() {
    let mut semente = 0x9E37_79B9_7F4A_7C15u64;
    let mut sorteio = move |ate: usize| {
        semente ^= semente << 13;
        semente ^= semente >> 7;
        semente ^= semente << 17;
        (semente % ate as u64) as usize
    };
    for nome in [
        "testV1997",
        "overflowTestV1997",
        "delTestV2000",
        "test2V2003",
        "testIndexPropertiesV2000",
    ] {
        let inteiro = dado(&format!("{nome}.mdb.gz"));
        let pagina = if inteiro[20] == 0 { 2048 } else { 4096 };
        for volta in 0..rodadas() {
            let mut b = inteiro.clone();
            for _ in 0..=sorteio(12) {
                // Metade no começo de uma página, onde moram contagens e ponteiros.
                let em = match volta % 2 {
                    0 => sorteio(b.len() / pagina) * pagina + sorteio(100),
                    _ => sorteio(b.len()),
                };
                if em > 255 {
                    b[em] = [0, 1, 0x7F, 0x80, 0xFF, sorteio(256) as u8][sorteio(6)];
                }
            }
            if volta % 10 == 0 {
                b.truncate(sorteio(inteiro.len()));
            }
            ler_tudo(&b);
        }
    }
}

fn rodadas() -> usize {
    let pedido = std::env::var("ZYLOS_TESTE_ACCESS_VOLTAS").ok();
    pedido.and_then(|v| v.parse().ok()).unwrap_or(60)
}

#[test]
#[ignore = "precisa da pasta com todos os arquivos (ZYLOS_TESTE_ACCESS)"]
fn todos_os_arquivos_da_pasta() {
    let pasta = std::env::var("ZYLOS_TESTE_ACCESS").unwrap();
    let mut falhas = Vec::new();
    let mut total = 0;
    for e in std::fs::read_dir(pasta).unwrap() {
        let caminho = e.unwrap().path();
        if caminho.extension().is_none_or(|x| x != "mdb") {
            continue;
        }
        total += 1;
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let texto = std::fs::read_to_string(caminho.with_extension("mdb.esperado")).unwrap();
        let ok = std::panic::catch_unwind(|| {
            let banco = Access::abrir(&caminho, TETO, None).unwrap();
            conferir(&nome, &banco, &texto);
        });
        if ok.is_err() {
            falhas.push(nome);
        }
    }
    assert!(falhas.is_empty(), "{} de {total}: {falhas:?}", falhas.len());
}
