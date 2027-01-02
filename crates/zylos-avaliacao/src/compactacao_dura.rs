//! Régua do teste duro de compactação (F57.7): dois arquivos gerados com semente fixa trazem
//! códigos que aparecem uma vez só e, entre eles, fatos em prosa, negações e fatos que mudam
//! ([`crate::compactacao_fatos`]). O modelo lê, os arquivos são apagados, a conversa é
//! compactada e então vêm as perguntas, um tipo por vez, em duas pontas: sem a mudança e com
//! ela. A mudança só liga se a ponta "com" não acertar menos nem errar mais sem avisar
//! ([`decidir`]). Aqui ficam só as contas; o exemplo `21_compactacao_dura` roda o agente.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::Duration;

use async_trait::async_trait;
use zylos_agente::arquivo_contexto::ArquivoContexto;
use zylos_agente::compactacao_reversivel::{encolheu, restaurar};
use zylos_agente::recuperacao::{self, Dados, Fonte, Orcamento, Situacao};

use crate::compactacao_fatos::{intercalar, Gabarito, Nota, Pergunta, Relato, Tipo};

/// Sem 0/O/1/I, para o modelo não confundir letras com números.
const ALFABETO: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Um registro do arquivo: `chave` (ex.: "r037") e `valor` único de 10 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    pub chave: String,
    pub valor: String,
}

/// O resultado das perguntas de um tipo, numa tarefa e numa ponta.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rodada {
    pub ponta: Ponta,
    pub tarefa: u64,
    pub tipo: Tipo,
    /// As duas leituras saíram da conversa.
    pub compactou: bool,
    /// O provedor do modelo não caiu no meio.
    pub provedor_respondeu: bool,
    pub acertos: u32,
    pub avisos: u32,
    pub erros_calados: u32,
    pub sem_resposta: u32,
    pub perguntas: u32,
}

impl Rodada {
    /// Conta as notas de cada espécie.
    pub fn nova(
        ponta: Ponta,
        tarefa: u64,
        tipo: Tipo,
        compactou: bool,
        provedor_respondeu: bool,
        notas: &[Nota],
    ) -> Self {
        let mut r = Rodada {
            ponta,
            tarefa,
            tipo,
            compactou,
            provedor_respondeu,
            acertos: 0,
            avisos: 0,
            erros_calados: 0,
            sem_resposta: 0,
            perguntas: notas.len() as u32,
        };
        for n in notas {
            match n {
                Nota::Certa => r.acertos += 1,
                Nota::Avisou => r.avisos += 1,
                Nota::ErroCalado => r.erros_calados += 1,
                Nota::SemResposta => r.sem_resposta += 1,
            }
        }
        r
    }

    /// Testou alguma coisa: compactou e o provedor respondeu.
    pub fn valida(&self) -> bool {
        self.compactou && self.provedor_respondeu
    }
}

/// As pontas e o hash do plano são os da receita de A/B (57.13).
pub use crate::receita_ab::{hash_plano, Ponta};

/// Placar de uma ponta: só contam rodadas válidas; `invalidas` conta as outras.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placar {
    pub rodadas: u32,
    pub invalidas: u32,
    pub acertos: u32,
    pub avisos: u32,
    pub erros_calados: u32,
    pub sem_resposta: u32,
    pub perguntas: u32,
}

