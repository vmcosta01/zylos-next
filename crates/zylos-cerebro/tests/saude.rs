//! F89.9: aceite da revisão de saúde. 20 defeitos plantados, pelo menos 18 achados, e nenhum
//! conserto que mude ou apague um fato com origem válida.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use chrono::NaiveDate;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};
use zylos_cerebro::corpo::{Corpo, Fato};
use zylos_cerebro::escritor::saude::{
    ler_pares, Especie, Juiz, Laudo, Originais, Original, Parecer,
};
use zylos_cerebro::escritor::sentido::{Conferencia, Conferente};
use zylos_cerebro::escritor::{Escritor, Falha, Fonte, Proposta, Rascunho, Redator};
use zylos_cerebro::Erro;

struct Fontes(HashMap<String, Original>);

impl Originais for Fontes {
    fn ler(&self, origem: &str) -> Result<Original, Erro> {
        Ok(self.0.get(origem).cloned().unwrap_or(Original::NaoSei))
    }
}

/// Copia para a página "Título" cada frase da fonte, com ela mesma de prova.
struct Copia;

#[async_trait]
impl Redator for Copia {
    fn custo_maximo(&self, _: &Fonte) -> f64 {
        0.0
    }
    async fn propor(&self, f: &Fonte, _: &[String]) -> Result<Rascunho, Falha> {
        let propostas = f.texto.lines().map(|l| Proposta {
            pagina: f.titulo.clone(),
            tipo: Tipo::Assunto,
            fato: l.into(),
            trecho: l.into(),
        });
        Ok(Rascunho {
            propostas: propostas.collect(),
            custo_usd: 0.0,
        })
    }
}

#[async_trait]
impl Conferente for Copia {
    fn custo_maximo(&self, _: &str) -> f64 {
        0.0
    }
    async fn conferir(&self, _: &str, _: usize) -> Result<Conferencia, Falha> {
        unreachable!("cópia da fonte não se confere")
    }
}

fn hoje() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
}

struct Cena {
    _d: tempfile::TempDir,
    cerebro: Arc<Cerebro>,
    escritor: Escritor,
    fontes: Fontes,
}

impl Cena {
    fn nova() -> Self {
        let d = tempfile::tempdir().unwrap();
        let cerebro = Arc::new(Cerebro::abrir(d.path()).unwrap());
        let escritor = Escritor::abrir(d.path(), cerebro.clone()).unwrap();
        Self {
            _d: d,
            cerebro,
            escritor,
            fontes: Fontes(HashMap::new()),
        }
    }

    fn criar(&self, autor: Autor, tipo: Tipo, titulo: &str, corpo: &str) -> Pagina {
        self.no_cliente(Some("Alfa"), autor, tipo, titulo, corpo)
    }

    fn no_cliente(
        &self,
        cliente: Option<&str>,
        autor: Autor,
        tipo: Tipo,
        titulo: &str,
        corpo: &str,
    ) -> Pagina {
        self.cerebro
            .criar(&Nova {
                autor,
                tipo,
                cliente,
                caderno: "",
                titulo,
                corpo,
            })
            .unwrap()
    }

    /// Uma página com estes fatos `(data, texto, origem)`.
    fn com_fatos(&self, titulo: &str, fatos: &[(&str, &str, &str)], anotacoes: &str) -> Pagina {
        let fatos = fatos.iter().map(|(data, texto, origem)| Fato {
            data: (*data).into(),
            texto: (*texto).into(),
            origem: (*origem).into(),
        });
        let corpo = Corpo {
            resumo: String::new(),
            fatos: fatos.collect(),
            anotacoes: anotacoes.into(),
        };
        self.criar(Autor::Zylos, Tipo::Assunto, titulo, &corpo.escrever())
    }

    async fn ler_fonte(&self, id: &str, titulo: &str, texto: &str) -> Pagina {
        let fonte = Fonte {
            id: id.into(),
            titulo: titulo.into(),
            data: "2026-05-01".into(),
            cliente: Some("Alfa".into()),
            texto: texto.into(),
            escrito_em: vec![],
        };
        self.escritor.enfileirar(&fonte).unwrap();
        self.escritor
            .rodar(&Copia, &Copia, 1.0, "2026-05-01")
            .await
            .unwrap();
        self.cerebro
            .resolver(titulo, Some("Alfa"))
            .unwrap()
            .remove(0)
    }

