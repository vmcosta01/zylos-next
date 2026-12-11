//! Coordenação de agentes no mesmo repositório (F34.3, ideia do jcode e do DeskcommCRM).
//!
//! Vários agentes podem trabalhar na mesma pasta (um repositório aprovado, `pasta_fixa`).
//! O [`QuadroCoordenacao`] é um só por gateway e guarda, por arquivo, a versão que cada
//! agente conhece (a que leu ou a que ele mesmo escreveu). Daí saem três garantias:
//!
//! 1. **Aviso com diff.** Quando A grava um arquivo que B leu, B recebe na caixa um aviso
//!    com o diff entre a versão que B conhece e a nova. O laço do agente entrega a caixa
//!    antes da próxima chamada ao modelo, junto do último resultado de ferramenta. Edições
//!    repetidas do mesmo autor no mesmo arquivo viram um aviso só (o diff é sempre da versão
//!    que B conhece para a última), para não encher o contexto de B.
//! 2. **Sem conflito silencioso.** Antes de gravar, o laço confere se o arquivo no disco ainda
//!    é a versão que o agente conhece. Se outro agente mudou o arquivo depois, a gravação é
//!    recusada com o motivo ("leia de novo"). Também é recusado sobrescrever, sem ter lido,
//!    um arquivo que outro agente ativo gravou. Assim nenhum agente desfaz o trabalho do
//!    outro sem ver o que mudou.
//! 3. **Mensagens.** `agentes.mensagem` manda texto para um agente (`para`) ou para todos da
//!    mesma pasta, com um briefing estruturado opcional (contexto, motivo, checkpoint) para
//!    passar trabalho adiante. `agentes.listar` mostra quem está na pasta.
//!
//! O quadro vive em memória: agentes que terminam saem dele; um gateway reiniciado começa
//! vazio, e as execuções restauradas voltam a se registrar ao ler e gravar.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Notify;
use zylos_ferramentas::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Ferramenta de arquivo que lê: o quadro registra o que o modelo viu (ver [`caminho_lido`]).
const LE: &str = "arquivos.ler";
pub const LISTAR: &str = "agentes.listar";
pub const MENSAGEM: &str = "agentes.mensagem";

/// Maior arquivo guardado para fazer diff; acima disso o aviso diz só que mudou.
const MAX_GUARDADO: usize = 256 * 1024;
/// Maior diff entregue num aviso.
const MAX_DIFF: usize = 4_000;
/// Avisos guardados por agente; os mais antigos saem.
const MAX_CAIXA: usize = 50;

/// Briefing para passar trabalho a outro agente (DeskcommCRM: contexto, motivo e checkpoint).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Briefing {
    /// O que já se sabe: arquivos, decisões, estado.
    #[serde(default)]
    pub contexto: String,
    /// Por que está passando (o que falta, o que bloqueou).
    #[serde(default)]
    pub motivo: String,
    /// Onde retomar: commit, passo, teste que falha.
    #[serde(default)]
    pub checkpoint: String,
}

/// O que chega na caixa de um agente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    /// Outro agente gravou um arquivo que este conhecia.
    ArquivoMudou {
        autor: String,
        autor_bot: String,
        caminho: String,
        /// Diff da versão que este agente conhece para a atual.
        diff: String,
        /// Quantas gravações do autor este aviso junta.
        edicoes: u32,
    },
    /// Mensagem de outro agente.
    Mensagem {
        de: String,
        de_bot: String,
        para_todos: bool,
        texto: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        briefing: Option<Briefing>,
    },
}

impl Aviso {
    /// O texto que o modelo lê.
    pub fn texto(&self) -> String {
        match self {
            Aviso::ArquivoMudou {
                autor,
                autor_bot,
                caminho,
                diff,
                edicoes,
            } => {
                let vezes = if *edicoes > 1 {
                    format!(" ({edicoes} gravações)")
                } else {
                    String::new()
                };
                format!(
                    "[coordenação] O agente {autor} ({autor_bot}) mudou {caminho}{vezes} depois \
                     que você o leu. Leia de novo antes de editar. Diff da versão que você \
                     conhece para a atual:\n{diff}"
                )
            }
            Aviso::Mensagem {
                de,
                de_bot,
                para_todos,
                texto,
                briefing,
            } => {
                let alvo = if *para_todos {
                    "para todos"
                } else {
                    "para você"
                };
                let mut t = format!("[coordenação] Mensagem de {de} ({de_bot}) {alvo}: {texto}");
                if let Some(b) = briefing {
                    t.push_str(&format!(
                        "\nBriefing:\n- contexto: {}\n- motivo: {}\n- checkpoint: {}",
                        b.contexto, b.motivo, b.checkpoint
                    ));
                }
                t
            }
        }
    }
}

