//! Pasta de trabalho local (F19.B8).
//!
//! A pessoa liga um bot a uma pasta real do computador (por exemplo um projeto). O desktop:
//!
//! 1. grava a ligação no `desktop.json` (`pastas_ligadas`);
//! 2. escreve `[espaco] pasta` (e `somente_leitura` quando a pessoa não deu escrita) no
//!    `bot.toml` do bot, preservando o resto do arquivo;
//! 3. passa ao gateway embutido `ZYLOS_PASTAS_APROVADAS` com as pastas ligadas, que é a lista
//!    que o gateway confere antes de aceitar uma pasta fixa.
//!
//! No gateway, pasta só leitura tira as ferramentas que escrevem; com escrita, cada escrita na
//! pasta real pede aprovação (`execucoes_api::ajustar_para_pasta_real`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Um bot ligado a uma pasta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastaLigada {
    pub bot: String,
    pub caminho: PathBuf,
    /// `false` = só leitura.
    pub escrita: bool,
}

/// `ZYLOS_PASTAS_APROVADAS` para o gateway (vazio = nenhuma variável).
pub fn ambiente(lista: &[PastaLigada]) -> Vec<(String, String)> {
    if lista.is_empty() {
        return Vec::new();
    }
    match std::env::join_paths(lista.iter().map(|p| p.caminho.as_os_str())) {
        Ok(v) => vec![(
            "ZYLOS_PASTAS_APROVADAS".to_string(),
            v.to_string_lossy().into_owned(),
        )],
        Err(e) => {
            tracing::warn!("pastas ligadas com caractere separador no nome: {e}");
            Vec::new()
        }
    }
}

/// A casa do zylos: `ZYLOS_DADOS` quando definida, senão `.zylos` na pasta do usuário. Mesma
/// regra de `zylos_pensar::casa_zylos`, que a CLI e o gateway usam: vale o `USERPROFILE` do
/// ambiente, que no Windows o `dirs::home_dir` não olha (163).
pub fn casa() -> Option<PathBuf> {
    casa_de(&|k| std::env::var_os(k), dirs::home_dir())
}

fn casa_de(
    ambiente: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    usuario: Option<PathBuf>,
) -> Option<PathBuf> {
    let var = |k| {
        ambiente(k)
            .filter(|v| !v.to_string_lossy().trim().is_empty())
            .map(PathBuf::from)
    };
    if let Some(dados) = var("ZYLOS_DADOS") {
        return Some(dados);
    }
    var("USERPROFILE")
        .or_else(|| var("HOME"))
        .or(usuario)
        .map(|u| u.join(".zylos"))
}

/// Pasta de bots que o gateway embutido usa (`ZYLOS_BOTS_DIR`, senão `bots` na [`casa`]).
pub fn pasta_bots() -> Option<PathBuf> {
    std::env::var_os("ZYLOS_BOTS_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| casa().map(|c| c.join("bots")))
}

/// Fichas de provedor que o gateway embutido usa (`ZYLOS_PROVEDORES`, senão
/// `provedores.toml` na [`casa`]).
pub fn provedores() -> Option<PathBuf> {
    std::env::var_os("ZYLOS_PROVEDORES")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| casa().map(|c| c.join("provedores.toml")))
}

