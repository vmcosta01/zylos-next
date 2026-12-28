//! Usar uma ponte já provada: contrato, consulta, cópia de teste e gravação.

use std::collections::{BTreeMap, BTreeSet};

use chrono::Utc;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use zylos_bancos_locais::{ClasseErro, ErroBanco, Resultado, Valor};
use zylos_egress::pessoal::{etiquetar, Categoria};

use crate::anonimo::Pseudonimos;
use crate::autorizacao::Autorizacao;
use crate::contrato::{self, Consulta, Contrato};
use crate::fonte::{self, Origem, Tetos};
use crate::gravacao::{self, Alvo, Diario, ErroGravacao, Escrita, Pedido};
use crate::mapa::Mapa;
use crate::oficina::{da_pasta, selecao, visivel, Feito, Fonte, Observacao, Oficina, Pessoais};
use crate::{copia_teste, gravacao::Caminho};

const COPIAS: &str = "copias";

type Escritas = BTreeMap<String, Escrita>;

/// Tudo o que uma gravação precisa, já conferido.
struct Preparada {
    escrita: Escrita,
    alvo: Alvo,
    versao: String,
    pessoais: BTreeMap<String, Categoria>,
}

impl Oficina<'_> {
    /// Faz o contrato só com as tabelas provadas.
    pub fn gerar(&self) -> Feito {
        self.autorizada()?;
        let c = self.contrato_do_mapa(&self.mapa()?)?;
        self.livro(
            "ponte.contrato_gerado",
            json!({"versao": c.versao, "recursos": c.recursos.keys().collect::<Vec<_>>()}),
        )?;
        self.guardar("contrato.json", &c)?;
        let resumo = format!("contrato {} com {} recursos", c.versao, c.recursos.len());
        Ok((resumo, c.texto()))
    }

    pub fn contrato(&self, openapi: bool) -> Feito {
        self.autorizada()?;
        let c = self.contrato_guardado()?;
        let mut resumo = format!("contrato {} com {} recursos", c.versao, c.recursos.len());
        let atual = self.contrato_do_mapa(&self.mapa()?);
        if !atual.is_ok_and(|a| a.versao == c.versao) {
            resumo += "; o mapa mudou depois dele: use ponte.gerar de novo";
        }
        let corpo = if openapi {
            format!("{:#}", c.openapi())
        } else {
            c.texto()
        };
        Ok((resumo, corpo))
    }

    /// Lê um recurso. Dado de pessoa sai só dentro da etiqueta.
    pub fn consultar(&self, q: &Consulta, varridas: usize) -> Feito {
        let a = self.autorizada()?;
        let c = self.contrato_guardado()?;
        let conferida = q.conferir(&c).map_err(|e| e.como_erro())?;
        let f = self.fonte_atual()?;
        self.versao_provada(&a, &f, &c)?;
        let mapa = self.mapa()?;
        let (tabela, _) = tabela_do_recurso(&mapa, &conferida.recurso)?;
        let banco = self.banco(&a, &f)?;
        if mapa.estrutura_mudou(tabela, &banco.tabela(tabela)?) {
            return Err(ErroBanco::novo(
                ClasseErro::Mudou,
                format!("a estrutura de {} mudou desde a prova", conferida.recurso),
                "prove de novo com ponte.estrutura",
            ));
        }
        let pessoais = self.pessoais_do_recurso(&mapa, &conferida.recurso)?;
        let r = fonte::consultar(banco.as_ref(), &mapa, &conferida, varridas)?;
        let mut corpo = String::new();
        for linha in &r.linhas {
            let campos: Map<String, Value> = r
                .campos
                .iter()
                .zip(linha)
                .map(|(campo, v)| (campo.clone(), em_json(pessoais.get(campo).copied(), v)))
                .collect();
            corpo += &format!("{}\n", Value::Object(campos));
        }
        let mut resumo = format!("{} linhas de {}", r.linhas.len(), conferida.recurso);
        if let Some(depois) = &r.continuacao {
            // Parar no meio não é "não existe".
            resumo += &format!("; não terminei de olhar, continue com depois={depois}");
        }
        if r.linhas.is_empty() && !conferida.filtros.is_empty() {
            resumo +=
                "; o filtro só acha o texto completo: para achar um pedaço, consulte sem filtro";
        }
        Ok((resumo, corpo))
    }

    /// Cópia do banco com pessoas inventadas, para testar sem dado de verdade.
    pub fn copia_de_teste(&self, tabelas: &[String], max_linhas: usize) -> Feito {
        let a = self.autorizada()?;
        let banco = self.banco(&a, &self.fonte_atual()?)?;
        let tabelas = if tabelas.is_empty() {
            self.mapa()?.tabelas.into_keys().collect()
        } else {
            tabelas.to_vec()
        };
        let cofre = |e: String| {
            ErroBanco::novo(
                ClasseErro::Io,
                format!("o cofre das pontes falhou: {e}"),
                "resolva o cofre e repita; nenhuma cópia ficou",
            )
        };
        let segredo = format!("ponte.{}.pseudonimos", self.nome);
        let mut p: Pseudonimos = match self
            .apoio
            .ler_segredo(&self.quem.tenant, &segredo)
            .map_err(cofre)?
        {
            Some(t) => serde_json::from_str(&t).map_err(|e| cofre(e.to_string()))?,
            None => Pseudonimos::novo(),
        };
        let pasta = self.pasta.caminho().join(COPIAS);
        std::fs::create_dir_all(&pasta)?;
        let destino = pasta.join(format!(
            "teste-{}.sqlite",
            Utc::now().format("%Y%m%d-%H%M%S%3f")
        ));
        let feita =
            copia_teste::copia_de_teste(banco.as_ref(), &tabelas, &destino, &mut p, max_linhas)
                .and_then(|r| {
                    // Sem o mapa de volta guardado, a cópia não serve para conferir nada.
                    serde_json::to_string(&p)
                        .map_err(|e| e.to_string())
                        .and_then(|t| self.apoio.guardar_segredo(&self.quem.tenant, &segredo, &t))
                        .map_err(cofre)?;
                    self.livro("ponte.copia_de_teste", json!({"tabelas": r.tabelas}))?;
                    Ok(r)
                });
        let r = match feita {
            Ok(r) => r,
            Err(e) => {
                if destino.exists() {
                    std::fs::remove_file(&destino)?;
                }
                return Err(e);
            }
        };
        let mut corpo = format!("cópia em {}\n", destino.display());
        for (tabela, linhas) in &r.tabelas {
            corpo += &format!("{tabela}: {linhas} linhas\n");
            for (coluna, c) in r.trocadas.get(tabela).into_iter().flatten() {
                corpo += &format!("  - {coluna}: trocada ({})\n", c.nome());
            }
        }
        for t in &r.cortadas {
            corpo += &format!("{t}: só as primeiras {max_linhas} linhas\n");
        }
        let resumo = format!("cópia de teste com {} tabelas", r.tabelas.len());
        Ok((resumo, corpo))
    }

    /// Guarda como gravar um recurso, desde que uma ação do programa já tenha feito igual.
    pub fn registrar_escrita(&self, e: Escrita) -> Feito {
        self.autorizada()?;
        let observacoes: BTreeMap<String, Observacao> = self.ler("observacoes.json")?;
        let vista = observacoes.get(&e.fato);
        if let Some(v) = vista {
            if !v
                .versao_programa
                .iter()
                .all(|v| e.versoes_programa.contains(v))
                || v.versao_programa.is_none()
                || e.versoes_programa.len() != 1
            {
                return Err(selecao(
                    "a versão do programa não é a da ação observada",
                    "use só a versão do fato; sem ela, informe o executável em ponte.fonte e fotografe de novo",
                ));
            }
        }
        let diffs = observacoes
            .into_iter()
            .map(|(fato, o)| (fato, o.diff))
            .collect();
        gravacao::conferir(&e, &diffs).map_err(ErroGravacao::como_erro)?;
        let c = self.contrato_guardado()?;
        let recurso = c.recurso(&e.recurso).map_err(|e| e.como_erro())?;
        if let Some(campo) = e.campos.keys().find(|n| !recurso.campos.contains_key(*n)) {
            return Err(selecao(
                format!("o campo {campo} não existe em {}", e.recurso),
                "use os campos do contrato",
            ));
        }
        let caminho = match &e.caminho {
            Caminho::ArquivoDeTroca { .. } => "arquivo de troca",
            Caminho::SqlIgual { .. } => "o mesmo comando do programa",
        };
        self.livro(
            "ponte.escrita_registrada",
            json!({"recurso": e.recurso, "fato": e.fato, "caminho": caminho, "efeito": e.efeito}),
        )?;
        let mut escritas: Escritas = self.ler("escritas.json")?;
        let resumo = format!("{} grava por {caminho}; use ponte.gerar de novo", e.recurso);
        escritas.insert(e.recurso.clone(), e);
        self.guardar("escritas.json", &escritas)?;
        Ok((resumo, String::new()))
    }

    /// Faz tudo numa cópia e mostra o que aconteceria. A impressão é o que a pessoa aprova.
    pub fn simular(&self, p: &Pedido) -> Feito {
        let pronta = self.preparar_gravacao(p)?;
        let plano = gravacao::simular(&pronta.escrita, p, &pronta.alvo, &pronta.versao)
            .map_err(|e| pronta.erro(e, p))?;
        let corpo = pronta.esconder(&plano.passos.join("\n"), p);
        let resumo = format!(
            "simulação de {}: nada foi gravado. impressao={}",
            plano.recurso, plano.impressao
        );
        Ok((resumo, corpo))
    }

    /// Grava de verdade o que foi simulado e aprovado.
    pub fn gravar(&self, p: &Pedido, impressao: &str) -> Feito {
        let pronta = self.preparar_gravacao(p)?;
        let base = json!({
            "recurso": p.recurso,
            "impressao": impressao,
            "chave": hex::encode(Sha256::digest(&p.chave)),
        });
        let com = |chave: &str, v: Value| {
            let mut c = base.clone();
            c[chave] = v;
            c
        };
        let pedida = self.livro("ponte.gravacao_pedida", base.clone())?;
        let feito = Diario::abrir(self.pasta.caminho().join("gravacoes.jsonl")).and_then(|d| {
            gravacao::gravar(
                &pronta.escrita,
                p,
                &pronta.alvo,
                &pronta.versao,
                &d,
                impressao,
            )
        });
        let recibo = match feito {
            Ok(r) => r,
            Err(e) => {
                let e = pronta.erro(e, p);
                // O erro da gravação importa mais que o do livro.
                let conteudo = com("classe", json!(e.classe));
                return Err(match self.livro("ponte.gravacao_falhou", conteudo) {
                    Ok(_) => e,
                    Err(l) => ErroBanco {
                        mensagem: format!("{}; além disso, {}", e.mensagem, l.mensagem),
                        ..e
                    },
                });
            }
        };
        let mut resumo = if recibo.repetida {
            "este pedido já tinha sido gravado; nada foi repetido".to_string()
        } else {
            format!("gravado em {}", recibo.recurso)
        };
        let feita = self.livro(
            "ponte.gravacao_feita",
            com("repetida", json!(recibo.repetida)),
        );
        if feita.is_err() {
            // Já está no programa: dizer que falhou faria repetir.
            resumo += &format!("; o livro de provas não registrou o fim do pedido {pedida}");
        }
        let mut corpo = pronta.esconder(&recibo.passos.join("\n"), p);
        if let Some(copia) = &recibo.copia {
            corpo += &format!("\ncópia do banco de antes: {copia}");
        }
        Ok((resumo, corpo))
    }

    fn contrato_guardado(&self) -> Resultado<Contrato> {
        self.pasta
            .ler("contrato.json")
            .map_err(da_pasta)?
            .ok_or_else(|| selecao("a ponte ainda não tem contrato", "use ponte.gerar"))
    }

    fn contrato_do_mapa(&self, mapa: &Mapa) -> Resultado<Contrato> {
        let pessoais: Pessoais = self.ler("pessoais.json")?;
        let escritas: Escritas = self.ler("escritas.json")?;
        let gravaveis: BTreeSet<String> = escritas.into_keys().collect();
        contrato::gerar(&self.nome, mapa, &pessoais, &gravaveis).map_err(|e| e.como_erro())
    }

    /// Campo público → categoria, pelas marcas de agora: marcar uma coluna vale já, sem esperar
    /// contrato novo.
    fn pessoais_do_recurso(
        &self,
        mapa: &Mapa,
        recurso: &str,
    ) -> Resultado<BTreeMap<String, Categoria>> {
        let (tabela, campos) = tabela_do_recurso(mapa, recurso)?;
        let pessoais: Pessoais = self.ler("pessoais.json")?;
        let Some(marcas) = pessoais.get(tabela) else {
            return Ok(BTreeMap::new());
        };
        Ok(campos
            .iter()
            .filter_map(|(campo, coluna)| Some((campo.clone(), *marcas.get(coluna)?)))
            .collect())
    }

    /// Programa atualizado pode guardar os dados de outro jeito: só vale a versão provada.
    fn versao_provada(
        &self,
        a: &Autorizacao,
        f: &Fonte,
        c: &Contrato,
    ) -> Resultado<Option<String>> {
        let versao = self.versao(a, f)?;
        match &versao {
            Some(v) if !c.versoes_programa.contains(v) => Err(ErroBanco::novo(
                ClasseErro::Mudou,
                "o programa está numa versão que esta ponte não provou",
                "fotografe uma ação nesta versão e use ponte.gerar",
            )),
            _ => Ok(versao),
        }
    }

    fn preparar_gravacao(&self, p: &Pedido) -> Resultado<Preparada> {
        let a = self.autorizada()?;
        let c = self.contrato_guardado()?;
        c.recurso(&p.recurso).map_err(|e| e.como_erro())?;
        let mut escritas: Escritas = self.ler("escritas.json")?;
        let escrita = escritas.remove(&p.recurso).ok_or_else(|| {
            selecao(
                format!("{} é só para leitura", p.recurso),
                "observe uma ação de gravar e use ponte.registrar_gravacao",
            )
        })?;
        let f = self.fonte_atual()?;
        let versao = self.versao_provada(&a, &f, &c)?.ok_or_else(|| {
            selecao(
                "não sei a versão do programa, então não gravo",
                "informe o executável em ponte.fonte",
            )
        })?;
        let pasta = a.pedido.pastas.first().cloned().ok_or_else(|| {
            selecao(
                "a autorização não tem pasta",
                "autorize de novo com a pasta",
            )
        })?;
        Ok(Preparada {
            escrita,
            alvo: Alvo {
                pasta,
                banco: match f.origem {
                    Origem::Sqlite { arquivo } => Some(arquivo),
                    _ => None,
                },
                teto: Tetos::default().bytes,
                copias: self.pasta.caminho().join(COPIAS),
            },
            versao,
            pessoais: self.pessoais_do_recurso(&self.mapa()?, &p.recurso)?,
        })
    }
}

