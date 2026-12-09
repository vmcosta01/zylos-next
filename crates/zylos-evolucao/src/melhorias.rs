//! Trilha D, PR 3 (D.7 a D.10): a lista de melhorias e as travas antes de o zylos abrir um PR
//! com uma mudança no próprio código.
//!
//! - **D.8, lista de melhorias.** [`Backlog`] em `estado/trilha-d/melhorias.json`, alimentada
//!   pelo caçador ([`Backlog::alimentar_do_cacador`]), pelo minerador e pela pauta. Ordem por dor.
//! - **Limites aprovados (02/12).** [`pode_abrir`]: no máximo 3 PRs da trilha abertos, só 1 deles
//!   com função grande, US$ 2 por dia, e nunca cofre, permissões, aprovações ou tetos de gasto
//!   ([`caminho_proibido`]).
//! - **D.10, função grande.** Começa como uma ideia de 3 linhas ([`Ideia`]) que o Victor aprova
//!   antes de construir.
//! - **D.9, tela nova.** PR que mexe em tela precisa das 8 capturas ([`capturas_faltando`]).
//! - **D.7 (O5).** Sai de rascunho só com 3 revisões limpas de pelo menos 2 famílias de modelo,
//!   todas no commit atual ([`pode_sair_de_rascunho`]).

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::evolucao::Pastas;

/// Teto de gasto por dia da trilha D, em dólares (aprovado em 02/12).
pub const TETO_DIA_USD: f64 = 2.0;
/// PRs da trilha abertos ao mesmo tempo.
pub const MAX_PRS_ABERTOS: usize = 3;
/// Dos abertos, quantos podem ser função grande.
pub const MAX_GRANDES: usize = 1;
/// Revisões limpas para sair de rascunho (O5).
pub const REVISOES_LIMPAS: usize = 3;
/// Famílias de modelo diferentes entre essas revisões (O5).
pub const FAMILIAS_MINIMAS: usize = 2;

/// Arquivo da lista.
pub fn caminho_do_backlog(p: &Pastas) -> PathBuf {
    p.estado.join("trilha-d").join("melhorias.json")
}

/// De onde veio a melhoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fonte {
    Cacador,
    Minerador,
    Pauta,
    Pessoa,
}

/// Tamanho da mudança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tamanho {
    /// Correção ou ajuste de tela: vai direto para PR.
    Pequena,
    /// Função nova grande: precisa da ideia aprovada antes.
    Grande,
}

/// Em que pé está a melhoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Situacao {
    /// Na fila, esperando a vez.
    Aberta,
    /// Grande, esperando o Victor aprovar a ideia.
    EsperaIdeia,
    /// PR aberto com este número.
    EmPr { numero: u64 },
    /// Entrou no master.
    Feita,
    /// Descartada, com o motivo.
    Descartada { motivo: String },
}

/// A ideia de 3 linhas de uma função grande (D.10).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ideia {
    pub o_que: String,
    pub por_que: String,
    pub custo: String,
    /// `true` só depois do "sim" do Victor.
    #[serde(default)]
    pub aprovada: bool,
}

impl Ideia {
    /// Cada campo não vazio, de uma linha só (sem `\n`), com no máximo 200 caracteres.
    pub fn validar(&self) -> Result<(), String> {
        for (nome, valor) in [
            ("o quê", &self.o_que),
            ("por quê", &self.por_que),
            ("custo", &self.custo),
        ] {
            if valor.is_empty() {
                return Err(format!("{nome}: vazio"));
            }
            if valor.contains('\n') {
                return Err(format!("{nome}: mais de uma linha"));
            }
            if valor.chars().count() > 200 {
                return Err(format!("{nome}: mais de 200 caracteres"));
            }
        }
        Ok(())
    }

    /// As 3 linhas, como vão para o Victor: "O quê: ...\nPor quê: ...\nCusto: ...".
    pub fn texto(&self) -> String {
        format!(
            "O quê: {}\nPor quê: {}\nCusto: {}",
            self.o_que, self.por_que, self.custo
        )
    }
}

