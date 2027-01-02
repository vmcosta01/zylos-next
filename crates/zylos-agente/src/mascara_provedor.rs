//! Filtro de dados sensíveis antes do provedor (F35.7).
//!
//! [`CerebroMascarado`] envolve qualquer [`Cerebro`]: o que vai ao provedor (instruções,
//! mensagens, argumentos de chamadas antigas e resultados de ferramentas) passa pela
//! [`Mascara`]; a resposta volta com as marcas trocadas pelos valores, só aqui na máquina.
//! O histórico da execução continua com os valores de verdade: só a cópia enviada muda.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use zylos_egress::anonimizar::Anonimizador;
use zylos_egress::mascara::Mascara;
use zylos_egress::varredura::Segredos;
use zylos_pensar::conversa::{
    ChamadaFerramenta, DefinicaoFerramenta, Mensagem, Parte, RespostaConversa,
};
use zylos_pensar::linguas::ErroProvedor;

use crate::cerebro::Cerebro;

/// Liga por padrão. `ZYLOS_MASCARAR_PROVEDOR=0` desliga (para depurar com o provedor).
pub fn ligado_no_ambiente() -> bool {
    !matches!(
        std::env::var("ZYLOS_MASCARAR_PROVEDOR")
            .ok()
            .as_deref()
            .map(str::trim),
        Some("0") | Some("nao") | Some("não") | Some("false")
    )
}

pub struct CerebroMascarado {
    dentro: Arc<dyn Cerebro>,
    mascara: Mutex<Mascara>,
    /// 89.6: o número de processo, sempre. F66.11: em segredo, também partes e OAB.
    anonimizador: Mutex<Anonimizador>,
    /// `false` com `ZYLOS_MASCARAR_PROVEDOR=0`: não troca nada, mas a trava do número de
    /// processo (63.10) continua valendo.
    mascarar: bool,
    /// F110.4: quem responde no lugar deste, que é de fora, quando o cliente não sai do PC.
    no_lugar: Option<Arc<dyn Cerebro>>,
}

/// Quem troca valores por marcas: a máscara da 35.7 e o anonimizador da 66.11.
trait Mascarador {
    fn texto(&mut self, t: &str) -> String;
    fn json(&mut self, v: &serde_json::Value) -> serde_json::Value;
}

impl Mascarador for Mascara {
    fn texto(&mut self, t: &str) -> String {
        self.mascarar(t)
    }
    fn json(&mut self, v: &serde_json::Value) -> serde_json::Value {
        self.mascarar_json(v)
    }
}

impl Mascarador for Anonimizador {
    fn texto(&mut self, t: &str) -> String {
        self.mascarar(t)
    }
    fn json(&mut self, v: &serde_json::Value) -> serde_json::Value {
        self.mascarar_json(v)
    }
}

impl CerebroMascarado {
    pub fn novo(dentro: Arc<dyn Cerebro>, segredos: Segredos) -> Self {
        CerebroMascarado {
            dentro,
            mascara: Mutex::new(Mascara::nova(segredos)),
            anonimizador: Mutex::new(Anonimizador::novo()),
            mascarar: true,
            no_lugar: None,
        }
    }

    /// Sempre envolve. Se [`ligado_no_ambiente`] for falso, só a máscara desliga.
    pub fn envolver(dentro: Arc<dyn Cerebro>, segredos: Segredos) -> Arc<dyn Cerebro> {
        Self::envolver_ajudante(dentro, segredos, None)
    }

    /// O resumo, o juiz e o revisor: com um cliente que não sai do PC, o principal faz o
    /// trabalho deles, e é ele quem recusa se também for de fora.
    pub fn envolver_ajudante(
        dentro: Arc<dyn Cerebro>,
        segredos: Segredos,
        principal: Option<Arc<dyn Cerebro>>,
    ) -> Arc<dyn Cerebro> {
        let mut c = Self::novo(dentro, segredos);
        c.no_lugar = principal;
        if !ligado_no_ambiente() {
            tracing::warn!(
                "ZYLOS_MASCARAR_PROVEDOR=0: segredos e documentos vão ao provedor sem máscara"
            );
            c.mascarar = false;
        }
        Arc::new(c)
    }

