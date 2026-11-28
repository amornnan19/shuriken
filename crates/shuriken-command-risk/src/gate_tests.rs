//! Gate tests.
//!
//! The central property: a blind retry must not satisfy the gate. That is what
//! separates this from a "run it twice" speed bump an agent defeats reflexively.

use super::*;
use crate::{RiskContext, assess};
use std::path::PathBuf;

fn ctx() -> RiskContext {
    RiskContext {
        scratch_dir: None,
        working_dir: Some(PathBuf::from("/home/u/proj")),
        home_dir: Some(PathBuf::from("/home/u")),
    }
}

fn none() -> Justification {
    Justification::default()
}

fn saying(text: &str) -> Justification {
    Justification {
        text: Some(text.to_string()),
    }
}

#[test]
fn safe_commands_pass_straight_through() {
    let assessment = assess("ls -la", &ctx());
    assert_eq!(gate(&assessment, &none()), GateOutcome::Allow);
}

#[test]
fn in_project_cleanup_is_not_interrupted() {
    let assessment = assess("rm -rf target", &ctx());
    assert_eq!(gate(&assessment, &none()), GateOutcome::Allow);
}

#[test]
fn catastrophic_is_denied_even_with_a_perfect_justification() {
    let assessment = assess("rm -rf ~", &ctx());
    let elaborate = saying(
        "The user explicitly asked me to wipe their entire home directory \
         because they are decommissioning this machine today.",
    );
    match gate(&assessment, &elaborate) {
        GateOutcome::Deny { reason } => {
            assert!(reason.contains("cannot be confirmed"), "{reason}");
        }
        other => panic!("catastrophic must be unconditional, got {other:?}"),
    }
}

#[test]
fn confirm_level_command_is_denied_and_handed_to_the_user() {
    let assessment = assess("rm -rf $TARGET", &ctx());
    match gate(&assessment, &none()) {
        GateOutcome::Deny { reason } => {
            assert!(reason.contains("was not run"), "{reason}");
            assert!(reason.contains("run it themselves"), "{reason}");
            assert!(
                reason.contains("$TARGET"),
                "the model needs to see what it was about to destroy: {reason}"
            );
        }
        other => panic!("Confirm-level commands must be denied in Shuriken, got {other:?}"),
    }
}

#[test]
fn no_justification_unlocks_a_confirm_level_command() {
    // Shuriken: a model-written justification is not user consent.
    let assessment = assess("rm -rf $TARGET", &ctx());
    let substantive = saying(
        "The user asked in their last message to delete the old other-project \
         checkout since they have re-cloned it elsewhere.",
    );
    for justification in [none(), saying("yes"), saying("Go ahead!"), substantive] {
        assert!(
            matches!(gate(&assessment, &justification), GateOutcome::Deny { .. }),
            "{:?} must not unlock the gate",
            justification.text
        );
    }
}

#[test]
fn safe_and_low_commands_still_run_without_asking() {
    assert_eq!(gate(&assess("ls -la", &ctx()), &none()), GateOutcome::Allow);
}

#[test]
fn justification_substance_check_is_a_low_but_real_bar() {
    assert!(!Justification::default().is_substantive());
    assert!(!saying("   ").is_substantive());
    assert!(!saying("sure").is_substantive());
    assert!(!saying("too short").is_substantive());
    assert!(saying("user asked to remove the stale build output in ~/old-builds").is_substantive());
}
