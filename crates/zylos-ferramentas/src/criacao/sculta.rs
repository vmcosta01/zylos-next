//! `sculta.criar` (F93.28): peças exatas para impressão 3D e formatos de engenharia. O Sculta
//! (MIT, wrong-nebula/sculta) é um programa à parte, chamado como o Blender.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use zylos_sandbox::executor::caminho_simples;

use super::pecas::{conferencia, Peca};
use super::{arquivo_novo, criado, invalido, mostrar, raiz, rodar, ultimas_linhas};
use crate::{arquivos, video, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// A parte da resposta `--json` que interessa. Campo novo do Sculta não quebra a leitura.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Resposta {
    error: Option<String>,
    warnings: Vec<Value>,
    parts: BTreeMap<String, Parte>,
}

#[derive(Debug, Deserialize)]
struct Parte {
    components: u64,
    boundary_edges: u64,
    non_manifold_edges: u64,
    size: [f64; 3],
    signed_volume: f64,
}

impl Resposta {
    fn pecas(&self) -> Vec<Peca> {
        let peca = |(nome, p): (&String, &Parte)| Peca {
            nome: nome.clone(),
            pedacos: p.components,
            abertas: p.boundary_edges + p.non_manifold_edges,
            tamanho: p.size,
            volume: p.signed_volume,
        };
        self.parts.iter().map(peca).collect()
    }
}

pub struct Sculta {
    perfil: Perfil,
}

impl Sculta {
    pub fn nova() -> Self {
        let mut perfil = Perfil::novo(
            "sculta.criar",
            "Cria peças 3D exatas com o Sculta desta máquina, em menos de um segundo: impressão \
             3D (.stl, .3mf) e engenharia (.step). Leia antes a skill `sculta`, que ensina a \
             linguagem, e escreva um roteiro .sculta. A resposta confere medidas, volume e malha \
             fechada. Para imagem realista, animação ou cenário, use blender.criar.",
            json!({
                "type": "object",
                "properties": {
                    "roteiro": { "type": "string", "description": "Arquivo .sculta na pasta da execução" },
                    "modelo": { "type": "string", "description": "Arquivo 3D novo: .stl, .3mf, .step, .glb ou .obj" },
                    "imagem": { "type": "string", "description": "Imagem .png nova, com a peça vista de quatro lados" }
                },
                "required": ["roteiro"],
                "additionalProperties": false
            }),
            Efeito::EscritaLocal,
        );
        perfil.tempo_limite = Duration::from_secs(10 * 60);
        Self { perfil }
    }
}

#[async_trait]
impl Ferramenta for Sculta {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz(ctx)?;
        let nome = a["roteiro"]
            .as_str()
            .ok_or_else(|| invalido("falta `roteiro`"))?;
        let roteiro = arquivos::resolver(&raiz, nome)?;
        if !roteiro.is_file() || roteiro.extension().is_none_or(|e| e != "sculta") {
            return Err(invalido(format!("não achei um roteiro .sculta em {nome}")));
        }
        // Sem `--scene` sai só a última peça; com `--no-fs` o roteiro não lê arquivo nenhum.
        let mut args = ["eval", "--json", "--strict", "--no-fs", "--scene"]
            .map(Into::into)
            .to_vec();
        let mut criados = Vec::new();
        for (campo, opcao, extensoes) in [
            ("modelo", "--out", &["stl", "3mf", "step", "glb", "obj"][..]),
            ("imagem", "--render", &["png"][..]),
        ] {
            if let Some(relativo) = a[campo].as_str() {
                let destino = arquivo_novo(&raiz, relativo, extensoes)?;
                args.extend([opcao.into(), caminho_simples(&destino).into()]);
                criados.push(relativo);
            }
        }
        if criados.is_empty() {
            return Err(invalido("peça um `modelo`, uma `imagem` ou os dois"));
        }
        args.extend(["--size", "768"].map(Into::into));
        args.push(caminho_simples(&roteiro).into());
        let sculta = video::achar("sculta").ok_or_else(|| {
            ErroFerramenta::falhou(
                "Sculta não encontrado: baixe de https://github.com/wrong-nebula/sculta/releases, \
                 ponha numa pasta só dele e aponte ZYLOS_SCULTA para o executável",
            )
        })?;

        let _vaga = crate::fundo::vaga_pesada("sculta.criar".into(), ctx).await?;
        let r = rodar(&sculta, args, &raiz, 5, 4).await?;
        // Um aviso solto antes do JSON não pode esconder a conferência.
        let lida = r.saida.find('{').map(|i| r.saida[i..].trim());
        let resposta: Resposta = lida
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        let faltou = criados.iter().find(|c| criado(&raiz, c).is_none());
        if r.codigo_saida != 0 || faltou.is_some() {
            let mut erro = resposta.error.unwrap_or_else(|| ultimas_linhas(&r));
            if let Some(f) = faltou.filter(|_| r.codigo_saida == 0) {
                erro = format!("não criou {f}. {erro}");
            }
            return Err(ErroFerramenta::falhou(format!("o Sculta parou: {erro}")));
        }
        let pecas = resposta.pecas();
        let conferida = match pecas.is_empty() {
            true => "\nO Sculta não informou as medidas: a peça não foi conferida.".into(),
            false => conferencia(&pecas, a["modelo"].as_str()),
        };

        let avisos: String = resposta
            .warnings
            .iter()
            .take(10)
            .map(|v| format!("\nAviso: {}", v.as_str().map_or(v.to_string(), Into::into)))
            .collect();
        let mut saida = Saida::texto(format!(
            "Pronto: {}.{conferida}{avisos}",
            criados.join(" e ")
        ))
        .com_dados(json!({ "modelo": a["modelo"], "imagem": a["imagem"] }));
        let imagem = a["imagem"].as_str().and_then(|i| criado(&raiz, i));
        if let Some(png) = imagem.and_then(|p| std::fs::read(p).ok()) {
            mostrar(&mut saida, &png);
        }
        Ok(saida)
    }
}
