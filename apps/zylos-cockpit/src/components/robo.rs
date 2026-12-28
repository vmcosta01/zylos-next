//! F49.20: o desenho do robô de cada bot.
//!
//! As 12 formas vêm do SuperBot (`web/app.js`, MIT, © 2026 David Ondrej; ver `NOTICE`): um
//! corpo de uma cor só e um visor escuro com dois olhos, num quadro de 48 por 48. Qual robô é
//! de qual bot quem diz é o gateway ([`zylos_contrato::robo`]).

use leptos::prelude::*;
use serde_json::Value;
use zylos_contrato::robo::Robo;

/// Evento da janela: o robô de algum bot mudou.
pub const EVENTO_TROCA: &str = "zylos-robos";

/// Uma forma: o corpo (que herda a cor do `<svg>`) e onde fica o visor.
struct Desenho {
    corpo: &'static str,
    /// Graus que o robô todo fica inclinado.
    giro: i32,
    /// Centro, largura e altura do visor.
    visor: (f32, f32, f32, f32),
}

/// Na mesma ordem de [`zylos_contrato::robo::FORMAS`].
const DESENHOS: [Desenho; 12] = [
    Desenho {
        corpo: r#"<rect x="22.7" y="6" width="2.6" height="5" rx="1.3"/><circle cx="24" cy="6" r="3"/><ellipse cx="16.5" cy="41" rx="5.5" ry="3"/><ellipse cx="31.5" cy="41" rx="5.5" ry="3"/><circle cx="24" cy="24" r="16.5"/>"#,
        giro: 0,
        visor: (24.0, 24.0, 23.0, 12.0),
    },
    Desenho {
        corpo: r#"<path d="M24 6c9 0 15 12 17 22 2 10-6 15-17 15S5 38 7 28C9 18 15 6 24 6z"/>"#,
        giro: 0,
        visor: (24.0, 27.0, 22.0, 12.0),
    },
    Desenho {
        corpo: r#"<rect x="24.7" y="6" width="2.6" height="8" rx="1.3"/><circle cx="26" cy="6" r="3"/><circle cx="15" cy="27" r="10"/><circle cx="26" cy="22" r="12"/><circle cx="35" cy="29" r="9"/><rect x="5" y="27" width="38" height="15" rx="7.5"/>"#,
        giro: 0,
        visor: (24.0, 30.0, 22.0, 11.0),
    },
    Desenho {
        corpo: r#"<rect x="18.7" y="4" width="2.6" height="7" rx="1.3"/><circle cx="20" cy="4" r="3"/><ellipse cx="24" cy="26" rx="20" ry="14" transform="rotate(-12 24 26)"/>"#,
        giro: 0,
        visor: (24.0, 26.0, 23.0, 12.0),
    },
    Desenho {
        corpo: r#"<path d="M24 9L41 38H7Z" stroke="currentColor" stroke-width="12" stroke-linejoin="round"/>"#,
        giro: 0,
        visor: (24.0, 30.0, 20.0, 11.0),
    },
    Desenho {
        corpo: r#"<rect x="22.7" y="7" width="2.6" height="6" rx="1.3"/><circle cx="24" cy="7" r="3"/><circle cx="15" cy="26" r="12"/><circle cx="33" cy="26" r="12"/><rect x="15" y="17" width="18" height="18" rx="0"/>"#,
        giro: 0,
        visor: (24.0, 25.0, 26.0, 12.0),
    },
    Desenho {
        corpo: r#"<path d="M9 16C13 8 30 4 38 11s7 22-3 29-26 5-29-7c-1-6 1-13 3-17z"/>"#,
        giro: 0,
        visor: (25.0, 25.0, 23.0, 12.0),
    },
    Desenho {
        corpo: r#"<rect x="22.7" y="5" width="2.6" height="6" rx="1.3"/><circle cx="24" cy="5" r="3"/><rect x="8" y="9" width="32" height="32" rx="12"/>"#,
        giro: 12,
        visor: (24.0, 25.0, 22.0, 12.0),
    },
    Desenho {
        corpo: r#"<ellipse cx="24" cy="25" rx="13.5" ry="19"/>"#,
        giro: 18,
        visor: (24.0, 22.0, 19.0, 11.0),
    },
    Desenho {
        corpo: r#"<path d="M24 7L40.5 18.5L34.5 40H13.5L7.5 18.5Z" stroke="currentColor" stroke-width="9" stroke-linejoin="round"/>"#,
        giro: 0,
        visor: (24.0, 26.0, 22.0, 12.0),
    },
    Desenho {
        corpo: r#"<path d="M24.0 2.9L25.4 3.3L26.6 4.4L27.6 5.9L28.5 7.4L29.2 8.6L30.1 9.3L31.2 9.4L32.6 9.1L34.3 8.6L36.1 8.3L37.7 8.4L38.9 9.1L39.6 10.3L39.7 11.9L39.4 13.7L38.9 15.4L38.6 16.8L38.7 17.9L39.4 18.8L40.6 19.5L42.1 20.4L43.6 21.4L44.7 22.6L45.1 24.0L44.7 25.4L43.6 26.6L42.1 27.6L40.6 28.5L39.4 29.2L38.7 30.1L38.6 31.2L38.9 32.6L39.4 34.3L39.7 36.1L39.6 37.7L38.9 38.9L37.7 39.6L36.1 39.7L34.3 39.4L32.6 38.9L31.2 38.6L30.1 38.7L29.2 39.4L28.5 40.6L27.6 42.1L26.6 43.6L25.4 44.7L24.0 45.1L22.6 44.7L21.4 43.6L20.4 42.1L19.5 40.6L18.8 39.4L17.9 38.7L16.8 38.6L15.4 38.9L13.7 39.4L11.9 39.7L10.3 39.6L9.1 38.9L8.4 37.7L8.3 36.1L8.6 34.3L9.1 32.6L9.4 31.2L9.3 30.1L8.6 29.2L7.4 28.5L5.9 27.6L4.4 26.6L3.3 25.4L2.9 24.0L3.3 22.6L4.4 21.4L5.9 20.4L7.4 19.5L8.6 18.8L9.3 17.9L9.4 16.8L9.1 15.4L8.6 13.7L8.3 11.9L8.4 10.3L9.1 9.1L10.3 8.4L11.9 8.3L13.7 8.6L15.4 9.1L16.8 9.4L17.9 9.3L18.8 8.6L19.5 7.4L20.4 5.9L21.4 4.4L22.6 3.3L24.0 2.9Z"/>"#,
        giro: 0,
        visor: (24.0, 24.0, 24.0, 12.0),
    },
    Desenho {
        corpo: r#"<path d="M24 42L7 25A9.5 9.5 0 0 1 24 13A9.5 9.5 0 0 1 41 25Z" stroke="currentColor" stroke-width="6" stroke-linejoin="round"/>"#,
        giro: 0,
        visor: (24.0, 25.0, 22.0, 11.0),
    },
];