/// Uma melhoria da lista.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Melhoria {
    /// Identificador estável: o hash do achado do caçador, ou o da origem.
    pub id: String,
    pub fonte: Fonte,
    pub titulo: String,
    /// O que está errado ou falta, em palavras simples.
    pub descricao: String,
    /// Quanto dói (0 a 100): falhas reais repetidas valem mais.
    pub dor: u32,
    pub tamanho: Tamanho,
    #[serde(default)]
    pub ideia: Option<Ideia>,
    pub situacao: Situacao,
    pub criada: DateTime<Utc>,
    /// Arquivos que a mudança deve criar (caminho relativo à raiz, conteúdo).
    #[serde(default)]
    pub arquivos: Vec<(String, String)>,
}

/// A lista.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Backlog {
    pub itens: Vec<Melhoria>,
}

impl Backlog {
    /// Lê do disco; sem arquivo = lista vazia.
    pub fn ler(p: &Pastas) -> Result<Self, String> {
        let c = caminho_do_backlog(p);
        match std::fs::read_to_string(&c) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", c.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(format!("{}: {e}", c.display())),
        }
    }

    /// Grava no disco (arquivo temporário e troca, para não deixar meio arquivo).
    pub fn gravar(&self, p: &Pastas) -> Result<(), String> {
        let c = caminho_do_backlog(p);
        if let Some(d) = c.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        let tmp = c.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, json).map_err(|e| format!("{}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &c).map_err(|e| format!("{}: {e}", c.display()))
    }

    /// Acrescenta se o `id` ainda não está na lista (em qualquer situação). Melhoria grande
    /// entra como `EsperaIdeia`, a não ser que a ideia já venha aprovada. Devolve `true` se
    /// entrou.
    pub fn adicionar(&mut self, m: Melhoria) -> bool {
        todo!("T1: {m:?} {:?}", self.itens)
    }

    /// As abertas (prontas para virar PR), da maior dor para a menor; empate: a mais antiga
    /// primeiro, depois o `id`.
    pub fn proximas(&self) -> Vec<&Melhoria> {
        todo!("T1")
    }

    /// Lê as propostas do caçador (`estado/cacador/propostas/<hash>/achado.json`, um
    /// `AchadoJulgado`) e acrescenta cada uma como melhoria pequena da fonte `Cacador`, com
    /// dor 60, o teste como arquivo novo em `<crate>/tests/cacador_<8 primeiros do hash>.rs` e
    /// título "Falha em <arquivo>:<linha>". Devolve quantas entraram. Proposta ilegível é
    /// pulada.
    pub fn alimentar_do_cacador(&mut self, p: &Pastas, agora: DateTime<Utc>) -> usize {
        todo!("T1: {} {agora}", p.estado.display())
    }

    /// Muda a situação da melhoria `id`. `false` se não existe.
    pub fn marcar(&mut self, id: &str, s: Situacao) -> bool {
        match self.itens.iter_mut().find(|m| m.id == id) {
            Some(m) => {
                m.situacao = s;
                true
            }
            None => false,
        }
    }
}

/// `Some(motivo)` se o caminho é de algo que a trilha D nunca toca: cofre (`zylos-vault`),
/// permissões e aprovações (`zylos-approval`, `zylos-auth`, `permiss`, `aprovac`), tetos de
/// gasto (`orcamento`, `teto`, `limite_gasto`), workflows do CI (`.github/`) e o selo do
/// separado (`heldout`). Compara em minúsculas e com `/`.
pub fn caminho_proibido(caminho: &str) -> Option<String> {
    todo!("T3: {caminho}")
}

/// Um PR da trilha D que está aberto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrAberto {
    pub numero: u64,
    pub grande: bool,
}

