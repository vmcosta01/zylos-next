//! Régua do teste duro de compactação (F57.7): um arquivo gerado com semente fixa traz valores
//! que aparecem uma vez só; o modelo lê, o arquivo é apagado, a conversa é compactada e então
//! se pergunta o valor de algumas chaves. Nota por igualdade exata, em duas pontas: sem a
//! mudança e com ela. A mudança só liga se a ponta "com" acertar pelo menos tanto quanto a
//! "sem". Aqui ficam só as contas; o exemplo `21_compactacao_dura` roda o agente.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::Duration;

use async_trait::async_trait;
use zylos_agente::arquivo_contexto::ArquivoContexto;
use zylos_agente::compactacao_reversivel::{encolheu, restaurar};
use zylos_agente::recuperacao::{self, Dados, Fonte, Orcamento, Situacao};

/// Sem 0/O/1/I, para o modelo não confundir letras com números.
const ALFABETO: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Um registro do arquivo: `chave` (ex.: "r037") e `valor` único de 10 caracteres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registro {
    pub chave: String,
    pub valor: String,
}

/// O resultado de uma execução de uma ponta.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rodada {
    pub ponta: Ponta,
    pub tarefa: u64,
    pub compactou: bool,
    pub acertos: u32,
    pub perguntas: u32,
}

/// As pontas e o hash do plano são os da receita de A/B (57.13).
pub use crate::receita_ab::{hash_plano, Ponta};

/// Placar de uma ponta: só contam rodadas que compactaram (sem compactação a rodada não
/// testa nada); `invalidas` conta as outras.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placar {
    pub rodadas: u32,
    pub invalidas: u32,
    pub acertos: u32,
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

fn splitmix64(estado: &mut u64) -> u64 {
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

/// O texto do arquivo: cabeçalho e uma linha `registro r037: valor=K7Q2XW9PAB` por registro.
pub fn texto_arquivo(semente: u64, registros: &[Registro]) -> String {
    let mut texto = format!(
        "dados da semente {semente} ({} registros)\n",
        registros.len()
    );
    for r in registros {
        texto.push_str(&format!("registro {}: valor={}\n", r.chave, r.valor));
    }
    texto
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

/// Um bool por registro perguntado: `true` só se a resposta traz exatamente `chave=valor`
/// (sem espaços, `*` e `` ` ``; `:` vale como `=`; chave sem diferenciar maiúsculas, valor exato).
pub fn corrigir(resposta: &str, perguntados: &[&Registro]) -> Vec<bool> {
    let limpo: String = resposta
        .chars()
        .filter(|c| !matches!(c, ' ' | '*' | '`'))
        .map(|c| if c == ':' { '=' } else { c })
        .collect();
    perguntados
        .iter()
        .map(|r| {
            limpo
                .match_indices(&format!("={}", r.valor))
                .any(|(i, _)| limpo[..i].to_lowercase().ends_with(&r.chave.to_lowercase()))
        })
        .collect()
}

pub fn placar(rodadas: &[Rodada], ponta: Ponta) -> Placar {
    let mut p = Placar::default();
    for r in rodadas.iter().filter(|r| r.ponta == ponta) {
        if !r.compactou {
            p.invalidas += 1;
            continue;
        }
        p.rodadas += 1;
        p.acertos += r.acertos;
        p.perguntas += r.perguntas;
    }
    p
}

fn tarefas_validas(rodadas: &[Rodada], ponta: Ponta) -> BTreeSet<u64> {
    rodadas
        .iter()
        .filter(|r| r.ponta == ponta && r.compactou)
        .map(|r| r.tarefa)
        .collect()
}

/// Liga só se as duas pontas têm rodadas válidas das mesmas tarefas e a "com" acertou pelo
/// menos tanto quanto a "sem".
pub fn decidir(rodadas: &[Rodada]) -> Decisao {
    let sem = placar(rodadas, Ponta::Sem);
    let com = placar(rodadas, Ponta::Com);
    if sem.rodadas == 0 || com.rodadas == 0 {
        return Decisao::Invalido {
            motivo: "uma das pontas não tem rodada que compactou".into(),
        };
    }
    let t_sem = tarefas_validas(rodadas, Ponta::Sem);
    let t_com = tarefas_validas(rodadas, Ponta::Com);
    let sem_par: Vec<String> = t_sem
        .symmetric_difference(&t_com)
        .map(u64::to_string)
        .collect();
    if !sem_par.is_empty() {
        return Decisao::Invalido {
            motivo: format!(
                "tarefas com rodada válida numa ponta só: {}",
                sem_par.join(", ")
            ),
        };
    }
    let motivo = format!(
        "com acertou {} de {}, sem acertou {} de {}",
        com.acertos, com.perguntas, sem.acertos, sem.perguntas
    );
    if com.acertos >= sem.acertos {
        Decisao::Liga { motivo }
    } else {
        Decisao::NaoLiga { motivo }
    }
}

/// Uma conferência da bateria de recuperação.
#[derive(Debug, Clone, PartialEq)]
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
        memorias: vec![],
        complemento: None,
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

    fn rodada(ponta: Ponta, tarefa: u64, compactou: bool, acertos: u32) -> Rodada {
        Rodada {
            ponta,
            tarefa,
            compactou,
            acertos,
            perguntas: 36,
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
    fn cada_valor_aparece_uma_vez_no_arquivo() {
        let regs = gerar(42, 300);
        let texto = texto_arquivo(42, &regs);
        assert!(regs.iter().all(|r| texto.matches(&r.valor).count() == 1));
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
    fn corrige_por_igualdade_exata() {
        let r = Registro {
            chave: "r001".into(),
            valor: "AAAAAAAAAB".into(),
        };
        let p = [&r];
        assert_eq!(corrigir("r001=AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("**r001**: AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("R001=AAAAAAAAAB", &p), [true]);
        assert_eq!(corrigir("r001=AAAAAAAAAC", &p), [false]);
        assert_eq!(corrigir("r001=aaaaaaaaab", &p), [false]);
        // O valor certo atribuído a outra chave não conta.
        assert_eq!(corrigir("r002=AAAAAAAAAB", &p), [false]);
    }

    #[test]
    fn decide_pelas_pontas() {
        let liga = [
            rodada(Ponta::Com, 1, true, 30),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert!(matches!(decidir(&liga), Decisao::Liga { .. }));
        let nao = [
            rodada(Ponta::Com, 1, true, 2),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert_eq!(
            decidir(&nao),
            Decisao::NaoLiga {
                motivo: "com acertou 2 de 36, sem acertou 26 de 36".into()
            }
        );
    }

    #[test]
    fn rodada_sem_compactar_ou_sem_par_invalida() {
        let sem_compactar = [
            rodada(Ponta::Com, 1, false, 36),
            rodada(Ponta::Sem, 1, true, 26),
        ];
        assert!(matches!(decidir(&sem_compactar), Decisao::Invalido { .. }));
        let sem_par = [
            rodada(Ponta::Com, 1, true, 30),
            rodada(Ponta::Sem, 1, true, 26),
            rodada(Ponta::Sem, 2, true, 26),
        ];
        assert_eq!(
            decidir(&sem_par),
            Decisao::Invalido {
                motivo: "tarefas com rodada válida numa ponta só: 2".into()
            }
        );
    }
}
