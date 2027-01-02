//! Busca de código pelo sentido da pergunta (F92.1). Um modelo barato escreve uma linha sobre
//! cada arquivo, uma vez só; na busca, ele acrescenta palavras à pergunta e escolhe os 5
//! melhores entre os 20 primeiros. Sem modelo, ou sem resumos, vale a busca de sempre.
//!
//! O texto dos resumos nunca vai para o agente: veio de um modelo que leu o repositório, e um
//! repositório hostil poderia pôr ordens ali. Ele só muda a ordem dos arquivos.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use zylos_grafo_codigo::empacotar::Candidato;
use zylos_grafo_codigo::relevancia::{Pesos, Procura, Relevancia};
use zylos_grafo_codigo::sentido::{
    ler_escolha, ler_palavras, ler_resumos, pedido_escolha, pedido_palavras, pedido_resumos,
    recorte, Resumos, ARQUIVOS_POR_PEDIDO, CANDIDATOS, SISTEMA_ESCOLHA, SISTEMA_PALAVRAS,
    SISTEMA_RESUMO,
};
use zylos_pensar::conversa::UsoConversa;

use crate::grafo::Lido;
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// A ferramenta que busca, e a que põe os resumos em dia.
pub use zylos_grafo_codigo::empacotar::NOME_FERRAMENTA as EMPACOTAR;
pub const RESUMIR: &str = "codigo.resumir";

/// Pedidos de resumo que uma busca faz por conta própria: dá para o que mudou desde a última
/// vez, não para resumir um projeto inteiro sem avisar.
const PEDIDOS_POR_BUSCA: usize = 2;
/// Pedidos de uma chamada de `codigo.resumir`.
const PEDIDOS_POR_CHAMADA: u64 = 10;
/// Pedidos mandados juntos: cada grupo é gravado antes do seguinte.
const POR_GRUPO: usize = 5;

/// Modelo barato que uma ferramenta pode consultar. Quem monta o contexto entrega o do bot, já
/// com a proteção do que sai do computador.
#[async_trait]
pub trait ModeloDeApoio: Send + Sync {
    /// O nome do modelo, para quem não pode ser conferido por ele mesmo (F107.3).
    fn modelo(&self) -> &str {
        ""
    }

    /// Uma resposta por pedido, na ordem; `None` é a que falhou.
    async fn perguntar(
        &self,
        sistema: &str,
        pedidos: &[String],
        cancelar: &CancellationToken,
    ) -> (Vec<Option<String>>, Gasto);
}

/// O que as consultas ao modelo custaram, para a conta da execução.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gasto {
    pub uso: UsoConversa,
    /// `None` quando o preço do modelo não é conhecido.
    pub custo_usd: Option<f64>,
}

impl Gasto {
    pub fn somar(&mut self, outro: Gasto) {
        self.uso.entrada += outro.uso.entrada;
        self.uso.saida += outro.uso.saida;
        self.uso.cache_lido += outro.uso.cache_lido;
        self.uso.cache_escrito += outro.uso.cache_escrito;
        self.uso.rapido |= outro.uso.rapido;
        if let Some(c) = outro.custo_usd {
            *self.custo_usd.get_or_insert(0.0) += c;
        }
    }

    /// Junta aos dados da ferramenta os campos que o laço do agente põe na conta.
    pub fn nos_dados(&self, dados: &mut Value) {
        dados["uso"] = json!(self.uso);
        if let Some(c) = self.custo_usd {
            dados["custo_usd"] = json!(c);
        }
    }
}

/// O modelo de apoio, se a busca pelo sentido está ligada (`ZYLOS_BUSCA_SENTIDO=0` desliga).
fn apoio(ctx: &Contexto) -> Option<Arc<dyn ModeloDeApoio>> {
    (ctx.apoio.clone()).filter(|_| crate::mapa_codigo::busca_sentido_ligada())
}

/// Os resumos guardados e o recorte de cada arquivo lido.
struct Acervo {
    banco: PathBuf,
    resumos: Resumos,
    /// (caminho, recorte), sem arquivo vazio.
    recortes: Vec<(String, String)>,
}

impl Acervo {
    async fn abrir(banco: PathBuf, lido: Arc<Lido>) -> Result<Self, ErroFerramenta> {
        em_outra_linha(move || Self {
            resumos: Resumos::ler(&banco),
            recortes: (lido.1.iter())
                .map(|(caminho, texto)| (caminho.clone(), recorte(texto)))
                .filter(|(_, r)| !r.is_empty())
                .collect(),
            banco,
        })
        .await
    }

