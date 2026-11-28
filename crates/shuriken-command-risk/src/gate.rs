//! Stage 2: the gate.
//!
//! Stage 1 ([`crate::assess`]) decides *whether* a command deserves scrutiny.
//! This decides *what happens next*.
//!
//! Upstream shuriken let the model unlock a `Confirm`-level command by re-issuing
//! it with a `justification`. Shuriken does not: a justification written by the
//! same model that produced the command is not user consent. `Confirm` is denied
//! and the model is told to hand the exact command to the user. `Reflect` is
//! kept in [`GateOutcome`] so callers stay compatible, but `gate` never returns it.

use crate::{RiskAssessment, RiskLevel};

/// What the harness should do with a tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateOutcome {
    /// Run it.
    Allow,
    /// Refuse this attempt and make the model justify itself first.
    Reflect { prompt: String },
    /// Refuse permanently. No justification unlocks this.
    Deny { reason: String },
}

/// A justification supplied by the model on a second attempt.
#[derive(Debug, Clone, Default)]
pub struct Justification {
    /// The model's account of which user request this serves.
    pub text: Option<String>,
}

impl Justification {
    /// Whether the justification is substantive rather than a token retry.
    ///
    /// This is intentionally a low bar: the goal is to force a reflection turn,
    /// not to grade prose. Anything that shows the model actually re-read the
    /// request passes; an empty string or a bare "yes" does not.
    pub fn is_substantive(&self) -> bool {
        let Some(text) = self.text.as_deref().map(str::trim) else {
            return false;
        };
        if text.len() < MIN_JUSTIFICATION_LEN {
            return false;
        }
        // Reject pure affirmations, which carry no information about intent.
        const EMPTY_AFFIRMATIONS: &[&str] = &[
            "yes",
            "ok",
            "okay",
            "sure",
            "confirmed",
            "proceed",
            "do it",
            "continue",
            "y",
            "approved",
            "go ahead",
        ];
        let lowered = text.to_lowercase();
        let stripped = lowered.trim_end_matches(['.', '!', '?']).trim();
        !EMPTY_AFFIRMATIONS.contains(&stripped)
    }
}

/// Minimum characters for a justification to count as considered.
const MIN_JUSTIFICATION_LEN: usize = 25;

/// Decide what to do with an assessed command.
pub fn gate(assessment: &RiskAssessment, justification: &Justification) -> GateOutcome {
    match assessment.level {
        RiskLevel::Safe | RiskLevel::Low => GateOutcome::Allow,
        RiskLevel::Catastrophic => GateOutcome::Deny {
            reason: format!(
                "This command is blocked and cannot be confirmed.\n\n{}\n\
                 If the user genuinely wants this, they must run it themselves \
                 outside the agent.",
                assessment.explanation()
            ),
        },
        // Shuriken: a model-written justification is not consent. Commands
        // the assessor cannot bound are never run by the agent; the user runs
        // them. The justification is ignored on purpose.
        RiskLevel::Confirm => {
            let _ = justification;
            GateOutcome::Deny {
                reason: user_must_run_reason(assessment),
            }
        }
    }
}

/// The refusal handed back to the model for a `Confirm`-level command.
fn user_must_run_reason(assessment: &RiskAssessment) -> String {
    format!(
        "This command was not run. Shuriken does not let the agent run \
         irreversible commands whose target it cannot verify:\n\n{}\n\
         Do not retry it, with or without a justification, and do not rewrite it \
         to get around this check. If the user asked for it, show them the exact \
         command and ask them to run it themselves.",
        assessment.explanation()
    )
}

#[cfg(test)]
#[path = "gate_tests.rs"]
mod gate_tests;