fn desenho(robo: Robo) -> &'static Desenho {
    &DESENHOS[robo.indice_da_forma()]
}

/// Lê `{"forma": .., "cor": ..}` da API.
pub fn ler(v: &Value) -> Option<Robo> {
    Robo::novo(v["forma"].as_str()?, v["cor"].as_str()?)
}

/// Avisa a barra lateral e a conversa, mesmo a partir do módulo `extras` (outro wasm).
pub fn avisar_troca() {
    if let (Some(w), Ok(e)) = (web_sys::window(), web_sys::Event::new(EVENTO_TROCA)) {
        let _ = w.dispatch_event(&e);
    }
}

/// O giro e a cor do robô, para o `<g>` que segura o desenho.
fn grupo(robo: Robo) -> (String, String) {
    let giro = format!("rotate({} 24 24)", desenho(robo).giro);
    (giro, format!("color:{}", robo.cor().hex))
}

/// O corpo, o visor com `altura` e os olhos com o centro em `y_olhos`. Sai como texto, e não
/// como `view!`, porque pesa menos no módulo principal (limite de 1 MB).
fn figura(robo: Robo, altura: f32, y_olhos: f32, escala: f32) -> String {
    let Desenho { corpo, visor, .. } = desenho(robo);
    let (x, y, l, _) = *visor;
    let ret = |x: f32, y: f32, l: f32, a: f32, r: f32| {
        format!(r#"<rect x="{x}" y="{y}" width="{l}" height="{a}" rx="{r}""#)
    };
    let olho = |cx: f32| {
        let (l, a) = (3.0 * escala, 5.8 * escala);
        ret(cx - l / 2.0, y_olhos - a / 2.0, l, a, l / 2.0) + "/>"
    };
    let fundo = ret(x - l / 2.0, y - altura / 2.0, l, altura, altura / 2.0);
    let (esq, dir) = (olho(x - l * 0.22), olho(x + l * 0.22));
    format!(r##"{corpo}{fundo} fill="#141414"/><g class="robo-olhos">{esq}{dir}</g>"##)
}

/// O robô pequeno, só para enfeitar o nome do bot (o leitor de tela lê o nome ao lado).
#[component]
pub fn DesenhoDoRobo(robo: Robo, tamanho: u32) -> impl IntoView {
    let (_, y, _, a) = desenho(robo).visor;
    let (giro, cor) = grupo(robo);
    let dentro = figura(robo, a, y, a / 12.0);
    let svg = format!(
        r#"<svg viewBox="0 0 48 48" width="{tamanho}" height="{tamanho}" fill="currentColor"><g transform="{giro}">{dentro}</g></svg>"#
    );
    view! { <span class="robo" aria-hidden="true" style=cor inner_html=svg></span> }
}

/// O que o robô está fazendo na sala.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estado {
    /// Ouve a conversa.
    Ouvindo,
    /// Prepara a resposta.
    Pensando,
    /// A voz dele está tocando.
    Falando,
}

impl Estado {
    /// A fala vence o pensamento: ele pode pensar na próxima resposta enquanto fala.
    pub fn de(falando: bool, pensando: bool) -> Self {
        match (falando, pensando) {
            (true, _) => Self::Falando,
            (false, true) => Self::Pensando,
            (false, false) => Self::Ouvindo,
        }
    }

    /// O estado escrito embaixo do robô.
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Ouvindo => crate::t!("ouvindo", "listening"),
            Self::Pensando => crate::t!("pensando…", "thinking…"),
            Self::Falando => crate::t!("falando", "speaking"),
        }
    }

    /// Classe CSS que move os olhos e pinta a luz de estado.
    pub fn classe(self) -> &'static str {
        match self {
            Self::Ouvindo => "robo-ouvindo",
            Self::Pensando => "robo-pensando",
            Self::Falando => "robo-falando",
        }
    }
}

