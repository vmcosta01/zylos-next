//! Gestos do dedo viram mouse do PC (F95.2). Sem navegador: a tela repassa os dedos e o relógio.

use serde::Serialize;

/// Distância a partir da qual o dedo "andou", em pixels CSS.
const FOLGA: f64 = 9.0;
/// Menor intervalo entre dois `Mover`, em milissegundos.
const INTERVALO: f64 = 60.0;
const TOQUE: f64 = 350.0;
const TOQUE_DUPLO: f64 = 260.0;
const TOQUE_LONGO: f64 = 420.0;
const TOQUE_DE_DOIS: f64 = 280.0;
const PASSO_DA_ROLAGEM: f64 = 10.0;
/// Fração da área, junto à borda, em que a câmera passa a acompanhar o cursor.
const BORDA: f64 = 0.16;

/// Um dedo na tela, em pixels da área que mostra o PC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ponto {
    pub id: i32,
    pub x: f64,
    pub y: f64,
}

/// O que o PC recebe em `/celular/tela/acoes`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Evento {
    Mover { x: f64, y: f64 },
    Botao { botao: &'static str, apertado: bool },
    Rolar { passos: i32 },
    Texto { texto: String },
    Tecla { tecla: String, apertada: bool },
    Atalho { nome: &'static str },
}

/// A imagem fica centrada na área, vezes `zoom` (1 a 8), deslocada por `dx` e `dy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub zoom: f64,
    pub dx: f64,
    pub dy: f64,
}

#[derive(Clone, Copy)]
enum Fase {
    Solto,
    Um {
        inicio: Ponto,
        ultimo: Ponto,
        desde: f64,
        andou: bool,
        longo: bool,
    },
    Dois {
        a: Ponto,
        b: Ponto,
        desde: f64,
        percurso: f64,
    },
    Tres {
        y: f64,
        resto: f64,
    },
    /// O gesto acabou, mas ainda há dedo na tela: nada acontece até todos levantarem.
    Espera,
}

pub struct Gestos {
    pub modo_touchpad: bool,
    /// Sem permissão de mexer, um dedo desloca a imagem em vez do cursor.
    pub so_ver: bool,
    area: (f64, f64),
    imagem: (f64, f64),
    camera: Camera,
    cursor: (f64, f64),
    fase: Fase,
    apertado: Option<&'static str>,
    fim_do_toque: f64,
    ultimo_mover: f64,
    falta_mover: bool,
}

impl Gestos {
    pub fn novo() -> Self {
        Self {
            modo_touchpad: true,
            so_ver: false,
            area: (0.0, 0.0),
            imagem: (0.0, 0.0),
            camera: Camera {
                zoom: 1.0,
                dx: 0.0,
                dy: 0.0,
            },
            cursor: (0.5, 0.5),
            fase: Fase::Solto,
            apertado: None,
            fim_do_toque: f64::NEG_INFINITY,
            ultimo_mover: f64::NEG_INFINITY,
            falta_mover: false,
        }
    }

    pub fn tamanho(&mut self, area: (f64, f64), imagem: (f64, f64)) {
        self.area = area;
        self.imagem = imagem;
        self.limitar_camera();
    }

    /// Onde está o cursor, de 0 a 1 na tela do PC.
    pub fn cursor(&self) -> (f64, f64) {
        self.cursor
    }

