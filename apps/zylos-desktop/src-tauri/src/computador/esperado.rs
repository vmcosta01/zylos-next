//! Ação com resultado esperado (F78.6): o agente diz o que deve acontecer e o desktop confere
//! nas janelas e na tela. Se aconteceu outra coisa, a sequência para até ele olhar de novo.
//!
//! Ideia do `expected_effect` de icodehq/icode-dive (Apache-2.0), escrita do zero.

use super::regras::Janela;
use super::regras::Efeito;
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vista {
    pub janelas: Vec<(u32, String)>,
    pub foco: Option<(u32, String)>,
}

impl Vista {
    pub fn de(js: &[Janela]) -> Vista {
        let mut janelas: Vec<(u32, String)> = Vec::new();
        let mut foco: Option<(u32, String)> = None;
        for j in js {
            if j.minimizada {
                continue;
            }
            if j.foco {
                foco = Some((j.id, j.titulo.clone()));
            }
            janelas.push((j.id, j.titulo.clone()));
        }
        Vista { janelas, foco }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Espera {
    AbreJanela(String),
    FechaJanela,
    TituloMuda(String),
    TelaMuda,
    NadaMuda,
}

pub fn ler(argumentos: &Value) -> Result<Option<Espera>, String> {
    let Some(espera) = argumentos.get("espera") else {
        return Ok(None);
    };
    let Some(tipo) = espera.get("tipo").and_then(Value::as_str) else {
        return Err("espera sem tipo".to_string());
    };
    let texto = espera.get("texto").and_then(Value::as_str).unwrap_or("");
    match tipo {
        "abre_janela" => {
            if texto.trim().is_empty() {
                return Err("abre_janela exige texto".to_string());
            }
            Ok(Some(Espera::AbreJanela(texto.to_string())))
        }
        "fecha_janela" => Ok(Some(Espera::FechaJanela)),
        "titulo_muda" => {
            if texto.trim().is_empty() {
                return Err("titulo_muda exige texto".to_string());
            }
            Ok(Some(Espera::TituloMuda(texto.to_string())))
        }
        "tela_muda" => Ok(Some(Espera::TelaMuda)),
        "nada_muda" => Ok(Some(Espera::NadaMuda)),
        outro => Err(format!("tipo de espera desconhecido: {outro}")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    Confirmado,
    Contrariado(String),
    Incerto(String),
}

impl Resultado {
    pub fn nome(&self) -> &str {
        match self {
            Resultado::Confirmado => "confirmado",
            Resultado::Contrariado(_) => "contrariado",
            Resultado::Incerto(_) => "incerto",
        }
    }
}

fn contem(titulo: &str, alvo: &str) -> bool {
    titulo.to_lowercase().contains(&alvo.to_lowercase())
}

/// Os títulos das janelas que não existiam antes.
fn novas(antes: &Vista, depois: &Vista) -> Vec<String> {
    depois
        .janelas
        .iter()
        .filter(|(id, _)| !antes.janelas.iter().any(|(a, _)| a == id))
        .map(|(_, titulo)| titulo.clone())
        .collect()
}

/// Sem outro sinal: tela parada contraria o que se esperava, o resto fica em dúvida.
fn pela_tela(efeito: Option<Efeito>, parada: &str, duvida: &str) -> Resultado {
    match efeito {
        Some(Efeito::NaoMudou) => Resultado::Contrariado(parada.into()),
        _ => Resultado::Incerto(duvida.into()),
    }
}

/// Compara o que o agente declarou com o que se vê depois da ação.
pub fn conferir(
    espera: &Espera,
    antes: &Vista,
    depois: &Vista,
    efeito: Option<Efeito>,
) -> Resultado {
    let novas = novas(antes, depois);
    let surgiu = novas.first();
    match espera {
        Espera::AbreJanela(t) => match surgiu {
            _ if novas.iter().any(|n| contem(n, t)) => Resultado::Confirmado,
            Some(outra) => Resultado::Contrariado(format!(
                "abriu \"{outra}\", e o esperado era uma janela com \"{t}\""
            )),
            None => pela_tela(
                efeito,
                "nenhuma janela abriu e a tela não mudou",
                "nenhuma janela nova apareceu ainda",
            ),
        },
        Espera::FechaJanela => {
            let Some((id, _)) = &antes.foco else {
                return Resultado::Incerto("não havia janela em foco antes".into());
            };
            if !depois.janelas.iter().any(|(j, _)| j == id) {
                return Resultado::Confirmado;
            }
            match surgiu {
                Some(outra) => Resultado::Contrariado(format!(
                    "a janela continua aberta e apareceu \"{outra}\""
                )),
                None => pela_tela(
                    efeito,
                    "a janela continua aberta e a tela não mudou",
                    "a janela ainda está aberta",
                ),
            }
        }
        Espera::TituloMuda(t) => {
            let tinha = antes.foco.as_ref().is_some_and(|(_, a)| contem(a, t));
            let mesma = antes.foco.as_ref().map(|f| f.0) == depois.foco.as_ref().map(|f| f.0);
            let tem = depois.foco.as_ref().is_some_and(|(_, d)| contem(d, t));
            if tem && !(tinha && mesma) {
                return Resultado::Confirmado;
            }
            match surgiu {
                Some(outra) if !tem => Resultado::Contrariado(format!(
                    "apareceu \"{outra}\", e o esperado era o título com \"{t}\""
                )),
                _ => pela_tela(
                    efeito,
                    "o título e a tela não mudaram",
                    "o título não mostra a mudança esperada",
                ),
            }
        }
        Espera::TelaMuda => match (surgiu, efeito) {
            (_, Some(Efeito::NaoMudou)) => Resultado::Contrariado("a tela não mudou".into()),
            (Some(outra), _) => Resultado::Incerto(format!("apareceu a janela \"{outra}\"")),
            (None, Some(Efeito::Mudou)) => Resultado::Confirmado,
            (None, _) => Resultado::Incerto("a tela mudou muito pouco".into()),
        },
        Espera::NadaMuda => match (surgiu, efeito) {
            (Some(outra), _) => Resultado::Contrariado(format!("apareceu a janela \"{outra}\"")),
            (None, Some(Efeito::Mudou)) => {
                Resultado::Contrariado("a tela mudou, e nada devia mudar".into())
            }
            (None, Some(Efeito::NaoMudou)) => Resultado::Confirmado,
            (None, _) => Resultado::Incerto("a tela mudou muito pouco".into()),
        },
    }
}

pub fn aviso(r: &Resultado) -> String {
    match r {
Resultado::Confirmado => " Aconteceu o que você declarou.".to_string(),
Resultado::Contrariado(motivo) => format!(
" NÃO aconteceu o que você declarou: {motivo}. Pare: capture a tela e reveja o plano antes de qualquer outra ação."
),
Resultado::Incerto(motivo) => format!(
" Não dá para afirmar que aconteceu o que você declarou: {motivo}. Olhe a imagem antes de seguir."),
}
}

#[cfg(test)]
mod testes {
    use super::*;

    fn janela(id: u32, titulo: &str) -> (u32, String) {
        (id, titulo.to_string())
    }

    fn vista(janelas: Vec<(u32, String)>, foco: Option<(u32, String)>) -> Vista {
        Vista { janelas, foco }
    }

    #[test]
    fn abre_janela_errada_e_contradito_e_cita_titulo() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Calculadora")],
            Some(janela(2, "Calculadora")),
        );
        let r = conferir(
            &Espera::AbreJanela("Editor".to_string()),
            &antes,
            &depois,
            Some(Efeito::Mudou),
        );
        assert!(matches!(r, Resultado::Contrariado(_)));
        assert!(r.nome() == "contrariado");
        match r {
            Resultado::Contrariado(m) => assert!(m.contains("Calculadora")),
            _ => panic!("esperava Contrariado"),
        }
    }

    #[test]
    fn janela_certa_e_confirmado() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Editor - Novo")],
            Some(janela(2, "Editor - Novo")),
        );
        let r = conferir(
            &Espera::AbreJanela("novo".into()),
            &antes,
            &depois,
            Some(Efeito::Mudou),
        );
        assert_eq!(r, Resultado::Confirmado);
    }

