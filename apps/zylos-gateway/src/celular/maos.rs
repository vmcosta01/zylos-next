//! F95 95.2: as mãos do celular no PC. Valida, mexe e solta tudo quando a sessão acaba.
//! Contrato em `docs/f95-pc-no-celular/CONTRATOS.md`.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::remote_input::{atalho_bloqueado, botao_valido, tecla_permitida, InjetorEntrada};
use crate::sala_controle::{Tela, TOLERANCIA_PX};

/// Ação pedida pelo celular.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case", deny_unknown_fields)]
pub enum Acao {
    Mover { x: f64, y: f64 },
    Botao { botao: String, apertado: bool },
    Rolar { passos: i32 },
    Texto { texto: String },
    Tecla { tecla: String, apertada: bool },
    Atalho { nome: String },
}

/// Por que a ação não foi feita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Falha {
    Evento(&'static str),
    DonoMexeu,
    /// A sessão acabou enquanto o pedido esperava a vez.
    Encerrada,
    Injetor(String),
}

/// Atalhos fechados do contrato: nome -> teclas, na ordem de apertar.
fn teclas_do_atalho(nome: &str) -> Option<&'static [&'static str]> {
    Some(match nome {
        "copiar" => &["Control", "c"],
        "colar" => &["Control", "v"],
        "recortar" => &["Control", "x"],
        "desfazer" => &["Control", "z"],
        "salvar" => &["Control", "s"],
        "selecionar_tudo" => &["Control", "a"],
        "trocar_janela" => &["Alt", "Tab"],
        "inicio" => &["Meta"],
        _ => return None,
    })
}

/// As mãos do celular: valida, injeta e solta tudo quando a sessão acaba.
pub struct Maos {
    injetor: Arc<dyn InjetorEntrada>,
    tela: Arc<dyn Tela>,
    /// Botões apertados, na ordem em que foram apertados.
    botoes: Vec<String>,
    /// Teclas apertadas, na ordem em que foram apertadas.
    teclas: Vec<String>,
    /// Onde o mouse deveria estar se ninguém mexeu.
    esperada: Option<(i32, i32)>,
    /// Última chamada de `agir`, mesmo vazia.
    ultimo_agir: Option<Instant>,
    limite: crate::remote_input::LimiteDeTaxa,
    /// Ponto pulado pelo limite; vai antes do próximo botão ou rolagem, para não cair no lugar velho.
    pendente: Option<(f64, f64)>,
    encerrada: bool,
}

impl Maos {
    pub fn nova(injetor: Arc<dyn InjetorEntrada>, tela: Arc<dyn Tela>) -> Self {
        Self {
            injetor,
            tela,
            botoes: Vec::new(),
            teclas: Vec::new(),
            esperada: None,
            ultimo_agir: None,
            limite: crate::remote_input::LimiteDeTaxa::new(),
            pendente: None,
            encerrada: false,
        }
    }

    /// Valida todas as ações antes de mexer em qualquer coisa.
    fn validar(&self, acoes: &[Acao]) -> Result<(), Falha> {
        if acoes.len() > 32 {
            return Err(Falha::Evento("muitas ações"));
        }
        for acao in acoes {
            match acao {
                Acao::Mover { x, y } => {
                    if !x.is_finite()
                        || !y.is_finite()
                        || !(0.0..=1.0).contains(x)
                        || !(0.0..=1.0).contains(y)
                    {
                        return Err(Falha::Evento("coordenada fora de 0 a 1"));
                    }
                }
                Acao::Botao { botao, .. } => {
                    if !botao_valido(botao) {
                        return Err(Falha::Evento("botão inválido"));
                    }
                }
                Acao::Rolar { passos } => {
                    if !(-20..=20).contains(passos) {
                        return Err(Falha::Evento("passos fora de -20 a 20"));
                    }
                }
                Acao::Texto { texto } => {
                    if texto.is_empty()
                        || texto.chars().count() > 500
                        || texto.chars().any(char::is_control)
                    {
                        return Err(Falha::Evento("texto inválido"));
                    }
                }
                Acao::Tecla { tecla, .. } => {
                    if !tecla_permitida(tecla) {
                        return Err(Falha::Evento("tecla não permitida"));
                    }
                }
                Acao::Atalho { nome } => {
                    if teclas_do_atalho(nome).is_none() {
                        return Err(Falha::Evento("atalho desconhecido"));
                    }
                }
            }
        }
        Ok(())
    }