    /// O PC contou onde está o cursor. Com o dedo na tela vale o dedo, que está adiantado.
    pub fn definir_cursor(&mut self, x: f64, y: f64) {
        if !matches!(self.fase, Fase::Um { .. }) {
            self.cursor = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
        }
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// `pontos` são todos os dedos na tela, já com o que acabou de descer.
    pub fn desceu(&mut self, pontos: &[Ponto], ms: f64) -> Vec<Evento> {
        let mut saida = Vec::new();
        self.soltar(&mut saida, ms);
        self.fase = match (self.fase, pontos) {
            (Fase::Solto, &[p]) => {
                if self.modo_touchpad && ms - self.fim_do_toque < TOQUE_DUPLO {
                    self.botao(&mut saida, "left", true, ms);
                }
                Fase::Um {
                    inicio: p,
                    ultimo: p,
                    desde: ms,
                    andou: false,
                    longo: false,
                }
            }
            (Fase::Solto | Fase::Um { .. }, &[a, b]) => Fase::Dois {
                a,
                b,
                desde: ms,
                percurso: 0.0,
            },
            (Fase::Solto | Fase::Um { .. } | Fase::Dois { .. }, &[a, b, c]) => Fase::Tres {
                y: (a.y + b.y + c.y) / 3.0,
                resto: 0.0,
            },
            _ => Fase::Espera,
        };
        saida
    }

    /// `pontos` são todos os dedos na tela, na posição nova.
    pub fn moveu(&mut self, pontos: &[Ponto], ms: f64) -> Vec<Evento> {
        let mut saida = Vec::new();
        let achar = |id: i32| pontos.iter().copied().find(|p| p.id == id);
        match self.fase {
            Fase::Um {
                inicio,
                ultimo,
                desde,
                andou,
                longo: false,
            } => {
                let Some(p) = achar(ultimo.id) else {
                    return saida;
                };
                if !andou && distancia(inicio, p) <= FOLGA {
                    return saida;
                }
                self.fase = Fase::Um {
                    inicio,
                    ultimo: p,
                    desde,
                    andou: true,
                    longo: false,
                };
                if self.so_ver {
                    self.camera.dx += p.x - ultimo.x;
                    self.camera.dy += p.y - ultimo.y;
                    self.limitar_camera();
                    return saida;
                }
                if self.modo_touchpad {
                    self.empurrar_cursor(ultimo, p);
                } else {
                    if !andou {
                        self.levar_cursor(inicio);
                        self.botao(&mut saida, "left", true, ms);
                    }
                    self.levar_cursor(p);
                }
                self.mover_se_der(&mut saida, ms);
            }
            Fase::Dois {
                a,
                b,
                desde,
                percurso,
            } => {
                let (Some(na), Some(nb)) = (achar(a.id), achar(b.id)) else {
                    return saida;
                };
                let percurso = percurso + distancia(a, na).max(distancia(b, nb));
                // O tremor de um toque de dois dedos não pode mexer no zoom.
                if percurso > FOLGA {
                    self.pinca((a, b), (na, nb));
                }
                self.fase = Fase::Dois {
                    a: na,
                    b: nb,
                    desde,
                    percurso,
                };
            }
            Fase::Tres { y, resto } if pontos.len() == 3 => {
                let agora = pontos.iter().map(|p| p.y).sum::<f64>() / 3.0;
                let total = resto + agora - y;
                let passos = (total / PASSO_DA_ROLAGEM).trunc();
                self.fase = Fase::Tres {
                    y: agora,
                    resto: total - passos * PASSO_DA_ROLAGEM,
                };
                if passos != 0.0 {
                    saida.push(Evento::Rolar {
                        passos: passos as i32,
                    });
                }
            }
            _ => {}
        }
        saida
    }

    /// `restantes` são os dedos que continuam na tela.
    pub fn subiu(&mut self, restantes: &[Ponto], ms: f64) -> Vec<Evento> {
        let mut saida = Vec::new();
        if !restantes.is_empty() {
            // Com dois dedos, o primeiro a levantar ainda pode ser metade de um toque.
            if !matches!(self.fase, Fase::Dois { .. }) {
                self.soltar(&mut saida, ms);
                self.fase = Fase::Espera;
            }
            return saida;
        }
        match std::mem::replace(&mut self.fase, Fase::Solto) {
            Fase::Um {
                inicio,
                desde,
                andou: false,
                longo: false,
                ..
            } => {
                if self.apertado.is_none() && ms - desde < TOQUE {
                    self.clicar(&mut saida, "left", inicio, ms);
                    self.fim_do_toque = ms;
                }
            }
            Fase::Dois {
                a,
                b,
                desde,
                percurso,
            } if ms - desde < TOQUE_DE_DOIS && percurso < 2.0 * FOLGA => {
                let meio = Ponto {
                    id: a.id,
                    x: (a.x + b.x) / 2.0,
                    y: (a.y + b.y) / 2.0,
                };
                self.clicar(&mut saida, "right", meio, ms);
            }
            _ => {}
        }
        self.soltar(&mut saida, ms);
        saida
    }

    /// Chamado pelo relógio: dá o toque longo e o `Mover` que esperava a vez.
    pub fn passou(&mut self, ms: f64) -> Vec<Evento> {
        let mut saida = Vec::new();
        if let Fase::Um {
            inicio,
            desde,
            andou: false,
            longo,
            ..
        } = &mut self.fase
        {
            if !*longo && self.apertado.is_none() && ms - *desde >= TOQUE_LONGO {
                *longo = true;
                let onde = *inicio;
                self.clicar(&mut saida, "right", onde, ms);
            }
        }
        if self.falta_mover {
            self.mover_se_der(&mut saida, ms);
        }
        saida
    }

    /// O sistema tomou o toque: solta o que estiver apertado.
    pub fn cancelou(&mut self) -> Vec<Evento> {
        let mut saida = Vec::new();
        self.fase = Fase::Solto;
        let ms = self.ultimo_mover;
        self.soltar(&mut saida, ms);
        saida
    }

    fn clicar(&mut self, saida: &mut Vec<Evento>, botao: &'static str, onde: Ponto, ms: f64) {
        if !self.modo_touchpad {
            self.levar_cursor(onde);
        }
        self.botao(saida, botao, true, ms);
        self.botao(saida, botao, false, ms);
    }

    fn soltar(&mut self, saida: &mut Vec<Evento>, ms: f64) {
        self.mover_ja(saida, ms);
        if let Some(botao) = self.apertado {
            self.botao(saida, botao, false, ms);
        }
    }

    fn botao(&mut self, saida: &mut Vec<Evento>, botao: &'static str, apertado: bool, ms: f64) {
        self.mover_ja(saida, ms);
        self.apertado = apertado.then_some(botao);
        saida.push(Evento::Botao { botao, apertado });
    }

    fn mover_se_der(&mut self, saida: &mut Vec<Evento>, ms: f64) {
        self.falta_mover = true;
        if ms - self.ultimo_mover >= INTERVALO {
            self.mover_ja(saida, ms);
        }
    }

    fn mover_ja(&mut self, saida: &mut Vec<Evento>, ms: f64) {
        if std::mem::take(&mut self.falta_mover) {
            self.ultimo_mover = ms;
            let (x, y) = self.cursor;
            saida.push(Evento::Mover { x, y });
        }
    }

    /// Modo direto: o cursor vai para debaixo do dedo.
    fn levar_cursor(&mut self, p: Ponto) {
        let (l, a) = self.tamanho_da_imagem();
        if l <= 0.0 || a <= 0.0 {
            return;
        }
        let (cx, cy) = self.centro();
        self.cursor = (
            ((p.x - cx) / l + 0.5).clamp(0.0, 1.0),
            ((p.y - cy) / a + 0.5).clamp(0.0, 1.0),
        );
        self.falta_mover = true;
    }

    /// Touchpad: o cursor anda o que o dedo andou, mais rápido quando o dedo corre.
    fn empurrar_cursor(&mut self, de: Ponto, para: Ponto) {
        let (l, a) = self.tamanho_da_imagem();
        if l <= 0.0 || a <= 0.0 {
            return;
        }
        let ganho = 1.0 + (distancia(de, para) * 0.11).min(2.2);
        self.cursor = (
            (self.cursor.0 + (para.x - de.x) * ganho / l).clamp(0.0, 1.0),
            (self.cursor.1 + (para.y - de.y) * ganho / a).clamp(0.0, 1.0),
        );
        let (cx, cy) = self.centro();
        self.camera.dx += falta_para_a_borda(cx + (self.cursor.0 - 0.5) * l, self.area.0);
        self.camera.dy += falta_para_a_borda(cy + (self.cursor.1 - 0.5) * a, self.area.1);
        self.limitar_camera();
    }

    /// Amplia e desloca, mantendo sob os dedos o ponto da imagem que estava lá.
    fn pinca(&mut self, antes: (Ponto, Ponto), agora: (Ponto, Ponto)) {
        let (l, a) = self.tamanho_da_imagem();
        let abertura = distancia(antes.0, antes.1);
        if l <= 0.0 || a <= 0.0 || abertura < 1.0 {
            return;
        }
        let meio = |(p, q): (Ponto, Ponto)| ((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
        let (de, para) = (meio(antes), meio(agora));
        let (cx, cy) = self.centro();
        let zoom = (self.camera.zoom * distancia(agora.0, agora.1) / abertura).clamp(1.0, 8.0);
        let fator = zoom / self.camera.zoom;
        self.camera = Camera {
            zoom,
            dx: para.0 - (de.0 - cx) * fator - self.area.0 / 2.0,
            dy: para.1 - (de.1 - cy) * fator - self.area.1 / 2.0,
        };
        self.limitar_camera();
    }

    fn tamanho_da_imagem(&self) -> (f64, f64) {
        let (l, a) = self.imagem;
        if l <= 0.0 || a <= 0.0 {
            return (0.0, 0.0);
        }
        let escala = (self.area.0 / l).min(self.area.1 / a) * self.camera.zoom;
        (l * escala, a * escala)
    }

    fn centro(&self) -> (f64, f64) {
        (
            self.area.0 / 2.0 + self.camera.dx,
            self.area.1 / 2.0 + self.camera.dy,
        )
    }

    fn limitar_camera(&mut self) {
        let (l, a) = self.tamanho_da_imagem();
        let (mx, my) = (
            ((l - self.area.0) / 2.0).max(0.0),
            ((a - self.area.1) / 2.0).max(0.0),
        );
        self.camera.dx = self.camera.dx.clamp(-mx, mx);
        self.camera.dy = self.camera.dy.clamp(-my, my);
    }
}

fn distancia(a: Ponto, b: Ponto) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Quanto a câmera anda para o cursor sair da faixa junto à borda.
fn falta_para_a_borda(posicao: f64, area: f64) -> f64 {
    let margem = area * BORDA;
    posicao.clamp(margem, (area - margem).max(margem)) - posicao
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(id: i32, x: f64, y: f64) -> Ponto {
        Ponto { id, x, y }
    }

    fn gestos(touchpad: bool) -> Gestos {
        let mut g = Gestos::novo();
        g.modo_touchpad = touchpad;
        g.tamanho((1000.0, 1000.0), (2000.0, 2000.0));
        g
    }

    fn botao(botao: &'static str, apertado: bool) -> Evento {
        Evento::Botao { botao, apertado }
    }

    fn clique(b: &'static str) -> Vec<Evento> {
        vec![botao(b, true), botao(b, false)]
    }

    fn perto(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn touchpad_so_anda_depois_da_folga_e_nao_perde_o_comeco() {
        let mut g = gestos(true);
        assert!(g.desceu(&[p(1, 100.0, 100.0)], 0.0).is_empty());
        assert!(g.moveu(&[p(1, 109.0, 100.0)], 10.0).is_empty());
        assert_eq!(g.cursor(), (0.5, 0.5));
        let ev = g.moveu(&[p(1, 110.0, 100.0)], 20.0);
        // 10 px com ganho 2,1 numa imagem de 1000 px.
        assert!(matches!(ev[..], [Evento::Mover { x, y }] if perto(x, 0.521) && perto(y, 0.5)));
        assert!(g.subiu(&[], 100.0).is_empty(), "andar não clica");
    }

    #[test]
    fn mover_espera_60_ms_e_o_ultimo_sai_ao_levantar() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 100.0, 100.0)], 0.0);
        g.moveu(&[p(1, 120.0, 100.0)], 10.0);
        assert!(g.moveu(&[p(1, 130.0, 100.0)], 30.0).is_empty());
        assert_eq!(g.passou(70.0).len(), 1);
        assert!(g.passou(140.0).is_empty());
        assert!(g.moveu(&[p(1, 140.0, 100.0)], 100.0).is_empty());
        let (x, y) = g.cursor();
        assert_eq!(g.subiu(&[], 110.0), vec![Evento::Mover { x, y }]);
    }

