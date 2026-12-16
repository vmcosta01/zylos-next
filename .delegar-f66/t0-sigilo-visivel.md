Você corrige código Rust do projeto zylos. Responda SÓ com blocos de edição em JSONL, um objeto por linha: {"arquivo":"<caminho>","antes":"<trecho exato atual>","depois":"<trecho novo>"}. "antes" precisa existir literalmente no arquivo e ser único. Nada fora do JSONL.

## Contexto (F66.11, regra do dono do sistema)
Em processo em segredo de justiça, o `Anonimizador` troca número do processo, OAB e nomes das partes por marcas `[[PROCESSO_1]]`, `[[OAB_1]]`, `[[PARTE_1]]` ANTES do provedor de IA, e o `CerebroMascarado` desfaz as marcas na resposta. Regra do dono: as marcas só podem existir no que vai para o modelo; TUDO o que o usuário vê (respostas, peças, relatórios, raciocínio mostrado na tela) tem de sair com os dados reais. Dois furos:
1. `Anonimizador::desmascarar` só troca a marca exata. O modelo às vezes escreve a marca de outro jeito: `[PARTE_1]`, `PARTE_1`, `[[ PARTE_1 ]]`, `[[parte_1]]`. Aí o usuário veria a marca. Corrija com uma regex (OnceLock, como `re_oab`) `(?i)\[{0,2}\s*(PROCESSO|OAB|PARTE)_(\d+)\s*\]{0,2}` que, para cada ocorrência cujo `[[TIPO_N]]` canônico (TIPO em maiúsculas) está em `de_marca`, troca pelo valor real; ocorrência sem marca conhecida fica como está. `PARTE_10` não pode casar como `PARTE_1` (a regex pega todos os dígitos). Use `Regex::replace_all` com closure.
2. `CerebroMascarado::pensar` só desmascara `Parte::Texto` da resposta; `Parte::Raciocinio { texto, .. }` (mostrado na tela) volta com marcas. Desmascare também o `texto` do `Raciocinio` na volta (as duas camadas, como no Texto), e, em `mascarar_partes`, mascare também o `texto` do `Raciocinio` na ida (mantendo `assinatura` e `cifrado`), para o valor real nunca voltar ao provedor.

Acrescente testes: em anonimizar.rs (mod tests) um teste que, depois de mascarar AUTOS, `desmascarar("[PARTE_1] e PARTE_1 e [[ parte_1 ]] e [[PARTE_99]]")` devolve o nome real três vezes e deixa `[[PARTE_99]]`; em mascara_provedor.rs um teste em que o provedor falso devolve um Raciocinio com `[[PROCESSO_1]]` e a resposta chega com o número real.

## Arquivo crates/zylos-egress/src/anonimizar.rs (trechos)
use std::sync::OnceLock;

use regex::Regex;

use crate::sigilo;

fn re_oab() -> Option<&'static Regex> {
    static R: OnceLock<Option<Regex>> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?i)\bOAB\s*[/\-]?\s*[A-Z]{2}\s*(?:n[º°o.]*\s*)?\d[\d.]{2,9}(?:-?[A-Z]\b)?|\b\d[\d.]{2,9}\s*[/\-]?\s*OAB\s*[/\-]\s*[A-Z]{2}\b",
        )
        .ok()
    })
    .as_ref()
}

fn re_qualificacao() -> Option<&'static Regex> {

    /// Desfaz as marcas na resposta, só aqui na máquina.
    pub fn desmascarar(&self, texto: &str) -> String {
        if self.de_marca.is_empty() {
            return texto.to_string();
        }
        let mut s = texto.to_string();
        for (marca, valor) in &self.de_marca {
            s = s.replace(marca, valor);
        }
        s
    }

