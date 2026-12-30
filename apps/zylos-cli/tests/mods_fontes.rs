//! F60.9: fontes de catálogo com prioridade; a comunitária só lista e instalar dela pede
//! confirmação; a cópia guardada passa pela mesma conferência.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use zylos_assinatura::{assinar_arquivo, Chave};

fn zylos(casa: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_zylos-cli"))
        .arg("mods")
        .args(args)
        .env("ZYLOS_DADOS", casa)
        .stdin(Stdio::null())
        .output()
        .expect("rodar zylos-cli");
    let texto = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texto)
}

fn catalogo(casa: &Path, arquivo: &str, nome_mod: &str, chave: &Chave) {
    catalogo_com(casa, arquivo, nome_mod, serde_json::json!({}), chave);
}

fn catalogo_com(
    casa: &Path,
    arquivo: &str,
    nome_mod: &str,
    permissoes: serde_json::Value,
    chave: &Chave,
) {
    let indice = serde_json::json!({
        "versao": 1,
        "mods": [{
            "nome": nome_mod,
            "versao": 1,
            "descricao": "teste",
            "permissoes": permissoes,
            "arquivos": [{
                "caminho": "mod.toml",
                "url": "https://127.0.0.1:9/mod.toml",
                "sha256": "0".repeat(64)
            }]
        }]
    });
    let p = casa.join(arquivo);
    fs::write(&p, indice.to_string()).expect("grava catálogo");
    assinar_arquivo(&p, "catalogo-mods", 1, chave).expect("assina");
}

#[test]
fn comunitaria_so_lista_e_cache_e_conferido() {
    let dir = tempfile::tempdir().expect("tempdir");
    let casa = dir.path();
    let k = Chave::gerar();
    fs::write(casa.join("mods-chaves.txt"), k.publica_hex()).expect("chaves");
    catalogo(casa, "oficial.json", "resumo", &k);
    catalogo(casa, "comunidade.json", "tradutor", &k);
    fs::write(
        casa.join("mods-fontes.toml"),
        "[[fonte]]\nnome = \"comunidade\"\narquivo = \"comunidade.json\"\ntipo = \"comunitaria\"\n\
         [[fonte]]\nnome = \"oficial\"\narquivo = \"oficial.json\"\nprioridade = 10\n",
    )
    .expect("fontes");

    let (ok, saida) = zylos(casa, &["catalogo"]);
    assert!(ok, "{saida}");
    let oficial = saida.find("Fonte oficial").expect("fonte oficial");
    let comunidade = saida.find("Fonte comunidade").expect("fonte comunidade");
    assert!(oficial < comunidade, "maior prioridade primeiro: {saida}");
    assert!(saida.contains("só para descobrir"), "{saida}");

    // Sem --sim e sem resposta, não instala da comunitária.
    let (ok, saida) = zylos(casa, &["instalar", "tradutor"]);
    assert!(!ok);
    assert!(saida.contains("--sim"), "{saida}");

    // Com --sim passa da confirmação (e só falha depois, ao baixar).
    let (ok, saida) = zylos(casa, &["instalar", "tradutor", "--sim"]);
    assert!(!ok);
    assert!(!saida.contains("use --sim"), "{saida}");

    // A fonte some: a cópia guardada é usada; adulterada, é recusada.
    fs::remove_file(casa.join("oficial.json")).expect("apaga");
    let (ok, saida) = zylos(casa, &["catalogo"]);
    assert!(ok && saida.contains("cópia guardada"), "{saida}");
    fs::write(
        casa.join("mods-cache/oficial.json"),
        "{\"versao\":1,\"mods\":[]}",
    )
    .expect("mexe");
    let (_, saida) = zylos(casa, &["catalogo"]);
    assert!(
        saida.contains("aviso: fonte oficial (cópia guardada)"),
        "{saida}"
    );
    assert!(!saida.contains("Fonte oficial"), "{saida}");
}

/// Defeito 261: a atualização que pede permissão nova espera o sim, e a versão instalada fica.
#[test]
fn atualizacao_com_permissao_nova_pergunta_antes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let casa = dir.path();
    let k = Chave::gerar();
    fs::write(casa.join("mods-chaves.txt"), k.publica_hex()).expect("chaves");
    catalogo_com(
        casa,
        "c.json",
        "resumo",
        serde_json::json!({"rede": ["api.exemplo.com"]}),
        &k,
    );
    let instalado = casa.join("mods/resumo");
    fs::create_dir_all(&instalado).expect("pasta");
    fs::write(
        instalado.join("mod.toml"),
        "nome = \"resumo\"\nversao = 1\napi = 1\nwasm = \"mod.wasm\"\n",
    )
    .expect("mod.toml");
    fs::write(instalado.join("mod.wasm"), b"wasm").expect("mod.wasm");
    let arquivo = casa.join("c.json");
    let args = [
        "instalar",
        "resumo",
        "--catalogo",
        arquivo.to_str().expect("caminho"),
    ];

    let (ok, saida) = zylos(casa, &args);
    assert!(!ok);
    assert!(saida.contains("api.exemplo.com"), "{saida}");
    assert!(saida.contains("use --aceitar-permissoes"), "{saida}");
    assert!(instalado.join("mod.toml").exists());

    // Com a opção, passa da pergunta (e só falha depois, ao baixar).
    let (ok, saida) = zylos(casa, &[&args[..], &["--aceitar-permissoes"]].concat());
    assert!(!ok);
    assert!(!saida.contains("use --aceitar-permissoes"), "{saida}");
}