    #[test]
    fn cursor_fica_na_tela_e_a_camera_vai_atras() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 400.0, 500.0), p(2, 600.0, 500.0)], 0.0);
        g.moveu(&[p(1, 300.0, 500.0), p(2, 700.0, 500.0)], 10.0);
        g.subiu(&[], 500.0);
        assert_eq!(g.camera().zoom, 2.0);
        g.desceu(&[p(1, 100.0, 500.0)], 1000.0);
        g.moveu(&[p(1, 250.0, 500.0)], 1010.0);
        // 150 px com ganho 3,2 em 2000 px: 0,74, que passaria de 84% da área.
        assert!(perto(g.cursor().0, 0.74));
        assert!(perto(g.camera().dx, -140.0));
        g.moveu(&[p(1, 999.0, 500.0)], 1020.0);
        assert_eq!(g.cursor().0, 1.0);
        assert_eq!(g.camera().dx, -500.0);
    }

    #[test]
    fn modo_direto_clica_e_arrasta_debaixo_do_dedo() {
        let mut g = gestos(false);
        g.desceu(&[p(1, 250.0, 750.0)], 0.0);
        let mut esperado = vec![Evento::Mover { x: 0.25, y: 0.75 }];
        esperado.extend(clique("left"));
        assert_eq!(g.subiu(&[], 100.0), esperado);

        g.desceu(&[p(1, 250.0, 750.0)], 1000.0);
        assert_eq!(
            g.moveu(&[p(1, 500.0, 750.0)], 1010.0),
            vec![Evento::Mover { x: 0.25, y: 0.75 }, botao("left", true)]
        );
        assert_eq!(
            g.subiu(&[], 1020.0),
            vec![Evento::Mover { x: 0.5, y: 0.75 }, botao("left", false)]
        );
    }

    #[test]
    fn toque_clica_e_o_demorado_nao() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 100.0, 100.0)], 0.0);
        assert_eq!(g.subiu(&[], 349.0), clique("left"));
        g.desceu(&[p(1, 100.0, 100.0)], 1000.0);
        assert!(g.subiu(&[], 1350.0).is_empty());
    }

    #[test]
    fn segundo_toque_aperta_e_arrasta() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 100.0, 100.0)], 0.0);
        g.subiu(&[], 100.0);
        assert_eq!(
            g.desceu(&[p(2, 100.0, 100.0)], 300.0),
            vec![botao("left", true)]
        );
        assert!(
            g.passou(900.0).is_empty(),
            "arrasto parado não é toque longo"
        );
        assert_eq!(g.moveu(&[p(2, 200.0, 100.0)], 910.0).len(), 1);
        g.definir_cursor(0.1, 0.1);
        assert_ne!(g.cursor(), (0.1, 0.1));
        assert_eq!(g.subiu(&[], 920.0), vec![botao("left", false)]);
    }

    #[test]
    fn toque_longo_clica_com_o_direito_uma_vez() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 100.0, 100.0)], 0.0);
        assert!(g.passou(419.0).is_empty());
        assert_eq!(g.passou(420.0), clique("right"));
        assert!(g.passou(900.0).is_empty());
        assert!(g.subiu(&[], 950.0).is_empty());
    }

    #[test]
    fn pinca_mantem_o_ponto_sob_os_dedos_e_volta_a_zero() {
        let mut g = gestos(true);
        // O meio dos dedos está em x = 700; a imagem ali é 0,7.
        g.desceu(&[p(1, 600.0, 500.0), p(2, 800.0, 500.0)], 0.0);
        g.moveu(&[p(1, 500.0, 500.0), p(2, 900.0, 500.0)], 10.0);
        let c = *g.camera();
        assert_eq!(c.zoom, 2.0);
        assert!(perto(500.0 + c.dx + (0.7 - 0.5) * 2000.0, 700.0));
        g.moveu(&[p(1, 690.0, 500.0), p(2, 710.0, 500.0)], 20.0);
        assert_eq!(
            *g.camera(),
            Camera {
                zoom: 1.0,
                dx: 0.0,
                dy: 0.0
            }
        );
    }

    #[test]
    fn toque_de_dois_dedos_e_o_botao_direito() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 400.0, 500.0)], 0.0);
        g.desceu(&[p(1, 400.0, 500.0), p(2, 600.0, 500.0)], 20.0);
        g.moveu(&[p(1, 403.0, 500.0), p(2, 600.0, 500.0)], 40.0);
        assert_eq!(g.camera().zoom, 1.0, "tremor não amplia");
        assert!(g.subiu(&[p(2, 600.0, 500.0)], 100.0).is_empty());
        assert_eq!(g.subiu(&[], 120.0), clique("right"));
    }

    #[test]
    fn dedo_que_sobra_da_pinca_nao_move_o_cursor() {
        let mut g = gestos(true);
        g.desceu(&[p(1, 400.0, 500.0), p(2, 600.0, 500.0)], 0.0);
        g.moveu(&[p(1, 300.0, 500.0), p(2, 700.0, 500.0)], 20.0);
        g.subiu(&[p(2, 700.0, 500.0)], 30.0);
        assert!(g.moveu(&[p(2, 900.0, 500.0)], 100.0).is_empty());
        assert_eq!(g.cursor(), (0.5, 0.5));
        assert!(g.subiu(&[], 200.0).is_empty());
    }

    #[test]
    fn tres_dedos_rolam_e_guardam_o_resto() {
        let mut g = gestos(true);
        let em = |y: f64| [p(1, 300.0, y), p(2, 400.0, y), p(3, 500.0, y)];
        g.desceu(&em(100.0), 0.0);
        assert_eq!(g.moveu(&em(125.0), 10.0), vec![Evento::Rolar { passos: 2 }]);
        assert_eq!(g.moveu(&em(130.0), 20.0), vec![Evento::Rolar { passos: 1 }]);
        assert_eq!(
            g.moveu(&em(100.0), 30.0),
            vec![Evento::Rolar { passos: -3 }]
        );
    }

    #[test]
    fn segundo_dedo_e_cancelar_soltam_o_botao() {
        let mut g = gestos(false);
        g.desceu(&[p(1, 100.0, 100.0)], 0.0);
        g.moveu(&[p(1, 200.0, 100.0)], 10.0);
        let ev = g.desceu(&[p(1, 200.0, 100.0), p(2, 300.0, 100.0)], 20.0);
        assert_eq!(ev.last(), Some(&botao("left", false)));
        g.subiu(&[], 900.0);

        g.desceu(&[p(1, 100.0, 100.0)], 1000.0);
        g.moveu(&[p(1, 200.0, 100.0)], 1010.0);
        assert_eq!(g.cancelou().last(), Some(&botao("left", false)));
        assert!(g.cancelou().is_empty());
    }

    #[test]
    fn so_ver_desloca_a_imagem_e_nao_o_cursor() {
        let mut g = gestos(true);
        g.so_ver = true;
        g.desceu(&[p(1, 400.0, 500.0), p(2, 600.0, 500.0)], 0.0);
        g.moveu(&[p(1, 300.0, 500.0), p(2, 700.0, 500.0)], 10.0);
        g.subiu(&[], 500.0);
        g.desceu(&[p(1, 500.0, 500.0)], 1000.0);
        assert!(g.moveu(&[p(1, 550.0, 480.0)], 1010.0).is_empty());
        assert_eq!((g.camera().dx, g.camera().dy), (50.0, -20.0));
        assert_eq!(g.cursor(), (0.5, 0.5));
    }

    #[test]
    fn json_dos_eventos() {
        for (evento, json) in [
            (
                Evento::Mover { x: 0.5, y: 0.5 },
                r#"{"tipo":"mover","x":0.5,"y":0.5}"#,
            ),
            (
                botao("left", true),
                r#"{"tipo":"botao","botao":"left","apertado":true}"#,
            ),
            (
                Evento::Rolar { passos: -3 },
                r#"{"tipo":"rolar","passos":-3}"#,
            ),
        ] {
            assert_eq!(serde_json::to_string(&evento).unwrap(), json);
        }
    }
}