```
#[cfg(test)]
mod tests {
    use super::*;

    const AUTOS: &str = "Processo 0000000-00.2026.8.99.0000, em segredo de justiça.\n\
    const AUTOS: &str = "Processo 0000000-00.2026.8.99.0000, em segredo de justiça.\n\
        Autora: Maria Exemplo da Silva\nRéu: João Teste\n\
        Advogada: Ana Fictícia, OAB/XX 12.345\n\
        A autora Maria Exemplo da Silva pede alimentos; JOÃO TESTE contesta.";

## Arquivo crates/zylos-agente/src/mascara_provedor.rs (inteiro)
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
    /// F66.11: em processo que corre em segredo, também número, partes e OAB.
    anonimizador: Mutex<Anonimizador>,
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
        }
    }

    /// Envolve se [`ligado_no_ambiente`]; senão devolve o mesmo cérebro.
    pub fn envolver(dentro: Arc<dyn Cerebro>, segredos: Segredos) -> Arc<dyn Cerebro> {
        if ligado_no_ambiente() {
            Arc::new(Self::novo(dentro, segredos))
        } else {
            tracing::warn!(
                "ZYLOS_MASCARAR_PROVEDOR=0: segredos e documentos vão ao provedor sem máscara"
            );
            dentro
        }
    }

    /// Quantos valores diferentes já foram escondidos do provedor nesta execução.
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

    async fn pensar(
        &self,
        sistema: &str,
        mensagens: &[Mensagem],
        ferramentas: &[DefinicaoFerramenta],
    ) -> Result<RespostaConversa, ErroProvedor> {
        let (sistema, mensagens) = {
            let mut m = self.mascara.lock().unwrap_or_else(|e| e.into_inner());
            let s = m.mascarar(sistema);
            let ms: Vec<Mensagem> = mensagens
                .iter()
                .map(|x| mascarar_mensagem(&mut *m, x))
                .collect();
            (s, ms)
        };
        // F66.11: processo em segredo também esconde número, partes e OAB; a barreira final
        // recusa o envio se algum valor original reaparecer.
        let (sistema, mensagens) = {
            let mut a = self.anonimizador.lock().unwrap_or_else(|e| e.into_inner());
            let tudo = format!(
                "{sistema}\n{}",
                serde_json::to_string(&mensagens).unwrap_or_default()
            );
            if a.observar(&tudo) {
                let s = a.mascarar(&sistema);
                let ms: Vec<Mensagem> = mensagens
                    .iter()
                    .map(|x| mascarar_mensagem(&mut *a, x))
                    .collect();
                let saindo = format!("{s}\n{}", serde_json::to_string(&ms).unwrap_or_default());
                if a.vazou(&saindo) {
                    return Err(ErroProvedor::RespostaEstranha {
                        motivo: "processo em segredo: um dado da parte ia sair sem máscara; \
                                 o envio foi recusado"
                            .into(),
                    });
                }
                tracing::info!(mascarados = ?a.registro(), "processo em segredo: anonimizado");
                (s, ms)
            } else {
                (sistema, mensagens)
            }
        };
        let mut r = self
            .dentro
            .pensar(&sistema, &mensagens, ferramentas)
            .await?;
        let m = self.mascara.lock().unwrap_or_else(|e| e.into_inner());
        let a = self.anonimizador.lock().unwrap_or_else(|e| e.into_inner());
        for p in r.partes.iter_mut() {
            if let Parte::Texto { texto } = p {
                *texto = m.desmascarar(&a.desmascarar(texto));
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
        // Processo comum (sem segredo) segue sem essa camada.
        let c = CerebroMascarado::novo(falso.clone(), Segredos::novo());
        c.pensar(
            "",
            &[Mensagem::usuario(
                "Processo 0000000-00.2026.8.99.0000.".to_string(),
            )],
            &[],
        )
        .await
        .unwrap();
        assert!(falso.visto.lock().unwrap()[1].contains("0000000-00.2026.8.99.0000"));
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
}

## enum Parte (zylos_pensar::conversa)
pub enum Parte {
    Texto {
        texto: String,
    },
    Imagem {
        mime: String,
        base64: String,
    },
    /// O raciocínio do modelo antes da resposta (F37.24). Não é texto da resposta: o chat
    /// mostra dobrado. `assinatura` (Anthropic) e `cifrado` (`redacted_thinking`) voltam ao
    /// provedor como vieram, que exige isso no meio de um uso de ferramenta.
    Raciocinio {
        texto: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        assinatura: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cifrado: Option<String>,
    },
}

