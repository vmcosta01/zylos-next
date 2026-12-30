//! O aceite do 89.7 sobre as 42 fontes da prova: páginas em que toda frase tem prova.

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::corpo::Corpo;
use zylos_cerebro::escritor::sentido::{Conferencia, Conferente, Juizo};
use zylos_cerebro::escritor::{Escritor, Falha, Fonte, Proposta, Rascunho, Redator, Rodada};
use zylos_regua_cerebro::base::Base;

const HOJE: &str = "2026-12-26";

/// Uma página por fonte e uma do cliente. Cada frase com número vira um fato, e com ela vai
/// uma mentira de cada tipo: número trocado e trecho que a fonte não tem.
#[derive(Default)]
struct Copista {
    chamadas: AtomicUsize,
}

fn frases(texto: &str) -> impl Iterator<Item = &str> {
    texto
        .split(". ")
        .flat_map(str::lines)
        .map(str::trim)
        .filter(|f| f.chars().any(|c| c.is_ascii_digit()) && f.chars().count() < 380)
}

#[async_trait]
impl Redator for Copista {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.02
    }

    async fn propor(&self, f: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
        self.chamadas.fetch_add(1, Ordering::Relaxed);
        let item = |fato: String, trecho: &str| Proposta {
            pagina: format!("Resumo de {}", f.cliente.as_deref().unwrap_or("todos")),
            tipo: Tipo::Cliente,
            fato,
            trecho: trecho.into(),
        };
        let mut propostas = Vec::new();
        for frase in frases(&f.texto) {
            propostas.push(item(frase.into(), frase));
            propostas.push(item(format!("{frase} e 987.654"), frase));
            propostas.push(item("Pagou 10 mil".into(), "Pagou 10 mil à vista"));
        }
        Ok(Rascunho {
            propostas,
            custo_usd: 0.01,
        })
    }
}

/// Confirma tudo: o copista não muda o sentido de nada.
#[async_trait]
impl Conferente for Copista {
    fn custo_maximo(&self, _: &str) -> f64 {
        0.0
    }

    async fn conferir(&self, _: &str, frases: usize) -> Result<Conferencia, Falha> {
        Ok(Conferencia {
            juizos: vec![Juizo::Confirma; frases],
            custo_usd: 0.0,
        })
    }
}