impl Preparada {
    /// Etiqueta no texto os valores pessoais do pedido.
    fn esconder(&self, texto: &str, p: &Pedido) -> String {
        let mut valores: Vec<(&str, Categoria)> = p
            .valores
            .iter()
            .filter(|(_, v)| !v.trim().is_empty())
            .filter_map(|(campo, v)| Some((v.as_str(), *self.pessoais.get(campo)?)))
            .collect();
        // O mais comprido primeiro: "Ana" não pode quebrar "Ana Souza".
        valores.sort_by_key(|(v, _)| std::cmp::Reverse(v.len()));
        let mut saida = String::new();
        let mut resto = texto;
        while let Some(letra) = resto.chars().next() {
            if let Some((v, c)) = valores.iter().find(|(v, _)| resto.starts_with(v)) {
                saida += &etiquetar(*c, v);
                resto = &resto[v.len()..];
            } else {
                saida.push(letra);
                resto = &resto[letra.len_utf8()..];
            }
        }
        saida
    }

    fn erro(&self, e: ErroGravacao, p: &Pedido) -> ErroBanco {
        let e = e.como_erro();
        ErroBanco {
            mensagem: self.esconder(&e.mensagem, p),
            ..e
        }
    }
}

fn tabela_do_recurso<'m>(
    mapa: &'m Mapa,
    recurso: &str,
) -> Resultado<(&'m str, &'m BTreeMap<String, String>)> {
    mapa.tabelas
        .iter()
        .find(|(_, t)| t.recurso == recurso)
        .map(|(n, t)| (n.as_str(), &t.campos))
        .ok_or_else(|| {
            ErroBanco::novo(
                ClasseErro::Mudou,
                format!("{recurso} saiu do mapa"),
                "use ponte.gerar de novo",
            )
        })
}

