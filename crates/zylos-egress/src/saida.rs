use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Acao a ser tomada para uma requisicao de saida.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Acao {
    Permitir,
    Negar,
    Injetar,
}

/// Regra individual da politica de saida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Regra {
    pub host: String,
    pub acao: Acao,
}

/// Politica completa de saida, com regras e acao padrao.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Politica {
    pub regras: Vec<Regra>,
    pub padrao: Acao,
}

/// Caso de teste da politica: para este host, a decisao esperada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caso {
    pub host: String,
    pub esperado: Acao,
}

/// Verifica se o padrao casa com o host informado.
pub fn host_casa(padrao: &str, host: &str) -> bool {
    let p = padrao.to_lowercase();
    let h = host.to_lowercase();
    let p = p.split(':').next().unwrap_or(&p);
    let h = h.split(':').next().unwrap_or(&h);
    if p == "*" {
        return true;
    }
    if let Some(sufixo) = p.strip_prefix("*.") {
        if let Some(resto) = h.strip_suffix(sufixo) {
            return !resto.is_empty() && resto.ends_with('.');
        }
        return false;
    }
    p == h
}

impl Default for Politica {
    fn default() -> Self {
        Self {
            regras: Vec::new(),
            padrao: Acao::Negar,
        }
    }
}

impl Politica {
    /// Valida a politica, retornando erro em portugues se algo estiver incorreto.
    pub fn validar(&self) -> Result<(), String> {
        if self.padrao == Acao::Injetar {
            return Err("injetar só vale em regra com host".to_string());
        }
        for regra in &self.regras {
            if regra.host.is_empty()
                || regra.host.contains(' ')
                || regra.host.contains('/')
                || regra.host.contains("://")
            {
                return Err(format!("host inválido na regra: {}", regra.host));
            }
            if regra.acao == Acao::Injetar && regra.host == "*" {
                return Err("injetar não vale com host *".to_string());
            }
        }
        Ok(())
    }

    /// Retorna os 12 primeiros digitos hex do sha256 da serializacao json.
    pub fn versao(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(json.as_bytes());
        let resultado = hasher.finalize();
        let hex: String = resultado.iter().map(|b| format!("{:02x}", b)).collect();
        hex.chars().take(12).collect()
    }

    /// Decide a acao para o host dado, usando a primeira regra que casar.
    pub fn decidir(&self, host: &str) -> Acao {
        for regra in &self.regras {
            if host_casa(&regra.host, host) {
                return regra.acao;
            }
        }
        self.padrao
    }

    /// Testa a politica contra uma lista de casos, retornando as falhas.
    pub fn testar(&self, casos: &[Caso]) -> Vec<String> {
        let mut falhas = Vec::new();
        for caso in casos {
            let decisao = self.decidir(&caso.host);
            if decisao != caso.esperado {
                falhas.push(format!(
                    "host {}: esperado {:?}, deu {:?}",
                    caso.host, caso.esperado, decisao
                ));
            }
        }
        falhas
    }
}

/// Gerencia a politica ativa e mantem um historico de trocas.
pub struct GerentePolitica {
    ativa: Politica,
    historico: Vec<(String, Politica)>,
}

impl GerentePolitica {
    /// Cria um novo gerente, validando a politica inicial e rodando os casos.
    pub fn nova(p: Politica, casos: &[Caso]) -> Result<Self, Vec<String>> {
        if let Err(e) = p.validar() {
            return Err(vec![e]);
        }
        if casos.is_empty() {
            return Err(vec!["política sem casos de teste não entra".to_string()]);
        }
        let falhas = p.testar(casos);
        if !falhas.is_empty() {
            return Err(falhas);
        }
        Ok(Self {
            ativa: p,
            historico: Vec::new(),
        })
    }

