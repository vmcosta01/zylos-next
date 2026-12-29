//! `modelo3d.compactar` (F93.27): .glb menor com o gltfpack (MIT, zeux/meshoptimizer).

use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use zylos_sandbox::executor::caminho_simples;

use super::{arquivo_novo, criado, falha_de_arquivo, invalido, raiz, rodar, ultimas_linhas};
use crate::{arquivos, video, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub struct Compactar {
    perfil: Perfil,
}

impl Compactar {
    pub fn nova() -> Self {
        let mut perfil = Perfil::novo(
            "modelo3d.compactar",
            "Deixa um arquivo .glb menor com o gltfpack desta máquina. Para `web`, comprime a \
             malha. O Godot não abre malha comprimida: para `godot`, diminui o número de \
             triângulos com `simplificar`. O arquivo original não muda.",
            json!({
                "type": "object",
                "properties": {
                    "entrada": { "type": "string", "description": "Arquivo .glb na pasta da execução" },
                    "saida": { "type": "string", "description": "Arquivo .glb novo" },
                    "para": { "type": "string", "enum": ["web", "godot"] },
                    "simplificar": { "type": "number", "minimum": 0.01, "maximum": 0.99, "description": "Parte dos triângulos que fica (0.5 = metade). Obrigatório para godot; muda a forma de leve" }
                },
                "required": ["entrada", "saida", "para"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(15 * 60);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Compactar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let campo = |c: &str| {
            a[c].as_str()
                .ok_or_else(|| invalido(format!("falta `{c}`")))
        };
        let (nome, novo) = (campo("entrada")?, campo("saida")?);
        let entrada = arquivos::resolver(&raiz, nome)?;
        let glb = |e: &std::ffi::OsStr| e.eq_ignore_ascii_case("glb");
        if !entrada.is_file() || !entrada.extension().is_some_and(glb) {
            return Err(invalido(format!("não achei um arquivo .glb em {nome}")));
        }
        let simplificar = match &a["simplificar"] {
            Value::Null => None,
            v => Some(
                v.as_f64()
                    .filter(|v| (0.01..=0.99).contains(v))
                    .ok_or_else(|| invalido("`simplificar` precisa ser de 0.01 a 0.99"))?,
            ),
        };
        let (modo, aviso) = match (campo("para")?, simplificar) {
            ("web", _) => (
                "-cc",
                "Abre em página da web (no three.js, ligue o MeshoptDecoder); o Godot não abre.",
            ),
            ("godot", Some(_)) => ("-noq", "Confira a forma: ela tem menos triângulos."),
            ("godot", None) => return Err(invalido(
                "para godot, diga em `simplificar` a parte dos triângulos que fica: sem isso o \
                     arquivo não diminui, e o Godot já comprime o jogo ao exportar",
            )),
            (outro, _) => return Err(invalido(format!("não conheço o destino {outro}"))),
        };
        let destino = arquivo_novo(&raiz, novo, &["glb"])?;
        let programa = video::achar("gltfpack").ok_or_else(|| {
            ErroFerramenta::falhou(
                "gltfpack não encontrado: baixe de \
                 https://github.com/zeux/meshoptimizer/releases, ponha numa pasta só dele e \
                 aponte ZYLOS_GLTFPACK para o executável",
            )
        })?;
        // -kn, -km e -ke guardam os nomes, os materiais e os dados que o jogo procura.
        let mut args: Vec<std::ffi::OsString> = vec![
            "-i".into(),
            caminho_simples(&entrada).into(),
            "-o".into(),
            caminho_simples(&destino).into(),
        ];
        args.extend([modo, "-kn", "-km", "-ke"].map(Into::into));
        if let Some(parte) = simplificar {
            args.extend(["-si".into(), parte.to_string().into()]);
        }

        let _vaga = crate::fundo::vaga_pesada("modelo3d.compactar".into(), ctx).await?;
        let r = rodar(&programa, args, &raiz, 10, 4).await?;
        let pronto = criado(&raiz, novo)
            .filter(|_| r.codigo_saida == 0)
            .ok_or_else(|| {
                ErroFerramenta::falhou(format!("o gltfpack parou: {}", ultimas_linhas(&r)))
            })?;
        let bytes = |p| {
            std::fs::metadata(p)
                .map(|m| m.len())
                .map_err(falha_de_arquivo)
        };
        let (antes, depois) = (bytes(&entrada)?, bytes(&pronto)?);
        let ganho = match depois < antes {
            true => format!("{}% do tamanho", (depois * 100).div_ceil(antes)),
            false => "não ficou menor: use o original".into(),
        };
        Ok(Saida::texto(format!(
            "Pronto: {novo}, de {} KB para {} KB ({ganho}). {aviso}",
            antes.div_ceil(1024),
            depois.div_ceil(1024)
        ))
        .com_dados(json!({ "saida": novo, "antes": antes, "depois": depois })))
    }
}