    /// Aplica as ações já validadas, na ordem.
    fn aplicar(&mut self, acoes: &[Acao]) -> Result<(), Falha> {
        for acao in acoes {
            match acao {
                Acao::Mover { x, y } => {
                    if self.limite.permite() {
                        self.mover(*x, *y)?;
                    } else {
                        self.pendente = Some((*x, *y));
                    }
                }
                Acao::Botao { botao, apertado } => {
                    self.limite.permite();
                    self.mover_pendente()?;
                    if *apertado {
                        if self.botoes.iter().any(|b| b == botao) {
                            continue;
                        }
                        self.injetor.botao(botao, true).map_err(Falha::Injetor)?;
                        self.botoes.push(botao.clone());
                    } else {
                        if !self.botoes.iter().any(|b| b == botao) {
                            continue;
                        }
                        self.injetor.botao(botao, false).map_err(Falha::Injetor)?;
                        self.botoes.retain(|b| b != botao);
                    }
                }
                Acao::Rolar { passos } => {
                    self.limite.permite();
                    self.mover_pendente()?;
                    self.injetor.rolar(*passos).map_err(Falha::Injetor)?;
                }
                Acao::Texto { texto } => {
                    self.limite.permite();
                    self.injetor.texto(texto).map_err(Falha::Injetor)?;
                }
                Acao::Tecla { tecla, apertada } => {
                    self.limite.permite();
                    if *apertada {
                        if self.teclas.iter().any(|t| t == tecla) {
                            continue;
                        }
                        if atalho_bloqueado(&self.teclas, tecla) {
                            return Err(Falha::Evento("atalho bloqueado"));
                        }
                        self.injetor.tecla(tecla, true).map_err(Falha::Injetor)?;
                        self.teclas.push(tecla.clone());
                    } else {
                        if !self.teclas.iter().any(|t| t == tecla) {
                            continue;
                        }
                        self.injetor.tecla(tecla, false).map_err(Falha::Injetor)?;
                        self.teclas.retain(|t| t != tecla);
                    }
                }
                Acao::Atalho { nome } => {
                    let teclas =
                        teclas_do_atalho(nome).ok_or(Falha::Evento("atalho desconhecido"))?;
                    // Junto do que já está apertado, viraria um atalho do sistema.
                    if teclas.iter().any(|t| atalho_bloqueado(&self.teclas, t)) {
                        return Err(Falha::Evento("atalho bloqueado"));
                    }
                    self.limite.permite();
                    let mut apertadas: Vec<&str> = Vec::new();
                    let mut erro: Option<Falha> = None;
                    for tecla in teclas {
                        if self.teclas.iter().any(|t| t == *tecla) {
                            continue;
                        }
                        if let Err(e) = self.injetor.tecla(tecla, true) {
                            erro = Some(Falha::Injetor(e));
                            break;
                        }
                        apertadas.push(tecla);
                    }
                    // Solta na ordem inversa, mesmo se uma tecla falhar.
                    for tecla in apertadas.iter().rev() {
                        let _ = self.injetor.tecla(tecla, false);
                    }
                    if let Some(e) = erro {
                        return Err(e);
                    }
                }
            }
        }
        Ok(())
    }

    fn mover_pendente(&mut self) -> Result<(), Falha> {
        match self.pendente {
            Some((x, y)) => self.mover(x, y),
            None => Ok(()),
        }
    }

    fn mover(&mut self, x: f64, y: f64) -> Result<(), Falha> {
        let (px, py) = self.ponto(x, y)?;
        self.injetor.mover(px, py).map_err(Falha::Injetor)?;
        self.pendente = None;
        // Lida de volta: as coordenadas do sistema diferem das da imagem com escala de tela.
        self.esperada = self.injetor.posicao();
        Ok(())
    }

    /// Converte a fração 0..=1 para o ponto da imagem capturada.
    fn ponto(&self, x: f64, y: f64) -> Result<(i32, i32), Falha> {
        let (largura, altura) = self.tela.tamanho().map_err(Falha::Injetor)?;
        let px = (x * f64::from(largura.saturating_sub(1))).round() as i32;
        let py = (y * f64::from(altura.saturating_sub(1))).round() as i32;
        Ok((px, py))
    }

    /// Faz as ações na ordem. Em qualquer falha, solta o que estiver apertado.
    pub fn agir(&mut self, acoes: &[Acao], agora: Instant) -> Result<(), Falha> {
        if self.encerrada {
            return Err(Falha::Encerrada);
        }
        self.ultimo_agir = Some(agora);
        self.validar(acoes)?;
        let feito = if self.dono_mexeu() {
            Err(Falha::DonoMexeu)
        } else {
            self.aplicar(acoes)
        };
        if feito.is_err() {
            self.soltar_tudo();
        }
        feito
    }