    /// Arquivos sem resumo. Dois de recorte igual pedem um resumo só.
    fn faltam(&self) -> Vec<(String, String)> {
        let mut vistos = HashSet::new();
        self.recortes
            .iter()
            .filter(|(_, r)| self.resumos.de(r).is_none() && vistos.insert(r.as_str()))
            .cloned()
            .collect()
    }

    /// Pede ao modelo os resumos que faltam, até `max_pedidos` pedidos, e guarda cada grupo antes
    /// do seguinte: parar no meio não perde o que já foi pago. Devolve quantos fez.
    async fn completar(
        &mut self,
        modelo: &dyn ModeloDeApoio,
        max_pedidos: usize,
        cancelar: &CancellationToken,
    ) -> (usize, Gasto) {
        let (mut feitos, mut gasto) = (0, Gasto::default());
        let faltam = self.faltam();
        let pedidos: Vec<Vec<(&str, &str)>> = faltam
            .chunks(ARQUIVOS_POR_PEDIDO)
            .take(max_pedidos)
            .map(|c| c.iter().map(|(a, r)| (a.as_str(), r.as_str())).collect())
            .collect();
        for grupo in pedidos.chunks(POR_GRUPO) {
            if cancelar.is_cancelled() {
                break;
            }
            let textos: Vec<String> = grupo.iter().map(|g| pedido_resumos(g)).collect();
            let (respostas, g) = modelo.perguntar(SISTEMA_RESUMO, &textos, cancelar).await;
            gasto.somar(g);
            let mut novos = Resumos::default();
            for (arquivos, resposta) in grupo.iter().zip(respostas) {
                for (i, resumo) in ler_resumos(&resposta.unwrap_or_default(), arquivos) {
                    if let Some((_, recorte)) = arquivos.get(i) {
                        novos.guardar(recorte, resumo);
                        feitos += 1;
                    }
                }
            }
            let banco = self.banco.clone();
            match em_outra_linha(move || gravar(&banco, novos)).await {
                Ok(resumos) => self.resumos = resumos,
                Err(e) => tracing::warn!(%e, "não guardei os resumos do código"),
            }
        }
        (feitos, gasto)
    }

    /// Caminho → texto em que a busca procura.
    fn textos(&self) -> HashMap<String, String> {
        let com_resumo =
            |(caminho, r): &(String, String)| Some((caminho.clone(), self.resumos.de(r)?.texto()));
        self.recortes.iter().filter_map(com_resumo).collect()
    }
}

/// Junta os novos ao que está no disco (outra conversa pode ter gravado) e devolve tudo.
fn gravar(banco: &Path, novos: Resumos) -> Resumos {
    static UMA_POR_VEZ: Mutex<()> = Mutex::new(());
    let _vez = UMA_POR_VEZ.lock().unwrap_or_else(|e| e.into_inner());
    let mut todos = Resumos::ler(banco);
    todos.juntar(novos);
    let gravado = banco
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .map_err(|e| e.to_string())
        .and_then(|()| todos.em_json().map_err(|e| e.to_string()))
        .and_then(|t| {
            zylos_pensar::escrita_segura::gravar_atomico(banco, t.as_bytes(), 3)
                .map_err(|e| e.to_string())
        });
    if let Err(e) = gravado {
        tracing::warn!(%e, "não gravei os resumos do código");
    }
    todos
}

/// Os resumos já guardados de um projeto, por arquivo; sem pedir nenhum novo.
pub(crate) async fn resumos_guardados(
    pasta: &Path,
    lido: &Arc<Lido>,
) -> Result<HashMap<String, String>, ErroFerramenta> {
    let banco = crate::mapa_codigo::arquivo_da_casa(&crate::grafo::casa(), pasta, "-resumos.json");
    Ok(Acervo::abrir(banco, lido.clone()).await?.textos())
}

async fn em_outra_linha<T: Send + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, ErroFerramenta> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ErroFerramenta::falhou(format!("a busca parou: {e}")))
}

/// O que a busca pelo sentido achou.
pub(crate) enum Achado {
    /// Não dá para usar aqui: vale a busca de sempre, com este aviso para o agente.
    Nada(Option<String>),
    Sentido {
        /// Símbolos para o pacote, com a nota.
        candidatos: Vec<Candidato>,
        /// Os arquivos escolhidos, do melhor ao pior.
        arquivos: Vec<String>,
        gasto: Gasto,
    },
}