fn fontes() -> Vec<Fonte> {
    let base =
        Base::carregar(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/cerebro")).unwrap();
    base.fontes_prontas()
        .unwrap()
        .into_iter()
        .map(|f| Fonte {
            titulo: f.id.clone(),
            id: format!("prova/{}", f.id),
            data: f.data,
            cliente: Some(f.cliente),
            texto: f.corpo,
            escrito_em: vec![],
        })
        .collect()
}

struct Cena {
    _pasta: tempfile::TempDir,
    cerebro: Arc<Cerebro>,
    escritor: Escritor,
    copista: Copista,
}

fn cena(fontes: &[Fonte]) -> Cena {
    let pasta = tempfile::tempdir().unwrap();
    let cerebro = Arc::new(Cerebro::abrir(pasta.path()).unwrap());
    let escritor = Escritor::abrir(pasta.path(), cerebro.clone()).unwrap();
    for f in fontes {
        assert!(escritor.enfileirar(f).unwrap());
    }
    Cena {
        _pasta: pasta,
        cerebro,
        escritor,
        copista: Copista::default(),
    }
}

impl Cena {
    async fn rodar(&self, teto: f64) -> Rodada {
        self.escritor
            .rodar(&self.copista, &self.copista, teto, HOJE)
            .await
            .unwrap()
    }

    fn paginas(&self) -> Vec<Pagina> {
        let mut todas = self.cerebro.listar(None).unwrap();
        for c in self.cerebro.clientes().unwrap() {
            for p in self.cerebro.listar(Some(&c)).unwrap() {
                if !todas.iter().any(|t| t.id == p.id) {
                    todas.push(p);
                }
            }
        }
        todas.sort_by(|a, b| a.id.cmp(&b.id));
        todas
    }
}

#[tokio::test]
async fn toda_frase_tem_prova_e_rodar_de_novo_nao_muda_nada() {
    let fontes = fontes();
    assert!(fontes.len() >= 30);
    let c = cena(&fontes);
    let r = c.rodar(10.0).await;
    assert_eq!(r.fontes, fontes.len());
    assert!(
        r.fatos >= 30 && r.recusados == 2 * esperados(&fontes),
        "{r:?}"
    );
    let paginas = c.paginas();
    let mut conferidos = 0;
    for p in &paginas {
        let corpo = Corpo::ler(&p.corpo);
        assert!(
            corpo.resumo.is_empty() && corpo.anotacoes.is_empty(),
            "{}",
            p.corpo
        );
        for fato in &corpo.fatos {
            let fonte = fontes.iter().find(|f| f.id == fato.origem).unwrap();
            assert_eq!(fonte.cliente, p.cliente);
            let trecho = c.escritor.prova(&p.id, fato).unwrap().unwrap();
            assert!(fonte.texto.contains(&trecho), "{trecho}");
            assert!(!fato.texto.contains("987.654") && !fato.texto.contains("Pagou 10"));
            conferidos += 1;
        }
    }
    assert_eq!(conferidos, r.fatos);

    for f in &fontes {
        assert!(!c.escritor.enfileirar(f).unwrap());
    }
    assert_eq!(c.rodar(10.0).await, Rodada::default());
    // Fonte reescrita com as mesmas frases: lê de novo, não repete.
    for f in &fontes {
        let mut f = f.clone();
        f.texto.push_str("\nObrigado.");
        assert!(c.escritor.enfileirar(&f).unwrap());
    }
    assert_eq!(c.rodar(10.0).await.fatos, 0);
    assert_eq!(c.paginas(), paginas);
}

fn esperados(fontes: &[Fonte]) -> usize {
    fontes.iter().map(|f| frases(&f.texto).count()).sum()
}

#[tokio::test]
async fn o_que_a_pessoa_corrigiu_sobrevive_a_dez_rodadas() {
    let fontes = fontes();
    let c = cena(&fontes);
    c.rodar(10.0).await;
    let antes = c
        .paginas()
        .into_iter()
        .find(|p| p.corpo.matches("\n- ").count() > 3)
        .unwrap();
    let mut linhas: Vec<&str> = antes.corpo.lines().collect();
    // Corrige um fato, apaga outro e escreve por conta própria no meio e no fim.
    let i = linhas.iter().position(|l| l.starts_with("- ")).unwrap();
    linhas[i] = "- isto aqui está errado, foi em maio";
    linhas.remove(i + 1);
    linhas.insert(i + 1, "* minha linha, com   espaços");
    let meu = format!(
        "{}\n\n## Anotações\n\nNão mexer  aqui.\n",
        linhas.join("\n")
    );
    let minha = c
        .cerebro
        .gravar(&antes.id, &meu, antes.versao, Autor::Pessoa)
        .unwrap();

    for rodada in 0..10 {
        for f in fontes.iter().filter(|f| f.cliente == minha.cliente) {
            let mut f = f.clone();
            f.id = if rodada % 2 == 0 {
                f.id
            } else {
                format!("{}-{rodada}", f.id)
            };
            f.texto.push_str(&format!(
                "\nNa rodada {rodada} foram 1{rodada} itens novos."
            ));
            c.escritor.enfileirar(&f).unwrap();
        }
        c.rodar(100.0).await;
        let agora = c.cerebro.ler(&antes.id).unwrap().corpo;
        // Toda linha dela continua lá, na mesma ordem.
        let mut resto = agora.lines();
        for l in [
            "- isto aqui está errado, foi em maio",
            "* minha linha, com   espaços",
            "## Anotações",
            "Não mexer  aqui.",
        ] {
            assert!(resto.any(|x| x == l), "rodada {rodada}: {l}\n{agora}");
        }
        for tirada in antes.corpo.lines().filter(|l| l.starts_with("- ")).take(2) {
            assert!(!agora.contains(tirada), "rodada {rodada}: {tirada}");
        }
    }
    assert!(c.cerebro.ler(&antes.id).unwrap().versao > minha.versao);
}

#[tokio::test]
async fn para_antes_do_teto_e_continua_no_dia_seguinte() {
    let fontes = fontes();
    let c = cena(&fontes);
    let r = c.rodar(0.10).await;
    let s = c.escritor.situacao(HOJE).unwrap();
    assert!(r.no_teto && s.gasto_hoje_usd <= 0.10, "{r:?} {s:?}");
    assert_eq!(s.na_fila, fontes.len() - r.fontes);
    assert_eq!(c.copista.chamadas.load(Ordering::Relaxed), r.fontes);
    let r2 = c
        .escritor
        .rodar(&c.copista, &c.copista, 10.0, "2026-12-27")
        .await
        .unwrap();
    assert_eq!(r.fontes + r2.fontes, fontes.len());
}

#[tokio::test]
async fn desfazer_devolve_o_texto_igual() {
    let mut fontes = fontes();
    let segunda = fontes.split_off(1);
    let c = cena(&fontes);
    c.rodar(10.0).await;
    let antes = c.paginas();
    assert_eq!(antes.len(), 1);
    let segunda = segunda
        .iter()
        .find(|f| f.cliente == antes[0].cliente)
        .unwrap();
    c.escritor.enfileirar(segunda).unwrap();
    c.rodar(10.0).await;
    let escritas = c.escritor.escritas("2000").unwrap();
    assert_eq!(escritas.len(), 2);
    // A de baixo não sai enquanto a de cima vale.
    assert!(c.escritor.desfazer(escritas[1].n).is_err());
    c.escritor.desfazer(escritas[0].n).unwrap();
    assert_eq!(c.cerebro.ler(&antes[0].id).unwrap().corpo, antes[0].corpo);
    assert!(c.escritor.desfazer(escritas[0].n).is_err());
}

#[tokio::test]
async fn nota_da_pessoa_nao_muda_e_fonte_que_se_corrige_corrige_a_pagina() {
    let c = cena(&[]);
    let nota = Nova {
        autor: Autor::Pessoa,
        tipo: Tipo::Nota,
        cliente: None,
        caderno: "",
        titulo: "Resumo de todos",
        corpo: "O meu texto.",
    };
    let nota = c.cerebro.criar(&nota).unwrap();
    let mut fonte = Fonte {
        id: "nota/a (1)".into(),
        titulo: "Resumo de todos".into(),
        data: "2026-05-01".into(),
        cliente: None,
        texto: "O aluguel é de 5.000 reais. A multa é de 10 por cento.".into(),
        escrito_em: vec![],
    };
    c.escritor.enfileirar(&fonte).unwrap();
    assert_eq!(c.rodar(1.0).await.fatos, 2);
    assert_eq!(c.cerebro.ler(&nota.id).unwrap().corpo, nota.corpo);
    let ler = || {
        c.paginas()
            .into_iter()
            .find(|p| p.titulo == "Resumo de todos (fatos)")
            .unwrap()
    };
    assert!(
        ler().corpo.contains("(origem:nota/a%20%281%29)"),
        "{}",
        ler().corpo
    );

    fonte.texto = "O aluguel é de 6.000 reais. A multa é de 10 por cento.".into();
    c.escritor.enfileirar(&fonte).unwrap();
    c.rodar(1.0).await;
    let fatos: HashSet<String> = Corpo::ler(&ler().corpo)
        .fatos
        .into_iter()
        .map(|f| f.texto)
        .collect();
    assert_eq!(fatos.len(), 2, "{fatos:?}");
    assert!(fatos.contains("O aluguel é de 6.000 reais"), "{fatos:?}");
}

const COPIA: &str = "O aluguel é de 5.000 reais";
const TROCADO: &str = "Joana deve 300 reais a Maria";
const CERTO: &str = "A dívida Rui vai pagar a dívida em 10 vezes";

/// Um fato copiado, um que troca quem deve e um certo com outras palavras.
struct Resumidor;

#[async_trait]
impl Redator for Resumidor {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.02
    }

    async fn propor(&self, _: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
        let item = |fato: &str, trecho: &str| Proposta {
            pagina: "Contas".into(),
            tipo: Tipo::Assunto,
            fato: fato.into(),
            trecho: trecho.into(),
        };
        Ok(Rascunho {
            propostas: vec![
                item(COPIA, COPIA),
                item(TROCADO, "Maria deve 300 reais a Joana"),
                item(CERTO, "Rui vai pagar a dívida em 10 vezes"),
            ],
            custo_usd: 0.02,
        })
    }
}