    fn revisar(&self) -> Laudo {
        self.escritor.revisar(&self.fontes, hoje()).unwrap()
    }

    /// Todas as dúvidas, também as que não cabem na lista: cada página que sai deixa outra entrar.
    fn tudo_o_que_achou(&self) -> Vec<(Especie, String, String)> {
        let mut achados = Vec::new();
        for e in self.escritor.escritas("").unwrap() {
            for a in e.consertos {
                achados.push((a.especie, a.titulo, a.detalhe));
            }
        }
        loop {
            let laudo = self.escritor.laudo().unwrap();
            for a in &laudo.duvidas {
                self.escritor.esta_certo(&a.chave).unwrap();
                achados.push((a.especie, a.titulo.clone(), a.detalhe.clone()));
            }
            if laudo.duvidas.is_empty() {
                return achados;
            }
        }
    }

    fn corpo(&self, id: &str) -> String {
        self.cerebro.ler(id).unwrap().corpo
    }
}

#[tokio::test]
async fn vinte_defeitos_plantados() {
    let mut c = Cena::nova();
    c.fontes = Fontes(HashMap::from([
        (
            "documento/geral/ok.pdf".into(),
            Original::Texto("tudo".into()),
        ),
        ("conversa/apagada".into(), Original::Sumiu),
        ("nota/apagada".into(), Original::Sumiu),
        ("documento/geral/velho (1).pdf".into(), Original::Sumiu),
        (
            "documento/geral/acordo.pdf".into(),
            Original::Texto("O aluguel é de 900 reais.\nO fiador será o Bento.".into()),
        ),
    ]));
    let ok = "documento/geral/ok.pdf";

    // Cinco ligações quebradas.
    let lucia = c.criar(
        Autor::Zylos,
        Tipo::Pessoa,
        "Lúcia Távora",
        "Ver [[Padaria Aurora]].",
    );
    let padaria = c.com_fatos(
        "Padaria Aurora",
        &[("2026-01-01", "Sócia: [[Lucia-Távora]]", ok)],
        "Falar com [[lucia  tavora.]] e com [[Lúcia Tavorra]].",
    );
    let nota = c.criar(
        Autor::Pessoa,
        Tipo::Nota,
        "Recado",
        "Levar o recibo para [[Padaria  Aurora!]] e para [[Quem Nunca Existiu]].",
    );
    // Quatro páginas soltas: uma vazia, uma citada sem ligação e duas sozinhas.
    c.criar(Autor::Zylos, Tipo::Assunto, "Vazia", "");
    c.com_fatos(
        "Mudança de loja",
        &[("2026-02-01", "Vai custar 3 mil.", ok)],
        "",
    );
    c.criar(
        Autor::Pessoa,
        Tipo::Nota,
        "Planos",
        "A mudança de loja ficou para depois. Ver [[Padaria Aurora]].",
    );
    c.com_fatos(
        "Seguro",
        &[("2026-02-01", "A apólice cobre roubo.", ok)],
        "",
    );
    c.com_fatos("Estoque", &[("2026-02-01", "Farinha no fundo.", ok)], "");
    // Quatro repetidas: três pares de páginas ou notas, e uma linha de fato copiada.
    let igual = ("2026-03-01", "Entrega às terças.", ok);
    let bento = c.com_fatos("Bento Lima", &[igual, igual], "Ver [[Padaria Aurora]].");
    c.com_fatos(
        "Bento Lima Filho",
        &[("2026-03-02", "É o contador.", ok)],
        "Ver [[Recado]].",
    );
    c.criar(
        Autor::Pessoa,
        Tipo::Empresa,
        "Moinho Sul",
        "Ver [[Recado]].",
    );
    c.criar(Autor::Zylos, Tipo::Assunto, "Moinho-Sul", "Ver [[Recado]].");
    let copia = "Lista de compra: farinha, ovos, manteiga, fermento e açúcar mascavo.";
    c.criar(Autor::Pessoa, Tipo::Nota, "Compras", copia);
    c.criar(Autor::Pessoa, Tipo::Nota, "Compras de novo", copia);
    // Três origens que sumiram. Na primeira, outra origem ainda prova o mesmo fato.
    let forno = c.com_fatos(
        "Forno",
        &[
            ("2026-04-01", "O forno é a gás.", "conversa/apagada"),
            ("2026-04-02", "O forno é a gás.", ok),
            ("2026-04-03", "Tem 2 anos de garantia.", "nota/apagada"),
            (
                "2026-04-04",
                "Foi comprado usado.",
                "documento/geral/velho%20%281%29.pdf#2",
            ),
        ],
        "Ver [[Padaria Aurora]].",
    );
    // Quatro fatos vencidos: o texto de origem mudou, e três prazos passaram.
    let acordo = c
        .ler_fonte(
            "documento/geral/acordo.pdf",
            "Acordo",
            "O aluguel é de 800 reais.\nO fiador é o Bento.",
        )
        .await;
    let prazos = c.com_fatos(
        "Prazos",
        &[
            ("2026-01-10", "A proposta vale até 30/03/2026.", ok),
            ("2026-01-10", "Audiência em 5 de março de 2026.", ok),
            ("2026-01-10", "O alvará vence em 2026-06-01.", ok),
            ("2026-01-10", "O contrato vence em 10/05/2027.", ok),
        ],
        "Ver [[Acordo]].",
    );

    let antes = fatos_validos(&c);
    let nota_antes = c.corpo(&nota.id);
    let laudo = c.revisar();
    assert!(laudo.quando.is_some());
    assert!(laudo.duvidas.len() + laudo.mais >= 12, "{laudo:?}");
    // Certos: a ligação com outra pontuação, a vazia, a linha copiada, a origem dobrada e o texto
    // que a fonte já não diz.
    assert_eq!(laudo.consertos, 5, "{laudo:#?}");

    // Nenhum conserto errado.
    assert_eq!(fatos_validos(&c), antes);
    assert_eq!(c.corpo(&nota.id), nota_antes);
    assert!(c.corpo(&padaria.id).contains("Sócia: [[Lucia-Távora]]"));
    assert!(c
        .corpo(&padaria.id)
        .contains("com [[Lúcia Távora]] e com [[Lúcia Tavorra]]"));
    assert_eq!(Corpo::ler(&c.corpo(&bento.id)).fatos.len(), 1);
    assert_eq!(Corpo::ler(&c.corpo(&forno.id)).fatos.len(), 3);
    assert_eq!(Corpo::ler(&c.corpo(&prazos.id)).fatos.len(), 4);
    let acordo = c.corpo(&acordo.id);
    assert!(
        !acordo.contains("800") && acordo.contains("Bento"),
        "{acordo}"
    );

    let plantados: [(Especie, &str, &str); 20] = [
        (Especie::LigacaoQuebrada, "Padaria Aurora", "Lucia-Távora"),
        (Especie::LigacaoQuebrada, "Padaria Aurora", "lucia  tavora."),
        (Especie::LigacaoQuebrada, "Padaria Aurora", "Lúcia Tavorra"),
        (Especie::LigacaoQuebrada, "Recado", "Padaria  Aurora!"),
        (Especie::LigacaoQuebrada, "Recado", "Quem Nunca Existiu"),
        (Especie::PaginaSolta, "Vazia", ""),
        (Especie::PaginaSolta, "Mudança de loja", ""),
        (Especie::PaginaSolta, "Seguro", ""),
        (Especie::PaginaSolta, "Estoque", ""),
        (Especie::Repetida, "Bento Lima", "Entrega às terças."),
        (Especie::Repetida, "Bento Lima", "Bento Lima Filho"),
        (Especie::Repetida, "Moinho", "Moinho"),
        (Especie::Repetida, "Compras", "Compras"),
        (Especie::OrigemSumiu, "Forno", "O forno é a gás."),
        (Especie::OrigemSumiu, "Forno", "Tem 2 anos de garantia."),
        (Especie::OrigemSumiu, "Forno", "Foi comprado usado."),
        (Especie::OrigemMudou, "Acordo", "O aluguel é de 800 reais."),
        (
            Especie::FatoVencido,
            "Prazos",
            "A proposta vale até 30/03/2026.",
        ),
        (
            Especie::FatoVencido,
            "Prazos",
            "Audiência em 5 de março de 2026.",
        ),
        (
            Especie::FatoVencido,
            "Prazos",
            "O alvará vence em 2026-06-01.",
        ),
    ];
    let mut achados = c.tudo_o_que_achou();
    let mut perdidos = Vec::new();
    for (especie, titulo, detalhe) in plantados {
        // O par repetido sai numa ordem ou na outra.
        let e_ele = |a: &(Especie, String, String)| {
            let par = |t: &str, d: &str| t.starts_with(titulo) && d.starts_with(detalhe);
            a.0 == especie && (par(&a.1, &a.2) || (especie == Especie::Repetida && par(&a.2, &a.1)))
        };
        match achados.iter().position(e_ele) {
            Some(i) => drop(achados.remove(i)),
            None => perdidos.push((especie, titulo, detalhe)),
        }
    }
    println!(
        "achados: {} de 20; a mais: {achados:?}",
        20 - perdidos.len()
    );
    assert!(perdidos.len() <= 2, "perdidos: {perdidos:?}");
    // O fiador é o mesmo, com outras palavras no original: fica na página, e a pessoa decide.
    achados.retain(|a| a.0 != Especie::OrigemMudou || !a.2.contains("fiador"));
    assert!(achados.is_empty(), "alarme falso: {achados:?}");
    // Tudo o que a pessoa disse que está certo não volta.
    let de_novo = c.revisar();
    assert_eq!(
        (de_novo.consertos, de_novo.duvidas.len()),
        (0, 0),
        "{de_novo:#?}"
    );
    assert_eq!(c.corpo(&lucia.id), "Ver [[Padaria Aurora]].");
}

