//! A disputa entre o original e a mudança (F98.1 e F98.2), sem rodar nada: [`Disputa::vez`] diz
//! quem mede agora e [`Disputa::anotar`] recebe a medida e decide. Quem roda é o laço noturno, a
//! ferramenta dos bots ou o comando `zylos-medicao comparar`.

use serde::{Deserialize, Serialize};

use crate::estatistica::mediana;
use crate::prova::{
    julgar, nota_serve, posicao_da_mudanca, resumir, Parecer, Regras, Resumo, Rodada, Sentido,
};
use crate::resultado::Regua;

/// Quem mede agora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vez {
    /// O original.
    Original,
    /// A mudança.
    Mudanca,
}

/// Uma medida.
#[derive(Debug, Clone, PartialEq)]
pub struct Amostra {
    /// A nota, maior que zero.
    pub nota: f64,
    /// Pico de memória, em KB, quando dá para saber.
    pub pico_kb: Option<u64>,
    /// O resultado a conferir; não é lido quando a disputa não confere.
    pub resultado: String,
}

/// Quando parar de medir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ate {
    /// Até decidir.
    Decidir,
    /// Até decidir, mas sem desistir antes das rodadas mínimas: para saber se não piorou.
    DecidirSemDesistirCedo,
    /// As rodadas mínimas, todas: mede o ruído com o mesmo código nos dois lados.
    Calibrar,
}

/// Uma comparação que chegou ao fim.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Comparacao {
    /// As notas de cada rodada.
    pub rodadas: Vec<Rodada>,
    /// O resumo delas.
    pub resumo: Resumo,
    /// A decisão.
    pub parecer: Parecer,
    /// Nota mediana da mudança.
    pub nota: f64,
    /// Nota mediana do original.
    pub nota_original: f64,
    /// Maior pico de memória do original e da mudança, em KB.
    pub pico_kb: [Option<u64>; 2],
}

/// O que fazer depois de uma medida.
#[derive(Debug, Clone, PartialEq)]
pub enum Passo {
    /// Medir a próxima [`Disputa::vez`].
    Segue,
    /// A mudança deu outro resultado: acabou.
    ResultadoMudou(String),
    /// Decidido.
    Fim(Comparacao),
}

/// As rodadas em andamento.
pub struct Disputa<'a> {
    regras: Regras,
    sentido: Sentido,
    semente: u64,
    ate: Ate,
    conferencia: Option<(&'a mut Option<Regua>, f64)>,
    rodadas: Vec<Rodada>,
    pico_kb: [Option<u64>; 2],
    originais: Vec<Amostra>,
    mudanca: Option<Amostra>,
}

impl<'a> Disputa<'a> {
    /// Uma disputa que só olha a nota.
    pub fn nova(regras: Regras, sentido: Sentido, semente: u64, ate: Ate) -> Self {
        Disputa {
            regras,
            sentido,
            semente,
            ate,
            conferencia: None,
            rodadas: Vec::new(),
            pico_kb: [None, None],
            originais: Vec::new(),
            mudanca: None,
        }
    }

    /// Exige o mesmo resultado. `regua` pode vir vazia: ela aprende com os originais, e serve
    /// para a próxima disputa com o mesmo original.
    pub fn conferindo(mut self, regua: &'a mut Option<Regua>, tolerancia: f64) -> Self {
        self.conferencia = Some((regua, tolerancia));
        self
    }

    /// Quem mede agora.
    pub fn vez(&self) -> Vez {
        let medidas = self.originais.len() + usize::from(self.mudanca.is_some());
        if medidas == posicao_da_mudanca(self.semente, self.rodadas.len() as u32) {
            Vez::Mudanca
        } else {
            Vez::Original
        }
    }

    /// Recebe a medida de quem estava na [`Disputa::vez`]. `Err` é defeito do original ou da
    /// medição, que invalida a disputa inteira.
    pub fn anotar(&mut self, a: Amostra) -> Result<Passo, String> {
        if !nota_serve(a.nota) {
            return Err(format!(
                "a nota {} não serve para comparar: precisa ser maior que zero",
                a.nota
            ));
        }
        let vez = self.vez();
        let pico = &mut self.pico_kb[usize::from(vez == Vez::Mudanca)];
        *pico = (*pico).max(a.pico_kb);
        match vez {
            Vez::Original => self.originais.push(a),
            Vez::Mudanca => self.mudanca = Some(a),
        }
        let [_, _] = self.originais.as_slice() else {
            return Ok(Passo::Segue);
        };
        let Some(mudanca) = self.mudanca.take() else {
            return Ok(Passo::Segue);
        };
        let originais = std::mem::take(&mut self.originais);
        self.rodadas.push(Rodada {
            originais: [originais[0].nota, originais[1].nota],
            mudanca: mudanca.nota,
        });
        if let Some(motivo) = self.conferir(originais, &mudanca.resultado)? {
            return Ok(Passo::ResultadoMudou(motivo));
        }
        Ok(self.decidir())
    }

