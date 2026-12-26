//! Tarefa resolvida uma vez vira roteiro que roda sem modelo (F61.9).
//!
//! Lê as chamadas `mobile.*` que deram certo numa execução e escreve o [`Fluxo`] equivalente,
//! pelo nome dos elementos (texto ou `resource-id`). O fluxo roda depois com `mobile.fluxo`
//! sem pensar entre os passos. O que não dá para repetir com segurança vira erro com o motivo,
//! em vez de um roteiro que toca no lugar errado:
//!
//! - toque pelo número de `mobile.tela` (o número muda a cada leitura da tela);
//! - `mobile.fluxo` dentro da tarefa (o roteiro dele já existe).
//!
//! Toque por coordenada entra, mas com aviso: só serve na mesma tela e no mesmo tamanho.
//! Texto digitado num campo de senha vira [`super::gravar::SENHA`], como na gravação.

use serde_json::Value;

use super::gravar::SENHA;
use super::{Alvo, Fluxo, Passo};

/// O roteiro e o que a pessoa precisa saber antes de confiar nele.
#[derive(Debug, Clone)]
pub struct Roteiro {
    pub fluxo: Fluxo,
    pub avisos: Vec<String>,
}

/// Campo cujo nome sugere senha ou código: o valor digitado não entra no roteiro.
fn campo_secreto(alvo: Option<&Alvo>) -> bool {
    let nome = match alvo {
        Some(Alvo::Texto(t)) | Some(Alvo::Id(t)) => t.to_lowercase(),
        _ => return false,
    };
    [
        "senha", "password", "passwd", "pin", "token", "codigo", "código", "otp",
    ]
    .iter()
    .any(|p| nome.contains(p))
}

fn esperar_ver(args: &Value, passos: &mut Vec<Passo>) {
    if let Some(alvo) = args.get("esperar_ver").and_then(Alvo::de_json) {
        passos.push(Passo::Esperar {
            alvo,
            segundos: None,
        });
    }
}

/// O alvo de uma chamada, recusando o que não se repete (número de `mobile.tela`).
fn alvo_estavel(args: &Value, n: usize, avisos: &mut Vec<String>) -> Result<Option<Alvo>, String> {
    match Alvo::de_json(args) {
        Some(Alvo::Numero(_)) => Err(format!(
            "chamada {n}: tocou pelo número de mobile.tela, que muda a cada leitura; refaça a tarefa tocando pelo texto ou id"
        )),
        Some(a @ Alvo::Ponto(..)) => {
            avisos.push(format!(
                "chamada {n}: toque por coordenada {}; só repete na mesma tela e no mesmo tamanho",
                a.descrever()
            ));
            Ok(Some(a))
        }
        outro => Ok(outro),
    }
}

/// Monta o roteiro a partir das chamadas `(ferramenta, argumentos)` que deram certo, na ordem.
/// Chamadas que só leem (`mobile.tela`, `mobile.captura`) e de outras ferramentas ficam de fora.
pub fn das_chamadas<'a>(
    nome: Option<String>,
    chamadas: impl IntoIterator<Item = (&'a str, &'a Value)>,
) -> Result<Roteiro, String> {
    let mut passos = Vec::new();
    let mut avisos = Vec::new();
    let mut app = None;
    for (i, (ferramenta, args)) in chamadas.into_iter().enumerate() {
        let n = i + 1;
        let texto = |k: &str| args.get(k).and_then(Value::as_str).map(str::to_string);
        let sim = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
        match ferramenta {
            "mobile.abrir" => {
                let pacote = texto("app");
                if app.is_none() {
                    app.clone_from(&pacote);
                }
                if sim("limpar") {
                    passos.push(Passo::Limpar(pacote.clone()));
                } else if sim("reiniciar") {
                    passos.push(Passo::Parar(pacote.clone()));
                }
                passos.push(Passo::Abrir(texto("url").or(pacote)));
            }
            "mobile.tocar" => {
                let alvo = alvo_estavel(args, n, &mut avisos)?
                    .ok_or_else(|| format!("chamada {n} (mobile.tocar): sem alvo"))?;
                passos.push(Passo::Tocar(alvo));
                esperar_ver(args, &mut passos);
            }
            "mobile.digitar" => {
                let em = alvo_estavel(args, n, &mut avisos)?;
                let valor = texto("valor").unwrap_or_default();
                if !matches!(em, Some(Alvo::Texto(_) | Alvo::Id(_))) {
                    avisos.push(format!(
                        "chamada {n}: digitou sem dizer o campo pelo nome; se for senha, troque o valor por {SENHA}"
                    ));
                }
                let texto = if campo_secreto(em.as_ref()) {
                    avisos.push(format!(
                        "chamada {n}: troque {SENHA} pelo valor certo antes de rodar"
                    ));
                    SENHA.to_string()
                } else {
                    valor
                };
                passos.push(Passo::Digitar {
                    texto,
                    em,
                    limpar: sim("limpar"),
                    enter: false,
                });
                if sim("enter") {
                    passos.push(Passo::Tecla("enter".into()));
                }
                esperar_ver(args, &mut passos);
            }
            "mobile.deslizar" => {
                passos.push(Passo::Deslizar(
                    texto("direcao").unwrap_or_else(|| "cima".into()),
                ));
            }
            "mobile.tecla" => {
                if let Some(t) = texto("tecla") {
                    passos.push(Passo::Tecla(t));
                }
            }
            "mobile.fluxo" => {
                return Err(format!(
                    "chamada {n}: a tarefa já rodou um fluxo; use esse fluxo direto"
                ))
            }
            _ => {}
        }
    }
    if passos.is_empty() {
        return Err("a execução não tem ações no celular que deram certo".into());
    }
    Ok(Roteiro {
        fluxo: Fluxo {
            nome,
            app,
            passos,
            pasta: None,
            atualizar_referencias: false,
        },
        avisos,
    })
}