    /// 63.10: número de processo não sai desta máquina (confere o que vai mesmo sair).
    fn exigir_local(&self, sistema: &str, mensagens: &[Mensagem]) -> Result<(), ErroProvedor> {
        if self.dentro.local() {
            return Ok(());
        }
        let tudo = format!(
            "{sistema}\n{}",
            serde_json::to_string(mensagens).unwrap_or_default()
        );
        zylos_egress::processo::exigir_local(&tudo, false)
            .map_err(|motivo| ErroProvedor::RespostaEstranha { motivo })
    }

    /// Quantos valores diferentes já foram escondidos do provedor nesta execução.
    #[cfg(test)]
    pub fn quantos_mascarados(&self) -> usize {
        self.mascara.lock().map(|m| m.quantos()).unwrap_or(0)
    }
}

fn mascarar_partes(m: &mut dyn Mascarador, partes: &[Parte]) -> Vec<Parte> {
    partes
        .iter()
        .map(|p| match p {
            Parte::Texto { texto } => Parte::Texto {
                texto: m.texto(texto),
            },
            Parte::Raciocinio {
                texto,
                assinatura,
                cifrado,
                origem,
            } => Parte::Raciocinio {
                texto: m.texto(texto),
                assinatura: assinatura.clone(),
                cifrado: cifrado.clone(),
                origem: origem.clone(),
            },
            outra => outra.clone(),
        })
        .collect()
}

fn mascarar_mensagem(m: &mut dyn Mascarador, msg: &Mensagem) -> Mensagem {
    match msg {
        Mensagem::Usuario { partes } => Mensagem::Usuario {
            partes: mascarar_partes(m, partes),
        },
        Mensagem::Assistente { partes, chamadas } => Mensagem::Assistente {
            partes: mascarar_partes(m, partes),
            chamadas: chamadas
                .iter()
                .map(|c| ChamadaFerramenta {
                    id: c.id.clone(),
                    nome: c.nome.clone(),
                    argumentos: m.json(&c.argumentos),
                })
                .collect(),
        },
        Mensagem::ResultadoFerramenta {
            id_chamada,
            partes,
            erro,
        } => Mensagem::ResultadoFerramenta {
            id_chamada: id_chamada.clone(),
            partes: mascarar_partes(m, partes),
            erro: *erro,
        },
    }
}

#[async_trait]
impl Cerebro for CerebroMascarado {
    fn provedor(&self) -> &str {
        self.dentro.provedor()
    }

    fn modelo(&self) -> &str {
        self.dentro.modelo()
    }

    fn local(&self) -> bool {
        self.dentro.local()
    }

    fn aumentar_saida(&self) -> bool {
        self.dentro.aumentar_saida()
    }

    fn trocar_modelo(&self) -> bool {
        self.dentro.trocar_modelo()
    }

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        // F110.4: antes das máscaras, que poderiam esconder o nome e deixar o resto sair.
        if zylos_egress::reservado::conferir_com(|| tudo(sistema, mensagens)) {
            // Fora de uma execução não há onde guardar: vale para este pedido.
            let pedido = async {
                match &self.no_lugar {
                    Some(p) if !self.dentro.local() => {
                        p.pensar(sistema, mensagens, ferramentas).await
                    }
                    _ => self.pensar_mascarado(sistema, mensagens, ferramentas).await,
                }
            };
            return zylos_egress::reservado::na_execucao(Arc::new(true.into()), pedido).await;
        }
        self.pensar_mascarado(sistema, mensagens, ferramentas).await
    }
}

/// Tudo o que um pedido leva ao modelo.
pub(crate) fn tudo(sistema: &str, mensagens: &[Mensagem]) -> String {
    let mensagens = serde_json::to_string(mensagens).unwrap_or_default();
    format!("{sistema}\n{mensagens}")
}