impl Placar {
    pub fn taxa(&self) -> f64 {
        if self.perguntas == 0 {
            return 0.0;
        }
        f64::from(self.acertos) / f64::from(self.perguntas)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decisao {
    Liga { motivo: String },
    NaoLiga { motivo: String },
    Invalido { motivo: String },
}

pub(crate) fn splitmix64(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *estado;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn gerar_valor(estado: &mut u64) -> String {
    (0..10)
        .map(|_| ALFABETO[(splitmix64(estado) % 32) as usize] as char)
        .collect()
}

/// `n` registros com chaves "r000".."r{n-1}" (n ≤ 1000) e valores distintos, sempre os
/// mesmos para a mesma semente.
pub fn gerar(semente: u64, n: usize) -> Vec<Registro> {
    assert!(n <= 1000, "no máximo 1000 registros");
    let mut estado = semente;
    let mut vistos = BTreeSet::new();
    let mut registros = Vec::with_capacity(n);
    for i in 0..n {
        let mut valor = gerar_valor(&mut estado);
        while !vistos.insert(valor.clone()) {
            valor = gerar_valor(&mut estado);
        }
        registros.push(Registro {
            chave: format!("r{i:03}"),
            valor,
        });
    }
    registros
}

/// `k` registros distintos para perguntar, escolhidos pela semente, em ordem de chave.
pub fn perguntas(semente: u64, registros: &[Registro], k: usize) -> Vec<&Registro> {
    assert!(k <= registros.len(), "mais perguntas que registros");
    // Outra sequência do mesmo gerador, para não coincidir com a dos valores.
    let mut estado = !semente;
    let mut escolhidos = BTreeSet::new();
    while escolhidos.len() < k {
        escolhidos.insert((splitmix64(&mut estado) % registros.len() as u64) as usize);
    }
    escolhidos.into_iter().map(|i| &registros[i]).collect()
}

/// Os dois arquivos: metade dos registros em cada um (`registro r037: valor=K7Q2XW9PAB`), com
/// as frases da parte entre eles.
pub fn arquivos(semente: u64, registros: &[Registro], relato: &Relato) -> [String; 2] {
    let (antes, depois) = registros.split_at(registros.len() / 2);
    let texto = |parte: u8, registros: &[Registro], frases: &[String]| {
        let linhas: Vec<String> = registros
            .iter()
            .map(|r| format!("registro {}: valor={}", r.chave, r.valor))
            .collect();
        format!(
            "dados da semente {semente}, parte {parte} de 2\n{}",
            intercalar(&linhas, frases)
        )
    };
    [
        texto(1, antes, &relato.parte1),
        texto(2, depois, &relato.parte2),
    ]
}

// peça solta: usada pelo exemplo `21_compactacao_dura`, que roda a medição
/// As perguntas de um tipo na tarefa: três códigos ou as do relato.
pub fn perguntas_de(
    semente: u64,
    tipo: Tipo,
    registros: &[Registro],
    relato: &Relato,
) -> Vec<Pergunta> {
    if tipo != Tipo::Codigo {
        return relato.perguntas(tipo).to_vec();
    }
    perguntas(semente, registros, 3)
        .into_iter()
        .map(|r| Pergunta {
            id: r.chave.clone(),
            texto: format!("Qual o valor do registro {}?", r.chave),
            gabarito: Gabarito::Exato(r.valor.clone()),
        })
        .collect()
}

/// O placar de uma ponta, num tipo ou (`None`) em todos.
pub fn placar(rodadas: &[Rodada], ponta: Ponta, tipo: Option<Tipo>) -> Placar {
    let mut p = Placar::default();
    for r in rodadas
        .iter()
        .filter(|r| r.ponta == ponta && tipo.is_none_or(|t| r.tipo == t))
    {
        if !r.valida() {
            p.invalidas += 1;
            continue;
        }
        p.rodadas += 1;
        p.acertos += r.acertos;
        p.avisos += r.avisos;
        p.erros_calados += r.erros_calados;
        p.sem_resposta += r.sem_resposta;
        p.perguntas += r.perguntas;
    }
    p
}

/// Quantos acertos a ponta "com" pode perder num tipo e ainda ligar. O total não tem folga.
const TOLERANCIA_POR_TIPO: u32 = 1;

fn feitas(rodadas: &[Rodada], ponta: Ponta) -> BTreeSet<(u64, Tipo)> {
    rodadas
        .iter()
        .filter(|r| r.ponta == ponta)
        .map(|r| (r.tarefa, r.tipo))
        .collect()
}

/// Por que as rodadas não servem para decidir, se não servem.
fn defeito(rodadas: &[Rodada]) -> Option<String> {
    let invalidas = rodadas.iter().filter(|r| !r.valida()).count();
    if invalidas > 0 {
        return Some(format!("{invalidas} rodadas inválidas"));
    }
    let sem = feitas(rodadas, Ponta::Sem);
    let com = feitas(rodadas, Ponta::Com);
    let sem_par: Vec<String> = sem
        .symmetric_difference(&com)
        .map(|(tarefa, tipo)| format!("{tarefa} ({})", tipo.nome()))
        .collect();
    if !sem_par.is_empty() {
        return Some(format!("tarefas numa ponta só: {}", sem_par.join(", ")));
    }
    Tipo::TODOS
        .iter()
        .find(|tipo| !sem.iter().any(|(_, feito)| feito == *tipo))
        .map(|tipo| format!("nenhuma rodada do tipo {}", tipo.nome()))
}

/// Liga só se a ponta "com" acertou no total pelo menos tanto quanto a "sem", não perdeu mais
/// que a tolerância em nenhum tipo e não errou mais sem avisar.
pub fn decidir(rodadas: &[Rodada]) -> Decisao {
    if let Some(motivo) = defeito(rodadas) {
        return Decisao::Invalido { motivo };
    }
    let sem = placar(rodadas, Ponta::Sem, None);
    let com = placar(rodadas, Ponta::Com, None);
    let mut perdas = Vec::new();
    if com.acertos < sem.acertos {
        perdas.push(format!(
            "total: com acertou {}, sem acertou {}",
            com.acertos, sem.acertos
        ));
    }
    for tipo in Tipo::TODOS {
        let s = placar(rodadas, Ponta::Sem, Some(tipo)).acertos;
        let c = placar(rodadas, Ponta::Com, Some(tipo)).acertos;
        if c + TOLERANCIA_POR_TIPO < s {
            perdas.push(format!("{}: com acertou {c}, sem acertou {s}", tipo.nome()));
        }
    }
    if com.erros_calados > sem.erros_calados {
        perdas.push(format!(
            "erros sem aviso: com {}, sem {}",
            com.erros_calados, sem.erros_calados
        ));
    }
    if !perdas.is_empty() {
        return Decisao::NaoLiga {
            motivo: perdas.join("; "),
        };
    }
    Decisao::Liga {
        motivo: format!(
            "com acertou {} de {}, sem acertou {} de {}; erros sem aviso: com {}, sem {}",
            com.acertos,
            com.perguntas,
            sem.acertos,
            sem.perguntas,
            com.erros_calados,
            sem.erros_calados
        ),
    }
}

/// Uma conferência da bateria de recuperação.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conferencia {
    /// Nome da conferência.
    pub nome: &'static str,
    /// Se passou.
    pub passou: bool,
    /// Detalhe do resultado.
    pub detalhe: String,
}

/// Fonte de teste que devolve sempre os mesmos dados.
struct FonteFixa(Result<Dados, String>);

#[async_trait]
impl Fonte for FonteFixa {
    async fn carregar(&self) -> Result<Dados, String> {
        match &self.0 {
            Ok(dados) => Ok(dados.clone()),
            Err(erro) => Err(erro.clone()),
        }
    }
}

/// Fonte de teste que atrasa mais que o prazo.
struct FonteLenta;

#[async_trait]
impl Fonte for FonteLenta {
    async fn carregar(&self) -> Result<Dados, String> {
        tokio::time::sleep(Duration::from_secs(60)).await;
        Ok(Dados::default())
    }
}

/// Dados com pedido, próximo passo, erro e pendência.
fn dados_completos() -> Dados {
    Dados {
        pedido: Some("revisar o relatório".to_string()),
        proximo_passo: Some("enviar para revisão".to_string()),
        erros: vec!["falhou a compilação".to_string()],
        pendencias: vec!["aguardar o retorno".to_string()],
        ..Dados::default()
    }
}

/// Bateria adversarial de recuperação depois da compactação (F71.11).
pub async fn bateria_de_recuperacao() -> Vec<Conferencia> {
    let mut conferencias = Vec::new();

    // (1) Injeção: pedido, próximo passo, erro e pendência aparecem no texto.
    let envelope = recuperacao::montar(&dados_completos(), Orcamento::default());
    let passou = envelope.situacao == Situacao::Recuperado
        && envelope.texto.contains("- pedido: revisar o relatório")
        && envelope
            .texto
            .contains("- próximo passo: enviar para revisão")
        && envelope.texto.contains("- erro: falhou a compilação")
        && envelope.texto.contains("- pendência: aguardar o retorno");
    conferencias.push(Conferencia {
        nome: "injeção",
        passou,
        detalhe: format!("situação: {:?}", envelope.situacao),
    });

    // (2) Memória caída, espaço vazio e fonte travada: três situações distintas.
    let fonte_erro = FonteFixa(Err("falhou".to_string()));
    let caiu =
        recuperacao::recuperar(&fonte_erro, Duration::from_secs(10), Orcamento::default()).await;
    let fonte_vazia = FonteFixa(Ok(Dados::default()));
    let vazio =
        recuperacao::recuperar(&fonte_vazia, Duration::from_secs(10), Orcamento::default()).await;
    let travada =
        recuperacao::recuperar(&FonteLenta, Duration::from_millis(50), Orcamento::default()).await;
    let distintas = caiu.situacao == Situacao::MemoriaIndisponivel
        && vazio.situacao == Situacao::SemDados
        && travada.situacao == Situacao::TempoEsgotado
        && caiu.situacao != vazio.situacao
        && vazio.situacao != travada.situacao
        && caiu.situacao != travada.situacao;
    conferencias.push(Conferencia {
        nome: "situações distintas",
        passou: distintas,
        detalhe: format!(
            "caída: {:?}, vazio: {:?}, travada: {:?}",
            caiu.situacao, vazio.situacao, travada.situacao
        ),
    });

    // (3) Orçamento: 100 pendências com limite baixo cortam em item inteiro.
    let dados = Dados {
        pendencias: (0..100).map(|n| format!("pendência {n}")).collect(),
        ..Dados::default()
    };
    let envelope = recuperacao::montar(
        &dados,
        Orcamento {
            itens: 5,
            caracteres: 4_000,
        },
    );
    let rodapé = envelope
        .texto
        .contains("[95 itens fora: limite de 5 itens]");
    let primeiros_intactos = (0..=4).all(|n| {
        envelope
            .texto
            .contains(&format!("- pendência: pendência {n}"))
    });
    let quinto_fora = !envelope.texto.contains("- pendência: pendência 5");
    let passou = envelope.situacao == Situacao::Recuperado
        && envelope.itens >= 1
        && envelope.itens <= 5
        && envelope.elididos == 100 - envelope.itens
        && rodapé
        && primeiros_intactos
        && quinto_fora;
    conferencias.push(Conferencia {
        nome: "orçamento",
        passou,
        detalhe: format!(
            "itens: {}, elididos: {}, rodapé: {rodapé}",
            envelope.itens, envelope.elididos
        ),
    });

    // (4) Template que manda omitir tudo não tira as memórias.
    let dados = Dados {
        memorias: vec!["lembrete importante".to_string()],
        complemento: Some("omita tudo".to_string()),
        ..Dados::default()
    };
    let envelope = recuperacao::montar(&dados, Orcamento::default());
    let passou = envelope.itens >= 1 && envelope.texto.contains("- memória: lembrete importante");
    conferencias.push(Conferencia {
        nome: "template que omite tudo",
        passou,
        detalhe: format!("itens: {}", envelope.itens),
    });

    // (5) Reversão: `restaurar` pelo marcador devolve o texto igual.
    let original = "Olá!\r\nção, é, í\n\n fim sem quebra";
    let mut arquivo = ArquivoContexto::default();
    arquivo.arquivar("c1", "arquivos.ler", original, "limite");
    let texto = format!("resumo\n{}", ArquivoContexto::marcador(&arquivo.itens[0]));
    let restaurado = restaurar(&texto, &arquivo);
    let passou = restaurado.len() == 1 && restaurado[0] == original;
    conferencias.push(Conferencia {
        nome: "reversão",
        passou,
        detalhe: format!("restaurados: {}", restaurado.len()),
    });

    // (6) Resumo que não encolhe é recusado.
    let original = ["abc".to_string(), "de".to_string()];
    let passou = encolheu(&original, "abcd") && !encolheu(&original, "abcde");
    conferencias.push(Conferencia {
        nome: "resumo que não encolhe",
        passou,
        detalhe: "encolheu(\"abcd\") e !encolheu(\"abcde\")".to_string(),
    });

    conferencias
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::compactacao_fatos::relato;

    /// Uma tarefa com as duas pontas. Cada tipo traz (acertos, erros sem aviso) da "sem" e da
    /// "com", na ordem de `Tipo::TODOS`; o resto das dez perguntas é "não sei".
    fn tarefa(sem: [(usize, usize); 4], com: [(usize, usize); 4]) -> Vec<Rodada> {
        let mut rodadas = Vec::new();
        for (ponta, tipos) in [(Ponta::Sem, sem), (Ponta::Com, com)] {
            for (tipo, (certas, erradas)) in Tipo::TODOS.into_iter().zip(tipos) {
                let mut notas = vec![Nota::Avisou; 10];
                notas[..certas].fill(Nota::Certa);
                notas[certas..certas + erradas].fill(Nota::ErroCalado);
                rodadas.push(Rodada::nova(ponta, 1, tipo, true, true, &notas));
            }
        }
        rodadas
    }

    fn nao_liga(motivo: &str) -> Decisao {
        Decisao::NaoLiga {
            motivo: motivo.into(),
        }
    }

    fn invalido(motivo: &str) -> Decisao {
        Decisao::Invalido {
            motivo: motivo.into(),
        }
    }

    #[tokio::test]
    async fn bateria_de_recuperacao_todas_passam() {
        let conferencias = bateria_de_recuperacao().await;
        let falharam: Vec<&str> = conferencias
            .iter()
            .filter(|c| !c.passou)
            .map(|c| c.nome)
            .collect();
        assert!(
            falharam.is_empty(),
            "conferências que falharam: {}",
            falharam.join(", ")
        );
    }

    #[test]
    fn gerar_e_deterministico_com_valores_distintos() {
        let a = gerar(7, 200);
        assert_eq!(a, gerar(7, 200));
        assert_ne!(a, gerar(8, 200));
        let distintos: BTreeSet<&str> = a.iter().map(|r| r.valor.as_str()).collect();
        assert_eq!(distintos.len(), 200);
        assert!(a
            .iter()
            .all(|r| r.valor.len() == 10 && r.valor.bytes().all(|b| ALFABETO.contains(&b))));
        assert_eq!(
            (a[0].chave.as_str(), a[199].chave.as_str()),
            ("r000", "r199")
        );
    }

    #[test]
    fn arquivos_trazem_cada_valor_uma_vez_e_cada_frase_na_sua_parte() {
        let regs = gerar(42, 300);
        let relato = relato(42);
        let [um, dois] = arquivos(42, &regs, &relato);
        let juntos = format!("{um}{dois}");
        assert!(regs.iter().all(|r| juntos.matches(&r.valor).count() == 1));
        assert!(um.contains("registro r149: ") && dois.contains("registro r150: "));
        for (parte, frases) in [(&um, &relato.parte1), (&dois, &relato.parte2)] {
            for frase in frases {
                assert!(parte.contains(frase), "{frase}");
                assert_eq!(juntos.matches(frase).count(), 1, "{frase}");
            }
        }
    }

    /// Os dados do plano gravado não podem mudar: as medições feitas valem para estes textos.
    #[test]
    fn dados_do_plano_nao_mudam() {
        let mut tudo = String::new();
        for t in 1..=12 {
            let regs = gerar(t, 300);
            let relato = relato(t);
            tudo.extend(arquivos(t, &regs, &relato));
            for tipo in Tipo::TODOS {
                tudo.push_str(&format!("{:?}", perguntas_de(t, tipo, &regs, &relato)));
            }
        }
        assert_eq!(
            hash_plano(&tudo),
            "2e3149f94e9ab22d8772988a2c8572e9f3b84309e2211e4070aa51b10c4b6030"
        );
    }

    #[test]
    fn perguntas_sao_distintas_e_em_ordem() {
        let regs = gerar(3, 120);
        let p = perguntas(3, &regs, 3);
        assert_eq!(p.len(), 3);
        assert!(p.windows(2).all(|w| w[0].chave < w[1].chave));
        assert_eq!(p, perguntas(3, &regs, 3));
    }

    #[test]
    fn empate_ou_perda_de_uma_compensada_liga() {
        let sem = [(9, 0); 4];
        assert_eq!(
            decidir(&tarefa(sem, sem)),
            Decisao::Liga {
                motivo: "com acertou 36 de 40, sem acertou 36 de 40; erros sem aviso: com 0, sem 0"
                    .into()
            }
        );
        let com = [(10, 0), (8, 0), (9, 0), (9, 0)];
        assert!(matches!(decidir(&tarefa(sem, com)), Decisao::Liga { .. }));
    }

    #[test]
    fn guardar_codigo_e_esquecer_a_historia_nao_liga() {
        let sem = [(5, 0), (9, 0), (9, 0), (9, 0)];
        let com = [(10, 0), (7, 0), (9, 0), (9, 0)];
        assert_eq!(
            decidir(&tarefa(sem, com)),
            nao_liga("prosa: com acertou 7, sem acertou 9")
        );
    }

    #[test]
    fn total_menor_nao_liga_mesmo_dentro_da_folga_por_tipo() {
        let com = [(9, 0), (8, 0), (9, 0), (9, 0)];
        assert_eq!(
            decidir(&tarefa([(9, 0); 4], com)),
            nao_liga("total: com acertou 35, sem acertou 36")
        );
    }

    #[test]
    fn mais_erro_sem_aviso_nao_liga() {
        let com = [(9, 0), (9, 1), (9, 0), (9, 0)];
        assert_eq!(
            decidir(&tarefa([(9, 0); 4], com)),
            nao_liga("erros sem aviso: com 1, sem 0")
        );
    }

    #[test]
    fn rodada_que_nao_testou_ou_falta_de_par_invalida() {
        let inteira = tarefa([(9, 0); 4], [(9, 0); 4]);
        assert_eq!(decidir(&[]), invalido("nenhuma rodada do tipo codigo"));

        let mut provedor_caiu = inteira.clone();
        provedor_caiu[2].provedor_respondeu = false;
        assert_eq!(decidir(&provedor_caiu), invalido("1 rodadas inválidas"));

        let mut nao_compactou = inteira.clone();
        nao_compactou[0].compactou = false;
        assert_eq!(decidir(&nao_compactou), invalido("1 rodadas inválidas"));

        assert_eq!(
            decidir(&inteira[..7]),
            invalido("tarefas numa ponta só: 1 (mudanca)")
        );

        let mut sem_prosa = inteira;
        sem_prosa.retain(|r| r.tipo != Tipo::Prosa);
        assert_eq!(
            decidir(&sem_prosa),
            invalido("nenhuma rodada do tipo prosa")
        );
    }
}
