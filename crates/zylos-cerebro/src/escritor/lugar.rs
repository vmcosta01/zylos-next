//! O fato fica na página de quem ele fala: o modelo às vezes põe o de uma empresa na de outra.

use super::*;
use crate::esquecer::palavras;

/// Palavras que não distinguem um nome de outro. "HP" e "Zé" distinguem.
const GENERICAS: &[&str] = &[
    "ao", "as", "da", "de", "do", "em", "eu", "ja", "la", "me", "na", "no", "os", "ou", "sa", "se",
    "so", "um", "das", "dos", "dr", "dra", "sr", "sra", "ltda", "eireli", "epp", "mei", "cia",
    "autos", "processo", "cliente", "empresa", "fatos",
];
/// Entre o primeiro e o último nome de uma pessoa cabem os do meio.
const NOMES_DO_MEIO: usize = 4;

/// As palavras que dizem de quem é o nome. Número fica, também o curto.
fn essenciais(texto: &str) -> Vec<String> {
    let mut palavras = palavras(texto);
    palavras.retain(|p| {
        p.contains(|c: char| c.is_ascii_digit())
            || (p.chars().count() > 1 && !GENERICAS.contains(&p.as_str()))
    });
    palavras
}

/// "Granja Boa Vista" é nome próprio também quando o tipo é assunto; "Reforma da cozinha" não.
fn nome_proprio(titulo: &str, tipo: Tipo) -> bool {
    tipo != Tipo::Assunto
        || titulo
            .split_whitespace()
            .skip(1)
            .any(|p| p.chars().count() > 2 && p.starts_with(char::is_uppercase))
}

fn cita_nome(texto: &[String], nome: &str, tipo: Tipo) -> bool {
    let nome = essenciais(nome);
    match nome.as_slice() {
        [] => false,
        // Basta o primeiro e o último: "Maria Souza" e "Maria da Silva Souza" são a mesma.
        [primeiro, .., ultimo] if tipo == Tipo::Pessoa => (0..texto.len()).any(|i| {
            texto[i] == *primeiro
                && texto[i + 1..]
                    .iter()
                    .take(NOMES_DO_MEIO + 1)
                    .any(|p| p == ultimo)
        }),
        nome => {
            let junto = nome.concat();
            texto.windows(nome.len()).any(|t| t.concat() == junto)
                || (nome.len() > 1 && texto.iter().any(|p| p.contains(&junto)))
        }
    }
}

/// Quantas frases antes do trecho podem trazer o nome.
const FRASES_ANTES: usize = 2;

/// O que prova o fato "A Granja Boa Vista entrega ovos", se o trecho é "A granja entrega ovos": o
/// trecho e as frases de antes, até a que diz o nome. Só por nome: outra palavra que falte
/// continua sem prova.
pub(super) fn com_o_nome<'a>(fato: &str, trecho: &'a str, texto: &'a str) -> &'a str {
    let faltam = |trecho: &str| -> Vec<&str> {
        let tem = palavras(trecho);
        fato.split(|c: char| !c.is_alphanumeric())
            .filter(|p| p.chars().count() > 2 && palavras(p).iter().any(|p| !tem.contains(p)))
            .collect()
    };
    let nomes = faltam(trecho);
    let so_nomes = nomes.iter().all(|p| p.starts_with(char::is_uppercase));
    let Some(mut inicio) = texto.find(trecho).filter(|_| !nomes.is_empty() && so_nomes) else {
        return trecho;
    };
    let fim = inicio + trecho.len();
    for _ in 0..FRASES_ANTES {
        let antes = texto[..inicio].trim_end_matches([' ', '.', '!', '?']);
        if antes.is_empty() {
            break;
        }
        inicio = [". ", "! ", "? "]
            .iter()
            .filter_map(|f| antes.rfind(f).map(|i| i + f.len()))
            .max()
            .unwrap_or(0);
        let maior = &texto[inicio..fim];
        if faltam(maior).is_empty() {
            return maior;
        }
    }
    trecho
}

fn sem_o_nome(mut texto: Vec<String>, nome: &[String]) -> Vec<String> {
    while let Some(i) = texto.windows(nome.len()).position(|t| t == nome) {
        texto.drain(i..i + nome.len());
    }
    texto
}

/// Se quase todas as palavras do assunto estão no texto.
fn cita_assunto(texto: &str, titulo: &str) -> bool {
    let texto: HashSet<String> = zylos_rag::raizes(texto).into_iter().collect();
    let titulo = zylos_rag::raizes(titulo);
    let estao = titulo.iter().filter(|r| texto.contains(*r)).count();
    estao > 0 && estao * 3 >= titulo.len() * 2
}