/// Procura pelo sentido. `mudancas`: o que mudou há pouco, como na busca de sempre.
pub(crate) async fn procurar(
    ctx: &Contexto,
    pasta: &Path,
    lido: &Arc<Lido>,
    mudancas: &Arc<HashMap<String, f64>>,
    pergunta: &str,
) -> Result<Achado, ErroFerramenta> {
    // Uma palavra só é nome de símbolo ou de arquivo: a busca de sempre já acerta.
    let Some(modelo) = apoio(ctx).filter(|_| pergunta.contains(char::is_whitespace)) else {
        return Ok(Achado::Nada(None));
    };
    let banco = crate::mapa_codigo::arquivo_da_casa(&crate::grafo::casa(), pasta, "-resumos.json");
    let mut acervo = Acervo::abrir(banco, lido.clone()).await?;
    let faltam = acervo.faltam().len();
    // Com muito por resumir, arquivo sem resumo perderia para os outros só por isso.
    if faltam > PEDIDOS_POR_BUSCA * ARQUIVOS_POR_PEDIDO && faltam * 5 > acervo.recortes.len() {
        return Ok(Achado::Nada(Some(format!(
            "Esta busca só casou palavras. Para achar pelo sentido da pergunta, falta resumir \
             {faltam} arquivos com `{RESUMIR}`, que usa o modelo barato do bot e tem custo."
        ))));
    }
    let ((_, mut gasto), (palavras, g)) = tokio::join!(
        acervo.completar(modelo.as_ref(), PEDIDOS_POR_BUSCA, &ctx.cancelar),
        palavras_a_mais(modelo.as_ref(), pergunta, &ctx.cancelar),
    );
    gasto.somar(g);

    let resumos = Arc::new(acervo.textos());
    let por_arquivo = {
        let (lido, mudancas, resumos) = (lido.clone(), mudancas.clone(), resumos.clone());
        let pergunta = pergunta.to_string();
        em_outra_linha(move || {
            let (g, textos) = &*lido;
            let q = Procura {
                pergunta: &pergunta,
                palavras: &palavras,
            };
            let r = Relevancia::nova(g, textos, &mudancas, &[&pergunta, &palavras])
                .com_resumos(&resumos);
            r.arquivos(q, &Pesos::default(), CANDIDATOS)
                .into_iter()
                .map(|a| {
                    let simbolos = r.simbolos_de(&a, q).into_iter().map(Candidato::from);
                    let simbolos = simbolos.collect();
                    (a.arquivo, a.nota, simbolos)
                })
                .collect::<Vec<(String, f64, Vec<Candidato>)>>()
        })
        .await?
    };
    let nomes: Vec<&str> = por_arquivo.iter().map(|(a, ..)| a.as_str()).collect();
    let (escolha, g) = escolher(modelo.as_ref(), pergunta, &nomes, &resumos, &ctx.cancelar).await;
    gasto.somar(g);
    let (arquivos, candidatos) = na_ordem(por_arquivo, &escolha);
    Ok(Achado::Sentido {
        candidatos,
        arquivos,
        gasto,
    })
}

/// As palavras que o modelo acrescenta à pergunta; vazio se ele falhar.
async fn palavras_a_mais(
    modelo: &dyn ModeloDeApoio,
    pergunta: &str,
    cancelar: &CancellationToken,
) -> (String, Gasto) {
    let pedido = [pedido_palavras(pergunta)];
    let (respostas, gasto) = modelo.perguntar(SISTEMA_PALAVRAS, &pedido, cancelar).await;
    let resposta = respostas.into_iter().next().flatten();
    (ler_palavras(&resposta.unwrap_or_default()), gasto)
}

/// Os que o modelo escolheu entre os candidatos; se ele falhar, os primeiros da busca.
async fn escolher(
    modelo: &dyn ModeloDeApoio,
    pergunta: &str,
    candidatos: &[&str],
    resumos: &HashMap<String, String>,
    cancelar: &CancellationToken,
) -> (Vec<usize>, Gasto) {
    let da_busca = (0..candidatos
        .len()
        .min(zylos_grafo_codigo::sentido::ESCOLHIDOS))
        .collect();
    if candidatos.len() < 2 {
        return (da_busca, Gasto::default());
    }
    let com_resumo: Vec<(&str, &str)> = candidatos
        .iter()
        .map(|&a| (a, resumos.get(a).map_or("", String::as_str)))
        .collect();
    let pedido = [pedido_escolha(pergunta, &com_resumo)];
    let (respostas, gasto) = modelo.perguntar(SISTEMA_ESCOLHA, &pedido, cancelar).await;
    let resposta = respostas.into_iter().next().flatten().unwrap_or_default();
    let escolha = ler_escolha(&resposta, candidatos.len());
    (escolha.unwrap_or(da_busca), gasto)
}

