//! Preencher e clicar: a ordem em que as coisas acontecem. Nada é feito sem estar anotado antes,
//! um clique incerto não se repete, e o que a pessoa aceitou só vale para a tela que ela viu.

use zylos_extensao_nucleo::acao::{
    conferir_passo, Arquivo, Controle, Desfecho, Passo, Proposta, Tela,
};

/// O que a extensão viu na aba. Os selos levam na frente o número do quadro: `0.` é o topo.
#[derive(Clone, Debug, PartialEq)]
pub struct Vista {
    pub tela: Tela,
    pub quadros: Vec<QuadroVisto>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuadroVisto {
    pub documento: String,
    pub impressao: String,
}

impl Vista {
    /// Junta a tela de cada quadro numa só. O endereço e o título são do topo.
    pub fn juntar(telas: Vec<(String, Tela)>) -> Option<Self> {
        let (_, topo) = telas.first()?;
        let mut tela = Tela {
            impressao: String::new(),
            marca: String::new(),
            controles: Vec::new(),
            texto: String::new(),
            retirados: 0,
            cortada: false,
            ..topo.clone()
        };
        let mut quadros = Vec::new();
        for (indice, (documento, parte)) in telas.into_iter().enumerate() {
            if indice > 0 {
                tela.impressao.push('|');
                tela.marca.push('|');
            }
            tela.impressao.push_str(&parte.impressao);
            tela.marca.push_str(&parte.marca);
            tela.texto.push_str(&parte.texto);
            tela.texto.push('\n');
            tela.retirados += parte.retirados;
            tela.cortada |= parte.cortada;
            quadros.push(QuadroVisto {
                documento,
                impressao: parte.impressao,
            });
            tela.controles
                .extend(parte.controles.into_iter().map(|c| Controle {
                    selo: format!("{indice}.{}", c.selo),
                    ..c
                }));
        }
        Some(Self { tela, quadros })
    }

    pub fn controle(&self, selo: &str) -> Option<&Controle> {
        self.tela.controles.iter().find(|c| c.selo == selo)
    }

    /// O nome que a pessoa vê no controle do passo.
    pub fn nome(&self, passo: &Passo) -> String {
        self.controle(passo.selo())
            .map(|c| c.rotulo.clone())
            .unwrap_or_default()
    }

    /// A página reagiu entre as duas olhadas?
    fn reagiu(&self, depois: &Self) -> bool {
        let (antes, depois) = (&self.tela, &depois.tela);
        antes.url != depois.url
            || antes.impressao != depois.impressao
            || antes.marca != depois.marca
    }

    /// O que se vê na página, sem o valor dos campos. Sem os algarismos, um relógio não conta como
    /// reação.
    fn a_vista(&self) -> (String, String, String) {
        let texto = self.tela.texto.chars();
        (
            self.tela.url.clone(),
            self.tela.impressao.clone(),
            texto.filter(|c| !c.is_ascii_digit()).collect(),
        )
    }

    /// O nome do arquivo está escrito na página?
    fn mostra(&self, nome: &str) -> bool {
        let grupos = self.tela.controles.iter().map(|c| &c.grupo);
        std::iter::once(&self.tela.texto)
            .chain(grupos)
            .any(|texto| texto.contains(nome))
    }