/// Tira da mensagem de falha o que estava na tela ("Na tela: ..."): o relatório do roteiro diz
/// o passo e o motivo, sem copiar o conteúdo do aparelho.
pub fn sem_conteudo_da_tela(erro: &str) -> String {
    match erro.find(". Na tela:") {
        Some(i) => format!("{}.", &erro[..i]),
        None => erro.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn roteiro(chamadas: &[(&'static str, Value)]) -> Result<Roteiro, String> {
        das_chamadas(Some("entrar".into()), chamadas.iter().map(|(f, a)| (*f, a)))
    }

    #[test]
    fn tarefa_vira_fluxo_pelo_nome_e_volta_do_yaml_igual() {
        let r = roteiro(&[
            (
                "mobile.abrir",
                json!({"app": "com.exemplo.loja", "reiniciar": true}),
            ),
            ("mobile.tela", json!({})),
            (
                "mobile.tocar",
                json!({"texto": "Entrar", "esperar_ver": "E-mail"}),
            ),
            (
                "mobile.digitar",
                json!({"id": "email", "valor": "a@exemplo.com"}),
            ),
            (
                "mobile.digitar",
                json!({"texto": "Senha", "valor": "s3gr3d0", "enter": true}),
            ),
            ("mobile.deslizar", json!({"direcao": "cima"})),
            ("mobile.tecla", json!({"tecla": "voltar"})),
            ("web.ler", json!({"url": "https://exemplo.com"})),
        ])
        .unwrap();
        let f = &r.fluxo;
        assert_eq!(f.app.as_deref(), Some("com.exemplo.loja"));
        let d: Vec<String> = f.passos.iter().map(Passo::descrever).collect();
        assert_eq!(
            d,
            [
                "parar com.exemplo.loja",
                "abrir com.exemplo.loja",
                "tocar \"Entrar\"",
                "esperar \"E-mail\"",
                "digitar \"a@exemplo.com\" em id=email",
                &format!("digitar {SENHA:?} em \"Senha\""),
                "tecla enter",
                "deslizar para cima",
                "tecla voltar",
            ]
        );
        assert!(!f.para_yaml().contains("s3gr3d0"));
        assert_eq!(r.avisos.len(), 1, "{:?}", r.avisos);
        // O YAML escrito roda: lê de volta com os mesmos passos.
        let lido = Fluxo::de_yaml(&f.para_yaml()).unwrap();
        assert_eq!(lido.passos, f.passos);
    }

    #[test]
    fn recusa_o_que_nao_se_repete_e_avisa_coordenada() {
        let e = roteiro(&[("mobile.tocar", json!({"elemento": 4}))]).unwrap_err();
        assert!(e.contains("chamada 1") && e.contains("número"), "{e}");
        assert!(roteiro(&[("mobile.fluxo", json!({"fluxo": "passos: []"}))]).is_err());
        assert!(roteiro(&[("mobile.tela", json!({}))]).is_err());
        let r = roteiro(&[("mobile.tocar", json!({"x": 10, "y": 20}))]).unwrap();
        assert!(r.avisos[0].contains("coordenada"), "{:?}", r.avisos);
        let r = roteiro(&[("mobile.digitar", json!({"valor": "abc"}))]).unwrap();
        assert!(r.avisos[0].contains("sem dizer o campo"), "{:?}", r.avisos);
    }

    #[test]
    fn falha_do_roteiro_nao_copia_a_tela() {
        let e = "\"Pagar\" não apareceu em 3 s. Na tela: \"Saldo R$ 1.234\", \"Maria\"";
        assert_eq!(sem_conteudo_da_tela(e), "\"Pagar\" não apareceu em 3 s.");
        assert_eq!(sem_conteudo_da_tela("tecla \"x\""), "tecla \"x\"");
    }
}
