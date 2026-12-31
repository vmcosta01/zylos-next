//! F71.31 e F71.32 — Volta do propositor: amostra rastros, abre as páginas da wiki
//! apontadas pelo índice de padrões e transforma a proposta do leitor em uma
//! mudança de `Acao::Wiki` pela porta única.

use std::collections::BTreeMap;
use std::path::Path;

use zylos_agente::Cerebro;

use crate::amostra_rastros::{amostrar, Rastro};
use crate::autonomia::Acao;
use crate::conhecimento::{Escrita, Mudanca, Origem};
use crate::erro::{ErroEvolucao, Resultado};
use crate::estado_mantido::{self, Artefatos};
use crate::evolucao::{Desfecho, Evolucao};
use crate::indice_padroes::{self, Padrao};
use crate::propositor_leitor::{self, Proposta};
use crate::revisor::Revisor;

/// Páginas da wiki abertas por volta, no máximo.
const MAX_PAGINAS: usize = 5;
/// Componente registrado na origem das mudanças desta volta.
const COMPONENTE: &str = "mantenedor-wiki";

/// Uma volta do propositor: amostra até 8 rastros, monta o mapa de arquivos,
/// chama o leitor e propõe no máximo uma mudança de wiki. Devolve também os tokens gastos,
/// que quem chama põe no orçamento do dia. `juiz` compara a proposta com as ideias já recusadas
/// (a conta dessa pergunta ele mesmo faz).
pub async fn volta_do_propositor(
    ev: &Evolucao,
    cerebro: &dyn Cerebro,
    rastros: &[Rastro],
    juiz: Option<&Revisor>,
) -> Resultado<(Option<Desfecho>, u64)> {
    let amostra = amostrar(rastros);
    let mut arquivos: BTreeMap<String, String> = BTreeMap::new();
    for rastro in &amostra {
        arquivos.insert(format!("rastro/{}", rastro.id), rastro.log.clone());
    }
    let consulta = consulta_dos_rastros(&amostra);
    let indice = ler_indice(ev)?;
    if !indice.is_empty() {
        arquivos.insert(indice_padroes::CAMINHO.to_string(), indice.clone());
    }
    let antes = ler_paginas_wiki(ev);
    for pagina in indice_padroes::paginas_para(&indice, &consulta, MAX_PAGINAS) {
        if let Some(texto) = ler_pagina(ev, &pagina)? {
            arquivos.insert(pagina, texto);
        }
    }
    let resultado = propositor_leitor::propor(cerebro, OBJETIVO, &arquivos)
        .await
        .map_err(ErroEvolucao::Propositor)?;
    let Some(mudanca) = mudanca_da_proposta(&resultado.proposta)? else {
        return Ok((None, resultado.tokens));
    };
    let desfecho = ev.propor_julgando(Acao::Wiki, mudanca, juiz).await?;
    if let Desfecho::Aplicada { .. } = &desfecho {
        apos_aplicar(ev, &resultado.proposta, &antes);
    }
    Ok((Some(desfecho), resultado.tokens))
}

/// Lê as páginas de `wiki/`, menos o índice de padrões.
fn ler_paginas_wiki(ev: &Evolucao) -> Artefatos {
    let mut paginas = Artefatos::new();
    let Ok(caminhos) = ev.conhecimento().listar("wiki") else {
        return paginas;
    };
    for caminho in caminhos {
        if caminho == indice_padroes::CAMINHO {
            continue;
        }
        if let Ok(Some(texto)) = ev.conhecimento().ler(&caminho) {
            paginas.insert(caminho, texto);
        }
    }
    paginas
}

/// Com a mudança aplicada: mede se a edição preservou as outras páginas (71.39) e registra o
/// padrão no índice (71.29). Falha aqui não desfaz a mudança.
fn apos_aplicar(ev: &Evolucao, proposta: &Proposta, antes: &Artefatos) {
    let (Proposta::Criar {
        caminho, padrao, ..
    }
    | Proposta::Patch {
        caminho, padrao, ..
    }) = proposta
    else {
        return;
    };
    let caso = estado_mantido::CasoEdicao {
        id: caminho.to_string(),
        antes: antes.clone(),
        depois: ler_paginas_wiki(ev),
        editado: caminho.to_string(),
        depende_de: BTreeMap::new(),
        marcas: Vec::new(),
        citacoes: Vec::new(),
    };
    if let Err(e) =
        estado_mantido::guardar_resumo(&ev.pastas().estado, &estado_mantido::resumir(&[caso]))
    {
        tracing::warn!(erro = %e, "a medida da edição da wiki não foi guardada");
    }
    let Some(padrao) = padrao else {
        return;
    };
    let padrao = Padrao {
        problema: padrao.problema.clone(),
        causa: padrao.causa.clone(),
        correcao: padrao.correcao.clone(),
        pagina: caminho.clone(),
    };
    if let Err(e) = ev
        .conhecimento()
        .registrar_padrao(&padrao, Origem::automatica(COMPONENTE))
    {
        tracing::warn!(erro = %e, "o padrão não entrou no índice da wiki");
    }
}

