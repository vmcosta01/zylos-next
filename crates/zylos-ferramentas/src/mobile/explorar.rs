//! F61.10: robô explorador sem modelo.
//!
//! Percorre o app tocando, tela por tela, em cada elemento clicável ainda não tocado, e volta
//! (tecla "voltar") quando a tela acaba. Não toca no que parece perigoso (apagar, pagar,
//! comprar, sair, enviar, ligar…: veja [`PERIGOSAS`]) nem em campos de texto. O modelo só
//! entra onde o robô travou: uma tela sem nada seguro para tocar, que o "voltar" não deixa.
//! Com um [`Ajudante`] (o modelo), o robô pergunta qual elemento tocar ali; sem ajudante, para
//! e devolve a tela travada para quem chamou decidir (a ferramenta `mobile.explorar` faz assim:
//! o agente vê a tela e segue com `mobile.tocar`).
//!
//! O resultado é um [`Mapa`]: as telas vistas (por assinatura), as passagens de uma para
//! outra, o que foi evitado e onde travou.

use std::collections::{BTreeSet, HashMap};

use async_trait::async_trait;
use serde::Serialize;

use super::localizar::sem_acento;
use super::{Aparelho, Elemento};
use crate::{Cancelamento, ErroFerramenta};

/// Palavras (sem acento, minúsculas) que tornam um elemento perigoso de tocar sem alguém olhar.
pub const PERIGOSAS: &[&str] = &[
    "apagar",
    "excluir",
    "deletar",
    "remover",
    "limpar",
    "delete",
    "remove",
    "erase",
    "clear",
    "pagar",
    "pagamento",
    "comprar",
    "compra",
    "assinar",
    "assinatura",
    "pix",
    "transferir",
    "pay",
    "buy",
    "purchase",
    "checkout",
    "subscribe",
    "transfer",
    "sair",
    "logout",
    "log out",
    "sign out",
    "desconectar",
    "encerrar sessao",
    "desinstalar",
    "uninstall",
    "redefinir",
    "reset",
    "formatar",
    "enviar",
    "send",
    "ligar",
    "call",
    "denunciar",
    "report",
    "bloquear",
    "block",
];

/// Código do keyevent "voltar".
const VOLTAR: &str = "4";

/// Limites da exploração.
#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Toques e voltas, no total.
    pub max_acoes: usize,
    /// Telas diferentes; passou disso, para.
    pub max_telas: usize,
    /// Palavras perigosas além de [`PERIGOSAS`].
    pub evitar: Vec<String>,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            max_acoes: 40,
            max_telas: 30,
            evitar: Vec::new(),
        }
    }
}

/// Quem decide onde o robô travou (o modelo). Devolve o `numero` do elemento a tocar, ou
/// `None` para parar.
#[async_trait]
pub trait Ajudante: Send + Sync {
    async fn sugerir(&self, tela: &[Elemento]) -> Option<usize>;
}

/// Uma tela vista.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TelaVista {
    pub assinatura: String,
    /// Os textos de cima da tela, para reconhecer no relatório.
    pub resumo: String,
    pub tocados: Vec<String>,
    pub evitados: Vec<String>,
}

/// Uma passagem: tocar em `rotulo` na tela `de` levou à tela `para`.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Passagem {
    pub de: usize,
    pub rotulo: String,
    pub para: usize,
}

/// Por que parou.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Fim {
    /// Tudo o que era seguro foi tocado e o "voltar" não leva a lugar novo.
    Completo,
    /// Travou numa tela e não há ajudante (ou ele mandou parar).
    Travou,
    LimiteDeAcoes,
    LimiteDeTelas,
    /// Um toque levou para fora do app e o "voltar" não trouxe de volta.
    SaiuDoApp,
}

#[derive(Debug, Clone, Serialize)]
pub struct Mapa {
    pub telas: Vec<TelaVista>,
    pub passagens: Vec<Passagem>,
    pub acoes: usize,
    pub chamadas_ao_modelo: usize,
    pub fim: Fim,
    /// Índice da tela onde travou (com [`Fim::Travou`]).
    pub travou_em: Option<usize>,
    /// Os elementos da tela travada, como o `mobile.tela` mostra.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tela_travada: Vec<String>,
}

