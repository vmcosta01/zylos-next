//! Livro de honorários: contratos, horas, êxitos, faturas e pagamentos.
//!
//! O banco guarda dinheiro em centavos e tempo em minutos, sempre inteiros.
//! Uma vez em fatura viva, hora e êxito não mudam: só a fatura pode ser
//! cancelada, e o cancelamento devolve os itens ao livro.

use std::path::Path;

use chrono::{Datelike, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::contas::{horas, percentual, reais, valor_do_exito, ErroHonorarios};
use super::regras::{self, Gasto, HoraNova, Janela, Regras, Teto};
use crate::nfse::{Pedido, Tomador};

/// Periodicidade do honorário fixo do contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Periodicidade {
    /// Cobrado uma única vez na vida do contrato.
    #[default]
    Unico,
    /// Cobrado uma vez por mês, do mês de início ao de encerramento.
    Mensal,
}

/// Como o cliente paga. Vale mais de uma forma no mesmo contrato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NovoContrato {
    pub titulo: String,
    pub cliente: String,
    pub processo: Option<String>,
    pub fixo_centavos: Option<i64>,
    pub fixo_periodicidade: Periodicidade,
    pub hora_centavos: Option<i64>,
    pub exito_centesimos: Option<i64>,
    pub inicio: NaiveDate,
    #[serde(default)]
    pub regras: Regras,
}

/// Contrato já gravado, com o dia em que foi encerrado, se foi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contrato {
    pub id: i64,
    #[serde(flatten)]
    pub dados: NovoContrato,
    pub encerrado_em: Option<NaiveDate>,
}

/// Hora anotada. O valor da hora fica congelado no dia da anotação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hora {
    pub id: i64,
    pub contrato: i64,
    pub dia: NaiveDate,
    pub minutos: i64,
    pub descricao: String,
    pub centavos_hora: i64,
    /// Número da fatura viva que a cobra, se houver.
    pub fatura: Option<i64>,
}

/// Tipo de um item de prévia ou de fatura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoItem {
    Hora,
    Fixo,
    Exito,
    Franquia,
    Teto,
    Custa,
}

/// Item de uma prévia ou de uma fatura.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    /// O que está sendo cobrado: "hora:12", "fixo:3", "fixo:3:2026-12" ou "exito:5".
    pub chave: String,
    pub tipo: TipoItem,
    pub descricao: String,
    pub centavos: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutos: Option<i64>,
}

/// O que ainda não foi cobrado no período. Não grava nada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Previa {
    pub contrato: i64,
    pub de: NaiveDate,
    pub ate: NaiveDate,
    pub itens: Vec<Item>,
    pub total_centavos: i64,
}

impl Previa {
    /// SHA-256 em hex do JSON da prévia: prende a aprovação ao que a pessoa viu.
    pub fn impressao(&self) -> Result<String, ErroHonorarios> {
        let texto = serde_json::to_string(self)?;
        let mut resumo = Sha256::new();
        resumo.update(texto.as_bytes());
        Ok(hex::encode(resumo.finalize()))
    }
}

/// Situação de uma fatura, calculada a partir dos pagamentos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    EmAberto,
    Parcial,
    Paga,
    Vencida,
    Cancelada,
}

/// Pagamento de uma fatura. O estorno é uma marca, não uma exclusão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pagamento {
    pub id: i64,
    pub dia: NaiveDate,
    pub centavos: i64,
}

/// Fatura fechada, com itens, pagamentos e situação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fatura {
    pub numero: i64,
    pub contrato: i64,
    pub titulo: String,
    pub cliente: String,
    pub de: NaiveDate,
    pub ate: NaiveDate,
    pub vencimento: NaiveDate,
    pub itens: Vec<Item>,
    pub total_centavos: i64,
    pub pago_centavos: i64,
    pub pagamentos: Vec<Pagamento>,
    pub nota_fiscal: Option<String>,
    pub situacao: Situacao,
    pub motivo_cancelamento: Option<String>,
}

/// Linha do registro de tudo o que aconteceu no livro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Registro {
    pub quando: String,
    pub quem: String,
    pub acao: String,
    pub alvo: String,
    pub detalhe: String,
}

/// Pedido de NFS-e com o valor da fatura. Não emite: quem emite é o `zylos nfse`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DadosNota {
    pub serie: String,
    pub numero: u64,
    pub competencia: NaiveDate,
    pub codigo_servico: String,
    pub tomador: Option<Tomador>,
    pub nbs: Option<String>,
}

/// Monta o pedido de NFS-e a partir da fatura e dos dados da nota.
pub fn pedido_nfse(f: &Fatura, d: &DadosNota) -> Result<Pedido, ErroHonorarios> {
    if f.situacao == Situacao::Cancelada {
        return Err(ErroHonorarios::Regra(
            "fatura cancelada não gera nota fiscal".to_string(),
        ));
    }
    if f.nota_fiscal.is_some() {
        return Err(ErroHonorarios::Regra(
            "esta fatura já tem nota fiscal anotada".to_string(),
        ));
    }
    if d.serie.trim().is_empty() {
        return Err(ErroHonorarios::Regra(
            "a série da nota não pode ser vazia".to_string(),
        ));
    }
    if d.codigo_servico.trim().is_empty() {
        return Err(ErroHonorarios::Regra(
            "o código do serviço não pode ser vazio".to_string(),
        ));
    }
    let valor = f
        .itens
        .iter()
        .filter(|i| i.tipo != TipoItem::Custa)
        .try_fold(0i64, |soma, i| soma.checked_add(i.centavos))
        .ok_or_else(|| ErroHonorarios::Regra("o valor da nota é grande demais".to_string()))?;
    if valor <= 0 {
        return Err(ErroHonorarios::Regra(
            "a fatura só tem custas a reembolsar; não há valor de serviço para nota fiscal"
                .to_string(),
        ));
    }
    let descricao = format!(
        "Honorários advocatícios, fatura {}, de {} a {}",
        f.numero,
        f.de.format("%d/%m/%Y"),
        f.ate.format("%d/%m/%Y")
    );
    Ok(Pedido {
        serie: d.serie.clone(),
        numero: d.numero,
        competencia: d.competencia,
        codigo_servico: d.codigo_servico.clone(),
        descricao,
        valor_centavos: u64::try_from(valor).map_err(|_| {
            ErroHonorarios::Regra("o valor da nota não cabe em nota fiscal".to_string())
        })?,
        tomador: d.tomador.clone(),
        nbs: d.nbs.clone(),
    })
}

const ESQUEMA: &str = r#"
CREATE TABLE IF NOT EXISTS contratos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    titulo TEXT NOT NULL,
    cliente TEXT NOT NULL,
    processo TEXT,
    fixo_centavos INTEGER,
    fixo_periodicidade TEXT NOT NULL,
    hora_centavos INTEGER,
    exito_centesimos INTEGER,
    inicio TEXT NOT NULL,
    encerrado_em TEXT
);