/// Na primeira vez a resposta falha; depois barra o fato trocado.
#[derive(Default)]
struct Atento {
    chamadas: AtomicUsize,
}

#[async_trait]
impl Conferente for Atento {
    fn custo_maximo(&self, _: &str) -> f64 {
        0.03
    }

    async fn conferir(&self, pedido: &str, frases: usize) -> Result<Conferencia, Falha> {
        assert_eq!(frases, 2, "a cópia não se confere: {pedido}");
        assert!(pedido.contains("FRASE: Joana deve 300 reais a Maria"));
        // A fonte vai com o que está em volta do trecho.
        assert!(pedido.contains("Rui vai pagar a dívida em 10 vezes. Falta o recibo."));
        if self.chamadas.fetch_add(1, Ordering::Relaxed) == 0 {
            return Err(Falha {
                motivo: "sem resposta".into(),
                custo_usd: 0.01,
            });
        }
        Ok(Conferencia {
            juizos: vec![Juizo::NaoEsta, Juizo::Confirma],
            custo_usd: 0.03,
        })
    }
}

#[tokio::test]
async fn fato_com_outro_sentido_nao_entra_e_sem_conferencia_nada_entra() {
    let c = cena(&[Fonte {
        id: "nota/contas".into(),
        titulo: "Contas".into(),
        data: "2026-05-01".into(),
        cliente: None,
        texto: format!(
            "{COPIA}. Maria deve 300 reais a Joana. Rui vai pagar a dívida em 10 vezes. Falta o recibo."
        ),
        escrito_em: vec![],
    }]);
    let atento = Atento::default();
    let rodar = |teto: f64| c.escritor.rodar(&Resumidor, &atento, teto, HOJE);
    let gasto = || c.escritor.situacao(HOJE).unwrap().gasto_hoje_usd;

    // O teto só dá para a leitura: espera, sem escrever.
    let r = rodar(0.04).await.unwrap();
    assert!(r.no_teto && r.fatos == 0 && c.paginas().is_empty(), "{r:?}");
    assert_eq!(atento.chamadas.load(Ordering::Relaxed), 0);
    // A conferência falhou: espera também, e o que ela custou conta.
    let r = rodar(1.0).await.unwrap();
    assert!(r.falhas == 1 && c.paginas().is_empty(), "{r:?}");
    assert!((gasto() - 0.03).abs() < 1e-9, "{}", gasto());
    // Só confere de novo: o rascunho não foi pago duas vezes.
    let r = rodar(1.0).await.unwrap();
    assert_eq!((r.fatos, r.recusados), (2, 1));
    assert!((gasto() - 0.06).abs() < 1e-9, "{}", gasto());
    let pagina = c.paginas().remove(0);
    let fatos: Vec<String> = Corpo::ler(&pagina.corpo)
        .fatos
        .into_iter()
        .map(|f| f.texto)
        .collect();
    assert_eq!(fatos, [COPIA, CERTO]);
}