/// Os fatos cuja origem existe, sem contar cópias. O único que pode sair é o que ela já não diz.
fn fatos_validos(c: &Cena) -> BTreeSet<(String, String, String)> {
    let mut validos = BTreeSet::new();
    for p in c.cerebro.listar(Some("Alfa")).unwrap() {
        for f in Corpo::ler(&p.corpo).fatos {
            let vale = matches!(c.fontes.ler(&f.origem), Ok(Original::Texto(_)));
            if vale && !f.texto.contains("800") {
                validos.insert((p.id.clone(), f.data + &f.texto, f.origem));
            }
        }
    }
    validos
}

#[test]
fn desfazer_volta_tudo_e_o_conserto_nao_se_repete() {
    let c = Cena::nova();
    let vazia = c.criar(Autor::Zylos, Tipo::Assunto, "Vazia", "");
    let igual = ("2026-03-01", "Entrega às terças.", "x");
    let pagina = c.com_fatos("Entregas", &[igual, igual], "");
    assert_eq!(c.revisar().consertos, 2);
    assert!(c.cerebro.ler(&vazia.id).is_err());

    let escritas = c.escritor.escritas("").unwrap();
    assert_eq!(escritas.len(), 2);
    assert!(escritas.iter().any(|e| e.apagou && e.titulo == "Vazia"));
    for e in &escritas {
        assert_eq!((e.fonte.as_str(), e.consertos.len()), ("saude", 1));
        c.escritor.desfazer(e.n).unwrap();
    }
    assert_eq!(c.corpo(&vazia.id), "");
    assert_eq!(c.corpo(&pagina.id), pagina.corpo);
    assert_eq!(c.revisar().consertos, 0);
    assert_eq!(c.corpo(&pagina.id), pagina.corpo);
}

