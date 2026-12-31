//! Gravação de fluxo a partir dos toques na tela (F25.1g).
//!
//! A pessoa usa o celular (ou o emulador) normalmente e o zylos escreve o fluxo YAML:
//!
//! 1. `adb shell getevent -lt` entrega os eventos crus do toque; [`Leitor`] junta os eventos em
//!    gestos ([`Gesto`]): toque, deslize ou tecla (voltar, início, enter).
//! 2. Cada toque vira `tocar:` pelo melhor alvo da tela de antes do toque ([`alvo_no_ponto`]):
//!    o texto, se só um elemento tem aquele texto; senão o `resource-id`; senão as coordenadas.
//! 3. Depois de cada gesto a tela é lida de novo. Se o texto de um campo mudou, o fluxo ganha
//!    `digitar: {em, texto}` no lugar do toque no campo; os toques no teclado na tela não viram
//!    passos ([`Gravador`]). Campo de senha vira `TROQUE-PELA-SENHA`, porque a tela só mostra
//!    pontinhos.
//!
//! O resultado é um [`Fluxo`] comum, que roda como qualquer outro (`zylos-cli mobile`).

use std::process::Stdio;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use super::{achar, Alvo, Aparelho, Dispositivo, Elemento, Fluxo, Passo};
use crate::{Cancelamento, ErroFerramenta};

/// O texto posto no lugar da senha, que a tela não mostra.
pub const SENHA: &str = "TROQUE-PELA-SENHA";
/// Até quantos pixels de movimento ainda é toque.
const RAIO_TOQUE: f64 = 40.0;

/// Um gesto já em pixels da tela.
#[derive(Debug, Clone, PartialEq)]
pub enum Gesto {
    Toque {
        x: i32,
        y: i32,
        ms: u64,
    },
    Deslize {
        de: (i32, i32),
        para: (i32, i32),
        ms: u64,
    },
    /// Nome da tecla como os fluxos usam (`voltar`, `inicio`, `enter`...).
    Tecla(String),
}

impl Gesto {
    /// Direção do deslize no vocabulário dos fluxos (`cima` = o dedo sobe).
    pub fn direcao(de: (i32, i32), para: (i32, i32)) -> &'static str {
        let (dx, dy) = (para.0 - de.0, para.1 - de.1);
        if dy.abs() >= dx.abs() {
            if dy < 0 {
                "cima"
            } else {
                "baixo"
            }
        } else if dx < 0 {
            "esquerda"
        } else {
            "direita"
        }
    }
}

/// Faixa do toque informada por `getevent -lp` (o emulador usa 0..32767, não pixels).
pub fn faixa_do_toque(lp: &str) -> Option<(i64, i64)> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"ABS_MT_POSITION_([XY])\s*:\s*value\s+-?\d+,\s*min\s+(-?\d+),\s*max\s+(\d+)")
            .unwrap()
    });
    let (mut x, mut y) = (None, None);
    for c in re.captures_iter(lp) {
        let max: i64 = c[3].parse().ok()?;
        match &c[1] {
            "X" if x.is_none() => x = Some(max),
            "Y" if y.is_none() => y = Some(max),
            _ => {}
        }
    }
    Some((x?, y?))
}

fn tecla_de(codigo: &str) -> Option<&'static str> {
    Some(match codigo {
        "KEY_BACK" => "voltar",
        "KEY_HOME" | "KEY_HOMEPAGE" => "inicio",
        "KEY_ENTER" => "enter",
        "KEY_APPSELECT" => "recentes",
        "KEY_MENU" => "menu",
        _ => return None,
    })
}

/// Junta as linhas de `getevent -lt` em gestos.
#[derive(Debug, Clone)]
pub struct Leitor {
    escala: (f64, f64),
    x: f64,
    y: f64,
    tocando: bool,
    descer: bool,
    subir: bool,
    inicio: Option<(f64, f64, f64)>,
    agora: f64,
}