#[derive(Debug, Clone)]
struct Membro {
    bot: String,
    raiz: PathBuf,
}

#[derive(Debug, Clone)]
struct Versao {
    hash: [u8; 32],
    /// O conteúdo, se cabe em [`MAX_GUARDADO`] e é texto.
    texto: Option<String>,
}

impl Versao {
    fn de(conteudo: &[u8]) -> Self {
        let texto = (conteudo.len() <= MAX_GUARDADO)
            .then(|| std::str::from_utf8(conteudo).ok().map(str::to_string))
            .flatten();
        Versao {
            hash: Sha256::digest(conteudo).into(),
            texto,
        }
    }
}

#[derive(Debug, Default)]
struct PorArquivo {
    /// agente → versão que ele conhece.
    conhecem: HashMap<String, Versao>,
    /// Último agente que gravou pelo quadro.
    ultimo_autor: Option<String>,
}

#[derive(Debug, Default)]
struct Estado {
    membros: HashMap<String, Membro>,
    arquivos: HashMap<PathBuf, PorArquivo>,
    caixas: HashMap<String, Vec<Aviso>>,
}

/// O quadro de um gateway (ver o módulo).
#[derive(Debug, Default)]
pub struct QuadroCoordenacao {
    estado: Mutex<Estado>,
    sinos: Mutex<HashMap<String, Arc<Notify>>>,
    /// Uma trava por arquivo: conferir, gravar e registrar acontecem sem outro agente no meio.
    travas: Mutex<HashMap<PathBuf, Arc<tokio::sync::Mutex<()>>>>,
}

impl QuadroCoordenacao {
    pub fn novo() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn com<R>(&self, f: impl FnOnce(&mut Estado) -> R) -> R {
        let mut g = self.estado.lock().unwrap_or_else(|p| p.into_inner());
        f(&mut g)
    }

    fn sino(&self, agente: &str) -> Arc<Notify> {
        let mut s = self.sinos.lock().unwrap_or_else(|p| p.into_inner());
        s.entry(agente.to_string()).or_default().clone()
    }

    /// Trava estes arquivos (em ordem, para não haver impasse) até as guardas caírem.
    pub async fn trancar(
        &self,
        mut arquivos: Vec<PathBuf>,
    ) -> Vec<tokio::sync::OwnedMutexGuard<()>> {
        arquivos.sort();
        arquivos.dedup();
        let travas: Vec<_> = {
            let mut t = self.travas.lock().unwrap_or_else(|p| p.into_inner());
            arquivos
                .into_iter()
                .map(|a| t.entry(a).or_default().clone())
                .collect()
        };
        let mut guardas = Vec::with_capacity(travas.len());
        for t in travas {
            guardas.push(t.lock_owned().await);
        }
        guardas
    }

    /// O agente passa a trabalhar em `raiz` (canônica). Chamar de novo é inofensivo.
    pub fn entrar(&self, agente: &str, bot: &str, raiz: &Path) {
        self.com(|e| {
            e.membros.insert(
                agente.to_string(),
                Membro {
                    bot: bot.to_string(),
                    raiz: raiz.to_path_buf(),
                },
            );
        });
    }

    /// O agente terminou: esquece o que ele conhecia e a caixa dele.
    pub fn sair(&self, agente: &str) {
        self.com(|e| {
            e.membros.remove(agente);
            e.caixas.remove(agente);
            // `ultimo_autor` fica: o aviso de versão velha ainda diz quem mudou.
            for a in e.arquivos.values_mut() {
                a.conhecem.remove(agente);
            }
            e.arquivos.retain(|_, a| !a.conhecem.is_empty());
        });
        if let Ok(mut s) = self.sinos.lock() {
            s.remove(agente);
        }
    }