    #[test]
    fn nada_aconteceu_e_contradito() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let r = conferir(
            &Espera::AbreJanela("Novo".into()),
            &antes,
            &depois,
            Some(Efeito::NaoMudou),
        );
        assert!(matches!(r, Resultado::Contrariado(_)));
    }

    #[test]
    fn aviso_surgindo_ao_fechar_e_contradito() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Fechar sem salvar?")],
            Some(janela(2, "Fechar sem salvar?")),
        );
        let r = conferir(&Espera::FechaJanela, &antes, &depois, Some(Efeito::Mudou));
        assert!(matches!(r, Resultado::Contrariado(_)));
        match r {
            Resultado::Contrariado(m) => assert!(m.contains("Fechar sem salvar?")),
            _ => panic!("esperava Contrariado"),
        }
    }

    #[test]
    fn sem_janela_nova_mas_tela_mudou_e_incerto() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let r = conferir(
            &Espera::AbreJanela("Novo".into()),
            &antes,
            &depois,
            Some(Efeito::Mudou),
        );
        assert_eq!(r.nome(), "incerto");
    }

    #[test]
    fn leitura_de_tipo_invalido_da_erro() {
        let args = serde_json::json!({"espera": {"tipo": "desconhecido", "texto": "x"}});
        assert!(ler(&args).is_err());
    }

    #[test]
    fn leitura_sem_espera_e_none() {
        let args = serde_json::json!({});
        assert_eq!(ler(&args).unwrap(), None);
    }

    #[test]
    fn leitura_abre_janela_sem_texto_da_erro() {
        let args = serde_json::json!({"espera": {"tipo": "abre_janela", "texto": ""}});
        assert!(ler(&args).is_err());
    }

    #[test]
    fn tela_muda_com_janela_nova_e_incerto() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Nova")],
            Some(janela(2, "Nova")),
        );
        let r = conferir(&Espera::TelaMuda, &antes, &depois, Some(Efeito::Mudou));
        assert_eq!(r.nome(), "incerto");
    }

    #[test]
    fn nada_muda_com_janela_nova_e_contradito() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Nova")],
            Some(janela(2, "Nova")),
        );
        let r = conferir(&Espera::NadaMuda, &antes, &depois, Some(Efeito::Mudou));
        assert!(matches!(r, Resultado::Contrariado(_)));
    }

    #[test]
    fn titulo_muda_para_nova_janela_com_texto_e_confirmado() {
        let antes = vista(vec![janela(1, "Editor")], Some(janela(1, "Editor")));
        let depois = vista(
            vec![janela(1, "Editor"), janela(2, "Editor - Novo")],
            Some(janela(2, "Editor - Novo")),
        );
        let r = conferir(
            &Espera::TituloMuda("novo".into()),
            &antes,
            &depois,
            Some(Efeito::Mudou),
        );
        assert_eq!(r, Resultado::Confirmado);
    }

    #[test]
    fn aviso_contradito_manda_parar() {
        let r = Resultado::Contrariado("teste".to_string());
        let texto = aviso(&r);
        assert!(texto.contains("Pare"));
        assert!(texto.contains("plano"));
    }

    #[test]
    fn aviso_incerto_manda_olhar_imagem() {
        let r = Resultado::Incerto("teste".to_string());
        let texto = aviso(&r);
        assert!(texto.contains("imagem"));
    }
}