impl Leitor {
    /// `faixa` = máximo cru de X e Y (de `getevent -lp`); `tela` = largura e altura em pixels.
    pub fn novo(faixa: Option<(i64, i64)>, tela: (i32, i32)) -> Leitor {
        let escala = match faixa {
            Some((mx, my)) if mx > 0 && my > 0 => (
                f64::from(tela.0) / (mx + 1) as f64,
                f64::from(tela.1) / (my + 1) as f64,
            ),
            _ => (1.0, 1.0),
        };
        Leitor {
            escala,
            x: 0.0,
            y: 0.0,
            tocando: false,
            descer: false,
            subir: false,
            inicio: None,
            agora: 0.0,
        }
    }

    /// Lê uma linha; devolve o gesto quando ele termina.
    pub fn linha(&mut self, l: &str) -> Option<Gesto> {
        static RE: OnceLock<Regex> = OnceLock::new();
        let re = RE.get_or_init(|| {
            Regex::new(r"^\[\s*([\d.]+)\]\s+\S+:\s+(EV_\w+)\s+(\w+)\s+(\S+)").unwrap()
        });
        let c = re.captures(l.trim())?;
        self.agora = c[1].parse().unwrap_or(self.agora);
        let (tipo, codigo, valor) = (&c[2], &c[3], &c[4]);
        let hex = || i64::from_str_radix(valor, 16).ok();
        match (tipo, codigo) {
            ("EV_ABS", "ABS_MT_POSITION_X") => {
                if let Some(v) = hex() {
                    self.x = v as f64 * self.escala.0;
                }
            }
            ("EV_ABS", "ABS_MT_POSITION_Y") => {
                if let Some(v) = hex() {
                    self.y = v as f64 * self.escala.1;
                }
            }
            ("EV_ABS", "ABS_MT_TRACKING_ID") => {
                if valor.eq_ignore_ascii_case("ffffffff") {
                    self.subir = true;
                } else if !self.tocando {
                    self.descer = true;
                }
            }
            ("EV_KEY", "BTN_TOUCH") => {
                if valor == "DOWN" && !self.tocando {
                    self.descer = true;
                } else if valor == "UP" {
                    self.subir = true;
                }
            }
            ("EV_KEY", k) if valor == "UP" => {
                return tecla_de(k).map(|t| Gesto::Tecla(t.to_string()));
            }
            ("EV_SYN", "SYN_REPORT") => {
                if self.descer {
                    self.descer = false;
                    self.tocando = true;
                    self.inicio = Some((self.agora, self.x, self.y));
                }
                if self.subir {
                    self.subir = false;
                    if self.tocando {
                        self.tocando = false;
                        let (t0, x0, y0) = self.inicio.take()?;
                        let ms = ((self.agora - t0).max(0.0) * 1000.0) as u64;
                        let de = (x0.round() as i32, y0.round() as i32);
                        let para = (self.x.round() as i32, self.y.round() as i32);
                        let dist =
                            (((para.0 - de.0).pow(2) + (para.1 - de.1).pow(2)) as f64).sqrt();
                        return Some(if dist <= RAIO_TOQUE {
                            Gesto::Toque {
                                x: de.0,
                                y: de.1,
                                ms,
                            }
                        } else {
                            Gesto::Deslize { de, para, ms }
                        });
                    }
                }
            }
            _ => {}
        }
        None
    }
}

fn contem(e: &Elemento, x: i32, y: i32) -> bool {
    let [x1, y1, x2, y2] = e.limites;
    e.visivel() && x >= x1 && x < x2 && y >= y1 && y < y2
}

fn area(e: &Elemento) -> i64 {
    let [x1, y1, x2, y2] = e.limites;
    i64::from(x2 - x1) * i64::from(y2 - y1)
}