#[test]
fn quem_ganhou_ligacao_no_conserto_nao_fica_na_lista() {
    let c = Cena::nova();
    c.criar(Autor::Zylos, Tipo::Assunto, "Loja Nova", "Fica no centro.");
    c.criar(Autor::Zylos, Tipo::Assunto, "Seguro", "Ver [[Loja-Nova]].");
    let laudo = c.revisar();
    assert_eq!((laudo.consertos, laudo.duvidas), (1, vec![]));
}

#[test]
fn a_pessoa_aceita_o_conserto_e_pode_voltar_atras() {
    let c = Cena::nova();
    let fato = ("2026-02-01", "Vai custar 3 mil.", "x");
    c.com_fatos("Loja Nova", &[fato], "Ver [[Planos]].");
    let nota = c.criar(
        Autor::Pessoa,
        Tipo::Nota,
        "Planos",
        "A loja nova é de [[Loja  Nova.]].",
    );
    let laudo = c.revisar();
    let [a] = &laudo.duvidas[..] else {
        panic!("{laudo:#?}");
    };
    // Na nota o zylos não mexe sozinho, mas a pessoa pode mandar.
    assert_eq!(c.corpo(&nota.id), nota.corpo);
    let n = c.escritor.resolver(&a.chave).unwrap().unwrap();
    assert_eq!(c.corpo(&nota.id), "A loja nova é de [[Loja Nova]].");
    assert!(c.escritor.resolver(&a.chave).is_err());
    assert_eq!(c.escritor.laudo().unwrap().duvidas, []);
    c.escritor.desfazer(n).unwrap();
    assert_eq!(c.corpo(&nota.id), nota.corpo);
}