/// Pode abrir um PR para `m`? Confere, nesta ordem: situação `Aberta`; melhoria grande com
/// ideia aprovada; nenhum arquivo em [`caminho_proibido`]; menos de [`MAX_PRS_ABERTOS`]
/// abertos; se grande, menos de [`MAX_GRANDES`] grandes abertos; `gasto_hoje_usd +
/// custo_estimado_usd <= TETO_DIA_USD`. `Err` diz o primeiro motivo, em português simples.
pub fn pode_abrir(
    m: &Melhoria,
    abertos: &[PrAberto],
    gasto_hoje_usd: f64,
    custo_estimado_usd: f64,
) -> Result<(), String> {
    todo!("T3: {m:?} {abertos:?} {gasto_hoje_usd} {custo_estimado_usd}")
}

/// `true` se o caminho é de tela: `apps/zylos-cockpit/`, `apps/zylos-desktop/` (menos
/// `src-tauri/src/`), arquivos `.css`, `.html` ou de `estilos/`/`temas/`.
pub fn e_tela(caminho: &str) -> bool {
    let c = caminho.replace('\\', "/").to_lowercase();
    if c.starts_with("apps/zylos-cockpit/") {
        return true;
    }
    if c.starts_with("apps/zylos-desktop/") && !c.contains("src-tauri/src/") {
        return true;
    }
    if c.ends_with(".css") || c.ends_with(".html") {
        return true;
    }
    c.split('/').any(|p| p == "estilos" || p == "temas")
}

/// Os 8 nomes de captura exigidos (D.9): `{antes,depois}-{computador,celular}-{claro,escuro}.png`.
pub fn capturas_exigidas() -> Vec<String> {
    let mut v = vec![];
    for quando in ["antes", "depois"] {
        for onde in ["computador", "celular"] {
            for tema in ["claro", "escuro"] {
                v.push(format!("{quando}-{onde}-{tema}.png"));
            }
        }
    }
    v
}

/// D.9: se algum caminho do diff é de tela, devolve as capturas de [`capturas_exigidas`] que
/// não estão em `pasta` como arquivo não vazio. Sem tela no diff = lista vazia.
pub fn capturas_faltando(caminhos: &[String], pasta: &Path) -> Vec<String> {
    if !caminhos.iter().any(|c| e_tela(c)) {
        return vec![];
    }
    let mut faltando = vec![];
    for nome in capturas_exigidas() {
        let arquivo = pasta.join(&nome);
        let ok = match std::fs::metadata(&arquivo) {
            Ok(m) => m.is_file() && m.len() > 0,
            Err(_) => false,
        };
        if !ok {
            faltando.push(nome);
        }
    }
    faltando
}

/// Uma revisão de um PR da trilha (O5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revisao {
    /// Commit revisado.
    pub sha: String,
    /// Id do modelo (a família sai de [`crate::cacador::familia_do_modelo`]).
    pub modelo: String,
    /// `true` = nenhum problema apontado.
    pub limpa: bool,
}

/// O5: pode sair de rascunho no commit `sha_atual`? Só contam revisões desse commit (código
/// mudou = zera). Precisa de pelo menos [`REVISOES_LIMPAS`] limpas, de pelo menos
/// [`FAMILIAS_MINIMAS`] famílias diferentes, e nenhuma revisão desse commit com problema.
/// O mesmo modelo revisando duas vezes conta uma vez só. `Err` diz o que falta.
pub fn pode_sair_de_rascunho(revisoes: &[Revisao], sha_atual: &str) -> Result<(), String> {
    let neste_commit: Vec<&Revisao> = revisoes.iter().filter(|r| r.sha == sha_atual).collect();
    if let Some(r) = neste_commit.iter().find(|r| !r.limpa) {
        return Err(format!(
            "a revisão de {} apontou problema neste commit",
            r.modelo
        ));
    }
    let mut modelos_limpos: Vec<&str> = neste_commit
        .iter()
        .filter(|r| r.limpa)
        .map(|r| r.modelo.as_str())
        .collect();
    modelos_limpos.sort();
    modelos_limpos.dedup();
    let mut familias: Vec<String> = modelos_limpos
        .iter()
        .map(|m| crate::cacador::familia_do_modelo(m))
        .collect();
    familias.sort();
    familias.dedup();
    let faltam_revisoes = REVISOES_LIMPAS.saturating_sub(modelos_limpos.len());
    let faltam_familias = FAMILIAS_MINIMAS.saturating_sub(familias.len());
    if faltam_revisoes > 0 && faltam_familias > 0 {
        Err(format!(
            "faltam {} revisão(ões) limpa(s) e {} família(s) de modelo",
            faltam_revisoes, faltam_familias
        ))
    } else if faltam_revisoes > 0 {
        Err(format!("faltam {} revisão(ões) limpa(s)", faltam_revisoes))
    } else if faltam_familias > 0 {
        Err(format!("faltam {} família(s) de modelo", faltam_familias))
    } else {
        Ok(())
    }
}