fn nomes(p: &Pagina) -> impl Iterator<Item = &String> {
    std::iter::once(&p.titulo).chain(&p.apelidos)
}

/// Tudo o que diz de quem é a fonte.
fn em_volta_da_fonte(fonte: &Fonte) -> String {
    let cliente = fonte.cliente.as_deref().unwrap_or_default();
    format!("{} . {cliente} . {}", fonte.titulo, fonte.texto)
}

/// O título que cita o cliente da fonte também vale: "Resumo da Ana", no caderno da Ana.
fn fonte_cita(p: &Pagina, fonte: &Fonte, texto: &str, palavras: &[String]) -> bool {
    nomes(p).any(|n| {
        if nome_proprio(n, p.tipo) {
            let do_cliente = |c: &str| cita_nome(&essenciais(n), c, Tipo::Cliente);
            cita_nome(palavras, n, p.tipo) || fonte.cliente.as_deref().is_some_and(do_cliente)
        } else {
            cita_assunto(texto, n)
        }
    })
}

impl Escritor {
    /// As páginas do cliente de que esta fonte fala. As outras nem vão no pedido: o modelo usava
    /// o nome delas para o que não era delas.
    pub(super) fn paginas_da_fonte(&self, fonte: &Fonte) -> Result<Vec<Pagina>, Erro> {
        let cliente = fonte.cliente.as_deref();
        let texto = em_volta_da_fonte(fonte);
        let palavras = essenciais(&texto);
        let mut paginas = self.cerebro.listar(cliente)?;
        paginas.retain(|p| {
            p.tipo != Tipo::Nota
                && p.cliente.as_deref() == cliente
                && fonte_cita(p, fonte, &texto, &palavras)
        });
        Ok(paginas)
    }

    /// Tira o fato que iria para a página de quem a fonte não cita, ou que fala só de outro.
    pub(super) fn no_lugar(
        &self,
        fonte: &Fonte,
        citadas: &[Pagina],
        mut propostas: Vec<Proposta>,
    ) -> Result<Vec<Proposta>, Erro> {
        let da_fonte = essenciais(&em_volta_da_fonte(fonte));
        // De quem a fonte fala: as páginas que já existem e as que nasceriam agora.
        let mut donos: Vec<(String, Tipo)> = citadas
            .iter()
            .flat_map(|p| nomes(p).map(|n| (n.clone(), p.tipo)))
            .chain(propostas.iter().map(|p| (p.pagina.clone(), p.tipo)))
            .filter(|(n, tipo)| nome_proprio(n, *tipo) && cita_nome(&da_fonte, n, *tipo))
            .collect();
        donos.sort_by(|a, b| a.0.cmp(&b.0));
        donos.dedup();
        let mut erro = None;
        propostas.retain(|p| {
            self.cabe(p, fonte, citadas, &donos).unwrap_or_else(|e| {
                erro = Some(e);
                false
            })
        });
        erro.map_or(Ok(propostas), Err)
    }