    /// Solta tudo e recusa o que vier depois.
    pub fn encerrar(&mut self) {
        self.encerrada = true;
        self.soltar_tudo();
    }

    pub fn soltar_tudo(&mut self) {
        for botao in std::mem::take(&mut self.botoes).into_iter().rev() {
            let _ = self.injetor.botao(&botao, false);
        }
        for tecla in std::mem::take(&mut self.teclas).into_iter().rev() {
            let _ = self.injetor.tecla(&tecla, false);
        }
    }

    /// O mouse andou sem ter sido a sessão.
    pub fn dono_mexeu(&self) -> bool {
        let (Some(esperada), Some(atual)) = (self.esperada, self.injetor.posicao()) else {
            return false;
        };
        (atual.0 - esperada.0).abs() > TOLERANCIA_PX || (atual.1 - esperada.1).abs() > TOLERANCIA_PX
    }

    /// Há algo apertado e o app não manda nada há 5 segundos.
    pub fn parada_demais(&self, agora: Instant) -> bool {
        if self.botoes.is_empty() && self.teclas.is_empty() {
            return false;
        }
        self.ultimo_agir
            .is_some_and(|t| agora.saturating_duration_since(t) >= Duration::from_secs(5))
    }
}

/// O Bloco de Notas novo e outros programas perdem letras que chegam todas juntas: repetem a
/// última no lugar das anteriores (defeito 330).
const ENTRE_LETRAS: Duration = Duration::from_millis(16);

/// Um pedido de cada vez: com a trava solta entre as letras, outro cairia no meio do texto.
static PEDIDO: Mutex<()> = Mutex::new(());

/// Faz as ações na ordem, com o texto letra por letra. A trava fica solta entre uma letra e
/// outra, para o Parar e o dono no mouse valerem no meio de um texto longo.
pub fn agir_sem_pressa(
    maos: &Mutex<Maos>,
    acoes: Vec<Acao>,
    agora: fn() -> Instant,
) -> Result<(), Falha> {
    let _vez = PEDIDO.lock().unwrap_or_else(|e| e.into_inner());
    let maos = || maos.lock().unwrap_or_else(|e| e.into_inner());
    maos().validar(&acoes)?;
    for acao in acoes {
        let Acao::Texto { texto } = acao else {
            maos().agir(&[acao], agora())?;
            continue;
        };
        for letra in texto.chars() {
            let letra = Acao::Texto {
                texto: letra.into(),
            };
            maos().agir(&[letra], agora())?;
            std::thread::sleep(ENTRE_LETRAS);
        }
    }
    Ok(())
}

