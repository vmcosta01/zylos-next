//! Planilhas de um projeto para a tela do cockpit (F47.11).
//!
//! Ficam em `biblioteca/planilhas/<nome>.xlsx` do projeto, então aparecem também na biblioteca
//! (42.7). A tela lê só a janela de células que está à vista (até 200 linhas × 52 colunas por
//! pedido), o que deixa rolar 100 mil linhas sem carregar tudo. Cada escrita guarda a versão
//! anterior; desfazer tira a última mudança inteira. Ler pede só estar no tenant; mudar pede
//! papel que executa.
//!
//! - `GET    /projetos/:nome/planilhas`                  lista
//! - `POST   /projetos/:nome/planilhas`                  `{nome}` cria
//! - `GET    /projetos/:nome/planilhas/:p/janela`        `?aba&linha&linhas&coluna&colunas`
//! - `POST   /projetos/:nome/planilhas/:p/celulas`       `{celulas:[{celula,valor}]}`
//! - `POST   /projetos/:nome/planilhas/:p/formatar`      `{intervalo, formato}`
//! - `POST   /projetos/:nome/planilhas/:p/desfazer`
//! - `GET    /projetos/:nome/planilhas/:p/xlsx`          baixa o arquivo
//! - `GET    /projetos/:nome/planilhas/:p/grafico`       `?intervalo&tipo&titulo` → SVG

use std::path::PathBuf;

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_planilha::{loja::nome_seguro, Formato, Loja, Planilha, TipoGrafico};

use crate::empresas_api::{erro, nao_achou, resposta_erro, sem_permissao, Erro};
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;

const MAX_LINHAS: i32 = 200;
const MAX_COLUNAS: i32 = 52;
const MAX_CELULAS_ESCRITA: usize = 5000;
/// Limite de texto por célula do Excel.
const MAX_TEXTO_CELULA: usize = 32_767;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/projetos/:nome/planilhas", get(get_lista).post(post_criar))
        .route("/projetos/:nome/planilhas/:p/janela", get(get_janela))
        .route("/projetos/:nome/planilhas/:p/celulas", post(post_celulas))
        .route("/projetos/:nome/planilhas/:p/formatar", post(post_formatar))
        .route("/projetos/:nome/planilhas/:p/desfazer", post(post_desfazer))
        .route("/projetos/:nome/planilhas/:p/xlsx", get(get_xlsx))
        .route("/projetos/:nome/planilhas/:p/grafico", get(get_grafico))
        .route("/projetos/:nome/planilhas/:p/congelar", post(post_congelar))
        .route("/projetos/:nome/planilhas/:p/filtro", get(get_filtro))
}

/// Uma operação de planilha por vez no gateway: abrir → mudar → guardar não pode se cruzar.
static TRAVA: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn ruim(m: impl std::fmt::Display) -> Erro {
    erro(StatusCode::BAD_REQUEST, "planilha-invalida", m.to_string())
}

fn falha(m: impl std::fmt::Display) -> Erro {
    erro(StatusCode::INTERNAL_SERVER_ERROR, "planilha", m.to_string())
}

/// A pasta de planilhas do projeto (o projeto tem que existir no tenant de quem pede).
fn pasta(st: &ExecucoesState, quem: &Identidade, projeto: &str) -> Result<PathBuf, Erro> {
    let empresas = st.areas.empresas.do_tenant(&quem.tenant);
    if !empresas.existe(projeto) {
        return Err(nao_achou(projeto));
    }
    empresas
        .pasta_de(projeto)
        .map(|p| p.join("biblioteca").join("planilhas"))
        .ok_or_else(|| nao_achou(projeto))
}

fn existe(loja: &Loja, p: &str) -> Result<(), Erro> {
    if loja.existe(p) {
        Ok(())
    } else {
        Err(erro(
            StatusCode::NOT_FOUND,
            "planilha-inexistente",
            format!("planilha {p} não existe"),
        ))
    }
}

/// Data de mudança e tamanho do arquivo: se não mudaram, a cópia aberta na memória vale.
type Carimbo = (std::time::SystemTime, u64);