    /// Troca a politica ativa apos validacao e testes, guardando a anterior no historico.
    pub fn trocar(&mut self, p: Politica, casos: &[Caso]) -> Result<String, Vec<String>> {
        if let Err(e) = p.validar() {
            return Err(vec![e]);
        }
        if casos.is_empty() {
            return Err(vec!["política sem casos de teste não entra".to_string()]);
        }
        let falhas = p.testar(casos);
        if !falhas.is_empty() {
            return Err(falhas);
        }
        let versao_antiga = self.ativa.versao();
        let antiga = self.ativa.clone();
        self.historico.push((versao_antiga, antiga));
        if self.historico.len() > 50 {
            self.historico.remove(0);
        }
        let versao_nova = p.versao();
        self.ativa = p;
        Ok(versao_nova)
    }

    /// Retorna referencia para a politica ativa.
    pub fn ativa(&self) -> &Politica {
        &self.ativa
    }

    /// Retorna a versao da politica ativa.
    pub fn versao(&self) -> String {
        self.ativa.versao()
    }

    /// Retorna o historico de politicas anteriores.
    pub fn historico(&self) -> &[(String, Politica)] {
        &self.historico
    }
}

/// Desfecho registrado para uma requisicao.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Desfecho {
    Permitido,
    Negado,
    Injetado,
    Tunel,
    Erro,
}

/// Registro de uma unica requisicao de saida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registro {
    pub quando_ms: u64,
    pub metodo: String,
    pub host: String,
    pub desfecho: Desfecho,
    pub versao_politica: String,
    /// Nomes (nunca valores) de segredos cujo marcador apareceu indo para host sem permissao.
    pub segredos_negados: Vec<String>,
    pub inspecionado: bool,
    pub aviso: Option<String>,
}

impl Registro {
    /// Cria um novo registro com o tempo atual em milissegundos.
    pub fn novo(metodo: &str, host: &str, desfecho: Desfecho, versao: &str) -> Self {
        let quando_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        Self {
            quando_ms,
            metodo: metodo.to_string(),
            host: host.to_string(),
            desfecho,
            versao_politica: versao.to_string(),
            segredos_negados: Vec::new(),
            inspecionado: true,
            aviso: None,
        }
    }
}

/// Log circular de registros com opcao de escrita em arquivo jsonl.
pub struct Log {
    registros: VecDeque<Registro>,
    max: usize,
    caminho: Option<PathBuf>,
}

impl Log {
    /// Cria um log apenas em memoria com o teto informado.
    pub fn novo(max: usize) -> Self {
        Self {
            registros: VecDeque::with_capacity(max),
            max,
            caminho: None,
        }
    }

    /// Cria um log em memoria que tambem escreve cada registro num arquivo jsonl.
    pub fn com_arquivo(max: usize, caminho: PathBuf) -> Self {
        Self {
            registros: VecDeque::with_capacity(max),
            max,
            caminho: Some(caminho),
        }
    }

    /// Adiciona um registro ao log, descartando o mais antigo se passar do teto.
    pub fn registrar(&mut self, r: Registro) {
        if self.registros.len() >= self.max {
            self.registros.pop_front();
        }
        if let Some(ref caminho) = self.caminho {
            if let Ok(linha) = serde_json::to_string(&r) {
                if let Some(pai) = caminho.parent() {
                    let _ = std::fs::create_dir_all(pai);
                }
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(caminho)
                {
                    let _ = writeln!(f, "{}", linha);
                }
            }
        }
        self.registros.push_back(r);
    }

    /// Retorna os n registros mais recentes.
    pub fn recentes(&self, n: usize) -> Vec<Registro> {
        let len = self.registros.len();
        let inicio = len.saturating_sub(n);
        self.registros.range(inicio..).cloned().collect()
    }

    /// Filtra os registros pela versao da politica.
    pub fn da_versao(&self, versao: &str) -> Vec<Registro> {
        self.registros
            .iter()
            .filter(|r| r.versao_politica == versao)
            .cloned()
            .collect()
    }
}

/// Gera um aviso quando trafego com marcadores passou sem inspeção.
pub fn aviso_nao_inspecionado(host: &str, segredos: &[String]) -> Option<String> {
    if segredos.is_empty() {
        return None;
    }
    let lista = segredos.join(", ");
    Some(format!(
        "tráfego para {} passou sem inspeção (túnel): os marcadores {} não viram chave nele; se o programa precisava da chave, adicione uma regra injetar para esse host",
        host, lista
    ))
}

