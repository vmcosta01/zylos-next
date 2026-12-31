//! Adivinhador de especialistas (MoE) v1 por tabelas.
//!
//! Prevê, antes de rodar a camada `l` do token atual, quais especialistas
//! ela vai pedir, usando duas fontes:
//!
//! - (A) a escolha da camada `l - 1` do MESMO token (tabela de transição
//!   camada → camada: `contagem[l][e_anterior][e_seguinte]`);
//! - (B) a escolha da camada `l` do token ANTERIOR (contagem de repetição
//!   por camada: quantas vezes `e` escolhido em `t - 1` voltou em `t`).
//!
//! A tabela (A) é esparsa: para cada `(l, e_anterior)` guarda-se um
//! `Vec<(u16 especialista, u32 contagem)>` limitado aos `teto_vizinhos`
//! maiores. Quando cheio e chega um novo especialista, ele substitui o de
//! menor contagem só se o menor já tiver sido visto (regra do fantasma:
//! o novo entra com contagem 1 e substitui o menor se o menor for `<= 1`;
//! se o menor for `> 1`, o novo é descartado).

use std::fmt;

/// Configuração do adivinhador.
#[derive(Debug, Clone, PartialEq)]
pub struct ConfigAdivinho {
    /// Número de camadas MoE do modelo.
    pub camadas: usize,
    /// Número de especialistas por camada (até 65536).
    pub especialistas: usize,
    /// Quantos especialistas o roteador escolhe por token.
    pub k: usize,
    /// Máximo de vizinhos guardados por linha da tabela de transição.
    pub teto_vizinhos: usize,
    /// Peso da fonte (B) de repetição na nota de previsão.
    pub peso_repeticao: f32,
}

impl Default for ConfigAdivinho {
    fn default() -> Self {
        Self {
            camadas: 40,
            especialistas: 512,
            k: 8,
            teto_vizinhos: 32,
            peso_repeticao: 1.0,
        }
    }
}

/// Erros do adivinhador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroAdivinho {
    /// Configuração inválida.
    Config(String),
    /// Camada fora da faixa.
    Camada {
        /// Camada recebida.
        camada: usize,
        /// Número de camadas configurado.
        camadas: usize,
    },
    /// Especialista fora da faixa.
    Especialista {
        /// Especialista recebido.
        especialista: usize,
        /// Número de especialistas configurado.
        especialistas: usize,
    },
    /// A camada já foi aprendida neste token (chame `proximo_token` antes).
    CamadaRepetida {
        /// Camada repetida.
        camada: usize,
    },
}

impl fmt::Display for ErroAdivinho {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(mensagem) => write!(f, "configuração inválida: {mensagem}"),
            Self::Camada { camada, camadas } => {
                write!(f, "camada {camada} fora da faixa (0..{camadas})")
            }
            Self::Especialista {
                especialista,
                especialistas,
            } => write!(
                f,
                "especialista {especialista} fora da faixa (0..{especialistas})"
            ),
            Self::CamadaRepetida { camada } => {
                write!(f, "camada {camada} já aprendida neste token")
            }
        }
    }
}

impl std::error::Error for ErroAdivinho {}

/// Adivinhador de especialistas por tabelas.
pub struct Adivinho {
    config: ConfigAdivinho,
    /// Tabela (A): `transicoes[l][e_anterior]` é o mapa esparso de
    /// `(e_seguinte, contagem)`, limitado a `teto_vizinhos` entradas.
    transicoes: Vec<Vec<Vec<(u16, u32)>>>,
    /// Totais por linha da tabela (A): todas as transições vistas da linha,
    /// inclusive as que saíram da linha pelo teto (a nota é uma frequência real).
    totais: Vec<Vec<u32>>,
    /// Tabela (B): `repeticoes[l][e]` conta quantas vezes `e` escolhido no
    /// token anterior voltou no token atual.
    repeticoes: Vec<Vec<u32>>,
    /// Denominador da (B): quantas vezes `e` estava no token anterior quando a
    /// camada do token atual foi aprendida.
    vistos_antes: Vec<Vec<u32>>,
    /// Escolhas do token atual, por camada.
    atual: Vec<Vec<usize>>,
    /// Escolhas do token anterior, por camada.
    anterior: Vec<Vec<usize>>,
    /// Acertos acumulados por camada (interseção previstos × escolhidos).
    acertos: Vec<u64>,
    /// Pedidos acumulados por camada (tamanho de `previstos` somado).
    pedidos: Vec<u64>,
}