/// Objetivo dado ao leitor.
const OBJETIVO: &str = "Revise os rastros amostrados e proponha no máximo uma mudança na wiki.";

/// Consulta montada a partir dos rastros amostrados, para o índice de padrões.
fn consulta_dos_rastros(amostra: &[Rastro]) -> String {
    amostra
        .iter()
        .map(|r| format!("{} {}", r.grupo, r.log))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Lê o índice de padrões da wiki; sem o arquivo, devolve vazio.
fn ler_indice(ev: &Evolucao) -> Resultado<String> {
    match ler_arquivo(ev, indice_padroes::CAMINHO)? {
        Some(texto) => Ok(texto),
        None => Ok(String::new()),
    }
}

/// Lê um arquivo do conhecimento; `None` quando não existe.
fn ler_arquivo(ev: &Evolucao, caminho: &str) -> Resultado<Option<String>> {
    let caminho = ev.pastas().conhecimento.join(caminho);
    match std::fs::read_to_string(&caminho) {
        Ok(texto) => Ok(Some(texto)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(ErroEvolucao::io(&caminho, e)),
    }
}

/// Lê uma página da wiki; `None` quando não existe.
fn ler_pagina(ev: &Evolucao, caminho: &str) -> Resultado<Option<String>> {
    ler_arquivo(ev, caminho)
}

/// Transforma a proposta do leitor numa mudança; `None` quando é `Nada`.
fn mudanca_da_proposta(proposta: &Proposta) -> Resultado<Option<Mudanca>> {
    match proposta {
        Proposta::Nada { .. } => Ok(None),
        Proposta::Criar {
            caminho,
            texto,
            motivo,
            ..
        } => {
            exigir_wiki(caminho)?;
            Ok(Some(mudanca(
                caminho,
                motivo,
                Escrita::texto(caminho.clone(), texto.clone()),
            )))
        }
        Proposta::Patch {
            caminho,
            patches,
            motivo,
            ..
        } => {
            exigir_wiki(caminho)?;
            Ok(Some(mudanca(
                caminho,
                motivo,
                Escrita::remendar(caminho.clone(), patches.clone()),
            )))
        }
    }
}

/// Monta a mudança automática com uma única escrita.
fn mudanca(caminho: &str, motivo: &str, escrita: Escrita) -> Mudanca {
    Mudanca {
        origem: Origem::automatica(COMPONENTE),
        motivo: format!("{motivo} ({caminho})"),
        acao: None,
        escritas: vec![escrita],
    }
}

/// Exige que o caminho esteja dentro de `wiki/`.
fn exigir_wiki(caminho: &str) -> Resultado<()> {
    if Path::new(caminho)
        .components()
        .next()
        .is_some_and(|c| c.as_os_str() == "wiki")
    {
        Ok(())
    } else {
        Err(ErroEvolucao::Propositor(format!(
            "caminho fora de wiki/: {caminho}"
        )))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{LivroEmMemoria, Pastas, Politica};
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use zylos_pensar::conversa::{
        ChamadaFerramenta, DefinicaoFerramenta, Mensagem, MotivoParada, RespostaConversa,
        UsoConversa,
    };
    use zylos_pensar::linguas::ErroProvedor;

    /// Cérebro falso que devolve respostas em ordem de um roteiro.
    struct CerebroFalso {
        roteiro: Mutex<VecDeque<RespostaConversa>>,
    }

    impl CerebroFalso {
        /// Monta o duplo com o roteiro dado.
        fn novo(roteiro: Vec<RespostaConversa>) -> Self {
            Self {
                roteiro: Mutex::new(VecDeque::from(roteiro)),
            }
        }
    }

    #[async_trait::async_trait]
    impl Cerebro for CerebroFalso {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "falso"
        }
        async fn pensar(
            &self,
            _sistema: &str,
            _historico: &[Mensagem],
            _ferramentas: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            self.roteiro
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .pop_front()
                .ok_or(ErroProvedor::Rede {
                    motivo: "modelo fora do ar".into(),
                })
        }
    }

    /// Resposta com uma única chamada de ferramenta.
    fn resposta_chamada(id: &str, nome: &str, argumentos: serde_json::Value) -> RespostaConversa {
        RespostaConversa {
            partes: Vec::new(),
            chamadas: vec![ChamadaFerramenta {
                id: id.to_string(),
                nome: nome.to_string(),
                argumentos,
            }],
            motivo_parada: MotivoParada::Ferramenta,
            uso: Some(UsoConversa {
                entrada: 3,
                saida: 2,
                ..Default::default()
            }),
        }
    }

    /// Rastro de teste.
    fn rastro(id: &str, grupo: &str, passou: bool) -> Rastro {
        Rastro {
            id: id.to_string(),
            grupo: grupo.to_string(),
            passou,
            log: format!("log {id}"),
        }
    }

    /// Evolução temporária com política padrão.
    fn evolucao() -> (Evolucao, tempfile::TempDir) {
        let dir = tempfile::tempdir().expect("diretório temporário");
        let pastas = Pastas::na_casa(dir.path());
        let ev = Evolucao::abrir(
            pastas,
            Politica::default(),
            std::sync::Arc::new(LivroEmMemoria::default()),
        )
        .expect("evolução deve abrir");
        (ev, dir)
    }

    /// Grava um arquivo no conhecimento da evolução de teste.
    fn gravar(ev: &Evolucao, caminho: &str, texto: &str) {
        let destino = ev.pastas().conhecimento.join(caminho);
        std::fs::create_dir_all(destino.parent().expect("pasta do arquivo")).expect("criar pasta");
        std::fs::write(&destino, texto).expect("gravar arquivo");
    }

    /// Roteiro que lê quatro rastros e propõe criar uma página.
    fn roteiro_criar() -> Vec<RespostaConversa> {
        let mut roteiro: Vec<RespostaConversa> = (0..4)
            .map(|i| {
                resposta_chamada(
                    &format!("{i}"),
                    "ler_arquivo",
                    serde_json::json!({ "nome": format!("rastro/r{i}") }),
                )
            })
            .collect();
        roteiro.push(resposta_chamada(
            "fim",
            "terminar",
            serde_json::json!({
                "proposta": {
                    "acao": "criar",
                    "caminho": "wiki/nova.md",
                    "texto": "# Nova\n",
                    "motivo": "padrão novo"
                }
            }),
        ));
        roteiro
    }

    #[tokio::test]
    async fn volta_propoe_uma_mudanca_de_wiki() {
        let (ev, _dir) = evolucao();
        let rastros: Vec<Rastro> = (0..4)
            .map(|i| rastro(&format!("r{i}"), "falha", false))
            .collect();
        let cerebro = CerebroFalso::novo(roteiro_criar());
        let desfecho = volta_do_propositor(&ev, &cerebro, &rastros, None)
            .await
            .expect("volta deve propor")
            .0
            .expect("volta deve devolver desfecho");
        assert!(matches!(desfecho, Desfecho::Aplicada { .. }));
        let gravado = std::fs::read_to_string(ev.pastas().conhecimento.join("wiki/nova.md"))
            .expect("página deve ter sido gravada");
        assert_eq!(gravado, "# Nova\n");
    }

    #[tokio::test]
    async fn volta_sem_proposta_devolve_none() {
        let (ev, _dir) = evolucao();
        let rastros: Vec<Rastro> = (0..4)
            .map(|i| rastro(&format!("r{i}"), "falha", false))
            .collect();
        let mut roteiro: Vec<RespostaConversa> = (0..4)
            .map(|i| {
                resposta_chamada(
                    &format!("{i}"),
                    "ler_arquivo",
                    serde_json::json!({ "nome": format!("rastro/r{i}") }),
                )
            })
            .collect();
        roteiro.push(resposta_chamada(
            "fim",
            "terminar",
            serde_json::json!({ "proposta": { "acao": "nada", "motivo": "sem novidade" } }),
        ));
        let cerebro = CerebroFalso::novo(roteiro);
        let desfecho = volta_do_propositor(&ev, &cerebro, &rastros, None)
            .await
            .expect("volta deve terminar");
        assert!(desfecho.0.is_none());
    }

    #[tokio::test]
    async fn volta_rejeita_caminho_fora_de_wiki() {
        let (ev, _dir) = evolucao();
        let rastros: Vec<Rastro> = (0..4)
            .map(|i| rastro(&format!("r{i}"), "falha", false))
            .collect();
        let mut roteiro: Vec<RespostaConversa> = (0..4)
            .map(|i| {
                resposta_chamada(
                    &format!("{i}"),
                    "ler_arquivo",
                    serde_json::json!({ "nome": format!("rastro/r{i}") }),
                )
            })
            .collect();
        roteiro.push(resposta_chamada(
            "fim",
            "terminar",
            serde_json::json!({
                "proposta": {
                    "acao": "criar",
                    "caminho": "memoria/fora.md",
                    "texto": "# Fora\n",
                    "motivo": "fora da wiki"
                }
            }),
        ));
        let cerebro = CerebroFalso::novo(roteiro);
        let erro = volta_do_propositor(&ev, &cerebro, &rastros, None)
            .await
            .expect_err("caminho fora de wiki deve ser erro");
        assert!(format!("{erro:?}").contains("wiki"));
    }

    /// Uma volta que lê os quatro rastros e troca `de` por `para` na página, com o padrão.
    async fn volta_com_padrao(ev: &Evolucao, de: &str, para: &str) -> Option<Desfecho> {
        let rastros: Vec<Rastro> = (0..4)
            .map(|i| rastro(&format!("r{i}"), "falha", false))
            .collect();
        let mut roteiro: Vec<RespostaConversa> = rastros
            .iter()
            .map(|r| {
                resposta_chamada(
                    &r.id,
                    "ler_arquivo",
                    serde_json::json!({ "nome": format!("rastro/{}", r.id) }),
                )
            })
            .collect();
        roteiro.push(resposta_chamada(
            "fim",
            "terminar",
            serde_json::json!({
                "proposta": {
                    "acao": "patch",
                    "caminho": "wiki/pagina.md",
                    "patches": [{ "op": "replace", "alvo": de, "texto": para }],
                    "motivo": "corrige a página",
                    "padrao": {
                        "problema": "página com texto velho",
                        "causa": "edição manual incompleta",
                        "correcao": format!("trocar {de} por {para}")
                    }
                }
            }),
        ));
        volta_do_propositor(ev, &CerebroFalso::novo(roteiro), &rastros, None)
            .await
            .expect("volta deve aplicar o patch")
            .0
    }

    #[tokio::test]
    async fn volta_registra_padrao_uma_vez_e_guarda_a_medida() {
        let (ev, _dir) = evolucao();
        gravar(&ev, "wiki/pagina.md", "# Página\nvelho\n");
        gravar(&ev, "wiki/outra.md", "# Outra\n");
        for (de, para) in [("velho", "novo"), ("novo", "novíssimo")] {
            let desfecho = volta_com_padrao(&ev, de, para).await;
            assert!(matches!(desfecho, Some(Desfecho::Aplicada { .. })));
            let indice = ler_indice(&ev).expect("índice deve existir");
            let padroes = indice_padroes::ler(&indice);
            assert_eq!(padroes.len(), 1, "{indice}");
            assert_eq!(padroes[0].pagina, "wiki/pagina.md");
            assert!(padroes[0].correcao.contains(para), "{indice}");
        }
        let resumo = estado_mantido::ultimo_resumo(&ev.pastas().estado).expect("sem medida");
        assert_eq!(resumo.casos, 1);
        assert_eq!(resumo.media.map(|m| m.preserva), Some(1.0));
    }

    #[tokio::test]
    async fn volta_aplica_patch_sobre_a_pagina_atual() {
        let (ev, _dir) = evolucao();
        gravar(&ev, "wiki/pagina.md", "# Página\nvelho\n");
        let rastros: Vec<Rastro> = (0..4)
            .map(|i| rastro(&format!("r{i}"), "falha", false))
            .collect();
        let mut roteiro: Vec<RespostaConversa> = (0..4)
            .map(|i| {
                resposta_chamada(
                    &format!("{i}"),
                    "ler_arquivo",
                    serde_json::json!({ "nome": format!("rastro/r{i}") }),
                )
            })
            .collect();
        roteiro.push(resposta_chamada(
            "fim",
            "terminar",
            serde_json::json!({
                "proposta": {
                    "acao": "patch",
                    "caminho": "wiki/pagina.md",
                    "patches": [{ "op": "replace", "alvo": "velho", "texto": "novo" }],
                    "motivo": "corrige a página"
                }
            }),
        ));
        let cerebro = CerebroFalso::novo(roteiro);
        let desfecho = volta_do_propositor(&ev, &cerebro, &rastros, None)
            .await
            .expect("volta deve aplicar o patch")
            .0
            .expect("volta deve devolver desfecho");
        assert!(matches!(desfecho, Desfecho::Aplicada { .. }));
        let gravado = std::fs::read_to_string(ev.pastas().conhecimento.join("wiki/pagina.md"))
            .expect("página deve existir");
        assert_eq!(gravado, "# Página\nnovo\n");
    }
}