/// Põe tudo na página que lhe mandarem, como o modelo de verdade fez no PC (defeito 257).
struct Trocado(&'static str, Tipo);

#[async_trait]
impl Redator for Trocado {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.0
    }

    async fn propor(&self, f: &Fonte, paginas: &[String]) -> Result<Rascunho, Falha> {
        for p in paginas {
            assert!(f.texto.contains(p.as_str()), "{p} não é desta fonte");
        }
        let fato = f.texto.trim_end_matches('.');
        Ok(Rascunho {
            propostas: vec![Proposta {
                pagina: self.0.into(),
                tipo: self.1,
                fato: fato.into(),
                trecho: fato.into(),
            }],
            custo_usd: 0.0,
        })
    }
}

#[tokio::test]
async fn fato_de_uma_empresa_nao_vai_para_a_pagina_de_outra() {
    // Fonte, página pedida, tipo e se o fato entra.
    let casos = [
        (
            "A Granja Boa Vista entrega ovos às terças.",
            "Granja Boa Vista",
            Tipo::Empresa,
            true,
        ),
        (
            "A Gráfica Pena Azul cobrou 3.000 reais.",
            "Granja Boa Vista",
            Tipo::Empresa,
            false,
        ),
        // Com outro tipo a página é a mesma.
        (
            "A Gráfica Pena Azul cobrou 3.100 reais.",
            "Granja Boa Vista",
            Tipo::Assunto,
            false,
        ),
        (
            "A Gráfica Pena Azul cobrou 3.200 reais.",
            "Gráfica Pena Azul",
            Tipo::Empresa,
            true,
        ),
        (
            "A Gráfica Lua Azul cobrou 900 reais.",
            "Gráfica Pena Azul",
            Tipo::Empresa,
            false,
        ),
        (
            "A Gráfica Pena Azul cobrou 500 reais da Granja Boa Vista.",
            "Granja Boa Vista",
            Tipo::Empresa,
            true,
        ),
        (
            "Os ovos subiram para 20 reais.",
            "Preço dos ovos",
            Tipo::Assunto,
            true,
        ),
        (
            "O aumento veio em maio de 2026.",
            "Preço dos ovos",
            Tipo::Assunto,
            true,
        ),
    ];
    let c = cena(&[]);
    for (i, (texto, pagina, tipo, entra)) in casos.into_iter().enumerate() {
        let fonte = Fonte {
            id: format!("nota/{i}"),
            titulo: format!("Nota {i}"),
            data: "2026-05-01".into(),
            cliente: None,
            texto: texto.into(),
            escrito_em: vec![],
        };
        c.escritor.enfileirar(&fonte).unwrap();
        let trocado = Trocado(pagina, tipo);
        let r = c.escritor.rodar(&trocado, &c.copista, 1.0, HOJE);
        let r = r.await.unwrap();
        assert_eq!(
            (r.fatos, r.recusados),
            (usize::from(entra), usize::from(!entra)),
            "{texto}"
        );
    }
}