/// Corpo do PR em português simples, para o Victor (que não programa): o que estava errado,
/// o que muda para ele, de onde veio, e as travas: "Revisão: à parte" ou "Revisão: normal"
/// conforme `revisao_isolada`, as capturas que faltam (se houver) e a lista de revisões que o
/// PR ainda precisa (O5). Termina com a linha `Melhoria: <id>`.
pub fn corpo_do_pr(m: &Melhoria, revisao_isolada: bool, capturas_que_faltam: &[String]) -> String {
    let mut linhas: Vec<String> = vec![
        format!("## {}", m.titulo),
        format!("**O que estava errado:** {}", m.descricao),
        format!(
            "**De onde veio:** {}",
            match m.fonte {
                Fonte::Cacador => "o caçador de falhas",
                Fonte::Minerador => "o minerador de erros",
                Fonte::Pauta => "a pauta do que o zylos não soube",
                Fonte::Pessoa => "um pedido seu",
            }
        ),
    ];
    linhas.push(match m.tamanho {
        Tamanho::Pequena => {
            "**O que muda para você:** uma correção pequena; nada muda no seu uso além de o erro sumir".to_string()
        }
        Tamanho::Grande => match m.ideia.as_ref() {
            Some(i) => format!("**O que muda para você:** {}", i.o_que),
            None => "**O que muda para você:** uma função nova grande".to_string(),
        },
    });
    linhas.push(if revisao_isolada {
        "Revisão: à parte, porque mexe em teste que já existia".to_string()
    } else {
        "Revisão: normal".to_string()
    });
    if !capturas_que_faltam.is_empty() {
        linhas.push(format!(
            "Faltam as capturas: {}",
            capturas_que_faltam.join(", ")
        ));
    }
    linhas.push(format!(
        "Sai de rascunho só com {} revisões limpas de pelo menos {} famílias de modelo.",
        REVISOES_LIMPAS, FAMILIAS_MINIMAS
    ));
    linhas.push(format!("Melhoria: {}", m.id));
    linhas.join("\n")
}

#[cfg(test)]
mod testes_t4 {
    use super::*;

    #[test]
    fn cockpit_e_tela_mesmo_com_rs() {
        assert!(e_tela("apps/zylos-cockpit/src/x.rs"));
    }

    #[test]
    fn tauri_src_nao_e_tela() {
        assert!(!e_tela("apps/zylos-desktop/src-tauri/src/main.rs"));
    }

    #[test]
    fn desktop_html_e_tela() {
        assert!(e_tela("apps/zylos-desktop/index.html"));
    }

    #[test]
    fn estilos_e_tela() {
        assert!(e_tela("crates/x/estilos/base.toml"));
    }

    #[test]
    fn lib_rs_nao_e_tela() {
        assert!(!e_tela("crates/x/src/lib.rs"));
    }

    #[test]
    fn barra_invertida_normalizada() {
        assert!(e_tela("apps\\zylos-cockpit\\src\\x.rs"));
        assert!(!e_tela("apps\\zylos-desktop\\src-tauri\\src\\main.rs"));
    }

