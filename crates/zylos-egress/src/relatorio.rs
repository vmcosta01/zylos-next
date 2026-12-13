//! Relatório de problema pronto para colar numa issue pública (F57.6).
//!
//! O repositório é público, então nada do que sai daqui pode levar dado da pessoa:
//! - cada campo tem tipo; valor que não cabe no tipo vira `<invalido>` inteiro (nunca pela metade);
//! - caminho vira só a forma (`<caminho: 4 partes, .rs>`);
//! - nomes conhecidos (usuário, máquina) viram `<usuario>`;
//! - chave, senha, segredo conhecido, e-mail, CPF, telefone e afins viram `<removido:tipo>`;
//! - o texto final tem no máximo [`LIMITE`] bytes;
//! - [`Relatorio::codigo`] junta repetidos: o mesmo erro em máquinas diferentes dá o mesmo código.
//!
//! Este módulo só monta o texto. Enviar é da pessoa: quem chama mostra e espera ela apertar.

use std::sync::LazyLock;

use regex::Regex;
use sha2::{Digest, Sha256};

use crate::varredura::{senhas, trechos_no_texto, Segredos, Tipo};

/// Tamanho máximo do relatório pronto, em bytes.
pub const LIMITE: usize = 4096;
/// O que entra no lugar de um campo que não cabe no tipo.
pub const INVALIDO: &str = "<invalido>";

const SISTEMAS: [&str; 6] = ["linux", "windows", "macos", "android", "ios", "freebsd"];
const MAX_PASSOS: usize = 20;

static VERSAO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[0-9A-Za-z.+\-]{1,40}$").unwrap());
static COMANDO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9][a-z0-9 _\-]{0,60}$").unwrap());
/// Caminho Windows (`C:\...`, `\\servidor\...`) ou Unix (`/...`, `~/...`) com ao menos uma barra.
static CAMINHO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:[A-Za-z]:[\\/]|\\\\|~[\\/]|/)[^\s"'<>|*?`]*(?:[\\/][^\s"'<>|*?`]*)*"#).unwrap()
});
static NUMEROS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+").unwrap());

/// Um relatório. Monte com [`Relatorio::novo`] e acrescente passos; leia com [`Relatorio::texto`].
#[derive(Debug, Clone)]
pub struct Relatorio {
    versao: String,
    sistema: String,
    comando: String,
    erro: String,
    passos: Vec<String>,
    codigo: String,
}

/// O que limpa o texto livre: nomes a esconder e segredos conhecidos.
#[derive(Debug, Default)]
pub struct Limpeza {
    nomes: Vec<String>,
    segredos: Segredos,
}

impl Limpeza {
    /// Limpeza com o usuário e a máquina desta sessão (variáveis de ambiente comuns).
    pub fn desta_maquina() -> Self {
        let mut l = Self::default();
        for var in ["USER", "USERNAME", "LOGNAME", "COMPUTERNAME", "HOSTNAME"] {
            if let Ok(v) = std::env::var(var) {
                l.nome(&v);
            }
        }
        l
    }

    /// Esconde também este nome (curtos demais são ignorados: dariam falso positivo).
    pub fn nome(&mut self, nome: &str) -> &mut Self {
        let n = nome.trim();
        if n.chars().count() >= 3 && !self.nomes.iter().any(|x| x.eq_ignore_ascii_case(n)) {
            self.nomes.push(n.to_string());
        }
        self
    }

    /// Esconde também este valor (chave do cofre, token).
    pub fn segredo(&mut self, valor: &str) -> &mut Self {
        self.segredos.acrescentar(valor);
        self
    }