    /// Quem está em `raiz`: (agente, bot), em ordem.
    pub fn membros(&self, raiz: &Path) -> Vec<(String, String)> {
        let mut v: Vec<_> = self.com(|e| {
            e.membros
                .iter()
                .filter(|(_, m)| m.raiz == raiz)
                .map(|(id, m)| (id.clone(), m.bot.clone()))
                .collect()
        });
        v.sort();
        v
    }

    /// `agente` leu `arquivo` (caminho absoluto) com este conteúdo.
    pub fn registrar_leitura(&self, agente: &str, arquivo: &Path, conteudo: &[u8]) {
        let v = Versao::de(conteudo);
        self.com(|e| {
            e.arquivos
                .entry(arquivo.to_path_buf())
                .or_default()
                .conhecem
                .insert(agente.to_string(), v);
        });
    }

    /// Antes de `agente` gravar `arquivo`: `Err` com o motivo se a gravação desfaria trabalho
    /// de outro agente que ele não viu. `no_disco` é o conteúdo atual (`None` se não existe).
    pub fn conferir_escrita(
        &self,
        agente: &str,
        arquivo: &Path,
        rel: &str,
        no_disco: Option<&[u8]>,
    ) -> Result<(), String> {
        self.com(|e| {
            let Some(a) = e.arquivos.get(arquivo) else {
                return Ok(());
            };
            let atual: Option<[u8; 32]> = no_disco.map(|c| Sha256::digest(c).into());
            match (a.conhecem.get(agente), atual) {
                (Some(v), Some(h)) if v.hash != h => {
                    let quem = a
                        .ultimo_autor
                        .as_deref()
                        .filter(|q| *q != agente)
                        .map(|q| format!(" pelo agente {q}"))
                        .unwrap_or_default();
                    Err(format!(
                        "{rel} mudou{quem} desde que você o leu. Leia de novo (arquivos.ler) e \
                         refaça a edição sobre a versão atual."
                    ))
                }
                (None, Some(_)) => match a.ultimo_autor.as_deref() {
                    Some(q) if q != agente && e.membros.contains_key(q) => Err(format!(
                        "{rel} foi gravado pelo agente {q} e você ainda não o leu. Leia antes \
                         de gravar para não desfazer o trabalho dele."
                    )),
                    _ => Ok(()),
                },
                _ => Ok(()),
            }
        })
    }

    /// `agente` gravou `arquivo`: guarda a versão nova e avisa quem conhecia outra.
    /// Devolve quantos agentes foram avisados.
    pub fn registrar_escrita(
        &self,
        agente: &str,
        arquivo: &Path,
        rel: &str,
        depois: &[u8],
    ) -> usize {
        let nova = Versao::de(depois);
        let avisados = self.com(|e| {
            let autor_bot = e
                .membros
                .get(agente)
                .map(|m| m.bot.clone())
                .unwrap_or_default();
            let a = e.arquivos.entry(arquivo.to_path_buf()).or_default();
            a.ultimo_autor = Some(agente.to_string());
            a.conhecem.insert(agente.to_string(), nova.clone());
            let alvos: Vec<(String, Versao)> = a
                .conhecem
                .iter()
                .filter(|(q, v)| q.as_str() != agente && v.hash != nova.hash)
                .map(|(q, v)| (q.clone(), v.clone()))
                .collect();
            let mut avisados = Vec::new();
            for (q, conhecida) in alvos {
                let diff = match (&conhecida.texto, &nova.texto) {
                    (Some(a), Some(b)) => diff_linhas(a, b, MAX_DIFF),
                    _ => "(arquivo grande ou binário: sem diff)".to_string(),
                };
                let caixa = e.caixas.entry(q.clone()).or_default();
                // Junta com um aviso ainda não lido do mesmo autor no mesmo arquivo.
                let existente = caixa.iter_mut().find(|x| {
                    matches!(x, Aviso::ArquivoMudou { autor, caminho, .. }
                        if autor == agente && caminho == rel)
                });
                match existente {
                    Some(Aviso::ArquivoMudou {
                        diff: d, edicoes, ..
                    }) => {
                        *d = diff;
                        *edicoes += 1;
                    }
                    _ => {
                        caixa.push(Aviso::ArquivoMudou {
                            autor: agente.to_string(),
                            autor_bot: autor_bot.clone(),
                            caminho: rel.to_string(),
                            diff,
                            edicoes: 1,
                        });
                        if caixa.len() > MAX_CAIXA {
                            caixa.remove(0);
                        }
                    }
                }
                avisados.push(q);
            }
            avisados
        });
        for q in &avisados {
            self.sino(q).notify_one();
        }
        avisados.len()
    }