impl Adivinho {
    /// Cria um adivinhador com a configuração dada.
    ///
    /// Recusa `camadas == 0`, `especialistas == 0` ou `> 65536`,
    /// `k == 0` ou `k > especialistas` e `teto_vizinhos == 0`.
    pub fn novo(c: ConfigAdivinho) -> Result<Self, ErroAdivinho> {
        if c.camadas == 0 {
            return Err(ErroAdivinho::Config(
                "camadas deve ser maior que zero".to_owned(),
            ));
        }
        if c.especialistas == 0 {
            return Err(ErroAdivinho::Config(
                "especialistas deve ser maior que zero".to_owned(),
            ));
        }
        if c.especialistas > 65_536 {
            return Err(ErroAdivinho::Config(
                "especialistas deve ser no máximo 65536".to_owned(),
            ));
        }
        if c.k == 0 {
            return Err(ErroAdivinho::Config("k deve ser maior que zero".to_owned()));
        }
        if c.k > c.especialistas {
            return Err(ErroAdivinho::Config(
                "k não pode ser maior que especialistas".to_owned(),
            ));
        }
        if c.teto_vizinhos == 0 {
            return Err(ErroAdivinho::Config(
                "teto_vizinhos deve ser maior que zero".to_owned(),
            ));
        }
        Ok(Self {
            transicoes: vec![vec![Vec::new(); c.especialistas]; c.camadas],
            totais: vec![vec![0; c.especialistas]; c.camadas],
            repeticoes: vec![vec![0; c.especialistas]; c.camadas],
            vistos_antes: vec![vec![0; c.especialistas]; c.camadas],
            atual: vec![Vec::new(); c.camadas],
            anterior: vec![Vec::new(); c.camadas],
            acertos: vec![0; c.camadas],
            pedidos: vec![0; c.camadas],
            config: c,
        })
    }

    /// Valida uma camada.
    fn validar_camada(&self, camada: usize) -> Result<(), ErroAdivinho> {
        if camada >= self.config.camadas {
            return Err(ErroAdivinho::Camada {
                camada,
                camadas: self.config.camadas,
            });
        }
        Ok(())
    }

    /// Valida um especialista.
    fn validar_especialista(&self, especialista: usize) -> Result<(), ErroAdivinho> {
        if especialista >= self.config.especialistas {
            return Err(ErroAdivinho::Especialista {
                especialista,
                especialistas: self.config.especialistas,
            });
        }
        Ok(())
    }

    // peça solta: adivinhador de especialistas por tabelas (68.6), ainda não ligado ao servidor
    /// Registra a escolha real da camada para o token atual.
    ///
    /// Atualiza a tabela (A) com a escolha da camada anterior do mesmo
    /// token (se `camada > 0` e já houver) e a tabela (B) com a escolha da
    /// mesma camada no token anterior. Chame [`Adivinho::proximo_token`]
    /// entre tokens.
    pub fn aprender(&mut self, camada: usize, escolhidos: &[usize]) -> Result<(), ErroAdivinho> {
        self.validar_camada(camada)?;
        for &e in escolhidos {
            self.validar_especialista(e)?;
        }
        if !self.atual[camada].is_empty() {
            return Err(ErroAdivinho::CamadaRepetida { camada });
        }
        // Tabela (A): transição da camada anterior do mesmo token.
        if camada > 0 {
            let anteriores = self.atual[camada - 1].clone();
            for &e_anterior in &anteriores {
                for &e in escolhidos {
                    self.registrar_transicao(camada, e_anterior, e);
                }
            }
        }
        // Tabela (B): repetição da mesma camada no token anterior.
        for &e in &self.anterior[camada] {
            self.vistos_antes[camada][e] = self.vistos_antes[camada][e].saturating_add(1);
            if escolhidos.contains(&e) {
                self.repeticoes[camada][e] = self.repeticoes[camada][e].saturating_add(1);
            }
        }
        self.atual[camada] = escolhidos.to_vec();
        Ok(())
    }

