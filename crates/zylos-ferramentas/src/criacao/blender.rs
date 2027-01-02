//! `blender.criar`: o prólogo abre o modelo de partida, o roteiro do bot monta a cena e o
//! epílogo exporta, fotografa e confere o arquivo que saiu.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_sandbox::executor::{caminho_simples, pasta_zylos_segura};

use super::pecas::{conferencia, fora_do_arquivo, Arquivo, Peca};
use super::{
    arquivo_novo, criado, falha_de_arquivo, impresso, invalido, mostrar, raiz, rodar,
    ultimas_linhas,
};
use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const PROLOGO: &str = concat!(
    include_str!("blender_ler.py"),
    include_str!("blender_prologo.py")
);
const EPILOGO: &str = concat!(
    include_str!("blender_ler.py"),
    include_str!("blender_epilogo.py")
);
/// O epílogo imprime as medidas de cada peça e o que faltou no arquivo nesta linha.
const PECAS: &str = "zylos-pecas ";
/// O prólogo e o epílogo cercam com esta linha o que o roteiro imprime.
const ROTEIRO: &str = "\nzylos-roteiro";
const FORMATOS: [&str; 5] = ["glb", "stl", "obj", "fbx", "blend"];

#[derive(Default, Deserialize)]
struct Conferido {
    pecas: Vec<Peca>,
    arquivo: Arquivo,
}

pub struct Blender {
    perfil: Perfil,
}