/// Cada fato na página pedida, com o tipo dela.
struct NaPagina(Vec<(&'static str, Tipo, &'static str)>);

#[async_trait]
impl Redator for NaPagina {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.0
    }

    async fn propor(&self, _: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
        let propostas = self.0.iter().map(|(pagina, tipo, fato)| Proposta {
            pagina: (*pagina).into(),
            tipo: *tipo,
            fato: (*fato).into(),
            trecho: (*fato).into(),
        });
        Ok(Rascunho {
            propostas: propostas.collect(),
            custo_usd: 0.0,
        })
    }
}

/// A fonte cita os dois, e o último fato, que é de um, vai para a página do outro.
#[tokio::test]
async fn com_dois_donos_na_fonte_cada_fato_fica_no_seu() {
    use Tipo::{Empresa, Pessoa};
    let casos = [
        [
            (
                "Viveiro Lua Nova",
                Empresa,
                "O Viveiro Lua Nova vende mudas",
            ),
            (
                "Oficina Roda Certa",
                Empresa,
                "A Oficina Roda Certa abre às 8 horas",
            ),
            (
                "Viveiro Lua Nova",
                Empresa,
                "A Oficina Roda Certa cobrou 700 reais",
            ),
        ],
        [
            ("Alfa", Empresa, "A Alfa vende tinta"),
            (
                "Alfa Engenharia Ltda",
                Empresa,
                "A Alfa Engenharia faz pontes",
            ),
            ("Alfa", Empresa, "A Alfa Engenharia cobrou 700 reais"),
        ],
        [
            ("Maria Lima", Pessoa, "Maria Lima mora em Vitória"),
            ("Maria Souza", Pessoa, "Maria Souza mora em Serra"),
            ("Maria Lima", Pessoa, "Maria Souza deve 700 reais"),
        ],
    ];
    for fatos in casos {
        let texto: Vec<&str> = fatos.iter().map(|f| f.2).collect();
        let c = cena(&[Fonte {
            id: "nota/dois".into(),
            titulo: "Dois".into(),
            data: "2026-05-01".into(),
            cliente: None,
            texto: texto.join(". "),
            escrito_em: vec![],
        }]);
        let redator = NaPagina(fatos.to_vec());
        let r = c.escritor.rodar(&redator, &c.copista, 1.0, HOJE);
        let r = r.await.unwrap();
        assert_eq!((r.fatos, r.recusados), (2, 1), "{fatos:?}");
        assert!(c.paginas().iter().all(|p| !p.corpo.contains("700")));
    }
}