    /// Registra uma transição `e_anterior -> e` na camada `camada`.
    ///
    /// Mantém no máximo `teto_vizinhos` entradas por linha. Quando a
    /// linha está cheia e chega um novo especialista, ele substitui o de
    /// menor contagem só se o menor já tiver sido visto (regra do fantasma:
    /// o novo entra com contagem 1 e substitui o menor se o menor for
    /// `<= 1`; se o menor for `> 1`, o novo é descartado).
    fn registrar_transicao(&mut self, camada: usize, e_anterior: usize, e: usize) {
        let linha = &mut self.transicoes[camada][e_anterior];
        if let Some(entrada) = linha.iter_mut().find(|(id, _)| *id as usize == e) {
            entrada.1 += 1;
            self.totais[camada][e_anterior] += 1;
            return;
        }
        if linha.len() < self.config.teto_vizinhos {
            linha.push((e as u16, 1));
            self.totais[camada][e_anterior] += 1;
            return;
        }
        // Linha cheia: procura o menor (empate: menor índice).
        let mut menor_pos = 0usize;
        for i in 1..linha.len() {
            if linha[i].1 < linha[menor_pos].1
                || (linha[i].1 == linha[menor_pos].1 && linha[i].0 < linha[menor_pos].0)
            {
                menor_pos = i;
            }
        }
        if linha[menor_pos].1 <= 1 {
            linha[menor_pos] = (e as u16, 1);
            self.totais[camada][e_anterior] += 1;
        }
    }

    // peça solta: adivinhador de especialistas por tabelas (68.6), ainda não ligado ao servidor
    /// Avança para o próximo token: o que era "atual" vira "anterior" e
    /// o atual fica vazio.
    pub fn proximo_token(&mut self) {
        std::mem::swap(&mut self.atual, &mut self.anterior);
        for camada in self.atual.iter_mut() {
            camada.clear();
        }
    }

    /// Taxa de repetição de `e` na camada: das vezes em que `e` estava na escolha
    /// do token anterior, a fração em que voltou no token seguinte.
    fn taxa_repeticao(&self, camada: usize, e: usize) -> f32 {
        let vistos = self.vistos_antes[camada][e];
        if vistos == 0 {
            return 0.0;
        }
        self.repeticoes[camada][e] as f32 / vistos as f32
    }

    // peça solta: adivinhador de especialistas por tabelas (68.6), ainda não ligado ao servidor
    /// Prevê os especialistas da camada `camada` do token atual.
    ///
    /// A nota de cada especialista é a soma, sobre os `e_anterior`
    /// escolhidos na camada `camada - 1` do token atual, de
    /// `contagem[e_anterior][e] / total[e_anterior]`, mais
    /// `peso_repeticao × taxa_repeticao(camada)` se `e` estava na escolha
    /// da camada no token anterior. Devolve os `quantos` de maior nota
    /// (empate: menor índice), só os de nota `> 0`; se não houver nada
    /// (início), devolve vazio.
    pub fn prever(&self, camada: usize, quantos: usize) -> Result<Vec<usize>, ErroAdivinho> {
        self.validar_camada(camada)?;
        // Notas montadas direto das linhas da tabela (k × teto_vizinhos somas);
        // o vetor de notas custa `especialistas` floats por chamada.
        let mut nota = vec![0.0f32; self.config.especialistas];
        if camada > 0 {
            for &e_anterior in &self.atual[camada - 1] {
                let total = self.totais[camada][e_anterior];
                if total > 0 {
                    for &(id, contagem) in &self.transicoes[camada][e_anterior] {
                        nota[id as usize] += contagem as f32 / total as f32;
                    }
                }
            }
        }
        for &e in &self.anterior[camada] {
            nota[e] += self.config.peso_repeticao * self.taxa_repeticao(camada, e);
        }
        let mut notas: Vec<(usize, f32)> = nota
            .into_iter()
            .enumerate()
            .filter(|&(_, n)| n > 0.0)
            .collect();
        notas.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        notas.truncate(quantos);
        Ok(notas.into_iter().map(|(e, _)| e).collect())
    }

    /// Acumula acertos (interseção) e pedidos por camada.
    pub fn conferir(&mut self, camada: usize, previstos: &[usize], escolhidos: &[usize]) {
        if camada >= self.config.camadas {
            return;
        }
        // Repetidos em `previstos` contam uma vez só (acerto nunca passa de 1).
        let mut unicos: Vec<usize> = previstos.to_vec();
        unicos.sort_unstable();
        unicos.dedup();
        let acertos = unicos.iter().filter(|p| escolhidos.contains(p)).count() as u64;
        self.acertos[camada] += acertos;
        self.pedidos[camada] += unicos.len() as u64;
    }