/// O alvo mais estável para o ponto tocado: o menor elemento ali com texto único, depois com
/// id único, senão as coordenadas.
pub fn alvo_no_ponto(tela: &[Elemento], x: i32, y: i32) -> Alvo {
    let mut aqui: Vec<&Elemento> = tela.iter().filter(|e| contem(e, x, y)).collect();
    aqui.sort_by_key(|e| area(e));
    for e in &aqui {
        for t in [&e.texto, &e.descricao] {
            if t.is_empty() || e.senha || t.chars().count() > 80 {
                continue;
            }
            let alvo = Alvo::Texto(t.clone());
            // Só serve se o mesmo texto leva a este elemento (ou a um que contém o ponto).
            if let Some(a) = achar(tela, &alvo) {
                if a.numero == e.numero || contem(a, x, y) {
                    return alvo;
                }
            }
        }
        if !e.id.is_empty() {
            let curto = e.id.rsplit(":id/").next().unwrap_or(&e.id).to_string();
            let iguais = tela.iter().filter(|o| o.visivel() && o.id == e.id).count();
            if iguais == 1 {
                return Alvo::Id(curto);
            }
        }
    }
    Alvo::Ponto(x, y)
}

/// O mesmo campo em duas leituras da tela: pelo id, ou pela posição.
fn mesmo_campo(a: &Elemento, b: &Elemento) -> bool {
    if !a.id.is_empty() || !b.id.is_empty() {
        a.id == b.id
    } else {
        a.limites == b.limites
    }
}

/// Junta gestos e leituras de tela em passos.
#[derive(Debug, Clone, Default)]
pub struct Gravador {
    pub passos: Vec<Passo>,
    /// Campo tocado por último (índice do passo `tocar` e o elemento).
    campo: Option<(usize, Elemento)>,
}

impl Gravador {
    /// Registra um gesto. `antes` = a tela antes do gesto; `teclado` = o teclado na tela estava
    /// aberto e o toque caiu na metade de baixo (é digitação, não passo).
    pub fn gesto(&mut self, g: &Gesto, antes: &[Elemento], teclado: bool) {
        match g {
            Gesto::Toque { x, y, .. } => {
                if teclado {
                    return;
                }
                let alvo = alvo_no_ponto(antes, *x, *y);
                let campo = antes
                    .iter()
                    .filter(|e| contem(e, *x, *y) && e.editavel())
                    .min_by_key(|e| area(e))
                    .cloned();
                self.passos.push(Passo::Tocar(alvo));
                self.campo = campo.map(|c| (self.passos.len() - 1, c));
            }
            Gesto::Deslize { de, para, .. } => {
                self.passos
                    .push(Passo::Deslizar(Gesto::direcao(*de, *para).to_string()));
            }
            Gesto::Tecla(t) => {
                // Enter logo depois de digitar fica; voltar que só fecha o teclado também.
                self.passos.push(Passo::Tecla(t.clone()));
            }
        }
    }

    /// Compara as telas antes e depois do gesto: texto novo num campo vira `digitar`.
    pub fn tela_mudou(&mut self, antes: &[Elemento], depois: &[Elemento]) {
        for d in depois.iter().filter(|e| e.editavel() && e.visivel()) {
            let Some(a) = antes.iter().find(|a| a.editavel() && mesmo_campo(a, d)) else {
                continue;
            };
            if a.texto == d.texto || d.texto.is_empty() {
                continue;
            }
            let texto = if d.senha {
                SENHA.to_string()
            } else {
                d.texto.clone()
            };
            let em = if !d.id.is_empty() {
                Alvo::Id(d.id.rsplit(":id/").next().unwrap_or(&d.id).to_string())
            } else {
                Alvo::Ponto(d.centro().0, d.centro().1)
            };
            // Ainda digitando no mesmo campo: atualiza o passo.
            if let Some(Passo::Digitar {
                em: Some(e),
                texto: t,
                ..
            }) = self.passos.last_mut()
            {
                if *e == em || self.campo.as_ref().is_some_and(|(_, c)| mesmo_campo(c, d)) {
                    *t = texto;
                    continue;
                }
            }
            // O toque no campo vira `digitar: {em: <alvo do toque>}`.
            if let Some((i, c)) = &self.campo {
                if mesmo_campo(c, d) {
                    if let Some(Passo::Tocar(alvo)) = self.passos.get(*i).cloned() {
                        // O texto do campo muda ao digitar: o alvo fica pelo id ou ponto.
                        let em = match alvo {
                            Alvo::Texto(_) => em.clone(),
                            outro => outro,
                        };
                        self.passos[*i] = Passo::Digitar {
                            texto,
                            em: Some(em),
                            limpar: false,
                            enter: false,
                        };
                        continue;
                    }
                }
            }
            self.passos.push(Passo::Digitar {
                texto,
                em: Some(em),
                limpar: false,
                enter: false,
            });
        }
    }