/// O primeiro nome serve quando não há outra pessoa no fato.
#[tokio::test]
async fn fato_da_ana_sobre_a_empresa_fica_na_ana() {
    let fatos = vec![
        (
            "Gráfica Pena Azul",
            Tipo::Empresa,
            "A Gráfica Pena Azul imprime livros",
        ),
        (
            "Ana Lima",
            Tipo::Pessoa,
            "Ana trabalha na Gráfica Pena Azul",
        ),
    ];
    let c = cena(&[Fonte {
        id: "nota/ana".into(),
        titulo: "Ana Lima".into(),
        data: "2026-05-01".into(),
        cliente: None,
        texto: format!("{}. {}.", fatos[0].2, fatos[1].2),
        escrito_em: vec![],
    }]);
    let redator = NaPagina(fatos);
    let r = c.escritor.rodar(&redator, &c.copista, 1.0, HOJE);
    assert_eq!(r.await.unwrap().fatos, 2);
}

/// "Gráfica Pena Azul" e "Gráfica Pena Azul Ltda" são a mesma: nenhum fato se perde.
#[tokio::test]
async fn o_nome_com_ltda_nao_vira_outro_dono() {
    let fatos = vec![
        (
            "Gráfica Pena Azul Ltda",
            Tipo::Empresa,
            "A Gráfica Pena Azul imprime livros",
        ),
        (
            "Gráfica Pena Azul",
            Tipo::Empresa,
            "A Gráfica Pena Azul abre às 8 horas",
        ),
    ];
    let c = cena(&[Fonte {
        id: "nota/grafica".into(),
        titulo: "Gráfica".into(),
        data: "2026-05-01".into(),
        cliente: None,
        texto: format!("{}. {}.", fatos[0].2, fatos[1].2),
        escrito_em: vec![],
    }]);
    let redator = NaPagina(fatos);
    let r = c.escritor.rodar(&redator, &c.copista, 1.0, HOJE);
    assert_eq!(r.await.unwrap().fatos, 2);
}

/// O modelo escreve o nome no fato, e o trecho dele só diz "a granja" (defeito 257).
#[tokio::test]
async fn a_pagina_da_empresa_nasce_com_o_nome_por_extenso() {
    struct Modelo;
    #[async_trait]
    impl Redator for Modelo {
        fn custo_maximo(&self, _: &Fonte) -> f64 {
            0.0
        }
        async fn propor(&self, _: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
            Ok(Rascunho {
                propostas: vec![Proposta {
                    pagina: "Granja Boa Vista".into(),
                    tipo: Tipo::Empresa,
                    fato: "A Granja Boa Vista entrega 300 dúzias de ovos por semana.".into(),
                    trecho: "A granja entrega 300 dúzias de ovos por semana.".into(),
                }],
                custo_usd: 0.0,
            })
        }
    }
    let c = cena(&[Fonte {
        id: "nota/granja".into(),
        titulo: "Visita".into(),
        data: "2026-11-05".into(),
        cliente: None,
        texto: "Visitei a Granja Boa Vista. O dono é Otávio Remo. \
                A granja entrega 300 dúzias de ovos por semana."
            .into(),
        escrito_em: vec![],
    }]);
    let r = c.escritor.rodar(&Modelo, &c.copista, 1.0, HOJE);
    assert_eq!(r.await.unwrap().fatos, 1);
    assert_eq!(c.paginas()[0].titulo, "Granja Boa Vista");
}