    /// Em que quadro está o controle, e o selo dele lá dentro.
    pub fn onde<'a>(&'a self, selo: &'a str) -> Option<(&'a QuadroVisto, &'a str)> {
        let (numero, resto) = selo.split_once('.')?;
        let indice: usize = numero.parse().ok()?;
        let quadro = self.quadros.get(indice)?;
        Some((quadro, resto))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Feito {
    pub passo: Passo,
    pub controle: String,
    pub desfecho: Desfecho,
}

impl Feito {
    /// Frase para o modelo e para a pessoa: `Nome: preenchido`, `Nome: não feito (motivo)`, `Enviar: incerto (motivo)`. Nunca traz o valor.
    pub fn frase(&self) -> String {
        match &self.desfecho {
            Desfecho::Feito { .. } => {
                let feito = match self.passo {
                    Passo::Preencher { .. } => "preenchido",
                    Passo::Escolher { .. } => "escolhido",
                    Passo::Marcar { marcado: true, .. } => "marcado",
                    Passo::Marcar { .. } => "desmarcado",
                    Passo::Anexar { .. } => "anexado",
                    Passo::Clicar { .. } => "clicado",
                    Passo::Baixar { .. } => "baixado",
                };
                format!("{}: {feito}", self.controle)
            }
            Desfecho::NaoFeito { motivo } => format!("{}: não feito ({})", self.controle, motivo),
            Desfecho::Incerto { motivo } => format!("{}: incerto ({})", self.controle, motivo),
        }
    }
}

pub trait Maos {
    async fn olhar(&self) -> Result<Vista, String>;
    async fn propor(&self, vista: &Vista, antes: &[Feito]) -> Result<Proposta, String>;
    /// Grava antes de agir (`desfecho` = None) e depois. Depois do "Parar", o de antes falha.
    async fn registrar(
        &self,
        vista: &Vista,
        passo: &Passo,
        sim: bool,
        desfecho: Option<&Desfecho>,
    ) -> Result<(), String>;
    /// `vista` é a tela relida logo antes do clique.
    async fn gastar_sim(&self, sim: &str, vista: &Vista) -> Result<(), String>;
    async fn agir(&self, vista: &Vista, passo: &Passo) -> Result<Desfecho, String>;
    async fn esperar(&self, ms: u32);
    /// Até quantos ms a página tem para mostrar o arquivo anexado. Depois do "Parar", zero.
    fn paciencia(&self) -> f64;
    /// Relógio em ms.
    fn agora(&self) -> f64;
}

/// O que a pessoa vai conferir. Vale para a tela em que nasceu.
#[derive(Clone, Debug, PartialEq)]
pub struct Cartao {
    pub vista: Vista,
    pub passos: Vec<Passo>,
    pub resumo: Vec<String>,
    pub sim: Option<String>,
    /// Motivo do sim; `None` = clique livre.
    pub motivo: Option<String>,
    pub nasceu: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Rodada {
    Fim(String),
    Preencher(Cartao),
    Clicar(Cartao),
}

/// Olha a tela e pede a próxima proposta a quem conduz: o modelo ou uma rota do zylos.
pub async fn proxima(maos: &impl Maos, antes: &[Feito]) -> Result<Rodada, String> {
    let vista = maos.olhar().await?;
    let proposta = maos.propor(&vista, antes).await?;
    for passo in &proposta.passos {
        conferir_passo(&vista.tela, passo)?;
    }
    let clique = proposta
        .passos
        .iter()
        .find(|p| matches!(p, Passo::Clicar { .. }));
    let motivo = match clique {
        Some(_) if proposta.passos.len() > 1 => {
            return Err("um clique tem de vir sozinho".to_string());
        }
        Some(passo) => vista
            .controle(passo.selo())
            .and_then(|c| c.pede_sim.clone())
            .or_else(|| {
                proposta
                    .sim
                    .is_some()
                    .then(|| "o zylos pede o seu sim".to_string())
            }),
        None => Some("preencher".to_string()),
    };
    let clica = clique.is_some();
    if proposta.passos.is_empty() {
        let mut fim = proposta.fim.unwrap_or_else(|| "Pronto.".to_string());
        for linha in &proposta.resumo {
            fim.push('\n');
            fim.push_str(linha);
        }
        return Ok(Rodada::Fim(fim));
    }
    let cartao = Cartao {
        vista,
        passos: proposta.passos,
        resumo: proposta.resumo,
        sim: proposta.sim,
        motivo,
        nasceu: maos.agora(),
    };
    Ok(if clica {
        Rodada::Clicar(cartao)
    } else {
        Rodada::Preencher(cartao)
    })
}

impl Cartao {
    pub fn aceitar(&self, verdadeiro: bool, agora: f64) -> Result<(), String> {
        if !verdadeiro {
            return Err("só vale o clique de verdade".to_string());
        }
        if agora < self.nasceu {
            return Err("o relógio andou para trás".to_string());
        }
        let decorrido = agora - self.nasceu;
        if decorrido < 400.0 {
            return Err("rápido demais; confira e clique de novo".to_string());
        }
        if decorrido >= 600_000.0 {
            return Err("este pedido venceu; clique em Não e peça de novo".to_string());
        }
        Ok(())
    }
}

/// Faz os passos que a pessoa deixou marcados, em ordem. Sem conseguir anotar, para.
pub async fn preencher(
    maos: &impl Maos,
    cartao: &Cartao,
    marcados: &[bool],
) -> Result<Vec<Feito>, String> {
    let mut feitos = Vec::new();
    let aceitos = cartao.passos.iter().zip(marcados).filter(|(_, m)| **m);
    for (passo, _) in aceitos {
        let controle = cartao.vista.nome(passo);
        if let Err(motivo) = maos.registrar(&cartao.vista, passo, true, None).await {
            if feitos.is_empty() {
                return Err(motivo);
            }
            // O que já foi feito não pode sumir da lista.
            break;
        }
        let arquivos = match passo {
            Passo::Anexar { arquivos, .. } => arquivos.as_slice(),
            _ => &[],
        };
        let antes = if arquivos.is_empty() {
            None
        } else {
            maos.olhar().await.ok()
        };
        let desfecho = maos
            .agir(&cartao.vista, passo)
            .await
            .unwrap_or_else(|motivo| Desfecho::Incerto { motivo });
        if let (Some(antes), Desfecho::Feito { .. }) = (antes, &desfecho) {
            assentar(maos, &antes, arquivos).await;
        }
        let anotado = maos
            .registrar(&cartao.vista, passo, true, Some(&desfecho))
            .await;
        let parar = anotado.is_err() || matches!(desfecho, Desfecho::Incerto { .. });
        feitos.push(Feito {
            passo: passo.clone(),
            controle,
            desfecho,
        });
        if parar {
            break;
        }
    }
    Ok(feitos)
}

/// Faz o clique do cartão, uma vez só. `com_sim` diz se a pessoa aceitou o cartão.
pub async fn clicar(maos: &impl Maos, cartao: &Cartao, com_sim: bool) -> Result<Feito, String> {
    if cartao.motivo.is_some() && !com_sim {
        return Err("este clique pede o sim".to_string());
    }
    let passo = cartao.passos.first().ok_or("cartão sem passo")?;
    let controle = cartao.vista.nome(passo);
    let feito = |desfecho| Feito {
        passo: passo.clone(),
        controle: controle.clone(),
        desfecho,
    };
    let vista = maos.olhar().await?;
    if vista.tela.url != cartao.vista.tela.url
        || vista.tela.impressao != cartao.vista.tela.impressao
    {
        return Ok(feito(nao("a página mudou depois do pedido; olhe de novo")));
    }
    maos.registrar(&cartao.vista, passo, com_sim, None).await?;
    let gasto = match &cartao.sim {
        Some(sim) => maos.gastar_sim(sim, &vista).await,
        None => Ok(()),
    };
    let desfecho = match gasto {
        Err(motivo) => Desfecho::NaoFeito { motivo },
        Ok(()) => match maos.agir(&vista, passo).await {
            Ok(Desfecho::NaoFeito { motivo }) => Desfecho::NaoFeito { motivo },
            // Com erro também: a página pode ter ido embora no meio do clique.
            _ => efeito(maos, &vista).await,
        },
    };
    // O clique já aconteceu. Se a anotação falhar, a do passo seguinte falha antes de agir.
    let _ = maos
        .registrar(&cartao.vista, passo, com_sim, Some(&desfecho))
        .await;
    Ok(feito(desfecho))
}

/// Espera a página mostrar o nome de cada arquivo anexado e ficar parada por um segundo. Há página
/// que recebe um arquivo de cada vez.
async fn assentar(maos: &impl Maos, antes: &Vista, arquivos: &[Arquivo]) {
    let comeco = maos.agora();
    let mut ultima = antes.a_vista();
    let (mut reagiu, mut mostrou, mut iguais) = (false, false, 0);
    while maos.agora() - comeco < maos.paciencia() && !(reagiu && mostrou && iguais >= 2) {
        maos.esperar(500).await;
        let Ok(vista) = maos.olhar().await else {
            iguais = 0;
            continue;
        };
        mostrou = arquivos.iter().all(|a| vista.mostra(&a.nome));
        let agora = vista.a_vista();
        if agora == ultima {
            iguais += 1;
        } else {
            (reagiu, iguais) = (true, 0);
            ultima = agora;
        }
    }
}

/// Olha até duas vezes se a página reagiu ao clique.
async fn efeito(maos: &impl Maos, antes: &Vista) -> Desfecho {
    let mut viu = false;
    for espera in [800, 2000] {
        maos.esperar(espera).await;
        if let Ok(depois) = maos.olhar().await {
            viu = true;
            if antes.reagiu(&depois) {
                return Desfecho::Feito {
                    lido: "a página reagiu".to_string(),
                };
            }
        }
    }
    let motivo = if viu {
        "não vi efeito; confira antes de repetir"
    } else {
        "a página saiu do lugar; confira"
    };
    Desfecho::Incerto {
        motivo: motivo.to_string(),
    }
}

fn nao(motivo: &str) -> Desfecho {
    Desfecho::NaoFeito {
        motivo: motivo.to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use futures::executor::block_on;
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    use zylos_extensao_nucleo::acao::{montar_tela, TipoControle};

    fn controle(selo: &str, tipo: TipoControle, rotulo: &str) -> Controle {
        Controle {
            selo: selo.to_string(),
            tipo,
            rotulo: rotulo.to_string(),
            nome: String::new(),
            grupo: String::new(),
            valor: String::new(),
            opcoes: Vec::new(),
            marcado: false,
            destino: String::new(),
            maximo: None,
            travado: false,
            pede_sim: None,
        }
    }

    fn tela(url: &str, impressao: &str, marca: &str, controles: Vec<Controle>) -> Tela {
        let mut tela = montar_tela(url, "Título", "", &[], false).0;
        tela.impressao = impressao.to_string();
        tela.marca = marca.to_string();
        tela.controles = controles;
        tela
    }

    fn vista(url: &str, impressao: &str, marca: &str, controles: Vec<Controle>) -> Vista {
        Vista {
            tela: tela(url, impressao, marca, controles),
            quadros: vec![QuadroVisto {
                documento: "doc".to_string(),
                impressao: impressao.to_string(),
            }],
        }
    }

    #[derive(Clone)]
    struct Falso {
        estado: Rc<RefCell<Estado>>,
    }

    struct Estado {
        chamadas: Vec<String>,
        olhares: VecDeque<Result<Vista, String>>,
        propostas: VecDeque<Result<Proposta, String>>,
        registros: VecDeque<Result<(), String>>,
        gastos: VecDeque<Result<(), String>>,
        agir: VecDeque<Result<Desfecho, String>>,
        agora: f64,
    }

    impl Falso {
        fn novo() -> Self {
            Self {
                estado: Rc::new(RefCell::new(Estado {
                    chamadas: Vec::new(),
                    olhares: VecDeque::new(),
                    propostas: VecDeque::new(),
                    registros: VecDeque::new(),
                    gastos: VecDeque::new(),
                    agir: VecDeque::new(),
                    agora: 1000.0,
                })),
            }
        }
    }

    impl Maos for Falso {
        async fn olhar(&self) -> Result<Vista, String> {
            let mut estado = self.estado.borrow_mut();
            estado.chamadas.push("olhar".to_string());
            estado
                .olhares
                .pop_front()
                .unwrap_or_else(|| Err("sem olhada".to_string()))
        }

        async fn propor(&self, _vista: &Vista, _antes: &[Feito]) -> Result<Proposta, String> {
            let mut estado = self.estado.borrow_mut();
            estado.chamadas.push("propor".to_string());
            estado
                .propostas
                .pop_front()
                .unwrap_or_else(|| Err("sem proposta".to_string()))
        }

        async fn registrar(
            &self,
            vista: &Vista,
            passo: &Passo,
            sim: bool,
            desfecho: Option<&Desfecho>,
        ) -> Result<(), String> {
            let controle = vista.nome(passo);
            let mut estado = self.estado.borrow_mut();
            let rotulo = match desfecho {
                None => "antes".to_string(),
                Some(Desfecho::Feito { .. }) => "feito".to_string(),
                Some(Desfecho::NaoFeito { .. }) => "nao".to_string(),
                Some(Desfecho::Incerto { .. }) => "incerto".to_string(),
            };
            estado.chamadas.push(format!(
                "registrar:{}:{}:{}:{}",
                controle,
                passo.selo(),
                sim,
                rotulo
            ));
            estado.registros.pop_front().unwrap_or(Ok(()))
        }

        async fn gastar_sim(&self, sim: &str, _vista: &Vista) -> Result<(), String> {
            let mut estado = self.estado.borrow_mut();
            estado.chamadas.push(format!("gastar_sim:{sim}"));
            estado.gastos.pop_front().unwrap_or(Ok(()))
        }

        async fn agir(&self, _vista: &Vista, passo: &Passo) -> Result<Desfecho, String> {
            let mut estado = self.estado.borrow_mut();
            estado.chamadas.push(format!("agir:{}", passo.selo()));
            estado
                .agir
                .pop_front()
                .unwrap_or_else(|| Err("sem agir".to_string()))
        }

        async fn esperar(&self, ms: u32) {
            let mut estado = self.estado.borrow_mut();
            estado.chamadas.push(format!("esperar:{ms}"));
            estado.agora += f64::from(ms);
        }

        fn paciencia(&self) -> f64 {
            4000.0
        }

        fn agora(&self) -> f64 {
            self.estado.borrow().agora
        }
    }

    fn os_dois() -> Vec<Controle> {
        vec![
            controle("0.1", TipoControle::Botao, "Enviar"),
            controle("0.2", TipoControle::Botao, "Ver"),
        ]
    }

    fn chamadas(falso: &Falso) -> Vec<String> {
        falso.estado.borrow().chamadas.clone()
    }

    fn cartao_preenche() -> Cartao {
        let controles = vec![
            controle("0.1", TipoControle::Texto, "Nome"),
            controle("0.2", TipoControle::Texto, "Email"),
        ];
        Cartao {
            vista: vista("https://exemplo.test/", "imp", "marca", controles),
            passos: vec![
                Passo::Preencher {
                    selo: "0.1".to_string(),
                    valor: "Ana".to_string(),
                },
                Passo::Preencher {
                    selo: "0.2".to_string(),
                    valor: "ana@exemplo.test".to_string(),
                },
            ],
            resumo: Vec::new(),
            sim: None,
            motivo: Some("preencher".to_string()),
            nasceu: 1000.0,
        }
    }

    fn cartao_clique() -> Cartao {
        let controles = vec![controle("0.1", TipoControle::Botao, "Enviar")];
        Cartao {
            vista: vista("https://exemplo.test/", "imp", "marca", controles),
            passos: vec![Passo::Clicar {
                selo: "0.1".to_string(),
            }],
            resumo: Vec::new(),
            sim: Some("sim-1".to_string()),
            motivo: Some("enviar".to_string()),
            nasceu: 1000.0,
        }
    }

    #[test]
    fn link_comum_vira_clique_sem_cartao() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().propostas.push_back(Ok(Proposta {
            passos: vec![Passo::Clicar {
                selo: "0.1".to_string(),
            }],
            resumo: Vec::new(),
            sim: None,
            fim: None,
        }));
        let rodada = block_on(proxima(&falso, &[]));
        assert!(matches!(
            rodada,
            Ok(Rodada::Clicar(Cartao { motivo: None, .. }))
        ));
        assert_eq!(
            chamadas(&falso),
            vec!["olhar".to_string(), "propor".to_string()]
        );
    }

    #[test]
    fn sem_registro_nao_age() {
        let falso = Falso::novo();
        falso
            .estado
            .borrow_mut()
            .registros
            .push_back(Err("falhou".to_string()));
        let cartao = cartao_preenche();
        let resultado = block_on(preencher(&falso, &cartao, &[true, true]));
        assert_eq!(resultado, Err("falhou".to_string()));
        assert_eq!(
            chamadas(&falso),
            vec!["registrar:Nome:0.1:true:antes".to_string()]
        );
    }

    #[test]
    fn clique_sem_sim_nao_age() {
        let falso = Falso::novo();
        let cartao = cartao_clique();
        let resultado = block_on(clicar(&falso, &cartao, false));
        assert_eq!(resultado, Err("este clique pede o sim".to_string()));
        assert!(chamadas(&falso).is_empty());
    }

    #[test]
    fn tela_mudada_nao_age() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "outra",
            "marca",
            os_dois(),
        )));
        let cartao = cartao_clique();
        let resultado = block_on(clicar(&falso, &cartao, true));
        match resultado {
            Ok(feito) => assert_eq!(
                feito.desfecho,
                Desfecho::NaoFeito {
                    motivo: "a página mudou depois do pedido; olhe de novo".to_string()
                }
            ),
            Err(erro) => panic!("esperava Ok, veio {erro}"),
        }
        assert_eq!(chamadas(&falso), vec!["olhar".to_string()]);
    }

    #[test]
    fn sim_gasto_antes_do_clique_e_falha_do_gasto_nao_clica() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso
            .estado
            .borrow_mut()
            .gastos
            .push_back(Err("sem sim".to_string()));
        let cartao = cartao_clique();
        let resultado = block_on(clicar(&falso, &cartao, true));
        match resultado {
            Ok(feito) => assert_eq!(
                feito.desfecho,
                Desfecho::NaoFeito {
                    motivo: "sem sim".to_string()
                }
            ),
            Err(erro) => panic!("esperava Ok, veio {erro}"),
        }
        assert_eq!(
            chamadas(&falso),
            vec![
                "olhar".to_string(),
                "registrar:Enviar:0.1:true:antes".to_string(),
                "gastar_sim:sim-1".to_string(),
                "registrar:Enviar:0.1:true:nao".to_string(),
            ]
        );
    }

    #[test]
    fn efeito_na_segunda_olhada() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "nova",
            "nova",
            os_dois(),
        )));
        falso
            .estado
            .borrow_mut()
            .agir
            .push_back(Ok(Desfecho::Feito {
                lido: String::new(),
            }));
        let cartao = cartao_clique();
        let resultado = block_on(clicar(&falso, &cartao, true));
        match resultado {
            Ok(feito) => assert_eq!(
                feito.desfecho,
                Desfecho::Feito {
                    lido: "a página reagiu".to_string()
                }
            ),
            Err(erro) => panic!("esperava Ok, veio {erro}"),
        }
        assert_eq!(
            chamadas(&falso),
            vec![
                "olhar".to_string(),
                "registrar:Enviar:0.1:true:antes".to_string(),
                "gastar_sim:sim-1".to_string(),
                "agir:0.1".to_string(),
                "esperar:800".to_string(),
                "olhar".to_string(),
                "esperar:2000".to_string(),
                "olhar".to_string(),
                "registrar:Enviar:0.1:true:feito".to_string(),
            ]
        );
    }

    fn arquivo(nome: &str) -> Arquivo {
        Arquivo {
            nome: nome.to_string(),
            tipo: "application/pdf".to_string(),
            sha256: String::new(),
            rota: String::new(),
        }
    }

    #[test]
    fn depois_de_anexar_espera_a_pagina_mostrar_e_parar() {
        let com_texto = |texto: &str| {
            let mut vista = cartao_preenche().vista;
            vista.tela.texto = texto.to_string();
            Ok(vista)
        };
        let voltas = |textos: &[&str]| {
            let falso = Falso::novo();
            let mut cartao = cartao_preenche();
            cartao.passos.truncate(1);
            cartao.passos[0] = Passo::Anexar {
                selo: cartao.passos[0].selo().to_string(),
                arquivos: ["peticao.pdf", "guia.pdf"].map(arquivo).to_vec(),
            };
            {
                let mut estado = falso.estado.borrow_mut();
                estado.olhares = textos.iter().map(|t| com_texto(t)).collect();
                let lido = "peticao.pdf".to_string();
                estado.agir.push_back(Ok(Desfecho::Feito { lido }));
            }
            block_on(preencher(&falso, &cartao, &[true])).unwrap();
            let chamadas = &falso.estado.borrow().chamadas;
            chamadas.iter().filter(|c| *c == "esperar:500").count()
        };
        // O relógio da página não é reação. O primeiro arquivo sozinho, mesmo com a página parada,
        // não basta.
        let lenta = [
            "10:00",
            "10:01",
            "peticao.pdf 10:02",
            "peticao.pdf 10:03",
            "peticao.pdf 10:04",
        ];
        let os_dois = ["peticao.pdf guia.pdf 10:05"; 9];
        assert_eq!(voltas(&[&lenta[..], &os_dois].concat()), 7);
        // Página que não mostra nada: só até o limite.
        assert_eq!(voltas(&["10:00"; 20]), 8);
    }

    #[test]
    fn sem_efeito_vira_incerto_com_um_agir_so() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso
            .estado
            .borrow_mut()
            .agir
            .push_back(Ok(Desfecho::Feito {
                lido: String::new(),
            }));
        let cartao = cartao_clique();
        let resultado = block_on(clicar(&falso, &cartao, true));
        match resultado {
            Ok(feito) => assert_eq!(
                feito.desfecho,
                Desfecho::Incerto {
                    motivo: "não vi efeito; confira antes de repetir".to_string()
                }
            ),
            Err(erro) => panic!("esperava Ok, veio {erro}"),
        }
        let agir = chamadas(&falso)
            .iter()
            .filter(|chamada| chamada.starts_with("agir"))
            .count();
        assert_eq!(agir, 1);
    }

    #[test]
    fn incerto_no_meio_do_preencher_para() {
        let falso = Falso::novo();
        falso
            .estado
            .borrow_mut()
            .agir
            .push_back(Ok(Desfecho::Incerto {
                motivo: "não sei".to_string(),
            }));
        let cartao = cartao_preenche();
        let resultado = block_on(preencher(&falso, &cartao, &[true, true]));
        match resultado {
            Ok(feitos) => assert_eq!(feitos.len(), 1),
            Err(erro) => panic!("esperava Ok, veio {erro}"),
        }
        assert_eq!(
            chamadas(&falso),
            vec![
                "registrar:Nome:0.1:true:antes".to_string(),
                "agir:0.1".to_string(),
                "registrar:Nome:0.1:true:incerto".to_string(),
            ]
        );
    }

    #[test]
    fn aceitar_tabela() {
        let cartao = cartao_preenche();
        let casos: &[(bool, f64, bool)] = &[
            (false, 2000.0, false),
            (true, 1399.0, false),
            (true, 1400.0, true),
            (true, 600_999.0, true),
            (true, 601_000.0, false),
            (true, 999.0, false),
        ];
        for (verdadeiro, agora, ok) in casos {
            assert_eq!(
                cartao.aceitar(*verdadeiro, *agora).is_ok(),
                *ok,
                "caso {verdadeiro} {agora}"
            );
        }
    }

    #[test]
    fn sim_da_rota_obriga_cartao_mesmo_em_link_comum() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().propostas.push_back(Ok(Proposta {
            passos: vec![Passo::Clicar {
                selo: "0.1".to_string(),
            }],
            resumo: Vec::new(),
            sim: Some("sim-9".to_string()),
            fim: None,
        }));
        let rodada = block_on(proxima(&falso, &[]));
        match rodada {
            Ok(Rodada::Clicar(cartao)) => {
                assert_eq!(cartao.sim, Some("sim-9".to_string()));
                assert!(cartao.motivo.is_some());
            }
            _ => panic!("esperava Clicar"),
        }
    }

    #[test]
    fn dois_cliques_recusados() {
        let falso = Falso::novo();
        falso.estado.borrow_mut().olhares.push_back(Ok(vista(
            "https://exemplo.test/",
            "imp",
            "marca",
            os_dois(),
        )));
        falso.estado.borrow_mut().propostas.push_back(Ok(Proposta {
            passos: vec![
                Passo::Clicar {
                    selo: "0.1".to_string(),
                },
                Passo::Clicar {
                    selo: "0.2".to_string(),
                },
            ],
            resumo: Vec::new(),
            sim: None,
            fim: None,
        }));
        let resultado = block_on(proxima(&falso, &[]));
        assert!(resultado.is_err());
    }

    #[test]
    fn onde_com_selo_de_quadro_um() {
        let vista = Vista {
            tela: tela("https://exemplo.test/", "imp", "marca", os_dois()),
            quadros: vec![
                QuadroVisto {
                    documento: "topo".to_string(),
                    impressao: "imp".to_string(),
                },
                QuadroVisto {
                    documento: "quadro".to_string(),
                    impressao: "imp2".to_string(),
                },
            ],
        };
        let (quadro, resto) = vista.onde("1.3").unwrap_or_else(|| panic!("sem quadro"));
        assert_eq!(quadro.documento, "quadro");
        assert_eq!(resto, "3");
    }
}