    /// `texto` sem caminho, nome, segredo nem dado pessoal.
    pub fn limpar(&self, texto: &str) -> String {
        // Segredos e dados pessoais primeiro, no texto original (os padrões precisam dele).
        let mut trechos = trechos_no_texto(texto, &self.segredos);
        trechos.extend(
            senhas(texto, false)
                .into_iter()
                .map(|r| (Tipo::Senha, r.start, r.end)),
        );
        trechos.sort_by_key(|&(_, ini, fim)| (ini, std::cmp::Reverse(fim)));
        let mut sem_dados = String::with_capacity(texto.len());
        let mut pos = 0;
        for (tipo, ini, fim) in trechos {
            if ini < pos {
                continue;
            }
            sem_dados.push_str(&texto[pos..ini]);
            sem_dados.push_str(&format!("<removido:{}>", tipo.nome()));
            pos = fim;
        }
        sem_dados.push_str(&texto[pos..]);
        let sem_caminho = CAMINHO.replace_all(&sem_dados, |c: &regex::Captures| forma(&c[0]));
        let mut saida = sem_caminho.into_owned();
        // Os mais longos primeiro: "PC-DO-FULANO" sai inteiro antes de "fulano".
        let mut nomes: Vec<&String> = self.nomes.iter().collect();
        nomes.sort_by_key(|n| std::cmp::Reverse(n.len()));
        for n in nomes {
            saida = trocar_sem_caixa(&saida, n, "<usuario>");
        }
        saida
    }
}

