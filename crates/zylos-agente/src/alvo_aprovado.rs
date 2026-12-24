//! A aprovação vale para o alvo que a pessoa viu (CÓRTEX C2): ao pedir aprovação de uma
//! escrita, guarda a impressão (SHA-256) do conteúdo atual dos arquivos que ela vai gravar;
//! se algum mudar antes da aprovação ser aplicada, a chamada é recusada.

use sha2::{Digest, Sha256};

/// Marcador do alvo que ainda não existe no disco.
const AUSENTE: &str = "<ausente>";
/// Marcador do caminho que `resolver` recusou por estar fora da raiz.
const FORA: &str = "<fora>";
/// Marcador do caminho que é um diretório (não dá para ler conteúdo).
const PASTA: &str = "<pasta>";

/// Contribuição de um caminho ao hash: o caminho, `\0` e o conteúdo do alvo.
///
/// Alvo ausente ou ilegível conta como `<ausente>`; caminho recusado por `resolver`
/// conta como `<fora>`; diretório conta como `<pasta>`.
fn alimentar(hash: &mut Sha256, raiz: &std::path::Path, caminho: &str) {
    // Caminho e conteúdo entram com o tamanho na frente e um byte de tipo (arquivo ou marca):
    // assim nenhum conteúdo imita outro caminho nem uma das marcas.
    hash.update((caminho.len() as u64).to_le_bytes());
    hash.update(caminho.as_bytes());
    let mut marca = |m: &str| {
        hash.update(b"M");
        hash.update(m.as_bytes());
    };
    match zylos_ferramentas::arquivos::resolver(raiz, caminho) {
        Err(_) => marca(FORA),
        Ok(alvo) if alvo.is_dir() => marca(PASTA),
        Ok(alvo) => match std::fs::read(&alvo) {
            Ok(conteudo) => {
                hash.update(b"F");
                hash.update((conteudo.len() as u64).to_le_bytes());
                hash.update(&conteudo);
            }
            Err(_) => marca(AUSENTE),
        },
    }
}

/// SHA-256 (hex) do conteúdo atual dos alvos.
///
/// Os caminhos são ordenados alfabeticamente e repetidos são descartados, então a ordem
/// em que chegam não altera o resultado. Para cada caminho, entra no hash o próprio
/// caminho, um byte `\0` e o conteúdo do arquivo; arquivo que não existe entra
/// `<ausente>`, caminho recusado por `resolver` entra `<fora>` e diretório entra
/// `<pasta>`. Com a lista vazia o resultado é o hash da string vazia.
pub fn impressao(raiz: &std::path::Path, caminhos: &[String]) -> String {
    let mut alvos: Vec<&str> = caminhos.iter().map(String::as_str).collect();
    alvos.sort_unstable();
    alvos.dedup();

    // O resolvedor compara com a raiz canônica (no Windows, `\\?\C:\...`); sem isto todo alvo
    // cairia como "fora" e a impressão não mudaria com o conteúdo.
    let raiz = std::fs::canonicalize(raiz).unwrap_or_else(|_| raiz.to_path_buf());
    let mut hash = Sha256::new();
    for caminho in alvos {
        alimentar(&mut hash, &raiz, caminho);
    }
    hex::encode(hash.finalize())
}

/// Os alvos que existem e não puderam ser lidos (presos por outro programa ou sem permissão):
/// a impressão deles não diz se mudaram.
pub fn ilegiveis(raiz: &std::path::Path, caminhos: &[String]) -> Vec<String> {
    let raiz = std::fs::canonicalize(raiz).unwrap_or_else(|_| raiz.to_path_buf());
    let preso = |c: &&String| {
        zylos_ferramentas::arquivos::resolver(&raiz, c).is_ok_and(|alvo| {
            !alvo.is_dir()
                && std::fs::read(&alvo).is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound)
        })
    };
    caminhos.iter().filter(preso).cloned().collect()
}