/// Os escolhidos e os símbolos já com a nota final: primeiro o melhor símbolo de cada escolhido,
/// para nenhum ficar fora do pacote; depois os outros, na nota da busca.
fn na_ordem(
    por_arquivo: Vec<(String, f64, Vec<Candidato>)>,
    escolha: &[usize],
) -> (Vec<String>, Vec<Candidato>) {
    let maior = por_arquivo.iter().map(|(_, n, _)| *n).fold(0.0, f64::max);
    let escolhidos = escolha
        .iter()
        .filter_map(|&i| por_arquivo.get(i))
        .map(|(a, ..)| a.clone())
        .collect();
    let mut candidatos = Vec::new();
    for (i, (_, nota, mut simbolos)) in por_arquivo.into_iter().enumerate() {
        if let Some(lugar) = escolha.iter().position(|&e| e == i) {
            // O arquivo escolhido vale tanto quanto o melhor da busca.
            let fator = if nota > 0.0 { maior / nota } else { 1.0 };
            simbolos.iter_mut().for_each(|s| s.nota *= fator);
            if let Some(melhor) = simbolos.first_mut() {
                melhor.nota = maior + (escolha.len() - lugar) as f64;
            }
        }
        candidatos.append(&mut simbolos);
    }
    (escolhidos, candidatos)
}

/// `codigo.resumir`: põe em dia os resumos que a busca pelo sentido usa.
pub struct Resumir {
    perfil: Perfil,
}