fn carimbo(c: &std::path::Path) -> Option<Carimbo> {
    let m = std::fs::metadata(c).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Quantas planilhas ficam abertas na memória (as usadas por último).
const MAX_ABERTAS: usize = 3;

/// Planilhas já lidas, com o carimbo do arquivo de quando foram lidas. Uma planilha de 100 mil
/// linhas leva segundos para ser lida do `.xlsx`, e cada rolagem da tela pede uma janela nova:
/// reler o arquivo a cada pedido deixaria a grade travando. Só se mexe nela com a [`TRAVA`].
static ABERTAS: std::sync::Mutex<Vec<(PathBuf, Carimbo, Planilha)>> =
    std::sync::Mutex::new(Vec::new());

/// Uma planilha aberta. Ao sair de uso, volta para [`ABERTAS`] se a cópia na memória ainda é
/// igual ao arquivo: sem mudança, ou mudada e já gravada com [`Aberta::guardar`]. Uma mudança
/// que falhou no meio não volta, e a próxima leitura relê o arquivo.
struct Aberta {
    caminho: PathBuf,
    carimbo: Option<Carimbo>,
    pl: Option<Planilha>,
    igual_ao_arquivo: bool,
}

impl std::ops::Deref for Aberta {
    type Target = Planilha;
    fn deref(&self) -> &Planilha {
        self.pl.as_ref().expect("planilha aberta")
    }
}

impl std::ops::DerefMut for Aberta {
    fn deref_mut(&mut self) -> &mut Planilha {
        self.igual_ao_arquivo = false;
        self.pl.as_mut().expect("planilha aberta")
    }
}

impl Aberta {
    fn guardar(&mut self, loja: &Loja, p: &str) -> Result<(), Erro> {
        loja.guardar(p, self).map_err(falha)?;
        self.carimbo = carimbo(&self.caminho);
        self.igual_ao_arquivo = true;
        Ok(())
    }
}

impl Drop for Aberta {
    fn drop(&mut self) {
        let (Some(pl), Some(c)) = (self.pl.take(), self.carimbo) else {
            return;
        };
        // Se o arquivo mudou por fora enquanto estava aberta, a cópia não vale mais.
        if !self.igual_ao_arquivo || carimbo(&self.caminho) != Some(c) {
            return;
        }
        let mut abertas = ABERTAS.lock().unwrap_or_else(|e| e.into_inner());
        abertas.retain(|(caminho, _, _)| *caminho != self.caminho);
        abertas.push((std::mem::take(&mut self.caminho), c, pl));
        while abertas.len() > MAX_ABERTAS {
            abertas.remove(0);
        }
    }
}

/// Tira a planilha da memória: quem troca o arquivo sem passar por [`Aberta`] (desfazer) chama
/// isto, para não depender só da data do arquivo, que em alguns discos anda de 2 em 2 s.
fn esquecer(loja: &Loja, p: &str) {
    if let Ok(caminho) = loja.caminho(p) {
        ABERTAS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|(c, _, _)| *c != caminho);
    }
}

fn abrir(loja: &Loja, p: &str) -> Result<Aberta, Erro> {
    existe(loja, p)?;
    let caminho = loja.caminho(p).map_err(ruim)?;
    let agora = carimbo(&caminho);
    let guardada = {
        let mut abertas = ABERTAS.lock().unwrap_or_else(|e| e.into_inner());
        abertas
            .iter()
            .position(|(c, k, _)| *c == caminho && Some(*k) == agora)
            .map(|i| abertas.remove(i).2)
    };
    let pl = match guardada {
        Some(pl) => pl,
        None => loja.abrir(p).map_err(falha)?,
    };
    Ok(Aberta {
        caminho,
        carimbo: agora,
        pl: Some(pl),
        igual_ao_arquivo: true,
    })
}

/// Roda o trabalho de disco fora do executor, com a trava.
async fn com_trava<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, Erro> + Send + 'static,
) -> Result<T, Erro> {
    let _g = TRAVA.lock().await;
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| falha(e.to_string()))?
}

fn responder(r: Result<Value, Erro>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => resposta_erro(e),
    }
}