/// Trait para componentes que injetam chaves reais no lugar dos marcadores.
pub trait Injetor: Send + Sync {
    /// Troca marcadores por chaves nos cabecalhos e corpo, retornando nomes trocados.
    fn trocar(
        &self,
        host: &str,
        cabecalhos: &mut [(String, String)],
        corpo: &mut Vec<u8>,
    ) -> Vec<String>;
    /// Lista os nomes dos segredos cujos marcadores aparecem no trafego.
    fn negados(&self, cabecalhos: &[(String, String)], corpo: &[u8]) -> Vec<String>;
    /// Mascara marcadores no corpo para evitar vazamento em logs.
    fn mascarar(&self, corpo: &mut Vec<u8>);
    /// Retorna todos os nomes de segredos conhecidos pelo injetor.
    fn segredos(&self) -> Vec<String>;
}

/// Implementacao vazia de Injetor que nao faz nada.
pub struct SemSegredos;

impl Injetor for SemSegredos {
    fn trocar(
        &self,
        _host: &str,
        _cabecalhos: &mut [(String, String)],
        _corpo: &mut Vec<u8>,
    ) -> Vec<String> {
        Vec::new()
    }

    fn negados(&self, _cabecalhos: &[(String, String)], _corpo: &[u8]) -> Vec<String> {
        Vec::new()
    }

    fn mascarar(&self, _corpo: &mut Vec<u8>) {}

    fn segredos(&self) -> Vec<String> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testa_host_casa() {
        assert!(host_casa("*", "qualquer.com"));
        assert!(host_casa("api.x.com:443", "API.X.COM"));
        assert!(host_casa("*.x.com", "a.x.com"));
        assert!(host_casa("*.x.com", "a.b.x.com"));
        assert!(!host_casa("*.x.com", "x.com"));
        assert!(!host_casa("*.x.com", "ax.com"));
    }

    #[test]
    fn testa_decidir_primeira_regra_vence() {
        let p = Politica {
            regras: vec![
                Regra {
                    host: "a.com".into(),
                    acao: Acao::Permitir,
                },
                Regra {
                    host: "a.com".into(),
                    acao: Acao::Negar,
                },
            ],
            padrao: Acao::Negar,
        };
        assert_eq!(p.decidir("a.com"), Acao::Permitir);
    }

    #[test]
    fn testa_validar_recusa_padrao_injetar() {
        let p = Politica {
            regras: vec![],
            padrao: Acao::Injetar,
        };
        assert!(p.validar().is_err());
    }

    #[test]
    fn testa_validar_recusa_host_com_barra() {
        let p = Politica {
            regras: vec![Regra {
                host: "a/b".into(),
                acao: Acao::Negar,
            }],
            padrao: Acao::Negar,
        };
        assert!(p.validar().is_err());
    }

    #[test]
    fn testa_versao_estavel_e_muda() {
        let p1 = Politica {
            regras: vec![Regra {
                host: "a.com".into(),
                acao: Acao::Negar,
            }],
            padrao: Acao::Negar,
        };
        let p2 = p1.clone();
        assert_eq!(p1.versao(), p2.versao());
        let p3 = Politica {
            regras: vec![Regra {
                host: "b.com".into(),
                acao: Acao::Negar,
            }],
            padrao: Acao::Negar,
        };
        assert_ne!(p1.versao(), p3.versao());
    }

    #[test]
    fn testa_trocar_com_caso_falho_mantem_antiga() {
        let p1 = Politica {
            regras: vec![Regra {
                host: "a.com".into(),
                acao: Acao::Permitir,
            }],
            padrao: Acao::Negar,
        };
        let casos_ok = vec![Caso {
            host: "a.com".into(),
            esperado: Acao::Permitir,
        }];
        let mut g = GerentePolitica::nova(p1.clone(), &casos_ok).unwrap();
        let v1 = g.versao();
        let p2 = Politica {
            regras: vec![Regra {
                host: "a.com".into(),
                acao: Acao::Negar,
            }],
            padrao: Acao::Negar,
        };
        let casos_ruins = vec![Caso {
            host: "a.com".into(),
            esperado: Acao::Permitir,
        }];
        let res = g.trocar(p2, &casos_ruins);
        assert!(res.is_err());
        assert_eq!(g.versao(), v1);
        assert_eq!(g.ativa().regras[0].acao, Acao::Permitir);
    }

