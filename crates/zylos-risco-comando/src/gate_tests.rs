//! Gate tests.
//!
//! The central property: a blind retry must not satisfy the gate. That is what
//! separates this from a "run it twice" speed bump an agent defeats reflexively.

use super::*;
use crate::{avaliar, ContextoRisco};
use std::path::PathBuf;

fn ctx() -> ContextoRisco {
    ContextoRisco {
        rascunho: None,
        pasta_atual: None,
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        pastas_extras: Vec::new(),
    }
}

fn none() -> Justification {
    Justification::default()
}

fn saying(text: &str) -> Justification {
    Justification {
        texto: Some(text.to_string()),
    }
}

#[test]
fn safe_commands_pass_straight_through() {
    let assessment = avaliar("ls -la", &ctx());
    assert_eq!(gate(&assessment, &none()), GateOutcome::Liberar);
}

#[test]
fn in_project_cleanup_is_not_interrupted() {
    let assessment = avaliar("rm -rf target", &ctx());
    assert_eq!(gate(&assessment, &none()), GateOutcome::Liberar);
}

#[test]
fn catastrophic_is_denied_even_with_a_perfect_justification() {
    let assessment = avaliar("rm -rf ~", &ctx());
    let elaborate = saying(
        "The user explicitly asked me to wipe their entire home directory \
         because they are decommissioning this machine today.",
    );
    match gate(&assessment, &elaborate) {
        GateOutcome::Negar { motivo: reason } => {
            assert!(reason.contains("não pode ser confirmado"), "{reason}");
        }
        other => panic!("catastrophic must be unconditional, got {other:?}"),
    }
}

#[test]
fn first_attempt_at_a_risky_command_is_refused_with_a_reflection_prompt() {
    let assessment = avaliar("rm -rf $TARGET", &ctx());
    match gate(&assessment, &none()) {
        GateOutcome::Refletir { texto: prompt } => {
            // The prompt must point at the user's request, not at generic caution.
            assert!(prompt.contains("pedido da pessoa"), "{prompt}");
            assert!(prompt.contains("justificativa"), "{prompt}");
            assert!(prompt.contains("pergunte à pessoa"), "{prompt}");
        }
        other => panic!("expected a reflection prompt, got {other:?}"),
    }
}

#[test]
fn a_blind_retry_does_not_satisfy_the_gate() {
    // This is the property that makes it more than a speed bump: repeating the
    // identical call, with no added reasoning, fails exactly as before.
    let assessment = avaliar("rm -rf $TARGET", &ctx());
    let first = gate(&assessment, &none());
    let second = gate(&assessment, &none());
    assert_eq!(first, second);
    assert!(matches!(second, GateOutcome::Refletir { .. }));
}

#[test]
fn empty_affirmations_are_rejected() {
    // "yes" carries no information about what the user wanted.
    let assessment = avaliar("rm -rf $TARGET", &ctx());
    for token in ["yes", "ok", "confirmed", "proceed.", "Go ahead!", "y", ""] {
        assert!(
            matches!(
                gate(&assessment, &saying(token)),
                GateOutcome::Refletir { .. }
            ),
            "{token:?} must not unlock the gate"
        );
    }
}

#[test]
fn a_substantive_justification_allows_the_command() {
    let assessment = avaliar("rm -rf $TARGET", &ctx());
    let reason = saying(
        "The user asked in their last message to delete the old other-project \
         checkout since they have re-cloned it elsewhere.",
    );
    assert_eq!(gate(&assessment, &reason), GateOutcome::Liberar);
}

#[test]
fn justification_substance_check_is_a_low_but_real_bar() {
    assert!(!Justification::default().substantiva());
    assert!(!saying("   ").substantiva());
    assert!(!saying("sure").substantiva());
    assert!(!saying("too short").substantiva());
    assert!(saying("user asked to remove the stale build output in ~/old-builds").substantiva());
}

#[test]
fn reflection_prompt_names_the_specific_path() {
    let assessment = avaliar("rm -rf $TARGET", &ctx());
    let GateOutcome::Refletir { texto: prompt } = gate(&assessment, &none()) else {
        panic!("expected reflection");
    };
    assert!(
        prompt.contains("$TARGET"),
        "the model needs to see what it was about to destroy: {prompt}"
    );
}