impl Blender {
    pub fn nova() -> Self {
        let lado = json!({ "type": "integer", "minimum": 64, "maximum": 4096 });
        let mut perfil = Perfil::novo(
            "blender.criar",
            "Cria peças e imagens 3D com o Blender desta máquina. Escreva antes um roteiro .py que \
             só monta a cena com `bpy` (ela começa vazia, em metros, com Z para cima); a ferramenta \
             exporta o modelo e faz a imagem. Sem câmera ou luz no roteiro, ela enquadra e ilumina \
             sozinha. Com `modelo`, a resposta confere se cada peça saiu fechada e inteira e o que \
             ficou fora do arquivo. Para alterar um modelo pronto, use `partir_de`. Erro volta \
             com a linha do roteiro. Peça com medida: leia antes a skill `pecas-3d`.",
            json!({
                "type": "object",
                "properties": {
                    "roteiro": { "type": "string", "description": "Arquivo .py na pasta da execução" },
                    "imagem": { "type": "string", "description": "Imagem .png nova" },
                    "modelo": { "type": "string", "description": "Arquivo 3D novo: .glb, .stl (impressão 3D), .obj, .fbx ou .blend" },
                    "partir_de": { "type": "string", "description": "Modelo pronto que a cena já traz ao abrir: .glb, .stl, .obj, .fbx ou .blend. O original não muda" },
                    "quatro_lados": { "type": "boolean", "description": "Faz de `imagem` uma prévia rápida com quatro vistas, sem usar a câmera e a luz do roteiro" },
                    "largura": lado,
                    "altura": lado
                },
                "required": ["roteiro"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(30 * 60);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Blender {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let nome = a["roteiro"]
            .as_str()
            .ok_or_else(|| invalido("falta `roteiro`"))?;
        let roteiro = arquivos::resolver(&raiz, nome)?;
        if !roteiro.is_file() || roteiro.extension().is_none_or(|e| e != "py") {
            return Err(invalido(format!("não achei um roteiro .py em {nome}")));
        }
        let novo = |campo: &str, extensoes: &[&str]| {
            a[campo]
                .as_str()
                .map(|r| arquivo_novo(&raiz, r, extensoes))
                .transpose()
        };
        let imagem = novo("imagem", &["png"])?;
        let modelo = novo("modelo", &FORMATOS)?;
        if imagem.is_none() && modelo.is_none() {
            return Err(invalido("peça uma `imagem`, um `modelo` ou os dois"));
        }
        let quatro_lados = a["quatro_lados"].as_bool().unwrap_or(false);
        if quatro_lados && imagem.is_none() {
            return Err(invalido("`quatro_lados` precisa de `imagem`"));
        }
        let partida = a["partir_de"]
            .as_str()
            .map(|r| modelo_pronto(&raiz, r))
            .transpose()?;
        let lado = |campo: &str, padrao: u64| match &a[campo] {
            Value::Null => Ok(padrao),
            v => v
                .as_u64()
                .filter(|v| (64..=4096).contains(v))
                .ok_or_else(|| invalido(format!("`{campo}` precisa ser de 64 a 4096"))),
        };
        let pedido = json!({
            "imagem": imagem.as_deref().map(caminho_simples),
            "modelo": modelo.as_deref().map(caminho_simples),
            "partir_de": partida.as_deref().map(caminho_simples),
            "quatro_lados": quatro_lados,
            "largura": lado("largura", 1280)?,
            "altura": lado("altura", 720)?,
        });
        let blender = achar().ok_or_else(|| {
            ErroFerramenta::falhou(
                "Blender não encontrado: instale de https://www.blender.org/download/ ou aponte \
                 ZYLOS_BLENDER para o executável",
            )
        })?;

        let pasta = pasta_zylos_segura(&raiz).map_err(falha_de_arquivo)?;
        let auxiliar = |texto: &str| {
            let p = tempfile::Builder::new()
                .prefix("blender-")
                .suffix(".py")
                .tempfile_in(&pasta)?
                .into_temp_path();
            std::fs::write(&p, texto).map(|()| p)
        };
        let prologo = auxiliar(PROLOGO).map_err(falha_de_arquivo)?;
        let epilogo = auxiliar(EPILOGO).map_err(falha_de_arquivo)?;
        let mut args: Vec<_> = [
            "--background",
            "--factory-startup",
            "--disable-autoexec",
            "--threads",
            "4",
            "--python-exit-code",
            "1",
        ]
        .map(Into::into)
        .into();
        for parte in [&*prologo, &roteiro, &*epilogo] {
            args.extend(["--python".into(), caminho_simples(parte).into()]);
        }
        args.extend(["--".into(), pedido.to_string().into()]);
        let _vaga = crate::fundo::vaga_pesada("blender.criar".into(), ctx).await?;
        let original = partida
            .map(|p| Original::guardar(p, &pasta))
            .transpose()
            .map_err(falha_de_arquivo)?;
        let r = rodar(&blender, args, &raiz, 25, 8).await;
        let voltou = original
            .map_or(Ok(false), Original::devolver)
            .map_err(falha_de_arquivo)?;
        let r = r?;
        let pedidos = [&a["imagem"], &a["modelo"]].map(Value::as_str);
        let [imagem, modelo] = pedidos.map(|p| p.map(|p| criado(&raiz, p)));
        let faltou = imagem == Some(None) || modelo == Some(None);
        if r.codigo_saida != 0 || faltou {
            let erro = erro_do_roteiro(&r.erros, &roteiro).unwrap_or_else(|| ultimas_linhas(&r));
            return Err(ErroFerramenta::falhou(format!("o Blender parou: {erro}")));
        }

        let nomes = json!({ "imagem": a["imagem"], "modelo": a["modelo"] });
        let criados: Vec<&str> = pedidos.into_iter().flatten().collect();
        let do_programa = [
            "Blender ",
            "Fra:",
            "Saved:",
            " Time:",
            "Read blend:",
            "Info: ",
        ];
        let do_roteiro = r.saida.split(ROTEIRO).nth(1).unwrap_or_default();
        let conferido = conferido(&r.saida);
        let mut texto = format!("Pronto: {}.", criados.join(" e "));
        if quatro_lados {
            texto += " Na imagem, em cima: frente e lado direito; embaixo: de cima e inclinada.";
        }
        if voltou {
            texto += " O roteiro gravou por cima do modelo de partida, e eu devolvi o original: \
                      o resultado sai em `modelo`.";
        }
        texto += &conferencia(&conferido.pecas, a["modelo"].as_str());
        texto += &fora_do_arquivo(&conferido.arquivo);
        texto += &impresso(do_roteiro, &do_programa);
        let mut saida = Saida::texto(texto).com_dados(nomes);
        if let Some(png) = imagem.flatten().and_then(|p| std::fs::read(p).ok()) {
            mostrar(&mut saida, &png);
        }
        Ok(saida)
    }
}

fn modelo_pronto(raiz: &Path, relativo: &str) -> Result<PathBuf, ErroFerramenta> {
    let p = arquivos::resolver(raiz, relativo)?;
    let ext = p.extension().unwrap_or_default().to_string_lossy();
    if !p.is_file() || !FORMATOS.iter().any(|f| ext.eq_ignore_ascii_case(f)) {
        return Err(invalido(format!(
            "não achei um modelo .{} em {relativo}",
            FORMATOS.join(", .")
        )));
    }
    Ok(p)
}

/// A cópia do modelo de partida: o roteiro pode gravar por cima dele.
struct Original {
    caminho: PathBuf,
    copia: tempfile::TempPath,
    marca: (u64, SystemTime),
}

impl Original {
    fn guardar(caminho: PathBuf, pasta: &Path) -> std::io::Result<Self> {
        let copia = tempfile::Builder::new()
            .prefix("original-")
            .tempfile_in(pasta)?
            .into_temp_path();
        std::fs::copy(&caminho, &copia)?;
        let marca = Self::marca(&caminho)?;
        Ok(Self {
            caminho,
            copia,
            marca,
        })
    }

    fn marca(p: &Path) -> std::io::Result<(u64, SystemTime)> {
        let m = std::fs::symlink_metadata(p)?;
        Ok((m.len(), m.modified()?))
    }

    /// Verdadeiro quando o arquivo tinha mudado e voltou a ser o que era.
    fn devolver(self) -> std::io::Result<bool> {
        if Self::marca(&self.caminho).is_ok_and(|m| m == self.marca) {
            return Ok(false);
        }
        self.copia.persist(&self.caminho).map_err(|e| e.error)?;
        Ok(true)
    }
}

fn conferido(saida: &str) -> Conferido {
    saida
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l.strip_prefix(PECAS)?).ok())
        .unwrap_or_default()
}

/// O erro do Python com a última linha do roteiro que participou dele.
fn erro_do_roteiro(texto: &str, roteiro: &Path) -> Option<String> {
    let nome = roteiro.file_name()?.to_str()?;
    let marca = format!("{nome}\", line ");
    let linhas: Vec<&str> = texto.lines().collect();
    let (onde, numero) = linhas.iter().enumerate().rev().find_map(|(i, l)| {
        let resto = l.trim_start().strip_prefix("File ")?.split_once(&marca)?.1;
        Some((i, resto.split(',').next()?.trim()))
    })?;
    let erro = linhas[onde + 1..].iter().find(|l| {
        !l.is_empty() && !l.starts_with(' ') && !l.contains("Traceback (most recent call last)")
    })?;
    Some(format!("{nome}, linha {numero}: {erro}"))
}

fn achar() -> Option<PathBuf> {
    crate::video::achar("blender").or_else(|| {
        // O instalador do Windows não põe o Blender no PATH.
        let pasta = PathBuf::from(std::env::var_os("ProgramFiles")?).join("Blender Foundation");
        std::fs::read_dir(pasta)
            .ok()?
            .flatten()
            .filter(|e| e.path().join("blender.exe").is_file())
            .max_by_key(|e| versao(&e.file_name().to_string_lossy()))
            .map(|e| e.path().join("blender.exe"))
    })
}

/// "Blender 4.10" vira [4, 10], que é maior que [4, 9].
fn versao(pasta: &str) -> Vec<u32> {
    pasta
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erro_aponta_a_linha_do_roteiro() {
        let texto = "Traceback (most recent call last):\n  File \"/w/cena.py\", line 9, in <module>\n    bpy.ops.x()\n  File \"/usr/ops.py\", line 109, in __call__\n    ret = f()\nRuntimeError: Error: Python: Traceback (most recent call last):\n  File \"/usr/b.py\", line 7, in <module>\n    import numpy\nModuleNotFoundError: No module named 'numpy'\n";
        assert_eq!(
            erro_do_roteiro(texto, Path::new("/w/cena.py")).as_deref(),
            Some("cena.py, linha 9: ModuleNotFoundError: No module named 'numpy'")
        );
        let sintaxe = "  File \"C:\\w\\cena.py\", line 3\n    x = (\n        ^\nSyntaxError: '(' was never closed\n";
        assert_eq!(
            erro_do_roteiro(sintaxe, Path::new("cena.py")).as_deref(),
            Some("cena.py, linha 3: SyntaxError: '(' was never closed")
        );
        assert_eq!(
            erro_do_roteiro("Segmentation fault", Path::new("cena.py")),
            None
        );
    }

    #[test]
    fn versao_mais_nova_compara_numeros() {
        assert!(versao("Blender 4.10") > versao("Blender 4.9"));
        assert!(versao("Blender 5.0") > versao("Blender 4.10"));
    }
}