impl CerebroMascarado {
    async fn pensar_mascarado(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        if !self.mascarar {
            self.exigir_local(sistema, mensagens)?;
            return self.dentro.pensar(sistema, mensagens, ferramentas).await;
        }
        let (sistema, mensagens) = {
            let mut m = self.mascara.lock().unwrap_or_else(|e| e.into_inner());
            // Aprende as etiquetas de tudo antes de mascarar: uma etiqueta pode vir
            // numa mensagem posterior à que repete o nome.
            m.aprender(sistema);
            m.aprender_json(&serde_json::to_value(mensagens).unwrap_or_default());
            let s = m.mascarar(sistema);
            let ms: Vec<Mensagem> = mensagens
                .iter()
                .map(|x| mascarar_mensagem(&mut *m, x))
                .collect();
            (s, ms)
        };
        // 89.6: o número de processo vira marca para todo modelo de fora. F66.11: em segredo,
        // também partes e OAB, até para o modelo local, e a barreira final recusa o envio se
        // algum valor original reaparecer.
        let (sistema, mensagens) = {
            let mut a = self.anonimizador.lock().unwrap_or_else(|e| e.into_inner());
            // No JSON a quebra de linha vira `\n`, e o "n" colado em "Autor:" esconderia o rótulo.
            let tudo = format!(
                "{sistema}\n{}",
                serde_json::to_string(&mensagens).unwrap_or_default()
            )
            .replace("\\n", "\n")
            .replace("\\r", "\n")
            .replace("\\t", "\t");
            let em_segredo = a.observar(&tudo);
            if em_segredo || !self.dentro.local() {
                let s = a.mascarar(&sistema);
                let ms: Vec<Mensagem> = mensagens
                    .iter()
                    .map(|x| mascarar_mensagem(&mut *a, x))
                    .collect();
                let saindo = format!("{s}\n{}", serde_json::to_string(&ms).unwrap_or_default());
                if em_segredo && a.vazou(&saindo) {
                    return Err(ErroProvedor::RespostaEstranha {
                        motivo: "processo em segredo: um dado da parte ia sair sem máscara; \
                                 o envio foi recusado"
                            .into(),
                    });
                }
                if em_segredo {
                    tracing::info!(mascarados = ?a.registro(), "processo em segredo: anonimizado");
                }
                (s, ms)
            } else {
                (sistema, mensagens)
            }
        };
        // 63.10 depois das máscaras: o que sobrou sem marca (num bloco que volta ao provedor
        // como veio, por exemplo) só vai a modelo local.
        self.exigir_local(&sistema, &mensagens)?;
        let mut r = self
            .dentro
            .pensar(&sistema, &mensagens, ferramentas)
            .await?;
        let m = self.mascara.lock().unwrap_or_else(|e| e.into_inner());
        let a = self.anonimizador.lock().unwrap_or_else(|e| e.into_inner());
        for p in r.partes.iter_mut() {
            match p {
                Parte::Texto { texto } => {
                    *texto = m.desmascarar(&a.desmascarar(texto));
                }
                // F66.11: o raciocínio aparece na tela; também volta com os dados reais.
                Parte::Raciocinio { texto, .. } => {
                    *texto = m.desmascarar(&a.desmascarar(texto));
                }
                // Bloco volta ao provedor como veio (não aparece na tela).
                Parte::Imagem { .. } | Parte::Bloco { .. } => {}
            }
        }
        for c in r.chamadas.iter_mut() {
            c.argumentos = m.desmascarar_json(&a.desmascarar_json(&c.argumentos));
        }
        Ok(r)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::MotivoParada;

    /// Provedor falso: guarda tudo o que recebeu e pede `formulario.enviar` com a primeira
    /// marca que viu (como um modelo de verdade faria).
    struct Gravador {
        visto: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl Cerebro for Gravador {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "falso"
        }
        async fn pensar(
            &self,
            sistema: &str,
            mensagens: &[Mensagem],
            _f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            let tudo = format!("{sistema}\n{}", serde_json::to_string(mensagens).unwrap());
            let marcas: Vec<String> = tudo
                .match_indices("[[")
                .filter_map(|(i, _)| tudo[i..].find("]]").map(|f| tudo[i..i + f + 2].to_string()))
                .collect();
            self.visto.lock().unwrap().push(tudo);
            Ok(RespostaConversa {
                partes: vec![Parte::texto(format!("vou usar {}", marcas.join(" ")))],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "formulario.enviar".into(),
                    argumentos: json!({ "valores": marcas }),
                }],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            })
        }
    }

    /// Provedor falso que responde com um raciocínio contendo a primeira marca que viu.
    struct GravadorRaciocinio {
        visto: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl Cerebro for GravadorRaciocinio {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "falso"
        }
        async fn pensar(
            &self,
            sistema: &str,
            mensagens: &[Mensagem],
            _f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            let tudo = format!("{sistema}\n{}", serde_json::to_string(mensagens).unwrap());
            let marca = tudo
                .match_indices("[[")
                .next()
                .and_then(|(i, _)| tudo[i..].find("]]").map(|f| tudo[i..i + f + 2].to_string()))
                .unwrap_or_default();
            self.visto.lock().unwrap().push(tudo);
            Ok(RespostaConversa {
                partes: vec![Parte::Raciocinio {
                    texto: format!("raciocinei sobre {marca}"),
                    assinatura: None,
                    cifrado: None,
                    origem: None,
                }],
                chamadas: vec![],
                motivo_parada: MotivoParada::Ferramenta,
                uso: None,
            })
        }
    }

    fn cpf(base: u64) -> String {
        let d: Vec<u32> = format!("{:09}", base)
            .chars()
            .map(|c| c.to_digit(10).unwrap())
            .collect();
        let dv = |ds: &[u32], peso0: u32| {
            let s: u32 = ds
                .iter()
                .enumerate()
                .map(|(i, x)| x * (peso0 - i as u32))
                .sum();
            let r = (s * 10) % 11;
            if r == 10 {
                0
            } else {
                r
            }
        };
        let d1 = dv(&d, 10);
        let mut d2v = d.clone();
        d2v.push(d1);
        let d2 = dv(&d2v, 11);
        let s: String = d.iter().map(|x| x.to_string()).collect();
        format!("{}.{}.{}-{}{}", &s[0..3], &s[3..6], &s[6..9], d1, d2)
    }

    fn cartao(prefixo: &str) -> String {
        // Completa com zeros até 15 dígitos e calcula o dígito de Luhn.
        let mut b: Vec<u32> = prefixo.chars().map(|c| c.to_digit(10).unwrap()).collect();
        while b.len() < 15 {
            b.push(0);
        }
        let s: u32 = b
            .iter()
            .rev()
            .enumerate()
            .map(|(i, &x)| {
                if i % 2 == 0 {
                    let y = x * 2;
                    if y > 9 {
                        y - 9
                    } else {
                        y
                    }
                } else {
                    x
                }
            })
            .sum();
        b.push((10 - s % 10) % 10);
        b.iter().map(|x| x.to_string()).collect()
    }

    /// Os 50 casos da 35.7: chaves, segredos do cofre, CPF, CNPJ, cartão e IBAN.
    fn casos() -> (Vec<String>, Segredos) {
        let mut v = Vec::new();
        let mut s = Segredos::novo();
        for i in 0..8 {
            v.push(format!(
                "sk-ant-api03-{}",
                "a".repeat(20) + &format!("{i:04}")
            ));
            v.push(format!("sk-proj-{}{i:03}", "Q".repeat(24)));
        }
        for i in 0..4 {
            v.push(format!("ghp_{}{i}", "x".repeat(36)));
            v.push(format!("AKIA{}{i}", "ABCDEFGHIJKLMNO"));
        }
        for i in 0..8 {
            let seg = format!("cofre-valor-secreto-{i}");
            s.acrescentar(&seg);
            v.push(seg);
        }
        for i in 0..10 {
            v.push(cpf(123_456_700 + i * 7));
        }
        for p in ["4111", "5500", "6011", "5105"] {
            v.push(cartao(p));
        }
        v.push("11.222.333/0001-81".into());
        v.push("45.723.174/0001-10".into());
        v.push("GB82 WEST 1234 5698 7654 32".into());
        v.push("DE89370400440532013000".into());
        assert_eq!(v.len(), 50);
        (v, s)
    }

    #[tokio::test]
    async fn os_50_casos_nao_chegam_ao_provedor_e_a_tarefa_continua() {
        let (valores, segredos) = casos();
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), segredos);
        for (i, valor) in valores.iter().enumerate() {
            let msgs = vec![
                Mensagem::usuario(format!("preencha o formulário com {valor}, por favor")),
                Mensagem::ResultadoFerramenta {
                    id_chamada: format!("r{i}"),
                    partes: vec![Parte::texto(format!("o arquivo tem: {valor}"))],
                    erro: false,
                },
            ];
            let r = c
                .pensar(&format!("contexto: {valor}"), &msgs, &[])
                .await
                .unwrap();
            // A chamada volta com o valor de verdade: a tarefa funciona.
            assert_eq!(
                r.chamadas[0].argumentos["valores"][0].as_str(),
                Some(valor.as_str()),
                "caso {i} não voltou desmascarado"
            );
            assert!(r.texto().contains(valor.as_str()));
        }
        let visto = falso.visto.lock().unwrap().join("\n");
        let vazou: Vec<&String> = valores
            .iter()
            .filter(|v| visto.contains(v.as_str()))
            .collect();
        assert!(vazou.is_empty(), "vazaram {} de 50 casos", vazou.len());
        assert_eq!(c.quantos_mascarados(), 50);
    }

    #[tokio::test]
    async fn nome_etiquetado_pela_ponte_nao_chega_ao_provedor() {
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let msgs = vec![
            Mensagem::usuario("procure a Maria Souza".to_string()),
            Mensagem::ResultadoFerramenta {
                id_chamada: "r".into(),
                partes: vec![Parte::texto("paciente: [[pessoal:nome|Maria Souza]]")],
                erro: false,
            },
        ];
        let r = c.pensar("", &msgs, &[]).await.unwrap();
        let visto = falso.visto.lock().unwrap()[0].clone();
        assert!(!visto.contains("Maria"), "{visto}");
        assert_eq!(visto.matches("[[NOME_1]]").count(), 2);
        // A pessoa lê o nome de verdade, sem etiqueta.
        assert!(
            matches!(&r.partes[0], Parte::Texto { texto } if texto == "vou usar Maria Souza Maria Souza")
        );
    }

    #[tokio::test]
    async fn processo_em_segredo_nao_leva_numero_partes_nem_oab_ao_provedor() {
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let autos = "Processo 0000000-00.2026.8.99.0000 em segredo de justiça. \
                     Autora: Maria Exemplo da Silva. Advogada: Ana Fictícia, OAB/XX 12.345";
        let r = c
            .pensar("", &[Mensagem::usuario(autos.to_string())], &[])
            .await
            .unwrap();
        let visto = falso.visto.lock().unwrap()[0].clone();
        for original in ["0000000-00.2026", "Maria Exemplo", "Ana Fictícia", "12.345"] {
            assert!(
                !visto.contains(original),
                "{original} chegou ao provedor: {visto}"
            );
        }
        // A resposta volta com os valores de verdade.
        let volta = serde_json::to_string(&r.chamadas[0].argumentos).unwrap();
        assert!(volta.contains("0000000-00.2026.8.99.0000"), "{volta}");
        // Processo comum: só o número vira marca (89.6), e volta na resposta.
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let r = c
            .pensar(
                "",
                &[Mensagem::usuario(
                    "Processo 0000000-00.2026.8.99.0000. Autora: Maria Exemplo da Silva",
                )],
                &[],
            )
            .await
            .unwrap();
        let visto = falso.visto.lock().unwrap()[1].clone();
        assert!(!visto.contains("0000000-00.2026"), "{visto}");
        assert!(visto.contains("Maria Exemplo da Silva"), "{visto}");
        assert_eq!(r.texto(), "vou usar 0000000-00.2026.8.99.0000");
    }

    /// F85: na saída de uma ferramenta, cada parte vem no começo de uma linha.
    #[tokio::test]
    async fn partes_uma_por_linha_tambem_sao_escondidas() {
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let capa = "Processo em segredo de justiça.\nAutor: MARIA EXEMPLO\nAdvogado: Ana Fictícia (OAB XX12345)\nRéu: João Inventado\n\tParte: Rita Suposta\n";
        c.pensar("", &[Mensagem::usuario(capa.to_string())], &[])
            .await
            .unwrap();
        let visto = falso.visto.lock().unwrap()[0].clone();
        for nome in ["MARIA", "Fictícia", "Inventado", "Suposta"] {
            assert!(!visto.contains(nome), "{nome} chegou ao provedor: {visto}");
        }
    }

    #[tokio::test]
    async fn raciocinio_da_volta_volta_com_o_numero_real() {
        let falso = Arc::new(GravadorRaciocinio {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let autos = "Processo 0000000-00.2026.8.99.0000 em segredo de justiça. Autora: Maria Exemplo da Silva.";
        let r = c
            .pensar("", &[Mensagem::usuario(autos.to_string())], &[])
            .await
            .unwrap();
        // Na ida, o número não chega ao provedor.
        assert_eq!(falso.visto.lock().unwrap().len(), 1);
        let visto = falso.visto.lock().unwrap()[0].clone();
        assert!(
            !visto.contains("0000000-00.2026.8.99.0000")
                && !visto.contains("Maria Exemplo da Silva"),
            "{visto}"
        );
        // Na volta, o raciocínio mostrado na tela sai com o número real, não com a marca.
        assert_eq!(r.partes.len(), 1);
        match &r.partes[0] {
            Parte::Raciocinio { texto, .. } => {
                assert!(
                    texto.contains("0000000-00.2026.8.99.0000"),
                    "raciocínio sem o número real: {texto}"
                );
                assert!(!texto.contains("[["));
            }
            _ => panic!("esperava Raciocinio na resposta"),
        }
    }

    #[tokio::test]
    async fn argumentos_antigos_do_assistente_tambem_sao_mascarados() {
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        let valor = cpf(987_654_321);
        let msgs = vec![Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: "x".into(),
                nome: "f".into(),
                argumentos: json!({ "cpf": valor }),
            }],
        }];
        c.pensar("", &msgs, &[]).await.unwrap();
        assert!(!falso.visto.lock().unwrap()[0].contains(&valor));
    }

    /// O mesmo gravador, dizendo que roda nesta máquina.
    struct Local(Arc<Gravador>);

    #[async_trait]
    impl Cerebro for Local {
        fn provedor(&self) -> &str {
            "local"
        }
        fn modelo(&self) -> &str {
            "local"
        }
        fn local(&self) -> bool {
            true
        }
        async fn pensar(
            &self,
            s: &str,
            m: &[Mensagem],
            f: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            self.0.pensar(s, m, f).await
        }
    }

    /// A reserva e o teto de saída continuam funcionando por trás da máscara.
    #[test]
    fn repassa_troca_de_modelo_e_aumento_de_saida() {
        struct Aceita;
        #[async_trait]
        impl Cerebro for Aceita {
            fn provedor(&self) -> &str {
                "falso"
            }
            fn modelo(&self) -> &str {
                "falso"
            }
            async fn pensar(
                &self,
                _: &str,
                _: &[Mensagem],
                _: &[DefinicaoFerramenta],
            ) -> Result<RespostaConversa, ErroProvedor> {
                unreachable!()
            }
            fn aumentar_saida(&self) -> bool {
                true
            }
            fn trocar_modelo(&self) -> bool {
                true
            }
        }
        let c = CerebroMascarado::novo(Arc::new(Aceita), Segredos::novo());
        assert!(c.aumentar_saida() && c.trocar_modelo());
    }

    #[tokio::test]
    async fn numero_de_processo_so_vai_para_modelo_local() {
        // 0001234-??.2024.8.26.0100 com o dígito calculado.
        let resto = "000123420248260100"
            .bytes()
            .fold(0u32, |r, b| (r * 10 + u32::from(b - b'0')) % 97);
        let dd = 98 - (resto * 100) % 97;
        let processo = format!("0001234-{dd:02}.2024.8.26.0100");
        let msgs = vec![Mensagem::Usuario {
            partes: vec![Parte::texto(format!("resuma o processo {processo}"))],
        }];
        let falso = Arc::new(Gravador {
            visto: Mutex::new(vec![]),
        });
        let remoto = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        // Em texto, sai com a marca no lugar (89.6).
        let r = remoto.pensar("", &msgs, &[]).await.unwrap();
        assert!(r.texto().contains(&processo));
        assert!(!falso.visto.lock().unwrap().remove(0).contains(&processo));
        // Num bloco que a máscara não abre, o envio é recusado.
        let bloco = [Mensagem::Usuario {
            partes: vec![Parte::Bloco {
                bruto: json!({ "x": format!("linha\n{processo}") }),
            }],
        }];
        let e = remoto.pensar("", &bloco, &[]).await.unwrap_err();
        assert!(format!("{e:?}").contains("63.10"), "{e:?}");
        assert!(falso.visto.lock().unwrap().is_empty(), "nada saiu");
        // Máscara desligada não desliga a trava.
        let mut sem = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        sem.mascarar = false;
        assert!(sem.pensar("", &msgs, &[]).await.is_err());

        let local = CerebroMascarado::novo(Arc::new(Local(falso.clone())), Segredos::novo());
        local.pensar("", &msgs, &[]).await.unwrap();
        assert!(falso.visto.lock().unwrap()[0].contains(&processo));
    }
}