    fn cabe(
        &self,
        p: &Proposta,
        fonte: &Fonte,
        citadas: &[Pagina],
        donos: &[(String, Tipo)],
    ) -> Result<bool, Erro> {
        let pagina = match self.pagina(&p.pagina, fonte.cliente.as_deref())? {
            Achada::Pagina(existe) => Some(*existe),
            _ => None,
        };
        let tipo = pagina.as_ref().map_or(p.tipo, |e| e.tipo);
        let titulo = pagina.as_ref().map_or(&p.pagina, |e| &e.titulo);
        if !nome_proprio(titulo, tipo) {
            return Ok(true);
        }
        if let Some(existe) = &pagina {
            if !citadas.iter().any(|c| c.id == existe.id) {
                return Ok(false);
            }
        }
        let dito = essenciais(&format!("{} . {}", p.fato, p.trecho));
        let dela: Vec<&String> = pagina
            .as_ref()
            .map_or(vec![&p.pagina], |e| nomes(e).collect());
        let outros: Vec<&(String, Tipo)> = donos
            .iter()
            .filter(|(n, t)| !dela.contains(&n) && cita_nome(&dito, n, *t))
            .collect();
        // "Alfa Engenharia" não é a "Alfa"; "Alfa Ltda" é.
        let sem_os_maiores = |nome: &str| {
            let tamanho = essenciais(nome).len();
            let maiores = outros.iter().map(|(n, _)| essenciais(n));
            maiores
                .filter(|m| m.len() > tamanho && cita_nome(m, nome, Tipo::Empresa))
                .fold(dito.clone(), |resto, m| sem_o_nome(resto, &m))
        };
        // O primeiro nome basta, se o fato não diz o inteiro de outra pessoa.
        let so_uma_pessoa = tipo == Tipo::Pessoa && outros.iter().all(|(_, t)| *t != Tipo::Pessoa);
        let fala_dela = dela.iter().any(|n| {
            cita_nome(&sem_os_maiores(n), n, tipo)
                || (so_uma_pessoa && essenciais(n).iter().any(|x| dito.contains(x)))
        });
        Ok(fala_dela || outros.is_empty())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn a_fonte_cita_o_nome_inteiro() {
        for (texto, nome, tipo, cita) in [
            ("A HP trocou a impressora", "HP", Tipo::Empresa, true),
            ("O Zé pagou", "Zé", Tipo::Pessoa, true),
            ("Ana Lima veio", "Dra. Ana Lima", Tipo::Pessoa, true),
            (
                "A Granja Boa Vista ligou",
                "Granja Boa Vista",
                Tipo::Empresa,
                true,
            ),
            (
                "Loja no bairro Boa Vista",
                "Granja Boa Vista",
                Tipo::Empresa,
                false,
            ),
            (
                "Gráfica Pena Azul",
                "Gráfica Lua Azul",
                Tipo::Empresa,
                false,
            ),
            (
                "a gráfica pena azul cobrou",
                "Gráfica Pena Azul Ltda",
                Tipo::Empresa,
                true,
            ),
            (
                "escreva a graficapenaazul.com.br",
                "Gráfica Pena Azul",
                Tipo::Empresa,
                true,
            ),
            (
                "Maria Souza veio",
                "Maria da Silva Souza",
                Tipo::Pessoa,
                true,
            ),
            (
                "Maria da Silva Souza veio",
                "Maria Souza",
                Tipo::Pessoa,
                true,
            ),
            (
                "Maria e João Lima Souza",
                "Pedro Souza",
                Tipo::Pessoa,
                false,
            ),
            (
                "autos 0001234-56.2025.8.08.0024",
                "Processo 0001234-56.2025.8.08.0024",
                Tipo::Processo,
                true,
            ),
            (
                "autos 0001234-56.2025.8.08.0024",
                "Processo 0009999-56.2025.8.08.0024",
                Tipo::Processo,
                false,
            ),
        ] {
            assert_eq!(
                cita_nome(&essenciais(texto), nome, tipo),
                cita,
                "{texto} / {nome}"
            );
        }
    }

    #[test]
    fn a_prova_cresce_ate_a_frase_que_diz_o_nome() {
        let texto = "Em 5 de maio visitei a Granja Boa Vista. O dono é Otávio Remo. \
                     A granja entrega 300 ovos. Ela fecha cedo. Paga bem.";
        let com = |fato, trecho| com_o_nome(fato, trecho, texto);
        assert_eq!(
            com(
                "A Granja Boa Vista entrega 300 ovos.",
                "A granja entrega 300 ovos."
            ),
            texto.split(" Ela").next().unwrap()
        );
        assert_eq!(
            com(
                "O dono da Granja Boa Vista é Otávio Remo.",
                "O dono é Otávio Remo."
            ),
            texto.split(" A granja").next().unwrap()
        );
        for (fato, trecho) in [
            // Longe demais, nome que a fonte não diz e palavra que não é nome.
            ("A Granja Boa Vista paga bem.", "Paga bem."),
            (
                "A Granja Lua Nova entrega 300 ovos.",
                "A granja entrega 300 ovos.",
            ),
            (
                "A granja visitada entrega 300 ovos.",
                "A granja entrega 300 ovos.",
            ),
            ("A granja entrega 300 ovos.", "A granja entrega 300 ovos."),
            ("A Granja Boa Vista some.", "Não está no texto."),
        ] {
            assert_eq!(com(fato, trecho), trecho);
        }
    }

    #[test]
    fn nome_proprio_se_reconhece_no_assunto() {
        assert!(nome_proprio("Granja Boa Vista", Tipo::Assunto));
        assert!(!nome_proprio("Reforma da cozinha", Tipo::Assunto));
        assert!(nome_proprio("contas", Tipo::Empresa));
        assert!(cita_assunto(
            "a cozinha e a reforma dela",
            "Reforma da cozinha"
        ));
        assert!(!cita_assunto("a cozinha pegou fogo", "Reforma da cozinha"));
    }
}