    #[test]
    fn sem_tela_no_diff_devolve_vazio() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let v = capturas_faltando(&["crates/x/src/lib.rs".to_string()], dir.path());
        assert!(v.is_empty());
    }

    #[test]
    fn com_tela_e_pasta_vazia_devolve_oito() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let v = capturas_faltando(&["apps/zylos-desktop/index.html".to_string()], dir.path());
        assert_eq!(v.len(), 8);
        assert_eq!(v, capturas_exigidas());
    }

    #[test]
    fn oito_arquivos_mas_um_vazio_devolve_um() {
        let dir = tempfile::tempdir().expect("pasta temporária");
        let exigidas = capturas_exigidas();
        for (i, nome) in exigidas.iter().enumerate() {
            let caminho = dir.path().join(nome);
            if i == 3 {
                std::fs::write(&caminho, b"").expect("escrever vazio");
            } else {
                std::fs::write(&caminho, b"png").expect("escrever captura");
            }
        }
        let v = capturas_faltando(&["apps/zylos-desktop/index.html".to_string()], dir.path());
        assert_eq!(v, vec![exigidas[3].clone()]);
    }

    #[test]
    fn pasta_inexistente_devolve_oito() {
        let v = capturas_faltando(
            &["apps/zylos-desktop/index.html".to_string()],
            Path::new("/nao/existe/capturas"),
        );
        assert_eq!(v.len(), 8);
    }
}

#[cfg(test)]
mod testes_t5 {
    use super::*;

    fn melhoria_exemplo() -> Melhoria {
        Melhoria {
            id: "abc123".to_string(),
            fonte: Fonte::Cacador,
            titulo: "Erro na lista de contas".to_string(),
            descricao: "A lista travava quando havia uma conta sem nome.".to_string(),
            dor: 60,
            tamanho: Tamanho::Pequena,
            ideia: None,
            situacao: Situacao::Aberta,
            criada: chrono::Utc::now(),
            arquivos: vec![],
        }
    }

    fn revisao(sha: &str, modelo: &str, limpa: bool) -> Revisao {
        Revisao {
            sha: sha.to_string(),
            modelo: modelo.to_string(),
            limpa,
        }
    }

    #[test]
    fn tres_limpas_de_duas_familias_passam() -> Result<(), String> {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "gpt-6-astra", true),
            revisao(sha, "z-ai/glm-5.3", true),
        ];
        pode_sair_de_rascunho(&revisoes, sha)
    }

    #[test]
    fn tres_limpas_de_uma_familia_falham() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "claude-opus-5-5", true),
            revisao(sha, "claude-sonnet-5-5", true),
            revisao(sha, "claude-fable-5.2", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "deveria falhar com uma família só");
    }

    #[test]
    fn revisoes_de_outro_sha_nao_contam() {
        let revisoes = vec![
            revisao("outro", "modelo-a", true),
            revisao("outro", "modelo-b", true),
            revisao("outro", "modelo-c", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, "atual");
        assert!(r.is_err(), "revisões de outro sha não deveriam contar");
    }

    #[test]
    fn revisao_com_problema_falha() {
        let sha = "abc";
        let revisoes = vec![revisao(sha, "modelo-a", false)];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(
            r.unwrap_err().contains("apontou problema neste commit"),
            "mensagem esperada com o motivo do problema"
        );
    }

    #[test]
    fn mesmo_modelo_tres_vezes_conta_um() {
        let sha = "abc";
        let revisoes = vec![
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
            revisao(sha, "modelo-a", true),
        ];
        let r = pode_sair_de_rascunho(&revisoes, sha);
        assert!(r.is_err(), "o mesmo modelo repetido conta uma vez só");
    }

    #[test]
    fn corpo_do_pr_pequeno_sem_capturas() {
        let m = melhoria_exemplo();
        let corpo = corpo_do_pr(&m, false, &[]);
        assert!(corpo.contains("## Erro na lista de contas"), "título");
        assert!(
            corpo.contains("**De onde veio:** o caçador de falhas"),
            "fonte"
        );
        assert!(corpo.contains("Revisão: normal"), "linha de revisão normal");
        assert!(
            !corpo.contains("Faltam as capturas"),
            "sem capturas faltando"
        );
        assert!(
            corpo
                .lines()
                .last()
                .map(|l| l == "Melhoria: abc123")
                .unwrap_or(false),
            "última linha deve ser Melhoria: abc123"
        );
    }

    #[test]
    fn corpo_do_pr_com_revisao_isolada_e_capturas() {
        let mut m = melhoria_exemplo();
        m.tamanho = Tamanho::Grande;
        m.ideia = Some(Ideia {
            o_que: "deixa a lista carregar rápido".to_string(),
            por_que: "hoje ela trava".to_string(),
            custo: "2 dias".to_string(),
            aprovada: true,
        });
        let faltam = vec![
            "antes-celular-claro.png".to_string(),
            "depois-celular-escuro.png".to_string(),
        ];
        let corpo = corpo_do_pr(&m, true, &faltam);
        assert!(
            corpo.contains("Revisão: à parte, porque mexe em teste que já existia"),
            "linha de revisão à parte"
        );
        assert!(
            corpo
                .contains("Faltam as capturas: antes-celular-claro.png, depois-celular-escuro.png"),
            "capturas faltando"
        );
        assert!(
            corpo.contains("**O que muda para você:** deixa a lista carregar rápido"),
            "linha o_que para grande"
        );
        assert!(
            corpo
                .lines()
                .last()
                .map(|l| l == "Melhoria: abc123")
                .unwrap_or(false),
            "termina com Melhoria: id"
        );
    }
}

