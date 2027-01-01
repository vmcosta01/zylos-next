use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub const EM_VOO: u32 = 3;

pub struct Ritmo {
    enviados: BTreeMap<u32, Instant>,
    confirmado_ate: Option<u32>,
    media_ms: Option<f64>,
    menor_ms: Option<f64>,
    qualidade: u8,
    ultimo_ajuste: Option<Instant>,
}

impl Ritmo {
    pub fn novo() -> Self {
        Ritmo {
            enviados: BTreeMap::new(),
            confirmado_ate: None,
            media_ms: None,
            menor_ms: None,
            qualidade: 70,
            ultimo_ajuste: None,
        }
    }

    pub fn enviado(&mut self, numero: u32, agora: Instant) {
        self.enviados.insert(numero, agora);
    }

    pub fn visto(&mut self, numero: u32, agora: Instant) {
        // Ignora número já confirmado ou nunca enviado.
        if let Some(ate) = self.confirmado_ate {
            if numero <= ate {
                return;
            }
        }
        let inicio = match self.enviados.get(&numero) {
            Some(i) => *i,
            None => return,
        };
        let amostra = agora.saturating_duration_since(inicio).as_millis() as f64;
        // Confirma todos até numero.
        self.enviados.retain(|&n, _| n > numero);
        self.confirmado_ate = Some(numero);
        let media = self.media_ms.map_or(amostra, |m| (m * 3.0 + amostra) / 4.0);
        // O menor sobe devagar até a média: ao trocar o Wi-Fi pelos dados móveis, a distância
        // nova vira o normal em vez de prender a qualidade no piso.
        let menor = self
            .menor_ms
            .map_or(amostra, |m| (m + (media - m) * 0.05).min(amostra));
        self.media_ms = Some(media);
        self.menor_ms = Some(menor);
        self.ajustar(agora);
    }

    pub fn pode_enviar(&self) -> bool {
        (self.enviados.len() as u32) < EM_VOO
    }

    pub fn qualidade(&self) -> u8 {
        self.qualidade
    }

    pub fn intervalo(&self, parada_ha: Duration) -> Duration {
        if parada_ha >= Duration::from_secs(2) {
            Duration::from_millis(500)
        } else {
            Duration::from_millis(100)
        }
    }

    fn ajustar(&mut self, agora: Instant) {
        if let Some(ultimo) = self.ultimo_ajuste {
            if agora.saturating_duration_since(ultimo) < Duration::from_millis(250) {
                return;
            }
        }
        let (media, menor) = match (self.media_ms, self.menor_ms) {
            (Some(m), Some(n)) => (m, n),
            _ => return,
        };
        let fila = media - menor;
        if fila > 50.0 {
            self.qualidade = self.qualidade.saturating_sub(8).max(38);
            self.ultimo_ajuste = Some(agora);
        } else if fila < 20.0 {
            self.qualidade = self.qualidade.saturating_add(4).min(82);
            self.ultimo_ajuste = Some(agora);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::time::Duration;

    fn base() -> Instant {
        Instant::now()
    }

    fn ms(instant: Instant, n: u64) -> Instant {
        instant + Duration::from_millis(n)
    }

    #[test]
    fn para_no_terceiro_sem_confirmacao() {
        let mut r = Ritmo::novo();
        let t = base();
        assert!(r.pode_enviar());
        r.enviado(1, t);
        assert!(r.pode_enviar());
        r.enviado(2, t);
        assert!(r.pode_enviar());
        r.enviado(3, t);
        assert!(!r.pode_enviar());
    }

    #[test]
    fn confirmar_o_ultimo_libera_todos() {
        let mut r = Ritmo::novo();
        let t = base();
        r.enviado(1, t);
        r.enviado(2, t);
        r.enviado(3, t);
        assert!(!r.pode_enviar());
        r.visto(3, ms(t, 100));
        assert!(r.pode_enviar());
    }

    #[test]
    fn rede_piorando_baixa_ate_38_e_nao_pass() {
        let mut r = Ritmo::novo();
        let t = base();
        // Amostras crescentes: fila = média - menor fica > 50.
        let mut agora = t;
        for i in 0..20u32 {
            let numero = i + 1;
            r.enviado(numero, agora);
            agora = ms(agora, 100 + u64::from(i) * 20); // 100, 120, 140, ...
            r.visto(numero, agora);
            agora = ms(agora, 300); // respeita o intervalo de 250 ms
        }
        assert_eq!(r.qualidade(), 38);
    }

    #[test]
    fn rede_boa_e_distante_nao_baixa() {
        let mut r = Ritmo::novo();
        let t = base();
        let mut agora = t;
        for i in 0..10u32 {
            let numero = i + 1;
            r.enviado(numero, agora);
            agora = ms(agora, 240);
            r.visto(numero, agora);
            agora = ms(agora, 300);
        }
        // Todas as amostras iguais: fila = 0 < 20, qualidade sobe, nunca baixa.
        assert!(r.qualidade() > 70);
    }

    #[test]
    fn recupera_ate_82() {
        let mut r = Ritmo::novo();
        let t = base();
        // Primeiro derruba para o piso.
        let mut agora = t;
        for i in 0..20u32 {
            let numero = i + 1;
            r.enviado(numero, agora);
            agora = ms(agora, 100 + u64::from(i) * 20);
            r.visto(numero, agora);
            agora = ms(agora, 300);
        }
        assert_eq!(r.qualidade(), 38);
        // Depois a rede fica mais longe e estável: volta ao teto.
        for i in 0..60u32 {
            let numero = 21 + i;
            r.enviado(numero, agora);
            agora = ms(agora, 240);
            r.visto(numero, agora);
            agora = ms(agora, 300);
        }
        assert_eq!(r.qualidade(), 82);
    }

    #[test]
    fn no_maximo_4_ajustes_por_segundo() {
        let mut r = Ritmo::novo();
        let t = base();
        // Dez confirmações iguais em 100 ms: só a primeira ajusta (+4).
        for i in 0..10u32 {
            r.enviado(i + 1, ms(t, u64::from(i) * 10));
            r.visto(i + 1, ms(t, u64::from(i) * 10 + 10));
        }
        assert_eq!(r.qualidade(), 74);
        r.enviado(11, ms(t, 400));
        r.visto(11, ms(t, 410));
        assert_eq!(r.qualidade(), 78);
    }

    #[test]
    fn confirmacao_inventada_nao_muda_nada() {
        let mut r = Ritmo::novo();
        let t = base();
        r.enviado(1, t);
        r.visto(1, ms(t, 100));
        let q = r.qualidade();
        r.visto(99, ms(t, 200));
        assert_eq!(r.qualidade(), q);
        // Já confirmado também não muda.
        r.visto(1, ms(t, 300));
        assert_eq!(r.qualidade(), q);
    }

    #[test]
    fn intervalo_parado() {
        let r = Ritmo::novo();
        assert_eq!(
            r.intervalo(Duration::from_millis(100)),
            Duration::from_millis(100)
        );
        assert_eq!(
            r.intervalo(Duration::from_secs(2)),
            Duration::from_millis(500)
        );
        assert_eq!(
            r.intervalo(Duration::from_secs(10)),
            Duration::from_millis(500)
        );
    }
}
