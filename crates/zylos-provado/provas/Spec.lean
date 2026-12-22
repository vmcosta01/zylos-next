-- Especificação do piloto do anneal (F58.14) para `zylos-provado`.
--
-- O que fica provado, e o kernel do Lean confere:
-- 1. `safety := True` com `BodyVerified` para cada corpo: as três funções terminam sem falha
--    (sem UB, sem pânico) para QUALQUER entrada válida. A prova é automática (AutoProve).
-- 2. `property`: as três funções devolvem exatamente o valor de cada linha das tabelas abaixo.
--
-- Regra do portão "a garantia não piora" (`cargo xtask provas` no CI): uma linha `devolve`
-- que existe no master não pode sumir nem mudar, e `safety`/`property` não podem mudar.
-- Acrescentar linhas pode.

prelude
import Trusted.MirSemantics

namespace Spec

open Trusted.MirAst Trusted.MirSemantics

def u8 (n : Nat) : Val := .scalar ⟨.i8, false, BitVec.ofNat 128 n⟩
def u32 (n : Nat) : Val := .scalar ⟨.i32, false, BitVec.ofNat 128 n⟩
def sim : Val := .bool true
def nao : Val := .bool false

-- Códigos de `classe_da_mudanca` (as constantes de `src/lib.rs`).
def neutra : Val := u8 0
def inicial : Val := u8 1
def refator : Val := u8 2
def aperto : Val := u8 3
def afrouxamento : Val := u8 4

def CLASSE : String := "rust-path-v1::classe_da_mudanca"
def PARECIDOS : String := "rust-path-v1::parecidos"
def PASSOS : String := "rust-path-v1::perto_do_fim_dos_passos"

/-- A função de índice `i` chama `nome` e, com `args`, devolve `r` sem falha. -/
def devolve (p : Program) (i : Nat) (nome : String) (args : List Val) (r : Val) : Prop :=
  ∃ b, Trusted.MirSemantics.getElem? p.bodies i = some b ∧ b.identity = nome ∧
    Behavior (entryProgForBody p i) { args := args } (.returned ⟨r, ⟨[]⟩⟩)

/-- Tabela de casos da classe de uma mudança em testes (F58.11). -/
def classe (p : Program) : Prop :=
    devolve p 0 CLASSE [u32 1, u32 0, u32 0, u32 0, u32 0, u32 0, u32 0, sim] afrouxamento ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 0, u32 0, u32 1, u32 0, u32 0, nao] afrouxamento ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 2, u32 1, u32 0, u32 0, u32 0, nao] afrouxamento ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 0, u32 0, u32 0, u32 2, u32 1, nao] afrouxamento ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 0, u32 0, u32 0, u32 1, u32 1, nao] neutra ∧
    devolve p 0 CLASSE [u32 0, u32 3, u32 0, u32 1, u32 0, u32 0, u32 0, sim] inicial ∧
    devolve p 0 CLASSE [u32 1, u32 2, u32 0, u32 0, u32 0, u32 0, u32 0, nao] aperto ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 1, u32 2, u32 0, u32 0, u32 0, nao] aperto ∧
    devolve p 0 CLASSE [u32 2, u32 2, u32 0, u32 0, u32 0, u32 0, u32 0, nao] refator ∧
    devolve p 0 CLASSE [u32 0, u32 0, u32 0, u32 0, u32 0, u32 0, u32 0, nao] neutra

/-- Tabela de casos do Jaccard ≥ 0,6 (F58.13). -/
def jaccard (p : Program) : Prop :=
    devolve p 1 PARECIDOS [u32 6, u32 10] sim ∧
    devolve p 1 PARECIDOS [u32 5, u32 10] nao ∧
    devolve p 1 PARECIDOS [u32 0, u32 0] nao ∧
    devolve p 1 PARECIDOS [u32 5, u32 0] nao ∧
    devolve p 1 PARECIDOS [u32 3, u32 5] sim ∧
    devolve p 1 PARECIDOS [u32 59, u32 100] nao ∧
    devolve p 1 PARECIDOS [u32 60, u32 100] sim ∧
    devolve p 1 PARECIDOS [u32 600000000, u32 1000000000] sim

/-- Tabela de casos do aviso de fim de passos (F39.14). -/
def passos (p : Program) : Prop :=
    devolve p 2 PASSOS [u32 2, u32 10] nao ∧
    devolve p 2 PASSOS [u32 7, u32 10] nao ∧
    devolve p 2 PASSOS [u32 8, u32 10] sim ∧
    devolve p 2 PASSOS [u32 10, u32 10] sim ∧
    devolve p 2 PASSOS [u32 12, u32 10] sim ∧
    devolve p 2 PASSOS [u32 3, u32 4] nao ∧
    devolve p 2 PASSOS [u32 0, u32 5] nao ∧
    devolve p 2 PASSOS [u32 3, u32 5] sim

def specs : Specs :=
  { safety := fun _ _ => True
    property := fun p => p.bodies.length = 3 ∧ classe p ∧ jaccard p ∧ passos p }

end Spec