    /// Manda uma mensagem de `de` para `para` (ou para todos da mesma pasta se `None`).
    /// Devolve quantos receberam.
    pub fn enviar(
        &self,
        de: &str,
        para: Option<&str>,
        texto: &str,
        briefing: Option<Briefing>,
    ) -> Result<usize, String> {
        let alvos = self.com(|e| {
            let eu =
                e.membros.get(de).cloned().ok_or_else(|| {
                    "esta execução não trabalha numa pasta compartilhada".to_string()
                })?;
            let alvos: Vec<String> = match para {
                Some(p) => {
                    let m = e.membros.get(p).ok_or_else(|| {
                        format!("agente {p} não está ativo (veja agentes.listar)")
                    })?;
                    if m.raiz != eu.raiz {
                        return Err(format!("agente {p} trabalha em outra pasta"));
                    }
                    if p == de {
                        return Err("não dá para mandar mensagem para si mesmo".into());
                    }
                    vec![p.to_string()]
                }
                None => e
                    .membros
                    .iter()
                    .filter(|(id, m)| id.as_str() != de && m.raiz == eu.raiz)
                    .map(|(id, _)| id.clone())
                    .collect(),
            };
            for q in &alvos {
                let caixa = e.caixas.entry(q.clone()).or_default();
                caixa.push(Aviso::Mensagem {
                    de: de.to_string(),
                    de_bot: eu.bot.clone(),
                    para_todos: para.is_none(),
                    texto: texto.to_string(),
                    briefing: briefing.clone(),
                });
                if caixa.len() > MAX_CAIXA {
                    caixa.remove(0);
                }
            }
            Ok(alvos)
        })?;
        for q in &alvos {
            self.sino(q).notify_one();
        }
        Ok(alvos.len())
    }

    /// Tira tudo da caixa do agente.
    pub fn drenar(&self, agente: &str) -> Vec<Aviso> {
        self.com(|e| e.caixas.remove(agente).unwrap_or_default())
    }

    /// Quantos avisos esperam o agente.
    pub fn pendentes(&self, agente: &str) -> usize {
        self.com(|e| e.caixas.get(agente).map_or(0, Vec::len))
    }

    /// Espera chegar algo na caixa (ou `limite`). `true` se há algo.
    pub async fn esperar(&self, agente: &str, limite: Duration) -> bool {
        if self.pendentes(agente) > 0 {
            return true;
        }
        let sino = self.sino(agente);
        let _ = tokio::time::timeout(limite, sino.notified()).await;
        self.pendentes(agente) > 0
    }
}

