//! Registro de leituras de uma execução de agente (CÓRTEX C4).
//!
//! Um agente costuma pedir o mesmo arquivo (ou a mesma faixa de linhas) várias vezes
//! ao longo de uma execução. Reenviar esse conteúdo para o modelo é desperdício de
//! contexto: se o arquivo não mudou desde a última leitura, basta avisar que ele já
//! está mais acima na conversa. Este módulo guarda `(hash, passo)` por chave de
//! leitura e decide, em `Leituras::conferir`, se vale a pena mandar o conteúdo de
//! novo. Depois de compactar a conversa as leituras antigas somem do contexto e o
//! registro deve ser zerado com `Leituras::esquecer`.

use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Calcula o hash do conteúdo usando `DefaultHasher` sobre os bytes e o tamanho.
fn hash_de(conteudo: &str) -> u64 {
    let bytes = conteudo.as_bytes();
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    (bytes.len() as u64).hash(&mut hasher);
    hasher.finish()
}

/// O que identifica uma leitura de `arquivos.ler`: o caminho e a faixa pedida.
pub fn chave(argumentos: &serde_json::Value) -> Option<String> {
    let caminho = argumentos["caminho"].as_str()?;
    Some(format!(
        "{caminho}|{}|{}",
        argumentos["inicio_linha"], argumentos["max_linhas"]
    ))
}

/// Registro de leituras de uma execução de agente.
///
/// A chave identifica exatamente o que foi pedido ao leitor de arquivo (caminho +
/// faixa de linhas) e o valor guarda o hash do conteúdo devolvido e o passo em que
/// essa leitura aconteceu.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Leituras {
    /// chave -> (hash do conteúdo, passo da leitura)
    registro: HashMap<String, (u64, u32)>,
}

impl Leituras {
    /// Confere se a leitura já aconteceu e o conteúdo não mudou.
    ///
    /// `chave` = caminho + faixa pedida (ex.: `"src/a.rs|1|"`), `conteudo` = o que a
    /// leitura devolveu, `passo` = número do passo atual. Se a mesma chave já foi lida
    /// com o mesmo conteúdo, devolve `Some(nota)` e **não** atualiza o passo guardado;
    /// senão guarda `(hash, passo)` e devolve `None`.
    ///
    /// Conteúdo vazio nunca é tratado como "já lido": nessa caso devolve sempre `None`
    /// e não registra nada, porque um arquivo vazio (ou uma faixa sem linhas) não
    /// garante que o modelo viu algo útil na conversa.
    pub fn conferir(
        &mut self,
        chave: &str,
        caminho: &str,
        conteudo: &str,
        passo: u32,
    ) -> Option<String> {
        if conteudo.is_empty() {
            return None;
        }

        let novo_hash = hash_de(conteudo);

        if let Some(&(hash_antigo, passo_antigo)) = self.registro.get(chave) {
            if hash_antigo == novo_hash {
                // Curta de propósito: numa leitura pequena, a nota pesa mais que o conteúdo (147).
                return Some(format!(
                    "[já lido] {caminho} não mudou desde a leitura no passo {passo_antigo}, acima na conversa. Para rever, peça outra faixa."
                ));
            }
        }

        self.registro.insert(chave.to_owned(), (novo_hash, passo));
        None
    }

    /// A leitura voltou inteira neste passo: é para ela que a próxima nota aponta.
    pub fn releu(&mut self, chave: &str, passo: u32) {
        if let Some((_, antigo)) = self.registro.get_mut(chave) {
            *antigo = passo;
        }
    }

    /// Nada registrado (para não ir vazio no checkpoint).
    pub fn vazio(&self) -> bool {
        self.registro.is_empty()
    }

    /// Depois de compactar a conversa o modelo não vê mais as leituras antigas: esquece tudo.
    pub fn esquecer(&mut self) {
        self.registro.clear();
    }
}

#[cfg(test)]
mod testes {
    use super::Leituras;

    const CHAVE: &str = "src/a.rs|1|";
    const CAMINHO: &str = "src/a.rs";

    #[test]
    fn primeira_leitura_passa() {
        let mut leituras = Leituras::default();
        let nota = leituras.conferir(CHAVE, CAMINHO, "fn main() {}\n", 1);
        assert!(nota.is_none(), "a primeira leitura não pode virar nota");
        assert_eq!(leituras.registro.len(), 1, "a leitura deve ser registrada");
    }

    #[test]
    fn segunda_igual_vira_nota_com_o_passo_da_primeira() {
        let mut leituras = Leituras::default();
        assert!(leituras
            .conferir(CHAVE, CAMINHO, "fn main() {}\n", 3)
            .is_none());

        let nota = leituras
            .conferir(CHAVE, CAMINHO, "fn main() {}\n", 9)
            .unwrap();
        assert!(
            nota.contains("não mudou desde a leitura no passo 3"),
            "a nota deve citar o passo da primeira leitura, não o atual: {nota}"
        );
        assert!(
            nota.contains(CAMINHO),
            "a nota deve citar o caminho pedido: {nota}"
        );
    }

    /// 147: cinco leituras iguais custam até 1,2 vez uma, já num arquivo de 3 KB.
    #[test]
    fn cinco_leituras_de_um_arquivo_pequeno_custam_perto_de_uma() {
        let conteudo = "linha do arquivo\n".repeat(180);
        let mut leituras = Leituras::default();
        let total: usize = (1..=5)
            .map(
                |passo| match leituras.conferir(CHAVE, CAMINHO, &conteudo, passo) {
                    Some(nota) => nota.len(),
                    None => conteudo.len(),
                },
            )
            .sum();
        assert!(total * 10 <= conteudo.len() * 12, "{total}");
    }

    #[test]
    fn conteudo_mudado_passa_e_atualiza() {
        let mut leituras = Leituras::default();
        assert!(leituras.conferir(CHAVE, CAMINHO, "v1\n", 1).is_none());
        assert!(leituras.conferir(CHAVE, CAMINHO, "v2\n", 2).is_none());

        let nota = leituras.conferir(CHAVE, CAMINHO, "v2\n", 5).unwrap();
        assert!(
            nota.contains("passo 2"),
            "o passo guardado deve ter sido atualizado para a segunda leitura: {nota}"
        );

        let outra_faixa = "src/a.rs|2|40|";
        assert!(
            leituras.conferir(outra_faixa, CAMINHO, "v2\n", 6).is_none(),
            "outra faixa do mesmo arquivo é uma leitura nova"
        );
    }

    #[test]
    fn depois_de_esquecer_passa_de_novo() {
        let mut leituras = Leituras::default();
        assert!(leituras.conferir(CHAVE, CAMINHO, "v1\n", 1).is_none());
        assert!(leituras.conferir(CHAVE, CAMINHO, "v1\n", 2).is_some());

        leituras.esquecer();
        assert!(
            leituras.registro.is_empty(),
            "esquecer deve zerar o registro"
        );
        assert!(
            leituras.conferir(CHAVE, CAMINHO, "v1\n", 3).is_none(),
            "após esquecer a mesma leitura volta a passar"
        );
    }
}