/// A forma de um caminho: quantas partes e a extensão do último, nada mais.
fn forma(caminho: &str) -> String {
    let partes: Vec<&str> = caminho
        .split(['/', '\\'])
        .filter(|p| !p.is_empty())
        .collect();
    let ext = partes
        .last()
        .and_then(|p| p.rsplit_once('.'))
        .map(|(_, e)| e)
        .filter(|e| !e.is_empty() && e.len() <= 8 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(|e| format!(", .{}", e.to_ascii_lowercase()))
        .unwrap_or_default();
    format!("<caminho: {} partes{ext}>", partes.len())
}

fn trocar_sem_caixa(texto: &str, nome: &str, por: &str) -> String {
    let re = Regex::new(&format!("(?i){}", regex::escape(nome))).expect("nome escapado");
    re.replace_all(texto, por).into_owned()
}

fn tipado(valor: &str, ok: impl Fn(&str) -> bool) -> String {
    let v = valor.trim();
    if ok(v) {
        v.to_string()
    } else {
        INVALIDO.to_string()
    }
}

impl Relatorio {
    /// `comando` é só o nome do subcomando (`doutor --curar`), sem argumentos livres.
    pub fn novo(limpeza: &Limpeza, versao: &str, sistema: &str, comando: &str, erro: &str) -> Self {
        // Limpo antes do tipo: um nome que caiba no formato ("status fulano") vira
        // `<usuario>`, que não cabe, e o campo inteiro vira `<invalido>`.
        let comando = tipado(&limpeza.limpar(comando), |c| COMANDO.is_match(c));
        let erro = limpeza.limpar(erro);
        let normal = NUMEROS.replace_all(&erro, "#");
        let soma = Sha256::digest(format!("{comando}\n{normal}").as_bytes());
        let codigo = format!(
            "Z-{}",
            soma[..6]
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        Self {
            versao: tipado(versao, |v| VERSAO.is_match(v)),
            sistema: tipado(sistema, |s| SISTEMAS.contains(&s)),
            comando,
            erro,
            passos: Vec::new(),
            codigo,
        }
    }

    /// Acrescenta um passo que levou ao erro (limpo do mesmo jeito; acima de 20, ignorado).
    pub fn passo(&mut self, limpeza: &Limpeza, passo: &str) -> &mut Self {
        if self.passos.len() < MAX_PASSOS {
            self.passos.push(limpeza.limpar(passo));
        }
        self
    }

    /// Código que junta repetidos: mesmo comando e mesmo erro (números ignorados).
    pub fn codigo(&self) -> &str {
        &self.codigo
    }

    /// O relatório pronto, em Markdown, com no máximo [`LIMITE`] bytes.
    pub fn texto(&self) -> String {
        let mut t = format!(
            "### Problema {}\n\n- versão: `{}`\n- sistema: `{}`\n- comando: `{}`\n\n**Erro**\n\n```\n{}\n```\n",
            self.codigo, self.versao, self.sistema, self.comando, self.erro.trim()
        );
        if !self.passos.is_empty() {
            t.push_str("\n**Passos**\n\n");
            for (i, p) in self.passos.iter().enumerate() {
                t.push_str(&format!("{}. {}\n", i + 1, p.trim()));
            }
        }
        cortar(t)
    }
}

fn cortar(mut t: String) -> String {
    const MARCA: &str = "\n…[cortado]\n";
    if t.len() <= LIMITE {
        return t;
    }
    let mut fim = LIMITE - MARCA.len();
    while !t.is_char_boundary(fim) {
        fim -= 1;
    }
    t.truncate(fim);
    t.push_str(MARCA);
    t
}

#[cfg(test)]
mod testes {
    use super::*;

    fn limpeza() -> Limpeza {
        let mut l = Limpeza::default();
        l.nome("fulano")
            .nome("PC-DO-FULANO")
            .segredo("chave-do-cofre-123456");
        l
    }

    #[test]
    fn relatorio_com_caminho_usuario_e_chave_plantados_nao_traz_nenhum() {
        let l = limpeza();
        let erro = "falhou ao abrir C:\\Users\\fulano\\projeto\\dados.db e /home/fulano/.config/zylos/x.toml \
                    em PC-DO-FULANO; chave sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789 \
                    token chave-do-cofre-123456 contato fulano@exemplo.com";
        let mut r = Relatorio::novo(&l, "0.57.0", "windows", "doutor --curar", erro);
        r.passo(&l, "rodei em ~/trabalho/fulano com senha: Casa@2024");
        let t = r.texto();
        for proibido in [
            "fulano",
            "Fulano",
            "PC-DO",
            "Users",
            "home",
            "dados.db",
            "sk-ant",
            "chave-do-cofre",
            "exemplo.com",
            "Casa@2024",
        ] {
            assert!(
                !t.to_lowercase().contains(&proibido.to_lowercase()),
                "vazou {proibido}: {t}"
            );
        }
        assert!(t.contains("<caminho: 5 partes, .db>"), "{t}");
        assert!(t.contains("<caminho: 5 partes, .toml>"), "{t}");
        assert!(t.contains("<removido:"), "{t}");
    }

    #[test]
    fn campo_que_nao_cabe_no_tipo_vira_invalido_inteiro() {
        let l = limpeza();
        let r = Relatorio::novo(
            &l,
            "1.0 /home/fulano",
            "Windows 11 do fulano",
            "doutor C:\\x",
            "e",
        );
        let t = r.texto();
        assert_eq!(t.matches(INVALIDO).count(), 3, "{t}");
        // Nome que cabe no formato do comando também não passa.
        let r = Relatorio::novo(&l, "1", "linux", "status fulano", "e");
        assert!(r.texto().contains("comando: `<invalido>`"), "{}", r.texto());
        assert!(!t.contains("fulano"));
    }

    #[test]
    fn mesmo_erro_em_maquinas_diferentes_tem_o_mesmo_codigo() {
        let mut a = Limpeza::default();
        a.nome("ana");
        let mut b = Limpeza::default();
        b.nome("bruno");
        let ra = Relatorio::novo(
            &a,
            "1",
            "linux",
            "doutor",
            "banco /home/ana/z.db falhou na linha 12",
        );
        let rb = Relatorio::novo(
            &b,
            "1",
            "linux",
            "doutor",
            "banco /home/bruno/z.db falhou na linha 40",
        );
        assert_eq!(ra.codigo(), rb.codigo());
        let outro = Relatorio::novo(&a, "1", "linux", "doutor", "outro erro");
        assert_ne!(ra.codigo(), outro.codigo());
    }

    #[test]
    fn relatorio_grande_fica_dentro_do_limite() {
        let l = Limpeza::default();
        let mut r = Relatorio::novo(&l, "1", "linux", "doutor", &"ç".repeat(5000));
        for _ in 0..30 {
            r.passo(&l, &"passo ".repeat(100));
        }
        let t = r.texto();
        assert!(t.len() <= LIMITE, "{}", t.len());
        assert!(t.ends_with("…[cortado]\n"));
    }
}