    /// `Some`: o que mudou no resultado.
    fn conferir(
        &mut self,
        originais: Vec<Amostra>,
        mudanca: &str,
    ) -> Result<Option<String>, String> {
        let Some((regua, tolerancia)) = &mut self.conferencia else {
            return Ok(None);
        };
        let textos: Vec<String> = originais.into_iter().map(|o| o.resultado).collect();
        let r = match regua {
            Some(r) => {
                for t in &textos {
                    r.alargar(t)?;
                }
                r
            }
            None => regua.insert(Regua::aprender(textos, *tolerancia)?),
        };
        match r.conferir(mudanca) {
            Ok(()) => Ok(None),
            // Na calibragem os dois lados têm o mesmo código: é o original que varia.
            Err(_) if self.ate == Ate::Calibrar => r.alargar(mudanca).map(|()| None),
            Err(motivo) => Ok(Some(motivo)),
        }
    }

    fn decidir(&self) -> Passo {
        let parecer = julgar(&self.rodadas, self.sentido, &self.regras);
        let no_minimo = self.rodadas.len() as u32 >= self.regras.minimo;
        let parar = match self.ate {
            Ate::Calibrar => no_minimo,
            Ate::Decidir => parecer != Parecer::Continuar,
            Ate::DecidirSemDesistirCedo => parecer != Parecer::Continuar && no_minimo,
        };
        if !parar {
            return Passo::Segue;
        }
        let meio = |v: Vec<f64>| mediana(&v).unwrap_or(f64::NAN);
        Passo::Fim(Comparacao {
            resumo: resumir(&self.rodadas, self.sentido),
            parecer,
            nota: meio(self.rodadas.iter().map(|r| r.mudanca).collect()),
            nota_original: meio(self.rodadas.iter().flat_map(|r| r.originais).collect()),
            pico_kb: self.pico_kb,
            rodadas: self.rodadas.clone(),
        })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn correr(mut d: Disputa, original: (f64, &str), mudanca: (f64, &str)) -> Passo {
        loop {
            let (nota, resultado) = match d.vez() {
                Vez::Original => original,
                Vez::Mudanca => mudanca,
            };
            let a = Amostra {
                nota,
                pico_kb: Some(nota as u64),
                resultado: resultado.into(),
            };
            match d.anotar(a).unwrap() {
                Passo::Segue => {}
                fim => return fim,
            }
        }
    }

    fn disputa<'a>(ate: Ate) -> Disputa<'a> {
        Disputa::nova(Regras::default(), Sentido::Menor, 7, ate)
    }

    #[test]
    fn mudanca_mais_rapida_com_o_mesmo_resultado_e_provada() {
        let mut regua = None;
        let d = disputa(Ate::Decidir).conferindo(&mut regua, 0.0);
        let Passo::Fim(c) = correr(d, (100.0, "42"), (50.0, "42")) else {
            panic!("não chegou ao fim");
        };
        assert_eq!(c.parecer, Parecer::Provada);
        assert_eq!((c.nota_original, c.nota), (100.0, 50.0));
        assert_eq!(c.pico_kb, [Some(100), Some(50)]);
        assert_eq!(c.rodadas.len(), 7);
        assert!(regua.is_some());
    }

    #[test]
    fn mais_rapida_com_outro_resultado_para_na_primeira_rodada() {
        let mut regua = None;
        let d = disputa(Ate::Decidir).conferindo(&mut regua, 0.0);
        let p = correr(d, (100.0, "42"), (1.0, "41"));
        assert!(matches!(p, Passo::ResultadoMudou(_)), "{p:?}");
    }

    #[test]
    fn mesmo_codigo_nos_dois_lados_nao_e_provado() {
        let Passo::Fim(c) = correr(disputa(Ate::Decidir), (100.0, ""), (100.0, "x")) else {
            panic!("não chegou ao fim");
        };
        assert!(matches!(c.parecer, Parecer::NaoProvada { .. }), "{c:?}");
    }

    /// Um soluço da máquina na primeira rodada derruba a mudança boa, menos neste modo.
    #[test]
    fn soluco_na_primeira_rodada_nao_decide_sem_desistir_cedo() {
        let parecer = |ate| {
            let mut d = disputa(ate);
            let mut soluco = true;
            loop {
                let nota = match d.vez() {
                    Vez::Original => 100.0,
                    Vez::Mudanca if std::mem::take(&mut soluco) => 300.0,
                    Vez::Mudanca => 50.0,
                };
                let a = Amostra {
                    nota,
                    pico_kb: None,
                    resultado: String::new(),
                };
                if let Passo::Fim(c) = d.anotar(a).unwrap() {
                    return (c.parecer, c.rodadas.len());
                }
            }
        };
        assert_eq!(parecer(Ate::Decidir).1, 1);
        assert_eq!(parecer(Ate::DecidirSemDesistirCedo), (Parecer::Provada, 21));
    }

    #[test]
    fn nota_zero_invalida_a_disputa() {
        let a = Amostra {
            nota: 0.0,
            pico_kb: None,
            resultado: String::new(),
        };
        assert!(disputa(Ate::Decidir).anotar(a).is_err());
    }
}