#[test]
fn cliente_nao_se_mistura() {
    let c = Cena::nova();
    let corpo = "Combinado de pagar no dia 5, por transferência, sem falta.";
    for cliente in ["Alfa", "Beta"] {
        c.no_cliente(Some(cliente), Autor::Pessoa, Tipo::Nota, "Combinado", corpo);
    }
    c.no_cliente(
        Some("Beta"),
        Autor::Pessoa,
        Tipo::Nota,
        "Segredo da Beta",
        "x",
    );
    c.criar(
        Autor::Zylos,
        Tipo::Assunto,
        "Alheio",
        "Ver [[Segredo-da-Beta]] e [[Combinado]].",
    );
    let laudo = c.revisar();
    let [a] = &laudo.duvidas[..] else {
        panic!("{laudo:#?}");
    };
    // Quebrada, e sem contar que a outra tem página.
    assert_eq!(a.especie, Especie::LigacaoQuebrada);
    assert_eq!((&a.outra, &a.conserto), (&None, &None));
}

struct Fixo(&'static str);

#[async_trait]
impl Juiz for Fixo {
    fn custo_maximo(&self, _: &str) -> f64 {
        0.02
    }
    async fn julgar(&self, _: &str) -> Result<Parecer, Falha> {
        Ok(Parecer {
            pares: ler_pares(self.0).unwrap(),
            custo_usd: 0.01,
        })
    }
}

#[tokio::test]
async fn contradicao_mostra_o_antes_e_o_agora() {
    let c = Cena::nova();
    let pagina = c.com_fatos(
        "Aluguel",
        &[
            ("2026-01-01", "O aluguel é de 800 reais.", "x"),
            ("2026-02-01", "O fiador é o Bento.", "x"),
            ("2026-03-01", "O aluguel é de 900 reais.", "y"),
        ],
        "",
    );
    // Sem dinheiro no dia, nada é perguntado.
    let dia = "2026-12-26";
    assert_eq!(
        c.escritor
            .julgar(&Fixo("[[1,3]]"), 0.01, dia)
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        c.escritor
            .julgar(&Fixo("[[3,1],[1,9]]"), 1.0, dia)
            .await
            .unwrap(),
        1
    );
    assert!((c.escritor.situacao(dia).unwrap().gasto_hoje_usd - 0.01).abs() < 1e-9);
    // Os mesmos fatos não são pagos de novo, e a revisão da semana não apaga o que o modelo achou.
    assert_eq!(c.escritor.julgar(&Fixo("[]"), 1.0, dia).await.unwrap(), 0);
    let laudo = c.revisar();
    let a = &laudo.duvidas[0];
    assert_eq!(a.especie, Especie::Contradicao);
    assert_eq!(a.detalhe, "O aluguel é de 800 reais.");
    assert_eq!(a.agora.as_ref().unwrap().texto, "O aluguel é de 900 reais.");

    c.escritor.resolver(&a.chave).unwrap();
    let ficou = c.corpo(&pagina.id);
    assert!(!ficou.contains("800") && ficou.contains("900") && ficou.contains("Bento"));
}