async fn get_lista(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
) -> Response {
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let mut v: Vec<String> = std::fs::read_dir(&dir)
                    .map(|it| {
                        it.filter_map(|e| e.ok())
                            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                            .filter_map(|e| {
                                e.file_name()
                                    .to_str()?
                                    .strip_suffix(".xlsx")
                                    .map(str::to_string)
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                v.sort();
                Ok(json!({"planilhas": v}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

#[derive(Deserialize)]
struct NovaPlanilha {
    nome: String,
}

async fn post_criar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path(nome): Path<String>,
    Json(n): Json<NovaPlanilha>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("criar planilhas");
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                let p = nome_seguro(&n.nome).map_err(ruim)?;
                if loja.existe(&p) {
                    return Err(erro(
                        StatusCode::CONFLICT,
                        "planilha-existe",
                        format!("já existe a planilha {p}"),
                    ));
                }
                loja.guardar(&p, &Planilha::nova(&p).map_err(falha)?)
                    .map_err(falha)?;
                Ok(json!({"nome": p}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

#[derive(Deserialize)]
struct PedidoJanela {
    aba: Option<String>,
    linha: Option<i32>,
    linhas: Option<i32>,
    coluna: Option<i32>,
    colunas: Option<i32>,
}

/// Endereço `'Aba'!A1:B2` para a janela pedida, com os limites aplicados.
fn intervalo_da_janela(aba: &str, q: &PedidoJanela) -> String {
    let l = q.linha.unwrap_or(1).clamp(1, 1_048_576);
    let c = q.coluna.unwrap_or(1).clamp(1, 16_384);
    let nl = q.linhas.unwrap_or(50).clamp(1, MAX_LINHAS);
    let nc = q.colunas.unwrap_or(26).clamp(1, MAX_COLUNAS);
    let l2 = (l + nl - 1).min(1_048_576);
    let c2 = (c + nc - 1).min(16_384);
    format!(
        "'{}'!{}{l}:{}{l2}",
        aba.replace('\'', "''"),
        zylos_planilha::letras_da_coluna(c),
        zylos_planilha::letras_da_coluna(c2)
    )
}

async fn get_janela(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Query(q): Query<PedidoJanela>,
) -> Response {
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let pl = abrir(&Loja::nova(dir), &p)?;
                let abas = pl.abas();
                let aba = q
                    .aba
                    .clone()
                    .filter(|a| !a.is_empty())
                    .or_else(|| abas.first().cloned())
                    .unwrap_or_default();
                let usado = pl.usado(&aba).map_err(ruim)?;
                let max = (MAX_LINHAS * MAX_COLUNAS) as usize;
                let g = pl.ler(&intervalo_da_janela(&aba, &q), max).map_err(ruim)?;
                // As linhas congeladas vêm à parte: a tela as deixa paradas no topo.
                let congeladas = pl.congeladas(&aba).map_err(ruim)?;
                let fixas = if congeladas.0 > 0 {
                    let topo = PedidoJanela {
                        aba: None,
                        linha: Some(1),
                        linhas: Some(congeladas.0),
                        coluna: q.coluna,
                        colunas: q.colunas,
                    };
                    Some(
                        pl.ler(&intervalo_da_janela(&aba, &topo), max)
                            .map_err(ruim)?,
                    )
                } else {
                    None
                };
                Ok(json!({
                    "abas": abas, "aba": aba, "usado": [usado.0, usado.1], "grade": g,
                    "congeladas": [congeladas.0, congeladas.1], "fixas": fixas,
                }))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

#[derive(Deserialize)]
struct Celulas {
    celulas: Vec<CelulaNova>,
}

#[derive(Deserialize)]
struct CelulaNova {
    celula: String,
    valor: String,
}

async fn post_celulas(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Json(c): Json<Celulas>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("mudar planilhas");
    }
    if c.celulas.is_empty() || c.celulas.len() > MAX_CELULAS_ESCRITA {
        return resposta_erro(ruim(format!(
            "mande de 1 a {MAX_CELULAS_ESCRITA} células por vez"
        )));
    }
    if c.celulas
        .iter()
        .any(|x| x.valor.chars().count() > MAX_TEXTO_CELULA || x.celula.len() > 32)
    {
        return resposta_erro(ruim(format!(
            "cada célula aceita até {MAX_TEXTO_CELULA} caracteres"
        )));
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                let mut pl = abrir(&loja, &p)?;
                let pares: Vec<(String, String)> =
                    c.celulas.into_iter().map(|x| (x.celula, x.valor)).collect();
                let n = pl.escrever(&pares).map_err(ruim)?;
                pl.guardar(&loja, &p)?;
                Ok(json!({"escritas": n}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

#[derive(Deserialize)]
struct PedidoCongelar {
    aba: Option<String>,
    linhas: i32,
    colunas: i32,
}

/// `POST .../congelar` `{aba?, linhas, colunas}`: congela o topo e a esquerda da aba (vai no
/// `.xlsx`, e dá para desfazer como qualquer gravação).
async fn post_congelar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Json(c): Json<PedidoCongelar>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("mudar planilhas");
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                let mut pl = abrir(&loja, &p)?;
                let aba = match c.aba.filter(|a| !a.is_empty()) {
                    Some(a) => a,
                    None => pl.abas().first().cloned().unwrap_or_default(),
                };
                pl.congelar(&aba, c.linhas, c.colunas).map_err(ruim)?;
                pl.guardar(&loja, &p)?;
                Ok(json!({"congeladas": [c.linhas, c.colunas]}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

/// Linhas devolvidas por um filtro.
const MAX_FILTRADAS: usize = 200;

#[derive(Deserialize)]
struct PedidoFiltro {
    aba: Option<String>,
    coluna: i32,
    texto: String,
    colunas: Option<i32>,
}

/// `GET .../filtro?coluna=N&texto=...`: as linhas cuja coluna contém o texto (sem diferença
/// de maiúsculas), com o número de cada uma, até 200.
async fn get_filtro(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Query(f): Query<PedidoFiltro>,
) -> Response {
    if f.texto.chars().count() > 200 {
        return resposta_erro(ruim("texto do filtro com mais de 200 caracteres"));
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let pl = abrir(&Loja::nova(dir), &p)?;
                let aba = match f.aba.filter(|a| !a.is_empty()) {
                    Some(a) => a,
                    None => pl.abas().first().cloned().unwrap_or_default(),
                };
                // A coluna filtrada sempre vem na resposta.
                let colunas = f.colunas.unwrap_or(26).max(f.coluna).clamp(1, MAX_COLUNAS);
                let (achadas, cortado) = pl
                    .filtrar(&aba, f.coluna, &f.texto, colunas, MAX_FILTRADAS)
                    .map_err(ruim)?;
                let linhas: Vec<Value> = achadas
                    .into_iter()
                    .map(|(l, celulas)| json!({"linha": l, "celulas": celulas}))
                    .collect();
                Ok(json!({"aba": aba, "linhas": linhas, "cortado": cortado}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

#[derive(Deserialize)]
struct PedidoFormato {
    intervalo: String,
    formato: Formato,
}

async fn post_formatar(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Json(f): Json<PedidoFormato>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("mudar planilhas");
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                let mut pl = abrir(&loja, &p)?;
                pl.formatar(&f.intervalo, &f.formato).map_err(ruim)?;
                pl.guardar(&loja, &p)?;
                Ok(json!({"ok": true}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

async fn post_desfazer(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
) -> Response {
    if !quem.pode_executar() {
        return sem_permissao("mudar planilhas");
    }
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                existe(&loja, &p)?;
                esquecer(&loja, &p);
                let feito = loja.desfazer(&p).map_err(falha)?;
                Ok(json!({"desfeito": feito}))
            })
            .await
        }
        Err(e) => Err(e),
    };
    responder(r)
}

async fn get_xlsx(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
) -> Response {
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let loja = Loja::nova(dir);
                existe(&loja, &p)?;
                let c = loja.caminho(&p).map_err(ruim)?;
                let bytes = std::fs::read(c).map_err(falha)?;
                Ok((nome_seguro(&p).map_err(ruim)?, bytes))
            })
            .await
        }
        Err(e) => Err(e),
    };
    match r {
        Ok((n, bytes)) => (
            [
                (
                    header::CONTENT_TYPE,
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet".to_string(),
                ),
                (
                    header::CONTENT_DISPOSITION,
                    format!("attachment; filename=\"{}.xlsx\"", n.replace('"', "")),
                ),
            ],
            bytes,
        )
            .into_response(),
        Err(e) => resposta_erro(e),
    }
}

#[derive(Deserialize)]
struct PedidoGrafico {
    intervalo: String,
    tipo: String,
    titulo: Option<String>,
}

async fn get_grafico(
    State(st): State<ExecucoesState>,
    quem: Identidade,
    Path((nome, p)): Path<(String, String)>,
    Query(g): Query<PedidoGrafico>,
) -> Response {
    let r = match pasta(&st, &quem, &nome) {
        Ok(dir) => {
            com_trava(move || {
                let pl = abrir(&Loja::nova(dir), &p)?;
                let tipo: TipoGrafico = g.tipo.parse().map_err(ruim)?;
                let titulo = g.titulo.unwrap_or_else(|| p.clone());
                pl.grafico_svg(&g.intervalo, tipo, &titulo).map_err(ruim)
            })
            .await
        }
        Err(e) => Err(e),
    };
    match r {
        Ok(svg) => (
            [
                (header::CONTENT_TYPE, "image/svg+xml"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                (
                    header::CONTENT_SECURITY_POLICY,
                    "default-src 'none'; style-src 'unsafe-inline'",
                ),
            ],
            svg,
        )
            .into_response(),
        Err(e) => resposta_erro(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a1(loja: &Loja) -> String {
        abrir(loja, "c").unwrap().ler("A1", 1).unwrap().celulas[0][0]
            .valor
            .clone()
    }

    #[test]
    fn planilha_aberta_fica_na_memoria_e_segue_o_arquivo() {
        let dir = tempfile::tempdir().unwrap();
        let loja = Loja::nova(dir.path());
        let mut pl = Planilha::nova("c").unwrap();
        pl.escrever(&[("A1".into(), "1".into())]).unwrap();
        loja.guardar("c", &pl).unwrap();
        let caminho = loja.caminho("c").unwrap();
        let na_memoria = || {
            ABERTAS
                .lock()
                .unwrap()
                .iter()
                .any(|(c, _, _)| *c == caminho)
        };

        assert_eq!(a1(&loja), "1");
        assert!(na_memoria(), "a leitura deixa a planilha aberta");
        // Gravada pela tela: a cópia na memória já é a nova.
        {
            let mut ab = abrir(&loja, "c").unwrap();
            ab.escrever(&[("A1".into(), "2".into())]).unwrap();
            ab.guardar(&loja, "c").unwrap();
        }
        assert_eq!(a1(&loja), "2");
        // Mudada e não gravada (erro no meio): não volta para a memória.
        {
            let mut ab = abrir(&loja, "c").unwrap();
            ab.escrever(&[("A1".into(), "99".into())]).unwrap();
        }
        assert!(!na_memoria());
        assert_eq!(a1(&loja), "2");
        // Mudada por fora (desfazer, agente, outro programa): relê o arquivo.
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert!(loja.desfazer("c").unwrap());
        assert_eq!(a1(&loja), "1");
    }

    #[test]
    fn janela_respeita_limites_e_escapa_aba() {
        let q = PedidoJanela {
            aba: None,
            linha: Some(99_990),
            linhas: Some(10_000),
            coluna: Some(0),
            colunas: Some(5),
        };
        assert_eq!(
            intervalo_da_janela("Aba d'X", &q),
            "'Aba d''X'!A99990:E100189"
        );
        let q = PedidoJanela {
            aba: None,
            linha: Some(1_048_570),
            linhas: Some(50),
            coluna: Some(16_380),
            colunas: Some(52),
        };
        assert_eq!(
            intervalo_da_janela("S", &q),
            format!(
                "'S'!{}1048570:XFD1048576",
                zylos_planilha::letras_da_coluna(16_380)
            )
        );
    }
}