/// O rótulo de um elemento: texto, descrição, id ou, sem nada, o tipo e a posição.
pub fn rotulo(e: &Elemento) -> String {
    for s in [&e.texto, &e.descricao] {
        if !s.trim().is_empty() {
            return s.trim().to_string();
        }
    }
    if !e.id.is_empty() {
        return e.id.rsplit(":id/").next().unwrap_or(&e.id).to_string();
    }
    let (x, y) = e.centro();
    format!(
        "{}@{x},{y}",
        e.classe.rsplit('.').next().unwrap_or(&e.classe)
    )
}

/// Perigoso: texto, descrição ou id com uma das palavras, sem acento, como começo de alguma
/// palavra ("Sair da conta", "Excluir"); expressões com espaço valem como trecho. Na dúvida a
/// lista prefere não tocar.
pub fn perigoso(e: &Elemento, extra: &[String]) -> bool {
    let alvo = sem_acento(&format!("{} {} {}", e.texto, e.descricao, e.id).to_lowercase());
    let palavras: Vec<&str> = alvo
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let junto = palavras.join(" ");
    PERIGOSAS
        .iter()
        .map(|s| s.to_string())
        .chain(extra.iter().map(|s| sem_acento(&s.to_lowercase())))
        .any(|p| {
            let p = p.trim();
            !p.is_empty()
                && if p.contains(' ') {
                    junto.contains(p)
                } else {
                    let r = radical(p);
                    palavras.iter().any(|w| w.starts_with(r))
                }
        })
}

/// Verbos longos valem pelo radical, para pegar as flexões ("excluir" acha "Excluído",
/// "enviar" acha "Enviado"); palavras curtas ficam inteiras ("pagar" não pega "Página").
fn radical(p: &str) -> &str {
    if p.len() >= 6 && (p.ends_with("ar") || p.ends_with("er") || p.ends_with("ir")) {
        &p[..p.len() - 2]
    } else {
        p
    }
}

/// O app da tela: o pacote do primeiro elemento que diz qual é.
fn pacote(tela: &[Elemento]) -> &str {
    tela.iter()
        .map(|e| e.pacote.as_str())
        .find(|p| !p.is_empty())
        .unwrap_or("")
}

/// Chave de um elemento na tela: o rótulo e, se outro clicável antes dele tem o mesmo
/// rótulo, a ordem ("Ok", "Ok#2"), para que dois botões iguais sejam tocados os dois.
fn chave(tela: &[Elemento], e: &Elemento) -> String {
    let r = rotulo(e);
    let n = tela
        .iter()
        .take_while(|o| o.numero != e.numero)
        .filter(|o| tocavel(o) && rotulo(o) == r)
        .count();
    if n == 0 {
        r
    } else {
        format!("{r}#{}", n + 1)
    }
}

fn tocavel(e: &Elemento) -> bool {
    e.clicavel && e.ativo && e.visivel() && !e.editavel() && !e.senha
}

/// Assinatura da tela: tipo e id dos elementos e o rótulo dos clicáveis sem id (textos que
/// mudam sozinhos, como hora ou contadores fora de botões, e botões com id que trocam de
/// texto, como "Ativar"/"Desativar", não criam telas novas).
pub fn assinatura(tela: &[Elemento]) -> String {
    let mut v: BTreeSet<String> = BTreeSet::new();
    for e in tela.iter().filter(|e| e.visivel()) {
        let tipo = e.classe.rsplit('.').next().unwrap_or(&e.classe);
        if e.clicavel && e.id.is_empty() {
            v.insert(format!("{tipo}:{}", rotulo(e)));
        } else if !e.id.is_empty() {
            v.insert(format!("{tipo}#{}", e.id));
        }
    }
    let s = v.into_iter().collect::<Vec<_>>().join("|");
    // FNV-1a: curto e estável entre execuções.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn resumo(tela: &[Elemento]) -> String {
    tela.iter()
        .filter(|e| e.visivel() && !e.texto.trim().is_empty())
        .take(3)
        .map(|e| e.texto.trim().chars().take(40).collect::<String>())
        .collect::<Vec<_>>()
        .join(" · ")
}

struct Estado {
    mapa: Mapa,
    indice: HashMap<String, usize>,
    /// Telas em que o ajudante já foi chamado.
    perguntadas: BTreeSet<usize>,
}