/// O robô grande da sala, com o visor mais alto para caber a boca. `boca` é o desenho dela
/// (ver `sala_rosto::boca`).
#[component]
pub fn RoboQueFala(robo: Robo, #[prop(into)] boca: Signal<String>) -> impl IntoView {
    let (x, y, _, a) = desenho(robo).visor;
    // `boca` desenha em volta do ponto (100, 97), com 40 de largura: aqui ela encolhe e desce
    // para baixo dos olhos.
    let lugar = format!(
        "translate({x} {}) scale(0.18) translate(-100 -97)",
        y + a * 0.17
    );
    let (giro, cor) = grupo(robo);
    let dentro = figura(robo, a * 1.45, y - a * 0.24, a / 14.0);
    view! {
        <g transform=giro fill="currentColor" style=cor>
            <g inner_html=dentro></g>
            <path d=move || boca.get() transform=lugar class="sala-rosto-boca"/>
        </g>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_o_robo_da_api() {
        let v = serde_json::json!({ "forma": "gota", "cor": "azul" });
        assert_eq!(ler(&v), Robo::novo("gota", "azul"));
        assert_eq!(ler(&Value::Null), None);
    }

    #[test]
    fn todo_corpo_usa_so_a_cor_do_robo() {
        for d in &DESENHOS {
            assert!(
                !d.corpo.contains('#') && !d.corpo.contains("fill"),
                "{}",
                d.corpo
            );
        }
    }

    #[test]
    fn falar_vence_pensar() {
        assert_eq!(Estado::de(true, true), Estado::Falando);
        assert_eq!(Estado::de(false, true), Estado::Pensando);
        assert_eq!(Estado::de(false, false), Estado::Ouvindo);
    }
}