    /// O fluxo gravado. Com `app`, começa abrindo o app.
    pub fn fluxo(self, nome: Option<String>, app: Option<String>) -> Fluxo {
        let mut passos = Vec::new();
        if app.is_some() {
            passos.push(Passo::Abrir(None));
        }
        passos.extend(self.passos);
        Fluxo {
            nome,
            app,
            passos,
            pasta: None,
            atualizar_referencias: false,
        }
    }
}

fn q(s: &str) -> String {
    json!(s).to_string()
}

fn alvo_yaml(a: &Alvo) -> String {
    match a {
        Alvo::Texto(t) => q(t),
        Alvo::Id(i) => format!("{{id: {}}}", q(i)),
        Alvo::Numero(n) => format!("{{elemento: {n}}}"),
        Alvo::Ponto(x, y) => format!("{{x: {x}, y: {y}}}"),
    }
}

fn alvo_com(a: &Alvo, extra: &str) -> String {
    let base = match a {
        Alvo::Texto(t) => format!("texto: {}", q(t)),
        Alvo::Id(i) => format!("id: {}", q(i)),
        Alvo::Numero(n) => format!("elemento: {n}"),
        Alvo::Ponto(x, y) => format!("x: {x}, y: {y}"),
    };
    format!("{{{base}{extra}}}")
}

fn segs(s: &Option<f64>) -> String {
    s.map(|v| format!(", segundos: {v}")).unwrap_or_default()
}

impl Passo {
    /// O passo como linha de YAML (sem o `- `).
    pub fn yaml(&self) -> String {
        let opcional = |acao: &str, v: &Option<String>| match v {
            Some(a) => format!("{acao}: {}", q(a)),
            None => acao.to_string(),
        };
        match self {
            Passo::Abrir(a) => opcional("abrir", a),
            Passo::Parar(a) => opcional("parar", a),
            Passo::Limpar(a) => opcional("limpar", a),
            Passo::Tocar(a) => format!("tocar: {}", alvo_yaml(a)),
            Passo::Digitar {
                texto,
                em: None,
                limpar: false,
                enter: false,
            } => format!("digitar: {}", q(texto)),
            Passo::Digitar {
                texto,
                em,
                limpar,
                enter,
            } => {
                let mut campos = Vec::new();
                if let Some(a) = em {
                    campos.push(format!("em: {}", alvo_yaml(a)));
                }
                campos.push(format!("texto: {}", q(texto)));
                if *limpar {
                    campos.push("limpar: true".into());
                }
                if *enter {
                    campos.push("enter: true".into());
                }
                format!("digitar: {{{}}}", campos.join(", "))
            }
            Passo::Tecla(t) => format!("tecla: {}", q(t)),
            Passo::Esperar { alvo, segundos } if segundos.is_some() => {
                format!("esperar: {}", alvo_com(alvo, &segs(segundos)))
            }
            Passo::Esperar { alvo, .. } => format!("esperar: {}", alvo_yaml(alvo)),
            Passo::Ver { alvo, segundos } if segundos.is_some() => {
                format!("ver: {}", alvo_com(alvo, &segs(segundos)))
            }
            Passo::Ver { alvo, .. } => format!("ver: {}", alvo_yaml(alvo)),
            Passo::NaoVer { alvo, segundos } if segundos.is_some() => {
                format!("nao_ver: {}", alvo_com(alvo, &segs(segundos)))
            }
            Passo::NaoVer { alvo, .. } => format!("nao_ver: {}", alvo_yaml(alvo)),
            Passo::Deslizar(d) => format!("deslizar: {}", q(d)),
            Passo::DeslizarAte {
                alvo,
                direcao,
                vezes,
            } => format!(
                "deslizar_ate: {}",
                alvo_com(alvo, &format!(", direcao: {}, vezes: {vezes}", q(direcao)))
            ),
            Passo::Pausa(ms) => format!("pausa: {ms}"),
            Passo::Captura(n) => format!("captura: {}", q(n)),
            Passo::VerNaImagem { texto, segundos } => {
                format!("ver_na_imagem: {{texto: {}{}}}", q(texto), segs(segundos))
            }
            Passo::ParecidoCom {
                imagem,
                tolerancia,
                regiao,
            } => {
                let r = regiao
                    .map(|[x, y, w, h]| {
                        format!(", regiao: {{x: {x}, y: {y}, largura: {w}, altura: {h}}}")
                    })
                    .unwrap_or_default();
                format!(
                    "parecido_com: {{imagem: {}, tolerancia: {tolerancia}{r}}}",
                    q(imagem)
                )
            }
        }
    }
}

