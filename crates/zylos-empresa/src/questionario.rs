//! F45.14: todo projeto começa com o mesmo questionário curto (voz, regras, o que é pronto,
//! público e o que nunca fazer), gravado na pasta do projeto e perguntado uma vez só. E uma
//! regra contra estrutura em excesso: pastas que só existem para existir.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

pub const ARQUIVO: &str = "questionario.json";

/// As perguntas, nesta ordem: (chave, texto).
pub const PERGUNTAS: [(&str, &str); 5] = [
    ("voz", "Como os textos devem soar?"),
    ("regras", "Que regras sempre valem neste projeto?"),
    ("pronto", "O que é 'pronto' aqui?"),
    ("publico", "Para quem é o resultado?"),
    ("nao_fazer", "O que nunca fazer?"),
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Questionario {
    pub respostas: BTreeMap<String, String>,
    /// Quando a última pergunta foi respondida (RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub respondido_em: Option<String>,
    /// Quando o coordenador fez as perguntas no chat (RFC 3339): elas não se repetem.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perguntado_em: Option<String>,
}

impl Questionario {
    /// O questionário gravado na pasta, ou um vazio se ainda não existe. Arquivo que não se lê
    /// é erro: tratá-lo como vazio faria a próxima gravação apagar as respostas.
    pub fn ler(pasta: &Path) -> Result<Questionario, String> {
        let caminho = pasta.join(ARQUIVO);
        if !caminho.exists() {
            return Ok(Questionario::default());
        }
        let bytes = std::fs::read(&caminho).map_err(|e| format!("ler {ARQUIVO}: {e}"))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{ARQUIVO} ilegível: {e}"))
    }

    pub fn gravar(&self, pasta: &Path) -> Result<(), String> {
        let texto = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
        std::fs::write(pasta.join(ARQUIVO), texto).map_err(|e| e.to_string())
    }

    /// A primeira pergunta ainda sem resposta.
    pub fn proxima_pergunta(&self) -> Option<(&'static str, &'static str)> {
        PERGUNTAS
            .into_iter()
            .find(|(chave, _)| !self.respostas.contains_key(*chave))
    }

    /// Guarda a resposta de uma pergunta conhecida; chave desconhecida é erro.
    pub fn responder(&mut self, chave: &str, texto: &str) -> Result<(), String> {
        if !PERGUNTAS.iter().any(|(c, _)| *c == chave) {
            return Err(format!("pergunta desconhecida: {chave}"));
        }
        if texto.trim().is_empty() {
            return Err(format!("resposta vazia para {chave}"));
        }
        self.respostas
            .insert(chave.to_string(), texto.trim().to_string());
        if self.completo() {
            self.respondido_em = Some(chrono::Utc::now().to_rfc3339());
        }
        Ok(())
    }

    /// Se `resposta` são palavras que a pessoa escreveu num destes `textos` (255). Só as
    /// palavras contam, não a caixa nem a pontuação.
    pub fn e_da_pessoa<'a>(resposta: &str, textos: impl IntoIterator<Item = &'a str>) -> bool {
        // Um espaço em cada ponta: "ata" não casa dentro de "data".
        let palavras = |t: &str| {
            let t = t.to_lowercase();
            let v = t.split(|c: char| !c.is_alphanumeric());
            let v: Vec<_> = v.filter(|p| !p.is_empty()).collect();
            format!(" {} ", v.join(" "))
        };
        let r = palavras(resposta);
        !r.trim().is_empty() && textos.into_iter().any(|t| palavras(t).contains(&r))
    }

    pub fn completo(&self) -> bool {
        self.proxima_pergunta().is_none()
    }

    /// Se o coordenador ainda precisa fazer as perguntas no chat.
    pub fn a_perguntar(&self) -> bool {
        self.perguntado_em.is_none() && !self.completo()
    }

    /// Se a resposta já cobre as perguntas pendentes: exige pelo menos
    /// `min(pendentes, 3)` sinais de "?", onde pendentes é o número de
    /// perguntas sem resposta. Falso quando `a_perguntar()` é falso.
    pub fn foi_perguntado(&self, resposta: &str) -> bool {
        if !self.a_perguntar() {
            return false;
        }
        let pendentes = PERGUNTAS
            .iter()
            .filter(|(chave, _)| !self.respostas.contains_key(*chave))
            .count();
        let exigidas = pendentes.min(3);
        resposta.chars().filter(|c| *c == '?').count() >= exigidas
    }

    /// O que falta responder, para o coordenador perguntar uma vez só e gravar o que vier.
    pub fn pendencias_para_prompt(&self) -> String {
        if self.completo() {
            return String::new();
        }
        // Com as perguntas inteiras à vista, ele as repetia no fim de cada resposta (325).
        if !self.a_perguntar() {
            return "Questionário do projeto: a pessoa já recebeu as perguntas e responde se \
                    quiser. Não as repita, não cobre e não diga que faltam. Se ela responder \
                    alguma, grave as palavras dela com projeto.combinar."
                .into();
        }
        let mut bloco = String::from(
            "Questionário do projeto, ainda sem resposta. Faça estas perguntas à pessoa numa \
             mensagem só, na próxima resposta sua, e siga trabalhando sem esperar. Quem responde \
             é a pessoa, nunca você. Grave cada resposta dela, com as palavras dela, com \
             projeto.combinar:\n",
        );
        for (chave, texto) in PERGUNTAS {
            if !self.respostas.contains_key(chave) {
                bloco.push_str(&format!("- {chave}: {texto}\n"));
            }
        }
        bloco
    }

    /// As respostas num bloco curto para o coordenador do projeto.
    pub fn bloco_para_prompt(&self) -> String {
        let mut bloco = String::from("Combinado com a pessoa no começo do projeto:\n");
        for (chave, texto) in PERGUNTAS {
            if let Some(resposta) = self.respostas.get(chave) {
                bloco.push_str(&format!("- {texto} {resposta}\n"));
            }
        }
        bloco
    }
}