/// Segredos dos gatilhos que o gateway embutido usa (`ZYLOS_GATILHOS_DIR`, senão `gatilhos` na
/// [`casa`]).
pub fn gatilhos() -> Option<PathBuf> {
    std::env::var_os("ZYLOS_GATILHOS_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| casa().map(|c| c.join("gatilhos")))
}

/// `ZYLOS_BOTS_DIR`, `ZYLOS_PROVEDORES` e `ZYLOS_GATILHOS_DIR` para o gateway embutido. Sem elas,
/// ele procuraria os três dentro de `ZYLOS_DADOS`, que no app é a pasta de dados do desktop: os
/// bots da pessoa não apareceriam e os webhooks já cadastrados parariam, com um segredo novo.
pub fn ambiente_da_casa(
    bots: Option<PathBuf>,
    provedores: Option<PathBuf>,
    gatilhos: Option<PathBuf>,
) -> Vec<(String, String)> {
    [
        ("ZYLOS_BOTS_DIR", bots),
        ("ZYLOS_PROVEDORES", provedores),
        ("ZYLOS_GATILHOS_DIR", gatilhos),
    ]
    .into_iter()
    .filter_map(|(k, p)| Some((k.to_string(), p?.to_string_lossy().into_owned())))
    .collect()
}

/// Marca, na pasta de dados do app, de que [`trazer_do_app`] já rodou.
const MARCA_TRAZIDOS: &str = "bots-na-casa.txt";

/// Leva para a casa (`~/.zylos`) os bots e o `provedores.toml` que versões antigas do app
/// gravaram na pasta de dados dele. Copia só o que falta e não apaga nada. Roda uma vez só,
/// para um bot apagado depois pela pessoa não voltar. Devolve os nomes dos bots copiados.
pub fn trazer_do_app(dados: &Path, bots: &Path, provedores: &Path) -> std::io::Result<Vec<String>> {
    let marca = dados.join(MARCA_TRAZIDOS);
    let origem = dados.join("bots");
    if marca.exists() || bots == origem {
        return Ok(Vec::new());
    }
    let nomes = crate::importar::bots_em(&origem);
    let copiados = crate::importar::copiar_bots(&origem, bots, &nomes)?.copiados;
    let fichas = dados.join("provedores.toml");
    if fichas.is_file() && !provedores.exists() {
        if let Some(pai) = provedores.parent() {
            std::fs::create_dir_all(pai)?;
        }
        std::fs::copy(&fichas, provedores)?;
    }
    std::fs::write(marca, "bots e provedores.toml ficam em ~/.zylos\n")?;
    Ok(copiados)
}

/// Pasta larga demais para entregar a um agente (raiz do disco ou a pasta do usuário inteira).
pub(crate) fn larga_demais(p: &Path) -> bool {
    p.parent().is_none()
        || dirs::home_dir()
            .and_then(|h| h.canonicalize().ok())
            .as_deref()
            == Some(p)
}

/// Escreve (ou tira, com `pasta = None`) o `[espaco]` do `bot.toml`, mantendo o resto.
pub fn escrever_espaco(
    bot_toml: &Path,
    pasta: Option<&Path>,
    somente_leitura: bool,
) -> Result<(), String> {
    let texto = std::fs::read_to_string(bot_toml)
        .map_err(|e| format!("não deu para ler {}: {e}", bot_toml.display()))?;
    let mut doc: toml_edit::DocumentMut = texto
        .parse()
        .map_err(|e| format!("{} não é um TOML válido: {e}", bot_toml.display()))?;
    match pasta {
        Some(p) => {
            let t = doc
                .entry("espaco")
                .or_insert_with(|| toml_edit::Item::Table(toml_edit::Table::new()))
                .as_table_mut()
                .ok_or("[espaco] do bot.toml não é uma tabela")?;
            t["pasta"] = toml_edit::value(p.to_string_lossy().into_owned());
            if somente_leitura {
                t["somente_leitura"] = toml_edit::value(true);
            } else {
                t.remove("somente_leitura");
            }
        }
        None => {
            doc.remove("espaco");
        }
    }
    let tmp = bot_toml.with_extension("toml.tmp");
    std::fs::write(&tmp, doc.to_string())
        .and_then(|()| std::fs::rename(&tmp, bot_toml))
        .map_err(|e| format!("não deu para gravar {}: {e}", bot_toml.display()))
}

/// Liga o bot à pasta (troca a ligação anterior do mesmo bot).
pub fn ligar(
    lista: &mut Vec<PastaLigada>,
    bots: &Path,
    bot: &str,
    caminho: &Path,
    escrita: bool,
) -> Result<PastaLigada, String> {
    if !crate::importar::nome_de_bot(bot) {
        return Err(format!("nome de bot inválido: {bot:?}"));
    }
    let toml = bots.join(bot).join("bot.toml");
    if !toml.is_file() {
        return Err(format!("o bot {bot} não existe em {}", bots.display()));
    }
    let pasta = caminho
        .canonicalize()
        .map_err(|e| format!("a pasta {} não abre: {e}", caminho.display()))?;
    if !pasta.is_dir() {
        return Err(format!("{} não é uma pasta", pasta.display()));
    }
    if larga_demais(&pasta) {
        return Err(format!(
            "{} é ampla demais (o disco ou a pasta do usuário inteira); escolha a pasta do projeto",
            pasta.display()
        ));
    }
    escrever_espaco(&toml, Some(&pasta), !escrita)?;
    let ligada = PastaLigada {
        bot: bot.to_string(),
        caminho: pasta,
        escrita,
    };
    lista.retain(|p| p.bot != bot);
    lista.push(ligada.clone());
    lista.sort_by(|a, b| a.bot.cmp(&b.bot));
    Ok(ligada)
}

/// Desfaz a ligação: tira o `[espaco]` do `bot.toml` e a pasta da lista.
pub fn desligar(lista: &mut Vec<PastaLigada>, bots: &Path, bot: &str) -> Result<(), String> {
    if !crate::importar::nome_de_bot(bot) {
        return Err(format!("nome de bot inválido: {bot:?}"));
    }
    let toml = bots.join(bot).join("bot.toml");
    if toml.is_file() {
        escrever_espaco(&toml, None, false)?;
    }
    lista.retain(|p| p.bot != bot);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 163: com a casa trocada, o app gravava na pasta verdadeira da pessoa.
    #[test]
    fn a_casa_escolhida_vale_para_o_app() {
        let real = Some(PathBuf::from("/real"));
        let com = |vars: &'static [(&str, &str)]| {
            casa_de(
                &move |k| vars.iter().find(|(n, _)| *n == k).map(|(_, v)| v.into()),
                real.clone(),
            )
        };
        assert_eq!(com(&[("ZYLOS_DADOS", "/teste")]), Some("/teste".into()));
        assert_eq!(
            com(&[("ZYLOS_DADOS", " "), ("USERPROFILE", "/outra")]),
            Some(Path::new("/outra").join(".zylos"))
        );
        assert_eq!(com(&[]), Some(Path::new("/real").join(".zylos")));
    }

    fn cena() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let bots = d.path().join("bots");
        std::fs::create_dir_all(bots.join("dev")).unwrap();
        std::fs::write(
            bots.join("dev").join("bot.toml"),
            "# meu bot\nprovedor = \"falso\"\nmodelo = \"m\"\n\n[ferramentas]\npermitidas = [\"arquivos.*\"]\n",
        )
        .unwrap();
        let projeto = d.path().join("projetos").join("app");
        std::fs::create_dir_all(&projeto).unwrap();
        (d, bots, projeto)
    }

    #[test]
    fn ambiente_da_casa_aponta_bots_e_provedores() {
        let casa = PathBuf::from("casa");
        let v = ambiente_da_casa(
            Some(casa.join("bots")),
            Some(casa.join("provedores.toml")),
            Some(casa.join("gatilhos")),
        );
        let nomes: Vec<&str> = v.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            nomes,
            ["ZYLOS_BOTS_DIR", "ZYLOS_PROVEDORES", "ZYLOS_GATILHOS_DIR"]
        );
        assert_eq!(PathBuf::from(&v[0].1), casa.join("bots"));
        assert_eq!(PathBuf::from(&v[1].1), casa.join("provedores.toml"));
        assert_eq!(PathBuf::from(&v[2].1), casa.join("gatilhos"));
        assert!(ambiente_da_casa(None, None, None).is_empty());
    }

    #[test]
    fn trazer_do_app_copia_so_o_que_falta_e_uma_vez() {
        let d = tempfile::tempdir().unwrap();
        let dados = d.path().join("dados");
        let bots = d.path().join("casa").join("bots");
        let fichas = d.path().join("casa").join("provedores.toml");
        let gravar = |raiz: &Path, nome: &str, texto: &str| {
            std::fs::create_dir_all(raiz.join(nome)).unwrap();
            std::fs::write(raiz.join(nome).join("bot.toml"), texto).unwrap();
        };
        let ler = |p: PathBuf| std::fs::read_to_string(p).unwrap();
        gravar(&dados.join("bots"), "novo", "do app");
        gravar(&dados.join("bots"), "igual", "do app");
        gravar(&bots, "igual", "da casa");
        std::fs::write(dados.join("provedores.toml"), "do app").unwrap();

        assert_eq!(trazer_do_app(&dados, &bots, &fichas).unwrap(), ["novo"]);
        assert_eq!(ler(bots.join("novo/bot.toml")), "do app");
        assert_eq!(ler(bots.join("igual/bot.toml")), "da casa");
        assert_eq!(ler(fichas.clone()), "do app");
        assert!(
            dados.join("bots/novo/bot.toml").is_file(),
            "o original fica"
        );

        // Apagado pela pessoa depois: não volta.
        std::fs::remove_dir_all(bots.join("novo")).unwrap();
        assert!(trazer_do_app(&dados, &bots, &fichas).unwrap().is_empty());
        assert!(!bots.join("novo").exists());
    }

    #[test]
    fn trazer_do_app_nao_troca_as_fichas_da_casa() {
        let d = tempfile::tempdir().unwrap();
        let dados = d.path().join("dados");
        let casa = d.path().join("casa");
        std::fs::create_dir_all(&dados).unwrap();
        std::fs::create_dir_all(&casa).unwrap();
        std::fs::write(dados.join("provedores.toml"), "do app").unwrap();
        let fichas = casa.join("provedores.toml");
        std::fs::write(&fichas, "da casa").unwrap();
        trazer_do_app(&dados, &casa.join("bots"), &fichas).unwrap();
        assert_eq!(std::fs::read_to_string(&fichas).unwrap(), "da casa");
    }

    #[test]
    fn ligar_escreve_o_espaco_e_mantem_o_resto() {
        let (_d, bots, projeto) = cena();
        let mut l = Vec::new();
        let p = ligar(&mut l, &bots, "dev", &projeto, false).unwrap();
        assert!(!p.escrita);
        let t = std::fs::read_to_string(bots.join("dev/bot.toml")).unwrap();
        assert!(t.starts_with("# meu bot\n"), "{t}");
        assert!(t.contains("permitidas = [\"arquivos.*\"]"));
        let v: toml_edit::DocumentMut = t.parse().unwrap();
        assert_eq!(
            v["espaco"]["pasta"].as_str().unwrap(),
            projeto.canonicalize().unwrap().to_string_lossy()
        );
        assert_eq!(v["espaco"]["somente_leitura"].as_bool(), Some(true));

        // Dar escrita troca a ligação e tira o somente_leitura.
        ligar(&mut l, &bots, "dev", &projeto, true).unwrap();
        assert_eq!(l.len(), 1);
        let v: toml_edit::DocumentMut = std::fs::read_to_string(bots.join("dev/bot.toml"))
            .unwrap()
            .parse()
            .unwrap();
        assert!(v["espaco"].get("somente_leitura").is_none());

        let amb = ambiente(&l);
        assert_eq!(amb[0].0, "ZYLOS_PASTAS_APROVADAS");
        assert_eq!(PathBuf::from(&amb[0].1), projeto.canonicalize().unwrap());

        desligar(&mut l, &bots, "dev").unwrap();
        assert!(l.is_empty() && ambiente(&l).is_empty());
        let t = std::fs::read_to_string(bots.join("dev/bot.toml")).unwrap();
        assert!(!t.contains("espaco") && t.contains("[ferramentas]"), "{t}");
    }

    #[test]
    fn recusa_bot_ou_pasta_ruins() {
        let (d, bots, projeto) = cena();
        let mut l = Vec::new();
        assert!(ligar(&mut l, &bots, "../dev", &projeto, true).is_err());
        assert!(ligar(&mut l, &bots, "sumiu", &projeto, true).is_err());
        assert!(ligar(&mut l, &bots, "dev", &d.path().join("nada"), true).is_err());
        let arquivo = d.path().join("um.txt");
        std::fs::write(&arquivo, "x").unwrap();
        assert!(ligar(&mut l, &bots, "dev", &arquivo, true).is_err());
        assert!(ligar(&mut l, &bots, "dev", Path::new("/"), true)
            .unwrap_err()
            .contains("ampla demais"));
        assert!(l.is_empty());
    }
}