impl Fluxo {
    /// O fluxo em YAML, legível e que [`Fluxo::de_yaml`] lê de volta igual.
    pub fn para_yaml(&self) -> String {
        let mut s = String::new();
        if let Some(n) = &self.nome {
            s.push_str(&format!("nome: {}\n", q(n)));
        }
        if let Some(a) = &self.app {
            s.push_str(&format!("app: {a}\n"));
        }
        s.push_str("passos:\n");
        for p in &self.passos {
            s.push_str(&format!("  - {}\n", p.yaml()));
        }
        s
    }
}

/// Grava até o `parar` ser acionado (ou o `getevent` acabar). `ao_passo` recebe cada passo
/// novo, para mostrar na tela enquanto grava.
pub async fn gravar(
    d: &Dispositivo,
    nome: Option<String>,
    app: Option<String>,
    parar: &Cancelamento,
    mut ao_passo: impl FnMut(&Passo),
) -> Result<Fluxo, ErroFerramenta> {
    let tamanho = d.tamanho(parar).await?;
    let lp = d
        .shell(&["getevent", "-lp"], parar)
        .await
        .unwrap_or_default();
    let mut leitor = Leitor::novo(faixa_do_toque(&lp), tamanho);
    if let Some(a) = &app {
        d.abrir_app(a, parar).await?;
        tokio::time::sleep(d.intervalo * 3).await;
    }
    let mut tela = d.tela(parar).await.unwrap_or_default();

    let mut cmd = Command::new(&d.adb);
    if let Some(s) = &d.serial {
        cmd.args(["-s", s]);
    }
    cmd.args(["shell", "getevent", "-lt"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let mut filho = cmd
        .spawn()
        .map_err(|e| ErroFerramenta::falhou(format!("não deu para rodar o adb: {e}")))?;
    let saida = filho
        .stdout
        .take()
        .ok_or_else(|| ErroFerramenta::falhou("sem saída do getevent"))?;
    let mut linhas = BufReader::new(saida).lines();
    let mut g = Gravador::default();
    loop {
        let l = tokio::select! {
            l = linhas.next_line() => l,
            _ = parar.cancelled() => break,
        };
        let Ok(Some(l)) = l else { break };
        let Some(gesto) = leitor.linha(&l) else {
            continue;
        };
        let teclado = match &gesto {
            Gesto::Toque { y, .. } if tela.iter().any(|e| e.editavel() && e.focado) => {
                topo_do_teclado(d, tamanho.1, parar)
                    .await
                    .is_some_and(|topo| *y >= topo)
            }
            _ => false,
        };
        let antes_n = g.passos.len();
        g.gesto(&gesto, &tela, teclado);
        // Espera a tela reagir antes de ler de novo.
        let c = Cancelamento::new();
        tokio::time::sleep(d.intervalo).await;
        let depois = d.tela(&c).await.unwrap_or_default();
        g.tela_mudou(&tela, &depois);
        if !depois.is_empty() {
            tela = depois;
        }
        for p in g.passos.iter().skip(antes_n.saturating_sub(1)) {
            ao_passo(p);
        }
    }
    let _ = filho.start_kill();
    Ok(g.fluxo(nome, app))
}

/// Onde começa o teclado na tela, se ele está aberto: a moldura da janela do teclado
/// (`dumpsys window InputMethod`) ou, sem ela, 60% da altura.
async fn topo_do_teclado(d: &Dispositivo, altura: i32, c: &Cancelamento) -> Option<i32> {
    let aberto = d
        .shell(&["dumpsys", "input_method"], c)
        .await
        .map(|s| s.contains("mInputShown=true"))
        .unwrap_or(false);
    if !aberto {
        return None;
    }
    let janela = d
        .shell(&["dumpsys", "window", "InputMethod"], c)
        .await
        .unwrap_or_default();
    Some(topo_da_moldura(&janela).unwrap_or(altura * 6 / 10))
}

/// O topo da primeira moldura (`mFrame=[x1,y1][x2,y2]` ou `frame=[...]`) que não começa no 0.
pub fn topo_da_moldura(dump: &str) -> Option<i32> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"(?:mFrame|frame)=\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]").unwrap()
    });
    re.captures_iter(dump)
        .filter_map(|c| c[2].parse::<i32>().ok())
        .find(|y| *y > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobile::ler_tela;

    const LP: &str = "add device 1: /dev/input/event1\n  name:     \"virtio_input_multi_touch_1\"\n  events:\n    ABS (0003): ABS_MT_SLOT           : value 0, min 0, max 9, fuzz 0, flat 0, resolution 0\n                ABS_MT_POSITION_X     : value 0, min 0, max 32767, fuzz 0, flat 0, resolution 0\n                ABS_MT_POSITION_Y     : value 0, min 0, max 32767, fuzz 0, flat 0, resolution 0\n";

    fn ev(t: f64, tipo: &str, cod: &str, val: &str) -> String {
        format!("[{t:>14.6}] /dev/input/event1: {tipo:<12} {cod:<20} {val}")
    }

    fn toque(t: f64, x: i64, y: i64, x2: i64, y2: i64, dur: f64) -> Vec<String> {
        vec![
            ev(t, "EV_ABS", "ABS_MT_TRACKING_ID", "00000001"),
            ev(t, "EV_ABS", "ABS_MT_POSITION_X", &format!("{x:08x}")),
            ev(t, "EV_ABS", "ABS_MT_POSITION_Y", &format!("{y:08x}")),
            ev(t, "EV_SYN", "SYN_REPORT", "00000000"),
            ev(
                t + dur / 2.0,
                "EV_ABS",
                "ABS_MT_POSITION_X",
                &format!("{x2:08x}"),
            ),
            ev(
                t + dur / 2.0,
                "EV_ABS",
                "ABS_MT_POSITION_Y",
                &format!("{y2:08x}"),
            ),
            ev(t + dur / 2.0, "EV_SYN", "SYN_REPORT", "00000000"),
            ev(t + dur, "EV_ABS", "ABS_MT_TRACKING_ID", "ffffffff"),
            ev(t + dur, "EV_SYN", "SYN_REPORT", "00000000"),
        ]
    }

    #[test]
    fn leitor_junta_toque_deslize_e_tecla() {
        assert_eq!(faixa_do_toque(LP), Some((32767, 32767)));
        let mut l = Leitor::novo(faixa_do_toque(LP), (1080, 1920));
        // Toque no meio do botão Entrar (540, 1050) em coordenadas cruas do emulador.
        let (x, y) = (540 * 32768 / 1080, 1050 * 32768 / 1920);
        let gs: Vec<Gesto> = toque(1.0, x, y, x + 10, y, 0.08)
            .iter()
            .filter_map(|s| l.linha(s))
            .collect();
        assert_eq!(gs.len(), 1);
        match gs[0] {
            Gesto::Toque { x, y, ms } => {
                assert!((x - 540).abs() <= 1 && (y - 1050).abs() <= 1, "{x},{y}");
                assert_eq!(ms, 80);
            }
            ref g => panic!("{g:?}"),
        }
        // Dedo subindo: deslize para cima.
        let gs: Vec<Gesto> = toque(2.0, 16000, 24000, 16000, 8000, 0.3)
            .iter()
            .filter_map(|s| l.linha(s))
            .collect();
        match &gs[..] {
            [Gesto::Deslize { de, para, .. }] => assert_eq!(Gesto::direcao(*de, *para), "cima"),
            g => panic!("{g:?}"),
        }
        // Aparelho com BTN_TOUCH e sem escala (pixels).
        let mut l = Leitor::novo(None, (1080, 1920));
        let mut gs = Vec::new();
        for s in [
            ev(3.0, "EV_ABS", "ABS_MT_POSITION_X", "000000c8"),
            ev(3.0, "EV_ABS", "ABS_MT_POSITION_Y", "0000012c"),
            ev(3.0, "EV_KEY", "BTN_TOUCH", "DOWN"),
            ev(3.0, "EV_SYN", "SYN_REPORT", "00000000"),
            ev(3.1, "EV_KEY", "BTN_TOUCH", "UP"),
            ev(3.1, "EV_SYN", "SYN_REPORT", "00000000"),
            ev(4.0, "EV_KEY", "KEY_BACK", "DOWN"),
            ev(4.0, "EV_KEY", "KEY_BACK", "UP"),
            "lixo que não é evento".to_string(),
        ] {
            gs.extend(l.linha(&s));
        }
        assert_eq!(
            gs,
            vec![
                Gesto::Toque {
                    x: 200,
                    y: 300,
                    ms: 100
                },
                Gesto::Tecla("voltar".into())
            ]
        );
    }

    const TELA: &str = r#"<hierarchy rotation="0"><node index="0" text="" class="android.widget.FrameLayout" bounds="[0,0][1080,1920]"><node index="0" text="" resource-id="app:id/email" class="android.widget.EditText" clickable="true" focused="false" bounds="[100,400][980,500]" /><node index="1" text="" resource-id="app:id/senha" class="android.widget.EditText" password="true" clickable="true" bounds="[100,600][980,700]" /><node index="2" text="Entrar" resource-id="app:id/entrar" class="android.widget.Button" clickable="true" bounds="[400,1000][680,1100]" /><node index="3" text="Item" class="android.widget.TextView" bounds="[0,1200][540,1300]" /><node index="4" text="Item" class="android.widget.TextView" bounds="[540,1200][1080,1300]" /></node></hierarchy>"#;

    #[test]
    fn moldura_do_teclado() {
        let d = "Window #12 Window{abc u0 InputMethod}:\n    mFrame=[0,1150][1080,1920] last=[0,0][0,0]\n";
        assert_eq!(topo_da_moldura(d), Some(1150));
        assert_eq!(
            topo_da_moldura("frame=[0,0][1080,1920] frame=[0,1300][1080,1920]"),
            Some(1300)
        );
        assert_eq!(topo_da_moldura("nada"), None);
    }

    #[test]
    fn alvo_prefere_texto_unico_depois_id_depois_ponto() {
        let t = ler_tela(TELA);
        assert_eq!(alvo_no_ponto(&t, 540, 1050), Alvo::Texto("Entrar".into()));
        assert_eq!(alvo_no_ponto(&t, 500, 450), Alvo::Id("email".into()));
        // Dois "Item": o segundo não é achado pelo texto, nem tem id.
        assert_eq!(alvo_no_ponto(&t, 800, 1250), Alvo::Ponto(800, 1250));
        assert_eq!(alvo_no_ponto(&t, 200, 1250), Alvo::Texto("Item".into()));
        // Fora de tudo, só o contêiner sem texto: coordenadas.
        assert_eq!(alvo_no_ponto(&t, 50, 50), Alvo::Ponto(50, 50));
    }

    #[test]
    fn gravador_troca_toque_no_campo_por_digitar_e_ignora_teclado() {
        let antes = ler_tela(TELA);
        let mut g = Gravador::default();
        g.gesto(
            &Gesto::Toque {
                x: 500,
                y: 450,
                ms: 50,
            },
            &antes,
            false,
        );
        // Toques no teclado: nenhum passo.
        g.gesto(
            &Gesto::Toque {
                x: 300,
                y: 1700,
                ms: 50,
            },
            &antes,
            true,
        );
        let meio = ler_tela(&TELA.replace(
            r#"text="" resource-id="app:id/email""#,
            r#"text="ana@" resource-id="app:id/email""#,
        ));
        g.tela_mudou(&antes, &meio);
        let depois = ler_tela(&TELA.replace(
            r#"text="" resource-id="app:id/email""#,
            r#"text="ana@x.com" resource-id="app:id/email""#,
        ));
        g.tela_mudou(&meio, &depois);
        // Senha: toque no campo e pontinhos.
        g.gesto(
            &Gesto::Toque {
                x: 500,
                y: 650,
                ms: 50,
            },
            &depois,
            false,
        );
        let com_senha = ler_tela(
            &TELA
                .replace(
                    r#"text="" resource-id="app:id/email""#,
                    r#"text="ana@x.com" resource-id="app:id/email""#,
                )
                .replace(
                    r#"text="" resource-id="app:id/senha""#,
                    r#"text="••••" resource-id="app:id/senha""#,
                ),
        );
        g.tela_mudou(&depois, &com_senha);
        g.gesto(
            &Gesto::Toque {
                x: 540,
                y: 1050,
                ms: 50,
            },
            &com_senha,
            false,
        );
        g.gesto(&Gesto::Tecla("voltar".into()), &com_senha, false);
        let f = g.fluxo(Some("login gravado".into()), Some("com.exemplo.app".into()));
        assert_eq!(
            f.passos,
            vec![
                Passo::Abrir(None),
                Passo::Digitar {
                    texto: "ana@x.com".into(),
                    em: Some(Alvo::Id("email".into())),
                    limpar: false,
                    enter: false,
                },
                Passo::Digitar {
                    texto: SENHA.into(),
                    em: Some(Alvo::Id("senha".into())),
                    limpar: false,
                    enter: false,
                },
                Passo::Tocar(Alvo::Texto("Entrar".into())),
                Passo::Tecla("voltar".into()),
            ]
        );
        let y = f.para_yaml();
        assert!(
            y.contains("  - digitar: {em: {id: \"email\"}, texto: \"ana@x.com\"}"),
            "{y}"
        );
        let volta = Fluxo::de_yaml(&y).unwrap();
        assert_eq!(volta.passos, f.passos);
        assert_eq!(volta.nome, f.nome);
        assert_eq!(volta.app, f.app);
    }

    #[test]
    fn yaml_de_volta_igual_para_todos_os_passos() {
        let texto = r#"nome: "todos: \"os\" passos"
app: com.exemplo.app
passos:
  - abrir
  - abrir: "https://exemplo.com/a?b=1"
  - parar
  - limpar: com.outro
  - tocar: {x: 10, y: 20}
  - tocar: {elemento: 3}
  - digitar: "olá: mundo"
  - tecla: voltar
  - esperar: {texto: Bem-vindo, segundos: 15}
  - ver: Entrar
  - nao_ver: {id: erro, segundos: 0.5}
  - deslizar: baixo
  - deslizar_ate: {texto: Sair, direcao: cima, vezes: 5}
  - pausa: 250
  - captura: fim
  - ver_na_imagem: {texto: Pontos, segundos: 3}
  - parecido_com: {imagem: ref/tela.png, tolerancia: 0.05, regiao: {x: 0, y: 100, largura: 50, altura: 60}}
"#;
        let f = Fluxo::de_yaml(texto).unwrap();
        assert_eq!(f.passos.len(), 17);
        let y = f.para_yaml();
        let volta = Fluxo::de_yaml(&y).unwrap();
        assert_eq!(volta, f, "{y}");
    }
}