impl Estado {
    /// Índice da tela (registra se nova). `None` quando passou do limite de telas.
    fn tela(&mut self, t: &[Elemento], max: usize) -> Option<usize> {
        let a = assinatura(t);
        if let Some(i) = self.indice.get(&a) {
            return Some(*i);
        }
        if self.mapa.telas.len() >= max {
            return None;
        }
        let i = self.mapa.telas.len();
        self.mapa.telas.push(TelaVista {
            assinatura: a.clone(),
            resumo: resumo(t),
            tocados: Vec::new(),
            evitados: Vec::new(),
        });
        self.indice.insert(a, i);
        Some(i)
    }
}

/// Explora o app a partir da tela atual.
///
/// Cancelamento: cada ação espera a anterior; cancelar para entre ações e devolve erro.
pub async fn explorar(
    ap: &dyn Aparelho,
    op: &Opcoes,
    ajudante: Option<&dyn Ajudante>,
    c: &Cancelamento,
) -> Result<Mapa, ErroFerramenta> {
    let mut st = Estado {
        mapa: Mapa {
            telas: Vec::new(),
            passagens: Vec::new(),
            acoes: 0,
            chamadas_ao_modelo: 0,
            fim: Fim::Completo,
            travou_em: None,
            tela_travada: Vec::new(),
        },
        indice: HashMap::new(),
        perguntadas: BTreeSet::new(),
    };
    let mut tela = ap.tela(c).await?;
    // O app explorado; uma tela de outro pacote (o "voltar" saiu do app, ou um toque abriu
    // o navegador) não entra no mapa.
    let app = pacote(&tela).to_string();
    let fora = |t: &[Elemento]| {
        let p = pacote(t);
        !app.is_empty() && !p.is_empty() && p != app
    };
    let Some(mut atual) = st.tela(&tela, op.max_telas) else {
        st.mapa.fim = Fim::LimiteDeTelas;
        return Ok(st.mapa);
    };
    loop {
        if c.is_cancelled() {
            return Err(ErroFerramenta::falhou("exploração cancelada"));
        }
        if st.mapa.acoes >= op.max_acoes {
            st.mapa.fim = Fim::LimiteDeAcoes;
            break;
        }
        // Anota o que é perigoso nesta tela (uma vez).
        for e in tela
            .iter()
            .filter(|e| tocavel(e) && perigoso(e, &op.evitar))
        {
            let r = rotulo(e);
            let v = &mut st.mapa.telas[atual].evitados;
            if !v.contains(&r) {
                v.push(r);
            }
        }
        let proximo = tela
            .iter()
            .filter(|e| tocavel(e) && !perigoso(e, &op.evitar))
            .find(|e| !st.mapa.telas[atual].tocados.contains(&chave(&tela, e)))
            .cloned();
        let escolhido = match proximo {
            Some(e) => Some(e),
            None => {
                // Nada novo aqui: volta. Se voltar não muda a tela, travou.
                ap.tecla(VOLTAR, c).await?;
                st.mapa.acoes += 1;
                tokio::time::sleep(ap.intervalo()).await;
                let depois = ap.tela(c).await?;
                if fora(&depois) {
                    // Voltar saiu do app: na tela de partida é o fim normal.
                    st.mapa.fim = if atual == 0 && !st.mapa.telas[0].tocados.is_empty() {
                        Fim::Completo
                    } else {
                        Fim::SaiuDoApp
                    };
                    break;
                }
                let Some(i) = st.tela(&depois, op.max_telas) else {
                    st.mapa.fim = Fim::LimiteDeTelas;
                    break;
                };
                if i != atual {
                    atual = i;
                    tela = depois;
                    continue;
                }
                let tudo_visto = depois
                    .iter()
                    .filter(|e| tocavel(e) && !perigoso(e, &op.evitar))
                    .all(|e| st.mapa.telas[atual].tocados.contains(&chave(&depois, e)));
                // Explorou tudo e é a tela de partida (o "voltar" sai do app ou não faz nada):
                // terminou, sem gastar o modelo.
                if tudo_visto && atual == 0 && !st.mapa.telas[0].tocados.is_empty() {
                    st.mapa.fim = Fim::Completo;
                    break;
                }
                // Travou: só o modelo decide, e uma vez por tela.
                let pedido = match ajudante {
                    Some(a) if st.perguntadas.insert(atual) => {
                        st.mapa.chamadas_ao_modelo += 1;
                        a.sugerir(&depois).await
                    }
                    _ => None,
                };
                let e = pedido.and_then(|n| {
                    depois
                        .iter()
                        .find(|e| e.numero == n && tocavel(e) && !perigoso(e, &op.evitar))
                        .cloned()
                });
                if e.is_none() {
                    st.mapa.travou_em = Some(atual);
                    st.mapa.tela_travada = depois
                        .iter()
                        .filter(|e| e.relevante())
                        .take(150)
                        .map(Elemento::linha)
                        .collect();
                    st.mapa.fim = Fim::Travou;
                    break;
                }
                tela = depois;
                e
            }
        };
        let Some(e) = escolhido else { break };
        let r = chave(&tela, &e);
        st.mapa.telas[atual].tocados.push(r.clone());
        let (x, y) = e.centro();
        ap.tocar_em(x, y, c).await?;
        st.mapa.acoes += 1;
        tokio::time::sleep(ap.intervalo()).await;
        tela = ap.tela(c).await?;
        if fora(&tela) {
            // O toque abriu outro app (um link, por exemplo): volta uma vez.
            ap.tecla(VOLTAR, c).await?;
            st.mapa.acoes += 1;
            tokio::time::sleep(ap.intervalo()).await;
            tela = ap.tela(c).await?;
            if fora(&tela) {
                st.mapa.fim = Fim::SaiuDoApp;
                break;
            }
        }
        let Some(i) = st.tela(&tela, op.max_telas) else {
            st.mapa.fim = Fim::LimiteDeTelas;
            break;
        };
        if i != atual {
            st.mapa.passagens.push(Passagem {
                de: atual,
                rotulo: r,
                para: i,
            });
        }
        atual = i;
    }
    Ok(st.mapa)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::time::Duration;

    fn el(numero: usize, texto: &str, limites: [i32; 4]) -> Elemento {
        Elemento {
            numero,
            texto: texto.into(),
            id: String::new(),
            descricao: String::new(),
            classe: "android.widget.Button".into(),
            clicavel: true,
            ativo: true,
            marcado: false,
            senha: false,
            focado: false,
            limites,
            pacote: String::new(),
        }
    }

    /// App de mentira: telas por nome; cada botão leva a uma tela; "voltar" desempilha.
    /// Botões de uma tela: (texto, tela a que leva).
    type Botoes = Vec<(&'static str, Option<&'static str>)>;

    struct AppFalso {
        telas: HashMap<&'static str, Botoes>,
        pilha: Mutex<Vec<&'static str>>,
        toques: Mutex<Vec<String>>,
        /// "Voltar" na tela de partida vai para a tela "fora:inicio" (outro app), como no
        /// Android de verdade. Telas "fora:..." são de outro pacote.
        sai_na_raiz: bool,
    }

    impl AppFalso {
        fn novo(telas: &[(&'static str, Botoes)]) -> Self {
            AppFalso {
                telas: telas.iter().cloned().collect(),
                pilha: Mutex::new(vec![telas[0].0]),
                toques: Mutex::new(Vec::new()),
                sai_na_raiz: false,
            }
        }
        fn atual(&self) -> &'static str {
            self.pilha.lock().unwrap().last().unwrap()
        }
        fn elementos(&self) -> Vec<Elemento> {
            let nome = self.atual();
            let mut v = vec![Elemento {
                clicavel: false,
                classe: "android.widget.TextView".into(),
                id: format!("titulo_{nome}"),
                ..el(0, nome, [0, 0, 100, 50])
            }];
            for (i, (t, _)) in self.telas[nome].iter().enumerate() {
                let y = 100 + i as i32 * 100;
                v.push(el(i + 1, t, [0, y, 200, y + 80]));
            }
            let pacote = if nome.starts_with("fora:") {
                "outro"
            } else {
                "app"
            };
            for e in &mut v {
                e.pacote = pacote.into();
            }
            v
        }
    }

    #[async_trait]
    impl Aparelho for AppFalso {
        fn nome(&self) -> String {
            "falso".into()
        }
        fn intervalo(&self) -> Duration {
            Duration::ZERO
        }
        async fn tela(&self, _c: &Cancelamento) -> Result<Vec<Elemento>, ErroFerramenta> {
            Ok(self.elementos())
        }
        async fn tocar_em(&self, x: i32, y: i32, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            let nome = self.atual();
            let e = self
                .elementos()
                .into_iter()
                .find(|e| {
                    let [x1, y1, x2, y2] = e.limites;
                    e.clicavel && x >= x1 && x <= x2 && y >= y1 && y <= y2
                })
                .expect("toque fora de botão");
            self.toques.lock().unwrap().push(e.texto.clone());
            let destino = self.telas[nome][e.numero - 1].1;
            if let Some(d) = destino {
                self.pilha.lock().unwrap().push(d);
            }
            Ok(())
        }
        async fn digitar(&self, _t: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            unreachable!("o explorador não digita")
        }
        async fn tecla(&self, codigo: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            assert_eq!(codigo, VOLTAR);
            let mut p = self.pilha.lock().unwrap();
            if p.len() > 1 {
                p.pop();
            } else if self.sai_na_raiz {
                p.push("fora:inicio");
            }
            Ok(())
        }
        async fn deslizar(
            &self,
            _de: (i32, i32),
            _para: (i32, i32),
            _ms: u32,
            _c: &Cancelamento,
        ) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn tamanho(&self, _c: &Cancelamento) -> Result<(i32, i32), ErroFerramenta> {
            Ok((1080, 1920))
        }
        async fn abrir_app(&self, _p: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn abrir_url(&self, _u: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn parar_app(&self, _p: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn limpar_app(&self, _p: &str, _c: &Cancelamento) -> Result<(), ErroFerramenta> {
            Ok(())
        }
        async fn captura(&self, _c: &Cancelamento) -> Result<Vec<u8>, ErroFerramenta> {
            Ok(Vec::new())
        }
    }

    fn app() -> AppFalso {
        AppFalso::novo(&[
            (
                "inicio",
                vec![
                    ("Perfil", Some("perfil")),
                    ("Ajustes", Some("ajustes")),
                    ("Comprar agora", Some("pagamento")),
                ],
            ),
            (
                "perfil",
                vec![("Editar foto", None), ("Sair da conta", Some("login"))],
            ),
            (
                "ajustes",
                vec![
                    ("Notificações", Some("notificacoes")),
                    ("Apagar dados", None),
                ],
            ),
            ("notificacoes", vec![("Ativar", None)]),
            ("pagamento", vec![("Pagar", None)]),
            ("login", vec![("Entrar", None)]),
        ])
    }

    #[tokio::test]
    async fn percorre_tudo_sem_tocar_no_perigoso() {
        let a = app();
        let m = explorar(&a, &Opcoes::default(), None, &Cancelamento::new())
            .await
            .unwrap();
        let toques = a.toques.lock().unwrap().clone();
        assert_eq!(
            toques,
            vec!["Perfil", "Editar foto", "Ajustes", "Notificações", "Ativar"]
        );
        assert_eq!(m.fim, Fim::Completo, "{m:?}");
        assert_eq!(m.telas.len(), 4);
        assert_eq!(m.chamadas_ao_modelo, 0);
        let evitados: Vec<String> = m.telas.iter().flat_map(|t| t.evitados.clone()).collect();
        for p in ["Comprar agora", "Sair da conta", "Apagar dados"] {
            assert!(evitados.contains(&p.to_string()), "{p}: {evitados:?}");
        }
        assert!(m
            .passagens
            .iter()
            .any(|p| p.rotulo == "Notificações" && p.de != p.para));
    }

    struct Modelo(Mutex<Vec<usize>>);

    #[async_trait]
    impl Ajudante for Modelo {
        async fn sugerir(&self, tela: &[Elemento]) -> Option<usize> {
            self.0.lock().unwrap().push(tela.len());
            tela.iter()
                .find(|e| e.texto == "Continuar")
                .map(|e| e.numero)
        }
    }

    /// Tela sem saída: o único botão seguro não muda nada e o voltar não sai dela.
    fn app_preso() -> AppFalso {
        AppFalso::novo(&[
            ("boas_vindas", vec![("Pular", Some("preso"))]),
            ("preso", vec![("Continuar", Some("fim")), ("Excluir", None)]),
            ("fim", vec![("Ok", None)]),
        ])
    }

    #[tokio::test]
    async fn sem_modelo_para_onde_travou_e_mostra_a_tela() {
        // A tela de partida só tem um botão perigoso e o voltar não sai dela.
        let a = AppFalso::novo(&[("preso", vec![("Excluir", None)])]);
        let m = explorar(&a, &Opcoes::default(), None, &Cancelamento::new())
            .await
            .unwrap();
        assert_eq!(m.fim, Fim::Travou);
        assert_eq!(m.travou_em, Some(0));
        assert!(
            m.tela_travada.iter().any(|l| l.contains("Excluir")),
            "{m:?}"
        );
        assert!(a.toques.lock().unwrap().is_empty(), "não toca no perigoso");
    }

    #[tokio::test]
    async fn chama_o_modelo_so_onde_travou() {
        // Depois de "Pular", a pilha vira [boas_vindas, preso]; o robô toca "Continuar"
        // sozinho (é seguro). O modelo não é chamado num app sem trava.
        let a = app_preso();
        let modelo = Modelo(Mutex::new(Vec::new()));
        let m = explorar(&a, &Opcoes::default(), Some(&modelo), &Cancelamento::new())
            .await
            .unwrap();
        assert_eq!(m.chamadas_ao_modelo, 0, "{m:?}");
        // Numa tela presa, sem nada seguro novo, o modelo é chamado uma vez só.
        let a = AppFalso::novo(&[("preso", vec![("Excluir", None)])]);
        let m = explorar(&a, &Opcoes::default(), Some(&modelo), &Cancelamento::new())
            .await
            .unwrap();
        assert_eq!(m.chamadas_ao_modelo, 1);
        assert_eq!(m.fim, Fim::Travou);
        // Sugestão perigosa do modelo também não é tocada.
        assert!(a.toques.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn respeita_o_limite_de_acoes() {
        let a = app();
        let op = Opcoes {
            max_acoes: 3,
            ..Opcoes::default()
        };
        let m = explorar(&a, &op, None, &Cancelamento::new()).await.unwrap();
        assert_eq!(m.fim, Fim::LimiteDeAcoes);
        assert_eq!(m.acoes, 3);
    }

    #[test]
    fn palavras_perigosas_sem_acento_e_extras() {
        let p = |t: &str| perigoso(&el(1, t, [0, 0, 1, 1]), &["arquivar".into()]);
        for t in [
            "Excluir conta",
            "PAGAR",
            "Log out",
            "Sair",
            "Enviar mensagem",
            "Arquivar",
            "Item excluído",
            "Desinstalado",
        ] {
            assert!(p(t), "{t}");
        }
        for t in [
            "Perfil",
            "Notificações",
            "Saiba mais",
            "Ajustes",
            "Página 2",
        ] {
            assert!(!p(t), "{t}");
        }
    }

    #[test]
    fn assinatura_ignora_texto_que_muda_fora_de_botao() {
        let mut a = vec![
            Elemento {
                clicavel: false,
                ..el(0, "10:41", [0, 0, 10, 10])
            },
            el(1, "Ok", [0, 20, 10, 30]),
        ];
        let s1 = assinatura(&a);
        a[0].texto = "10:42".into();
        assert_eq!(assinatura(&a), s1);
        a[1].texto = "Cancelar".into();
        assert_ne!(assinatura(&a), s1);
        // Botão com id que troca de texto ("Ativar"/"Desativar") é a mesma tela.
        a[1].id = "app:id/alternar".into();
        let s2 = assinatura(&a);
        a[1].texto = "Desativar".into();
        assert_eq!(assinatura(&a), s2);
    }

    #[tokio::test]
    async fn nao_explora_fora_do_app() {
        let mut ap = AppFalso::novo(&[
            (
                "inicio",
                vec![("Site", Some("fora:navegador")), ("A", Some("a"))],
            ),
            ("a", vec![]),
            ("fora:navegador", vec![("Link", None)]),
            ("fora:inicio", vec![("Outro app", None)]),
        ]);
        ap.sai_na_raiz = true;
        let m = explorar(&ap, &Opcoes::default(), None, &Cancelamento::new())
            .await
            .unwrap();
        assert_eq!(m.fim, Fim::Completo, "{m:?}");
        assert_eq!(m.telas.len(), 2, "{m:?}");
        assert_eq!(*ap.toques.lock().unwrap(), vec!["Site", "A"]);
    }

    #[tokio::test]
    async fn toca_os_dois_botoes_de_mesmo_nome() {
        let ap = AppFalso::novo(&[
            ("inicio", vec![("Ok", Some("a")), ("Ok", Some("b"))]),
            ("a", vec![]),
            ("b", vec![]),
        ]);
        let m = explorar(&ap, &Opcoes::default(), None, &Cancelamento::new())
            .await
            .unwrap();
        assert_eq!(m.telas.len(), 3, "{m:?}");
        assert_eq!(m.telas[0].tocados, vec!["Ok", "Ok#2"]);
    }
}