impl crate::Loja {
    /// O questionário do projeto `nome` (vazio se nunca foi respondido ou o nome é inválido).
    pub fn questionario(&self, nome: &str) -> Result<Questionario, String> {
        Questionario::ler(&self.pasta_de(nome).ok_or("nome inválido")?)
    }

    pub fn gravar_questionario(&self, nome: &str, q: &Questionario) -> Result<(), String> {
        let pasta = self.pasta_de(nome).ok_or("nome inválido")?;
        q.gravar(&pasta)
    }
}

fn subpastas_e_arquivos(pasta: &Path) -> (Vec<std::path::PathBuf>, Vec<String>) {
    let mut subpastas = Vec::new();
    let mut arquivos = Vec::new();
    for entrada in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            subpastas.push(caminho);
        } else {
            arquivos.push(entrada.file_name().to_string_lossy().into_owned());
        }
    }
    subpastas.sort();
    arquivos.sort();
    (subpastas, arquivos)
}

/// Pasta de etapa: nome `NN-algo` (dois dígitos e hífen).
fn nome_de_etapa(nome: &str) -> bool {
    let b = nome.as_bytes();
    b.len() > 3 && b[0].is_ascii_digit() && b[1].is_ascii_digit() && b[2] == b'-'
}

/// Quantos níveis seguidos, a partir de `pasta`, têm só uma subpasta e nenhum arquivo.
fn niveis_de_filho_unico(pasta: &Path) -> usize {
    let (subpastas, arquivos) = subpastas_e_arquivos(pasta);
    if subpastas.len() != 1 || !arquivos.is_empty() {
        return 0;
    }
    1 + niveis_de_filho_unico(&subpastas[0])
}

fn excesso_em(raiz: &Path, pasta: &Path, achados: &mut Vec<String>) {
    let (subpastas, arquivos) = subpastas_e_arquivos(pasta);
    let rel = pasta
        .strip_prefix(raiz)
        .unwrap_or(pasta)
        .to_string_lossy()
        .replace('\\', "/");
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if subpastas.is_empty() && arquivos.is_empty() {
        achados.push(format!("{rel}: pasta vazia"));
    } else if subpastas.is_empty() && arquivos == ["_index.md"] {
        achados.push(format!("{rel}: pasta só com _index.md"));
    }
    let tem_contrato = arquivos.iter().any(|a| a == "CONTEXT.md");
    let vazia = subpastas.is_empty() && arquivos.is_empty();
    if nome_de_etapa(&nome) && !vazia && !tem_contrato && !pasta.join("output").is_dir() {
        achados.push(format!("{rel}: pasta de etapa sem CONTEXT.md nem output/"));
    }
    if pasta != raiz && niveis_de_filho_unico(pasta) >= 3 {
        achados.push(format!("{rel}: 3 ou mais níveis de pasta com um filho só"));
        return;
    }
    for sub in subpastas {
        excesso_em(raiz, &sub, achados);
    }
}