    /// Taxa de acerto da camada, ou `None` sem dados.
    pub fn acerto(&self, camada: usize) -> Option<f32> {
        if camada >= self.config.camadas || self.pedidos[camada] == 0 {
            return None;
        }
        Some(self.acertos[camada] as f32 / self.pedidos[camada] as f32)
    }

    /// `true` só quando já houve `>= amostras_minimas` pedidos e o
    /// acerto é `>= minimo` ("só ligar onde ganha").
    pub fn ligado(&self, camada: usize, minimo: f32, amostras_minimas: u64) -> bool {
        if camada >= self.config.camadas || self.pedidos[camada] < amostras_minimas {
            return false;
        }
        match self.acerto(camada) {
            Some(acerto) => acerto >= minimo,
            None => false,
        }
    }

    // peça solta: adivinhador de especialistas por tabelas (68.6), ainda não ligado ao servidor
    /// Limpa só o token atual/anterior; as tabelas ficam.
    pub fn zerar_conversa(&mut self) {
        for camada in self.atual.iter_mut() {
            camada.clear();
        }
        for camada in self.anterior.iter_mut() {
            camada.clear();
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// LCG determinístico (sem `rand`).
    struct Lcg(u64);

    impl Lcg {
        fn novo(semente: u64) -> Self {
            Self(semente)
        }

        fn proximo(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 33
        }

        fn abaixo(&mut self, limite: usize) -> usize {
            (self.proximo() % limite as u64) as usize
        }
    }

    fn config_pequena() -> ConfigAdivinho {
        ConfigAdivinho {
            camadas: 2,
            especialistas: 16,
            k: 1,
            teto_vizinhos: 4,
            peso_repeticao: 1.0,
        }
    }

    #[test]
    fn config_invalida_e_recusada() {
        assert!(Adivinho::novo(ConfigAdivinho {
            camadas: 0,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(ConfigAdivinho {
            especialistas: 0,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(ConfigAdivinho {
            especialistas: 65_537,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(ConfigAdivinho {
            k: 0,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(ConfigAdivinho {
            k: 17,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(ConfigAdivinho {
            teto_vizinhos: 0,
            ..config_pequena()
        })
        .is_err());
        assert!(Adivinho::novo(config_pequena()).is_ok());
    }

    #[test]
    fn camada_e_especialista_fora_da_faixa_dao_erro() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        assert!(a.aprender(2, &[1]).is_err());
        assert!(a.aprender(0, &[16]).is_err());
        assert!(a.aprender(0, &[1, 2, 99]).is_err());
        assert!(a.prever(2, 1).is_err());
        assert!(a.prever(0, 1).is_ok());
    }

    #[test]
    fn transicao_camada_1_e_camada_0_acerta_100_por_cento() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        // Aprende: camada 1 escolhe sempre {e+1} quando camada 0 escolhe {e}.
        for e in 0..16usize {
            a.aprender(0, &[e]).unwrap();
            a.aprender(1, &[(e + 1) % 16]).unwrap();
            a.proximo_token();
        }
        // Prevê a camada 1 a partir da camada 0 do token atual.
        for e in 0..16usize {
            a.aprender(0, &[e]).unwrap();
            let previstos = a.prever(1, 1).unwrap();
            assert_eq!(previstos, vec![(e + 1) % 16], "e={e}");
            a.proximo_token();
        }
    }

    #[test]
    fn repeticao_pura_usa_tabela_b() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        // Mesma escolha em todo token: camada 0 sempre {5}.
        for _ in 0..5 {
            a.aprender(0, &[5]).unwrap();
            a.proximo_token();
        }
        // Sem camada anterior, a previsão vem só da repetição.
        let previstos = a.prever(0, 1).unwrap();
        assert_eq!(previstos, vec![5]);
    }

    #[test]
    fn empate_devolve_menor_indice() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        // Camada 0 -> camada 1: {3} -> {7} e {3} -> {2}, com contagens iguais.
        a.aprender(0, &[3]).unwrap();
        a.aprender(1, &[7]).unwrap();
        a.proximo_token();
        a.aprender(0, &[3]).unwrap();
        a.aprender(1, &[2]).unwrap();
        a.proximo_token();
        // Agora a camada 0 escolhe {3} de novo: 2 e 7 empatam em nota.
        a.aprender(0, &[3]).unwrap();
        let previstos = a.prever(1, 2).unwrap();
        assert_eq!(previstos, vec![2, 7]);
    }

    #[test]
    fn teto_vizinhos_respeitado() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        // Camada 0 sempre {3}; camada 1 com especialistas distintos.
        for e in 0..16usize {
            a.aprender(0, &[3]).unwrap();
            a.aprender(1, &[e]).unwrap();
            a.proximo_token();
        }
        for linha in &a.transicoes[1] {
            assert!(linha.len() <= 4, "linha com {} entradas", linha.len());
        }
    }

    #[test]
    fn ligado_falso_com_poucas_amostras_e_verdadeiro_depois() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        assert!(!a.ligado(0, 0.5, 10));
        for _ in 0..10 {
            a.conferir(0, &[1, 2], &[1, 2]);
        }
        assert!(a.ligado(0, 0.5, 10));
        assert!(!a.ligado(0, 1.1, 10));
    }

    #[test]
    fn aleatorio_tem_acerto_proximo_do_aleatorio_e_nao_liga() {
        let mut a = Adivinho::novo(ConfigAdivinho {
            camadas: 2,
            especialistas: 64,
            k: 4,
            teto_vizinhos: 8,
            peso_repeticao: 1.0,
        })
        .unwrap();
        let mut lcg = Lcg::novo(42);
        for _ in 0..200 {
            let e0 = lcg.abaixo(64);
            let e1 = lcg.abaixo(64);
            a.aprender(0, &[e0]).unwrap();
            let previstos = a.prever(1, 4).unwrap();
            a.conferir(1, &previstos, &[e1]);
            a.aprender(1, &[e1]).unwrap();
            a.proximo_token();
        }
        let acerto = a.acerto(1).unwrap();
        // Aleatório puro: k/especialistas = 4/64 = 0.0625; aceita até 3×.
        assert!(acerto < 0.1875, "acerto {acerto} alto demais");
        assert!(!a.ligado(1, 0.5, 10));
    }

    #[test]
    fn zerar_conversa_nao_apaga_o_aprendido() {
        let mut a = Adivinho::novo(config_pequena()).unwrap();
        for e in 0..16usize {
            a.aprender(0, &[e]).unwrap();
            a.aprender(1, &[(e + 1) % 16]).unwrap();
            a.proximo_token();
        }
        a.zerar_conversa();
        // O token atual/anterior foi limpo, mas a tabela de transição fica.
        a.aprender(0, &[4]).unwrap();
        let previstos = a.prever(1, 1).unwrap();
        assert_eq!(previstos, vec![5]);
    }

    #[test]
    fn camada_aprendida_duas_vezes_no_mesmo_token_da_erro() {
        let mut a = Adivinho::novo(ConfigAdivinho {
            camadas: 2,
            especialistas: 8,
            k: 2,
            teto_vizinhos: 4,
            peso_repeticao: 1.0,
        })
        .unwrap();
        a.aprender(0, &[1, 2]).unwrap();
        assert_eq!(
            a.aprender(0, &[1, 2]),
            Err(ErroAdivinho::CamadaRepetida { camada: 0 })
        );
        a.proximo_token();
        assert!(a.aprender(0, &[1, 2]).is_ok());
    }

    #[test]
    fn repetidos_na_previsao_contam_uma_vez() {
        let mut a = Adivinho::novo(ConfigAdivinho {
            camadas: 1,
            especialistas: 8,
            k: 2,
            teto_vizinhos: 4,
            peso_repeticao: 1.0,
        })
        .unwrap();
        a.conferir(0, &[3, 3, 3], &[3, 4]);
        assert_eq!(a.acerto(0), Some(1.0));
    }

    #[test]
    fn taxa_de_repeticao_e_fracao_real() {
        let mut a = Adivinho::novo(ConfigAdivinho {
            camadas: 1,
            especialistas: 8,
            k: 1,
            teto_vizinhos: 4,
            peso_repeticao: 1.0,
        })
        .unwrap();
        // O 5 volta em 1 de 2 vezes; o 6 volta sempre.
        for escolha in [5usize, 5, 6, 6, 6] {
            a.aprender(0, &[escolha]).unwrap();
            a.proximo_token();
        }
        assert!((a.taxa_repeticao(0, 5) - 0.5).abs() < 1e-6);
        assert!((a.taxa_repeticao(0, 6) - 1.0).abs() < 1e-6);
    }
}
