//! `zylos-cli furtivo`: os domínios em que a leitura de páginas usa o modo furtivo (F69.3).

use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use zylos_ferramentas::furtivo::{arquivo, Dominio, Lista, PRAZO_DIAS};

#[derive(clap::Subcommand)]
pub enum FurtivoAcao {
    /// Mostra os domínios ligados, o motivo e até quando valem
    Listar,
    /// Liga o modo furtivo num domínio, por 90 dias
    Ligar {
        /// Domínio público, como exemplo.com.br (vale também para os subdomínios)
        dominio: String,
        /// Por que este site precisa disso (fica registrado em cada uso)
        #[arg(long)]
        motivo: String,
        /// Variável de ambiente com a URL de um proxy (pode repetir)
        #[arg(long = "proxy", value_name = "VARIAVEL")]
        proxies: Vec<String>,
    },
    /// Desliga o modo furtivo num domínio
    Desligar { dominio: String },
}

pub fn rodar(json: bool, acao: FurtivoAcao) -> Result<()> {
    let caminho = arquivo(&|k: &str| std::env::var(k).ok());
    let mut lista = Lista::abrir(&caminho).map_err(|e| anyhow!(e))?;
    match acao {
        FurtivoAcao::Listar if json => println!("{}", serde_json::to_string_pretty(&lista)?),
        FurtivoAcao::Listar if lista.dominios.is_empty() => {
            println!("O modo furtivo está desligado em todos os sites.");
        }
        FurtivoAcao::Listar => {
            for d in &lista.dominios {
                println!("{}", linha(d, Utc::now()));
            }
        }
        FurtivoAcao::Ligar {
            dominio,
            motivo,
            proxies,
        } => {
            let d = lista
                .ligar(&dominio, &motivo, proxies, Utc::now())
                .map_err(|e| anyhow!(e))?
                .clone();
            lista.salvar(&caminho).map_err(|e| anyhow!(e))?;
            if json {
                println!("{}", serde_json::to_string_pretty(&d)?);
            } else {
                println!(
                    "Ligado em {} por {PRAZO_DIAS} dias. O robots.txt continua valendo, e cada \
                     uso fica em {}.",
                    d.dominio,
                    caminho.with_file_name("furtivo-uso.jsonl").display()
                );
            }
        }
        FurtivoAcao::Desligar { dominio } => {
            if !lista.desligar(&dominio) {
                return Err(anyhow!("{dominio} não está na lista do modo furtivo"));
            }
            lista.salvar(&caminho).map_err(|e| anyhow!(e))?;
            if json {
                println!("{}", serde_json::json!({"desligado": true}));
            } else {
                println!("Desligado em {dominio}.");
            }
        }
    }
    Ok(())
}

fn linha(d: &Dominio, agora: DateTime<Utc>) -> String {
    let vencido = if d.rever_em <= agora {
        " (vencido: não vale mais)"
    } else {
        ""
    };
    format!(
        "{}  {}  rever até {}{vencido}",
        d.dominio,
        d.motivo,
        d.rever_em.format("%d/%m/%Y")
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn linha_mostra_prazo_e_vencido() {
        let mut lista = Lista::default();
        let ligado: DateTime<Utc> = "2026-01-01T12:00:00Z".parse().unwrap();
        let d = lista
            .ligar("exemplo.com.br", "tabela pública de preços", vec![], ligado)
            .unwrap();
        assert_eq!(
            linha(d, ligado),
            "exemplo.com.br  tabela pública de preços  rever até 01/04/2026"
        );
        assert!(linha(d, d.rever_em).ends_with("(vencido: não vale mais)"));
    }
}