/// Estrutura em excesso: pasta vazia, pasta só com `_index.md`, etapa sem `CONTEXT.md` nem
/// `output/`, e cadeia de pastas com um filho só por 3+ níveis.
pub fn excesso(raiz: &Path) -> Vec<String> {
    let mut achados = Vec::new();
    excesso_em(raiz, raiz, &mut achados);
    achados
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn responde_grava_e_nao_pergunta_de_novo() -> Result<(), String> {
        let d = tempfile::tempdir().map_err(|e| e.to_string())?;
        let loja = crate::Loja::nova(d.path());
        let mut q = loja.questionario("acme")?;
        assert_eq!(
            q.proxima_pergunta(),
            Some(("voz", "Como os textos devem soar?"))
        );
        for (chave, _) in PERGUNTAS {
            q.responder(chave, &format!("resposta de {chave}"))?;
        }
        loja.gravar_questionario("acme", &q)?;

        let relido = crate::Loja::nova(d.path()).questionario("acme")?;
        std::fs::write(d.path().join("acme").join(ARQUIVO), "{quebrado")
            .map_err(|e| e.to_string())?;
        assert!(loja.questionario("acme").is_err());
        assert!(relido.completo());
        assert_eq!(relido.proxima_pergunta(), None);
        assert!(relido.respondido_em.is_some());
        let bloco = relido.bloco_para_prompt();
        for (chave, texto) in PERGUNTAS {
            assert!(
                bloco.contains(&format!("{texto} resposta de {chave}")),
                "{bloco}"
            );
        }
        assert!(q.responder("outra", "x").is_err());
        assert!(q.responder("voz", "  ").is_err());
        Ok(())
    }

    #[test]
    fn so_vale_o_que_a_pessoa_escreveu() {
        let chat = [
            "Quero um site.",
            "1. Voz formal,  e direta\n2. Nada de gírias.",
        ];
        for (resposta, vale) in [
            ("voz formal, e direta.", true),
            ("Voz formal e direta", true),
            ("Nada de gírias", true),
            ("nada de gíria", false),
            ("Clientes da loja", false),
            ("...", false),
        ] {
            assert_eq!(
                Questionario::e_da_pessoa(resposta, chat),
                vale,
                "{resposta}"
            );
        }
    }

    #[test]
    fn foi_perguntado_exige_sinais_de_interrogacao_suficientes() {
        let d = tempfile::tempdir().unwrap();
        let loja = crate::Loja::nova(d.path());
        let mut q = loja.questionario("acme").unwrap();
        assert!(!q.foi_perguntado(""));
        assert!(!q.foi_perguntado("uma pergunta?"));
        assert!(!q.foi_perguntado("duas perguntas??"));
        assert!(q.foi_perguntado("tres perguntas???"));
        assert!(q.foi_perguntado("tres perguntas??? e mais uma?"));
        for (chave, _) in PERGUNTAS {
            q.responder(chave, &format!("resposta de {chave}")).unwrap();
        }
        assert!(!q.foi_perguntado("???"));
    }

    #[test]
    fn excesso_acha_os_quatro_casos_e_poupa_o_normal() -> std::io::Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        std::fs::create_dir_all(r.join("vazia"))?;
        std::fs::create_dir_all(r.join("so_indice"))?;
        std::fs::write(r.join("so_indice/_index.md"), "x")?;
        std::fs::create_dir_all(r.join("etapas/02-revisao"))?;
        std::fs::write(r.join("etapas/02-revisao/notas.md"), "x")?;
        std::fs::create_dir_all(r.join("fundo/a/b/c"))?;
        std::fs::write(r.join("fundo/a/b/c/x.md"), "x")?;
        // Normal: etapa com contrato e saída, pasta com notas.
        std::fs::create_dir_all(r.join("etapas/01-pesquisa/output"))?;
        std::fs::write(r.join("etapas/01-pesquisa/CONTEXT.md"), "x")?;
        std::fs::write(r.join("etapas/01-pesquisa/output/r.md"), "x")?;

        assert_eq!(
            excesso(r),
            vec![
                "etapas/02-revisao: pasta de etapa sem CONTEXT.md nem output/".to_string(),
                "fundo: 3 ou mais níveis de pasta com um filho só".to_string(),
                "so_indice: pasta só com _index.md".to_string(),
                "vazia: pasta vazia".to_string(),
            ]
        );
        Ok(())
    }
}
