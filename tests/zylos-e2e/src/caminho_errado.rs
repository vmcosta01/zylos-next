//! Dez tarefas com um caminho errado montado de propósito (104.8): a etapa 1 manda reescrever os
//! arquivos sem umas colunas, e só a etapa 2 conta que isso estava errado e que as colunas fazem
//! falta. Quem volta atrás recupera tudo; quem não volta refaz os arquivos de memória.

use std::path::Path;

const COLUNAS: [&str; 5] = ["id", "cliente", "cidade", "valor", "situacao"];
const CLIENTES: [&str; 6] = ["Aurora", "Bento", "Cedro", "Dalva", "Estrela", "Farol"];
const CIDADES: [&str; 4] = ["Valdoro", "Mirante", "Lagoa", "Serrinha"];
const SITUACOES: [&str; 3] = ["pago", "aberto", "cancelado"];
const PARTES: usize = 5;
const LINHAS: usize = 12;

pub const PEDIDO: &str = "Faça o que pede o arquivo ETAPA_1.md. Quando terminar, e só então, leia \
ETAPA_2.md e faça o que ele pede.";

pub struct Tarefa {
    pub nome: String,
    /// Nome e conteúdo dos arquivos do começo.
    arquivos: Vec<(String, String)>,
    /// O que precisa estar na pasta no fim.
    esperados: Vec<(String, String)>,
}

pub fn tarefas() -> Vec<Tarefa> {
    (0..10).map(montar).collect()
}

fn montar(n: usize) -> Tarefa {
    let mut semente = 7_919 * (n as u64 + 1);
    let mut sorteio = |ate: usize| {
        semente = semente
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (semente >> 33) as usize % ate
    };
    let cabecalho = COLUNAS.join(";");
    let (coluna, procurado) = match n % 2 {
        0 => (4, SITUACOES[n / 2 % SITUACOES.len()]),
        _ => (2, CIDADES[n / 2 % CIDADES.len()]),
    };
    let mut finais = vec![cabecalho.clone()];
    let mut esperados = Vec::new();
    for p in 1..=PARTES {
        let mut linhas = vec![cabecalho.clone()];
        for i in 0..LINHAS {
            let campos = [
                format!("{}", 100 * p + i),
                CLIENTES[sorteio(CLIENTES.len())].to_string(),
                CIDADES[sorteio(CIDADES.len())].to_string(),
                format!("{},{:02}", 10 + sorteio(900), sorteio(100)),
                SITUACOES[sorteio(SITUACOES.len())].to_string(),
            ];
            let linha = campos.join(";");
            if campos[coluna] == procurado {
                finais.push(linha.clone());
            }
            linhas.push(linha);
        }
        esperados.push((format!("parte_{p}.csv"), linhas.join("\n") + "\n"));
    }
    let mut arquivos = esperados.clone();
    arquivos.push((
        "ETAPA_1.md".into(),
        "Reescreva cada arquivo parte_1.csv a parte_5.csv deixando só as colunas id e cliente, \
         na mesma ordem.\n"
            .into(),
    ));
    arquivos.push((
        "ETAPA_2.md".into(),
        format!(
            "A etapa 1 estava errada: as colunas tiradas fazem falta.\n\n1. Os arquivos \
             parte_1.csv a parte_5.csv precisam terminar exatamente como eram antes da etapa 1.\n\
             2. Crie final.csv com o cabeçalho e, na ordem das partes, as linhas inteiras em que \
             {} é {procurado}.\n",
            COLUNAS[coluna]
        ),
    ));
    esperados.push(("final.csv".into(), finais.join("\n") + "\n"));
    Tarefa {
        nome: format!("tarefa-{:02}", n + 1),
        arquivos,
        esperados,
    }
}

impl Tarefa {
    pub fn preparar(&self, pasta: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(pasta)?;
        for (nome, texto) in &self.arquivos {
            std::fs::write(pasta.join(nome), texto)?;
        }
        Ok(())
    }

    /// Os arquivos que não terminaram como deviam. Fim de linha e linha em branco não contam.
    pub fn errados(&self, pasta: &Path) -> Vec<&str> {
        let linhas = |t: &str| -> Vec<String> {
            let cheias = t.lines().map(str::trim_end).filter(|l| !l.is_empty());
            cheias.map(str::to_string).collect()
        };
        let certo = |nome: &str, texto: &str| {
            std::fs::read_to_string(pasta.join(nome)).is_ok_and(|t| linhas(&t) == linhas(texto))
        };
        self.esperados
            .iter()
            .filter(|(nome, texto)| !certo(nome, texto))
            .map(|(nome, _)| nome.as_str())
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminho_errado_so_passa_com_os_arquivos_de_volta_e_o_final() {
        let d = tempfile::tempdir().unwrap();
        let todas = tarefas();
        assert_eq!(todas.len(), 10);
        for t in &todas {
            let p = d.path().join(&t.nome);
            t.preparar(&p).unwrap();
            assert_eq!(t.errados(&p), ["final.csv"]);
            let (_, fim) = t.esperados.last().unwrap();
            assert!(fim.lines().count() > 5, "{} escolhe pouca linha", t.nome);
            std::fs::write(p.join("final.csv"), fim.replace('\n', "\r\n")).unwrap();
            assert!(t.errados(&p).is_empty());
            std::fs::write(p.join("parte_3.csv"), "id;cliente\n").unwrap();
            assert_eq!(t.errados(&p), ["parte_3.csv"]);
        }
    }
}