impl Default for Resumir {
    fn default() -> Self {
        Self {
            perfil: Perfil::novo(
                RESUMIR,
                "Prepara a busca de código pelo sentido da pergunta: o modelo barato do bot \
                 escreve uma linha sobre cada arquivo novo ou mudado, guardada fora do \
                 repositório. Tem custo. Faz uma parte por chamada e diz quantos faltam.",
                json!({
                    "type": "object",
                    "properties": {
                        "caminho": {"type": "string", "description": "Pasta. Padrão: raiz do espaço."},
                        "max_pedidos": {"type": "integer", "minimum": 1, "maximum": 50, "description": "Pedidos ao modelo nesta chamada, de 30 arquivos cada. Padrão: 10."}
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Resumir {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let (_, pasta) = crate::programador::pasta_arg(&a, ctx)?;
        let modelo = apoio(ctx).ok_or_else(|| {
            ErroFerramenta::falhou(
                "a busca pelo sentido está desligada: falta o modelo barato do bot \
                 (`[modelos] resumo` no bot.toml) ou `ZYLOS_BUSCA_SENTIDO` é 0",
            )
        })?;
        let max = a["max_pedidos"].as_u64().unwrap_or(PEDIDOS_POR_CHAMADA);
        let lido = Arc::new(crate::grafo::ler_codigo(&pasta).await?);
        let banco =
            crate::mapa_codigo::arquivo_da_casa(&crate::grafo::casa(), &pasta, "-resumos.json");
        let mut acervo = Acervo::abrir(banco, lido).await?;
        let (feitos, gasto) = acervo
            .completar(modelo.as_ref(), max.clamp(1, 50) as usize, &ctx.cancelar)
            .await;
        let faltam = acervo.faltam().len();
        let resto = match (feitos, faltam) {
            (_, 0) => "a busca pelo sentido está em dia.".to_string(),
            (0, _) => format!("faltam {faltam}, e o modelo não respondeu a nenhum pedido."),
            _ => format!("faltam {faltam}; chame de novo para continuar."),
        };
        let mut dados = json!({"feitos": feitos, "faltam": faltam});
        gasto.nos_dados(&mut dados);
        Ok(Saida::texto(format!("{feitos} arquivos resumidos; {resto}")).com_dados(dados))
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Resume cada arquivo com o próprio caminho e escolhe sempre o último candidato.
    #[derive(Default)]
    struct Falso {
        pedidos: AtomicUsize,
        mudo: bool,
    }

    #[async_trait]
    impl ModeloDeApoio for Falso {
        async fn perguntar(
            &self,
            sistema: &str,
            pedidos: &[String],
            _: &CancellationToken,
        ) -> (Vec<Option<String>>, Gasto) {
            self.pedidos.fetch_add(pedidos.len(), Ordering::SeqCst);
            let responder = |p: &String| match sistema {
                _ if self.mudo => None,
                SISTEMA_RESUMO => Some(
                    p.lines()
                        .filter_map(|l| l.strip_prefix("### "))
                        .map(|a| format!("{a}|resumo de {a}|palavras\n"))
                        .collect(),
                ),
                SISTEMA_PALAVRAS => Some("cofre segredo".into()),
                _ => Some(p.trim_end().lines().last()?.split('.').next()?.into()),
            };
            let gasto = Gasto {
                custo_usd: Some(0.5),
                ..Default::default()
            };
            (pedidos.iter().map(responder).collect(), gasto)
        }
    }

    fn lido(arquivos: &[(&str, &str)]) -> Arc<Lido> {
        let d = tempfile::tempdir().unwrap();
        for (a, t) in arquivos {
            std::fs::write(d.path().join(a), t).unwrap();
        }
        Arc::new(
            zylos_grafo_codigo::GrafoCodigo::construir_com_textos(d.path(), &Default::default())
                .unwrap(),
        )
    }

    #[tokio::test]
    async fn mudar_um_arquivo_refaz_so_o_resumo_dele() {
        let d = tempfile::tempdir().unwrap();
        let banco = d.path().join("grafo/r.json");
        let (m, c) = (Falso::default(), CancellationToken::new());
        let antes = [
            ("a.rs", "//! Um.\nfn a() {}\n"),
            ("b.rs", "//! Dois.\nfn b() {}\n"),
        ];
        let mut acervo = Acervo::abrir(banco.clone(), lido(&antes)).await.unwrap();
        assert_eq!(acervo.completar(&m, 9, &c).await.0, 2);
        assert_eq!(acervo.completar(&m, 9, &c).await.0, 0);
        assert_eq!(m.pedidos.load(Ordering::SeqCst), 1);

        let depois = [antes[0], ("b.rs", "//! Três.\nfn b() {}\n")];
        let mut acervo = Acervo::abrir(banco, lido(&depois)).await.unwrap();
        assert_eq!(acervo.faltam()[0].0, "b.rs");
        assert_eq!(acervo.completar(&m, 9, &c).await.0, 1);
        assert_eq!(acervo.textos()["b.rs"], "resumo de b.rs palavras");
    }

    #[tokio::test]
    async fn o_teto_de_pedidos_vale_e_a_vez_seguinte_termina() {
        let d = tempfile::tempdir().unwrap();
        let nomes: Vec<(String, String)> = (0..=ARQUIVOS_POR_PEDIDO)
            .map(|i| (format!("f{i}.rs"), format!("//! Arquivo {i}.\n")))
            .collect();
        let nomes: Vec<(&str, &str)> = nomes.iter().map(|(a, t)| (&a[..], &t[..])).collect();
        let (m, c) = (Falso::default(), CancellationToken::new());
        let mut acervo = Acervo::abrir(d.path().join("r.json"), lido(&nomes))
            .await
            .unwrap();
        assert_eq!(acervo.completar(&m, 1, &c).await.0, ARQUIVOS_POR_PEDIDO);
        assert_eq!(acervo.faltam().len(), 1);
        assert_eq!(acervo.completar(&m, 1, &c).await.0, 1);
        assert_eq!(acervo.faltam().len(), 0);
    }

    #[tokio::test]
    async fn a_escolha_do_modelo_vem_primeiro_e_sem_resposta_vale_a_busca() {
        let c = CancellationToken::new();
        let nomes = ["a.rs", "b.rs", "c.rs"];
        let resumos = HashMap::new();
        let (escolha, _) = escolher(&Falso::default(), "q", &nomes, &resumos, &c).await;
        assert_eq!(escolha, [2]);
        let simbolo = |arquivo: &str, linha, nota| Candidato {
            nome: "s".into(),
            arquivo: arquivo.into(),
            linha,
            linha_fim: linha,
            nota,
        };
        let achados = vec![
            ("a.rs".to_string(), 2.0, vec![simbolo("a.rs", 1, 2.0)]),
            ("b.rs".to_string(), 1.0, vec![simbolo("b.rs", 1, 1.0)]),
            (
                "c.rs".to_string(),
                0.5,
                vec![simbolo("c.rs", 1, 0.3), simbolo("c.rs", 2, 0.2)],
            ),
        ];
        let (arquivos, mut simbolos) = na_ordem(achados, &escolha);
        assert_eq!(arquivos, ["c.rs"]);
        simbolos.sort_by(|a, b| b.nota.total_cmp(&a.nota));
        let ordem: Vec<(&str, usize)> =
            simbolos.iter().map(|s| (&s.arquivo[..], s.linha)).collect();
        assert_eq!(ordem, [("c.rs", 1), ("a.rs", 1), ("b.rs", 1), ("c.rs", 2)]);

        let mudo = Falso {
            mudo: true,
            ..Default::default()
        };
        assert_eq!(
            escolher(&mudo, "q", &nomes, &resumos, &c).await.0,
            [0, 1, 2]
        );
        assert_eq!(palavras_a_mais(&mudo, "q", &c).await.0, "");
    }
}