fn em_json(c: Option<Categoria>, v: &Valor) -> Value {
    match v {
        Valor::Nulo => Value::Null,
        _ if c.is_some() => visivel(c, v).into(),
        // Número que não cabe exato vai como texto: arredondar mudaria o dado.
        Valor::Inteiro(n) => n.parse::<i64>().map_or_else(|_| json!(n), |n| json!(n)),
        Valor::Logico(b) => json!(b),
        _ => json!(v.texto()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::contrato::TipoCampo;
    use crate::gravacao::{Efeito, Instrucao, Salvaguarda};
    use crate::oficina::testes::{mapa_de, Loja};

    const VARRIDAS: usize = 1000;

    fn pronta() -> Loja {
        let l = Loja::nova();
        l.provada();
        l.oficina("local").gerar().unwrap();
        l
    }

    fn consulta() -> Consulta {
        Consulta {
            recurso: "clientes".into(),
            campos: vec![],
            filtros: BTreeMap::new(),
            depois: None,
            max: None,
        }
    }

    fn nomes(l: &Loja) -> Vec<String> {
        let c = rusqlite::Connection::open(l.banco()).unwrap();
        let mut s = c.prepare("SELECT NOMECLI FROM CLI ORDER BY ID").unwrap();
        let r = s.query_map([], |r| r.get(0)).unwrap();
        r.map(Result::unwrap).collect()
    }

    /// Registra "trocar o nome" pelo UPDATE que o programa faz e devolve um pedido.
    fn com_escrita(l: &Loja) -> Pedido {
        let o = l.oficina("local");
        let vistas: BTreeMap<String, Observacao> = o.ler("observacoes.json").unwrap();
        let (fato, vista) = vistas.into_iter().next().unwrap();
        let e = Escrita {
            recurso: "clientes".into(),
            campos: [
                ("codigo".to_string(), TipoCampo::Inteiro),
                ("nome".to_string(), TipoCampo::Texto),
            ]
            .into(),
            caminho: Caminho::SqlIgual {
                instrucoes: vec![Instrucao {
                    sql: "UPDATE CLI SET NOMECLI = :nome WHERE ID = :codigo".into(),
                    linhas: 1,
                }],
            },
            fato,
            versoes_programa: vista.versao_programa.into_iter().collect(),
            salvaguarda: Salvaguarda::CopiaAntes,
            efeito: vec![Efeito {
                tabela: "CLI".into(),
                criadas: 0,
                alteradas: 1,
                apagadas: 0,
            }],
        };
        o.registrar_escrita(e).unwrap();
        o.gerar().unwrap();
        Pedido {
            recurso: "clientes".into(),
            valores: mapa_de(&[("codigo", "2"), ("nome", "Bia Nova")]),
            chave: "pedido-1".into(),
        }
    }

    fn impressao(resumo: &str) -> String {
        resumo.split("impressao=").nth(1).unwrap().to_string()
    }

    #[test]
    fn consulta_usa_nomes_publicos_e_etiqueta_a_pessoa() {
        let l = pronta();
        let o = l.oficina("local");
        let (r, corpo) = o.consultar(&consulta(), VARRIDAS).unwrap();
        assert_eq!(r, "3 linhas de clientes");
        let linhas: Vec<Value> = corpo
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(linhas[1]["codigo"], 2);
        let (r, _) = o
            .consultar(
                &Consulta {
                    filtros: mapa_de(&[("nome", "Bruno")]),
                    ..consulta()
                },
                VARRIDAS,
            )
            .unwrap();
        assert!(
            r.starts_with("0 linhas de clientes; o filtro só acha"),
            "{r}"
        );
        assert_eq!(linhas[1]["nome"], "[[pessoal:nome|Bruno Fictício]]");
        for interno in ["CLI", "SALDO", "OBS"] {
            assert!(!corpo.contains(interno), "{corpo}");
        }
        let (r, corpo) = o
            .consultar(
                &Consulta {
                    max: Some(1),
                    ..consulta()
                },
                VARRIDAS,
            )
            .unwrap();
        assert!(r.contains("não terminei de olhar"), "{r}");
        assert_eq!(corpo.lines().count(), 1);
    }

    #[test]
    fn programa_ou_estrutura_nova_param_a_consulta() {
        let l = pronta();
        let o = l.oficina("local");
        l.sql("ALTER TABLE CLI ADD COLUMN EMAIL TEXT");
        let e = o.consultar(&consulta(), VARRIDAS).unwrap_err();
        assert!(e.mensagem.contains("estrutura"), "{e:?}");
        std::fs::write(l.programa.join("loja.exe"), b"MZ versao 2").unwrap();
        let e = o.consultar(&consulta(), VARRIDAS).unwrap_err();
        assert!(e.mensagem.contains("versão"), "{e:?}");
        assert_eq!(e.classe, ClasseErro::Mudou);
    }

    #[test]
    fn contrato_avisa_quando_o_mapa_mudou() {
        let l = pronta();
        let o = l.oficina("local");
        assert!(!o.contrato(false).unwrap().0.contains("mudou"));
        assert!(serde_json::from_str::<Value>(&o.contrato(true).unwrap().1).is_ok());
        let campos = mapa_de(&[("nome", "NOMECLI")]);
        o.mapear("CLI", "cadastro", "clientes", campos, BTreeMap::new(), None)
            .unwrap();
        assert!(o.contrato(false).unwrap().0.contains("mudou"));
    }

    #[test]
    fn copia_de_teste_guarda_o_mapa_de_volta_ou_nao_existe() {
        let l = pronta();
        let o = l.oficina("local");
        let (_, corpo) = o.copia_de_teste(&[], 100).unwrap();
        assert!(corpo.contains("NOMECLI: trocada") && !corpo.contains("Fictício"));
        assert!(l
            .apoio
            .cofre
            .lock()
            .unwrap()
            .contains_key("local/ponte.loja.pseudonimos"));
        let quantas = || {
            std::fs::read_dir(o.pasta.caminho().join(COPIAS))
                .unwrap()
                .count()
        };
        assert_eq!(quantas(), 1);
        *l.apoio.cofre_falha.lock().unwrap() = true;
        assert!(o.copia_de_teste(&[], 100).is_err());
        assert_eq!(quantas(), 1);
    }

    #[test]
    fn grava_so_o_aprovado_e_uma_vez_so() {
        let l = pronta();
        let p = com_escrita(&l);
        let o = l.oficina("local");
        let (resumo, corpo) = o.simular(&p).unwrap();
        assert!(
            corpo.contains("nome = [[pessoal:nome|Bia Nova]]"),
            "{corpo}"
        );
        assert_eq!(nomes(&l)[1], "Bruno Fictício");

        assert_eq!(
            o.gravar(&p, "errada").unwrap_err().classe,
            ClasseErro::Mudou
        );
        assert_eq!(nomes(&l)[1], "Bruno Fictício");

        let (r, _) = o.gravar(&p, &impressao(&resumo)).unwrap();
        assert_eq!(r, "gravado em clientes");
        assert_eq!(nomes(&l)[1], "Bia Nova");
        l.sql("UPDATE CLI SET NOMECLI='Outra' WHERE ID=2");
        let (r, _) = o.gravar(&p, &impressao(&resumo)).unwrap();
        assert!(r.contains("já tinha sido gravado"), "{r}");
        assert_eq!(nomes(&l)[1], "Outra");

        let livro = serde_json::to_string(&*l.apoio.livro.lock().unwrap()).unwrap();
        assert!(!livro.contains("Bia Nova") && !livro.contains("pedido-1"));
        assert!(livro.contains("ponte.gravacao_falhou") && livro.contains("ponte.gravacao_feita"));
    }

    #[test]
    fn sem_livro_nao_grava_e_sem_escrita_e_so_leitura() {
        let l = pronta();
        let o = l.oficina("local");
        let p = Pedido {
            recurso: "clientes".into(),
            valores: BTreeMap::new(),
            chave: "k".into(),
        };
        assert!(o
            .simular(&p)
            .unwrap_err()
            .mensagem
            .contains("só para leitura"));
        let p = com_escrita(&l);
        let (resumo, _) = o.simular(&p).unwrap();
        *l.apoio.livro_falha.lock().unwrap() = true;
        assert!(o.gravar(&p, &impressao(&resumo)).is_err());
        assert_eq!(nomes(&l)[1], "Bruno Fictício");
    }
}
