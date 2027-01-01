//! Cuida das issues abertas com as regras de [`crate::conversa`] (F57.15): aponta a repetida,
//! marca a corrigida no ramo principal e fecha só quando a correção saiu numa versão. Desligado
//! por padrão (`cuidar_issues`), porque fala e fecha em público.

use crate::conversa::{self, Acao, Correcao, Issue, MARCA};
use crate::forja::{ErroForja, Forja};

const CORRIGIDO: &str = "Corrigido n";

/// Uma volta pelas issues abertas. Devolve o que fez, em frases curtas.
pub async fn cuidar(forja: &dyn Forja, donos: &[String]) -> Result<Vec<String>, ErroForja> {
    let issues = forja.issues_abertas().await?;
    if issues.is_empty() {
        return Ok(Vec::new());
    }
    let commits = forja.commits_principal().await?;
    let mut feitos = Vec::new();
    for Issue { numero, .. } in &issues {
        let correcao = conversa::correcao(&commits, *numero);
        let versao = match &correcao {
            Correcao::NoMaster { sha } => forja.versao_com(sha).await?,
            Correcao::Aberta => None,
        };
        let comentarios = forja.comentarios_com_autor(*numero).await?;
        let texto = match (&correcao, &versao) {
            (Correcao::NoMaster { .. }, Some(v)) => format!("{CORRIGIDO}a versão {v}."),
            (Correcao::NoMaster { sha }, None) => {
                let curto: String = sha.chars().take(7).collect();
                format!("{CORRIGIDO}o ramo principal ({curto}). Fecho quando sair numa versão.")
            }
            // Só um `Revert` à vista desfaz: a correção antiga demais para a lista de commits
            // não quer dizer que voltou atrás.
            (Correcao::Aberta, _) if conversa::revertida(&commits, *numero) => {
                let marca = format!("{MARCA}\n{CORRIGIDO}");
                if !comentarios.iter().any(|c| c.corpo.starts_with(&marca)) {
                    continue;
                }
                "A correção foi desfeita; a issue continua aberta.".to_string()
            }
            (Correcao::Aberta, _) => {
                let eu = issues.iter().find(|i| i.numero == *numero);
                match eu.and_then(|i| conversa::repetida_de(i, &issues)) {
                    Some(n) => format!("Repetida de #{n}."),
                    None => continue,
                }
            }
        };
        let ja_disse = match conversa::plano_comentario(&comentarios, donos, &texto) {
            Acao::Criar(corpo) => {
                forja.comentar(*numero, &corpo).await?;
                feitos.push(format!("#{numero}: {texto}"));
                true
            }
            Acao::Editar { id, texto: corpo } => {
                forja.editar_comentario(id, &corpo).await?;
                feitos.push(format!("#{numero}: {texto}"));
                true
            }
            // Igual ao que já está lá, ou um dono falou depois: aí o zylos não mexe na issue.
            Acao::Nada => comentarios
                .last()
                .is_some_and(|c| c.corpo.trim() == format!("{MARCA}\n{texto}")),
        };
        if ja_disse && conversa::pode_fechar(&correcao, |_| versao.is_some()) {
            forja.fechar_issue(*numero).await?;
            feitos.push(format!("#{numero}: fechada"));
        }
    }
    Ok(feitos)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::conversa::{Comentario, Commit};
    use std::sync::Mutex;

    #[derive(Default)]
    struct Falsa {
        issues: Vec<Issue>,
        commits: Mutex<Vec<Commit>>,
        versao: Mutex<Option<String>>,
        comentarios: Mutex<Vec<(u64, Comentario)>>,
        fechadas: Mutex<Vec<u64>>,
    }

    #[async_trait::async_trait]
    impl Forja for Falsa {
        async fn issues_abertas(&self) -> Result<Vec<Issue>, ErroForja> {
            Ok(self.issues.clone())
        }
        async fn commits_principal(&self) -> Result<Vec<Commit>, ErroForja> {
            Ok(self.commits.lock().unwrap().clone())
        }
        async fn versao_com(&self, _: &str) -> Result<Option<String>, ErroForja> {
            Ok(self.versao.lock().unwrap().clone())
        }
        async fn fechar_issue(&self, n: u64) -> Result<(), ErroForja> {
            self.fechadas.lock().unwrap().push(n);
            Ok(())
        }
        async fn comentarios_com_autor(&self, n: u64) -> Result<Vec<Comentario>, ErroForja> {
            let cs = self.comentarios.lock().unwrap();
            Ok(cs
                .iter()
                .filter(|(i, _)| *i == n)
                .map(|(_, c)| c.clone())
                .collect())
        }
        async fn comentar(&self, n: u64, texto: &str) -> Result<(), ErroForja> {
            self.dizer(n, "zylos-bot", texto);
            Ok(())
        }
        async fn editar_comentario(&self, id: u64, texto: &str) -> Result<(), ErroForja> {
            let mut cs = self.comentarios.lock().unwrap();
            cs.iter_mut().find(|(_, c)| c.id == id).unwrap().1.corpo = texto.into();
            Ok(())
        }
        async fn prs_abertos(&self) -> Result<Vec<crate::modelo::Pr>, ErroForja> {
            Ok(vec![])
        }
        async fn arquivos(&self, _: u64) -> Result<Vec<crate::modelo::ArquivoMudado>, ErroForja> {
            Ok(vec![])
        }
        async fn autores_commits(&self, _: u64) -> Result<Vec<(String, String)>, ErroForja> {
            Ok(vec![])
        }
        async fn checks(&self, _: &str) -> Result<Vec<crate::modelo::Check>, ErroForja> {
            Ok(vec![])
        }
        async fn log_check(&self, _: &crate::modelo::Check) -> Result<Option<String>, ErroForja> {
            Ok(None)
        }
        async fn rodar_de_novo(&self, _: u64) -> Result<(), ErroForja> {
            Ok(())
        }
        async fn marcar_pronto(&self, _: u64) -> Result<(), ErroForja> {
            Ok(())
        }
        async fn merge(&self, _: u64, _: &str, _: &str) -> Result<String, ErroForja> {
            Ok(String::new())
        }
        async fn apagar_ramo(&self, _: &str) -> Result<(), ErroForja> {
            Ok(())
        }
        async fn abrir_pr(&self, _: &str, _: &str, _: &str, _: bool) -> Result<u64, ErroForja> {
            Ok(0)
        }
        async fn sha_principal(&self) -> Result<String, ErroForja> {
            Ok(String::new())
        }
    }

    impl Falsa {
        fn nova(titulos: &[&str]) -> Falsa {
            let issues = titulos.iter().zip(1..).map(|(t, numero)| Issue {
                numero,
                titulo: t.to_string(),
                corpo: String::new(),
            });
            Falsa {
                issues: issues.collect(),
                ..Falsa::default()
            }
        }
        fn commit(&self, sha: &str, mensagem: &str) {
            self.commits.lock().unwrap().push(Commit {
                sha: sha.into(),
                mensagem: mensagem.into(),
            });
        }
        fn dizer(&self, n: u64, autor: &str, corpo: &str) {
            let mut cs = self.comentarios.lock().unwrap();
            let id = cs.len() as u64 + 1;
            let (autor, corpo) = (autor.into(), corpo.into());
            cs.push((n, Comentario { id, autor, corpo }));
        }
        fn ditos(&self) -> Vec<String> {
            let cs = self.comentarios.lock().unwrap();
            cs.iter().map(|(n, c)| format!("{n} {}", c.corpo)).collect()
        }
        async fn volta(&self) -> Vec<String> {
            cuidar(self, &["dono".to_string()]).await.unwrap()
        }
    }

    #[tokio::test]
    async fn repetida_aponta_a_mais_antiga_uma_vez_so() {
        let f = Falsa::nova(&["Trava ao abrir", "trava ao abrir!", "Outra"]);
        assert_eq!(f.volta().await, ["#2: Repetida de #1."]);
        assert!(f.volta().await.is_empty());
        assert_eq!(f.ditos().len(), 1);
    }

    #[tokio::test]
    async fn corrigida_avisa_e_so_fecha_com_a_versao() {
        let f = Falsa::nova(&["Trava ao abrir"]);
        f.commit("abc1234def", "fix: #1 não trava");
        f.volta().await;
        assert!(f.ditos()[0].contains("Corrigido no ramo principal (abc1234)"));
        assert!(f.fechadas.lock().unwrap().is_empty());
        *f.versao.lock().unwrap() = Some("v1.2.0".into());
        f.volta().await;
        assert_eq!(f.ditos().len(), 1, "edita no lugar");
        assert!(f.ditos()[0].contains("Corrigido na versão v1.2.0."));
        assert_eq!(*f.fechadas.lock().unwrap(), [1]);
    }

    #[tokio::test]
    async fn revert_desmarca_mas_commit_que_saiu_da_lista_nao() {
        let f = Falsa::nova(&["Trava ao abrir"]);
        f.commit("abc1234def", "fix: #1 não trava");
        f.volta().await;
        f.commits.lock().unwrap().clear();
        assert!(f.volta().await.is_empty());
        f.commit("abc1234def", "fix: #1 não trava");
        f.commit("fff", "Revert \"fix\"\n\nThis reverts commit abc1234def.");
        f.volta().await;
        assert!(f.ditos()[0].contains("desfeita"), "{:?}", f.ditos());
        assert!(f.volta().await.is_empty());
    }

    #[tokio::test]
    async fn dono_que_falou_depois_segura_o_fechamento() {
        let f = Falsa::nova(&["Trava ao abrir"]);
        f.commit("abc1234def", "fix: #1 não trava");
        f.volta().await;
        f.dizer(1, "dono", "aqui ainda trava");
        *f.versao.lock().unwrap() = Some("v1.2.0".into());
        assert!(f.volta().await.is_empty());
        assert!(f.fechadas.lock().unwrap().is_empty());
    }
}