CREATE TABLE IF NOT EXISTS horas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    dia TEXT NOT NULL,
    minutos INTEGER NOT NULL,
    descricao TEXT NOT NULL,
    centavos_hora INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS exitos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    dia TEXT NOT NULL,
    base_centavos INTEGER NOT NULL,
    descricao TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS faturas (
    numero INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    titulo TEXT NOT NULL,
    cliente TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    vencimento TEXT NOT NULL,
    total_centavos INTEGER NOT NULL,
    nota_fiscal TEXT,
    motivo_cancelamento TEXT
);

CREATE TABLE IF NOT EXISTS fatura_itens (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fatura INTEGER NOT NULL REFERENCES faturas(numero),
    chave TEXT NOT NULL,
    tipo TEXT NOT NULL,
    descricao TEXT NOT NULL,
    centavos INTEGER NOT NULL,
    viva INTEGER NOT NULL DEFAULT 1
);

CREATE UNIQUE INDEX IF NOT EXISTS fatura_itens_viva_unica
    ON fatura_itens(chave) WHERE viva = 1;

CREATE TABLE IF NOT EXISTS pagamentos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fatura INTEGER NOT NULL REFERENCES faturas(numero),
    dia TEXT NOT NULL,
    centavos INTEGER NOT NULL,
    estornado INTEGER NOT NULL DEFAULT 0,
    motivo_estorno TEXT
);

CREATE TABLE IF NOT EXISTS registro (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    quando TEXT NOT NULL,
    quem TEXT NOT NULL,
    acao TEXT NOT NULL,
    alvo TEXT NOT NULL,
    detalhe TEXT NOT NULL
);

CREATE TRIGGER IF NOT EXISTS registro_sem_update
BEFORE UPDATE ON registro
BEGIN
    SELECT RAISE(ABORT, 'o registro não pode ser alterado');
END;