#[cfg(test)]
mod testes_t2 {
    use super::*;

    fn ideia_valida() -> Ideia {
        Ideia {
            o_que: "Nova função de busca".into(),
            por_que: "Facilita achar melhorias".into(),
            custo: "Cerca de dois dólares".into(),
            aprovada: false,
        }
    }

    #[test]
    fn ideia_valida_passa() -> Result<(), String> {
        ideia_valida().validar()
    }

    #[test]
    fn campo_vazio_falha() -> Result<(), String> {
        let casos = [
            (
                "o quê",
                Ideia {
                    o_que: String::new(),
                    ..ideia_valida()
                },
            ),
            (
                "por quê",
                Ideia {
                    por_que: String::new(),
                    ..ideia_valida()
                },
            ),
            (
                "custo",
                Ideia {
                    custo: String::new(),
                    ..ideia_valida()
                },
            ),
        ];
        for (campo, i) in casos {
            let e = i.validar().err().expect("campo vazio devia falhar");
            assert!(e.contains(campo) && e.contains("vazio"), "{}", e);
        }
        Ok(())
    }

    #[test]
    fn com_quebra_de_linha_falha() -> Result<(), String> {
        let mut i = ideia_valida();
        i.o_que = "duas\nlinhas".into();
        let e = i.validar().err().expect("quebra de linha devia falhar");
        assert!(
            e.contains("o quê") && e.contains("mais de uma linha"),
            "{}",
            e
        );
        Ok(())
    }

    #[test]
    fn com_201_caracteres_falha() -> Result<(), String> {
        let mut i = ideia_valida();
        i.custo = "a".repeat(201);
        let e = i.validar().err().expect("201 caracteres devia falhar");
        assert!(
            e.contains("custo") && e.contains("mais de 200 caracteres"),
            "{}",
            e
        );
        Ok(())
    }

    #[test]
    fn com_200_caracteres_passa() -> Result<(), String> {
        let mut i = ideia_valida();
        i.custo = "a".repeat(200);
        i.validar()
    }

    #[test]
    fn texto_tem_as_tres_linhas_na_ordem() {
        let t = ideia_valida().texto();
        let linhas: Vec<&str> = t.split('\n').collect();
        assert_eq!(linhas.len(), 3);
        assert_eq!(linhas[0], "O quê: Nova função de busca");
        assert_eq!(linhas[1], "Por quê: Facilita achar melhorias");
        assert_eq!(linhas[2], "Custo: Cerca de dois dólares");
    }
}