    #[test]
    fn testa_trocar_sem_casos_falha() {
        let p1 = Politica {
            regras: vec![Regra {
                host: "a.com".into(),
                acao: Acao::Permitir,
            }],
            padrao: Acao::Negar,
        };
        let casos = vec![Caso {
            host: "a.com".into(),
            esperado: Acao::Permitir,
        }];
        let mut g = GerentePolitica::nova(p1, &casos).unwrap();
        let p2 = Politica {
            regras: vec![],
            padrao: Acao::Negar,
        };
        let res = g.trocar(p2, &[]);
        assert!(res.is_err());
    }

    #[test]
    fn testa_trocar_ok_entra_no_historico() {
        let p1 = Politica {
            regras: vec![Regra {
                host: "a.com".into(),
                acao: Acao::Permitir,
            }],
            padrao: Acao::Negar,
        };
        let casos1 = vec![Caso {
            host: "a.com".into(),
            esperado: Acao::Permitir,
        }];
        let mut g = GerentePolitica::nova(p1, &casos1).unwrap();
        let p2 = Politica {
            regras: vec![Regra {
                host: "b.com".into(),
                acao: Acao::Negar,
            }],
            padrao: Acao::Negar,
        };
        let casos2 = vec![Caso {
            host: "b.com".into(),
            esperado: Acao::Negar,
        }];
        let res = g.trocar(p2, &casos2);
        assert!(res.is_ok());
        assert_eq!(g.historico().len(), 1);
    }

    #[test]
    fn testa_log_com_teto_2_guarda_as_ultimas() {
        let mut log = Log::novo(2);
        log.registrar(Registro::novo("GET", "a.com", Desfecho::Permitido, "v1"));
        log.registrar(Registro::novo("GET", "b.com", Desfecho::Negado, "v1"));
        log.registrar(Registro::novo("GET", "c.com", Desfecho::Erro, "v1"));
        let recentes = log.recentes(10);
        assert_eq!(recentes.len(), 2);
        assert_eq!(recentes[0].host, "b.com");
        assert_eq!(recentes[1].host, "c.com");
    }

    #[test]
    fn testa_log_com_arquivo_escreve_linhas() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("zylos_teste_saida_{}", nanos));
        let caminho = dir.join("log.jsonl");
        let mut log = Log::com_arquivo(10, caminho.clone());
        log.registrar(Registro::novo("GET", "a.com", Desfecho::Permitido, "v1"));
        log.registrar(Registro::novo("POST", "b.com", Desfecho::Negado, "v1"));
        let conteudo = std::fs::read_to_string(&caminho).unwrap();
        let linhas: Vec<&str> = conteudo.lines().collect();
        assert_eq!(linhas.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn testa_log_da_versao_filtra() {
        let mut log = Log::novo(10);
        log.registrar(Registro::novo("GET", "a.com", Desfecho::Permitido, "v1"));
        log.registrar(Registro::novo("GET", "b.com", Desfecho::Negado, "v2"));
        log.registrar(Registro::novo("GET", "c.com", Desfecho::Erro, "v1"));
        let filtrados = log.da_versao("v1");
        assert_eq!(filtrados.len(), 2);
        assert!(filtrados.iter().all(|r| r.versao_politica == "v1"));
    }

    #[test]
    fn testa_aviso_none_sem_segredos() {
        assert!(aviso_nao_inspecionado("x.com", &[]).is_none());
    }

    #[test]
    fn testa_aviso_com_nome_do_segredo() {
        let segredos = vec!["CHAVE_API".to_string()];
        let aviso = aviso_nao_inspecionado("x.com", &segredos).unwrap();
        assert!(aviso.contains("CHAVE_API"));
        assert!(aviso.contains("x.com"));
    }
}