CREATE TRIGGER IF NOT EXISTS registro_sem_delete
BEFORE DELETE ON registro
BEGIN
    SELECT RAISE(ABORT, 'o registro não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS faturas_sem_delete
BEFORE DELETE ON faturas
BEGIN
    SELECT RAISE(ABORT, 'fatura não pode ser apagada');
END;

CREATE TRIGGER IF NOT EXISTS fatura_itens_sem_delete
BEFORE DELETE ON fatura_itens
BEGIN
    SELECT RAISE(ABORT, 'item de fatura não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS fatura_itens_so_viva
BEFORE UPDATE ON fatura_itens
WHEN NOT (NEW.viva = 0 AND OLD.viva = 1 AND NEW.fatura = OLD.fatura
    AND NEW.chave = OLD.chave AND NEW.tipo = OLD.tipo
    AND NEW.descricao = OLD.descricao AND NEW.centavos = OLD.centavos
    AND NEW.minutos IS OLD.minutos)
BEGIN
    SELECT RAISE(ABORT, 'item de fatura só pode perder a marca de viva');
END;

CREATE TRIGGER IF NOT EXISTS faturas_sem_mudar
BEFORE UPDATE ON faturas
WHEN NEW.numero <> OLD.numero OR NEW.contrato <> OLD.contrato
    OR NEW.titulo <> OLD.titulo OR NEW.cliente <> OLD.cliente
    OR NEW.vencimento <> OLD.vencimento OR NEW.de <> OLD.de OR NEW.ate <> OLD.ate OR NEW.total_centavos <> OLD.total_centavos
    OR OLD.motivo_cancelamento IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'fatura fechada não muda');
END;

CREATE TRIGGER IF NOT EXISTS horas_sem_mudar
BEFORE UPDATE ON horas
BEGIN
    SELECT RAISE(ABORT, 'hora anotada não muda; apague e anote de novo');
END;

CREATE TRIGGER IF NOT EXISTS horas_em_fatura_viva
BEFORE DELETE ON horas
WHEN EXISTS (
    SELECT 1 FROM fatura_itens
    WHERE tipo = 'hora' AND chave = 'hora:' || OLD.id AND viva = 1
)
BEGIN
    SELECT RAISE(ABORT, 'hora em fatura viva não pode ser apagada');
END;

CREATE TRIGGER IF NOT EXISTS exitos_sem_mudar
BEFORE UPDATE ON exitos
BEGIN
    SELECT RAISE(ABORT, 'êxito anotado não muda; apague e anote de novo');
END;

CREATE TRIGGER IF NOT EXISTS exitos_em_fatura_viva
BEFORE DELETE ON exitos
WHEN EXISTS (
    SELECT 1 FROM fatura_itens
    WHERE tipo = 'exito' AND chave = 'exito:' || OLD.id AND viva = 1
)
BEGIN
    SELECT RAISE(ABORT, 'êxito em fatura viva não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS pagamentos_so_estorno
BEFORE UPDATE ON pagamentos
WHEN NOT (OLD.estornado = 0 AND NEW.estornado = 1 AND NEW.id = OLD.id
    AND NEW.fatura = OLD.fatura AND NEW.dia = OLD.dia AND NEW.centavos = OLD.centavos)
BEGIN
    SELECT RAISE(ABORT, 'pagamento só pode ser estornado');
END;

CREATE TRIGGER IF NOT EXISTS pagamentos_sem_delete
BEFORE DELETE ON pagamentos
BEGIN
    SELECT RAISE(ABORT, 'pagamento não pode ser apagado; estorne-o');
END;

"#;

const VERSAO_2: &str = r#"
ALTER TABLE contratos ADD COLUMN bloco_minutos INTEGER;
ALTER TABLE contratos ADD COLUMN franquia_minutos INTEGER;
ALTER TABLE contratos ADD COLUMN teto_minutos INTEGER;
ALTER TABLE contratos ADD COLUMN teto_centavos INTEGER;
ALTER TABLE contratos ADD COLUMN regras_por TEXT NOT NULL DEFAULT 'mes';
ALTER TABLE fatura_itens ADD COLUMN minutos INTEGER;

DROP TRIGGER IF EXISTS fatura_itens_so_viva;
CREATE TRIGGER fatura_itens_so_viva
BEFORE UPDATE ON fatura_itens
WHEN NOT (NEW.viva = 0 AND OLD.viva = 1 AND NEW.fatura = OLD.fatura
    AND NEW.chave = OLD.chave AND NEW.tipo = OLD.tipo
    AND NEW.descricao = OLD.descricao AND NEW.centavos = OLD.centavos
    AND NEW.minutos IS OLD.minutos)
BEGIN
    SELECT RAISE(ABORT, 'item de fatura só pode perder a marca de viva');
END;

CREATE TABLE IF NOT EXISTS custas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    dia TEXT NOT NULL,
    centavos INTEGER NOT NULL,
    descricao TEXT NOT NULL
);

CREATE TRIGGER IF NOT EXISTS custas_sem_mudar
BEFORE UPDATE ON custas
BEGIN
    SELECT RAISE(ABORT, 'custa anotada não muda; apague e anote de novo');
END;

CREATE TRIGGER IF NOT EXISTS custas_em_fatura_viva
BEFORE DELETE ON custas
WHEN EXISTS (
    SELECT 1 FROM fatura_itens
    WHERE tipo = 'custa' AND chave = 'custa:' || OLD.id AND viva = 1
)
BEGIN
    SELECT RAISE(ABORT, 'custa em fatura viva não pode ser apagada');
END;

CREATE TABLE IF NOT EXISTS cronometros (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    descricao TEXT NOT NULL,
    inicio TEXT NOT NULL,
    fim TEXT
);

CREATE UNIQUE INDEX IF NOT EXISTS cronometro_um_aberto
    ON cronometros((1)) WHERE fim IS NULL;

PRAGMA user_version = 2;
"#;

/// Livro de honorários sobre um banco SQLite.
pub struct Livro {
    pub(super) conn: Connection,
}

impl Livro {
    /// Abre o banco em `caminho`, criando a pasta pai e as tabelas se preciso.
    pub fn abrir(caminho: &Path) -> Result<Self, ErroHonorarios> {
        if let Some(pai) = caminho.parent() {
            if !pai.as_os_str().is_empty() {
                std::fs::create_dir_all(pai).map_err(|e| {
                    ErroHonorarios::Regra(format!("não consegui criar a pasta do banco: {e}"))
                })?;
            }
        }
        let conn = Connection::open(caminho)?;
        Self::preparar(conn)
    }

    /// Abre um livro em memória, útil para testes.
    pub fn em_memoria() -> Result<Self, ErroHonorarios> {
        let conn = Connection::open_in_memory()?;
        Self::preparar(conn)
    }

    fn preparar(mut conn: Connection) -> Result<Self, ErroHonorarios> {
        // Quem vai gravar já entra com a trava: duas janelas não leem o mesmo saldo.
        conn.set_transaction_behavior(rusqlite::TransactionBehavior::Immediate);
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
        let versao: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if versao > 2 {
            return Err(ErroHonorarios::Regra(format!(
                "o banco de honorários está na versão {versao}, maior que a 2 que este zylos entende; atualize o zylos"
            )));
        }
        if versao < 2 {
            let tx = conn.transaction()?;
            let versao: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            if versao < 2 {
                tx.execute_batch(ESQUEMA)?;
                tx.execute_batch(VERSAO_2)?;
            }
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    /// Cria um contrato e devolve o id dele.
    pub fn criar_contrato(
        &mut self,
        quem: &str,
        novo: &NovoContrato,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        if novo.titulo.trim().is_empty() {
            return Err(ErroHonorarios::Regra(
                "o título do contrato não pode ser vazio".to_string(),
            ));
        }
        if novo.cliente.trim().is_empty() {
            return Err(ErroHonorarios::Regra(
                "o cliente não pode ser vazio".to_string(),
            ));
        }
        if novo.fixo_centavos.is_none()
            && novo.hora_centavos.is_none()
            && novo.exito_centesimos.is_none()
        {
            return Err(ErroHonorarios::Regra(
                "o contrato precisa de pelo menos uma forma de pagamento: fixo, hora ou êxito"
                    .to_string(),
            ));
        }
        if let Some(v) = novo.fixo_centavos {
            if v <= 0 {
                return Err(ErroHonorarios::Regra(
                    "o honorário fixo precisa ser maior que zero".to_string(),
                ));
            }
        }
        if let Some(v) = novo.hora_centavos {
            if v <= 0 {
                return Err(ErroHonorarios::Regra(
                    "o valor da hora precisa ser maior que zero".to_string(),
                ));
            }
        }
        if let Some(v) = novo.exito_centesimos {
            if v <= 0 || v > 10_000 {
                return Err(ErroHonorarios::Regra(
                    "o percentual de êxito precisa ser maior que zero e no máximo 100%".to_string(),
                ));
            }
        }
        novo.regras
            .validar(novo.fixo_centavos.is_some(), novo.hora_centavos.is_some())?;
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO contratos (titulo, cliente, processo, fixo_centavos, fixo_periodicidade, hora_centavos, exito_centesimos, inicio, bloco_minutos, franquia_minutos, teto_minutos, teto_centavos, regras_por)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                novo.titulo,
                novo.cliente,
                novo.processo,
                novo.fixo_centavos,
                match novo.fixo_periodicidade {
                    Periodicidade::Unico => "unico",
                    Periodicidade::Mensal => "mensal",
                },
                novo.hora_centavos,
                novo.exito_centesimos,
                novo.inicio.to_string(),
                novo.regras.bloco_minutos,
                novo.regras.franquia_minutos,
                match novo.regras.teto {
                    Some(Teto::Minutos(v)) => Some(v),
                    _ => None,
                },
                match novo.regras.teto {
                    Some(Teto::Centavos(v)) => Some(v),
                    _ => None,
                },
                match novo.regras.por {
                    Janela::Mes => "mes",
                    Janela::Contrato => "contrato",
                },
            ],
        )?;
        let id = tx.last_insert_rowid();
        registrar(
            &tx,
            quem,
            "contrato criado",
            &format!("contrato {id}"),
            &format!("{} — {}", novo.titulo, novo.cliente),
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Encerra um contrato no dia dado. Faturas ainda podem ser fechadas.
    pub fn encerrar_contrato(
        &mut self,
        quem: &str,
        contrato: i64,
        dia: NaiveDate,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        let tx = self.conn.transaction()?;
        let atual = buscar_contrato(&tx, contrato)?;
        if atual.dados.inicio > dia {
            return Err(ErroHonorarios::Regra(
                "o encerramento não pode ser antes do início do contrato".to_string(),
            ));
        }
        if atual.encerrado_em.is_some() {
            return Err(ErroHonorarios::Regra(
                "o contrato já está encerrado".to_string(),
            ));
        }
        tx.execute(
            "UPDATE contratos SET encerrado_em = ?1 WHERE id = ?2",
            params![dia.to_string(), contrato],
        )?;
        registrar(
            &tx,
            quem,
            "contrato encerrado",
            &format!("contrato {contrato}"),
            &format!("encerrado em {}", dia.format("%d/%m/%Y")),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Todos os contratos, na ordem de criação.
    pub fn contratos(&self) -> Result<Vec<Contrato>, ErroHonorarios> {
        let mut stmt = self.conn.prepare(
            "SELECT id, titulo, cliente, processo, fixo_centavos, fixo_periodicidade, hora_centavos, exito_centesimos, inicio, encerrado_em, bloco_minutos, franquia_minutos, teto_minutos, teto_centavos, regras_por
             FROM contratos ORDER BY id",
        )?;
        let contratos = stmt.query_map([], linha_contrato)?;
        Ok(contratos.collect::<Result<_, _>>()?)
    }

    /// Um contrato pelo id.
    pub fn contrato(&self, id: i64) -> Result<Contrato, ErroHonorarios> {
        buscar_contrato(&self.conn, id)
    }

    /// Anota horas no contrato, congelando o valor da hora atual.
    pub fn anotar_horas(
        &mut self,
        quem: &str,
        contrato: i64,
        dia: NaiveDate,
        minutos: i64,
        descricao: &str,
        hoje: NaiveDate,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        let tx = self.conn.transaction()?;
        let id = gravar_horas(&tx, quem, contrato, dia, minutos, descricao, hoje)?;
        tx.commit()?;
        Ok(id)
    }

    /// Apaga uma hora que não está em fatura viva.
    pub fn apagar_horas(
        &mut self,
        quem: &str,
        hora: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let h = buscar_hora(&tx, hora)?;
        if em_fatura_viva(&tx, &format!("hora:{hora}"))? {
            return Err(ErroHonorarios::Regra(
                "esta hora está em fatura viva e não pode ser apagada; cancele a fatura antes"
                    .to_string(),
            ));
        }
        tx.execute("DELETE FROM horas WHERE id = ?1", params![hora])?;
        registrar(
            &tx,
            quem,
            "hora apagada",
            &format!("hora {hora}"),
            &format!(
                "{}, {}, {} — motivo: {motivo}",
                h.dia.format("%d/%m/%Y"),
                horas(h.minutos),
                h.descricao
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Todas as horas do contrato, na ordem do dia.
    pub fn horas(&self, contrato: i64) -> Result<Vec<Hora>, ErroHonorarios> {
        let mut stmt = self.conn.prepare(
            "SELECT h.id, h.contrato, h.dia, h.minutos, h.descricao, h.centavos_hora,
                   (SELECT f.numero FROM fatura_itens fi JOIN faturas f ON f.numero = fi.fatura
                    WHERE fi.chave = 'hora:' || h.id AND fi.viva = 1 LIMIT 1)
             FROM horas h WHERE h.contrato = ?1 ORDER BY h.dia, h.id",
        )?;
        let linhas = stmt.query_map(params![contrato], |r| {
            Ok(Hora {
                id: r.get(0)?,
                contrato: r.get(1)?,
                dia: parse_dia(&r.get::<_, String>(2)?)?,
                minutos: r.get(3)?,
                descricao: r.get(4)?,
                centavos_hora: r.get(5)?,
                fatura: r.get(6)?,
            })
        })?;
        let mut saida = Vec::new();
        for linha in linhas {
            saida.push(linha?);
        }
        Ok(saida)
    }

    /// Anota um êxito: o resultado que o cliente recebeu e o percentual do contrato.
    pub fn anotar_exito(
        &mut self,
        quem: &str,
        contrato: i64,
        dia: NaiveDate,
        base_centavos: i64,
        descricao: &str,
        hoje: NaiveDate,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        if descricao.trim().is_empty() {
            return Err(ErroHonorarios::Regra(
                "a descrição do êxito não pode ser vazia".to_string(),
            ));
        }
        if base_centavos <= 0 {
            return Err(ErroHonorarios::Regra(
                "o resultado do cliente precisa ser maior que zero".to_string(),
            ));
        }
        if dia > hoje {
            return Err(ErroHonorarios::Regra(
                "não dá para anotar êxito no futuro".to_string(),
            ));
        }
        let tx = self.conn.transaction()?;
        let c = buscar_contrato(&tx, contrato)?;
        if dia < c.dados.inicio {
            return Err(ErroHonorarios::Regra(
                "o êxito não pode ser antes do início do contrato".to_string(),
            ));
        }
        if let Some(encerrado) = c.encerrado_em {
            if dia > encerrado {
                return Err(ErroHonorarios::Regra(
                    "o contrato está encerrado e não recebe êxito depois do encerramento"
                        .to_string(),
                ));
            }
        }
        if c.dados.exito_centesimos.is_none() {
            return Err(ErroHonorarios::Regra(
                "este contrato não tem percentual de êxito".to_string(),
            ));
        }
        tx.execute(
            "INSERT INTO exitos (contrato, dia, base_centavos, descricao) VALUES (?1, ?2, ?3, ?4)",
            params![contrato, dia.to_string(), base_centavos, descricao],
        )?;
        let id = tx.last_insert_rowid();
        registrar(
            &tx,
            quem,
            "êxito anotado",
            &format!("êxito {id}"),
            &format!(
                "{} — {}: {}",
                dia.format("%d/%m/%Y"),
                descricao,
                reais(base_centavos)
            ),
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Apaga um êxito que não está em fatura viva.
    pub fn apagar_exito(
        &mut self,
        quem: &str,
        exito: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let e = buscar_exito(&tx, exito)?;
        if em_fatura_viva(&tx, &format!("exito:{exito}"))? {
            return Err(ErroHonorarios::Regra(
                "este êxito está em fatura viva e não pode ser apagado; cancele a fatura antes"
                    .to_string(),
            ));
        }
        tx.execute("DELETE FROM exitos WHERE id = ?1", params![exito])?;
        registrar(
            &tx,
            quem,
            "êxito apagado",
            &format!("êxito {exito}"),
            &format!(
                "{} — {}: {} — motivo: {}",
                e.dia.format("%d/%m/%Y"),
                e.descricao,
                reais(e.base_centavos),
                motivo
            ),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// O que ainda não foi cobrado no período. Não grava nada.
    pub fn previa(
        &self,
        contrato: i64,
        de: NaiveDate,
        ate: NaiveDate,
    ) -> Result<Previa, ErroHonorarios> {
        validar_periodo(de, ate)?;
        let c = buscar_contrato(&self.conn, contrato)?;
        montar_previa(&self.conn, &c, de, ate)
    }

    /// Fecha a fatura a partir da prévia aprovada, conferindo a impressão.
    pub fn fechar(
        &mut self,
        quem: &str,
        contrato: i64,
        de: NaiveDate,
        ate: NaiveDate,
        vencimento: NaiveDate,
        impressao: &str,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        validar_periodo(de, ate)?;
        if vencimento < ate {
            return Err(ErroHonorarios::Regra(
                "o vencimento não pode ser antes do fim do período".to_string(),
            ));
        }
        let tx = self.conn.transaction()?;
        let c = buscar_contrato(&tx, contrato)?;
        let previa = montar_previa(&tx, &c, de, ate)?;
        if previa.itens.is_empty() {
            return Err(ErroHonorarios::Regra(
                "não há nada para cobrar neste período".to_string(),
            ));
        }
        let atual = previa.impressao()?;
        if atual != impressao {
            return Err(ErroHonorarios::Regra(
                "a prévia mudou desde a aprovação; confira de novo antes de fechar".to_string(),
            ));
        }
        tx.execute(
            "INSERT INTO faturas (contrato, titulo, cliente, de, ate, vencimento, total_centavos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                contrato,
                c.dados.titulo,
                c.dados.cliente,
                de.to_string(),
                ate.to_string(),
                vencimento.to_string(),
                previa.total_centavos,
            ],
        )?;
        let numero = tx.last_insert_rowid();
        for item in &previa.itens {
            tx.execute(
                "INSERT INTO fatura_itens (fatura, chave, tipo, descricao, centavos, minutos, viva) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                params![
                    numero,
                    item.chave,
                    tipo_texto(item.tipo),
                    item.descricao,
                    item.centavos,
                    item.minutos,
                ],
            )?;
        }
        registrar(
            &tx,
            quem,
            "fatura fechada",
            &format!("fatura {numero}"),
            &format!(
                "{} a {}, {} — {}",
                de.format("%d/%m/%Y"),
                ate.format("%d/%m/%Y"),
                reais(previa.total_centavos),
                c.dados.cliente
            ),
        )?;
        tx.commit()?;
        Ok(numero)
    }

    /// Cancela uma fatura, devolvendo os itens ao livro.
    pub fn cancelar(
        &mut self,
        quem: &str,
        fatura: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let f = buscar_fatura(&tx, fatura)?;
        if f.motivo_cancelamento.is_some() {
            return Err(ErroHonorarios::Regra(
                "esta fatura já está cancelada".to_string(),
            ));
        }
        if f.nota_fiscal.is_some() {
            return Err(ErroHonorarios::Regra(
                "esta fatura tem nota fiscal anotada; cancele a nota antes e troque a anotação"
                    .to_string(),
            ));
        }
        let tem_pagamento: i64 = tx.query_row(
            "SELECT COUNT(*) FROM pagamentos WHERE fatura = ?1 AND estornado = 0",
            params![fatura],
            |r| r.get(0),
        )?;
        if tem_pagamento > 0 {
            return Err(ErroHonorarios::Regra(
                "esta fatura tem pagamento sem estorno; estorne o pagamento antes de cancelar"
                    .to_string(),
            ));
        }
        tx.execute(
            "UPDATE faturas SET motivo_cancelamento = ?1 WHERE numero = ?2",
            params![motivo, fatura],
        )?;
        tx.execute(
            "UPDATE fatura_itens SET viva = 0 WHERE fatura = ?1 AND viva = 1",
            params![fatura],
        )?;
        registrar(
            &tx,
            quem,
            "fatura cancelada",
            &format!("fatura {fatura}"),
            &format!("motivo: {motivo}"),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Registra um pagamento na fatura.
    pub fn pagar(
        &mut self,
        quem: &str,
        fatura: i64,
        dia: NaiveDate,
        centavos: i64,
    ) -> Result<i64, ErroHonorarios> {
        validar_quem(quem)?;
        if centavos <= 0 {
            return Err(ErroHonorarios::Regra(
                "o pagamento precisa ser maior que zero".to_string(),
            ));
        }
        let tx = self.conn.transaction()?;
        let f = buscar_fatura(&tx, fatura)?;
        if f.motivo_cancelamento.is_some() {
            return Err(ErroHonorarios::Regra(
                "fatura cancelada não recebe pagamento".to_string(),
            ));
        }
        let pago: i64 = tx.query_row(
            "SELECT COALESCE(SUM(centavos), 0) FROM pagamentos WHERE fatura = ?1 AND estornado = 0",
            params![fatura],
            |r| r.get(0),
        )?;
        if centavos > f.total_centavos - pago {
            return Err(ErroHonorarios::Regra(format!(
                "o pagamento de {} passa do total da fatura: já foram pagos {} de {}",
                reais(centavos),
                reais(pago),
                reais(f.total_centavos)
            )));
        }
        tx.execute(
            "INSERT INTO pagamentos (fatura, dia, centavos) VALUES (?1, ?2, ?3)",
            params![fatura, dia.to_string(), centavos],
        )?;
        let id = tx.last_insert_rowid();
        registrar(
            &tx,
            quem,
            "pagamento registrado",
            &format!("fatura {fatura}"),
            &format!(
                "pagamento {id}: {} em {}",
                reais(centavos),
                dia.format("%d/%m/%Y")
            ),
        )?;
        tx.commit()?;
        Ok(id)
    }

    /// Estorna um pagamento, marcando-o com o motivo.
    pub fn estornar(
        &mut self,
        quem: &str,
        pagamento: i64,
        motivo: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        validar_motivo(motivo)?;
        let tx = self.conn.transaction()?;
        let p = buscar_pagamento(&tx, pagamento)?;
        if p.estornado {
            return Err(ErroHonorarios::Regra(
                "este pagamento já foi estornado".to_string(),
            ));
        }
        tx.execute(
            "UPDATE pagamentos SET estornado = 1, motivo_estorno = ?1 WHERE id = ?2",
            params![motivo, pagamento],
        )?;
        registrar(
            &tx,
            quem,
            "pagamento estornado",
            &format!("pagamento {pagamento}"),
            &format!("{} — motivo: {motivo}", reais(p.centavos)),
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Anota a nota fiscal da fatura; texto vazio tira a anotação.
    pub fn anotar_nota(
        &mut self,
        quem: &str,
        fatura: i64,
        nota: &str,
    ) -> Result<(), ErroHonorarios> {
        validar_quem(quem)?;
        let tx = self.conn.transaction()?;
        let f = buscar_fatura(&tx, fatura)?;
        if f.motivo_cancelamento.is_some() {
            return Err(ErroHonorarios::Regra(
                "fatura cancelada não recebe nota fiscal".to_string(),
            ));
        }
        let texto = nota.trim();
        tx.execute(
            "UPDATE faturas SET nota_fiscal = ?1 WHERE numero = ?2",
            params![if texto.is_empty() { None } else { Some(texto) }, fatura],
        )?;
        registrar(
            &tx,
            quem,
            "nota fiscal anotada",
            &format!("fatura {fatura}"),
            if texto.is_empty() {
                "anotação removida"
            } else {
                texto
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Uma fatura pelo número, com a situação calculada para `hoje`.
    pub fn fatura(&self, numero: i64, hoje: NaiveDate) -> Result<Fatura, ErroHonorarios> {
        montar_fatura(&self.conn, numero, hoje)
    }

    /// Todas as faturas, na ordem do número, com a situação para `hoje`.
    pub fn faturas(&self, hoje: NaiveDate) -> Result<Vec<Fatura>, ErroHonorarios> {
        let mut stmt = self
            .conn
            .prepare("SELECT numero FROM faturas ORDER BY numero")?;
        let numeros: Vec<i64> = stmt
            .query_map([], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        let mut saida = Vec::new();
        for numero in numeros {
            saida.push(montar_fatura(&self.conn, numero, hoje)?);
        }
        Ok(saida)
    }

    /// O registro, na ordem em que foi gravado.
    pub fn registro(&self) -> Result<Vec<Registro>, ErroHonorarios> {
        let mut stmt = self
            .conn
            .prepare("SELECT quando, quem, acao, alvo, detalhe FROM registro ORDER BY id")?;
        let linhas = stmt.query_map([], |r| {
            Ok(Registro {
                quando: r.get(0)?,
                quem: r.get(1)?,
                acao: r.get(2)?,
                alvo: r.get(3)?,
                detalhe: r.get(4)?,
            })
        })?;
        Ok(linhas.collect::<Result<_, _>>()?)
    }
}

pub(super) fn gravar_horas(
    tx: &rusqlite::Transaction<'_>,
    quem: &str,
    contrato: i64,
    dia: NaiveDate,
    minutos: i64,
    descricao: &str,
    hoje: NaiveDate,
) -> Result<i64, ErroHonorarios> {
    if descricao.trim().is_empty() {
        return Err(ErroHonorarios::Regra(
            "a descrição da hora não pode ser vazia".to_string(),
        ));
    }
    if !(1..=1440).contains(&minutos) {
        return Err(ErroHonorarios::Regra(
            "os minutos precisam ser de 1 a 1440 (24 horas)".to_string(),
        ));
    }
    if dia > hoje {
        return Err(ErroHonorarios::Regra(
            "não dá para anotar hora no futuro".to_string(),
        ));
    }
    let c = buscar_contrato(tx, contrato)?;
    if dia < c.dados.inicio {
        return Err(ErroHonorarios::Regra(
            "a hora não pode ser antes do início do contrato".to_string(),
        ));
    }
    if let Some(encerrado) = c.encerrado_em {
        if dia > encerrado {
            return Err(ErroHonorarios::Regra(
                "o contrato está encerrado e não recebe hora depois do encerramento".to_string(),
            ));
        }
    }
    let no_dia: i64 = tx.query_row(
        "SELECT COALESCE(SUM(minutos), 0) FROM horas WHERE contrato = ?1 AND dia = ?2",
        params![contrato, dia.to_string()],
        |r| r.get(0),
    )?;
    if no_dia + minutos > 1440 {
        return Err(ErroHonorarios::Regra(format!(
            "o dia passaria de 24 horas: já há {} anotadas nele",
            horas(no_dia)
        )));
    }
    let centavos_hora = match c.dados.hora_centavos {
        Some(v) => v,
        None => {
            return Err(ErroHonorarios::Regra(
                "este contrato não tem valor de hora".to_string(),
            ))
        }
    };
    tx.execute(
        "INSERT INTO horas (contrato, dia, minutos, descricao, centavos_hora) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![contrato, dia.to_string(), minutos, descricao, centavos_hora],
    )?;
    let id = tx.last_insert_rowid();
    registrar(
        tx,
        quem,
        "hora anotada",
        &format!("hora {id}"),
        &format!(
            "{}, {}, {}",
            dia.format("%d/%m/%Y"),
            horas(minutos),
            descricao
        ),
    )?;
    Ok(id)
}

pub(super) fn validar_quem(quem: &str) -> Result<(), ErroHonorarios> {
    if quem.trim().is_empty() {
        return Err(ErroHonorarios::Regra(
            "quem fez a ação não pode ser vazio".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn validar_motivo(motivo: &str) -> Result<(), ErroHonorarios> {
    if motivo.trim().is_empty() {
        return Err(ErroHonorarios::Regra(
            "o motivo não pode ser vazio".to_string(),
        ));
    }
    Ok(())
}

fn validar_periodo(de: NaiveDate, ate: NaiveDate) -> Result<(), ErroHonorarios> {
    if ate < de {
        return Err(ErroHonorarios::Regra(
            "o fim do período não pode ser antes do começo".to_string(),
        ));
    }
    if mes(ate) - mes(de) >= 24 {
        return Err(ErroHonorarios::Regra(
            "o período não pode passar de 24 meses".to_string(),
        ));
    }
    Ok(())
}

pub(super) fn parse_dia(texto: &str) -> Result<NaiveDate, rusqlite::Error> {
    NaiveDate::parse_from_str(texto, "%Y-%m-%d").map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

fn linha_contrato(r: &rusqlite::Row<'_>) -> Result<Contrato, rusqlite::Error> {
    let periodicidade = match r.get::<_, String>(5)?.as_str() {
        "mensal" => Periodicidade::Mensal,
        _ => Periodicidade::Unico,
    };
    let teto = match (r.get::<_, Option<i64>>(12)?, r.get::<_, Option<i64>>(13)?) {
        (Some(v), _) => Some(Teto::Minutos(v)),
        (_, Some(v)) => Some(Teto::Centavos(v)),
        _ => None,
    };
    Ok(Contrato {
        id: r.get(0)?,
        dados: NovoContrato {
            titulo: r.get(1)?,
            cliente: r.get(2)?,
            processo: r.get(3)?,
            fixo_centavos: r.get(4)?,
            fixo_periodicidade: periodicidade,
            hora_centavos: r.get(6)?,
            exito_centesimos: r.get(7)?,
            inicio: parse_dia(&r.get::<_, String>(8)?)?,
            regras: Regras {
                bloco_minutos: r.get(10)?,
                franquia_minutos: r.get(11)?,
                teto,
                por: match r.get::<_, String>(14)?.as_str() {
                    "contrato" => Janela::Contrato,
                    _ => Janela::Mes,
                },
            },
        },
        encerrado_em: r
            .get::<_, Option<String>>(9)?
            .map(|t| parse_dia(&t))
            .transpose()?,
    })
}

pub(super) fn buscar_contrato(conn: &Connection, id: i64) -> Result<Contrato, ErroHonorarios> {
    let mut stmt = conn.prepare(
        "SELECT id, titulo, cliente, processo, fixo_centavos, fixo_periodicidade, hora_centavos, exito_centesimos, inicio, encerrado_em, bloco_minutos, franquia_minutos, teto_minutos, teto_centavos, regras_por
         FROM contratos WHERE id = ?1",
    )?;
    let contrato = stmt.query_row(params![id], linha_contrato).optional()?;
    contrato.ok_or_else(|| ErroHonorarios::Regra(format!("contrato {id} não encontrado")))
}

struct HoraLinha {
    dia: NaiveDate,
    minutos: i64,
    descricao: String,
}

fn buscar_hora(conn: &Connection, id: i64) -> Result<HoraLinha, ErroHonorarios> {
    let mut stmt = conn.prepare("SELECT dia, minutos, descricao FROM horas WHERE id = ?1")?;
    let h = stmt
        .query_row(params![id], |r| {
            Ok(HoraLinha {
                dia: parse_dia(&r.get::<_, String>(0)?)?,
                minutos: r.get(1)?,
                descricao: r.get(2)?,
            })
        })
        .optional()?;
    h.ok_or_else(|| ErroHonorarios::Regra(format!("hora {id} não encontrada")))
}

struct ExitoLinha {
    dia: NaiveDate,
    base_centavos: i64,
    descricao: String,
}

fn buscar_exito(conn: &Connection, id: i64) -> Result<ExitoLinha, ErroHonorarios> {
    let mut stmt =
        conn.prepare("SELECT dia, base_centavos, descricao FROM exitos WHERE id = ?1")?;
    let e = stmt
        .query_row(params![id], |r| {
            Ok(ExitoLinha {
                dia: parse_dia(&r.get::<_, String>(0)?)?,
                base_centavos: r.get(1)?,
                descricao: r.get(2)?,
            })
        })
        .optional()?;
    e.ok_or_else(|| ErroHonorarios::Regra(format!("êxito {id} não encontrado")))
}

struct PagamentoLinha {
    centavos: i64,
    estornado: bool,
}

fn buscar_pagamento(conn: &Connection, id: i64) -> Result<PagamentoLinha, ErroHonorarios> {
    let mut stmt = conn.prepare("SELECT centavos, estornado FROM pagamentos WHERE id = ?1")?;
    let p = stmt
        .query_row(params![id], |r| {
            Ok(PagamentoLinha {
                centavos: r.get(0)?,
                estornado: r.get::<_, i64>(1)? != 0,
            })
        })
        .optional()?;
    p.ok_or_else(|| ErroHonorarios::Regra(format!("pagamento {id} não encontrado")))
}

struct FaturaLinha {
    numero: i64,
    contrato: i64,
    titulo: String,
    cliente: String,
    de: NaiveDate,
    ate: NaiveDate,
    vencimento: NaiveDate,
    total_centavos: i64,
    nota_fiscal: Option<String>,
    motivo_cancelamento: Option<String>,
}

fn buscar_fatura(conn: &Connection, numero: i64) -> Result<FaturaLinha, ErroHonorarios> {
    let mut stmt = conn.prepare(
        "SELECT numero, contrato, titulo, cliente, de, ate, vencimento, total_centavos, nota_fiscal, motivo_cancelamento
         FROM faturas WHERE numero = ?1",
    )?;
    let f = stmt
        .query_row(params![numero], |r| {
            Ok(FaturaLinha {
                numero: r.get(0)?,
                contrato: r.get(1)?,
                titulo: r.get(2)?,
                cliente: r.get(3)?,
                de: parse_dia(&r.get::<_, String>(4)?)?,
                ate: parse_dia(&r.get::<_, String>(5)?)?,
                vencimento: parse_dia(&r.get::<_, String>(6)?)?,
                total_centavos: r.get(7)?,
                nota_fiscal: r.get(8)?,
                motivo_cancelamento: r.get(9)?,
            })
        })
        .optional()?;
    f.ok_or_else(|| ErroHonorarios::Regra(format!("fatura {numero} não encontrada")))
}

pub(super) fn em_fatura_viva(conn: &Connection, chave: &str) -> Result<bool, ErroHonorarios> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM fatura_itens WHERE chave = ?1 AND viva = 1",
        params![chave],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub(super) fn registrar(
    tx: &rusqlite::Transaction<'_>,
    quem: &str,
    acao: &str,
    alvo: &str,
    detalhe: &str,
) -> Result<(), ErroHonorarios> {
    tx.execute(
        "INSERT INTO registro (quando, quem, acao, alvo, detalhe) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![Utc::now().to_rfc3339(), quem, acao, alvo, detalhe],
    )?;
    Ok(())
}

fn montar_previa(
    conn: &Connection,
    contrato: &Contrato,
    de: NaiveDate,
    ate: NaiveDate,
) -> Result<Previa, ErroHonorarios> {
    let periodo = params![contrato.id, de.to_string(), ate.to_string()];

    let mut stmt = conn.prepare(
        "SELECT id, dia, minutos, descricao, centavos_hora FROM horas
         WHERE contrato = ?1 AND dia >= ?2 AND dia <= ?3 ORDER BY dia, id",
    )?;
    let mut linhas = stmt.query(periodo)?;
    let mut novas: Vec<HoraNova> = Vec::new();
    while let Some(r) = linhas.next()? {
        let (id, minutos, descricao, centavos_hora): (i64, i64, String, i64) =
            (r.get(0)?, r.get(2)?, r.get(3)?, r.get(4)?);
        let dia = parse_dia(&r.get::<_, String>(1)?)?;
        if !em_fatura_viva(conn, &format!("hora:{id}"))? {
            novas.push(HoraNova {
                id,
                dia,
                minutos,
                descricao,
                centavos_hora,
            });
        }
    }
    let mut itens = regras::itens(contrato.id, &contrato.dados.regras, &novas, |janela| {
        gasto_da_janela(conn, contrato.id, janela)
    })?;

    // O que já está em fatura viva fica de fora.
    let mut cobrar = |chave: String, tipo, descricao, centavos| -> Result<(), ErroHonorarios> {
        if !em_fatura_viva(conn, &chave)? {
            itens.push(Item {
                chave,
                tipo,
                descricao,
                centavos,
                minutos: None,
            });
        }
        Ok(())
    };

    let c = &contrato.dados;
    match (c.fixo_centavos, c.fixo_periodicidade) {
        (Some(fixo), Periodicidade::Unico) if c.inicio <= ate => cobrar(
            format!("fixo:{}", contrato.id),
            TipoItem::Fixo,
            "Honorário fixo".to_string(),
            fixo,
        )?,
        (Some(fixo), Periodicidade::Mensal) => {
            let ultimo = mes(contrato.encerrado_em.map_or(ate, |e| e.min(ate)));
            for m in mes(de.max(c.inicio))..=ultimo {
                let (ano, m) = (m.div_euclid(12), m.rem_euclid(12) + 1);
                cobrar(
                    format!("fixo:{}:{ano:04}-{m:02}", contrato.id),
                    TipoItem::Fixo,
                    format!("Honorário fixo de {m:02}/{ano}"),
                    fixo,
                )?;
            }
        }
        _ => {}
    }

    if let Some(centesimos) = c.exito_centesimos {
        let mut stmt = conn.prepare(
            "SELECT id, base_centavos, descricao FROM exitos
             WHERE contrato = ?1 AND dia >= ?2 AND dia <= ?3 ORDER BY dia, id",
        )?;
        let mut linhas = stmt.query(periodo)?;
        while let Some(r) = linhas.next()? {
            let (id, base, descricao): (i64, i64, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
            cobrar(
                format!("exito:{id}"),
                TipoItem::Exito,
                format!(
                    "Êxito: {} de {} ({descricao})",
                    percentual(centesimos),
                    reais(base)
                ),
                valor_do_exito(base, centesimos)?,
            )?;
        }
    }

    let mut stmt = conn.prepare(
        "SELECT id, dia, centavos, descricao FROM custas
         WHERE contrato = ?1 AND dia >= ?2 AND dia <= ?3 ORDER BY dia, id",
    )?;
    let mut linhas = stmt.query(periodo)?;
    while let Some(r) = linhas.next()? {
        let (id, centavos, descricao): (i64, i64, String) = (r.get(0)?, r.get(2)?, r.get(3)?);
        let dia = parse_dia(&r.get::<_, String>(1)?)?;
        cobrar(
            format!("custa:{id}"),
            TipoItem::Custa,
            format!(
                "Custas a reembolsar de {}: {descricao}",
                dia.format("%d/%m/%Y")
            ),
            centavos,
        )?;
    }

    let total_centavos = itens
        .iter()
        .try_fold(0i64, |soma, i| soma.checked_add(i.centavos))
        .ok_or_else(|| ErroHonorarios::Regra("o total da fatura é grande demais".to_string()))?;
    Ok(Previa {
        contrato: contrato.id,
        de,
        ate,
        itens,
        total_centavos,
    })
}

/// O que as faturas vivas já gastaram da franquia e do teto numa janela ("2026-10", "contrato").
fn gasto_da_janela(
    conn: &Connection,
    contrato: i64,
    janela: &str,
) -> Result<Gasto, ErroHonorarios> {
    let mut stmt = conn.prepare(
        "SELECT tipo, COALESCE(SUM(minutos), 0), SUM(centavos) FROM fatura_itens
         WHERE viva = 1 AND (
             chave LIKE 'franquia:' || ?1 || ':' || ?2 || ':%'
             OR chave LIKE 'teto:' || ?1 || ':' || ?2 || ':%'
             OR chave IN (SELECT 'hora:' || id FROM horas
                 WHERE contrato = ?1 AND (?2 = 'contrato' OR substr(dia, 1, 7) = ?2))
         ) GROUP BY tipo",
    )?;
    let mut linhas = stmt.query(params![contrato, janela])?;
    let mut gasto = Gasto::default();
    while let Some(r) = linhas.next()? {
        let (tipo, minutos): (String, i64) = (r.get(0)?, r.get(1)?);
        // Franquia e teto guardam os minutos que tiraram.
        gasto.minutos += if tipo == "hora" { minutos } else { -minutos };
        if tipo == "franquia" {
            gasto.franquia = minutos;
        }
        gasto.centavos += r.get::<_, i64>(2)?;
    }
    Ok(gasto)
}

/// O mês contado desde o ano zero, para andar de um em um.
fn mes(dia: NaiveDate) -> i32 {
    dia.year() * 12 + dia.month0() as i32
}

fn tipo_texto(tipo: TipoItem) -> &'static str {
    match tipo {
        TipoItem::Hora => "hora",
        TipoItem::Fixo => "fixo",
        TipoItem::Exito => "exito",
        TipoItem::Franquia => "franquia",
        TipoItem::Teto => "teto",
        TipoItem::Custa => "custa",
    }
}

fn tipo_de_texto(texto: &str) -> Result<TipoItem, ErroHonorarios> {
    match texto {
        "hora" => Ok(TipoItem::Hora),
        "fixo" => Ok(TipoItem::Fixo),
        "exito" => Ok(TipoItem::Exito),
        "franquia" => Ok(TipoItem::Franquia),
        "teto" => Ok(TipoItem::Teto),
        "custa" => Ok(TipoItem::Custa),
        outro => Err(ErroHonorarios::Regra(format!(
            "tipo de item desconhecido no banco: {outro:?}"
        ))),
    }
}

fn montar_fatura(
    conn: &Connection,
    numero: i64,
    hoje: NaiveDate,
) -> Result<Fatura, ErroHonorarios> {
    let f = buscar_fatura(conn, numero)?;
    let mut stmt = conn.prepare(
        "SELECT chave, tipo, descricao, centavos, minutos FROM fatura_itens WHERE fatura = ?1 ORDER BY id",
    )?;
    let itens: Vec<Item> = stmt
        .query_map(params![numero], |r| {
            let tipo = tipo_de_texto(&r.get::<_, String>(1)?).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(
                    1,
                    rusqlite::types::Type::Text,
                    Box::new(e),
                )
            })?;
            Ok(Item {
                chave: r.get(0)?,
                tipo,
                descricao: r.get(2)?,
                centavos: r.get(3)?,
                minutos: r.get(4)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    let mut stmt = conn.prepare(
        "SELECT id, dia, centavos FROM pagamentos WHERE fatura = ?1 AND estornado = 0 ORDER BY id",
    )?;
    let pagamentos: Vec<Pagamento> = stmt
        .query_map(params![numero], |r| {
            Ok(Pagamento {
                id: r.get(0)?,
                dia: parse_dia(&r.get::<_, String>(1)?)?,
                centavos: r.get(2)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    let pago_centavos: i64 = pagamentos.iter().map(|p| p.centavos).sum();

    let situacao = if f.motivo_cancelamento.is_some() {
        Situacao::Cancelada
    } else if pago_centavos >= f.total_centavos {
        Situacao::Paga
    } else if hoje > f.vencimento {
        Situacao::Vencida
    } else if pago_centavos > 0 {
        Situacao::Parcial
    } else {
        Situacao::EmAberto
    };

    Ok(Fatura {
        numero: f.numero,
        contrato: f.contrato,
        titulo: f.titulo,
        cliente: f.cliente,
        de: f.de,
        ate: f.ate,
        vencimento: f.vencimento,
        itens,
        total_centavos: f.total_centavos,
        pago_centavos,
        pagamentos,
        nota_fiscal: f.nota_fiscal,
        situacao,
        motivo_cancelamento: f.motivo_cancelamento,
    })
}
