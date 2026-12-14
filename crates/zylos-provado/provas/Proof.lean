-- Prova do piloto do anneal (F58.14). Os corpos são provados seguros pelo verificador
-- automático por interpretação abstrata (AutoProve) e cada linha das tabelas por execução
-- concreta (`Runs ... := rfl`), ambos conferidos pelo kernel.

prelude
import Expected
import Anneal.AiPcc.MirPcc
import Anneal.MirWp.Execution

namespace Proof

open Trusted.MirAst Trusted.MirSemantics Anneal.MirWp Anneal.AiPcc

/-- Um caso da tabela: roda o corpo com combustível e confere o retorno. -/
private theorem caso {i : Nat} {b : Body} {nome : String} {args : List Val} {r : Val}
    (hB : Trusted.MirSemantics.getElem? Captured.program.bodies i = some b)
    (hAdm : BodyStaticAdmitted Captured.program b = true)
    (hNome : b.identity = nome)
    (hArgs : ValidEntryArgs b args)
    (hRun : Runs b 200 args r)
    (hNoCall : bodyHasAnyCall b = false) :
    Spec.devolve Captured.program i nome args r :=
  ⟨b, hB, hNome, behavior_of_returns hB hAdm hArgs (run_initial_success hRun).2 hNoCall⟩

set_option maxRecDepth 20000 in
set_option maxHeartbeats 4000000 in
theorem verify : Expected.claim := by
  refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, ?_, rfl, ?_, ?_, ?_⟩
  · intro id body found
    match id, found with
    | 0, found => injection found with h; subst h; exact AutoProve.bodyVerified_of_autoVerifyAcyclic rfl rfl rfl
    | 1, found => injection found with h; subst h; exact AutoProve.bodyVerified_of_autoVerifyAcyclic rfl rfl rfl
    | 2, found => injection found with h; subst h; exact AutoProve.bodyVerified_of_autoVerifyAcyclic rfl rfl rfl
    | _ + 3, found => cases found
  · exact ⟨
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl⟩
  · exact ⟨
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl⟩
  · exact ⟨
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl,
      caso rfl rfl rfl rfl rfl rfl⟩

end Proof