/// Quais chamadas aprovadas tiveram o alvo mudado.
///
/// `guardadas` liga o id da chamada à impressão registrada no momento do pedido de
/// aprovação; `atuais` traz (id, impressão agora), na ordem desejada. Devolve os ids cuja
/// impressão difere da guardada, preservando a ordem de `atuais`. Id sem impressão
/// guardada nunca conta como mudado.
pub fn mudaram(
    guardadas: &std::collections::BTreeMap<String, String>,
    atuais: &[(String, String)],
) -> Vec<String> {
    atuais
        .iter()
        .filter(|(id, atual)| match guardadas.get(id.as_str()) {
            Some(guardada) => guardada != atual,
            None => false,
        })
        .map(|(id, _)| id.clone())
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;

    #[cfg(unix)]
    #[test]
    fn so_o_arquivo_que_existe_e_nao_abre_e_ilegivel() {
        // Um socket existe e `read` falha nele até para o root, como o arquivo preso no Windows.
        let d = tempfile::tempdir().unwrap();
        let _preso = std::os::unix::net::UnixListener::bind(d.path().join("preso")).unwrap();
        std::fs::write(d.path().join("livre"), "x").unwrap();
        std::fs::create_dir(d.path().join("pasta")).unwrap();
        let caminhos = ["preso", "livre", "pasta", "ausente", "../fora"].map(s);
        assert_eq!(ilegiveis(d.path(), &caminhos), ["preso"]);
    }

    fn s(texto: &str) -> String {
        texto.to_string()
    }

    fn gravar(raiz: &std::path::Path, nome: &str, conteudo: &[u8]) {
        std::fs::write(raiz.join(nome), conteudo).expect("escrever arquivo de teste");
    }

    #[test]
    fn mesmo_conteudo_da_mesma_impressao_e_ordem_nao_importa() {
        let dir = tempfile::tempdir().expect("tempdir");
        let raiz = dir.path();
        gravar(raiz, "a.txt", b"alfa");
        gravar(raiz, "b.txt", b"beta");

        let uma = impressao(raiz, &[s("b.txt"), s("a.txt")]);
        let outra = impressao(raiz, &[s("a.txt"), s("b.txt")]);
        let repetida = impressao(raiz, &[s("a.txt"), s("a.txt"), s("b.txt")]);

        assert_eq!(uma, outra);
        assert_eq!(uma, repetida);
        assert_eq!(uma, impressao(raiz, &[s("b.txt"), s("a.txt")]));
        // Lista vazia → hash da string vazia, distinto de qualquer lista com alvos.
        assert_eq!(impressao(raiz, &[]), hex::encode(Sha256::digest(b"")));
        assert_ne!(impressao(raiz, &[]), uma);
    }

    #[test]
    fn um_byte_mudou_muda_a_impressao() {
        let dir = tempfile::tempdir().expect("tempdir");
        let raiz = dir.path();
        gravar(raiz, "a.txt", b"conteudo original");
        let antes = impressao(raiz, &[s("a.txt")]);

        gravar(raiz, "a.txt", b"conteudo originaf");
        let depois = impressao(raiz, &[s("a.txt")]);

        assert_ne!(antes, depois);
        assert_eq!(depois, impressao(raiz, &[s("a.txt")]));
    }

    #[test]
    fn arquivo_ausente_tem_impressao_estavel_e_criar_muda() {
        let dir = tempfile::tempdir().expect("tempdir");
        let raiz = dir.path();

        let ausente_uma = impressao(raiz, &[s("novo.txt")]);
        let ausente_duas = impressao(raiz, &[s("novo.txt")]);
        assert_eq!(ausente_uma, ausente_duas);
        assert_ne!(ausente_uma, impressao(raiz, &[]));

        gravar(raiz, "novo.txt", b"x");
        let presente = impressao(raiz, &[s("novo.txt")]);
        assert_ne!(ausente_uma, presente);
        assert_eq!(presente, impressao(raiz, &[s("novo.txt")]));
    }

    #[test]
    fn mudaram_devolve_so_o_id_com_impressao_diferente() {
        let dir = tempfile::tempdir().expect("tempdir");
        let raiz = dir.path();
        gravar(raiz, "a.txt", b"alfa");
        gravar(raiz, "b.txt", b"beta");

        let impr_a = impressao(raiz, &[s("a.txt")]);
        let impr_b_antes = impressao(raiz, &[s("b.txt")]);
        let impr_ausente = impressao(raiz, &[s("some.txt")]);

        gravar(raiz, "b.txt", b"BETA");
        let impr_b_depois = impressao(raiz, &[s("b.txt")]);

        let mut guardadas = BTreeMap::new();
        guardadas.insert(s("c1"), impr_a.clone());
        guardadas.insert(s("c2"), impr_b_antes.clone());
        guardadas.insert(s("c3"), impr_ausente.clone());

        let atuais = vec![
            (s("c1"), impr_a.clone()),
            (s("c2"), impr_b_depois.clone()),
            (s("c3"), impr_ausente.clone()),
            // Id sem impressão guardada: nunca conta como mudado.
            (s("c4"), impr_b_depois.clone()),
        ];

        assert_eq!(mudaram(&guardadas, &atuais), vec![s("c2")]);
        assert!(mudaram(&guardadas, &[]).is_empty());
    }
}