impl Drop for Maos {
    fn drop(&mut self) {
        self.soltar_tudo();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct InjetorFalso {
        chamadas: Mutex<Vec<String>>,
        pos: Mutex<Option<(i32, i32)>>,
        falhar_tecla: Mutex<Option<String>>,
    }

    impl InjetorFalso {
        fn novo() -> Self {
            Self {
                chamadas: Mutex::new(Vec::new()),
                pos: Mutex::new(None),
                falhar_tecla: Mutex::new(None),
            }
        }
        fn anotar(&self, s: String) {
            if let Ok(mut c) = self.chamadas.lock() {
                c.push(s);
            }
        }
        fn chamadas(&self) -> Vec<String> {
            self.chamadas.lock().map(|c| c.clone()).unwrap_or_default()
        }
    }

    impl InjetorEntrada for InjetorFalso {
        fn clique(&self, x: i32, y: i32, botao: &str) -> Result<(), String> {
            self.anotar(format!("clique {x} {y} {botao}"));
            Ok(())
        }
        fn tecla(&self, tecla: &str, apertada: bool) -> Result<(), String> {
            self.anotar(format!("tecla {tecla} {apertada}"));
            if let Ok(f) = self.falhar_tecla.lock() {
                if f.as_deref() == Some(tecla) {
                    return Err("falhou".to_string());
                }
            }
            Ok(())
        }
        fn mover(&self, x: i32, y: i32) -> Result<(), String> {
            self.anotar(format!("mover {x} {y}"));
            if let Ok(mut p) = self.pos.lock() {
                *p = Some((x, y));
            }
            Ok(())
        }
        fn botao(&self, botao: &str, apertado: bool) -> Result<(), String> {
            self.anotar(format!("botao {botao} {apertado}"));
            Ok(())
        }
        fn rolar(&self, passos: i32) -> Result<(), String> {
            self.anotar(format!("rolar {passos}"));
            Ok(())
        }
        fn texto(&self, texto: &str) -> Result<(), String> {
            self.anotar(format!("texto {texto}"));
            Ok(())
        }
        fn posicao(&self) -> Option<(i32, i32)> {
            self.pos.lock().ok().and_then(|p| *p)
        }
    }

    struct TelaFalsa;
    impl Tela for TelaFalsa {
        fn tamanho(&self) -> Result<(u32, u32), String> {
            Ok((1920, 1080))
        }
    }

    fn maos() -> (Arc<InjetorFalso>, Maos) {
        let inj = Arc::new(InjetorFalso::novo());
        let m = Maos::nova(inj.clone() as Arc<dyn InjetorEntrada>, Arc::new(TelaFalsa));
        (inj, m)
    }

    #[test]
    fn ordem_e_pontos() {
        let (inj, mut m) = maos();
        let agora = Instant::now();
        let r = m.agir(
            &[
                Acao::Mover { x: 0.5, y: 0.5 },
                Acao::Botao {
                    botao: "left".into(),
                    apertado: true,
                },
                Acao::Rolar { passos: -3 },
                Acao::Texto {
                    texto: "ação".into(),
                },
                Acao::Tecla {
                    tecla: "Enter".into(),
                    apertada: true,
                },
                Acao::Tecla {
                    tecla: "Enter".into(),
                    apertada: false,
                },
                Acao::Botao {
                    botao: "left".into(),
                    apertado: false,
                },
            ],
            agora,
        );
        assert!(r.is_ok());
        assert_eq!(
            inj.chamadas(),
            vec![
                "mover 960 540".to_string(),
                "botao left true".to_string(),
                "rolar -3".to_string(),
                "texto ação".to_string(),
                "tecla Enter true".to_string(),
                "tecla Enter false".to_string(),
                "botao left false".to_string(),
            ]
        );
    }

    /// Defeito 330: as letras vão uma a uma, e parar no meio corta o resto.
    #[test]
    fn texto_vai_letra_por_letra_e_para_no_meio() {
        let (inj, m) = maos();
        let m = Mutex::new(m);
        let texto = |t: &str| Acao::Texto { texto: t.into() };
        let invalida = Acao::Rolar { passos: 99 };
        assert!(agir_sem_pressa(&m, vec![texto("a"), invalida], Instant::now).is_err());
        assert!(inj.chamadas().is_empty(), "valida tudo antes de digitar");
        assert!(agir_sem_pressa(&m, vec![texto("çã")], Instant::now).is_ok());
        assert_eq!(inj.chamadas(), ["texto ç", "texto ã"]);

        let longo = "x".repeat(500);
        let fim = std::thread::scope(|s| {
            let digitando = s.spawn(|| agir_sem_pressa(&m, vec![texto(&longo)], Instant::now));
            while inj.chamadas().len() < 5 {
                std::thread::yield_now();
            }
            m.lock().unwrap().encerrar();
            digitando.join().unwrap()
        });
        assert_eq!(fim, Err(Falha::Encerrada));
        assert!(inj.chamadas().len() < 400, "parou no meio");
    }

    #[test]
    fn invalida_no_fim_nao_faz_nada() {
        let (inj, mut m) = maos();
        let r = m.agir(
            &[
                Acao::Mover { x: 0.5, y: 0.5 },
                Acao::Tecla {
                    tecla: "F1".into(),
                    apertada: true,
                },
            ],
            Instant::now(),
        );
        assert!(matches!(r, Err(Falha::Evento(_))));
        assert!(inj.chamadas().is_empty());
    }

    #[test]
    fn soltar_tudo_e_drop_soltam_uma_vez() {
        let (inj, mut m) = maos();
        let _ = m.agir(
            &[
                Acao::Botao {
                    botao: "left".into(),
                    apertado: true,
                },
                Acao::Tecla {
                    tecla: "a".into(),
                    apertada: true,
                },
            ],
            Instant::now(),
        );
        m.soltar_tudo();
        m.soltar_tudo();
        assert_eq!(
            inj.chamadas(),
            vec![
                "botao left true".to_string(),
                "tecla a true".to_string(),
                "botao left false".to_string(),
                "tecla a false".to_string(),
            ]
        );
        drop(m);
        assert_eq!(inj.chamadas().len(), 4);
    }

    #[test]
    fn dono_mexeu_devolve_e_solta() {
        let (inj, mut m) = maos();
        let _ = m.agir(
            &[
                Acao::Mover { x: 0.5, y: 0.5 },
                Acao::Botao {
                    botao: "left".into(),
                    apertado: true,
                },
            ],
            Instant::now(),
        );
        if let Ok(mut p) = inj.pos.lock() {
            *p = Some((100, 100));
        }
        let r = m.agir(&[], Instant::now());
        assert!(matches!(r, Err(Falha::DonoMexeu)));
        assert!(inj.chamadas().contains(&"botao left false".to_string()));
    }

    #[test]
    fn clique_depois_do_limite_cai_no_ponto_certo() {
        let (inj, mut m) = maos();
        let mut acoes = vec![Acao::Mover { x: 0.0, y: 0.0 }; 31];
        assert!(m.agir(&acoes, Instant::now()).is_ok());
        assert!(m.agir(&acoes, Instant::now()).is_ok());
        acoes.truncate(1);
        acoes[0] = Acao::Mover { x: 1.0, y: 1.0 };
        acoes.push(Acao::Botao {
            botao: "left".into(),
            apertado: true,
        });
        assert!(m.agir(&acoes, Instant::now()).is_ok());
        let feitas = inj.chamadas();
        assert_eq!(
            feitas[feitas.len() - 2..],
            ["mover 1919 1079".to_string(), "botao left true".to_string()]
        );
    }

    #[test]
    fn rolagem_depois_do_limite_cai_no_ponto_certo() {
        let (inj, mut m) = maos();
        let cheias = vec![Acao::Mover { x: 0.0, y: 0.0 }; 31];
        assert!(m.agir(&cheias, Instant::now()).is_ok());
        assert!(m.agir(&cheias, Instant::now()).is_ok());
        let acoes = [Acao::Mover { x: 1.0, y: 1.0 }, Acao::Rolar { passos: 2 }];
        assert!(m.agir(&acoes, Instant::now()).is_ok());
        let feitas = inj.chamadas();
        assert_eq!(
            feitas[feitas.len() - 2..],
            ["mover 1919 1079".to_string(), "rolar 2".to_string()]
        );
    }

    #[test]
    fn encerrada_nao_aperta_mais_nada() {
        let (inj, mut m) = maos();
        m.encerrar();
        let r = m.agir(&[Acao::Texto { texto: "a".into() }], Instant::now());
        assert_eq!(r, Err(Falha::Encerrada));
        assert!(inj.chamadas().is_empty());
    }

    #[test]
    fn atalho_solta_mesmo_com_falha() {
        let (inj, mut m) = maos();
        if let Ok(mut f) = inj.falhar_tecla.lock() {
            *f = Some("v".to_string());
        }
        let r = m.agir(
            &[Acao::Atalho {
                nome: "colar".into(),
            }],
            Instant::now(),
        );
        assert!(matches!(r, Err(Falha::Injetor(_))));
        assert_eq!(
            inj.chamadas(),
            vec![
                "tecla Control true".to_string(),
                "tecla v true".to_string(),
                "tecla Control false".to_string(),
            ]
        );
    }

    #[test]
    fn alt_tab_tecla_a_tecla_recusado_e_trocar_janela_passa() {
        let (_, mut m) = maos();
        let r = m.agir(
            &[
                Acao::Tecla {
                    tecla: "Alt".into(),
                    apertada: true,
                },
                Acao::Tecla {
                    tecla: "Tab".into(),
                    apertada: true,
                },
            ],
            Instant::now(),
        );
        assert!(matches!(r, Err(Falha::Evento("atalho bloqueado"))));
        let r = m.agir(
            &[Acao::Atalho {
                nome: "trocar_janela".into(),
            }],
            Instant::now(),
        );
        assert!(r.is_ok());
    }

    #[test]
    fn texto_com_quebra_recusado() {
        let (_, mut m) = maos();
        let r = m.agir(
            &[Acao::Texto {
                texto: "a\nb".into(),
            }],
            Instant::now(),
        );
        assert!(matches!(r, Err(Falha::Evento(_))));
    }

    #[test]
    fn erro_do_injetor_nao_tem_texto() {
        struct InjetorErro;
        impl InjetorEntrada for InjetorErro {
            fn clique(&self, _x: i32, _y: i32, _b: &str) -> Result<(), String> {
                Ok(())
            }
            fn tecla(&self, _t: &str, _a: bool) -> Result<(), String> {
                Ok(())
            }
            fn texto(&self, _t: &str) -> Result<(), String> {
                Err("falhou".to_string())
            }
        }
        let m = Maos::nova(Arc::new(InjetorErro), Arc::new(TelaFalsa));
        let mut m = m;
        let r = m.agir(
            &[Acao::Texto {
                texto: "segredo".into(),
            }],
            Instant::now(),
        );
        match r {
            Err(Falha::Injetor(e)) => assert!(!e.contains("segredo")),
            _ => panic!("esperava erro do injetor"),
        }
    }
}