/// Diff de linhas (LCS) em formato parecido com o unificado, com 2 linhas de contexto.
/// Arquivos grandes demais para o LCS caem num resumo.
pub fn diff_linhas(antes: &str, depois: &str, max: usize) -> String {
    let a: Vec<&str> = antes.lines().collect();
    let b: Vec<&str> = depois.lines().collect();
    // Corta o começo e o fim iguais para o LCS ficar pequeno.
    let ini = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let fim = a[ini..]
        .iter()
        .rev()
        .zip(b[ini..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (ma, mb) = (&a[ini..a.len() - fim], &b[ini..b.len() - fim]);
    if ma.is_empty() && mb.is_empty() {
        return "(só mudou espaço no fim das linhas ou a quebra final)".into();
    }
    let mut ops: Vec<(char, &str)> = Vec::new();
    if ma.len().saturating_mul(mb.len()) > 4_000_000 {
        ops.extend(ma.iter().map(|l| ('-', *l)));
        ops.extend(mb.iter().map(|l| ('+', *l)));
    } else {
        let (n, m) = (ma.len(), mb.len());
        let mut t = vec![vec![0u32; m + 1]; n + 1];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                t[i][j] = if ma[i] == mb[j] {
                    t[i + 1][j + 1] + 1
                } else {
                    t[i + 1][j].max(t[i][j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n || j < m {
            if i < n && j < m && ma[i] == mb[j] {
                ops.push((' ', ma[i]));
                i += 1;
                j += 1;
            } else if j < m && (i == n || t[i][j + 1] >= t[i + 1][j]) {
                ops.push(('+', mb[j]));
                j += 1;
            } else {
                ops.push(('-', ma[i]));
                i += 1;
            }
        }
    }
    let mut s = format!("@@ linha {} @@\n", ini + 1);
    for l in &a[ini.saturating_sub(2)..ini] {
        s.push_str(&format!("  {l}\n"));
    }
    for (op, l) in ops {
        s.push_str(&format!("{op} {l}\n"));
    }
    for l in a[a.len() - fim..].iter().take(2) {
        s.push_str(&format!("  {l}\n"));
    }
    if s.len() > max {
        let mut corte = max;
        while !s.is_char_boundary(corte) {
            corte -= 1;
        }
        s.truncate(corte);
        s.push_str("\n[diff cortado]");
    }
    s.trim_end().to_string()
}

/// Caminhos (relativos) que uma chamada grava, pelo que a ferramenta declara no `Perfil`
/// (desembaraço C1). Ferramenta que não grava arquivo: nenhum.
pub fn caminhos_gravados(perfil: &Perfil, argumentos: &Value) -> Vec<String> {
    if perfil.capacidades.grava_arquivos {
        perfil.capacidades.caminhos(argumentos)
    } else {
        Vec::new()
    }
}

/// O caminho (relativo) que uma chamada lê e o quadro registra, se for leitura de arquivo.
pub fn caminho_lido(nome: &str, argumentos: &Value) -> Option<String> {
    (nome == LE).then(|| argumentos["caminho"].as_str().map(str::to_string))?
}

/// Os caminhos que a chamada trava antes de rodar: os que grava e o que lê (a leitura também
/// trava, para nenhum agente gravar entre a leitura e o registro dela no quadro).
pub fn caminhos_travados(perfil: &Perfil, argumentos: &Value) -> Vec<String> {
    let mut v = caminhos_gravados(perfil, argumentos);
    v.extend(caminho_lido(&perfil.nome, argumentos));
    v
}

// ---------------------------------------------------------------------------
// Ferramentas
// ---------------------------------------------------------------------------

/// `agentes.listar` e `agentes.mensagem`, sobre o quadro do gateway.
pub fn ferramentas(q: Arc<QuadroCoordenacao>) -> Vec<Arc<dyn Ferramenta>> {
    vec![
        Arc::new(Listar {
            q: q.clone(),
            perfil: Perfil::novo(
                LISTAR,
                "Lista os outros agentes que trabalham na mesma pasta (repositório) que você, \
                 com o id para agentes.mensagem.",
                json!({"type": "object", "properties": {}, "additionalProperties": false}),
                Efeito::Leitura,
            ),
        }),
        Arc::new(Mensagem {
            q,
            perfil: Perfil::novo(
                MENSAGEM,
                "Manda uma mensagem a outro agente da mesma pasta ('para' = id de \
                 agentes.listar) ou a todos (sem 'para'). Para passar trabalho adiante, \
                 preencha 'briefing' com contexto, motivo e checkpoint.",
                json!({
                    "type": "object",
                    "properties": {
                        "para": {"type": "string", "description": "Id do agente. Sem ele, vai para todos."},
                        "texto": {"type": "string", "minLength": 1, "maxLength": 4000},
                        "briefing": {
                            "type": "object",
                            "properties": {
                                "contexto": {"type": "string"},
                                "motivo": {"type": "string"},
                                "checkpoint": {"type": "string"}
                            },
                            "additionalProperties": false
                        }
                    },
                    "required": ["texto"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            ),
        }),
    ]
}

struct Listar {
    q: Arc<QuadroCoordenacao>,
    perfil: Perfil,
}

fn raiz_do(ctx: &Contexto) -> Result<PathBuf, ErroFerramenta> {
    ctx.pasta_trabalho
        .as_ref()
        .and_then(|p| p.canonicalize().ok())
        .ok_or_else(|| ErroFerramenta::falhou("esta execução não tem pasta de trabalho"))
}

#[async_trait]
impl Ferramenta for Listar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, _a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = raiz_do(ctx)?;
        let outros: Vec<_> = self
            .q
            .membros(&raiz)
            .into_iter()
            .filter(|(id, _)| *id != ctx.id_execucao)
            .collect();
        let texto = if outros.is_empty() {
            "Nenhum outro agente nesta pasta.".to_string()
        } else {
            outros
                .iter()
                .map(|(id, bot)| format!("{id} ({bot})"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        let dados: Vec<Value> = outros
            .iter()
            .map(|(id, bot)| json!({"id": id, "bot": bot}))
            .collect();
        Ok(Saida::texto(texto).com_dados(json!({ "agentes": dados })))
    }
}

struct Mensagem {
    q: Arc<QuadroCoordenacao>,
    perfil: Perfil,
}

#[async_trait]
impl Ferramenta for Mensagem {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }
    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let texto = a["texto"].as_str().unwrap_or_default();
        let para = a["para"].as_str().filter(|s| !s.trim().is_empty());
        let briefing = a
            .get("briefing")
            .filter(|b| b.is_object())
            .map(|b| serde_json::from_value::<Briefing>(b.clone()))
            .transpose()
            .map_err(|e| ErroFerramenta::ArgumentosInvalidos(e.to_string()))?;
        let n = self
            .q
            .enviar(&ctx.id_execucao, para, texto, briefing)
            .map_err(ErroFerramenta::falhou)?;
        Ok(Saida::texto(format!("Entregue a {n} agente(s).")).com_dados(json!({ "entregue": n })))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn quadro_com(raiz: &Path, ids: &[&str]) -> Arc<QuadroCoordenacao> {
        let q = QuadroCoordenacao::novo();
        for id in ids {
            q.entrar(id, &format!("bot-{id}"), raiz);
        }
        q
    }

    #[test]
    fn a_grava_o_que_b_leu_e_b_recebe_o_diff() {
        let raiz = Path::new("/repo");
        let q = quadro_com(raiz, &["a", "b"]);
        let arq = raiz.join("src/lib.rs");
        q.registrar_leitura("b", &arq, b"fn um() {}\nfn dois() {}\n");
        q.registrar_leitura("a", &arq, b"fn um() {}\nfn dois() {}\n");
        let n = q.registrar_escrita("a", &arq, "src/lib.rs", b"fn um() {}\nfn tres() {}\n");
        assert_eq!(n, 1);
        let caixa = q.drenar("b");
        assert_eq!(caixa.len(), 1);
        let t = caixa[0].texto();
        assert!(t.contains("- fn dois() {}"), "{t}");
        assert!(t.contains("+ fn tres() {}"), "{t}");
        assert!(t.contains("agente a (bot-a)"), "{t}");
        assert!(q.drenar("a").is_empty(), "o autor não se avisa");
    }

    #[test]
    fn edicoes_repetidas_viram_um_aviso() {
        let raiz = Path::new("/repo");
        let q = quadro_com(raiz, &["a", "b"]);
        let arq = raiz.join("x.txt");
        q.registrar_leitura("b", &arq, b"1\n");
        q.registrar_escrita("a", &arq, "x.txt", b"2\n");
        q.registrar_escrita("a", &arq, "x.txt", b"3\n");
        q.registrar_escrita("a", &arq, "x.txt", b"4\n");
        let caixa = q.drenar("b");
        assert_eq!(caixa.len(), 1);
        match &caixa[0] {
            Aviso::ArquivoMudou { diff, edicoes, .. } => {
                assert_eq!(*edicoes, 3);
                assert!(diff.contains("- 1") && diff.contains("+ 4"), "{diff}");
                assert!(
                    !diff.contains("+ 2"),
                    "o diff é da versão conhecida para a última"
                );
            }
            o => panic!("{o:?}"),
        }
    }

    #[test]
    fn gravar_sobre_versao_velha_e_recusado() {
        let raiz = Path::new("/repo");
        let q = quadro_com(raiz, &["a", "b"]);
        let arq = raiz.join("x.txt");
        q.registrar_leitura("b", &arq, b"v1");
        q.registrar_leitura("a", &arq, b"v1");
        assert!(q.conferir_escrita("a", &arq, "x.txt", Some(b"v1")).is_ok());
        q.registrar_escrita("a", &arq, "x.txt", b"v2");
        let e = q
            .conferir_escrita("b", &arq, "x.txt", Some(b"v2"))
            .unwrap_err();
        assert!(e.contains("pelo agente a"), "{e}");
        // Depois de ler de novo, pode.
        q.registrar_leitura("b", &arq, b"v2");
        assert!(q.conferir_escrita("b", &arq, "x.txt", Some(b"v2")).is_ok());
    }

    #[test]
    fn sobrescrever_sem_ler_o_que_outro_gravou_e_recusado() {
        let raiz = Path::new("/repo");
        let q = quadro_com(raiz, &["a", "b"]);
        let arq = raiz.join("novo.txt");
        assert!(q.conferir_escrita("a", &arq, "novo.txt", None).is_ok());
        q.registrar_escrita("a", &arq, "novo.txt", b"de a");
        let e = q
            .conferir_escrita("b", &arq, "novo.txt", Some(b"de a"))
            .unwrap_err();
        assert!(e.contains("ainda não o leu"), "{e}");
        // Quando a sai, b fica livre.
        q.sair("a");
        assert!(q
            .conferir_escrita("b", &arq, "novo.txt", Some(b"de a"))
            .is_ok());
    }

    #[test]
    fn mensagens_diretas_e_para_todos_ficam_na_pasta() {
        let q = QuadroCoordenacao::novo();
        q.entrar("a", "bot-a", Path::new("/repo"));
        q.entrar("b", "bot-b", Path::new("/repo"));
        q.entrar("c", "bot-c", Path::new("/repo"));
        q.entrar("z", "bot-z", Path::new("/outro"));
        assert_eq!(q.enviar("a", None, "oi", None).unwrap(), 2);
        let b = Briefing {
            contexto: "parser pronto".into(),
            motivo: "falta o teste".into(),
            checkpoint: "commit abc".into(),
        };
        assert_eq!(q.enviar("b", Some("c"), "assume", Some(b)).unwrap(), 1);
        assert!(q.enviar("a", Some("z"), "x", None).is_err());
        assert!(q.enviar("a", Some("fantasma"), "x", None).is_err());
        assert_eq!(q.drenar("b").len(), 1);
        let c = q.drenar("c");
        assert_eq!(c.len(), 2);
        assert!(c[1].texto().contains("checkpoint: commit abc"));
        assert!(q.drenar("z").is_empty());
    }

    #[tokio::test]
    async fn o_aviso_chega_em_menos_de_um_segundo() {
        let raiz = Path::new("/repo");
        let q = quadro_com(raiz, &["a", "b"]);
        let arq = raiz.join("x.txt");
        q.registrar_leitura("b", &arq, b"1");
        let q2 = q.clone();
        let espera = tokio::spawn(async move {
            let t = std::time::Instant::now();
            let chegou = q2.esperar("b", Duration::from_secs(5)).await;
            (chegou, t.elapsed())
        });
        tokio::time::sleep(Duration::from_millis(20)).await;
        q.registrar_escrita("a", &arq, "x.txt", b"2");
        let (chegou, t) = espera.await.unwrap();
        assert!(chegou);
        assert!(t < Duration::from_secs(1), "{t:?}");
    }

    #[test]
    fn diff_pequeno_e_corte() {
        let d = diff_linhas("a\nb\nc\nd\n", "a\nb\nX\nd\n", 1000);
        assert!(
            d.contains("- c") && d.contains("+ X") && d.contains("  b"),
            "{d}"
        );
        let grande: String = (0..5000).map(|i| format!("linha {i}\n")).collect();
        let d = diff_linhas("", &grande, 300);
        assert!(d.ends_with("[diff cortado]"));
    }

    #[test]
    fn caminhos_das_chamadas() {
        let p = |n: &str| Perfil::novo(n, "", json!({}), Efeito::EscritaLocal);
        let escrever = p("arquivos.escrever").que_grava(&["caminho"]);
        assert_eq!(
            caminhos_gravados(&escrever, &json!({"caminho": "a.txt"})),
            vec!["a.txt"]
        );
        let varios = p("arquivos.editar_varios").que_grava(&["edicoes"]);
        assert_eq!(
            caminhos_gravados(
                &varios,
                &json!({"edicoes": [{"caminho": "b"}, {"caminho": "a"}, {"caminho": "b"}]})
            ),
            vec!["a", "b"]
        );
        let ler = Perfil::novo("arquivos.ler", "", json!({}), Efeito::Leitura);
        assert!(caminhos_gravados(&ler, &json!({"caminho": "a"})).is_empty());
        assert_eq!(caminhos_travados(&ler, &json!({"caminho": "a"})), vec!["a"]);
        assert_eq!(
            caminho_lido("arquivos.escrever", &json!({"caminho": "a"})),
            None
        );
    }
}
